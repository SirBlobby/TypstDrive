use super::files::TemplateFile;
use crate::packages::imports::PackageImport;

const REPLACED_NAMESPACES: &[&str] = &["preview", "local", "typstdrive"];

fn with_own_import(source: &str, package: &PackageImport) -> String {
    let replacement = format!("\"@{}", package.key());
    let mut text = source.to_string();
    for namespace in REPLACED_NAMESPACES.iter().copied().chain([package.namespace.as_str()]) {
        let start = format!("\"@{namespace}/{}:", package.name);
        let mut parts = text.split(start.as_str());
        let mut rewritten = parts.next().unwrap_or_default().to_string();
        for part in parts {
            rewritten.push_str(&replacement);
            rewritten.push_str(part.trim_start_matches(|character: char| character.is_ascii_digit() || character == '.'));
        }
        text = rewritten;
    }
    text
}

pub fn rewrite(files: &mut [TemplateFile], package: &PackageImport) {
    for file in files.iter_mut().filter(|file| file.path.ends_with(".typ")) {
        if let Ok(source) = std::str::from_utf8(&file.data) {
            file.data = with_own_import(source, package).into_bytes();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_templates_own_import_changes() {
        let package = PackageImport::new("oskar", "thesis", "1.2.0");
        let source = "#import \"@preview/thesis:0.1.0\": *\n#import \"@local/thesis:1.0.0\"\n#import \"@oskar/thesis:1.0.0\"\n#import \"@preview/cetz:0.3.0\"\n#import \"@preview/thesis-tools:0.1.0\"";
        assert_eq!(
            with_own_import(source, &package),
            "#import \"@oskar/thesis:1.2.0\": *\n#import \"@oskar/thesis:1.2.0\"\n#import \"@oskar/thesis:1.2.0\"\n#import \"@preview/cetz:0.3.0\"\n#import \"@preview/thesis-tools:0.1.0\""
        );
    }
}
