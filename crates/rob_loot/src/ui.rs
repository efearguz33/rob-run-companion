use crate::model::{LootDatabase, OpeningRecord};
use egui::Color32;
use rob_core::Rarity;
use std::path::Path;

#[derive(Debug)]
pub struct LootState {
    pub selected_crate_id: String,
    pub log_item_name: String,
    pub log_rarity: Rarity,
    pub log_note: String,
    pub import_path: String,
    pub status_message: Option<String>,
}

impl Default for LootState {
    fn default() -> Self {
        Self {
            selected_crate_id: "crate_street_supply".into(),
            log_item_name: String::new(),
            log_rarity: Rarity::Common,
            log_note: String::new(),
            import_path: String::new(),
            status_message: None,
        }
    }
}

fn rarity_color(r: Rarity) -> Color32 {
    let c = r.color();
    Color32::from_rgb(c.r, c.g, c.b)
}

/// Render the loot database and/or historical crate opening statistics panel.
pub fn render_loot_panel(
    ui: &mut egui::Ui,
    state: &mut LootState,
    db: &mut LootDatabase,
    show_database: bool,
    show_stats: bool,
) {
    ui.label(
        egui::RichText::new(
            "Note: Displays documented drop tables and user-logged history only. Unrevealed random crate outcomes cannot be known or predicted.",
        )
        .small()
        .color(Color32::from_rgb(148, 163, 184)),
    );

    ui.add_space(4.0);

    ui.horizontal(|ui| {
        ui.label("Import JSON:");
        ui.text_edit_singleline(&mut state.import_path);
        if ui.button("Load").clicked() && !state.import_path.trim().is_empty() {
            match LootDatabase::load_from_json(Path::new(state.import_path.trim())) {
                Ok(loaded) => {
                    *db = loaded;
                    if let Some(first) = db.crates.first() {
                        state.selected_crate_id = first.id.clone();
                    }
                    state.status_message = Some("Loaded loot database.".into());
                }
                Err(err) => {
                    state.status_message = Some(format!("Import failed: {err}"));
                }
            }
        }
    });

    if let Some(msg) = &state.status_message {
        ui.label(egui::RichText::new(msg).small().color(Color32::from_rgb(148, 163, 184)));
    }

    let selected_name = db
        .crates
        .iter()
        .find(|c| c.id == state.selected_crate_id)
        .map_or("Select Crate", |c| c.name.as_str())
        .to_string();

    egui::ComboBox::from_label("Crate Type")
        .selected_text(selected_name)
        .show_ui(ui, |ui| {
            for crate_item in &db.crates {
                ui.selectable_value(
                    &mut state.selected_crate_id,
                    crate_item.id.clone(),
                    &crate_item.name,
                );
            }
        });

    if let Some(crate_info) = db
        .crates
        .iter()
        .find(|c| c.id == state.selected_crate_id)
        .cloned()
    {
        ui.label(&crate_info.description);
        if let Some(cost) = crate_info.cost_credits {
            ui.label(format!("Cost: {cost} credits"));
        }

        if show_database {
            ui.separator();
            ui.strong("Possible Rewards (Loot Database)");
            egui::Grid::new("loot_drops_grid")
                .striped(true)
                .min_col_width(90.0)
                .show(ui, |ui| {
                    ui.strong("Item");
                    ui.strong("Rarity");
                    ui.strong("Rate");
                    ui.strong("Notes");
                    ui.end_row();

                    for drop in &crate_info.drops {
                        ui.label(&drop.item_name);
                        ui.label(
                            egui::RichText::new(drop.rarity.label())
                                .color(rarity_color(drop.rarity)),
                        );
                        let rate_text = match (drop.reliable_data, drop.drop_chance_pct) {
                            (true, Some(pct)) => format!("{pct:.2}%"),
                            _ => "Unverified".to_string(),
                        };
                        ui.label(rate_text);
                        ui.label(&drop.notes);
                        ui.end_row();
                    }
                });
        }

        if show_stats {
            ui.separator();
            ui.strong("Log Observed Opening");
            ui.horizontal(|ui| {
                ui.label("Item:");
                ui.text_edit_singleline(&mut state.log_item_name);
                egui::ComboBox::from_id_salt("loot_log_rarity")
                    .selected_text(state.log_rarity.label())
                    .show_ui(ui, |ui| {
                        for r in Rarity::ALL {
                            ui.selectable_value(&mut state.log_rarity, r, r.label());
                        }
                    });
                if ui.button("Record").clicked() && !state.log_item_name.trim().is_empty() {
                    db.record_opening(OpeningRecord {
                        crate_id: crate_info.id.clone(),
                        item_name: state.log_item_name.trim().to_string(),
                        rarity: state.log_rarity,
                        session_note: state.log_note.trim().to_string(),
                    });
                    state.log_item_name.clear();
                    state.log_note.clear();
                }
            });

            let stats = db.stats_for_crate(&crate_info.id);
            ui.separator();
            ui.strong(format!("Historical Openings ({} total)", stats.total_openings));
            if stats.total_openings == 0 {
                ui.label("No openings recorded for this crate yet.");
            } else {
                for (rarity, count, pct) in &stats.by_rarity {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(format!("{:<10}", rarity.label()))
                                .color(rarity_color(*rarity)),
                        );
                        ui.label(format!("{count} ({pct:.1}%)"));
                    });
                }
            }
        }
    }
}
