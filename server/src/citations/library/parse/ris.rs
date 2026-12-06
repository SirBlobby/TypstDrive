use serde_json::{json, Map, Value};

use super::names::{date_parts, person_from_ris};

fn csl_type(ris_type: &str) -> &'static str {
    match ris_type {
        "JOUR" | "JFULL" | "EJOUR" => "article-journal",
        "MGZN" => "article-magazine",
        "NEWS" => "article-newspaper",
        "BOOK" | "EBOOK" | "EDBOOK" => "book",
        "CHAP" | "ECHAP" => "chapter",
        "CONF" | "CPAPER" => "paper-conference",
        "THES" => "thesis",
        "RPRT" => "report",
        "ELEC" | "WEB" | "BLOG" => "webpage",
        "PAT" => "patent",
        "UNPB" => "manuscript",
        _ => "document",
    }
}

fn set_text(csl: &mut Map<String, Value>, field: &str, value: &str) {
    if !value.is_empty() && !csl.contains_key(field) {
        csl.insert(field.to_string(), json!(value));
    }
}

fn finish(record: Vec<(String, String)>) -> Value {
    let mut csl = Map::new();
    let mut authors = Vec::new();
    let mut editors = Vec::new();
    let mut start_page = String::new();
    let mut end_page = String::new();
    let mut is_book = false;
    for (tag, value) in record {
        match tag.as_str() {
            "TY" => {
                is_book = matches!(value.as_str(), "BOOK" | "EBOOK" | "EDBOOK" | "CHAP");
                csl.insert("type".to_string(), json!(csl_type(&value)));
            }
            "TI" | "T1" => set_text(&mut csl, "title", &value),
            "AU" | "A1" => authors.extend(person_from_ris(&value)),
            "ED" | "A2" => editors.extend(person_from_ris(&value)),
            "T2" | "JO" | "JF" | "JA" | "BT" | "J2" => set_text(&mut csl, "container-title", &value),
            "PY" | "Y1" | "DA" => {
                if !csl.contains_key("issued") {
                    if let Some(parts) = date_parts(&value) {
                        csl.insert("issued".to_string(), json!({ "date-parts": [parts] }));
                    }
                }
            }
            "VL" => set_text(&mut csl, "volume", &value),
            "IS" => set_text(&mut csl, "issue", &value),
            "SP" => start_page = value,
            "EP" => end_page = value,
            "PB" => set_text(&mut csl, "publisher", &value),
            "CY" => set_text(&mut csl, "publisher-place", &value),
            "DO" => set_text(&mut csl, "DOI", &value),
            "UR" => set_text(&mut csl, "URL", &value),
            "SN" => set_text(&mut csl, if is_book { "ISBN" } else { "ISSN" }, &value),
            "AB" | "N2" => set_text(&mut csl, "abstract", &value),
            "N1" => set_text(&mut csl, "note", &value),
            "ET" => set_text(&mut csl, "edition", &value),
            "ID" => set_text(&mut csl, "citation-key", &value),
            _ => {}
        }
    }
    let page = match (start_page.is_empty(), end_page.is_empty()) {
        (false, false) => format!("{start_page}-{end_page}"),
        (false, true) => start_page,
        _ => String::new(),
    };
    set_text(&mut csl, "page", &page);
    if !authors.is_empty() {
        csl.insert("author".to_string(), Value::Array(authors));
    }
    if !editors.is_empty() {
        csl.insert("editor".to_string(), Value::Array(editors));
    }
    csl.entry("type".to_string()).or_insert(json!("document"));
    Value::Object(csl)
}

pub fn parse(text: &str) -> Vec<Value> {
    let mut items = Vec::new();
    let mut record: Vec<(String, String)> = Vec::new();
    for line in text.lines() {
        let line = line.trim_start_matches('\u{feff}');
        if line.len() < 5 || line.as_bytes().get(2) != Some(&b' ') || !line[..2].chars().all(|character| character.is_ascii_alphanumeric()) {
            continue;
        }
        let tag = line[..2].to_string();
        let value = line.split_once('-').map(|(_, value)| value.trim().to_string()).unwrap_or_default();
        if tag == "ER" {
            if !record.is_empty() {
                items.push(finish(std::mem::take(&mut record)));
            }
            continue;
        }
        if tag == "TY" && !record.is_empty() {
            items.push(finish(std::mem::take(&mut record)));
        }
        record.push((tag, value));
    }
    if !record.is_empty() {
        items.push(finish(record));
    }
    items
}

#[cfg(test)]
mod tests {
    use super::parse;

    #[test]
    fn reads_ris_records() {
        let text = "TY  - JOUR\nTI  - Deep learning\nAU  - LeCun, Yann\nAU  - Bengio, Yoshua\nPY  - 2015/05/28/\nJO  - Nature\nVL  - 521\nSP  - 436\nEP  - 444\nDO  - 10.1038/nature14539\nER  - \nTY  - BOOK\nTI  - A Book\nSN  - 978-0-00-000000-0\nER  - \n";
        let items = parse(text);
        assert_eq!(items.len(), 2);
        assert_eq!(items[0]["type"], "article-journal");
        assert_eq!(items[0]["author"][1]["family"], "Bengio");
        assert_eq!(items[0]["page"], "436-444");
        assert_eq!(items[0]["issued"]["date-parts"][0][2], 28);
        assert_eq!(items[1]["ISBN"], "978-0-00-000000-0");
    }
}
