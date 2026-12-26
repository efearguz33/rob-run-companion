use serde::{Deserialize, Serialize};
use std::fmt;

/// Lightweight 2D vector for radar, aim training, and layout math.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0 };

    #[inline]
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    #[inline]
    pub fn sub(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y)
    }

    #[inline]
    pub fn add(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y)
    }

    #[inline]
    pub fn scale(self, factor: f32) -> Self {
        Self::new(self.x * factor, self.y * factor)
    }

    #[inline]
    pub fn length(self) -> f32 {
        (self.x * self.x + self.y * self.y).sqrt()
    }

    #[inline]
    pub fn distance_to(self, other: Self) -> f32 {
        self.sub(other).length()
    }

    #[inline]
    pub fn lerp(self, target: Self, t: f32) -> Self {
        let clamped = t.clamp(0.0, 1.0);
        Self::new(
            self.x + (target.x - self.x) * clamped,
            self.y + (target.y - self.y) * clamped,
        )
    }
}

/// Platform-agnostic RGBA color stored in TOML configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RgbaColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl RgbaColor {
    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    pub const fn to_array(self) -> [u8; 4] {
        [self.r, self.g, self.b, self.a]
    }
}

/// Standard item and loot rarity tiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Rarity {
    Common,
    Uncommon,
    Rare,
    Epic,
    Legendary,
    Mythic,
}

impl Rarity {
    pub const ALL: [Self; 6] = [
        Self::Common,
        Self::Uncommon,
        Self::Rare,
        Self::Epic,
        Self::Legendary,
        Self::Mythic,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Common => "Common",
            Self::Uncommon => "Uncommon",
            Self::Rare => "Rare",
            Self::Epic => "Epic",
            Self::Legendary => "Legendary",
            Self::Mythic => "Mythic",
        }
    }

    pub const fn color(self) -> RgbaColor {
        match self {
            Self::Common => RgbaColor::rgb(176, 184, 196),
            Self::Uncommon => RgbaColor::rgb(74, 222, 128),
            Self::Rare => RgbaColor::rgb(56, 189, 248),
            Self::Epic => RgbaColor::rgb(192, 132, 252),
            Self::Legendary => RgbaColor::rgb(251, 191, 36),
            Self::Mythic => RgbaColor::rgb(248, 113, 113),
        }
    }
}

impl fmt::Display for Rarity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

/// Identifiers for all toggleable companion modules and sub-features.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModuleId {
    PlayerRadar,
    PlayerInfo,
    ItemInfo,
    EquipmentViewer,
    LootDatabase,
    LootStats,
    AimTraining,
    FovVisualization,
    RouletteStats,
}

impl ModuleId {
    pub const ALL: [Self; 9] = [
        Self::PlayerRadar,
        Self::PlayerInfo,
        Self::ItemInfo,
        Self::EquipmentViewer,
        Self::LootDatabase,
        Self::LootStats,
        Self::AimTraining,
        Self::FovVisualization,
        Self::RouletteStats,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::PlayerRadar => "Player Radar",
            Self::PlayerInfo => "Player Information",
            Self::ItemInfo => "Item Information",
            Self::EquipmentViewer => "Equipment Viewer",
            Self::LootDatabase => "Loot Database",
            Self::LootStats => "Loot Statistics",
            Self::AimTraining => "Aim Training",
            Self::FovVisualization => "FOV Visualization",
            Self::RouletteStats => "Roulette Statistics",
        }
    }
}
