//! Gun recoil and camera shake system (W4).
//! Pure math — the actual camera manipulation happens via client-side hooks.

#[derive(Debug, Clone)]
pub struct RecoilState {
    pub pitch_offset: f64,
    pub yaw_offset: f64,
    pub recovery_speed: f64,
    pub max_pitch: f64,
    pub max_yaw: f64,
}

impl RecoilState {
    pub fn new() -> Self {
        Self {
            pitch_offset: 0.0,
            yaw_offset: 0.0,
            recovery_speed: 0.15,
            max_pitch: 5.0,
            max_yaw: 2.0,
        }
    }

    /// Apply recoil from firing a gun.
    /// `recoil` is the weapon's recoil modifier (0.0 = none, 1.0 = standard, 2.0 = heavy).
    pub fn apply_recoil(&mut self, recoil: f64) {
        let pitch_kick = -1.5 * recoil; // negative = look up
        let yaw_kick = (rand_f64() - 0.5) * 0.8 * recoil;

        self.pitch_offset = (self.pitch_offset + pitch_kick).clamp(-self.max_pitch, self.max_pitch);
        self.yaw_offset = (self.yaw_offset + yaw_kick).clamp(-self.max_yaw, self.max_yaw);
    }

    /// Tick recovery: smoothly returns camera to center.
    /// Call every client tick.
    pub fn tick_recovery(&mut self) {
        self.pitch_offset *= 1.0 - self.recovery_speed;
        self.yaw_offset *= 1.0 - self.recovery_speed;

        if self.pitch_offset.abs() < 0.01 {
            self.pitch_offset = 0.0;
        }
        if self.yaw_offset.abs() < 0.01 {
            self.yaw_offset = 0.0;
        }
    }

    pub fn is_active(&self) -> bool {
        self.pitch_offset != 0.0 || self.yaw_offset != 0.0
    }
}

/// Recoil modifier for the Control enchantment.
pub fn control_recoil_reduction(enchant_level: u32) -> f64 {
    match enchant_level {
        0 => 1.0,
        1 => 0.7,
        2 => 0.5,
        _ => 0.3,
    }
}

/// Apply the Control enchantment reduction to a weapon's recoil value.
pub fn effective_recoil(base_recoil: f64, control_level: u32) -> f64 {
    base_recoil * control_recoil_reduction(control_level)
}

fn rand_f64() -> f64 {
    // Deterministic placeholder — in the real mod this uses the game's RNG.
    // For testing we use a simple hash-based approach.
    static mut SEED: u64 = 42;
    unsafe {
        SEED = SEED.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (SEED >> 33) as f64 / (1u64 << 31) as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_recoil_starts_zero() {
        let r = RecoilState::new();
        assert_eq!(r.pitch_offset, 0.0);
        assert_eq!(r.yaw_offset, 0.0);
        assert!(!r.is_active());
    }

    #[test]
    fn test_apply_recoil_kicks_pitch_up() {
        let mut r = RecoilState::new();
        r.apply_recoil(1.0);
        assert!(r.pitch_offset < 0.0, "Recoil should kick pitch negative (upward)");
        assert!(r.is_active());
    }

    #[test]
    fn test_heavier_recoil_larger_kick() {
        let mut r1 = RecoilState::new();
        r1.apply_recoil(1.0);
        let light_kick = r1.pitch_offset.abs();

        let mut r2 = RecoilState::new();
        r2.apply_recoil(2.0);
        let heavy_kick = r2.pitch_offset.abs();

        assert!(heavy_kick > light_kick);
    }

    #[test]
    fn test_zero_recoil_no_effect() {
        let mut r = RecoilState::new();
        r.apply_recoil(0.0);
        assert_eq!(r.pitch_offset, 0.0);
    }

    #[test]
    fn test_recovery_reduces_offset() {
        let mut r = RecoilState::new();
        r.apply_recoil(1.0);
        let initial = r.pitch_offset.abs();
        r.tick_recovery();
        assert!(r.pitch_offset.abs() < initial);
    }

    #[test]
    fn test_full_recovery_after_many_ticks() {
        let mut r = RecoilState::new();
        r.apply_recoil(1.0);
        for _ in 0..100 {
            r.tick_recovery();
        }
        assert!(!r.is_active());
    }

    #[test]
    fn test_recoil_clamped() {
        let mut r = RecoilState::new();
        for _ in 0..50 {
            r.apply_recoil(2.0);
        }
        assert!(r.pitch_offset.abs() <= r.max_pitch);
        assert!(r.yaw_offset.abs() <= r.max_yaw);
    }

    #[test]
    fn test_control_enchant_reduces_recoil() {
        assert_eq!(effective_recoil(1.0, 0), 1.0);
        assert!((effective_recoil(1.0, 1) - 0.7).abs() < 0.001);
        assert!((effective_recoil(1.0, 2) - 0.5).abs() < 0.001);
        assert!((effective_recoil(1.0, 3) - 0.3).abs() < 0.001);
    }
}
