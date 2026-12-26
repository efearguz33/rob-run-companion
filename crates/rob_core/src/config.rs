use crate::error::{Result, RobError};
use crate::types::{ModuleId, RgbaColor};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

/// Top-level application configuration persisted as TOML.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub general: GeneralConfig,
    pub modules: ModuleVisibility,
    pub hotkeys: HotkeyConfig,
    pub radar: RadarConfig,
    pub aim: AimConfig,
    pub data: DataConfig,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            general: GeneralConfig::default(),
            modules: ModuleVisibility::default(),
            hotkeys: HotkeyConfig::default(),
            radar: RadarConfig::default(),
            aim: AimConfig::default(),
            data: DataConfig::default(),
        }
    }
}

impl AppConfig {
    /// Load configuration from a TOML file.
    pub fn load_from_file(path: &Path) -> Result<Self> {
        let raw = fs::read_to_string(path).map_err(|e| RobError::io(path, e))?;
        let mut cfg: Self = toml::from_str(&raw)?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// Save configuration to a TOML file, creating parent directories if needed.
    pub fn save_to_file(&self, path: &Path) -> Result<()> {
        self.validate()?;
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).map_err(|e| RobError::io(parent, e))?;
            }
        }
        let serialized = toml::to_string_pretty(self)?;
        fs::write(path, serialized).map_err(|e| RobError::io(path, e))?;
        Ok(())
    }

    /// Reset all settings to factory defaults.
    pub fn restore_defaults(&mut self) {
        *self = Self::default();
    }

    /// Validate numeric bounds and required invariants.
    pub fn validate(&mut self) -> Result<()> {
        if !(0.5..=2.0).contains(&self.general.ui_scale) {
            return Err(RobError::Validation(
                "general.ui_scale must be between 0.5 and 2.0".into(),
            ));
        }
        if !(0.1..=5.0).contains(&self.general.animation_speed) {
            return Err(RobError::Validation(
                "general.animation_speed must be between 0.1 and 5.0".into(),
            ));
        }
        if !(120.0..=640.0).contains(&self.radar.size) {
            return Err(RobError::Validation(
                "radar.size must be between 120.0 and 640.0".into(),
            ));
        }
        if self.radar.max_range <= 0.0 {
            return Err(RobError::Validation(
                "radar.max_range must be positive".into(),
            ));
        }
        if !(10.0..=400.0).contains(&self.aim.fov_radius) {
            return Err(RobError::Validation(
                "aim.fov_radius must be between 10.0 and 400.0".into(),
            ));
        }
        if !(0.01..=1.0).contains(&self.aim.tracking_smoothness) {
            return Err(RobError::Validation(
                "aim.tracking_smoothness must be between 0.01 and 1.0".into(),
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GeneralConfig {
    pub active_preset: String,
    pub animations_enabled: bool,
    pub animation_speed: f32,
    pub ui_scale: f32,
    pub menu_visible: bool,
    pub menu_pos: [f32; 2],
    pub menu_size: [f32; 2],
    pub keep_running_in_background: bool,
    pub accent_color: RgbaColor,
    pub menu_bg_color: RgbaColor,
}

impl Default for GeneralConfig {
    fn default() -> Self {
        Self {
            active_preset: "default".into(),
            animations_enabled: true,
            animation_speed: 1.0,
            ui_scale: 1.0,
            menu_visible: true,
            menu_pos: [40.0, 56.0],
            menu_size: [720.0, 560.0],
            keep_running_in_background: true,
            accent_color: RgbaColor::rgb(56, 189, 248),
            menu_bg_color: RgbaColor::rgb(17, 24, 39),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ModuleVisibility {
    pub player_radar: bool,
    pub player_info: bool,
    pub item_info: bool,
    pub equipment_viewer: bool,
    pub loot_database: bool,
    pub loot_stats: bool,
    pub aim_training: bool,
    pub fov_visualization: bool,
    pub roulette_stats: bool,
}

impl Default for ModuleVisibility {
    fn default() -> Self {
        Self {
            player_radar: true,
            player_info: true,
            item_info: true,
            equipment_viewer: true,
            loot_database: true,
            loot_stats: true,
            aim_training: true,
            fov_visualization: true,
            roulette_stats: true,
        }
    }
}

impl ModuleVisibility {
    pub fn is_enabled(&self, id: ModuleId) -> bool {
        match id {
            ModuleId::PlayerRadar => self.player_radar,
            ModuleId::PlayerInfo => self.player_info,
            ModuleId::ItemInfo => self.item_info,
            ModuleId::EquipmentViewer => self.equipment_viewer,
            ModuleId::LootDatabase => self.loot_database,
            ModuleId::LootStats => self.loot_stats,
            ModuleId::AimTraining => self.aim_training,
            ModuleId::FovVisualization => self.fov_visualization,
            ModuleId::RouletteStats => self.roulette_stats,
        }
    }

    pub fn set_enabled(&mut self, id: ModuleId, enabled: bool) {
        match id {
            ModuleId::PlayerRadar => self.player_radar = enabled,
            ModuleId::PlayerInfo => self.player_info = enabled,
            ModuleId::ItemInfo => self.item_info = enabled,
            ModuleId::EquipmentViewer => self.equipment_viewer = enabled,
            ModuleId::LootDatabase => self.loot_database = enabled,
            ModuleId::LootStats => self.loot_stats = enabled,
            ModuleId::AimTraining => self.aim_training = enabled,
            ModuleId::FovVisualization => self.fov_visualization = enabled,
            ModuleId::RouletteStats => self.roulette_stats = enabled,
        }
    }

    pub fn toggle(&mut self, id: ModuleId) {
        let current = self.is_enabled(id);
        self.set_enabled(id, !current);
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct HotkeyConfig {
    pub toggle_menu: String,
    pub toggle_radar: String,
    pub toggle_player_info: String,
    pub toggle_items: String,
    pub toggle_loot: String,
    pub toggle_aim: String,
    pub toggle_roulette: String,
    pub reset_radar_zoom: String,
    pub cycle_preset: String,
}

impl Default for HotkeyConfig {
    fn default() -> Self {
        Self {
            toggle_menu: "Home".into(),
            toggle_radar: "F1".into(),
            toggle_player_info: "F6".into(),
            toggle_items: "F2".into(),
            toggle_loot: "F3".into(),
            toggle_aim: "F4".into(),
            toggle_roulette: "F5".into(),
            reset_radar_zoom: "R".into(),
            cycle_preset: "F9".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RadarConfig {
    pub size: f32,
    pub position: [f32; 2],
    pub max_range: f32,
    pub show_names: bool,
    pub show_distances: bool,
    pub show_grid: bool,
    pub rotate_with_player: bool,
    pub player_color: RgbaColor,
    pub ally_color: RgbaColor,
    pub neutral_color: RgbaColor,
    pub target_color: RgbaColor,
    pub background_color: RgbaColor,
    pub grid_color: RgbaColor,
    pub telemetry_path: Option<String>,
    pub use_simulated_feed: bool,
}

impl Default for RadarConfig {
    fn default() -> Self {
        Self {
            size: 280.0,
            position: [24.0, 64.0],
            max_range: 150.0,
            show_names: true,
            show_distances: true,
            show_grid: true,
            rotate_with_player: true,
            player_color: RgbaColor::rgb(56, 189, 248),
            ally_color: RgbaColor::rgb(74, 222, 128),
            neutral_color: RgbaColor::rgb(251, 191, 36),
            target_color: RgbaColor::rgb(248, 113, 113),
            background_color: RgbaColor::new(14, 18, 26, 235),
            grid_color: RgbaColor::new(64, 78, 102, 140),
            telemetry_path: None,
            use_simulated_feed: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AimConfig {
    pub fov_radius: f32,
    pub show_fov: bool,
    pub fov_color: RgbaColor,
    pub target_color: RgbaColor,
    pub target_radius: f32,
    pub tracking_smoothness: f32,
    pub target_speed: f32,
    pub max_targets: usize,
}

impl Default for AimConfig {
    fn default() -> Self {
        Self {
            fov_radius: 110.0,
            show_fov: true,
            fov_color: RgbaColor::new(56, 189, 248, 180),
            target_color: RgbaColor::rgb(248, 113, 113),
            target_radius: 14.0,
            tracking_smoothness: 0.18,
            target_speed: 180.0,
            max_targets: 4,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct DataConfig {
    pub items_path: Option<String>,
    pub loot_path: Option<String>,
    pub roulette_history_path: Option<String>,
}

/// Manages saving, loading, and listing named TOML presets.
#[derive(Debug, Clone)]
pub struct PresetManager {
    dir: PathBuf,
}

impl PresetManager {
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    fn validate_name(name: &str) -> Result<()> {
        let valid = !name.is_empty()
            && name.len() <= 48
            && name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        if !valid {
            return Err(RobError::Validation(
                "Preset name must be 1..=48 characters of [a-zA-Z0-9_-]".into(),
            ));
        }
        Ok(())
    }

    fn preset_path(&self, name: &str) -> Result<PathBuf> {
        Self::validate_name(name)?;
        Ok(self.dir.join(format!("{name}.toml")))
    }

    pub fn save_preset(&self, name: &str, config: &AppConfig) -> Result<PathBuf> {
        let path = self.preset_path(name)?;
        let mut clone = config.clone();
        clone.general.active_preset = name.to_string();
        clone.save_to_file(&path)?;
        Ok(path)
    }

    pub fn load_preset(&self, name: &str) -> Result<AppConfig> {
        let path = self.preset_path(name)?;
        if !path.exists() {
            return Err(RobError::PresetNotFound(name.to_string()));
        }
        AppConfig::load_from_file(&path)
    }

    pub fn list_presets(&self) -> Result<Vec<String>> {
        if !self.dir.exists() {
            return Ok(Vec::new());
        }
        let mut names = Vec::new();
        for entry in fs::read_dir(&self.dir).map_err(|e| RobError::io(&self.dir, e))? {
            let entry = entry.map_err(|e| RobError::io(&self.dir, e))?;
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) == Some("toml") {
                if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                    names.push(stem.to_string());
                }
            }
        }
        names.sort();
        Ok(names)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_is_valid_and_roundtrips() {
        let mut cfg = AppConfig::default();
        assert!(cfg.validate().is_ok());

        let serialized = toml::to_string_pretty(&cfg).expect("serialize default");
        let parsed: AppConfig = toml::from_str(&serialized).expect("deserialize default");
        assert_eq!(cfg, parsed);
    }

    #[test]
    fn invalid_ui_scale_is_rejected() {
        let mut cfg = AppConfig::default();
        cfg.general.ui_scale = 3.5;
        assert!(cfg.validate().is_err());
    }

    #[test]
    fn preset_manager_rejects_path_traversal() {
        let mgr = PresetManager::new("presets");
        let cfg = AppConfig::default();
        assert!(mgr.save_preset("../evil", &cfg).is_err());
        assert!(mgr.load_preset("foo/bar").is_err());
    }
}
