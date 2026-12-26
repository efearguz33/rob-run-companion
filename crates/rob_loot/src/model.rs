use rob_core::{Rarity, Result, RobError};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LootDropEntry {
    pub item_name: String,
    pub rarity: Rarity,
    /// Official or reliably documented drop percentage, if known.
    pub drop_chance_pct: Option<f64>,
    /// True only when the drop rate comes from reliable/official data.
    pub reliable_data: bool,
    #[serde(default)]
    pub notes: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CrateType {
    pub id: String,
    pub name: String,
    pub description: String,
    pub cost_credits: Option<u32>,
    pub drops: Vec<LootDropEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpeningRecord {
    pub crate_id: String,
    pub item_name: String,
    pub rarity: Rarity,
    pub session_note: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CrateStats {
    pub total_openings: usize,
    pub by_rarity: Vec<(Rarity, usize, f64)>,
    pub by_item: Vec<(String, usize, f64)>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LootDatabase {
    pub crates: Vec<CrateType>,
    #[serde(default)]
    pub history: Vec<OpeningRecord>,
}

impl Default for LootDatabase {
    fn default() -> Self {
        Self::builtin_catalog()
    }
}

impl LootDatabase {
    pub fn load_from_json(path: &Path) -> Result<Self> {
        let raw = fs::read_to_string(path).map_err(|e| RobError::io(path, e))?;
        let db: Self = serde_json::from_str(&raw)?;
        Ok(db)
    }

    pub fn save_to_json(&self, path: &Path) -> Result<()> {
        let raw = serde_json::to_string_pretty(self)?;
        fs::write(path, raw).map_err(|e| RobError::io(path, e))?;
        Ok(())
    }

    pub fn record_opening(&mut self, record: OpeningRecord) {
        self.history.push(record);
    }

    pub fn stats_for_crate(&self, crate_id: &str) -> CrateStats {
        let filtered: Vec<&OpeningRecord> = self
            .history
            .iter()
            .filter(|r| r.crate_id == crate_id)
            .collect();
        let total = filtered.len();

        let mut rarity_counts: HashMap<Rarity, usize> = HashMap::new();
        let mut item_counts: HashMap<String, usize> = HashMap::new();
        for rec in &filtered {
            *rarity_counts.entry(rec.rarity).or_insert(0) += 1;
            *item_counts.entry(rec.item_name.clone()).or_insert(0) += 1;
        }

        let by_rarity = Rarity::ALL
            .iter()
            .filter_map(|&r| {
                let count = rarity_counts.get(&r).copied().unwrap_or(0);
                if count > 0 {
                    let pct = (count as f64 / total as f64) * 100.0;
                    Some((r, count, pct))
                } else {
                    None
                }
            })
            .collect();

        let mut by_item: Vec<(String, usize, f64)> = item_counts
            .into_iter()
            .map(|(name, count)| (name, count, (count as f64 / total as f64) * 100.0))
            .collect();
        by_item.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

        CrateStats {
            total_openings: total,
            by_rarity,
            by_item,
        }
    }

    pub fn builtin_catalog() -> Self {
        Self {
            crates: vec![
                CrateType {
                    id: "crate_street_supply".into(),
                    name: "Street Supply Crate".into(),
                    description: "Common field cache with standard consumables and starter gear.".into(),
                    cost_credits: Some(1000),
                    drops: vec![
                        LootDropEntry {
                            item_name: "Nano-Suture Medkit".into(),
                            rarity: Rarity::Common,
                            drop_chance_pct: Some(55.0),
                            reliable_data: true,
                            notes: "Published base tier".into(),
                        },
                        LootDropEntry {
                            item_name: "Composite Carrier Vest".into(),
                            rarity: Rarity::Uncommon,
                            drop_chance_pct: Some(30.0),
                            reliable_data: true,
                            notes: "Published base tier".into(),
                        },
                        LootDropEntry {
                            item_name: "Crisp-1X Holo Optic".into(),
                            rarity: Rarity::Uncommon,
                            drop_chance_pct: Some(12.0),
                            reliable_data: true,
                            notes: "Published base tier".into(),
                        },
                        LootDropEntry {
                            item_name: "Viper-9 Compact SMG".into(),
                            rarity: Rarity::Rare,
                            drop_chance_pct: Some(3.0),
                            reliable_data: true,
                            notes: "Published base tier".into(),
                        },
                    ],
                },
                CrateType {
                    id: "crate_obsidian_vault".into(),
                    name: "Obsidian Vault Cache".into(),
                    description: "High-tier encrypted crate. Some seasonal drop rates are unverified.".into(),
                    cost_credits: Some(8500),
                    drops: vec![
                        LootDropEntry {
                            item_name: "Pulse Area Scanner".into(),
                            rarity: Rarity::Rare,
                            drop_chance_pct: Some(45.0),
                            reliable_data: true,
                            notes: "Documented".into(),
                        },
                        LootDropEntry {
                            item_name: "Kestrel Tactical Carbine".into(),
                            rarity: Rarity::Epic,
                            drop_chance_pct: Some(35.0),
                            reliable_data: true,
                            notes: "Documented".into(),
                        },
                        LootDropEntry {
                            item_name: "Aegis Heavy Rig".into(),
                            rarity: Rarity::Legendary,
                            drop_chance_pct: None,
                            reliable_data: false,
                            notes: "Exact rate unverified".into(),
                        },
                        LootDropEntry {
                            item_name: "Obsidian Vault Keycard".into(),
                            rarity: Rarity::Mythic,
                            drop_chance_pct: None,
                            reliable_data: false,
                            notes: "Exact rate unverified".into(),
                        },
                    ],
                },
            ],
            history: vec![
                OpeningRecord {
                    crate_id: "crate_street_supply".into(),
                    item_name: "Nano-Suture Medkit".into(),
                    rarity: Rarity::Common,
                    session_note: "Run #1".into(),
                },
                OpeningRecord {
                    crate_id: "crate_street_supply".into(),
                    item_name: "Composite Carrier Vest".into(),
                    rarity: Rarity::Uncommon,
                    session_note: "Run #2".into(),
                },
                OpeningRecord {
                    crate_id: "crate_street_supply".into(),
                    item_name: "Nano-Suture Medkit".into(),
                    rarity: Rarity::Common,
                    session_note: "Run #3".into(),
                },
            ],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_compute_empirical_percentages() {
        let mut db = LootDatabase::builtin_catalog();
        db.record_opening(OpeningRecord {
            crate_id: "crate_street_supply".into(),
            item_name: "Viper-9 Compact SMG".into(),
            rarity: Rarity::Rare,
            session_note: "Run #4".into(),
        });
        let stats = db.stats_for_crate("crate_street_supply");
        assert_eq!(stats.total_openings, 4);
        let common = stats
            .by_rarity
            .iter()
            .find(|(r, _, _)| *r == Rarity::Common)
            .expect("common present");
        assert_eq!(common.1, 2);
        assert!((common.2 - 50.0).abs() < 1e-6);
    }
}
