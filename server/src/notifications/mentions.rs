pub struct Mention<'a> {
    pub name: &'a str,
    pub user_id: &'a str,
}

pub fn parse(text: &str) -> Vec<Mention<'_>> {
    let mut found = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find("@[") {
        let after = &rest[start + 2..];
        let Some(name_end) = after.find("](") else { break };
        let name = &after[..name_end];
        let after_name = &after[name_end + 2..];
        let Some(id_end) = after_name.find(')') else { break };
        let user_id = &after_name[..id_end];
        let valid = !name.is_empty() && !name.contains('\n') && !user_id.is_empty() && user_id.len() <= 64 && !user_id.contains(char::is_whitespace);
        if valid {
            found.push(Mention { name, user_id });
            rest = &after_name[id_end + 1..];
        } else {
            rest = after;
        }
    }
    found
}

pub fn plain_text(text: &str) -> String {
    let mut output = String::with_capacity(text.len());
    let mut rest = text;
    for mention in parse(text) {
        let marker = format!("@[{}]({})", mention.name, mention.user_id);
        if let Some(position) = rest.find(&marker) {
            output.push_str(&rest[..position]);
            output.push('@');
            output.push_str(mention.name);
            rest = &rest[position + marker.len()..];
        }
    }
    output.push_str(rest);
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_mentions_and_writes_plain_text() {
        let text = "Hi @[Ana Lopez](user-1), can @[Bo](user-2) check this? @[broken](";
        let found = parse(text);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].user_id, "user-1");
        assert_eq!(found[1].name, "Bo");
        assert_eq!(plain_text(text), "Hi @Ana Lopez, can @Bo check this? @[broken](");
    }
}
