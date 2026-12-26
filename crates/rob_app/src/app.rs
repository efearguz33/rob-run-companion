use crate::hotkeys::KeyBinding;
use crate::theme::apply_dark_theme;
use egui::{Color32, Pos2, RichText, Vec2 as EguiVec2};
use rob_aim::{render_aim_panel, AimTrainerState};
use rob_core::{AppConfig, ModuleId, PresetManager, RgbaColor};
use rob_items::{render_items_panel, ItemDatabase, ItemsState};
use rob_loot::{render_loot_panel, LootDatabase, LootState};
use rob_radar::{render_radar_panel, RadarState};
use rob_roulette::{render_roulette_panel, RouletteTracker, RouletteUiState};
use std::path::PathBuf;
use std::time::Instant;

const DEFAULT_CONFIG_PATH: &str = "config.toml";
const PRESETS_DIR: &str = "presets";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MenuTab {
    Modules,
    Settings,
    Presets,
}

fn color_edit_rgba(ui: &mut egui::Ui, label: &str, color: &mut RgbaColor) {
    let mut arr = color.to_array();
    ui.horizontal(|ui| {
        if ui.color_edit_button_srgba_unmultiplied(&mut arr).changed() {
            *color = RgbaColor::new(arr[0], arr[1], arr[2], arr[3]);
        }
        ui.label(label);
    });
}

pub struct RobCompanionApp {
    config: AppConfig,
    config_path: PathBuf,
    preset_manager: PresetManager,
    available_presets: Vec<String>,
    new_preset_name: String,
    active_tab: MenuTab,
    status_banner: Option<String>,
    started_at: Instant,

    radar_state: RadarState,
    items_db: ItemDatabase,
    items_state: ItemsState,
    loot_db: LootDatabase,
    loot_state: LootState,
    aim_state: AimTrainerState,
    roulette_tracker: RouletteTracker,
    roulette_state: RouletteUiState,

    last_frame: Instant,
}

impl RobCompanionApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let config_path = PathBuf::from(DEFAULT_CONFIG_PATH);
        let config = if config_path.exists() {
            AppConfig::load_from_file(&config_path).unwrap_or_default()
        } else {
            AppConfig::default()
        };

        apply_dark_theme(
            &cc.egui_ctx,
            config.general.accent_color,
            config.general.menu_bg_color,
        );

        let preset_manager = PresetManager::new(PRESETS_DIR);
        let available_presets = preset_manager.list_presets().unwrap_or_default();

        let items_db = config
            .data
            .items_path
            .as_deref()
            .filter(|p| !p.is_empty())
            .and_then(|p| ItemDatabase::load_from_json(std::path::Path::new(p)).ok())
            .unwrap_or_default();

        let loot_db = config
            .data
            .loot_path
            .as_deref()
            .filter(|p| !p.is_empty())
            .and_then(|p| LootDatabase::load_from_json(std::path::Path::new(p)).ok())
            .unwrap_or_default();

        let roulette_tracker = config
            .data
            .roulette_history_path
            .as_deref()
            .filter(|p| !p.is_empty())
            .and_then(|p| RouletteTracker::load_from_json(std::path::Path::new(p)).ok())
            .unwrap_or_default();

        let mut aim_state = AimTrainerState::default();
        aim_state.reset(&config.aim);

        let now = Instant::now();
        Self {
            config,
            config_path,
            preset_manager,
            available_presets,
            new_preset_name: String::new(),
            active_tab: MenuTab::Modules,
            status_banner: Some("Companion ready. Launch ROB RUN whenever ready.".into()),
            started_at: now,
            radar_state: RadarState::default(),
            items_db,
            items_state: ItemsState::default(),
            loot_db,
            loot_state: LootState::default(),
            aim_state,
            roulette_tracker,
            roulette_state: RouletteUiState::default(),
            last_frame: now,
        }
    }

    fn process_hotkeys(&mut self, ctx: &egui::Context) {
        if ctx.wants_keyboard_input() {
            return;
        }
        ctx.input(|input| {
            // HOME key (or configured toggle_menu key) always toggles the companion menu.
            let menu_pressed = KeyBinding::parse(&self.config.hotkeys.toggle_menu)
                .map_or_else(|| input.key_pressed(egui::Key::Home), |b| b.is_pressed(input));
            if menu_pressed {
                self.config.general.menu_visible = !self.config.general.menu_visible;
            }

            let bindings = [
                (&self.config.hotkeys.toggle_radar, ModuleId::PlayerRadar),
                (&self.config.hotkeys.toggle_player_info, ModuleId::PlayerInfo),
                (&self.config.hotkeys.toggle_items, ModuleId::EquipmentViewer),
                (&self.config.hotkeys.toggle_loot, ModuleId::LootDatabase),
                (&self.config.hotkeys.toggle_aim, ModuleId::AimTraining),
                (&self.config.hotkeys.toggle_roulette, ModuleId::RouletteStats),
            ];
            for (spec, module) in bindings {
                if let Some(binding) = KeyBinding::parse(spec) {
                    if binding.is_pressed(input) {
                        self.config.modules.toggle(module);
                    }
                }
            }

            if let Some(reset_zoom) = KeyBinding::parse(&self.config.hotkeys.reset_radar_zoom) {
                if reset_zoom.is_pressed(input) {
                    self.config.radar.max_range = 150.0;
                }
            }

            if let Some(cycle) = KeyBinding::parse(&self.config.hotkeys.cycle_preset) {
                if cycle.is_pressed(input) && !self.available_presets.is_empty() {
                    let current_idx = self
                        .available_presets
                        .iter()
                        .position(|p| p == &self.config.general.active_preset)
                        .unwrap_or(0);
                    let next_idx = (current_idx + 1) % self.available_presets.len();
                    let next_name = self.available_presets[next_idx].clone();
                    if let Ok(loaded) = self.preset_manager.load_preset(&next_name) {
                        self.config = loaded;
                        self.status_banner = Some(format!("Loaded preset '{next_name}'"));
                    }
                }
            }
        });
    }

    fn render_status_bar(&mut self, ctx: &egui::Context) {
        let uptime_secs = self.started_at.elapsed().as_secs();
        let mins = uptime_secs / 60;
        let secs = uptime_secs % 60;

        egui::TopBottomPanel::top("companion_status_bar").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new("● RUNNING")
                        .color(Color32::from_rgb(74, 222, 128))
                        .strong(),
                );
                ui.separator();
                ui.label(
                    RichText::new("ROB RUN Companion")
                        .color(Color32::from_rgb(
                            self.config.general.accent_color.r,
                            self.config.general.accent_color.g,
                            self.config.general.accent_color.b,
                        ))
                        .strong(),
                );
                ui.label(
                    RichText::new(format!(
                        "Standalone · Uptime {mins:02}:{secs:02} · Press {} to {} menu",
                        self.config.hotkeys.toggle_menu,
                        if self.config.general.menu_visible {
                            "hide"
                        } else {
                            "show"
                        }
                    ))
                    .small()
                    .color(Color32::from_rgb(148, 163, 184)),
                );

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .button(if self.config.general.menu_visible {
                            "Hide Menu (HOME)"
                        } else {
                            "Open Menu (HOME)"
                        })
                        .clicked()
                    {
                        self.config.general.menu_visible = !self.config.general.menu_visible;
                    }
                });
            });
        });
    }

    fn render_companion_menu(&mut self, ctx: &egui::Context) {
        let anim_time = if self.config.general.animations_enabled {
            0.18 / self.config.general.animation_speed.max(0.1)
        } else {
            0.0
        };
        let alpha = ctx.animate_bool_with_time(
            egui::Id::new("companion_menu_alpha"),
            self.config.general.menu_visible,
            anim_time,
        );
        if alpha <= 0.01 {
            return;
        }

        let mut open = self.config.general.menu_visible;
        let default_pos = Pos2::new(
            self.config.general.menu_pos[0],
            self.config.general.menu_pos[1],
        );
        let default_size = EguiVec2::new(
            self.config.general.menu_size[0],
            self.config.general.menu_size[1],
        );

        let window_resp = egui::Window::new("ROB RUN Companion Menu")
            .open(&mut open)
            .default_pos(default_pos)
            .default_size(default_size)
            .min_width(480.0)
            .min_height(360.0)
            .resizable(true)
            .show(ctx, |ui| {
                ui.set_opacity(alpha);

                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.active_tab, MenuTab::Modules, "Feature Toggles");
                    ui.selectable_value(&mut self.active_tab, MenuTab::Settings, "Settings");
                    ui.selectable_value(&mut self.active_tab, MenuTab::Presets, "Presets");
                });

                if let Some(msg) = &self.status_banner {
                    ui.label(
                        RichText::new(msg)
                            .small()
                            .color(Color32::from_rgb(148, 163, 184)),
                    );
                }
                ui.separator();

                egui::ScrollArea::vertical().show(ui, |ui| match self.active_tab {
                    MenuTab::Modules => self.render_modules_tab(ui),
                    MenuTab::Settings => self.render_settings_tab(ui),
                    MenuTab::Presets => self.render_presets_tab(ui),
                });
            });

        self.config.general.menu_visible = open;
        if let Some(inner) = window_resp {
            let rect = inner.response.rect;
            self.config.general.menu_pos = [rect.left(), rect.top()];
            self.config.general.menu_size = [rect.width(), rect.height()];
        }
    }

    fn render_modules_tab(&mut self, ui: &mut egui::Ui) {
        ui.strong("Module & Feature Switches");
        ui.add_space(4.0);

        egui::Grid::new("feature_toggles_grid")
            .striped(true)
            .num_columns(2)
            .min_col_width(220.0)
            .show(ui, |ui| {
                for module in ModuleId::ALL {
                    let enabled = self.config.modules.is_enabled(module);
                    ui.label(module.label());
                    let label = if enabled { "ON" } else { "OFF" };
                    let fill = if enabled {
                        Color32::from_rgb(22, 163, 74)
                    } else {
                        Color32::from_rgb(51, 65, 85)
                    };
                    if ui.add(egui::Button::new(label).fill(fill).min_size(EguiVec2::new(64.0, 22.0))).clicked() {
                        self.config.modules.toggle(module);
                    }
                    ui.end_row();
                }
            });
    }

    fn render_settings_tab(&mut self, ui: &mut egui::Ui) {
        ui.strong("Interface & Startup");
        ui.add(egui::Slider::new(&mut self.config.general.ui_scale, 0.75..=1.5).text("UI Scale"));
        ui.checkbox(&mut self.config.general.animations_enabled, "Smooth Animations");
        ui.add(
            egui::Slider::new(&mut self.config.general.animation_speed, 0.2..=3.0)
                .text("Animation Speed"),
        );
        ui.checkbox(
            &mut self.config.general.keep_running_in_background,
            "Keep running in background when menu is hidden",
        );

        ui.separator();
        ui.strong("Customizable Colors");
        color_edit_rgba(ui, "Menu Accent", &mut self.config.general.accent_color);
        color_edit_rgba(ui, "Menu Background", &mut self.config.general.menu_bg_color);
        color_edit_rgba(ui, "Aim FOV Color", &mut self.config.aim.fov_color);
        color_edit_rgba(ui, "Aim Target Color", &mut self.config.aim.target_color);

        ui.separator();
        ui.strong("Custom Hotkeys");
        egui::Grid::new("settings_hotkey_grid")
            .num_columns(2)
            .show(ui, |ui| {
                ui.label("Toggle Menu");
                ui.text_edit_singleline(&mut self.config.hotkeys.toggle_menu);
                ui.end_row();

                ui.label("Toggle Player Radar");
                ui.text_edit_singleline(&mut self.config.hotkeys.toggle_radar);
                ui.end_row();

                ui.label("Toggle Player Info");
                ui.text_edit_singleline(&mut self.config.hotkeys.toggle_player_info);
                ui.end_row();

                ui.label("Toggle Equipment Viewer");
                ui.text_edit_singleline(&mut self.config.hotkeys.toggle_items);
                ui.end_row();

                ui.label("Toggle Loot Database");
                ui.text_edit_singleline(&mut self.config.hotkeys.toggle_loot);
                ui.end_row();

                ui.label("Toggle Aim Training");
                ui.text_edit_singleline(&mut self.config.hotkeys.toggle_aim);
                ui.end_row();

                ui.label("Toggle Roulette");
                ui.text_edit_singleline(&mut self.config.hotkeys.toggle_roulette);
                ui.end_row();

                ui.label("Reset Radar Zoom");
                ui.text_edit_singleline(&mut self.config.hotkeys.reset_radar_zoom);
                ui.end_row();

                ui.label("Cycle Preset");
                ui.text_edit_singleline(&mut self.config.hotkeys.cycle_preset);
                ui.end_row();
            });

        ui.separator();
        ui.horizontal(|ui| {
            if ui.button("Save Configuration").clicked() {
                match self.config.save_to_file(&self.config_path) {
                    Ok(()) => self.status_banner = Some("Saved config.toml".into()),
                    Err(err) => self.status_banner = Some(format!("Save failed: {err}")),
                }
            }
            if ui.button("Load Configuration").clicked() {
                match AppConfig::load_from_file(&self.config_path) {
                    Ok(loaded) => {
                        self.config = loaded;
                        self.status_banner = Some("Loaded config.toml".into());
                    }
                    Err(err) => self.status_banner = Some(format!("Load failed: {err}")),
                }
            }
            if ui.button("Restore Default Settings").clicked() {
                self.config.restore_defaults();
                self.aim_state.reset(&self.config.aim);
                self.status_banner = Some("Restored default settings.".into());
            }
        });
    }

    fn render_presets_tab(&mut self, ui: &mut egui::Ui) {
        ui.strong("Configuration Presets");
        ui.horizontal(|ui| {
            ui.text_edit_singleline(&mut self.new_preset_name);
            if ui.button("Save Preset").clicked() {
                let name = self.new_preset_name.trim().to_string();
                match self.preset_manager.save_preset(&name, &self.config) {
                    Ok(_) => {
                        self.available_presets =
                            self.preset_manager.list_presets().unwrap_or_default();
                        self.status_banner = Some(format!("Saved preset '{name}'"));
                        self.new_preset_name.clear();
                    }
                    Err(err) => self.status_banner = Some(format!("Preset error: {err}")),
                }
            }
        });

        ui.add_space(6.0);
        for preset in self.available_presets.clone() {
            let active = preset == self.config.general.active_preset;
            if ui.selectable_label(active, &preset).clicked() {
                match self.preset_manager.load_preset(&preset) {
                    Ok(loaded) => {
                        self.config = loaded;
                        self.status_banner = Some(format!("Loaded preset '{preset}'"));
                    }
                    Err(err) => self.status_banner = Some(format!("Load error: {err}")),
                }
            }
        }
    }
}

impl eframe::App for RobCompanionApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let now = Instant::now();
        let dt = now.duration_since(self.last_frame).as_secs_f32().min(0.1);
        self.last_frame = now;

        apply_dark_theme(
            ctx,
            self.config.general.accent_color,
            self.config.general.menu_bg_color,
        );
        ctx.set_pixels_per_point(self.config.general.ui_scale);
        self.process_hotkeys(ctx);

        if self.config.modules.player_radar || self.config.modules.player_info {
            self.radar_state.update(dt, &self.config.radar);
        }
        if self.config.modules.aim_training {
            self.aim_state.step(dt, &self.config.aim);
        }

        self.render_status_bar(ctx);
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.label(
                RichText::new(
                    "ROB RUN Companion · Standalone Process · Permitted Data & Simulations Only",
                )
                .small()
                .color(Color32::from_rgb(100, 116, 139)),
            );
        });

        self.render_companion_menu(ctx);

        let anim_time = if self.config.general.animations_enabled {
            0.2 / self.config.general.animation_speed.max(0.1)
        } else {
            0.0
        };

        let radar_active = self.config.modules.player_radar;
        let radar_alpha =
            ctx.animate_bool_with_time(egui::Id::new("win_radar_alpha"), radar_active, anim_time);
        if radar_alpha > 0.01 {
            let mut open = self.config.modules.player_radar;
            egui::Window::new("Player Radar")
                .open(&mut open)
                .default_pos(Pos2::new(
                    self.config.radar.position[0],
                    self.config.radar.position[1],
                ))
                .resizable(true)
                .show(ctx, |ui| {
                    ui.set_opacity(radar_alpha);
                    render_radar_panel(
                        ui,
                        &mut self.radar_state,
                        &mut self.config.radar,
                        self.config.modules.player_info,
                    );
                });
            self.config.modules.player_radar = open;
        }

        let items_active =
            self.config.modules.equipment_viewer || self.config.modules.item_info;
        let items_alpha =
            ctx.animate_bool_with_time(egui::Id::new("win_items_alpha"), items_active, anim_time);
        if items_alpha > 0.01 {
            let mut open = items_active;
            egui::Window::new("Items & Equipment")
                .open(&mut open)
                .default_pos(Pos2::new(360.0, 64.0))
                .default_width(420.0)
                .resizable(true)
                .show(ctx, |ui| {
                    ui.set_opacity(items_alpha);
                    render_items_panel(
                        ui,
                        &mut self.items_state,
                        &mut self.items_db,
                        self.config.modules.equipment_viewer,
                        self.config.modules.item_info,
                    );
                });
            if !open {
                self.config.modules.equipment_viewer = false;
                self.config.modules.item_info = false;
            }
        }

        let loot_active = self.config.modules.loot_database || self.config.modules.loot_stats;
        let loot_alpha =
            ctx.animate_bool_with_time(egui::Id::new("win_loot_alpha"), loot_active, anim_time);
        if loot_alpha > 0.01 {
            let mut open = loot_active;
            egui::Window::new("Loot Analysis")
                .open(&mut open)
                .default_pos(Pos2::new(810.0, 64.0))
                .default_width(460.0)
                .resizable(true)
                .show(ctx, |ui| {
                    ui.set_opacity(loot_alpha);
                    render_loot_panel(
                        ui,
                        &mut self.loot_state,
                        &mut self.loot_db,
                        self.config.modules.loot_database,
                        self.config.modules.loot_stats,
                    );
                });
            if !open {
                self.config.modules.loot_database = false;
                self.config.modules.loot_stats = false;
            }
        }

        let aim_alpha = ctx.animate_bool_with_time(
            egui::Id::new("win_aim_alpha"),
            self.config.modules.aim_training,
            anim_time,
        );
        if aim_alpha > 0.01 {
            let mut open = self.config.modules.aim_training;
            egui::Window::new("Aim Trainer")
                .open(&mut open)
                .default_pos(Pos2::new(24.0, 440.0))
                .resizable(true)
                .show(ctx, |ui| {
                    ui.set_opacity(aim_alpha);
                    render_aim_panel(
                        ui,
                        &mut self.aim_state,
                        &mut self.config.aim,
                        self.config.modules.fov_visualization,
                    );
                });
            self.config.modules.aim_training = open;
        }

        let roulette_alpha = ctx.animate_bool_with_time(
            egui::Id::new("win_roulette_alpha"),
            self.config.modules.roulette_stats,
            anim_time,
        );
        if roulette_alpha > 0.01 {
            let mut open = self.config.modules.roulette_stats;
            egui::Window::new("Roulette Statistics")
                .open(&mut open)
                .default_pos(Pos2::new(580.0, 440.0))
                .default_width(480.0)
                .resizable(true)
                .show(ctx, |ui| {
                    ui.set_opacity(roulette_alpha);
                    render_roulette_panel(
                        ui,
                        &mut self.roulette_tracker,
                        &mut self.roulette_state,
                    );
                });
            self.config.modules.roulette_stats = open;
        }

        if (self.config.modules.player_radar && self.config.radar.use_simulated_feed)
            || (self.config.modules.aim_training && self.aim_state.running)
        {
            ctx.request_repaint();
        }
    }
}
