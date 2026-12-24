//! Weapon system rules: guns, staves, and other AoA weapon categories.
//! Pure logic — no game types.

/// Fire mode for ranged weapons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FireMode {
    SemiAuto,
    FullAuto,
}

/// Stats for a gun-type weapon.
#[derive(Debug, Clone)]
pub struct GunStats {
    pub damage: f64,
    pub ticks_between_shots: u32,
    pub recoil: f64,
    pub fire_mode: FireMode,
    pub ammo_id: &'static str,
    pub projectile_count: u32,
    pub projectile_spread: f64,
}

impl GunStats {
    pub fn standard(damage: f64, fire_rate: u32, ammo: &'static str) -> Self {
        Self {
            damage,
            ticks_between_shots: fire_rate,
            recoil: 1.0,
            fire_mode: FireMode::SemiAuto,
            ammo_id: ammo,
            projectile_count: 1,
            projectile_spread: 0.0,
        }
    }

    pub fn shotgun(damage: f64, fire_rate: u32, ammo: &'static str, pellets: u32, spread: f64) -> Self {
        Self {
            damage,
            ticks_between_shots: fire_rate,
            recoil: 1.5,
            fire_mode: FireMode::SemiAuto,
            ammo_id: ammo,
            projectile_count: pellets,
            projectile_spread: spread,
        }
    }

    pub fn full_auto(damage: f64, fire_rate: u32, ammo: &'static str) -> Self {
        Self {
            damage,
            ticks_between_shots: fire_rate,
            recoil: 0.5,
            fire_mode: FireMode::FullAuto,
            ammo_id: ammo,
            projectile_count: 1,
            projectile_spread: 0.0,
        }
    }
}

/// Rune cost for a staff cast.
#[derive(Debug, Clone)]
pub struct RuneCost {
    pub rune_id: &'static str,
    pub count: u32,
}

impl RuneCost {
    pub fn new(rune_id: &'static str, count: u32) -> Self {
        Self { rune_id, count }
    }
}

/// Stats for a staff-type weapon.
#[derive(Debug, Clone)]
pub struct StaffStats {
    pub damage: f64,
    pub cast_delay_ticks: u32,
    pub rune_costs: Vec<RuneCost>,
    pub max_stored_casts: u32,
}

impl StaffStats {
    pub fn new(damage: f64, rune_costs: Vec<RuneCost>) -> Self {
        Self {
            damage,
            cast_delay_ticks: 24, // vanilla AoA default
            rune_costs,
            max_stored_casts: 0,
        }
    }

    pub fn with_stored_casts(mut self, max: u32) -> Self {
        self.max_stored_casts = max;
        self
    }
}

/// State for a gun being used by a player.
#[derive(Debug, Clone)]
pub struct GunState {
    pub cooldown_ticks: u32,
    pub is_firing: bool,
}

impl GunState {
    pub fn new() -> Self {
        Self {
            cooldown_ticks: 0,
            is_firing: false,
        }
    }

    /// Tick down the cooldown. Returns true if the gun can fire.
    pub fn tick(&mut self) -> bool {
        if self.cooldown_ticks > 0 {
            self.cooldown_ticks -= 1;
        }
        self.cooldown_ticks == 0
    }

    /// Attempt to fire. Returns the number of projectiles to spawn.
    pub fn try_fire(&mut self, stats: &GunStats, has_ammo: bool) -> FireResult {
        if self.cooldown_ticks > 0 {
            return FireResult::OnCooldown;
        }
        if !has_ammo {
            return FireResult::NoAmmo;
        }
        self.cooldown_ticks = stats.ticks_between_shots;
        FireResult::Fire {
            damage: stats.damage,
            projectile_count: stats.projectile_count,
            spread: stats.projectile_spread,
            recoil: stats.recoil,
        }
    }
}

/// State for a staff being used.
#[derive(Debug, Clone)]
pub struct StaffState {
    pub cooldown_ticks: u32,
    pub stored_casts: u32,
}

impl StaffState {
    pub fn new() -> Self {
        Self {
            cooldown_ticks: 0,
            stored_casts: 0,
        }
    }

    pub fn tick(&mut self) -> bool {
        if self.cooldown_ticks > 0 {
            self.cooldown_ticks -= 1;
        }
        self.cooldown_ticks == 0
    }

    /// Attempt to cast. Returns the damage if successful.
    pub fn try_cast(&mut self, stats: &StaffStats, has_runes: bool) -> CastResult {
        if self.cooldown_ticks > 0 {
            return CastResult::OnCooldown;
        }
        if self.stored_casts > 0 {
            self.stored_casts -= 1;
            self.cooldown_ticks = stats.cast_delay_ticks;
            return CastResult::Cast { damage: stats.damage, consumed_runes: false };
        }
        if !has_runes {
            return CastResult::NoRunes;
        }
        self.cooldown_ticks = stats.cast_delay_ticks;
        CastResult::Cast { damage: stats.damage, consumed_runes: true }
    }

    /// Store a cast for later use (pre-charging).
    pub fn store_cast(&mut self, stats: &StaffStats, has_runes: bool) -> bool {
        if self.stored_casts >= stats.max_stored_casts || !has_runes {
            return false;
        }
        self.stored_casts += 1;
        true
    }
}

/// Result of attempting to fire a gun.
#[derive(Debug, Clone, PartialEq)]
pub enum FireResult {
    Fire {
        damage: f64,
        projectile_count: u32,
        spread: f64,
        recoil: f64,
    },
    OnCooldown,
    NoAmmo,
}

/// Result of attempting to cast a staff.
#[derive(Debug, Clone, PartialEq)]
pub enum CastResult {
    Cast { damage: f64, consumed_runes: bool },
    OnCooldown,
    NoRunes,
}

/// Stats for a blaster (uses Energy resource instead of ammo items).
#[derive(Debug, Clone)]
pub struct BlasterStats {
    pub damage: f64,
    pub ticks_between_shots: u32,
    pub energy_cost: f64,
}

impl BlasterStats {
    pub fn new(damage: f64, fire_rate: u32, energy_cost: f64) -> Self {
        Self {
            damage,
            ticks_between_shots: fire_rate,
            energy_cost,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gun_fire_cycle() {
        let stats = GunStats::standard(10.0, 5, "aoa3:limonite_bullet");
        let mut state = GunState::new();

        let result = state.try_fire(&stats, true);
        assert!(matches!(result, FireResult::Fire { damage, .. } if damage == 10.0));
        assert_eq!(state.cooldown_ticks, 5);

        let result = state.try_fire(&stats, true);
        assert_eq!(result, FireResult::OnCooldown);

        for _ in 0..5 {
            state.tick();
        }
        assert!(state.tick() || state.cooldown_ticks == 0);
    }

    #[test]
    fn test_gun_no_ammo() {
        let stats = GunStats::standard(10.0, 5, "aoa3:limonite_bullet");
        let mut state = GunState::new();

        let result = state.try_fire(&stats, false);
        assert_eq!(result, FireResult::NoAmmo);
    }

    #[test]
    fn test_shotgun_multiple_projectiles() {
        let stats = GunStats::shotgun(3.0, 10, "aoa3:spread_shot", 5, 12.0);
        let mut state = GunState::new();

        let result = state.try_fire(&stats, true);
        match result {
            FireResult::Fire { projectile_count, spread, .. } => {
                assert_eq!(projectile_count, 5);
                assert!((spread - 12.0).abs() < 0.001);
            }
            _ => panic!("Expected Fire"),
        }
    }

    #[test]
    fn test_full_auto_keeps_firing() {
        let stats = GunStats::full_auto(5.0, 2, "aoa3:metal_slug");
        let mut state = GunState::new();

        assert!(matches!(state.try_fire(&stats, true), FireResult::Fire { .. }));
        assert_eq!(state.cooldown_ticks, 2);
        state.tick();
        state.tick();
        assert!(matches!(state.try_fire(&stats, true), FireResult::Fire { .. }));
    }

    #[test]
    fn test_staff_cast_with_runes() {
        let stats = StaffStats::new(15.0, vec![
            RuneCost { rune_id: "aoa3:wind_rune", count: 2 },
        ]);
        let mut state = StaffState::new();

        let result = state.try_cast(&stats, true);
        match result {
            CastResult::Cast { damage, consumed_runes } => {
                assert_eq!(damage, 15.0);
                assert!(consumed_runes);
            }
            _ => panic!("Expected Cast"),
        }
        assert_eq!(state.cooldown_ticks, 24);
    }

    #[test]
    fn test_staff_no_runes() {
        let stats = StaffStats::new(15.0, vec![]);
        let mut state = StaffState::new();

        let result = state.try_cast(&stats, false);
        assert_eq!(result, CastResult::NoRunes);
    }

    #[test]
    fn test_staff_stored_casts() {
        let stats = StaffStats::new(15.0, vec![]).with_stored_casts(3);
        let mut state = StaffState::new();

        assert!(state.store_cast(&stats, true));
        assert!(state.store_cast(&stats, true));
        assert_eq!(state.stored_casts, 2);

        let result = state.try_cast(&stats, false);
        match result {
            CastResult::Cast { consumed_runes, .. } => assert!(!consumed_runes),
            _ => panic!("Expected Cast from stored"),
        }
        assert_eq!(state.stored_casts, 1);
    }

    #[test]
    fn test_staff_stored_casts_max() {
        let stats = StaffStats::new(15.0, vec![]).with_stored_casts(1);
        let mut state = StaffState::new();

        assert!(state.store_cast(&stats, true));
        assert!(!state.store_cast(&stats, true));
    }

    #[test]
    fn test_blaster_stats() {
        let stats = BlasterStats::new(8.0, 4, 5.0);
        assert_eq!(stats.damage, 8.0);
        assert_eq!(stats.ticks_between_shots, 4);
        assert_eq!(stats.energy_cost, 5.0);
    }
}
