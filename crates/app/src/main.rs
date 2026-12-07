use basancorp_es_core::{AppConfig, AppInfo, AppState, DisplayInfo, ScreenBackend};
use eframe::egui;
use std::path::PathBuf;

fn create_backend() -> Box<dyn ScreenBackend> {
    #[cfg(target_os = "macos")]
    {
        Box::new(basancorp_es_mac::MacBackend::new())
    }
    #[cfg(target_os = "windows")]
    {
        Box::new(basancorp_es_win::WinBackend::new())
    }
}

fn config_path() -> PathBuf {
    let home = std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .unwrap_or_else(|_| ".".into());
    PathBuf::from(home)
        .join(".config")
        .join("basancorp-extendscreen")
        .join("config.json")
}

struct ExtendScreenApp {
    backend: Box<dyn ScreenBackend>,
    state: AppState,
    config: AppConfig,
    displays: Vec<DisplayInfo>,
    running_apps: Vec<AppInfo>,
    extend_mode: bool,
    last_error: Option<String>,
}

impl ExtendScreenApp {
    fn new() -> Self {
        let backend = create_backend();
        let extend_mode = backend.is_extend_mode().unwrap_or(false);
        let displays = backend.get_extend_displays().unwrap_or_default();
        let running_apps = backend.list_running_apps().unwrap_or_default();
        let config = AppConfig::load(&config_path());
        Self {
            backend,
            state: AppState::Idle,
            config,
            displays,
            running_apps,
            extend_mode,
            last_error: None,
        }
    }

    fn refresh(&mut self) {
        self.extend_mode = self.backend.is_extend_mode().unwrap_or(false);
        self.displays = self.backend.get_extend_displays().unwrap_or_default();
        self.running_apps = self.backend.list_running_apps().unwrap_or_default();
    }
}

impl eframe::App for ExtendScreenApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("BasanCorp ExtendScreen");
                if ui.button("Refresh").clicked() {
                    self.refresh();
                }
            });
            ui.separator();

            ui.label(format!(
                "Extend Mode: {}",
                if self.extend_mode { "Active" } else { "Inactive" }
            ));

            if self.displays.is_empty() {
                ui.label("No extend display detected.");
            } else {
                for d in &self.displays {
                    ui.label(format!("• {} ({}x{})", d.name, d.width, d.height));
                }
            }

            ui.separator();
            ui.horizontal(|ui| {
                ui.label("Frame Size:");
                ui.add(egui::DragValue::new(&mut self.config.frame_size.width).range(320..=3840));
                ui.label("x");
                ui.add(egui::DragValue::new(&mut self.config.frame_size.height).range(240..=2160));
                if ui.button("Save Config").clicked() {
                    let _ = self.config.save(&config_path());
                }
            });

            ui.separator();
            ui.label("Running Apps (click to toggle registration):");
            egui::ScrollArea::vertical().max_height(140.0).show(ui, |ui| {
                for app in &self.running_apps {
                    let mut selected = self.config.registered_app_ids.contains(&app.id);
                    if ui.checkbox(&mut selected, &app.name).changed() {
                        if selected {
                            self.config.registered_app_ids.push(app.id.clone());
                        } else {
                            self.config.registered_app_ids.retain(|id| id != &app.id);
                        }
                        let _ = self.config.save(&config_path());
                    }
                }
            });

            ui.separator();
            let is_playing = matches!(self.state, AppState::Playing { .. });
            let target_id = self.displays.first().map(|d| d.id).unwrap_or(0);

            ui.horizontal(|ui| {
                if ui
                    .button(if is_playing { "Stop" } else { "Play" })
                    .clicked()
                {
                    self.last_error = None;
                    if is_playing {
                        let _ = self.backend.stop_capture();
                        self.state = AppState::Idle;
                    } else {
                        match self.backend.start_capture(
                            &self.config.registered_app_ids,
                            target_id,
                            self.config.frame_size,
                        ) {
                            Ok(()) => {
                                self.state = AppState::Playing {
                                    target_display: target_id,
                                    pinned_window: None,
                                    frame_size: self.config.frame_size,
                                };
                            }
                            Err(e) => self.last_error = Some(e.to_string()),
                        }
                    }
                }
                ui.label(format!("Status: {:?}", self.state));
            });

            if let Some(err) = &self.last_error {
                ui.colored_label(egui::Color32::LIGHT_RED, err);
            }
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([540.0, 460.0]),
        ..Default::default()
    };
    eframe::run_native(
        "BasanCorp ExtendScreen",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            Ok(Box::new(ExtendScreenApp::new()))
        }),
    )
}
