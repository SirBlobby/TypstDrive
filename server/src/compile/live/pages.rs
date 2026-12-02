use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use super::drawing::LivePage;
use crate::compile::handlers::{is_page_hash, page_hash, MAX_KNOWN_PAGES};

pub struct PageEntry {
    pub hash: String,
    pub svg: String,
}

pub type DrawnPages = HashMap<u128, Arc<PageEntry>>;

pub fn assemble(pages: Vec<LivePage>, mut drawn: DrawnPages) -> (Vec<Arc<PageEntry>>, DrawnPages) {
    let keys: Vec<u128> = pages.iter().map(|page| page.key).collect();
    for page in pages {
        if let Some(svg) = page.svg {
            drawn.insert(page.key, Arc::new(PageEntry { hash: page_hash(&svg), svg }));
        }
    }
    let entries = keys.iter().filter_map(|key| drawn.get(key).cloned()).collect();
    let current: HashSet<u128> = keys.into_iter().collect();
    drawn.retain(|key, _| current.contains(key));
    (entries, drawn)
}

pub fn same_pages(first: &[Arc<PageEntry>], second: &[Arc<PageEntry>]) -> bool {
    first.len() == second.len() && first.iter().zip(second).all(|(left, right)| left.hash == right.hash)
}

#[derive(Default)]
pub struct HeldPages {
    hashes: HashSet<String>,
}

pub struct PageDelivery<'a> {
    pub hashes: Vec<&'a str>,
    pub visible: HashMap<&'a str, &'a str>,
    pub remaining: HashMap<&'a str, &'a str>,
}

impl HeldPages {
    pub fn remember(&mut self, hashes: Vec<String>) {
        let room = MAX_KNOWN_PAGES.saturating_sub(self.hashes.len());
        self.hashes.extend(hashes.into_iter().filter(|hash| is_page_hash(hash)).take(room));
    }

    pub fn deliver<'a>(&mut self, pages: &'a [Arc<PageEntry>], visible_pages: &[usize]) -> PageDelivery<'a> {
        let mut visible = HashMap::new();
        let mut remaining = HashMap::new();
        for (index, page) in pages.iter().enumerate() {
            if self.hashes.contains(&page.hash) || visible.contains_key(page.hash.as_str()) || remaining.contains_key(page.hash.as_str()) {
                continue;
            }
            let shown = visible_pages.is_empty() || visible_pages.contains(&(index + 1));
            let bucket = if shown { &mut visible } else { &mut remaining };
            bucket.insert(page.hash.as_str(), page.svg.as_str());
        }
        self.hashes = pages.iter().map(|page| page.hash.clone()).collect();
        PageDelivery { hashes: pages.iter().map(|page| page.hash.as_str()).collect(), visible, remaining }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(key: u128, svg: Option<&str>) -> LivePage {
        LivePage { key, svg: svg.map(str::to_string) }
    }

    #[test]
    fn unchanged_pages_are_reused_and_removed_pages_are_forgotten() {
        let (_, drawn) = assemble(vec![page(1, Some("one")), page(2, Some("two"))], DrawnPages::new());
        let (entries, drawn) = assemble(vec![page(3, Some("three")), page(2, None), page(3, None)], drawn);
        let svgs: Vec<&str> = entries.iter().map(|entry| entry.svg.as_str()).collect();
        assert_eq!(svgs, vec!["three", "two", "three"]);
        assert!(!drawn.contains_key(&1));
    }
}
