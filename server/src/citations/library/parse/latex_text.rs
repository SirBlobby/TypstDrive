const ACCENTED: &[(char, &str, &str)] = &[
    ('\'', "aeiouyAEIOUYcnsCNSzZ", "áéíóúýÁÉÍÓÚÝćńśĆŃŚźŹ"),
    ('`', "aeiouAEIOU", "àèìòùÀÈÌÒÙ"),
    ('^', "aeiouAEIOU", "âêîôûÂÊÎÔÛ"),
    ('"', "aeiouyAEIOUY", "äëïöüÿÄËÏÖÜŸ"),
    ('~', "anoANO", "ãñõÃÑÕ"),
    ('c', "csCS", "çşÇŞ"),
    ('v', "csznrCSZNR", "čšžňřČŠŽŇŘ"),
    ('=', "aeiouAEIOU", "āēīōūĀĒĪŌŪ"),
];

const SYMBOLS: &[(&str, &str)] = &[
    ("ss", "ß"),
    ("o", "ø"),
    ("O", "Ø"),
    ("ae", "æ"),
    ("AE", "Æ"),
    ("oe", "œ"),
    ("OE", "Œ"),
    ("aa", "å"),
    ("AA", "Å"),
    ("l", "ł"),
    ("L", "Ł"),
    ("i", "ı"),
];

fn accented(accent: char, letter: char) -> Option<char> {
    let (_, plain, marked) = ACCENTED.iter().find(|(candidate, _, _)| *candidate == accent)?;
    let position = plain.chars().position(|candidate| candidate == letter)?;
    marked.chars().nth(position)
}

fn read_argument(characters: &[char], index: &mut usize) -> Option<char> {
    while *index < characters.len() && characters[*index] == ' ' {
        *index += 1;
    }
    if characters.get(*index) == Some(&'{') {
        let letter = *characters.get(*index + 1)?;
        if characters.get(*index + 2) == Some(&'}') {
            *index += 3;
            return Some(letter);
        }
        return None;
    }
    let letter = *characters.get(*index)?;
    *index += 1;
    Some(letter)
}

pub fn to_plain_text(raw: &str) -> String {
    let characters: Vec<char> = raw.chars().collect();
    let mut output = String::with_capacity(raw.len());
    let mut index = 0;
    while index < characters.len() {
        let character = characters[index];
        if character == '\\' {
            index += 1;
            let Some(&next) = characters.get(index) else { break };
            let letter_accent_without_argument = next.is_ascii_alphabetic() && characters.get(index + 1).is_some_and(char::is_ascii_alphabetic);
            if !letter_accent_without_argument && ACCENTED.iter().any(|(accent, _, _)| *accent == next) {
                let mut after = index + 1;
                if let Some(letter) = read_argument(&characters, &mut after).and_then(|letter| accented(next, letter)) {
                    output.push(letter);
                    index = after;
                    continue;
                }
            }
            if next.is_ascii_alphabetic() {
                let start = index;
                while index < characters.len() && characters[index].is_ascii_alphabetic() {
                    index += 1;
                }
                let name: String = characters[start..index].iter().collect();
                if let Some((_, symbol)) = SYMBOLS.iter().find(|(command, _)| *command == name) {
                    output.push_str(symbol);
                }
                while index < characters.len() && characters[index] == ' ' && SYMBOLS.iter().any(|(command, _)| *command == name) {
                    index += 1;
                }
                continue;
            }
            output.push(next);
            index += 1;
            continue;
        }
        match character {
            '{' | '}' => {}
            '~' => output.push(' '),
            _ => output.push(character),
        }
        index += 1;
    }
    let text = output.replace("---", "\u{2014}").replace("--", "\u{2013}").replace("``", "\u{201c}").replace("''", "\u{201d}");
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::to_plain_text;

    #[test]
    fn turns_latex_into_plain_text() {
        assert_eq!(to_plain_text("{Schr\\\"odinger}'s {C}at"), "Schrödinger's Cat");
        assert_eq!(to_plain_text("Fran\\c{c}ois and G\\'{e}rard"), "François and Gérard");
        assert_eq!(to_plain_text("A \\& B, 50\\%"), "A & B, 50%");
        assert_eq!(to_plain_text("pages 1--10"), "pages 1\u{2013}10");
        assert_eq!(to_plain_text("Stra\\ss e"), "Straße");
        assert_eq!(to_plain_text("\\emph{Deep} learning"), "Deep learning");
        assert_eq!(to_plain_text("\\vspace{1em}Text \\v{s}"), "1emText š");
    }
}
