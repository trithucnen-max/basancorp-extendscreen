use basancorp_es_core::{AppConfig, AppInfo, AppState, DisplayInfo, ScreenBackend};
use eframe::egui;
use std::path::PathBuf;

const GOLD: egui::Color32 = egui::Color32::from_rgb(229, 169, 60);
const BG_DARK: egui::Color32 = egui::Color32::from_rgb(20, 20, 20);
const CARD_BG: egui::Color32 = egui::Color32::from_rgb(34, 34, 34);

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

#[derive(PartialEq, Eq)]
enum Page {
    Main,
    SelectApp,
    Settings,
}

struct ExtendScreenApp {
    backend: Box<dyn ScreenBackend>,
    state: AppState,
    config: AppConfig,
    displays: Vec<DisplayInfo>,
    running_apps: Vec<AppInfo>,
    extend_mode: bool,
    last_error: Option<String>,
    page: Page,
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
            page: Page::Main,
        }
    }

    fn refresh(&mut self) {
        self.extend_mode = self.backend.is_extend_mode().unwrap_or(false);
        self.displays = self.backend.get_extend_displays().unwrap_or_default();
        self.running_apps = self.backend.list_running_apps().unwrap_or_default();
    }

    fn handle_dropped_files(&mut self, ctx: &egui::Context) {
        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        for file in dropped {
            if let Some(path) = file.path {
                let id = path.to_string_lossy().to_string();
                if !self.config.registered_app_ids.contains(&id) {
                    self.config.registered_app_ids.push(id);
                    let _ = self.config.save(&config_path());
                }
            }
        }
    }

    fn app_display_name(id: &str) -> String {
        std::path::Path::new(id)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or(id)
            .to_string()
    }
}

impl eframe::App for ExtendScreenApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.set_visuals(egui::Visuals::dark());
        self.handle_dropped_files(ctx);

        let panel_frame = egui::Frame::NONE
            .fill(BG_DARK)
            .inner_margin(egui::Margin::same(16));

        egui::CentralPanel::default().frame(panel_frame).show(ctx, |ui| {
            // Header
            ui.horizontal(|ui| {
                ui.colored_label(GOLD, egui::RichText::new("BasanCorp ExtendScreen").strong().size(16.0));
            });
            ui.add_space(4.0);

            match self.page {
                Page::Main => self.draw_main(ui),
                Page::SelectApp => self.draw_select_app(ui),
                Page::Settings => self.draw_settings(ui),
            }
        });

        // Fullscreen projection viewport on Extend Display
        if let AppState::Playing { target_display, .. } = self.state {
            if let Some(d) = self.displays.iter().find(|d| d.id == target_display) {
                let viewport_id = egui::ViewportId::from_hash_of("extend_projection");
                let builder = egui::ViewportBuilder::default()
                    .with_title("ExtendScreen Projection")
                    .with_decorations(false)
                    .with_position([d.x as f32, d.y as f32])
                    .with_inner_size([d.width as f32, d.height as f32]);

                let apps = self.config.registered_app_ids.clone();
                ctx.show_viewport_immediate(viewport_id, builder, move |ctx, _class| {
                    egui::CentralPanel::default()
                        .frame(egui::Frame::NONE.fill(egui::Color32::BLACK))
                        .show(ctx, |ui| {
                            ui.centered_and_justified(|ui| {
                                ui.colored_label(
                                    egui::Color32::WHITE,
                                    format!(
                                        "BasanCorp ExtendScreen — Projecting {} app(s)",
                                        apps.len()
                                    ),
                                );
                            });
                        });
                });
            }
        }
    }
}

impl ExtendScreenApp {
    fn draw_main(&mut self, ui: &mut egui::Ui) {
        if let Some(d) = self.displays.first() {
            ui.colored_label(
                GOLD,
                format!("{} ({}x{})", d.name, d.width, d.height),
            );
        } else {
            ui.colored_label(GOLD, "No Extend Display");
        }

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.button("⚙ Settings").clicked() {
                self.page = Page::Settings;
            }
            if ui.button("↻ Refresh").clicked() {
                self.refresh();
            }
        });

        ui.add_space(12.0);
        ui.label(egui::RichText::new("Application IDs").strong().size(15.0));
        ui.add_space(6.0);

        // Dashed-style browse box
        let browse_btn = egui::Button::new(
            egui::RichText::new("+ Browse Application ID\nor drag and drop an .app here")
                .color(GOLD),
        )
        .fill(CARD_BG)
        .stroke(egui::Stroke::new(1.0, GOLD))
        .min_size(egui::vec2(ui.available_width(), 56.0));

        if ui.add(browse_btn).clicked() {
            self.refresh();
            self.page = Page::SelectApp;
        }

        ui.add_space(10.0);

        // Registered App Cards Grid
        let mut to_remove: Option<String> = None;
        egui::ScrollArea::vertical().max_height(240.0).show(ui, |ui| {
            if self.config.registered_app_ids.is_empty() {
                ui.weak("No applications registered yet.");
            } else {
                egui::Grid::new("app_cards_grid")
                    .spacing([8.0, 8.0])
                    .show(ui, |ui| {
                        for (idx, id) in self.config.registered_app_ids.iter().enumerate() {
                            let name = Self::app_display_name(id);
                            egui::Frame::NONE
                                .fill(CARD_BG)
                                .corner_radius(6.0)
                                .inner_margin(egui::Margin::same(8))
                                .show(ui, |ui| {
                                    ui.set_min_size(egui::vec2(96.0, 56.0));
                                    ui.horizontal(|ui| {
                                        ui.label(egui::RichText::new(name).strong());
                                        if ui.small_button("×").clicked() {
                                            to_remove = Some(id.clone());
                                        }
                                    });
                                });
                            if (idx + 1) % 3 == 0 {
                                ui.end_row();
                            }
                        }
                    });
            }
        });

        if let Some(id) = to_remove {
            self.config.registered_app_ids.retain(|x| x != &id);
            let _ = self.config.save(&config_path());
        }

        ui.add_space(12.0);
        let is_playing = matches!(self.state, AppState::Playing { .. });
        let target_id = self.displays.first().map(|d| d.id).unwrap_or(0);

        let play_btn = egui::Button::new(
            egui::RichText::new(if is_playing { "⏹ Stop" } else { "▶ Play" })
                .color(egui::Color32::BLACK)
                .strong(),
        )
        .fill(GOLD)
        .min_size(egui::vec2(ui.available_width(), 36.0));

        if ui.add(play_btn).clicked() {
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

        if let Some(err) = &self.last_error {
            ui.add_space(6.0);
            ui.colored_label(egui::Color32::LIGHT_RED, err);
            #[cfg(target_os = "macos")]
            if err.contains("Screen Recording") {
                if ui.button("Open Screen Recording Settings").clicked() {
                    let _ = std::process::Command::new("open")
                        .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture")
                        .spawn();
                }
            }
        }
    }

    fn draw_select_app(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if ui.button("← Back").clicked() {
                self.page = Page::Main;
            }
            ui.label(egui::RichText::new("Select an application").strong().size(15.0));
        });
        ui.add_space(8.0);

        egui::ScrollArea::vertical().show(ui, |ui| {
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
    }

    fn draw_settings(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if ui.button("← Back").clicked() {
                let _ = self.config.save(&config_path());
                self.page = Page::Main;
            }
            ui.colored_label(GOLD, egui::RichText::new("Settings").strong().size(15.0));
        });
        ui.add_space(12.0);
        ui.label(egui::RichText::new("Frame size").strong());
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label("Width (px)");
            ui.add(egui::DragValue::new(&mut self.config.frame_size.width).range(320..=3840));
            ui.label("Height (px)");
            ui.add(egui::DragValue::new(&mut self.config.frame_size.height).range(240..=2160));
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([360.0, 560.0]),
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
