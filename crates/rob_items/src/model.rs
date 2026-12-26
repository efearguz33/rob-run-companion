use rob_core::{Rarity, Result, RobError};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EquipmentCategory {
    Weapon,
    Armor,
    Gadget,
    Consumable,
    Keycard,
    Mod,
}

impl EquipmentCategory {
    pub const ALL: [Self; 6] = [
        Self::Weapon,
        Self::Armor,
        Self::Gadget,
        Self::Consumable,
        Self::Keycard,
        Self::Mod,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Weapon => "Weapon",
            Self::Armor => "Armor",
            Self::Gadget => "Gadget",
            Self::Consumable => "Consumable",
            Self::Keycard => "Keycard",
            Self::Mod => "Modification",
        }
    }
}

impl fmt::Display for EquipmentCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ItemEntry {
    pub id: String,
    pub name: String,
    pub category: EquipmentCategory,
    pub rarity: Rarity,
    pub description: String,
    pub value_credits: u32,
    pub weight_kg: f32,
    #[serde(default)]
    pub stats: Vec<(String, String)>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemDatabase {
    pub items: Vec<ItemEntry>,
}

impl Default for ItemDatabase {
    fn default() -> Self {
        Self::builtin_catalog()
    }
}

impl ItemDatabase {
    /// Load an item catalog from a JSON file (official export or manual import).
    pub fn load_from_json(path: &Path) -> Result<Self> {
        let raw = fs::read_to_string(path).map_err(|e| RobError::io(path, e))?;
        let db: Self = serde_json::from_str(&raw)?;
        Ok(db)
    }

    /// Save the current item catalog to JSON.
    pub fn save_to_json(&self, path: &Path) -> Result<()> {
        let raw = serde_json::to_string_pretty(self)?;
        fs::write(path, raw).map_err(|e| RobError::io(path, e))?;
        Ok(())
    }

    /// Filter items by case-insensitive substring query, optional category, and optional rarity.
    pub fn search(
        &self,
        query: &str,
        category: Option<EquipmentCategory>,
        rarity: Option<Rarity>,
    ) -> Vec<&ItemEntry> {
        let q = query.trim().to_lowercase();
        self.items
            .iter()
            .filter(|item| {
                let cat_ok = category.map_or(true, |c| item.category == c);
                let rar_ok = rarity.map_or(true, |r| item.rarity == r);
                let text_ok = q.is_empty()
                    || item.name.to_lowercase().contains(&q)
                    || item.description.to_lowercase().contains(&q)
                    || item.id.to_lowercase().contains(&q);
                cat_ok && rar_ok && text_ok
            })
            .collect()
    }

    pub fn builtin_catalog() -> Self {
        Self {
            items: vec![
                ItemEntry {
                    id: "wpn_viper_smg".into(),
                    name: "Viper-9 Compact SMG".into(),
                    category: EquipmentCategory::Weapon,
                    rarity: Rarity::Rare,
                    description: "High-RPM close-quarters submachine gun with low horizontal recoil.".into(),
                    value_credits: 4200,
                    weight_kg: 2.6,
                    stats: vec![("Damage".into(), "24".into()), ("RPM".into(), "850".into())],
                },
                ItemEntry {
                    id: "wpn_kestrel_carbine".into(),
                    name: "Kestrel Tactical Carbine".into(),
                    category: EquipmentCategory::Weapon,
                    rarity: Rarity::Epic,
                    description: "Balanced mid-range rifle favored for vault extraction runs.".into(),
                    value_credits: 7800,
                    weight_kg: 3.4,
                    stats: vec![("Damage".into(), "36".into()), ("RPM".into(), "640".into())],
                },
                ItemEntry {
                    id: "arm_composite_vest".into(),
                    name: "Composite Carrier Vest".into(),
                    category: EquipmentCategory::Armor,
                    rarity: Rarity::Uncommon,
                    description: "Lightweight ballistic vest with two quick-access utility pouches.".into(),
                    value_credits: 1850,
                    weight_kg: 3.1,
                    stats: vec![("Armor".into(), "45".into()), ("Mobility".into(), "-4%".into())],
                },
                ItemEntry {
                    id: "arm_aegis_rig".into(),
                    name: "Aegis Heavy Rig".into(),
                    category: EquipmentCategory::Armor,
                    rarity: Rarity::Legendary,
                    description: "Reinforced ceramic plate rig engineered for sustained firefights.".into(),
                    value_credits: 14500,
                    weight_kg: 6.2,
                    stats: vec![("Armor".into(), "95".into()), ("Mobility".into(), "-11%".into())],
                },
                ItemEntry {
                    id: "gdg_pulse_scanner".into(),
                    name: "Pulse Area Scanner".into(),
                    category: EquipmentCategory::Gadget,
                    rarity: Rarity::Rare,
                    description: "Deployable acoustic pulse unit that pings nearby movement.".into(),
                    value_credits: 3400,
                    weight_kg: 0.9,
                    stats: vec![("Radius".into(), "35m".into()), ("Cooldown".into(), "25s".into())],
                },
                ItemEntry {
                    id: "cns_nano_medkit".into(),
                    name: "Nano-Suture Medkit".into(),
                    category: EquipmentCategory::Consumable,
                    rarity: Rarity::Common,
                    description: "Standard field trauma kit restoring health over 4 seconds.".into(),
                    value_credits: 450,
                    weight_kg: 0.5,
                    stats: vec![("Heal".into(), "+60 HP".into()), ("Use Time".into(), "4.0s".into())],
                },
                ItemEntry {
                    id: "key_vault_obsidian".into(),
                    name: "Obsidian Vault Keycard".into(),
                    category: EquipmentCategory::Keycard,
                    rarity: Rarity::Mythic,
                    description: "Single-use encrypted keycard granting access to high-tier security vaults.".into(),
                    value_credits: 22000,
                    weight_kg: 0.1,
                    stats: vec![("Uses".into(), "1".into()), ("Zone".into(), "Sector-4".into())],
                },
                ItemEntry {
                    id: "mod_holo_optic".into(),
                    name: "Crisp-1X Holo Optic".into(),
                    category: EquipmentCategory::Mod,
                    rarity: Rarity::Uncommon,
                    description: "Parallax-free holographic sight with clean central reticle.".into(),
                    value_credits: 1200,
                    weight_kg: 0.25,
                    stats: vec![("ADS Speed".into(), "+8%".into()), ("Zoom".into(), "1.0x".into())],
                },
            ],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_filters_by_query_category_and_rarity() {
        let db = ItemDatabase::builtin_catalog();
        let weapons = db.search("", Some(EquipmentCategory::Weapon), None);
        assert_eq!(weapons.len(), 2);

        let mythic = db.search("obsidian", None, Some(Rarity::Mythic));
        assert_eq!(mythic.len(), 1);
        assert_eq!(mythic[0].id, "key_vault_obsidian");
    }
}
