use chrono::Datelike;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

use typst::diag::{FileError, FileResult};
use typst::format::Format;
use typst::foundations::{Bytes, Datetime, Duration};
use typst::syntax::{FileId, RootedPath, Source, VirtualPath, VirtualRoot};
use typst::text::{Font, FontBook};
use typst::World;
use typst::{Library, LibraryExt};
use typst_kit::downloader::SystemDownloader;
use typst_kit::packages::SystemPackages;

use crate::compile::fonts::{shared_book, shared_fonts};
use crate::compile::prepared_files::{PreparedFiles, SourceCache};
use crate::compile::remote_files::RemoteBudget;

fn shared_library(enable_html: bool) -> &'static typst::utils::LazyHash<Library> {
    static PLAIN: OnceLock<typst::utils::LazyHash<Library>> = OnceLock::new();
    static WITH_HTML: OnceLock<typst::utils::LazyHash<Library>> = OnceLock::new();
    let cell = if enable_html { &WITH_HTML } else { &PLAIN };
    cell.get_or_init(|| {
        let mut builder = Library::builder(export_formats());
        if enable_html {
            builder = builder.with_features([typst::Feature::Html].into_iter().collect());
        }
        typst::utils::LazyHash::new(builder.build())
    })
}

pub struct MemoryWorld {
    library: &'static typst::utils::LazyHash<Library>,
    main: FileId,
    files: HashMap<String, Bytes>,
    local_packages: HashMap<String, HashMap<String, Bytes>>,
    custom_book: Option<typst::utils::LazyHash<FontBook>>,
    fonts: Vec<Font>,
    font_file_names: Vec<String>,
    packages: SystemPackages,
    sources: Mutex<HashMap<FileId, Source>>,
    previous_sources: SourceCache,
    accessed_paths: Mutex<HashSet<String>>,
    accessed_font_files: Mutex<HashSet<String>>,
    read_outside_input: AtomicBool,
    today_answers: Mutex<Vec<TodayAnswer>>,
    remote: RemoteBudget,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct TodayAnswer {
    pub offset_seconds: Option<i32>,
    pub date: Option<(i32, u32, u32)>,
}

impl TodayAnswer {
    pub fn still_holds(&self) -> bool {
        today_date(self.offset_seconds) == self.date
    }
}

fn today_date(offset_seconds: Option<i32>) -> Option<(i32, u32, u32)> {
    let now = chrono::Local::now();
    let date = match offset_seconds {
        Some(seconds) => now.with_timezone(&chrono::FixedOffset::east_opt(seconds)?).date_naive(),
        None => now.date_naive(),
    };
    Some((date.year(), date.month(), date.day()))
}

#[derive(Default)]
pub struct UsedResources {
    pub paths: HashSet<String>,
    pub font_files: HashSet<String>,
}

pub const LOCAL_PACKAGE_NAMESPACE: &str = "typstdrive";


fn normalize_path(path: &str) -> String {
    path.trim_start_matches('/').replace('\\', "/")
}

pub fn project_file_id(path: &str) -> Option<FileId> {
    VirtualPath::new(path).ok().map(|vpath| FileId::new(RootedPath::new(VirtualRoot::Project, vpath)))
}

pub fn project_path(id: FileId) -> Option<String> {
    matches!(id.root(), VirtualRoot::Project).then(|| normalize_path(id.vpath().get_without_slash()))
}

fn export_formats() -> [Format; 4] {
    [
        typst_html::FORMAT,
        typst_pdf::FORMAT,
        typst_svg::FORMAT,
        typst_render::FORMAT,
    ]
}

fn remote_url(path: &str) -> Option<String> {
    for scheme in ["https", "http"] {
        let prefix = format!("{scheme}:/");
        if let Some(rest) = path.strip_prefix(&prefix) {
            let host_and_path = rest.trim_start_matches('/');
            return Some(format!("{scheme}://{host_and_path}"));
        }
    }
    None
}

impl MemoryWorld {
    pub fn new_project(
        entrypoint: String,
        files: HashMap<String, Vec<u8>>,
        local_packages: HashMap<String, HashMap<String, Vec<u8>>>,
        enable_html: bool,
    ) -> Self {
        Self::from_prepared(&entrypoint, PreparedFiles::new(files, local_packages), enable_html, SourceCache::default())
    }

    pub fn from_prepared(entrypoint: &str, prepared: PreparedFiles, enable_html: bool, previous_sources: SourceCache) -> Self {
        let main = project_file_id(entrypoint).unwrap_or_else(|| project_file_id("main.typ").unwrap());
        let downloader = SystemDownloader::new("TypstDrive (typst-kit)");
        Self {
            library: shared_library(enable_html),
            main,
            files: prepared.files,
            local_packages: prepared.local_packages,
            custom_book: prepared.custom_book,
            fonts: prepared.fonts,
            font_file_names: prepared.font_file_names,
            packages: SystemPackages::new(downloader),
            sources: Mutex::new(HashMap::new()),
            previous_sources,
            accessed_paths: Mutex::new(HashSet::new()),
            accessed_font_files: Mutex::new(HashSet::new()),
            read_outside_input: AtomicBool::new(false),
            today_answers: Mutex::new(Vec::new()),
            remote: RemoteBudget::default(),
        }
    }

    pub fn outside_dependencies(&self) -> Option<Vec<TodayAnswer>> {
        if self.read_outside_input.load(Ordering::Relaxed) {
            return None;
        }
        Some(self.today_answers.lock().map(|answers| answers.clone()).unwrap_or_default())
    }

    pub fn used_resources(&self) -> UsedResources {
        UsedResources {
            paths: self.accessed_paths.lock().map(|paths| paths.clone()).unwrap_or_default(),
            font_files: self.accessed_font_files.lock().map(|fonts| fonts.clone()).unwrap_or_default(),
        }
    }

    pub fn project_source(&self, path: &str) -> Option<Source> {
        let id = project_file_id(path)?;
        let path = project_path(id)?;
        let is_project_file = remote_url(&path).is_none() && self.files.contains_key(&path);
        is_project_file.then(|| self.source(id).ok()).flatten()
    }

    fn load_bytes(&self, id: FileId) -> FileResult<Bytes> {
        let path = normalize_path(id.vpath().get_without_slash());

        if let VirtualRoot::Package(package) = id.root() {
            let key = format!("{}/{}:{}", package.namespace, package.name, package.version);
            let server_package = self.local_packages.get(&key);
            if server_package.is_some() || package.namespace.as_str() == LOCAL_PACKAGE_NAMESPACE {
                return server_package
                    .and_then(|files| files.get(&path))
                    .cloned()
                    .ok_or_else(|| FileError::NotFound(path.clone().into()));
            }
            if package.namespace.as_str() != "preview" {
                self.read_outside_input.store(true, Ordering::Relaxed);
            }

            let root = self
                .packages
                .obtain(package)
                .map_err(|e| FileError::Other(Some(e.to_string().into())))?;
            return root.load(id.vpath());
        }

        if let Some(url) = remote_url(&path) {
            self.read_outside_input.store(true, Ordering::Relaxed);
            return self.remote.fetch(&url);
        }

        let data = self.files.get(&path).cloned();
        if data.is_some() {
            if let Ok(mut accessed) = self.accessed_paths.lock() {
                accessed.insert(path.clone());
            }
        }
        data.ok_or_else(|| FileError::NotFound(path.into()))
    }
}

impl typst_ide::IdeWorld for MemoryWorld {
    fn upcast(&self) -> &dyn World {
        self
    }
}

impl World for MemoryWorld {
    fn library(&self) -> &typst::utils::LazyHash<Library> {
        self.library
    }

    fn book(&self) -> &typst::utils::LazyHash<FontBook> {
        self.custom_book.as_ref().unwrap_or_else(|| shared_book())
    }

    fn main(&self) -> FileId {
        self.main
    }

    fn source(&self, id: FileId) -> FileResult<Source> {
        let resolved = self.sources.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).get(&id).cloned();
        if let Some(source) = resolved {
            return Ok(source);
        }
        let data = self.load_bytes(id)?;
        let mut sources = self.sources.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(source) = sources.get(&id) {
            return Ok(source.clone());
        }
        let text = std::str::from_utf8(&data).map_err(|_| FileError::InvalidUtf8)?;
        let mut previous_sources = self.previous_sources.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let source = match previous_sources.get(&id).cloned() {
            Some(mut source) => {
                source.replace(text);
                source
            }
            None => Source::new(id, text.to_owned()),
        };
        previous_sources.insert(id, source.clone());
        sources.insert(id, source.clone());
        Ok(source)
    }

    fn file(&self, id: FileId) -> FileResult<Bytes> {
        self.load_bytes(id)
    }

    fn font(&self, index: usize) -> Option<Font> {
        let shared = shared_fonts();
        if index < shared.count() {
            return shared.font(index);
        }
        let custom_index = index - shared.count();
        if let (Some(name), Ok(mut accessed)) = (self.font_file_names.get(custom_index), self.accessed_font_files.lock()) {
            accessed.insert(name.clone());
        }
        self.fonts.get(custom_index).cloned()
    }

    fn today(&self, offset: Option<Duration>) -> Option<Datetime> {
        let offset_seconds = offset.map(|offset| offset.hours() as i32 * 3600);
        let date = today_date(offset_seconds);
        if let Ok(mut answers) = self.today_answers.lock() {
            let answer = TodayAnswer { offset_seconds, date };
            if !answers.contains(&answer) {
                answers.push(answer);
            }
        }
        let (year, month, day) = date?;
        Datetime::from_ymd(year, month as u8, day as u8)
    }
}

pub struct OverlayWorld<'a> {
    base: &'a MemoryWorld,
    main: Source,
}

impl MemoryWorld {
    pub fn with_main(&self, path: &str, text: String) -> OverlayWorld<'_> {
        let vpath = VirtualPath::new(path).unwrap_or_else(|_| VirtualPath::new("main.typ").unwrap());
        let id = FileId::new(RootedPath::new(VirtualRoot::Project, vpath));
        OverlayWorld { base: self, main: Source::new(id, text) }
    }
}

impl World for OverlayWorld<'_> {
    fn library(&self) -> &typst::utils::LazyHash<Library> {
        self.base.library()
    }

    fn book(&self) -> &typst::utils::LazyHash<FontBook> {
        self.base.book()
    }

    fn main(&self) -> FileId {
        self.main.id()
    }

    fn source(&self, id: FileId) -> FileResult<Source> {
        if id == self.main.id() {
            return Ok(self.main.clone());
        }
        self.base.source(id)
    }

    fn file(&self, id: FileId) -> FileResult<Bytes> {
        self.base.file(id)
    }

    fn font(&self, index: usize) -> Option<Font> {
        self.base.font(index)
    }

    fn today(&self, offset: Option<Duration>) -> Option<Datetime> {
        self.base.today(offset)
    }
}
