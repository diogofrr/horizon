//! Skill-based ability unlock system.
//! Abilities are passive bonuses or active powers unlocked at specific skill levels.

use crate::rules::SkillKind;

#[derive(Debug, Clone, PartialEq)]
pub struct Ability {
    pub id: &'static str,
    pub name: &'static str,
    pub skill: SkillKind,
    pub level_required: u32,
    pub description: &'static str,
    pub kind: AbilityKind,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AbilityKind {
    Passive(PassiveEffect),
    Active { cooldown_ticks: u32 },
}

#[derive(Debug, Clone, PartialEq)]
pub enum PassiveEffect {
    DamageBoost { factor: f64 },
    SpeedBoost { factor: f64 },
    XpBoost { factor: f64 },
    LootBoost { factor: f64 },
    HealthBoost { amount: f64 },
    Resistance { damage_type: &'static str, factor: f64 },
    Custom,
}

pub fn abilities() -> Vec<Ability> {
    vec![
        // Augury — divination/supernatural perception
        Ability {
            id: "augury_sense",
            name: "Augury Sense",
            skill: SkillKind::Augury,
            level_required: 10,
            description: "Nearby hostile mobs glow through walls",
            kind: AbilityKind::Passive(PassiveEffect::Custom),
        },
        Ability {
            id: "augury_fortune",
            name: "Fortune's Favor",
            skill: SkillKind::Augury,
            level_required: 40,
            description: "Increased loot drop rates",
            kind: AbilityKind::Passive(PassiveEffect::LootBoost { factor: 1.15 }),
        },
        Ability {
            id: "augury_foresight",
            name: "Foresight",
            skill: SkillKind::Augury,
            level_required: 80,
            description: "Brief invulnerability after taking fatal damage", // assumed cooldown
            kind: AbilityKind::Active { cooldown_ticks: 6000 },
        },

        // Butchery — combat/killing efficiency
        Ability {
            id: "butchery_sharp",
            name: "Sharp Edge",
            skill: SkillKind::Butchery,
            level_required: 10,
            description: "Melee attacks deal 5% more damage",
            kind: AbilityKind::Passive(PassiveEffect::DamageBoost { factor: 1.05 }),
        },
        Ability {
            id: "butchery_cleave",
            name: "Cleave",
            skill: SkillKind::Butchery,
            level_required: 50,
            description: "Melee attacks hit an extra target",
            kind: AbilityKind::Passive(PassiveEffect::Custom),
        },
        Ability {
            id: "butchery_execute",
            name: "Execute",
            skill: SkillKind::Butchery,
            level_required: 90,
            description: "Enemies below 15% health take double melee damage",
            kind: AbilityKind::Passive(PassiveEffect::Custom),
        },

        // Creation — crafting/building
        Ability {
            id: "creation_efficiency",
            name: "Efficient Crafting",
            skill: SkillKind::Creation,
            level_required: 15,
            description: "10% chance to not consume materials",
            kind: AbilityKind::Passive(PassiveEffect::Custom),
        },
        Ability {
            id: "creation_mastery",
            name: "Master Crafter",
            skill: SkillKind::Creation,
            level_required: 60,
            description: "Crafted items have boosted durability",
            kind: AbilityKind::Passive(PassiveEffect::Custom),
        },

        // Expedition — exploration/movement
        Ability {
            id: "expedition_stride",
            name: "Long Stride",
            skill: SkillKind::Expedition,
            level_required: 10,
            description: "5% movement speed increase",
            kind: AbilityKind::Passive(PassiveEffect::SpeedBoost { factor: 1.05 }),
        },
        Ability {
            id: "expedition_pathfinder",
            name: "Pathfinder",
            skill: SkillKind::Expedition,
            level_required: 40,
            description: "No slowdown in difficult terrain",
            kind: AbilityKind::Passive(PassiveEffect::Custom),
        },
        Ability {
            id: "expedition_blink",
            name: "Blink",
            skill: SkillKind::Expedition,
            level_required: 75,
            description: "Short-range teleport",
            kind: AbilityKind::Active { cooldown_ticks: 400 },
        },

        // Extraction — mining
        Ability {
            id: "extraction_haste",
            name: "Mining Haste",
            skill: SkillKind::Extraction,
            level_required: 10,
            description: "5% faster mining speed",
            kind: AbilityKind::Passive(PassiveEffect::Custom),
        },
        Ability {
            id: "extraction_yield",
            name: "Rich Veins",
            skill: SkillKind::Extraction,
            level_required: 50,
            description: "Chance for double ore drops",
            kind: AbilityKind::Passive(PassiveEffect::LootBoost { factor: 1.25 }),
        },

        // Foraging — gathering plants/natural resources
        Ability {
            id: "foraging_green_thumb",
            name: "Green Thumb",
            skill: SkillKind::Foraging,
            level_required: 10,
            description: "Crops grow 10% faster nearby",
            kind: AbilityKind::Passive(PassiveEffect::Custom),
        },
        Ability {
            id: "foraging_harvest",
            name: "Bountiful Harvest",
            skill: SkillKind::Foraging,
            level_required: 45,
            description: "Increased crop yields",
            kind: AbilityKind::Passive(PassiveEffect::LootBoost { factor: 1.20 }),
        },

        // Hauling — inventory/carrying
        Ability {
            id: "hauling_pack",
            name: "Heavy Lifter",
            skill: SkillKind::Hauling,
            level_required: 15,
            description: "Reduced speed penalty from heavy armor",
            kind: AbilityKind::Passive(PassiveEffect::SpeedBoost { factor: 1.05 }),
        },
        Ability {
            id: "hauling_endurance",
            name: "Endurance",
            skill: SkillKind::Hauling,
            level_required: 50,
            description: "2 extra hearts of max health",
            kind: AbilityKind::Passive(PassiveEffect::HealthBoost { amount: 4.0 }),
        },

        // Hunter — ranged combat
        Ability {
            id: "hunter_aim",
            name: "Steady Aim",
            skill: SkillKind::Hunter,
            level_required: 10,
            description: "5% more ranged damage",
            kind: AbilityKind::Passive(PassiveEffect::DamageBoost { factor: 1.05 }),
        },
        Ability {
            id: "hunter_crit",
            name: "Critical Shot",
            skill: SkillKind::Hunter,
            level_required: 55,
            description: "15% chance for critical ranged hit",
            kind: AbilityKind::Passive(PassiveEffect::Custom),
        },
        Ability {
            id: "hunter_multishot",
            name: "Multishot",
            skill: SkillKind::Hunter,
            level_required: 85,
            description: "Guns fire an extra projectile", // assumed
            kind: AbilityKind::Passive(PassiveEffect::Custom),
        },

        // Infusion — magical enhancement
        Ability {
            id: "infusion_attune",
            name: "Attunement",
            skill: SkillKind::Infusion,
            level_required: 10,
            description: "5% XP boost to all skills",
            kind: AbilityKind::Passive(PassiveEffect::XpBoost { factor: 1.05 }),
        },
        Ability {
            id: "infusion_empower",
            name: "Empower",
            skill: SkillKind::Infusion,
            level_required: 50,
            description: "Staff damage increased by 15%",
            kind: AbilityKind::Passive(PassiveEffect::DamageBoost { factor: 1.15 }),
        },
        Ability {
            id: "infusion_overflow",
            name: "Mana Overflow",
            skill: SkillKind::Infusion,
            level_required: 80,
            description: "Spirit regen doubled for 10 seconds", // assumed cooldown
            kind: AbilityKind::Active { cooldown_ticks: 1200 },
        },

        // Innervation — healing/recovery
        Ability {
            id: "innervation_vitality",
            name: "Vitality",
            skill: SkillKind::Innervation,
            level_required: 10,
            description: "Natural health regen 10% faster",
            kind: AbilityKind::Passive(PassiveEffect::Custom),
        },
        Ability {
            id: "innervation_resilience",
            name: "Resilience",
            skill: SkillKind::Innervation,
            level_required: 40,
            description: "10% reduced damage from all sources",
            kind: AbilityKind::Passive(PassiveEffect::Resistance {
                damage_type: "all",
                factor: 0.90,
            }),
        },
        Ability {
            id: "innervation_heal",
            name: "Healing Surge",
            skill: SkillKind::Innervation,
            level_required: 70,
            description: "Instantly restore 6 hearts",
            kind: AbilityKind::Active { cooldown_ticks: 2400 },
        },
    ]
}

pub fn unlocked_abilities(skill: SkillKind, level: u32) -> Vec<&'static str> {
    abilities()
        .iter()
        .filter(|a| a.skill == skill && level >= a.level_required)
        .map(|a| a.id)
        .collect()
}

pub fn newly_unlocked(skill: SkillKind, old_level: u32, new_level: u32) -> Vec<&'static str> {
    abilities()
        .iter()
        .filter(|a| a.skill == skill && old_level < a.level_required && new_level >= a.level_required)
        .map(|a| a.id)
        .collect()
}

pub fn get_passive_damage_boost(skill: SkillKind, level: u32) -> f64 {
    let mut total = 1.0;
    for ability in abilities() {
        if ability.skill == skill && level >= ability.level_required {
            if let AbilityKind::Passive(PassiveEffect::DamageBoost { factor }) = ability.kind {
                total *= factor;
            }
        }
    }
    total
}

pub fn get_passive_speed_boost(skill: SkillKind, level: u32) -> f64 {
    let mut total = 1.0;
    for ability in abilities() {
        if ability.skill == skill && level >= ability.level_required {
            if let AbilityKind::Passive(PassiveEffect::SpeedBoost { factor }) = ability.kind {
                total *= factor;
            }
        }
    }
    total
}

pub fn get_passive_xp_boost(level: u32) -> f64 {
    let mut total = 1.0;
    for ability in abilities() {
        if ability.skill == SkillKind::Infusion && level >= ability.level_required {
            if let AbilityKind::Passive(PassiveEffect::XpBoost { factor }) = ability.kind {
                total *= factor;
            }
        }
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_no_abilities_at_level_1() {
        for skill in &SkillKind::ALL {
            let unlocked = unlocked_abilities(*skill, 1);
            assert!(unlocked.is_empty(), "{:?} has abilities at level 1", skill);
        }
    }

    #[test]
    fn test_abilities_unlock_at_threshold() {
        let unlocked = unlocked_abilities(SkillKind::Butchery, 10);
        assert!(unlocked.contains(&"butchery_sharp"));
        assert!(!unlocked.contains(&"butchery_cleave"));
    }

    #[test]
    fn test_all_abilities_unlock_at_max() {
        for skill in &SkillKind::ALL {
            let at_max = unlocked_abilities(*skill, 1000);
            let total_for_skill = abilities().iter().filter(|a| a.skill == *skill).count();
            assert_eq!(
                at_max.len(),
                total_for_skill,
                "{:?}: not all abilities unlocked at max level",
                skill
            );
        }
    }

    #[test]
    fn test_newly_unlocked_on_levelup() {
        let new = newly_unlocked(SkillKind::Expedition, 9, 10);
        assert!(new.contains(&"expedition_stride"));

        let none = newly_unlocked(SkillKind::Expedition, 10, 11);
        assert!(none.is_empty());
    }

    #[test]
    fn test_passive_damage_boost() {
        let boost_low = get_passive_damage_boost(SkillKind::Butchery, 5);
        assert_eq!(boost_low, 1.0);

        let boost_high = get_passive_damage_boost(SkillKind::Butchery, 10);
        assert!((boost_high - 1.05).abs() < 0.001);
    }

    #[test]
    fn test_passive_speed_boost() {
        let boost = get_passive_speed_boost(SkillKind::Expedition, 10);
        assert!((boost - 1.05).abs() < 0.001);
    }

    #[test]
    fn test_xp_boost_from_infusion() {
        let no_boost = get_passive_xp_boost(5);
        assert_eq!(no_boost, 1.0);

        let boosted = get_passive_xp_boost(10);
        assert!((boosted - 1.05).abs() < 0.001);
    }

    #[test]
    fn test_no_duplicate_ability_ids() {
        let all = abilities();
        let mut ids: Vec<&str> = all.iter().map(|a| a.id).collect();
        let orig_len = ids.len();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), orig_len, "Duplicate ability IDs found");
    }

    #[test]
    fn test_all_skills_have_abilities() {
        for skill in &SkillKind::ALL {
            let count = abilities().iter().filter(|a| a.skill == *skill).count();
            assert!(count >= 2, "{:?} has fewer than 2 abilities", skill);
        }
    }

    #[test]
    fn test_ability_levels_ascending() {
        for skill in &SkillKind::ALL {
            let mut skill_abilities: Vec<u32> = abilities()
                .iter()
                .filter(|a| a.skill == *skill)
                .map(|a| a.level_required)
                .collect();
            let orig = skill_abilities.clone();
            skill_abilities.sort();
            assert_eq!(orig, skill_abilities, "{:?}: abilities not in ascending level order", skill);
        }
    }
}
