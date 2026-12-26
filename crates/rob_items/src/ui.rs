use crate::model::{EquipmentCategory, ItemDatabase};
use egui::Color32;
use rob_core::Rarity;
use std::path::Path;

#[derive(Debug, Default)]
pub struct ItemsState {
    pub search_query: String,
    pub category_filter: Option<EquipmentCategory>,
    pub rarity_filter: Option<Rarity>,
    pub selected_item_id: Option<String>,
    pub import_path: String,
    pub status_message: Option<String>,
}

fn rarity_color32(r: Rarity) -> Color32 {
    let c = r.color();
    Color32::from_rgb(c.r, c.g, c.b)
}

/// Render the searchable equipment viewer and/or item information card.
pub fn render_items_panel(
    ui: &mut egui::Ui,
    state: &mut ItemsState,
    db: &mut ItemDatabase,
    show_equipment_viewer: bool,
    show_item_info: bool,
) {
    ui.horizontal(|ui| {
        ui.label("Search:");
        ui.text_edit_singleline(&mut state.search_query);
        if ui.button("Clear").clicked() {
            state.search_query.clear();
            state.category_filter = None;
            state.rarity_filter = None;
        }
    });

    ui.horizontal(|ui| {
        egui::ComboBox::from_label("Category")
            .selected_text(
                state
                    .category_filter
                    .map_or("All".to_string(), |c| c.label().to_string()),
            )
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut state.category_filter, None, "All");
                for cat in EquipmentCategory::ALL {
                    ui.selectable_value(&mut state.category_filter, Some(cat), cat.label());
                }
            });

        egui::ComboBox::from_label("Rarity")
            .selected_text(
                state
                    .rarity_filter
                    .map_or("All".to_string(), |r| r.label().to_string()),
            )
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut state.rarity_filter, None, "All");
                for r in Rarity::ALL {
                    ui.selectable_value(&mut state.rarity_filter, Some(r), r.label());
                }
            });
    });

    ui.horizontal(|ui| {
        ui.label("Import JSON:");
        ui.text_edit_singleline(&mut state.import_path);
        if ui.button("Load").clicked() && !state.import_path.trim().is_empty() {
            match ItemDatabase::load_from_json(Path::new(state.import_path.trim())) {
                Ok(loaded) => {
                    let count = loaded.items.len();
                    *db = loaded;
                    state.status_message = Some(format!("Loaded {count} items."));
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

    ui.separator();

    let results = db.search(
        &state.search_query,
        state.category_filter,
        state.rarity_filter,
    );
    if show_equipment_viewer {
        ui.label(
            egui::RichText::new(format!("Showing {} item(s)", results.len()))
                .small()
                .color(Color32::from_rgb(148, 163, 184)),
        );

        egui::ScrollArea::vertical()
            .max_height(220.0)
            .show(ui, |ui| {
                for item in &results {
                    let is_selected = state.selected_item_id.as_deref() == Some(item.id.as_str());
                    let badge = egui::RichText::new(format!("[{}]", item.rarity.label()))
                        .color(rarity_color32(item.rarity))
                        .strong();
                    ui.horizontal(|ui| {
                        if ui.selectable_label(is_selected, &item.name).clicked() {
                            state.selected_item_id = Some(item.id.clone());
                        }
                        ui.label(badge);
                        ui.label(
                            egui::RichText::new(item.category.label())
                                .small()
                                .color(Color32::from_rgb(148, 163, 184)),
                        );
                    });
                }
            });
    }

    if show_item_info {
        let fallback_id = results.first().map(|i| i.id.clone());
        let active_id = state.selected_item_id.as_ref().or(fallback_id.as_ref());
        if let Some(selected_id) = active_id {
            if let Some(item) = db.items.iter().find(|i| &i.id == selected_id) {
                ui.separator();
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.heading(&item.name);
                        ui.label(
                            egui::RichText::new(item.rarity.label())
                                .color(rarity_color32(item.rarity))
                                .strong(),
                        );
                    });
                    ui.label(&item.description);
                    ui.horizontal(|ui| {
                        ui.label(format!("Category: {}", item.category));
                        ui.label(format!("Value: {} cr", item.value_credits));
                        ui.label(format!("Weight: {:.2} kg", item.weight_kg));
                    });
                    if !item.stats.is_empty() {
                        ui.horizontal_wrapped(|ui| {
                            for (k, v) in &item.stats {
                                ui.label(
                                    egui::RichText::new(format!("{k}: {v}"))
                                        .small()
                                        .color(Color32::from_rgb(203, 213, 225)),
                                );
                            }
                        });
                    }
                });
            }
        }
    }
}
