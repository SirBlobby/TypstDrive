use std::time::Duration;

use tokio::time::Instant;

use crate::compile::handlers::{save_thumbnail, ThumbnailTarget};
use crate::AppState;

const THUMBNAIL_INTERVAL: Duration = Duration::from_secs(30);

pub async fn sleep_until(due: Option<Instant>) {
    match due {
        Some(due) => tokio::time::sleep_until(due).await,
        None => std::future::pending().await,
    }
}

#[derive(Default)]
pub struct ThumbnailSaver {
    pending: Option<(ThumbnailTarget, String)>,
    saved: Option<String>,
    saved_at: Option<Instant>,
}

impl ThumbnailSaver {
    pub fn offer(&mut self, target: ThumbnailTarget, svg: &str) {
        if self.saved.as_deref() != Some(svg) {
            self.pending = Some((target, svg.to_string()));
        }
    }

    pub fn due(&self) -> Option<Instant> {
        self.pending.as_ref()?;
        Some(self.saved_at.map_or_else(Instant::now, |saved_at| saved_at + THUMBNAIL_INTERVAL))
    }

    pub async fn save(&mut self, state: &AppState) {
        let Some((target, svg)) = self.pending.take() else {
            return;
        };
        save_thumbnail(state, target, &svg).await;
        self.saved = Some(svg);
        self.saved_at = Some(Instant::now());
    }
}
