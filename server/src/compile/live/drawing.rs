use std::collections::{HashMap, HashSet};
use std::time::Instant;

use typst_layout::Page;

use crate::compile::compiler::{compile_paged, export_svg_pages, extract_stats, run_blocking, svg_options, CompileFailure, CompiledDocument, DocumentStats, ProjectInput};
use crate::compile::positions::with_utf16_ranges;
use crate::compile::prepared_files::{PreparedFiles, SourceCache};
use crate::compile::render::{self, RenderFailure};
use crate::compile::speaker_notes::{page_notes, Note};
use crate::compile::world::MemoryWorld;
use crate::metrics::{self, Metric};

pub struct LiveInput {
    pub entrypoint: String,
    pub files: PreparedFiles,
    pub sources: SourceCache,
}

pub struct LivePage {
    pub key: u128,
    pub svg: Option<String>,
}

pub struct LiveCompile {
    pub pages: Vec<LivePage>,
    pub stats: DocumentStats,
    pub notes: Option<Vec<Option<Note>>>,
    pub compiled: Option<CompiledDocument>,
}

pub async fn compile_latex(input: ProjectInput) -> Result<LiveCompile, RenderFailure> {
    let preview = render::preview(input).await?;
    let pages = preview.svgs.into_iter().map(|svg| LivePage { key: typst::utils::hash128(svg.as_str()), svg: Some(svg) }).collect();
    Ok(LiveCompile { pages, stats: preview.stats, notes: preview.notes, compiled: None })
}

pub async fn compile(input: LiveInput, drawn: HashSet<u128>) -> Result<LiveCompile, RenderFailure> {
    match run_blocking(move |_| compile_and_draw(input, &drawn)).await {
        Ok(result) => result.map_err(RenderFailure::Typst),
        Err(error) => Err(render::job_failure(error)),
    }
}

fn compile_and_draw(input: LiveInput, drawn: &HashSet<u128>) -> Result<LiveCompile, CompileFailure> {
    let world = MemoryWorld::from_prepared(&input.entrypoint, input.files, false, input.sources);
    let compile_started = Instant::now();
    let compiled = compile_paged(&world);
    metrics::record(Metric::TypstCompile, compile_started.elapsed(), compiled.is_err());
    let document = compiled.map_err(|failure| with_utf16_ranges(&world, failure))?;

    let draw_started = Instant::now();
    let options = svg_options(&document);
    let options_key = typst::utils::hash128(&format!("{options:?}"));
    let keys: Vec<u128> = document.pages().iter().map(|page| typst::utils::hash128(&(page, options_key))).collect();
    let mut queued = HashSet::new();
    let to_draw: Vec<usize> = (0..keys.len()).filter(|&index| !drawn.contains(&keys[index]) && queued.insert(keys[index])).collect();
    let pages_to_draw: Vec<&Page> = to_draw.iter().map(|&index| &document.pages()[index]).collect();
    let mut new_svgs: HashMap<usize, String> = to_draw.into_iter().zip(export_svg_pages(&pages_to_draw, &options)).collect();
    let pages = keys.into_iter().enumerate().map(|(index, key)| LivePage { key, svg: new_svgs.remove(&index) }).collect();
    metrics::record(Metric::LivePreviewDraw, draw_started.elapsed(), false);

    let stats = extract_stats(&document);
    let notes = page_notes(&world, &document);
    Ok(LiveCompile { pages, stats, notes, compiled: Some(CompiledDocument { world, document }) })
}
