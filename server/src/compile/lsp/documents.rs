use std::collections::HashMap;

use serde_json::Value;

#[derive(Default)]
pub struct OpenDocuments {
    texts: HashMap<String, String>,
}

impl OpenDocuments {
    pub fn apply(&mut self, message: &Value) -> Option<&str> {
        let params = message.get("params")?;
        let uri = params.get("textDocument")?.get("uri")?.as_str()?.to_string();
        match message.get("method")?.as_str()? {
            "textDocument/didOpen" => {
                let text = params["textDocument"].get("text")?.as_str()?.to_string();
                self.texts.insert(uri.clone(), text);
            }
            "textDocument/didChange" => {
                let changes = params.get("contentChanges")?.as_array()?;
                let text = self.texts.entry(uri.clone()).or_default();
                for change in changes {
                    apply_change(text, change);
                }
            }
            "textDocument/didClose" => {
                self.texts.remove(&uri);
                return None;
            }
            _ => return None,
        }
        self.texts.get(&uri).map(String::as_str)
    }
}

fn apply_change(text: &mut String, change: &Value) {
    let Some(inserted) = change.get("text").and_then(Value::as_str) else {
        return;
    };
    let Some(range) = change.get("range") else {
        *text = inserted.to_string();
        return;
    };
    let start = range.get("start").map(|position| byte_offset(text, position)).unwrap_or(0);
    let end = range.get("end").map(|position| byte_offset(text, position)).unwrap_or(start).max(start);
    text.replace_range(start..end, inserted);
}

fn byte_offset(text: &str, position: &Value) -> usize {
    let line = position.get("line").and_then(Value::as_u64).unwrap_or(0);
    let column = position.get("character").and_then(Value::as_u64).unwrap_or(0);
    let mut line_start = 0;
    for _ in 0..line {
        match text[line_start..].find('\n') {
            Some(index) => line_start += index + 1,
            None => return text.len(),
        }
    }
    let mut utf16_units = 0;
    for (index, character) in text[line_start..].char_indices() {
        if utf16_units >= column || character == '\n' {
            return line_start + index;
        }
        utf16_units += character.len_utf16() as u64;
    }
    text.len()
}

#[cfg(test)]
mod tests {
    use super::OpenDocuments;
    use serde_json::json;

    #[test]
    fn applies_incremental_changes() {
        let mut documents = OpenDocuments::default();
        let uri = "file:///ws/project/main.typ";
        documents.apply(&json!({ "method": "textDocument/didOpen", "params": { "textDocument": { "uri": uri, "text": "= Title\n\u{e9}tude\n" } } }));
        let change = json!({ "method": "textDocument/didChange", "params": {
            "textDocument": { "uri": uri },
            "contentChanges": [{ "range": { "start": { "line": 1, "character": 1 }, "end": { "line": 1, "character": 5 } }, "text": "x" }]
        } });
        assert_eq!(documents.apply(&change), Some("= Title\n\u{e9}x\n"));
    }

    #[test]
    fn replaces_whole_text_without_range() {
        let mut documents = OpenDocuments::default();
        let uri = "file:///ws/project/main.typ";
        let change = json!({ "method": "textDocument/didChange", "params": { "textDocument": { "uri": uri }, "contentChanges": [{ "text": "new" }] } });
        assert_eq!(documents.apply(&change), Some("new"));
    }
}
