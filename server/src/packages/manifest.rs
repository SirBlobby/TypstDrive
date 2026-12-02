use serde::Deserialize;

#[derive(Deserialize)]
pub struct Manifest {
    pub package: PackageMeta,
    #[serde(default)]
    pub template: Option<TemplateMeta>,
}

#[derive(Deserialize)]
pub struct PackageMeta {
    pub name: String,
    pub version: String,
    pub entrypoint: Option<String>,
    pub description: Option<String>,
    #[serde(default)]
    pub authors: Vec<String>,
    #[serde(default)]
    pub categories: Vec<String>,
    #[serde(default)]
    pub disciplines: Vec<String>,
    #[serde(default)]
    pub keywords: Vec<String>,
}

#[derive(Deserialize)]
pub struct TemplateMeta {
    pub path: String,
    pub entrypoint: String,
    #[serde(default)]
    pub thumbnail: Option<String>,
}

pub fn clean_path(path: &str) -> &str {
    path.trim_start_matches("./").trim_matches('/')
}

impl TemplateMeta {
    pub fn check_files(&self, paths: &[&str]) -> Result<(), String> {
        let folder = clean_path(&self.path);
        let entrypoint = format!("{folder}/{}", clean_path(&self.entrypoint));
        if folder.is_empty() || !paths.contains(&entrypoint.as_str()) {
            return Err(format!("The [template] section needs a main file at {entrypoint}, which is not in the project"));
        }
        match &self.thumbnail {
            Some(thumbnail) if !paths.contains(&clean_path(thumbnail)) => {
                Err(format!("The template thumbnail {thumbnail} is not in the project"))
            }
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn templates_need_their_main_file_and_thumbnail() {
        let manifest: Manifest = toml::from_str(
            "[package]\nname = \"thesis\"\nversion = \"1.0.0\"\n\n[template]\npath = \"./template\"\nentrypoint = \"main.typ\"\nthumbnail = \"thumbnail.png\"",
        )
        .unwrap();
        let template = manifest.template.unwrap();
        assert!(template.check_files(&["template/main.typ", "thumbnail.png"]).is_ok());
        assert!(template.check_files(&["template/main.typ"]).is_err());
        assert!(template.check_files(&["main.typ", "thumbnail.png"]).is_err());
    }
}
