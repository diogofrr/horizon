//! AoA custom enchantments.
//! Pure rules for each enchantment's effect.

#[derive(Debug, Clone, PartialEq)]
pub struct AoaEnchantment {
    pub id: &'static str,
    pub name: &'static str,
    pub max_level: u32,
    pub description: &'static str,
    pub target: EnchantTarget,
    pub is_curse: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EnchantTarget {
    Staff,
    Gun,
    Shotgun,
    Blaster,
    Greatblade,
    Maul,
    AnyWeapon,
    AnyArmor,
}

pub fn enchantments() -> Vec<AoaEnchantment> {
    vec![
        AoaEnchantment {
            id: "archmage",
            name: "Archmage",
            max_level: 3,
            description: "Reduces rune cost of staves by 1 rune per level",
            target: EnchantTarget::Staff,
            is_curse: false,
        },
        AoaEnchantment {
            id: "brace",
            name: "Brace",
            max_level: 1,
            description: "Allows firing weapon from offhand",
            target: EnchantTarget::Gun,
            is_curse: false,
        },
        AoaEnchantment {
            id: "control",
            name: "Control",
            max_level: 3,
            description: "Reduces recoil on guns",
            target: EnchantTarget::Gun,
            is_curse: false,
        },
        AoaEnchantment {
            id: "crush",
            name: "Crush",
            max_level: 3,
            description: "Increases knockback on mauls",
            target: EnchantTarget::Maul,
            is_curse: false,
        },
        AoaEnchantment {
            id: "form",
            name: "Form",
            max_level: 3,
            description: "Reduces pellet spread on shotguns",
            target: EnchantTarget::Shotgun,
            is_curse: false,
        },
        AoaEnchantment {
            id: "fragment",
            name: "Fragment",
            max_level: 2,
            description: "Projectiles split into fragments on impact",
            target: EnchantTarget::Gun,
            is_curse: false,
        },
        AoaEnchantment {
            id: "greed",
            name: "Curse of Greed",
            max_level: 3,
            description: "Increases rune/ammo/energy cost",
            target: EnchantTarget::AnyWeapon,
            is_curse: true,
        },
        AoaEnchantment {
            id: "intervention",
            name: "Intervention",
            max_level: 3,
            description: "Prevents item loss on death, chance to lose enchantment",
            target: EnchantTarget::AnyWeapon,
            is_curse: false,
        },
        AoaEnchantment {
            id: "recharge",
            name: "Recharge",
            max_level: 3,
            description: "Reduces energy consumption of blasters",
            target: EnchantTarget::Blaster,
            is_curse: false,
        },
        AoaEnchantment {
            id: "sever",
            name: "Sever",
            max_level: 3,
            description: "Increases critical strike damage with greatblades",
            target: EnchantTarget::Greatblade,
            is_curse: false,
        },
        AoaEnchantment {
            id: "shell",
            name: "Shell",
            max_level: 3,
            description: "Increases damage dealt by guns",
            target: EnchantTarget::Gun,
            is_curse: false,
        },
    ]
}

/// Archmage: reduce rune cost by level (minimum 0).
pub fn archmage_rune_reduction(level: u32) -> u32 {
    level
}

/// Control: recoil multiplier per level.
pub fn control_recoil_multiplier(level: u32) -> f64 {
    match level {
        0 => 1.0,
        1 => 0.7,
        2 => 0.5,
        _ => 0.3,
    }
}

/// Crush: extra knockback per level.
pub fn crush_extra_knockback(level: u32) -> f64 {
    level as f64 * 0.5
}

/// Form: pellet spread multiplier per level.
pub fn form_spread_multiplier(level: u32) -> f64 {
    match level {
        0 => 1.0,
        1 => 0.75,
        2 => 0.55,
        _ => 0.4,
    }
}

/// Greed: extra ammo/rune/energy cost multiplier (curse).
pub fn greed_cost_multiplier(level: u32) -> f64 {
    1.0 + level as f64 * 0.25
}

/// Intervention: chance to keep item on death (per level).
pub fn intervention_save_chance(level: u32) -> f64 {
    match level {
        0 => 0.0,
        1 => 0.5,
        2 => 0.7,
        _ => 0.85,
    }
}

/// Recharge: energy cost multiplier per level.
pub fn recharge_energy_multiplier(level: u32) -> f64 {
    match level {
        0 => 1.0,
        1 => 0.85,
        2 => 0.70,
        _ => 0.55,
    }
}

/// Sever: critical damage multiplier per level.
pub fn sever_crit_multiplier(level: u32) -> f64 {
    1.0 + level as f64 * 0.15
}

/// Shell: gun damage multiplier per level.
pub fn shell_damage_multiplier(level: u32) -> f64 {
    1.0 + level as f64 * 0.1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_enchantments_registered() {
        let e = enchantments();
        assert_eq!(e.len(), 11);
    }

    #[test]
    fn test_no_duplicate_ids() {
        let e = enchantments();
        let mut ids: Vec<&str> = e.iter().map(|x| x.id).collect();
        let n = ids.len();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), n);
    }

    #[test]
    fn test_only_one_curse() {
        let curses: Vec<_> = enchantments().into_iter().filter(|e| e.is_curse).collect();
        assert_eq!(curses.len(), 1);
        assert_eq!(curses[0].id, "greed");
    }

    #[test]
    fn test_archmage_reduces_runes() {
        assert_eq!(archmage_rune_reduction(0), 0);
        assert_eq!(archmage_rune_reduction(1), 1);
        assert_eq!(archmage_rune_reduction(3), 3);
    }

    #[test]
    fn test_control_reduces_recoil() {
        assert_eq!(control_recoil_multiplier(0), 1.0);
        assert!(control_recoil_multiplier(1) < 1.0);
        assert!(control_recoil_multiplier(2) < control_recoil_multiplier(1));
    }

    #[test]
    fn test_crush_adds_knockback() {
        assert_eq!(crush_extra_knockback(0), 0.0);
        assert_eq!(crush_extra_knockback(2), 1.0);
    }

    #[test]
    fn test_greed_increases_cost() {
        assert_eq!(greed_cost_multiplier(0), 1.0);
        assert!((greed_cost_multiplier(1) - 1.25).abs() < 0.001);
        assert!((greed_cost_multiplier(3) - 1.75).abs() < 0.001);
    }

    #[test]
    fn test_shell_increases_damage() {
        assert_eq!(shell_damage_multiplier(0), 1.0);
        assert!((shell_damage_multiplier(1) - 1.1).abs() < 0.001);
        assert!((shell_damage_multiplier(3) - 1.3).abs() < 0.001);
    }

    #[test]
    fn test_recharge_reduces_energy() {
        assert!(recharge_energy_multiplier(1) < 1.0);
        assert!(recharge_energy_multiplier(3) < recharge_energy_multiplier(1));
    }

    #[test]
    fn test_sever_increases_crit() {
        assert!((sever_crit_multiplier(1) - 1.15).abs() < 0.001);
        assert!((sever_crit_multiplier(3) - 1.45).abs() < 0.001);
    }

    #[test]
    fn test_intervention_chance_scales() {
        assert_eq!(intervention_save_chance(0), 0.0);
        assert!(intervention_save_chance(3) > intervention_save_chance(1));
    }
}
