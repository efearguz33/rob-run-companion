use rob_aim::{AimTrainerState, TargetKind};
use rob_core::{AppConfig, ModuleId, PresetManager, Rarity};
use rob_items::{EquipmentCategory, ItemDatabase};
use rob_loot::{LootDatabase, OpeningRecord};
use rob_radar::{project_blips, SimulatedTelemetry};
use rob_roulette::{RouletteColor, RouletteTracker};
use std::fs;
use std::path::PathBuf;

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rob_run_test_{name}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

#[test]
fn config_and_preset_lifecycle() {
    let dir = temp_dir("presets");
    let cfg_path = dir.join("config.toml");

    let mut cfg = AppConfig::default();
    assert_eq!(ModuleId::ALL.len(), 9);
    cfg.modules.toggle(ModuleId::RouletteStats);
    cfg.radar.max_range = 220.0;
    cfg.save_to_file(&cfg_path).expect("save config");

    let loaded = AppConfig::load_from_file(&cfg_path).expect("load config");
    assert_eq!(cfg, loaded);

    let mgr = PresetManager::new(dir.join("presets"));
    mgr.save_preset("combat_ops", &loaded).expect("save preset");
    let list = mgr.list_presets().expect("list presets");
    assert_eq!(list, vec!["combat_ops".to_string()]);

    let mut preset_cfg = mgr.load_preset("combat_ops").expect("load preset");
    assert_eq!(preset_cfg.general.active_preset, "combat_ops");
    assert!(!preset_cfg.modules.is_enabled(ModuleId::RouletteStats));

    preset_cfg.restore_defaults();
    assert!(preset_cfg.modules.is_enabled(ModuleId::RouletteStats));
    assert_eq!(preset_cfg.hotkeys.toggle_menu, "Home");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn radar_items_loot_aim_and_roulette_end_to_end() {
    // 1. Radar
    let cfg = AppConfig::default();
    let mut sim = SimulatedTelemetry::default();
    let snap = sim.step(0.25);
    let blips = project_blips(&snap, &cfg.radar);
    assert!(!blips.is_empty());

    // 2. Items
    let dir = temp_dir("items_loot");
    let items_path = dir.join("items.json");
    let items_db = ItemDatabase::builtin_catalog();
    items_db.save_to_json(&items_path).expect("save items");
    let reloaded_items = ItemDatabase::load_from_json(&items_path).expect("load items");
    assert_eq!(
        reloaded_items
            .search("viper", Some(EquipmentCategory::Weapon), Some(Rarity::Rare))
            .len(),
        1
    );

    // 3. Loot
    let mut loot_db = LootDatabase::builtin_catalog();
    loot_db.record_opening(OpeningRecord {
        crate_id: "crate_obsidian_vault".into(),
        item_name: "Pulse Area Scanner".into(),
        rarity: Rarity::Rare,
        session_note: "Integration test".into(),
    });
    let stats = loot_db.stats_for_crate("crate_obsidian_vault");
    assert_eq!(stats.total_openings, 1);

    // 4. Aim Trainer
    let mut aim = AimTrainerState::default();
    aim.mode = TargetKind::Tracking;
    aim.running = true;
    aim.step(0.016, &cfg.aim);
    assert_eq!(aim.targets.len(), 1);
    assert_eq!(aim.stats.tracking_frames, 1);

    // 5. Roulette
    let mut roulette = RouletteTracker::default();
    for pocket in [1, 3, 5, 2, 0] {
        roulette.record_spin(pocket).expect("valid pocket");
    }
    let r_stats = roulette.compute_stats();
    assert_eq!(r_stats.total_spins, 5);
    assert_eq!(r_stats.color_counts, [3, 1, 1]);
    assert_eq!(r_stats.longest_streak, Some((RouletteColor::Red, 3)));

    let _ = fs::remove_dir_all(&dir);
}
