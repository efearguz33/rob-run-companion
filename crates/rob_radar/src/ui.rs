use crate::model::{project_blips, RadarState, TeamRole};
use egui::{Align2, Color32, FontId, Pos2, Sense, Stroke, Vec2 as EguiVec2};
use rob_core::{RadarConfig, RgbaColor};

fn to_color32(c: RgbaColor) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r, c.g, c.b, c.a)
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

/// Render the real-time player radar canvas and optional player information table.
pub fn render_radar_panel(
    ui: &mut egui::Ui,
    state: &mut RadarState,
    cfg: &mut RadarConfig,
    show_player_info: bool,
) {
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(format!("Source: {}", state.snapshot.source_label))
                .small()
                .color(Color32::from_rgb(148, 163, 184)),
        );
        ui.checkbox(&mut cfg.use_simulated_feed, "Simulated Feed");
    });

    if !cfg.use_simulated_feed {
        ui.horizontal(|ui| {
            ui.label("Export JSON:");
            if state.telemetry_path_input.is_empty() {
                if let Some(p) = &cfg.telemetry_path {
                    state.telemetry_path_input = p.clone();
                }
            }
            ui.text_edit_singleline(&mut state.telemetry_path_input);
            if ui.button("Apply").clicked() {
                cfg.telemetry_path = Some(state.telemetry_path_input.trim().to_string());
            }
        });
    }

    if let Some(err) = &state.last_error {
        ui.colored_label(Color32::from_rgb(248, 113, 113), format!("Feed error: {err}"));
    }

    ui.add_space(6.0);

    let size = cfg.size.clamp(140.0, 520.0);
    let (rect, _response) = ui.allocate_exact_size(EguiVec2::splat(size), Sense::hover());
    let painter = ui.painter_at(rect);
    let center = rect.center();
    let radius = size * 0.48;

    painter.circle_filled(center, radius, to_color32(cfg.background_color));
    painter.circle_stroke(center, radius, Stroke::new(1.5, to_color32(cfg.grid_color)));

    if cfg.show_grid {
        let grid_stroke = Stroke::new(1.0, to_color32(cfg.grid_color));
        for frac in [0.33_f32, 0.66_f32] {
            painter.circle_stroke(center, radius * frac, grid_stroke);
        }
        painter.line_segment(
            [Pos2::new(center.x - radius, center.y), Pos2::new(center.x + radius, center.y)],
            grid_stroke,
        );
        painter.line_segment(
            [Pos2::new(center.x, center.y - radius), Pos2::new(center.x, center.y + radius)],
            grid_stroke,
        );
    }

    // Local player marker at center
    let local_color = to_color32(cfg.player_color);
    painter.circle_filled(center, 5.5, local_color);

    let heading_angle = if cfg.rotate_with_player {
        -std::f32::consts::FRAC_PI_2
    } else {
        state.snapshot.local_player.heading_rad
    };
    let dir_end = Pos2::new(
        center.x + heading_angle.cos() * 18.0,
        center.y + heading_angle.sin() * 18.0,
    );
    painter.line_segment([center, dir_end], Stroke::new(2.0, local_color));

    let blips = project_blips(&state.snapshot, cfg);
    for blip in &blips {
        let pos = Pos2::new(
            center.x + blip.normalized_pos.x * (radius - 10.0),
            center.y + blip.normalized_pos.y * (radius - 10.0),
        );
        let color = match blip.role {
            TeamRole::Local => to_color32(cfg.player_color),
            TeamRole::Ally => to_color32(cfg.ally_color),
            TeamRole::Neutral => to_color32(cfg.neutral_color),
            TeamRole::Opponent => to_color32(cfg.target_color),
        };
        let blip_radius = if blip.in_range { 5.0 } else { 3.5 };
        painter.circle_filled(pos, blip_radius, color);
        if !blip.in_range {
            painter.circle_stroke(pos, blip_radius + 2.0, Stroke::new(1.0, color));
        }

        if show_player_info {
            let mut label_parts = Vec::new();
            if cfg.show_names {
                if let Some(name) = &blip.name {
                    label_parts.push(name.clone());
                }
            }
            if cfg.show_distances {
                label_parts.push(format!("{:.0}m", blip.distance));
            }
            if !label_parts.is_empty() {
                painter.text(
                    Pos2::new(pos.x, pos.y - 10.0),
                    Align2::CENTER_BOTTOM,
                    label_parts.join(" · "),
                    FontId::proportional(11.0),
                    Color32::from_rgb(226, 232, 240),
                );
            }
        }
    }

    if show_player_info && !blips.is_empty() {
        ui.add_space(6.0);
        egui::CollapsingHeader::new("Player Information")
            .default_open(true)
            .show(ui, |ui| {
                egui::Grid::new("radar_player_info_grid")
                    .striped(true)
                    .min_col_width(75.0)
                    .show(ui, |ui| {
                        ui.strong("Player");
                        ui.strong("Role");
                        ui.strong("Distance");
                        ui.end_row();
                        for blip in &blips {
                            ui.label(blip.name.as_deref().unwrap_or(&blip.id));
                            ui.label(format!("{:?}", blip.role));
                            ui.label(format!("{:.1} m", blip.distance));
                            ui.end_row();
                        }
                    });
            });
    }

    ui.add_space(6.0);
    egui::CollapsingHeader::new("Radar Settings")
        .default_open(false)
        .show(ui, |ui| {
            ui.add(egui::Slider::new(&mut cfg.size, 140.0..=520.0).text("Size (px)"));
            ui.add(egui::Slider::new(&mut cfg.max_range, 30.0..=500.0).text("Max Range (m)"));
            ui.horizontal(|ui| {
                ui.label("Window Pos:");
                ui.add(egui::DragValue::new(&mut cfg.position[0]).prefix("X: "));
                ui.add(egui::DragValue::new(&mut cfg.position[1]).prefix("Y: "));
            });
            ui.horizontal(|ui| {
                ui.checkbox(&mut cfg.show_names, "Names");
                ui.checkbox(&mut cfg.show_distances, "Distances");
                ui.checkbox(&mut cfg.show_grid, "Grid");
                ui.checkbox(&mut cfg.rotate_with_player, "Rotate");
            });
            ui.separator();
            color_edit_rgba(ui, "Local Player", &mut cfg.player_color);
            color_edit_rgba(ui, "Ally", &mut cfg.ally_color);
            color_edit_rgba(ui, "Neutral", &mut cfg.neutral_color);
            color_edit_rgba(ui, "Opponent", &mut cfg.target_color);
            color_edit_rgba(ui, "Background", &mut cfg.background_color);
            color_edit_rgba(ui, "Grid", &mut cfg.grid_color);
        });
}
