use basancorp_es_core::{BackendError, FrameSize};
use screencapturekit::prelude::*;

pub struct MacCaptureSession {
    stream: SCStream,
}

impl MacCaptureSession {
    pub fn start(
        app_ids: &[String],
        target_display: u32,
        frame_size: FrameSize,
    ) -> Result<Self, BackendError> {
        let content = SCShareableContent::get()
            .map_err(|e| BackendError::Platform(format!("SCShareableContent error: {e:?}")))?;

        let display = content
            .displays()
            .into_iter()
            .find(|d| d.display_id() == target_display)
            .ok_or(BackendError::DisplayNotFound(target_display))?;

        let apps: Vec<SCRunningApplication> = content
            .applications()
            .into_iter()
            .filter(|app| {
                let name = app.application_name();
                let bundle = app.bundle_identifier();
                app_ids.iter().any(|id| {
                    id.contains(&name) || (!bundle.is_empty() && id == &bundle)
                })
            })
            .collect();

        let app_refs: Vec<&SCRunningApplication> = apps.iter().collect();
        let filter = SCContentFilter::create()
            .with_display(&display)
            .with_including_applications(&app_refs, &[])
            .build()
            .map_err(|e| BackendError::Platform(format!("SCContentFilter error: {e:?}")))?;

        let config = SCStreamConfiguration::new()
            .with_width(frame_size.width)
            .with_height(frame_size.height)
            .with_shows_cursor(true);

        let stream = SCStream::new(&filter, &config)
            .map_err(|e| BackendError::Platform(format!("SCStream new error: {e:?}")))?;
        stream
            .start_capture()
            .map_err(|e| BackendError::Platform(format!("SCStream start error: {e:?}")))?;

        Ok(Self { stream })
    }

    pub fn stop(self) -> Result<(), BackendError> {
        self.stream
            .stop_capture()
            .map_err(|e| BackendError::Platform(format!("SCStream stop error: {e:?}")))
    }
}
