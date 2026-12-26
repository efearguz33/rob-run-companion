use rob_core::{Result, RobError};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RouletteColor {
    Red,
    Black,
    Green,
}

impl RouletteColor {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Red => "Red",
            Self::Black => "Black",
            Self::Green => "Green",
        }
    }

    pub const fn index(self) -> usize {
        match self {
            Self::Red => 0,
            Self::Black => 1,
            Self::Green => 2,
        }
    }
}

/// Standard European single-zero pocket color mapping (0..=36).
pub fn pocket_color(pocket: u8) -> Result<RouletteColor> {
    if pocket > 36 {
        return Err(RobError::Validation(format!(
            "Roulette pocket must be 0..=36, got {pocket}"
        )));
    }
    if pocket == 0 {
        return Ok(RouletteColor::Green);
    }
    const RED_POCKETS: [u8; 18] = [
        1, 3, 5, 7, 9, 12, 14, 16, 18, 19, 21, 23, 25, 27, 30, 32, 34, 36,
    ];
    if RED_POCKETS.contains(&pocket) {
        Ok(RouletteColor::Red)
    } else {
        Ok(RouletteColor::Black)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct RouletteStats {
    pub total_spins: usize,
    /// Counts for [Red, Black, Green]
    pub color_counts: [usize; 3],
    /// Empirical percentages for [Red, Black, Green]
    pub color_pcts: [f64; 3],
    /// Theoretical unbiased percentages for [Red, Black, Green]
    pub theoretical_pcts: [f64; 3],
    pub current_streak: Option<(RouletteColor, usize)>,
    pub longest_streak: Option<(RouletteColor, usize)>,
    pub pocket_counts: [usize; 37],
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RouletteTracker {
    pub spins: Vec<u8>,
}

impl RouletteTracker {
    pub fn record_spin(&mut self, pocket: u8) -> Result<()> {
        let _ = pocket_color(pocket)?;
        self.spins.push(pocket);
        Ok(())
    }

    pub fn clear(&mut self) {
        self.spins.clear();
    }

    pub fn load_from_json(path: &Path) -> Result<Self> {
        let raw = fs::read_to_string(path).map_err(|e| RobError::io(path, e))?;
        let tracker: Self = serde_json::from_str(&raw)?;
        for &p in &tracker.spins {
            let _ = pocket_color(p)?;
        }
        Ok(tracker)
    }

    pub fn save_to_json(&self, path: &Path) -> Result<()> {
        let raw = serde_json::to_string_pretty(self)?;
        fs::write(path, raw).map_err(|e| RobError::io(path, e))?;
        Ok(())
    }

    pub fn compute_stats(&self) -> RouletteStats {
        let total = self.spins.len();
        let mut color_counts = [0usize; 3];
        let mut pocket_counts = [0usize; 37];

        let mut current_streak: Option<(RouletteColor, usize)> = None;
        let mut longest_streak: Option<(RouletteColor, usize)> = None;

        for &p in &self.spins {
            if let Ok(color) = pocket_color(p) {
                color_counts[color.index()] += 1;
                pocket_counts[p as usize] += 1;

                match current_streak {
                    Some((c, len)) if c == color => {
                        current_streak = Some((c, len + 1));
                    }
                    _ => {
                        current_streak = Some((color, 1));
                    }
                }

                if let Some((c, len)) = current_streak {
                    let replace = longest_streak.map_or(true, |(_, best)| len > best);
                    if replace {
                        longest_streak = Some((c, len));
                    }
                }
            }
        }

        let color_pcts = if total == 0 {
            [0.0; 3]
        } else {
            [
                (color_counts[0] as f64 / total as f64) * 100.0,
                (color_counts[1] as f64 / total as f64) * 100.0,
                (color_counts[2] as f64 / total as f64) * 100.0,
            ]
        };

        RouletteStats {
            total_spins: total,
            color_counts,
            color_pcts,
            theoretical_pcts: [
                (18.0 / 37.0) * 100.0,
                (18.0 / 37.0) * 100.0,
                (1.0 / 37.0) * 100.0,
            ],
            current_streak,
            longest_streak,
            pocket_counts,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_frequencies_and_streaks() {
        let mut tracker = RouletteTracker::default();
        tracker.record_spin(1).unwrap(); // Red
        tracker.record_spin(3).unwrap(); // Red
        tracker.record_spin(2).unwrap(); // Black
        tracker.record_spin(0).unwrap(); // Green

        let stats = tracker.compute_stats();
        assert_eq!(stats.total_spins, 4);
        assert_eq!(stats.color_counts, [2, 1, 1]);
        assert_eq!(stats.longest_streak, Some((RouletteColor::Red, 2)));
        assert_eq!(stats.current_streak, Some((RouletteColor::Green, 1)));
    }

    #[test]
    fn rejects_out_of_range_pocket() {
        let mut tracker = RouletteTracker::default();
        assert!(tracker.record_spin(37).is_err());
    }
}
