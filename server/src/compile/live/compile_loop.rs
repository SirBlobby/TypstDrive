use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use tokio::sync::watch;

use super::changes::{self, ChangeCounts};
use super::drawing::{self, LiveCompile, LiveInput};
use super::inputs::{self, Drafts, LiveBase, Prepared, Texts};
use super::pages::{self, DrawnPages};
use super::session::{PreviewState, Snapshot};
use super::thumbnails::{sleep_until, ThumbnailSaver};
use super::{LiveTarget, Viewer};
use crate::compile::handlers::{failure_diagnostics, single_error, Diagnostic};
use crate::compile::prepared_files::SourceCache;
use crate::compile::render::RenderFailure;
use crate::metrics::{self, Metric};
use crate::AppState;

const BUSY_RETRY: Duration = Duration::from_secs(1);
const LATEX_SETTLE: Duration = Duration::from_millis(1500);
const BASE_MAX_AGE: Duration = Duration::from_secs(15);
const FAILED_BASE_MAX_AGE: Duration = Duration::from_secs(1);

enum Step {
    Published,
    Busy,
    AccessChanged,
}

pub struct CompileLoop {
    state: AppState,
    target: LiveTarget,
    viewer: Viewer,
    states: watch::Sender<PreviewState>,
    changes: watch::Receiver<ChangeCounts>,
    drafts: watch::Receiver<Option<Drafts>>,
    base: Option<LiveBase>,
    seen_files: u64,
    sources: SourceCache,
    drawn: DrawnPages,
    latest: Option<Arc<Snapshot>>,
    version: u64,
    pages_version: u64,
    thumbnail: ThumbnailSaver,
}

impl CompileLoop {
    pub fn new(
        state: &AppState,
        target: &LiveTarget,
        viewer: &Viewer,
        states: watch::Sender<PreviewState>,
        drafts: watch::Receiver<Option<Drafts>>,
    ) -> Self {
        Self {
            state: state.clone(),
            target: target.clone(),
            viewer: viewer.clone(),
            states,
            changes: changes::subscribe(target),
            drafts,
            base: None,
            seen_files: 0,
            sources: SourceCache::default(),
            drawn: HashMap::new(),
            latest: None,
            version: 0,
            pages_version: 0,
            thumbnail: ThumbnailSaver::default(),
        }
    }

    pub async fn run(mut self) {
        let viewer = self.viewer.clone();
        loop {
            let files = self.changes.borrow_and_update().files;
            if files != self.seen_files {
                self.seen_files = files;
                self.base = None;
            }
            let drafts = self.drafts.borrow_and_update().clone();
            match viewer.scoped(self.compile(drafts)).await {
                Step::AccessChanged => {
                    self.states.send_replace(PreviewState::AccessChanged);
                    return;
                }
                Step::Busy => {
                    tokio::time::sleep(BUSY_RETRY).await;
                    continue;
                }
                Step::Published => {}
            }
            if !self.wait_for_change().await {
                return;
            }
        }
    }

    async fn compile(&mut self, drafts: Option<Drafts>) -> Step {
        let started = Instant::now();
        let kept_texts = self.texts_for_kept_base(drafts.clone()).await;
        let reloaded = kept_texts.is_none();
        let texts = match kept_texts {
            Some(texts) => texts,
            None => match self.load_base(drafts.clone()).await {
                Some(texts) => texts,
                None => return Step::AccessChanged,
            },
        };
        let mut load_time = started.elapsed();
        let mut result = self.render(texts).await;

        let base_is_old = self.base.as_ref().is_some_and(|base| base.age() > FAILED_BASE_MAX_AGE);
        if matches!(result, Err(RenderFailure::Typst(_))) && !reloaded && base_is_old {
            let reload_started = Instant::now();
            let Some(texts) = self.load_base(drafts).await else {
                return Step::AccessChanged;
            };
            load_time += reload_started.elapsed();
            result = self.render(texts).await;
        }

        let failed = result.is_err();
        match result {
            Err(RenderFailure::Busy) => return Step::Busy,
            Err(failure) => self.publish_errors(failure_diagnostics(failure)),
            Ok(live) => self.publish_pages(live).await,
        }
        metrics::record(Metric::LivePreviewLoad, load_time, false);
        metrics::record(Metric::LivePreviewUpdate, started.elapsed(), failed);
        Step::Published
    }

    async fn texts_for_kept_base(&self, drafts: Option<Drafts>) -> Option<Texts> {
        let base = self.base.as_ref().filter(|base| base.age() < BASE_MAX_AGE)?;
        let texts = base.current_texts(&self.state, drafts).await;
        base.still_matches(&texts).then_some(texts)
    }

    async fn load_base(&mut self, drafts: Option<Drafts>) -> Option<Texts> {
        let (base, texts) = inputs::load(&self.state, &self.target, &self.viewer, drafts).await?;
        self.base = Some(base);
        Some(texts)
    }

    async fn render(&self, texts: Texts) -> Result<LiveCompile, RenderFailure> {
        let Some(base) = &self.base else {
            return Err(RenderFailure::Stopped);
        };
        match base.with_texts(texts) {
            Prepared::Typst(files) => {
                let input = LiveInput { entrypoint: base.entrypoint.clone(), files, sources: self.sources.clone() };
                drawing::compile(input, self.drawn.keys().copied().collect()).await
            }
            Prepared::Latex(input) => drawing::compile_latex(input).await,
        }
    }

    fn entrypoint(&self) -> String {
        self.base.as_ref().map(|base| base.entrypoint.clone()).unwrap_or_default()
    }

    async fn publish_pages(&mut self, live: LiveCompile) {
        let LiveCompile { pages, stats, notes, compiled, .. } = live;
        let drawn = std::mem::take(&mut self.drawn);
        let Ok((entries, drawn)) = tokio::task::spawn_blocking(move || pages::assemble(pages, drawn)).await else {
            self.publish_errors(single_error("Compilation stopped unexpectedly"));
            return;
        };
        self.drawn = drawn;

        let thumbnail_target = self.base.as_ref().and_then(|base| base.thumbnail.clone());
        if let (Some(target), Some(first_page)) = (thumbnail_target, entries.first()) {
            self.thumbnail.offer(target, &first_page.svg);
        }
        let unchanged_pages = self.latest.as_ref().filter(|latest| pages::same_pages(&latest.pages, &entries)).map(|latest| latest.pages.clone());
        let pages = unchanged_pages.unwrap_or_else(|| {
            self.pages_version += 1;
            Arc::new(entries)
        });
        self.publish(Snapshot {
            version: 0,
            pages_version: self.pages_version,
            entrypoint: self.entrypoint(),
            pages,
            stats: Some(stats),
            notes,
            errors: Vec::new(),
            compiled: compiled.map(Arc::new),
        });
    }

    fn publish_errors(&mut self, errors: Vec<Diagnostic>) {
        let previous = self.latest.clone();
        self.publish(Snapshot {
            version: 0,
            pages_version: self.pages_version,
            entrypoint: self.entrypoint(),
            pages: previous.as_ref().map(|latest| latest.pages.clone()).unwrap_or_default(),
            stats: previous.as_ref().and_then(|latest| latest.stats.clone()),
            notes: previous.as_ref().and_then(|latest| latest.notes.clone()),
            errors,
            compiled: previous.as_ref().and_then(|latest| latest.compiled.clone()),
        });
    }

    fn publish(&mut self, mut snapshot: Snapshot) {
        self.version += 1;
        snapshot.version = self.version;
        let snapshot = Arc::new(snapshot);
        self.latest = Some(snapshot.clone());
        self.states.send_replace(PreviewState::Ready(snapshot));
    }

    async fn wait_for_change(&mut self) -> bool {
        loop {
            let due = self.thumbnail.due();
            tokio::select! {
                changed = self.changes.changed() => {
                    if changed.is_err() {
                        return false;
                    }
                    break;
                }
                changed = self.drafts.changed() => {
                    if changed.is_err() {
                        return false;
                    }
                    break;
                }
                _ = sleep_until(due) => self.thumbnail.save(&self.state).await,
            }
        }
        if self.base.as_ref().is_some_and(LiveBase::is_latex) {
            tokio::time::sleep(LATEX_SETTLE).await;
        }
        true
    }
}
