use basancorp_es_core::{
    AppInfo, BackendError, DisplayInfo, FrameSize, ScreenBackend, WindowId,
};

#[derive(Default)]
pub struct WinBackend {
    active: bool,
}

impl WinBackend {
    pub fn new() -> Self {
        Self::default()
    }
}

impl ScreenBackend for WinBackend {
    fn list_running_apps(&self) -> Result<Vec<AppInfo>, BackendError> {
        Ok(vec![])
    }

    fn is_extend_mode(&self) -> Result<bool, BackendError> {
        Ok(false)
    }

    fn get_extend_displays(&self) -> Result<Vec<DisplayInfo>, BackendError> {
        Ok(vec![])
    }

    fn start_capture(
        &mut self,
        _app_ids: &[String],
        _target_display: u32,
        _frame_size: FrameSize,
    ) -> Result<(), BackendError> {
        self.active = true;
        Ok(())
    }

    fn stop_capture(&mut self) -> Result<(), BackendError> {
        self.active = false;
        Ok(())
    }

    fn pin_window(&mut self, _window_id: WindowId) -> Result<(), BackendError> {
        Ok(())
    }

    fn unpin(&mut self) -> Result<(), BackendError> {
        Ok(())
    }
}
