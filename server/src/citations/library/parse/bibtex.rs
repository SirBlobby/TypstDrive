use std::collections::HashMap;

use serde_json::{json, Map, Value};

use super::latex_text::to_plain_text;
use super::names::{parse_names, date_parts};

const IGNORED_TYPES: [&str; 2] = ["comment", "preamble"];

struct Reader<'a> {
    characters: Vec<char>,
    index: usize,
    macros: &'a mut HashMap<String, String>,
}

impl Reader<'_> {
    fn peek(&self) -> Option<char> {
        self.characters.get(self.index).copied()
    }

    fn skip_space(&mut self) {
        while self.peek().is_some_and(char::is_whitespace) {
            self.index += 1;
        }
    }

    fn word(&mut self) -> String {
        let start = self.index;
        while self.peek().is_some_and(|character| character.is_alphanumeric() || "_-:.+/'".contains(character)) {
            self.index += 1;
        }
        self.characters[start..self.index].iter().collect()
    }

    fn braced(&mut self) -> String {
        self.index += 1;
        let start = self.index;
        let mut depth = 1;
        while let Some(character) = self.peek() {
            match character {
                '\\' => self.index += 1,
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        let text: String = self.characters[start..self.index].iter().collect();
                        self.index += 1;
                        return text;
                    }
                }
                _ => {}
            }
            self.index += 1;
        }
        self.characters[start..].iter().collect()
    }

    fn quoted(&mut self) -> String {
        self.index += 1;
        let start = self.index;
        let mut depth = 0;
        while let Some(character) = self.peek() {
            match character {
                '\\' => self.index += 1,
                '{' => depth += 1,
                '}' => depth -= 1,
                '"' if depth == 0 => {
                    let text: String = self.characters[start..self.index].iter().collect();
                    self.index += 1;
                    return text;
                }
                _ => {}
            }
            self.index += 1;
        }
        self.characters[start..].iter().collect()
    }

    fn value(&mut self) -> String {
        let mut parts = Vec::new();
        loop {
            self.skip_space();
            match self.peek() {
                Some('{') => parts.push(self.braced()),
                Some('"') => parts.push(self.quoted()),
                Some(_) => {
                    let word = self.word();
                    if word.is_empty() {
                        break;
                    }
                    let lower = word.to_lowercase();
                    parts.push(self.macros.get(&lower).cloned().unwrap_or(word));
                }
                None => break,
            }
            self.skip_space();
            if self.peek() == Some('#') {
                self.index += 1;
            } else {
                break;
            }
        }
        parts.concat()
    }

    fn fields(&mut self, closing: char) -> Vec<(String, String)> {
        let mut fields = Vec::new();
        loop {
            self.skip_space();
            match self.peek() {
                None => break,
                Some(character) if character == closing => {
                    self.index += 1;
                    break;
                }
                Some(',') => {
                    self.index += 1;
                    continue;
                }
                _ => {}
            }
            let name = self.word().to_lowercase();
            self.skip_space();
            if name.is_empty() || self.peek() != Some('=') {
                self.index += 1;
                continue;
            }
            self.index += 1;
            let value = self.value();
            fields.push((name, value));
        }
        fields
    }

    fn skip_group(&mut self) {
        match self.peek() {
            Some('{') => {
                self.braced();
            }
            Some('(') => {
                while let Some(character) = self.peek() {
                    self.index += 1;
                    if character == ')' {
                        break;
                    }
                }
            }
            _ => {}
        }
    }
}

fn csl_type(bibtex_type: &str, fields: &HashMap<String, String>) -> &'static str {
    match bibtex_type {
        "article" if fields.contains_key("journal") || fields.contains_key("journaltitle") => "article-journal",
        "article" => "article",
        "book" | "mvbook" | "booklet" | "manual" | "proceedings" | "collection" => "book",
        "inbook" | "incollection" | "inreference" => "chapter",
        "inproceedings" | "conference" => "paper-conference",
        "phdthesis" | "mastersthesis" | "thesis" => "thesis",
        "techreport" | "report" => "report",
        "unpublished" => "manuscript",
        "online" | "electronic" | "www" => "webpage",
        "patent" => "patent",
        _ => "document",
    }
}

const TEXT_FIELDS: &[(&str, &str)] = &[
    ("title", "title"),
    ("journal", "container-title"),
    ("journaltitle", "container-title"),
    ("booktitle", "container-title"),
    ("series", "collection-title"),
    ("volume", "volume"),
    ("edition", "edition"),
    ("publisher", "publisher"),
    ("school", "publisher"),
    ("institution", "publisher"),
    ("organization", "publisher"),
    ("address", "publisher-place"),
    ("location", "publisher-place"),
    ("doi", "DOI"),
    ("url", "URL"),
    ("isbn", "ISBN"),
    ("issn", "ISSN"),
    ("abstract", "abstract"),
    ("note", "note"),
];

fn to_csl(bibtex_type: &str, key: &str, raw_fields: Vec<(String, String)>) -> Value {
    let fields: HashMap<String, String> = raw_fields.into_iter().collect();
    let mut csl = Map::new();
    csl.insert("type".to_string(), json!(csl_type(bibtex_type, &fields)));
    if !key.is_empty() {
        csl.insert("citation-key".to_string(), json!(key));
    }
    for (bibtex_name, csl_name) in TEXT_FIELDS {
        if csl.contains_key(*csl_name) {
            continue;
        }
        if let Some(value) = fields.get(*bibtex_name) {
            let text = if matches!(*bibtex_name, "url" | "doi") { value.trim().to_string() } else { to_plain_text(value) };
            if !text.is_empty() {
                csl.insert(csl_name.to_string(), json!(text));
            }
        }
    }
    if let Some(number) = fields.get("number").or_else(|| fields.get("issue")) {
        let field = if csl.get("type").and_then(Value::as_str) == Some("article-journal") { "issue" } else { "number" };
        csl.insert(field.to_string(), json!(to_plain_text(number)));
    }
    if let Some(pages) = fields.get("pages") {
        csl.insert("page".to_string(), json!(to_plain_text(pages).replace('\u{2013}', "-")));
    }
    for role in ["author", "editor", "translator"] {
        if let Some(value) = fields.get(role) {
            let people = parse_names(value);
            if !people.is_empty() {
                csl.insert(role.to_string(), Value::Array(people));
            }
        }
    }
    let date = fields.get("date").cloned().or_else(|| {
        fields.get("year").map(|year| match fields.get("month") {
            Some(month) => format!("{year}-{month}"),
            None => year.clone(),
        })
    });
    if let Some(parts) = date.and_then(|date| date_parts(&to_plain_text(&date))) {
        csl.insert("issued".to_string(), json!({ "date-parts": [parts] }));
    }
    Value::Object(csl)
}

pub fn parse(text: &str) -> Vec<Value> {
    let mut macros = HashMap::new();
    let mut reader = Reader { characters: text.chars().collect(), index: 0, macros: &mut macros };
    let mut items = Vec::new();
    while reader.index < reader.characters.len() {
        if reader.peek() != Some('@') {
            reader.index += 1;
            continue;
        }
        reader.index += 1;
        let entry_type = reader.word().to_lowercase();
        reader.skip_space();
        let closing = match reader.peek() {
            Some('{') => '}',
            Some('(') => ')',
            _ => continue,
        };
        if IGNORED_TYPES.contains(&entry_type.as_str()) {
            reader.skip_group();
            continue;
        }
        reader.index += 1;
        if entry_type == "string" {
            for (name, value) in reader.fields(closing) {
                reader.macros.insert(name, value);
            }
            continue;
        }
        reader.skip_space();
        let key = reader.word();
        let fields = reader.fields(closing);
        items.push(to_csl(&entry_type, &key, fields));
    }
    items
}

#[cfg(test)]
mod tests {
    use super::parse;

    const SAMPLE: &str = r#"
@string{nat = "Nature"}
@comment{ignore me}
@article{lecun2015deep,
  author = {LeCun, Yann and Bengio, Yoshua and Geoffrey Hinton},
  title = {Deep {L}earning},
  journal = nat,
  volume = 521,
  number = {7553},
  pages = {436--444},
  year = {2015},
  month = may,
  doi = {10.1038/nature14539}
}
@inproceedings{vaswani,
  title = "Attention Is All You Need",
  author = {{Google Brain Team}},
  booktitle = {NeurIPS},
  year = 2017
}
"#;

    #[test]
    fn reads_entries_fields_names_and_macros() {
        let items = parse(SAMPLE);
        assert_eq!(items.len(), 2);
        let first = &items[0];
        assert_eq!(first["type"], "article-journal");
        assert_eq!(first["citation-key"], "lecun2015deep");
        assert_eq!(first["title"], "Deep Learning");
        assert_eq!(first["container-title"], "Nature");
        assert_eq!(first["issue"], "7553");
        assert_eq!(first["page"], "436-444");
        assert_eq!(first["DOI"], "10.1038/nature14539");
        assert_eq!(first["issued"]["date-parts"][0][0], 2015);
        assert_eq!(first["issued"]["date-parts"][0][1], 5);
        assert_eq!(first["author"][0]["family"], "LeCun");
        assert_eq!(first["author"][2]["given"], "Geoffrey");
        assert_eq!(first["author"][2]["family"], "Hinton");
        let second = &items[1];
        assert_eq!(second["type"], "paper-conference");
        assert_eq!(second["author"][0]["literal"], "Google Brain Team");
    }
}
