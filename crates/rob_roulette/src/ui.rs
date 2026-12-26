use crate::model::{pocket_color, RouletteColor, RouletteTracker};
use egui::Color32;
use std::path::Path;

#[derive(Debug)]
pub struct RouletteUiState {
    pub pocket_input: u8,
    pub io_path: String,
    pub status_message: Option<String>,
}

impl Default for RouletteUiState {
    fn default() -> Self {
        Self {
            pocket_input: 1,
            io_path: String::new(),
            status_message: None,
        }
    }
}

fn color_badge(color: RouletteColor) -> Color32 {
    match color {
        RouletteColor::Red => Color32::from_rgb(239, 68, 68),
        RouletteColor::Black => Color32::from_rgb(148, 163, 184),
        RouletteColor::Green => Color32::from_rgb(34, 197, 94),
    }
}

/// Render the roulette statistics dashboard.
pub fn render_roulette_panel(
    ui: &mut egui::Ui,
    tracker: &mut RouletteTracker,
    state: &mut RouletteUiState,
) {
    ui.label(
        egui::RichText::new(
            "Statistical Note: Each spin is independent. Observed frequencies and streaks describe past outcomes only and cannot predict future random spins.",
        )
        .small()
        .color(Color32::from_rgb(148, 163, 184)),
    );

    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.label("Pocket (0-36):");
        ui.add(egui::DragValue::new(&mut state.pocket_input).range(0..=36));
        if ui.button("Record Pocket").clicked() {
            let _ = tracker.record_spin(state.pocket_input);
        }
        ui.separator();
        if ui.button("+ Red (1)").clicked() {
            let _ = tracker.record_spin(1);
        }
        if ui.button("+ Black (2)").clicked() {
            let _ = tracker.record_spin(2);
        }
        if ui.button("+ Green (0)").clicked() {
            let _ = tracker.record_spin(0);
        }
        if ui.button("Clear").clicked() {
            tracker.clear();
        }
    });

    ui.horizontal(|ui| {
        ui.label("History JSON:");
        ui.text_edit_singleline(&mut state.io_path);
        if ui.button("Import").clicked() && !state.io_path.trim().is_empty() {
            match RouletteTracker::load_from_json(Path::new(state.io_path.trim())) {
                Ok(loaded) => {
                    *tracker = loaded;
                    state.status_message = Some("Imported roulette history.".into());
                }
                Err(err) => {
                    state.status_message = Some(format!("Import failed: {err}"));
                }
            }
        }
        if ui.button("Export").clicked() && !state.io_path.trim().is_empty() {
            match tracker.save_to_json(Path::new(state.io_path.trim())) {
                Ok(()) => state.status_message = Some("Exported roulette history.".into()),
                Err(err) => state.status_message = Some(format!("Export failed: {err}")),
            }
        }
    });

    if let Some(msg) = &state.status_message {
        ui.label(egui::RichText::new(msg).small().color(Color32::from_rgb(148, 163, 184)));
    }

    let stats = tracker.compute_stats();
    ui.separator();
    ui.strong(format!("Observed Distribution ({} spins)", stats.total_spins));

    let labels = [RouletteColor::Red, RouletteColor::Black, RouletteColor::Green];
    egui::Grid::new("roulette_freq_grid")
        .striped(true)
        .min_col_width(85.0)
        .show(ui, |ui| {
            ui.strong("Outcome");
            ui.strong("Count");
            ui.strong("Observed %");
            ui.strong("Baseline %");
            ui.end_row();

            for (idx, color) in labels.iter().enumerate() {
                ui.label(egui::RichText::new(color.label()).color(color_badge(*color)));
                ui.label(format!("{}", stats.color_counts[idx]));
                ui.label(format!("{:.2}%", stats.color_pcts[idx]));
                ui.label(format!("{:.2}%", stats.theoretical_pcts[idx]));
                ui.end_row();
            }
        });

    ui.add_space(4.0);
    ui.horizontal(|ui| {
        if let Some((c, len)) = stats.current_streak {
            ui.label(format!("Current streak: {} x{}", c.label(), len));
        }
        if let Some((c, len)) = stats.longest_streak {
            ui.separator();
            ui.label(format!("Longest streak: {} x{}", c.label(), len));
        }
    });

    if !tracker.spins.is_empty() {
        ui.separator();
        ui.label("Recent Outcomes (newest right):");
        ui.horizontal_wrapped(|ui| {
            let start = tracker.spins.len().saturating_sub(20);
            for &p in &tracker.spins[start..] {
                let c = pocket_color(p).unwrap_or(RouletteColor::Black);
                ui.label(
                    egui::RichText::new(format!("{p}"))
                        .color(color_badge(c))
                        .strong(),
                );
            }
        });
    }
}
