use crate::backend::{FrameSize, WindowId};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppState {
    Idle,
    Playing {
        target_display: u32,
        pinned_window: Option<WindowId>,
        frame_size: FrameSize,
    },
}

impl Default for AppState {
    fn default() -> Self {
        Self::Idle
    }
}
