use rand::Rng;
use rob_core::{RadarConfig, Result, RobError, Vec2};
use serde::{Deserialize, Serialize};
use std::f32::consts::PI;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TeamRole {
    Local,
    Ally,
    Neutral,
    Opponent,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlayerTelemetry {
    pub id: String,
    pub name: Option<String>,
    pub position: Vec2,
    pub heading_rad: f32,
    pub role: TeamRole,
    pub alive: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TelemetrySnapshot {
    pub local_player: PlayerTelemetry,
    pub players: Vec<PlayerTelemetry>,
    pub timestamp_ms: u64,
    pub source_label: String,
}

impl TelemetrySnapshot {
    /// Load an officially exported JSON telemetry snapshot from disk.
    pub fn load_from_json(path: &Path) -> Result<Self> {
        let raw = fs::read_to_string(path).map_err(|e| RobError::io(path, e))?;
        let snapshot: Self = serde_json::from_str(&raw)?;
        Ok(snapshot)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct RadarBlip {
    pub id: String,
    pub name: Option<String>,
    /// Normalized radar coordinates in [-1.0, 1.0] (clamped to unit circle if out of range).
    pub normalized_pos: Vec2,
    pub distance: f32,
    pub role: TeamRole,
    pub in_range: bool,
}

/// Project world-space telemetry into normalized radar blips.
pub fn project_blips(snapshot: &TelemetrySnapshot, cfg: &RadarConfig) -> Vec<RadarBlip> {
    let max_range = cfg.max_range.max(1.0);
    let heading = if cfg.rotate_with_player {
        snapshot.local_player.heading_rad
    } else {
        0.0
    };
    let (sin_h, cos_h) = (-heading).sin_cos();

    snapshot
        .players
        .iter()
        .filter(|p| p.alive && p.id != snapshot.local_player.id)
        .map(|p| {
            let delta = p.position.sub(snapshot.local_player.position);
            let distance = delta.length();
            let rotated = Vec2::new(
                delta.x * cos_h - delta.y * sin_h,
                delta.x * sin_h + delta.y * cos_h,
            );
            let mut norm = rotated.scale(1.0 / max_range);
            let in_range = distance <= max_range;
            let len = norm.length();
            if len > 1.0 {
                norm = norm.scale(1.0 / len);
            }
            RadarBlip {
                id: p.id.clone(),
                name: p.name.clone(),
                normalized_pos: norm,
                distance,
                role: p.role,
                in_range,
            }
        })
        .collect()
}

/// Deterministic/smooth simulated telemetry feed for standalone testing and offline use.
#[derive(Debug, Clone)]
pub struct SimulatedTelemetry {
    elapsed: f32,
    agents: Vec<SimAgent>,
}

#[derive(Debug, Clone)]
struct SimAgent {
    id: String,
    name: String,
    role: TeamRole,
    orbit_radius: f32,
    angular_speed: f32,
    phase: f32,
}

impl Default for SimulatedTelemetry {
    fn default() -> Self {
        let mut rng = rand::thread_rng();
        let roles = [
            ("ally-1", "Vex", TeamRole::Ally, 42.0, 0.35),
            ("ally-2", "Kestrel", TeamRole::Ally, 78.0, -0.22),
            ("neutral-1", "Courier", TeamRole::Neutral, 60.0, 0.18),
            ("opp-1", "Bandit-01", TeamRole::Opponent, 95.0, 0.28),
            ("opp-2", "Bandit-02", TeamRole::Opponent, 125.0, -0.19),
            ("opp-3", "Scout-09", TeamRole::Opponent, 165.0, 0.14),
        ];
        let agents = roles
            .into_iter()
            .map(|(id, name, role, orbit_radius, angular_speed)| SimAgent {
                id: id.into(),
                name: name.into(),
                role,
                orbit_radius,
                angular_speed,
                phase: rng.gen_range(0.0..2.0 * PI),
            })
            .collect();

        Self {
            elapsed: 0.0,
            agents,
        }
    }
}

impl SimulatedTelemetry {
    pub fn step(&mut self, dt: f32) -> TelemetrySnapshot {
        self.elapsed += dt.max(0.0);
        let local_heading = (self.elapsed * 0.25) % (2.0 * PI);
        let local_player = PlayerTelemetry {
            id: "local".into(),
            name: Some("You".into()),
            position: Vec2::new(0.0, 0.0),
            heading_rad: local_heading,
            role: TeamRole::Local,
            alive: true,
        };

        let players = self
            .agents
            .iter()
            .map(|a| {
                let angle = a.phase + self.elapsed * a.angular_speed;
                let wobble = (self.elapsed * 0.9 + a.phase).sin() * 8.0;
                let r = a.orbit_radius + wobble;
                PlayerTelemetry {
                    id: a.id.clone(),
                    name: Some(a.name.clone()),
                    position: Vec2::new(r * angle.cos(), r * angle.sin()),
                    heading_rad: angle + PI * 0.5,
                    role: a.role,
                    alive: true,
                }
            })
            .collect();

        TelemetrySnapshot {
            local_player,
            players,
            timestamp_ms: (self.elapsed * 1000.0) as u64,
            source_label: "Simulated Telemetry Feed".into(),
        }
    }
}

/// Runtime state for the radar module.
pub struct RadarState {
    pub snapshot: TelemetrySnapshot,
    pub simulated: SimulatedTelemetry,
    pub telemetry_path_input: String,
    pub last_error: Option<String>,
}

impl Default for RadarState {
    fn default() -> Self {
        let mut simulated = SimulatedTelemetry::default();
        let snapshot = simulated.step(0.0);
        Self {
            snapshot,
            simulated,
            telemetry_path_input: String::new(),
            last_error: None,
        }
    }
}

impl RadarState {
    pub fn update(&mut self, dt: f32, cfg: &RadarConfig) {
        if cfg.use_simulated_feed {
            self.snapshot = self.simulated.step(dt);
            self.last_error = None;
        } else if let Some(path) = cfg.telemetry_path.as_deref() {
            if !path.is_empty() {
                match TelemetrySnapshot::load_from_json(Path::new(path)) {
                    Ok(snap) => {
                        self.snapshot = snap;
                        self.last_error = None;
                    }
                    Err(err) => {
                        self.last_error = Some(err.to_string());
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projects_blips_within_and_outside_range() {
        let cfg = RadarConfig {
            max_range: 100.0,
            rotate_with_player: false,
            ..RadarConfig::default()
        };
        let snapshot = TelemetrySnapshot {
            local_player: PlayerTelemetry {
                id: "local".into(),
                name: Some("You".into()),
                position: Vec2::new(0.0, 0.0),
                heading_rad: 0.0,
                role: TeamRole::Local,
                alive: true,
            },
            players: vec![
                PlayerTelemetry {
                    id: "p1".into(),
                    name: Some("Near".into()),
                    position: Vec2::new(50.0, 0.0),
                    heading_rad: 0.0,
                    role: TeamRole::Ally,
                    alive: true,
                },
                PlayerTelemetry {
                    id: "p2".into(),
                    name: Some("Far".into()),
                    position: Vec2::new(200.0, 0.0),
                    heading_rad: 0.0,
                    role: TeamRole::Opponent,
                    alive: true,
                },
            ],
            timestamp_ms: 100,
            source_label: "test".into(),
        };

        let blips = project_blips(&snapshot, &cfg);
        assert_eq!(blips.len(), 2);
        assert!(blips[0].in_range);
        assert!((blips[0].normalized_pos.x - 0.5).abs() < 1e-4);
        assert!(!blips[1].in_range);
        assert!((blips[1].normalized_pos.x - 1.0).abs() < 1e-4);
    }
}
