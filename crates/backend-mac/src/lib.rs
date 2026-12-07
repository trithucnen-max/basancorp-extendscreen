mod capture;

use basancorp_es_core::{
    AppInfo, BackendError, DisplayInfo, FrameSize, ScreenBackend, WindowId,
};
use capture::MacCaptureSession;
use core_graphics::display::CGDisplay;

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGPreflightScreenCaptureAccess() -> bool;
    fn CGRequestScreenCaptureAccess() -> bool;
}

#[derive(Default)]
pub struct MacBackend {
    session: Option<MacCaptureSession>,
}

impl MacBackend {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn has_screen_capture_permission() -> bool {
        unsafe { CGPreflightScreenCaptureAccess() }
    }

    pub fn request_screen_capture_permission() -> bool {
        unsafe { CGRequestScreenCaptureAccess() }
    }
}

impl ScreenBackend for MacBackend {
    fn list_running_apps(&self) -> Result<Vec<AppInfo>, BackendError> {
        // Query running GUI applications via lsappinfo / ps-free CoreGraphics or simple osascript/ps fallback
        let output = std::process::Command::new("ps")
            .args(["-eo", "comm="])
            .output()
            .map_err(|e| BackendError::Platform(e.to_string()))?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        let mut seen = std::collections::BTreeSet::new();
        let mut apps = Vec::new();

        for line in stdout.lines() {
            if line.contains("/System/Library/CoreServices/")
                || line.contains("/System/Library/PrivateFrameworks/")
                || line.contains("Helper")
                || line.contains("Agent")
                || line.contains("Sync")
            {
                continue;
            }
            if let Some(app_pos) = line.find(".app/Contents/MacOS/") {
                let app_path = &line[..app_pos + 4];
                if let Some(name) = std::path::Path::new(app_path)
                    .file_stem()
                    .and_then(|s| s.to_str())
                {
                    if seen.insert(name.to_string()) {
                        apps.push(AppInfo {
                            id: app_path.to_string(),
                            name: name.to_string(),
                        });
                    }
                }
            }
        }
        Ok(apps)
    }

    fn is_extend_mode(&self) -> Result<bool, BackendError> {
        let displays = CGDisplay::active_displays()
            .map_err(|e| BackendError::Platform(format!("CGDisplay error: {e}")))?;
        if displays.len() < 2 {
            return Ok(false);
        }
        let any_mirrored = displays
            .iter()
            .any(|&id| CGDisplay::new(id).is_in_mirror_set());
        Ok(!any_mirrored)
    }

    fn get_extend_displays(&self) -> Result<Vec<DisplayInfo>, BackendError> {
        let displays = CGDisplay::active_displays()
            .map_err(|e| BackendError::Platform(format!("CGDisplay error: {e}")))?;

        let result = displays
            .into_iter()
            .map(|id| {
                let d = CGDisplay::new(id);
                let bounds = d.bounds();
                DisplayInfo {
                    id,
                    name: format!("Display {id}"),
                    x: bounds.origin.x as i32,
                    y: bounds.origin.y as i32,
                    width: bounds.size.width as u32,
                    height: bounds.size.height as u32,
                    is_primary: d.is_main(),
                }
            })
            .filter(|d| !d.is_primary)
            .collect();

        Ok(result)
    }

    fn start_capture(
        &mut self,
        app_ids: &[String],
        target_display: u32,
        frame_size: FrameSize,
    ) -> Result<(), BackendError> {
        if !Self::has_screen_capture_permission() {
            Self::request_screen_capture_permission();
            return Err(BackendError::PermissionDenied(
                "Screen Recording permission required".into(),
            ));
        }
        if !self.is_extend_mode()? {
            return Err(BackendError::NotExtendMode);
        }
        let session = MacCaptureSession::start(app_ids, target_display, frame_size)?;
        self.session = Some(session);
        Ok(())
    }

    fn stop_capture(&mut self) -> Result<(), BackendError> {
        if let Some(session) = self.session.take() {
            session.stop()?;
        }
        Ok(())
    }

    fn pin_window(&mut self, _window_id: WindowId) -> Result<(), BackendError> {
        Ok(())
    }

    fn unpin(&mut self) -> Result<(), BackendError> {
        Ok(())
    }
}
