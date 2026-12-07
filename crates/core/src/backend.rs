use serde::{Deserialize, Serialize};
use thiserror::Error;

pub type WindowId = u64;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AppInfo {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DisplayInfo {
    pub id: u32,
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub is_primary: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct FrameSize {
    pub width: u32,
    pub height: u32,
}

impl Default for FrameSize {
    fn default() -> Self {
        Self {
            width: 1280,
            height: 720,
        }
    }
}

#[derive(Debug, Error)]
pub enum BackendError {
    #[error("Missing OS permission: {0}")]
    PermissionDenied(String),
    #[error("Windows/macOS is not in Extend display mode")]
    NotExtendMode,
    #[error("Display not found: {0}")]
    DisplayNotFound(u32),
    #[error("Platform error: {0}")]
    Platform(String),
}

/// Cross-platform screen capture & overlay backend implemented per OS.
pub trait ScreenBackend: Send + Sync {
    fn list_running_apps(&self) -> Result<Vec<AppInfo>, BackendError>;
    fn is_extend_mode(&self) -> Result<bool, BackendError>;
    fn get_extend_displays(&self) -> Result<Vec<DisplayInfo>, BackendError>;
    fn start_capture(
        &mut self,
        app_ids: &[String],
        target_display: u32,
        frame_size: FrameSize,
    ) -> Result<(), BackendError>;
    fn stop_capture(&mut self) -> Result<(), BackendError>;
    fn pin_window(&mut self, window_id: WindowId) -> Result<(), BackendError>;
    fn unpin(&mut self) -> Result<(), BackendError>;
}
