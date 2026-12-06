use serde_json::{json, Value};

use super::latex_text::to_plain_text;

const MONTHS: [&str; 12] = ["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"];

fn split_top_level(raw: &str, separator: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut depth = 0;
    let mut current = String::new();
    let lower_separator = separator.to_lowercase();
    let characters: Vec<char> = raw.chars().collect();
    let mut index = 0;
    while index < characters.len() {
        let character = characters[index];
        if character == '{' {
            depth += 1;
        } else if character == '}' {
            depth -= 1;
        }
        let rest: String = characters[index..(index + separator.len()).min(characters.len())].iter().collect();
        if depth == 0 && rest.to_lowercase() == lower_separator {
            parts.push(std::mem::take(&mut current));
            index += separator.chars().count();
            continue;
        }
        current.push(character);
        index += 1;
    }
    parts.push(current);
    parts.into_iter().map(|part| part.trim().to_string()).filter(|part| !part.is_empty()).collect()
}

fn person(raw: &str) -> Option<Value> {
    let trimmed = raw.trim();
    if trimmed.starts_with('{') && trimmed.ends_with('}') && split_top_level(&trimmed[1..trimmed.len() - 1], ",").len() <= 1 {
        let literal = to_plain_text(trimmed);
        return (!literal.is_empty()).then(|| json!({ "literal": literal }));
    }
    let parts = split_top_level(trimmed, ",");
    let (family, given) = match parts.as_slice() {
        [] => return None,
        [single] => {
            let words: Vec<&str> = single.split_whitespace().collect();
            match words.split_last() {
                Some((last, rest)) if !rest.is_empty() => (last.to_string(), rest.join(" ")),
                Some((last, _)) => (last.to_string(), String::new()),
                None => return None,
            }
        }
        [family, given] => (family.clone(), given.clone()),
        [family, suffix, given, ..] => (format!("{family} {suffix}"), given.clone()),
    };
    let family = to_plain_text(&family);
    let given = to_plain_text(&given);
    if family.is_empty() {
        return None;
    }
    Some(if given.is_empty() { json!({ "family": family }) } else { json!({ "family": family, "given": given }) })
}

pub fn parse_names(raw: &str) -> Vec<Value> {
    split_top_level(raw, " and ").iter().filter(|name| !name.eq_ignore_ascii_case("others")).filter_map(|name| person(name)).collect()
}

pub fn person_from_ris(raw: &str) -> Option<Value> {
    person(raw)
}

fn month_number(text: &str) -> Option<i64> {
    let lower = text.trim().to_lowercase();
    if let Ok(number) = lower.parse::<i64>() {
        return (1..=12).contains(&number).then_some(number);
    }
    MONTHS.iter().position(|month| lower.starts_with(month)).map(|index| index as i64 + 1)
}

pub fn date_parts(text: &str) -> Option<Vec<i64>> {
    let pieces: Vec<&str> = text.split(['-', '/', ' ']).filter(|piece| !piece.is_empty()).collect();
    let year = pieces.first()?.parse::<i64>().ok().filter(|year| (0..=9999).contains(year))?;
    let mut parts = vec![year];
    if let Some(month) = pieces.get(1).and_then(|month| month_number(month)) {
        parts.push(month);
        if let Some(day) = pieces.get(2).and_then(|day| day.parse::<i64>().ok()).filter(|day| (1..=31).contains(day)) {
            parts.push(day);
        }
    }
    Some(parts)
}

#[cfg(test)]
mod tests {
    use super::{date_parts, parse_names};

    #[test]
    fn reads_names_in_both_orders() {
        let names = parse_names("van der Berg, Anna and John Smith and {World Health Organization} and others");
        assert_eq!(names.len(), 3);
        assert_eq!(names[0]["family"], "van der Berg");
        assert_eq!(names[0]["given"], "Anna");
        assert_eq!(names[1]["family"], "Smith");
        assert_eq!(names[2]["literal"], "World Health Organization");
    }

    #[test]
    fn reads_dates() {
        assert_eq!(date_parts("2015"), Some(vec![2015]));
        assert_eq!(date_parts("2015-may"), Some(vec![2015, 5]));
        assert_eq!(date_parts("2019/03/21/"), Some(vec![2019, 3, 21]));
        assert_eq!(date_parts("unknown"), None);
    }
}
