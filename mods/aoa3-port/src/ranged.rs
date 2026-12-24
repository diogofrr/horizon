//! Ranged weapon rules: bows, crossbows, thrown weapons, cannons.
//! Pure logic — no game types.

/// Bow stats (custom AoA bows extend vanilla bow mechanics).
#[derive(Debug, Clone)]
pub struct BowStats {
    pub damage: f64,
    pub draw_time_ticks: u32,
    pub arrow_speed: f64,
    pub arrow_gravity: f64,
}

impl BowStats {
    pub fn new(damage: f64, draw_time: u32) -> Self {
        Self {
            damage,
            draw_time_ticks: draw_time,
            arrow_speed: 3.0, // vanilla default
            arrow_gravity: 0.05, // vanilla default
        }
    }

    pub fn fast(damage: f64) -> Self {
        Self::new(damage, 15) // faster than vanilla 20 ticks
    }
}

/// Crossbow stats (custom AoA crossbows extend vanilla crossbow).
#[derive(Debug, Clone)]
pub struct CrossbowStats {
    pub damage: f64,
    pub charge_time_ticks: u32,
    pub multishot_count: u32,
}

impl CrossbowStats {
    pub fn new(damage: f64, charge_time: u32) -> Self {
        Self {
            damage,
            charge_time_ticks: charge_time,
            multishot_count: 1,
        }
    }

    pub fn multishot(damage: f64, charge_time: u32, count: u32) -> Self {
        Self {
            damage,
            charge_time_ticks: charge_time,
            multishot_count: count,
        }
    }
}

/// Thrown weapon stats (consumable items that are thrown).
#[derive(Debug, Clone)]
pub struct ThrownStats {
    pub damage: f64,
    pub cooldown_ticks: u32,
    pub consumes_item: bool,
    pub gravity: f64,
}

impl ThrownStats {
    pub fn consumable(damage: f64, cooldown: u32) -> Self {
        Self {
            damage,
            cooldown_ticks: cooldown,
            consumes_item: true,
            gravity: 0.03,
        }
    }

    pub fn reusable(damage: f64, cooldown: u32) -> Self {
        Self {
            damage,
            cooldown_ticks: cooldown,
            consumes_item: false,
            gravity: 0.03,
        }
    }
}

/// Cannon stats (explosive projectile weapons).
#[derive(Debug, Clone)]
pub struct CannonStats {
    pub damage: f64,
    pub explosion_radius: f64,
    pub fire_rate_ticks: u32,
    pub ammo_id: &'static str,
    pub destroys_blocks: bool,
}

impl CannonStats {
    pub fn new(damage: f64, radius: f64, fire_rate: u32, ammo: &'static str) -> Self {
        Self {
            damage,
            explosion_radius: radius,
            fire_rate_ticks: fire_rate,
            ammo_id: ammo,
            destroys_blocks: false,
        }
    }
}

/// Bow charge state: how far the bow is drawn.
#[derive(Debug, Clone)]
pub struct BowChargeState {
    pub charge_ticks: u32,
}

impl BowChargeState {
    pub fn new() -> Self {
        Self { charge_ticks: 0 }
    }

    pub fn tick(&mut self) {
        self.charge_ticks += 1;
    }

    pub fn charge_fraction(&self, stats: &BowStats) -> f64 {
        let f = self.charge_ticks as f64 / stats.draw_time_ticks as f64;
        f.min(1.0)
    }

    pub fn release_damage(&self, stats: &BowStats) -> f64 {
        let charge = self.charge_fraction(stats);
        if charge < 0.1 {
            return 0.0;
        }
        stats.damage * charge * charge
    }

    pub fn is_critical(&self, stats: &BowStats) -> bool {
        self.charge_fraction(stats) >= 1.0
    }
}

/// Crossbow loading state.
#[derive(Debug, Clone)]
pub struct CrossbowLoadState {
    pub loading_ticks: u32,
    pub loaded: bool,
}

impl CrossbowLoadState {
    pub fn new() -> Self {
        Self {
            loading_ticks: 0,
            loaded: false,
        }
    }

    pub fn tick_loading(&mut self, stats: &CrossbowStats) {
        if self.loaded {
            return;
        }
        self.loading_ticks += 1;
        if self.loading_ticks >= stats.charge_time_ticks {
            self.loaded = true;
        }
    }

    pub fn try_fire(&mut self, stats: &CrossbowStats) -> CrossbowFireResult {
        if !self.loaded {
            return CrossbowFireResult::NotLoaded;
        }
        self.loaded = false;
        self.loading_ticks = 0;
        CrossbowFireResult::Fire {
            damage: stats.damage,
            projectile_count: stats.multishot_count,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum CrossbowFireResult {
    Fire { damage: f64, projectile_count: u32 },
    NotLoaded,
}

/// Thrown weapon state.
pub struct ThrownState {
    pub cooldown_remaining: u32,
}

impl ThrownState {
    pub fn new() -> Self {
        Self { cooldown_remaining: 0 }
    }

    pub fn tick(&mut self) {
        if self.cooldown_remaining > 0 {
            self.cooldown_remaining -= 1;
        }
    }

    pub fn try_throw(&mut self, stats: &ThrownStats, has_item: bool) -> ThrownResult {
        if self.cooldown_remaining > 0 {
            return ThrownResult::OnCooldown;
        }
        if stats.consumes_item && !has_item {
            return ThrownResult::NoItem;
        }
        self.cooldown_remaining = stats.cooldown_ticks;
        ThrownResult::Throw {
            damage: stats.damage,
            consumed: stats.consumes_item,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ThrownResult {
    Throw { damage: f64, consumed: bool },
    OnCooldown,
    NoItem,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bow_full_charge() {
        let stats = BowStats::new(9.0, 20);
        let mut charge = BowChargeState::new();
        for _ in 0..20 {
            charge.tick();
        }
        assert!(charge.is_critical(&stats));
        assert!((charge.release_damage(&stats) - 9.0).abs() < 0.001);
    }

    #[test]
    fn test_bow_half_charge() {
        let stats = BowStats::new(8.0, 20);
        let mut charge = BowChargeState::new();
        for _ in 0..10 {
            charge.tick();
        }
        assert!(!charge.is_critical(&stats));
        // damage = 8.0 * 0.5 * 0.5 = 2.0
        assert!((charge.release_damage(&stats) - 2.0).abs() < 0.001);
    }

    #[test]
    fn test_bow_no_damage_at_zero_charge() {
        let stats = BowStats::new(8.0, 20);
        let charge = BowChargeState::new();
        assert_eq!(charge.release_damage(&stats), 0.0);
    }

    #[test]
    fn test_bow_fast_variant() {
        let stats = BowStats::fast(10.0);
        assert_eq!(stats.draw_time_ticks, 15);
        let mut charge = BowChargeState::new();
        for _ in 0..15 {
            charge.tick();
        }
        assert!(charge.is_critical(&stats));
    }

    #[test]
    fn test_crossbow_load_and_fire() {
        let stats = CrossbowStats::new(12.0, 25);
        let mut load = CrossbowLoadState::new();
        assert_eq!(load.try_fire(&stats), CrossbowFireResult::NotLoaded);

        for _ in 0..25 {
            load.tick_loading(&stats);
        }
        assert!(load.loaded);

        let result = load.try_fire(&stats);
        assert_eq!(result, CrossbowFireResult::Fire { damage: 12.0, projectile_count: 1 });
        assert!(!load.loaded);
    }

    #[test]
    fn test_crossbow_multishot() {
        let stats = CrossbowStats::multishot(8.0, 25, 3);
        let mut load = CrossbowLoadState::new();
        for _ in 0..25 {
            load.tick_loading(&stats);
        }
        let result = load.try_fire(&stats);
        assert_eq!(result, CrossbowFireResult::Fire { damage: 8.0, projectile_count: 3 });
    }

    #[test]
    fn test_thrown_consumable() {
        let stats = ThrownStats::consumable(5.0, 10);
        let mut state = ThrownState::new();
        let result = state.try_throw(&stats, true);
        assert_eq!(result, ThrownResult::Throw { damage: 5.0, consumed: true });
        assert_eq!(state.cooldown_remaining, 10);
    }

    #[test]
    fn test_thrown_no_item() {
        let stats = ThrownStats::consumable(5.0, 10);
        let mut state = ThrownState::new();
        assert_eq!(state.try_throw(&stats, false), ThrownResult::NoItem);
    }

    #[test]
    fn test_thrown_reusable() {
        let stats = ThrownStats::reusable(7.0, 20);
        let mut state = ThrownState::new();
        let result = state.try_throw(&stats, false);
        assert_eq!(result, ThrownResult::Throw { damage: 7.0, consumed: false });
    }

    #[test]
    fn test_thrown_cooldown() {
        let stats = ThrownStats::consumable(5.0, 3);
        let mut state = ThrownState::new();
        state.try_throw(&stats, true);
        assert_eq!(state.try_throw(&stats, true), ThrownResult::OnCooldown);
        state.tick();
        state.tick();
        state.tick();
        let result = state.try_throw(&stats, true);
        assert_eq!(result, ThrownResult::Throw { damage: 5.0, consumed: true });
    }

    #[test]
    fn test_cannon_stats() {
        let stats = CannonStats::new(20.0, 4.0, 40, "aoa3:cannonball");
        assert_eq!(stats.damage, 20.0);
        assert_eq!(stats.explosion_radius, 4.0);
        assert!(!stats.destroys_blocks);
    }
}
