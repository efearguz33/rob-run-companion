use rand::Rng;
use rob_core::{AimConfig, Vec2};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetKind {
    Flick,
    Tracking,
}

#[derive(Debug, Clone)]
pub struct SimTarget {
    pub id: u64,
    pub pos: Vec2,
    pub vel: Vec2,
    pub radius: f32,
    pub spawn_time: f64,
}

#[derive(Debug, Clone, Default)]
pub struct AimStats {
    pub shots_fired: u64,
    pub hits: u64,
    pub total_reaction_ms: f64,
    pub reaction_samples: u64,
    pub tracking_frames: u64,
    pub tracking_on_target_frames: u64,
}

impl AimStats {
    pub fn accuracy_pct(&self) -> f64 {
        if self.shots_fired == 0 {
            0.0
        } else {
            (self.hits as f64 / self.shots_fired as f64) * 100.0
        }
    }

    pub fn avg_reaction_ms(&self) -> f64 {
        if self.reaction_samples == 0 {
            0.0
        } else {
            self.total_reaction_ms / self.reaction_samples as f64
        }
    }

    pub fn tracking_pct(&self) -> f64 {
        if self.tracking_frames == 0 {
            0.0
        } else {
            (self.tracking_on_target_frames as f64 / self.tracking_frames as f64) * 100.0
        }
    }
}

/// Independent aim-training simulation state.
pub struct AimTrainerState {
    pub arena_size: Vec2,
    pub crosshair: Vec2,
    pub pointer_pos: Vec2,
    pub targets: Vec<SimTarget>,
    pub mode: TargetKind,
    pub smooth_tracking_assist: bool,
    pub running: bool,
    pub elapsed: f64,
    pub stats: AimStats,
    next_id: u64,
}

impl Default for AimTrainerState {
    fn default() -> Self {
        let arena_size = Vec2::new(520.0, 320.0);
        let center = Vec2::new(arena_size.x * 0.5, arena_size.y * 0.5);
        Self {
            arena_size,
            crosshair: center,
            pointer_pos: center,
            targets: Vec::new(),
            mode: TargetKind::Flick,
            smooth_tracking_assist: true,
            running: false,
            elapsed: 0.0,
            stats: AimStats::default(),
            next_id: 1,
        }
    }
}

impl AimTrainerState {
    pub fn reset(&mut self, cfg: &AimConfig) {
        self.targets.clear();
        self.stats = AimStats::default();
        self.elapsed = 0.0;
        let center = Vec2::new(self.arena_size.x * 0.5, self.arena_size.y * 0.5);
        self.crosshair = center;
        self.pointer_pos = center;
        self.ensure_targets(cfg);
    }

    pub fn step(&mut self, dt: f32, cfg: &AimConfig) {
        if !self.running {
            return;
        }
        let dt = dt.clamp(0.0, 0.1);
        self.elapsed += dt as f64;
        self.ensure_targets(cfg);

        let pad = cfg.target_radius + 10.0;
        for t in &mut self.targets {
            t.pos = t.pos.add(t.vel.scale(dt));
            if t.pos.x < pad {
                t.pos.x = pad;
                t.vel.x = t.vel.x.abs();
            } else if t.pos.x > self.arena_size.x - pad {
                t.pos.x = self.arena_size.x - pad;
                t.vel.x = -t.vel.x.abs();
            }
            if t.pos.y < pad {
                t.pos.y = pad;
                t.vel.y = t.vel.y.abs();
            } else if t.pos.y > self.arena_size.y - pad {
                t.pos.y = self.arena_size.y - pad;
                t.vel.y = -t.vel.y.abs();
            }
        }

        // Smooth tracking inside the standalone training arena.
        let desired = if self.mode == TargetKind::Tracking && self.smooth_tracking_assist {
            self.nearest_target_in_fov(cfg)
                .map_or(self.pointer_pos, |t| t.pos)
        } else {
            self.pointer_pos
        };
        let alpha = 1.0 - (1.0 - cfg.tracking_smoothness).powf(dt * 60.0);
        self.crosshair = self.crosshair.lerp(desired, alpha);

        if self.mode == TargetKind::Tracking {
            self.stats.tracking_frames += 1;
            let on_target = self
                .targets
                .iter()
                .any(|t| t.pos.distance_to(self.crosshair) <= t.radius);
            if on_target {
                self.stats.tracking_on_target_frames += 1;
            }
        }
    }

    pub fn handle_click(&mut self, click_pos: Vec2, cfg: &AimConfig) -> bool {
        if !self.running {
            return false;
        }
        self.stats.shots_fired += 1;
        if let Some(idx) = self
            .targets
            .iter()
            .position(|t| t.pos.distance_to(click_pos) <= t.radius)
        {
            let hit = self.targets.remove(idx);
            self.stats.hits += 1;
            let reaction_ms = ((self.elapsed - hit.spawn_time) * 1000.0).max(0.0);
            self.stats.total_reaction_ms += reaction_ms;
            self.stats.reaction_samples += 1;
            self.ensure_targets(cfg);
            true
        } else {
            false
        }
    }

    fn nearest_target_in_fov(&self, cfg: &AimConfig) -> Option<&SimTarget> {
        let center = Vec2::new(self.arena_size.x * 0.5, self.arena_size.y * 0.5);
        self.targets
            .iter()
            .filter(|t| t.pos.distance_to(center) <= cfg.fov_radius)
            .min_by(|a, b| {
                a.pos
                    .distance_to(self.crosshair)
                    .total_cmp(&b.pos.distance_to(self.crosshair))
            })
    }

    fn ensure_targets(&mut self, cfg: &AimConfig) {
        let desired_count = match self.mode {
            TargetKind::Flick => cfg.max_targets.max(1),
            TargetKind::Tracking => 1,
        };
        let mut rng = rand::thread_rng();
        let pad = cfg.target_radius + 12.0;
        let max_x = (self.arena_size.x - pad).max(pad + 1.0);
        let max_y = (self.arena_size.y - pad).max(pad + 1.0);

        while self.targets.len() < desired_count {
            let angle = rng.gen_range(0.0..std::f32::consts::TAU);
            let speed = match self.mode {
                TargetKind::Flick => cfg.target_speed * 0.35,
                TargetKind::Tracking => cfg.target_speed,
            };
            let target = SimTarget {
                id: self.next_id,
                pos: Vec2::new(rng.gen_range(pad..max_x), rng.gen_range(pad..max_y)),
                vel: Vec2::new(angle.cos() * speed, angle.sin() * speed),
                radius: cfg.target_radius,
                spawn_time: self.elapsed,
            };
            self.next_id += 1;
            self.targets.push(target);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hit_updates_accuracy_and_reaction_stats() {
        let cfg = AimConfig::default();
        let mut state = AimTrainerState::default();
        state.running = true;
        state.step(0.05, &cfg);
        assert!(!state.targets.is_empty());

        let target_pos = state.targets[0].pos;
        assert!(state.handle_click(target_pos, &cfg));
        assert_eq!(state.stats.hits, 1);
        assert_eq!(state.stats.shots_fired, 1);
        assert!((state.stats.accuracy_pct() - 100.0).abs() < 1e-6);

        assert!(!state.handle_click(Vec2::new(-500.0, -500.0), &cfg));
        assert_eq!(state.stats.shots_fired, 2);
        assert!((state.stats.accuracy_pct() - 50.0).abs() < 1e-6);
    }
}
