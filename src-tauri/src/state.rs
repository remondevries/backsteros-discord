use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

pub struct AppState {
    minimal_mode: Arc<AtomicBool>,
}

impl AppState {
    pub fn new(minimal: bool) -> Self {
        Self {
            minimal_mode: Arc::new(AtomicBool::new(minimal)),
        }
    }

    pub fn is_minimal(&self) -> bool {
        self.minimal_mode.load(Ordering::Relaxed)
    }

    pub fn set_minimal(&self, minimal: bool) {
        self.minimal_mode.store(minimal, Ordering::Relaxed);
    }
}

impl Clone for AppState {
    fn clone(&self) -> Self {
        Self {
            minimal_mode: Arc::clone(&self.minimal_mode),
        }
    }
}
