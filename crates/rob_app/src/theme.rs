use egui::{Color32, Rounding, Stroke, Visuals};
use rob_core::RgbaColor;

fn to_color32(c: RgbaColor) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r, c.g, c.b, c.a)
}

/// Apply the modern dark companion theme with customizable accent and window background colors.
pub fn apply_dark_theme(ctx: &egui::Context, accent: RgbaColor, menu_bg: RgbaColor) {
    let mut visuals = Visuals::dark();
    let accent32 = to_color32(accent);
    let bg32 = to_color32(menu_bg);

    visuals.window_fill = bg32;
    visuals.panel_fill = Color32::from_rgb(11, 15, 23);
    visuals.faint_bg_color = Color32::from_rgb(20, 28, 44);
    visuals.extreme_bg_color = Color32::from_rgb(8, 11, 18);

    visuals.window_rounding = Rounding::same(10.0);
    visuals.menu_rounding = Rounding::same(8.0);
    visuals.window_stroke = Stroke::new(1.0, Color32::from_rgb(30, 41, 59));

    visuals.widgets.noninteractive.bg_fill = bg32;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(30, 41, 59));
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, Color32::from_rgb(203, 213, 225));

    visuals.widgets.inactive.bg_fill = Color32::from_rgb(30, 41, 59);
    visuals.widgets.inactive.rounding = Rounding::same(6.0);
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(51, 65, 85);
    visuals.widgets.hovered.rounding = Rounding::same(6.0);
    visuals.widgets.active.bg_fill = accent32;
    visuals.widgets.active.rounding = Rounding::same(6.0);

    visuals.selection.bg_fill =
        Color32::from_rgba_unmultiplied(accent.r, accent.g, accent.b, 70);
    visuals.selection.stroke = Stroke::new(1.0, accent32);

    ctx.set_visuals(visuals);
}
