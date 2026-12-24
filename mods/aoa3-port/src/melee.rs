//! Melee weapon rules: swords, greatblades, mauls.
//! Pure logic — no game types.

/// Category of melee weapon, determines attack behavior.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeleeCategory {
    Sword,
    Greatblade,
    Maul,
}

/// Stats for a melee weapon.
#[derive(Debug, Clone)]
pub struct MeleeStats {
    pub category: MeleeCategory,
    pub damage: f64,
    pub attack_speed: f64,
    pub knockback: f64,
    pub sweep_range: f64,
}

impl MeleeStats {
    pub fn sword(damage: f64) -> Self {
        Self {
            category: MeleeCategory::Sword,
            damage,
            attack_speed: 1.6,
            knockback: 0.0,
            sweep_range: 1.0,
        }
    }

    pub fn greatblade(damage: f64) -> Self {
        Self {
            category: MeleeCategory::Greatblade,
            damage,
            attack_speed: 1.0,
            knockback: 0.0,
            sweep_range: 2.5,
        }
    }

    pub fn maul(damage: f64, knockback: f64) -> Self {
        Self {
            category: MeleeCategory::Maul,
            damage,
            attack_speed: 0.6,
            knockback,
            sweep_range: 0.0,
        }
    }
}

/// DPS calculation for comparing weapons.
pub fn dps(stats: &MeleeStats) -> f64 {
    stats.damage * stats.attack_speed
}

/// Number of entities hit by a sweep attack.
pub fn sweep_targets(stats: &MeleeStats, nearby_count: u32) -> u32 {
    if stats.sweep_range <= 0.0 {
        return 0;
    }
    nearby_count
}

/// Effective knockback including weapon and enchantment.
pub fn total_knockback(stats: &MeleeStats, enchant_levels: u32) -> f64 {
    stats.knockback + (enchant_levels as f64 * 0.5)
}

/// Greatblades deal bonus damage on a full-charge sweep.
pub fn sweep_damage(stats: &MeleeStats, base_hit: f64, charge_fraction: f64) -> f64 {
    match stats.category {
        MeleeCategory::Greatblade => {
            if charge_fraction >= 0.9 {
                base_hit * 0.75
            } else {
                base_hit * 0.5 * charge_fraction
            }
        }
        MeleeCategory::Sword => base_hit * 0.5 * charge_fraction,
        MeleeCategory::Maul => 0.0,
    }
}

/// Blaster firing rules: consumes energy instead of ammo items.
pub fn blaster_try_fire(
    energy: f64,
    energy_cost: f64,
    cooldown_remaining: u32,
) -> BlasterFireResult {
    if cooldown_remaining > 0 {
        return BlasterFireResult::OnCooldown;
    }
    if energy < energy_cost {
        return BlasterFireResult::NoEnergy;
    }
    BlasterFireResult::Fire {
        energy_consumed: energy_cost,
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum BlasterFireResult {
    Fire { energy_consumed: f64 },
    OnCooldown,
    NoEnergy,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sword_dps() {
        let stats = MeleeStats::sword(7.0);
        let result = dps(&stats);
        assert!((result - 11.2).abs() < 0.001);
    }

    #[test]
    fn test_greatblade_slower_but_stronger() {
        let sword = MeleeStats::sword(7.0);
        let gb = MeleeStats::greatblade(14.0);
        assert!(gb.damage > sword.damage);
        assert!(gb.attack_speed < sword.attack_speed);
        assert!(gb.sweep_range > sword.sweep_range);
    }

    #[test]
    fn test_maul_knockback() {
        let stats = MeleeStats::maul(12.0, 2.0);
        assert_eq!(total_knockback(&stats, 0), 2.0);
        assert!((total_knockback(&stats, 2) - 3.0).abs() < 0.001);
    }

    #[test]
    fn test_maul_no_sweep() {
        let stats = MeleeStats::maul(12.0, 2.0);
        assert_eq!(sweep_targets(&stats, 5), 0);
        assert_eq!(sweep_damage(&stats, 12.0, 1.0), 0.0);
    }

    #[test]
    fn test_greatblade_full_charge_sweep() {
        let stats = MeleeStats::greatblade(14.0);
        let dmg = sweep_damage(&stats, 14.0, 1.0);
        assert!((dmg - 10.5).abs() < 0.001);
    }

    #[test]
    fn test_greatblade_partial_charge_sweep() {
        let stats = MeleeStats::greatblade(14.0);
        let dmg = sweep_damage(&stats, 14.0, 0.5);
        assert!((dmg - 3.5).abs() < 0.001);
    }

    #[test]
    fn test_sword_sweep_damage() {
        let stats = MeleeStats::sword(7.0);
        let dmg = sweep_damage(&stats, 7.0, 1.0);
        assert!((dmg - 3.5).abs() < 0.001);
    }

    #[test]
    fn test_blaster_fire_consumes_energy() {
        let result = blaster_try_fire(50.0, 10.0, 0);
        assert_eq!(result, BlasterFireResult::Fire { energy_consumed: 10.0 });
    }

    #[test]
    fn test_blaster_no_energy() {
        let result = blaster_try_fire(5.0, 10.0, 0);
        assert_eq!(result, BlasterFireResult::NoEnergy);
    }

    #[test]
    fn test_blaster_on_cooldown() {
        let result = blaster_try_fire(50.0, 10.0, 3);
        assert_eq!(result, BlasterFireResult::OnCooldown);
    }

    #[test]
    fn test_sweep_targets() {
        let sword = MeleeStats::sword(7.0);
        assert_eq!(sweep_targets(&sword, 3), 3);
        let maul = MeleeStats::maul(12.0, 2.0);
        assert_eq!(sweep_targets(&maul, 3), 0);
    }
}
