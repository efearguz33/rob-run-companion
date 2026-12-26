use crate::model::{AimTrainerState, TargetKind};
use egui::{Color32, Pos2, Sense, Stroke, Vec2 as EguiVec2};
use rob_core::{AimConfig, RgbaColor, Vec2};

fn to_color32(c: RgbaColor) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r, c.g, c.b, c.a)
}

/// Render the independent aim-training sandbox and statistics.
pub fn render_aim_panel(
    ui: &mut egui::Ui,
    state: &mut AimTrainerState,
    cfg: &mut AimConfig,
    fov_enabled: bool,
) {
    ui.horizontal(|ui| {
        if ui
            .button(if state.running { "Pause" } else { "Start" })
            .clicked()
        {
            state.running = !state.running;
        }
        if ui.button("Reset").clicked() {
            state.reset(cfg);
        }
        ui.separator();
        ui.selectable_value(&mut state.mode, TargetKind::Flick, "Flick");
        ui.selectable_value(&mut state.mode, TargetKind::Tracking, "Tracking");
        if state.mode == TargetKind::Tracking {
            ui.checkbox(&mut state.smooth_tracking_assist, "Smooth Track");
        }
    });

    ui.horizontal(|ui| {
        ui.label(format!("Accuracy: {:.1}%", state.stats.accuracy_pct()));
        ui.separator();
        ui.label(format!("Avg Reaction: {:.0} ms", state.stats.avg_reaction_ms()));
        ui.separator();
        ui.label(format!(
            "Hits: {}/{}",
            state.stats.hits, state.stats.shots_fired
        ));
        if state.mode == TargetKind::Tracking {
            ui.separator();
            ui.label(format!("On-Target: {:.1}%", state.stats.tracking_pct()));
        }
    });

    let desired = EguiVec2::new(state.arena_size.x, state.arena_size.y);
    let (rect, response) = ui.allocate_exact_size(desired, Sense::click_and_drag());

    if let Some(hover) = response.hover_pos() {
        state.pointer_pos = Vec2::new(hover.x - rect.left(), hover.y - rect.top());
    }
    if response.clicked() {
        if let Some(pos) = response.interact_pointer_pos() {
            let local = Vec2::new(pos.x - rect.left(), pos.y - rect.top());
            state.handle_click(local, cfg);
        }
    }

    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 6.0, Color32::from_rgb(13, 17, 24));
    painter.rect_stroke(
        rect,
        6.0,
        Stroke::new(1.2, Color32::from_rgb(51, 65, 85)),
    );

    if fov_enabled && cfg.show_fov {
        painter.circle_stroke(
            rect.center(),
            cfg.fov_radius,
            Stroke::new(1.5, to_color32(cfg.fov_color)),
        );
    }

    let target_color = to_color32(cfg.target_color);
    for t in &state.targets {
        let p = Pos2::new(rect.left() + t.pos.x, rect.top() + t.pos.y);
        painter.circle_filled(p, t.radius, target_color);
        painter.circle_stroke(p, t.radius * 0.5, Stroke::new(1.5, Color32::WHITE));
    }

    // Crosshair
    let ch = Pos2::new(rect.left() + state.crosshair.x, rect.top() + state.crosshair.y);
    let ch_stroke = Stroke::new(1.8, Color32::from_rgb(56, 189, 248));
    painter.line_segment([Pos2::new(ch.x - 8.0, ch.y), Pos2::new(ch.x + 8.0, ch.y)], ch_stroke);
    painter.line_segment([Pos2::new(ch.x, ch.y - 8.0), Pos2::new(ch.x, ch.y + 8.0)], ch_stroke);

    ui.add_space(6.0);
    egui::CollapsingHeader::new("Aim Training Settings")
        .default_open(false)
        .show(ui, |ui| {
            ui.checkbox(&mut cfg.show_fov, "Show FOV Circle");
            ui.add(egui::Slider::new(&mut cfg.fov_radius, 20.0..=260.0).text("FOV Radius"));
            ui.add(
                egui::Slider::new(&mut cfg.tracking_smoothness, 0.02..=0.80)
                    .text("Tracking Smoothness"),
            );
            ui.add(egui::Slider::new(&mut cfg.target_speed, 20.0..=360.0).text("Target Speed"));
            ui.add(egui::Slider::new(&mut cfg.target_radius, 6.0..=30.0).text("Target Radius"));
            ui.add(egui::Slider::new(&mut cfg.max_targets, 1..=10).text("Flick Targets"));
        });
}
