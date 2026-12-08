use super::resolve::Resource;

pub struct Entry {
    pub href: String,
    pub resource: Resource,
    pub size: Option<usize>,
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

pub fn encode_segment(segment: &str) -> String {
    segment
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'(' | b')' => (byte as char).to_string(),
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

pub fn decode_segment(segment: &str) -> String {
    let bytes = segment.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            if let Ok(value) = u8::from_str_radix(&segment[index + 1..index + 3], 16) {
                decoded.push(value);
                index += 3;
                continue;
            }
        }
        decoded.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&decoded).to_string()
}

pub fn http_date(timestamp: &str) -> String {
    chrono::NaiveDateTime::parse_from_str(timestamp.get(..19).unwrap_or(timestamp), "%Y-%m-%d %H:%M:%S")
        .map(|time| time.format("%a, %d %b %Y %H:%M:%S GMT").to_string())
        .unwrap_or_else(|_| chrono::Utc::now().format("%a, %d %b %Y %H:%M:%S GMT").to_string())
}

fn updated_at(resource: &Resource) -> Option<&str> {
    match resource {
        Resource::Folder { updated_at, .. }
        | Resource::Document { updated_at, .. }
        | Resource::File { updated_at, .. }
        | Resource::Project { updated_at, .. }
        | Resource::ProjectFile { updated_at, .. } => Some(updated_at),
        Resource::ProjectFolder { .. } => None,
    }
}

pub fn content_type(resource: &Resource) -> String {
    match resource {
        Resource::Document { language, .. } if language.as_deref() == Some(crate::compile::latex::DRAWING_LANGUAGE) => "application/json".to_string(),
        Resource::Document { .. } => "text/plain; charset=utf-8".to_string(),
        Resource::File { mime_type, .. } | Resource::ProjectFile { mime_type, .. } => mime_type.clone(),
        _ => "httpd/unix-directory".to_string(),
    }
}

fn response(entry: &Entry) -> String {
    let resource = &entry.resource;
    let mut properties = format!("<d:displayname>{}</d:displayname>", escape(resource.name()));
    if resource.is_collection() {
        properties.push_str("<d:resourcetype><d:collection/></d:resourcetype>");
    } else {
        properties.push_str("<d:resourcetype/>");
        properties.push_str(&format!("<d:getcontenttype>{}</d:getcontenttype>", escape(&content_type(resource))));
        if let Some(size) = entry.size {
            properties.push_str(&format!("<d:getcontentlength>{size}</d:getcontentlength>"));
        }
    }
    if let Some(updated) = updated_at(resource) {
        properties.push_str(&format!("<d:getlastmodified>{}</d:getlastmodified>", http_date(updated)));
        properties.push_str(&format!("<d:getetag>\"{}\"</d:getetag>", crate::security::hashing::sha256_hex(format!("{}{updated}", entry.href).as_bytes()).get(..16).unwrap_or_default()));
    }
    format!(
        "<d:response><d:href>{}</d:href><d:propstat><d:prop>{properties}</d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response>",
        escape(&entry.href)
    )
}

pub fn multistatus(entries: &[Entry]) -> String {
    let body: String = entries.iter().map(response).collect();
    format!("<?xml version=\"1.0\" encoding=\"utf-8\"?><d:multistatus xmlns:d=\"DAV:\">{body}</d:multistatus>")
}

pub fn empty_proppatch(href: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?><d:multistatus xmlns:d=\"DAV:\"><d:response><d:href>{}</d:href><d:propstat><d:prop/><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>",
        escape(href)
    )
}

pub fn lock_response(token: &str, href: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?><d:prop xmlns:d=\"DAV:\"><d:lockdiscovery><d:activelock><d:locktype><d:write/></d:locktype><d:lockscope><d:exclusive/></d:lockscope><d:depth>0</d:depth><d:timeout>Second-3600</d:timeout><d:locktoken><d:href>{token}</d:href></d:locktoken><d:lockroot><d:href>{}</d:href></d:lockroot></d:activelock></d:lockdiscovery></d:prop>",
        escape(href)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segments_round_trip() {
        let name = "My thesis (v2) ä.typ";
        assert_eq!(decode_segment(&encode_segment(name)), name);
        assert_eq!(decode_segment("100%"), "100%");
    }
}
