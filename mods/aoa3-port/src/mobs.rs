//! Mob definitions: hostile, passive, and dimension-specific creatures.
//! All entity IDs sourced from data/aoa3 lang file and entity tags.

use crate::bosses::DimensionId;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MobCategory {
    Hostile,
    Passive,
    Tameable,
    Npc,
    Fish,
    Ambient,
    Boss,
}

#[derive(Debug, Clone)]
pub struct MobStats {
    pub id: &'static str,
    pub name: &'static str,
    pub category: MobCategory,
    pub base_health: f64,
    pub base_damage: f64,
    pub dimension: Option<DimensionId>,
    pub drops_xp: bool,
}

pub fn overworld_mobs() -> Vec<MobStats> {
    vec![
        MobStats { id: "charger", name: "Charger", category: MobCategory::Hostile, base_health: 60.0, base_damage: 6.0, dimension: None, drops_xp: true },
        MobStats { id: "chomper", name: "Chomper", category: MobCategory::Hostile, base_health: 55.0, base_damage: 5.5, dimension: None, drops_xp: true },
        MobStats { id: "cyclops", name: "Cyclops", category: MobCategory::Hostile, base_health: 80.0, base_damage: 7.0, dimension: None, drops_xp: true },
        MobStats { id: "ghost", name: "Ghost", category: MobCategory::Hostile, base_health: 40.0, base_damage: 4.0, dimension: None, drops_xp: true },
        MobStats { id: "goblin", name: "Goblin", category: MobCategory::Hostile, base_health: 35.0, base_damage: 3.5, dimension: None, drops_xp: true },
        MobStats { id: "sasquatch", name: "Sasquatch", category: MobCategory::Hostile, base_health: 70.0, base_damage: 8.0, dimension: None, drops_xp: true },
        MobStats { id: "yeti", name: "Yeti", category: MobCategory::Hostile, base_health: 65.0, base_damage: 6.5, dimension: None, drops_xp: true },
        MobStats { id: "void_walker", name: "Void Walker", category: MobCategory::Hostile, base_health: 100.0, base_damage: 10.0, dimension: None, drops_xp: true },
        MobStats { id: "bush_baby", name: "Bush Baby", category: MobCategory::Passive, base_health: 20.0, base_damage: 0.0, dimension: None, drops_xp: false },
        MobStats { id: "pixon", name: "Pixon", category: MobCategory::Passive, base_health: 15.0, base_damage: 0.0, dimension: None, drops_xp: false },
        MobStats { id: "embrake", name: "Embrake", category: MobCategory::Hostile, base_health: 50.0, base_damage: 5.0, dimension: None, drops_xp: true },
        MobStats { id: "nospike", name: "Nospike", category: MobCategory::Hostile, base_health: 45.0, base_damage: 4.5, dimension: None, drops_xp: true },
        MobStats { id: "blue_gemtrap", name: "Blue Gemtrap", category: MobCategory::Hostile, base_health: 25.0, base_damage: 3.0, dimension: None, drops_xp: true },
        MobStats { id: "green_gemtrap", name: "Green Gemtrap", category: MobCategory::Hostile, base_health: 25.0, base_damage: 3.0, dimension: None, drops_xp: true },
        MobStats { id: "purple_gemtrap", name: "Purple Gemtrap", category: MobCategory::Hostile, base_health: 25.0, base_damage: 3.0, dimension: None, drops_xp: true },
        MobStats { id: "red_gemtrap", name: "Red Gemtrap", category: MobCategory::Hostile, base_health: 25.0, base_damage: 3.0, dimension: None, drops_xp: true },
        MobStats { id: "white_gemtrap", name: "White Gemtrap", category: MobCategory::Hostile, base_health: 25.0, base_damage: 3.0, dimension: None, drops_xp: true },
        MobStats { id: "yellow_gemtrap", name: "Yellow Gemtrap", category: MobCategory::Hostile, base_health: 25.0, base_damage: 3.0, dimension: None, drops_xp: true },
        MobStats { id: "tree_spirit", name: "Tree Spirit", category: MobCategory::Hostile, base_health: 55.0, base_damage: 5.0, dimension: None, drops_xp: true },
        MobStats { id: "skeletal_abomination", name: "Skeletal Abomination", category: MobCategory::Hostile, base_health: 100.0, base_damage: 9.0, dimension: None, drops_xp: true },
        MobStats { id: "echodar", name: "Echodar", category: MobCategory::Hostile, base_health: 50.0, base_damage: 5.0, dimension: None, drops_xp: true },
    ]
}

pub fn nether_mobs() -> Vec<MobStats> {
    vec![
        MobStats { id: "flamewalker", name: "Flamewalker", category: MobCategory::Hostile, base_health: 60.0, base_damage: 6.5, dimension: Some(DimensionId::Abyss), drops_xp: true },
        MobStats { id: "infernal", name: "Infernal", category: MobCategory::Hostile, base_health: 70.0, base_damage: 7.0, dimension: Some(DimensionId::Abyss), drops_xp: true },
        MobStats { id: "nethengeic_beast", name: "Nethengeic Beast", category: MobCategory::Hostile, base_health: 90.0, base_damage: 8.5, dimension: Some(DimensionId::Abyss), drops_xp: true },
        MobStats { id: "emperor_beast", name: "Emperor Beast", category: MobCategory::Hostile, base_health: 120.0, base_damage: 11.0, dimension: Some(DimensionId::Abyss), drops_xp: true },
    ]
}

pub fn precasia_mobs() -> Vec<MobStats> {
    vec![
        MobStats { id: "deinotherium", name: "Deinotherium", category: MobCategory::Hostile, base_health: 90.0, base_damage: 9.0, dimension: Some(DimensionId::Precasia), drops_xp: true },
        MobStats { id: "veloraptor", name: "Veloraptor", category: MobCategory::Hostile, base_health: 60.0, base_damage: 6.0, dimension: Some(DimensionId::Precasia), drops_xp: true },
        MobStats { id: "spinoledon", name: "Spinoledon", category: MobCategory::Hostile, base_health: 100.0, base_damage: 9.0, dimension: Some(DimensionId::Precasia), drops_xp: true },
        MobStats { id: "smilodon", name: "Smilodon", category: MobCategory::Hostile, base_health: 80.0, base_damage: 8.0, dimension: Some(DimensionId::Precasia), drops_xp: true },
        MobStats { id: "meganeuropsis", name: "Meganeuropsis", category: MobCategory::Hostile, base_health: 40.0, base_damage: 4.0, dimension: Some(DimensionId::Precasia), drops_xp: true },
        MobStats { id: "opteryx", name: "Opteryx", category: MobCategory::Hostile, base_health: 50.0, base_damage: 5.0, dimension: Some(DimensionId::Precasia), drops_xp: true },
        MobStats { id: "sailback", name: "Sailback", category: MobCategory::Hostile, base_health: 70.0, base_damage: 7.0, dimension: Some(DimensionId::Precasia), drops_xp: true },
    ]
}

pub fn haven_mobs() -> Vec<MobStats> {
    vec![
        MobStats { id: "arkback", name: "Arkback", category: MobCategory::Passive, base_health: 30.0, base_damage: 0.0, dimension: Some(DimensionId::Haven), drops_xp: false },
        MobStats { id: "chocaw", name: "Chocaw", category: MobCategory::Passive, base_health: 20.0, base_damage: 0.0, dimension: Some(DimensionId::Haven), drops_xp: false },
        MobStats { id: "tharafly", name: "Tharafly", category: MobCategory::Passive, base_health: 25.0, base_damage: 0.0, dimension: Some(DimensionId::Haven), drops_xp: false },
    ]
}

pub fn deep_mobs() -> Vec<MobStats> {
    vec![
        MobStats { id: "attercopus", name: "Attercopus", category: MobCategory::Hostile, base_health: 60.0, base_damage: 6.0, dimension: Some(DimensionId::Deeplands), drops_xp: true },
        MobStats { id: "horndron", name: "Horndron", category: MobCategory::Hostile, base_health: 80.0, base_damage: 8.0, dimension: Some(DimensionId::Deeplands), drops_xp: true },
        MobStats { id: "mason_beetle", name: "Mason Beetle", category: MobCategory::Hostile, base_health: 50.0, base_damage: 5.0, dimension: Some(DimensionId::Deeplands), drops_xp: true },
        MobStats { id: "scolopendis", name: "Scolopendis", category: MobCategory::Hostile, base_health: 70.0, base_damage: 7.0, dimension: Some(DimensionId::Deeplands), drops_xp: true },
    ]
}

pub fn aquatic_mobs() -> Vec<MobStats> {
    vec![
        MobStats { id: "reeftooth", name: "Reeftooth", category: MobCategory::Hostile, base_health: 50.0, base_damage: 5.0, dimension: Some(DimensionId::Lborean), drops_xp: true },
        MobStats { id: "parapiranha", name: "Parapiranha", category: MobCategory::Hostile, base_health: 30.0, base_damage: 3.5, dimension: Some(DimensionId::Lborean), drops_xp: true },
        MobStats { id: "hardened_parapiranha", name: "Hardened Parapiranha", category: MobCategory::Hostile, base_health: 50.0, base_damage: 5.0, dimension: Some(DimensionId::Lborean), drops_xp: true },
        MobStats { id: "hydrone", name: "Hydrone", category: MobCategory::Hostile, base_health: 60.0, base_damage: 6.0, dimension: Some(DimensionId::Lborean), drops_xp: true },
        MobStats { id: "dunkleosteus", name: "Dunkleosteus", category: MobCategory::Fish, base_health: 120.0, base_damage: 10.0, dimension: Some(DimensionId::Lborean), drops_xp: true },
    ]
}

pub fn giant_mobs() -> Vec<MobStats> {
    vec![
        MobStats { id: "ice_giant", name: "Ice Giant", category: MobCategory::Hostile, base_health: 150.0, base_damage: 12.0, dimension: None, drops_xp: true },
        MobStats { id: "leafy_giant", name: "Leafy Giant", category: MobCategory::Hostile, base_health: 130.0, base_damage: 10.0, dimension: None, drops_xp: true },
        MobStats { id: "sand_giant", name: "Sand Giant", category: MobCategory::Hostile, base_health: 140.0, base_damage: 11.0, dimension: Some(DimensionId::Barathos), drops_xp: true },
        MobStats { id: "stone_giant", name: "Stone Giant", category: MobCategory::Hostile, base_health: 160.0, base_damage: 13.0, dimension: Some(DimensionId::Deeplands), drops_xp: true },
        MobStats { id: "wood_giant", name: "Wood Giant", category: MobCategory::Hostile, base_health: 120.0, base_damage: 10.0, dimension: None, drops_xp: true },
    ]
}

pub fn fish_mobs() -> Vec<MobStats> {
    vec![
        MobStats { id: "candlefish", name: "Candlefish", category: MobCategory::Fish, base_health: 10.0, base_damage: 0.0, dimension: None, drops_xp: false },
        MobStats { id: "charred_char", name: "Charred Char", category: MobCategory::Fish, base_health: 10.0, base_damage: 0.0, dimension: None, drops_xp: false },
        MobStats { id: "crimson_skipper", name: "Crimson Skipper", category: MobCategory::Fish, base_health: 10.0, base_damage: 0.0, dimension: None, drops_xp: false },
        MobStats { id: "crimson_stripefish", name: "Crimson Stripefish", category: MobCategory::Fish, base_health: 10.0, base_damage: 0.0, dimension: None, drops_xp: false },
        MobStats { id: "dark_hatchetfish", name: "Dark Hatchetfish", category: MobCategory::Fish, base_health: 10.0, base_damage: 0.0, dimension: None, drops_xp: false },
        MobStats { id: "ironback", name: "Ironback", category: MobCategory::Fish, base_health: 10.0, base_damage: 0.0, dimension: None, drops_xp: false },
        MobStats { id: "jamfish", name: "Jamfish", category: MobCategory::Fish, base_health: 10.0, base_damage: 0.0, dimension: None, drops_xp: false },
        MobStats { id: "king_charger", name: "King Charger", category: MobCategory::Fish, base_health: 15.0, base_damage: 0.0, dimension: None, drops_xp: false },
        MobStats { id: "pearl_stripefish", name: "Pearl Stripefish", category: MobCategory::Fish, base_health: 10.0, base_damage: 0.0, dimension: None, drops_xp: false },
        MobStats { id: "rainbowfish", name: "Rainbowfish", category: MobCategory::Fish, base_health: 10.0, base_damage: 0.0, dimension: None, drops_xp: false },
        MobStats { id: "razorfish", name: "Razorfish", category: MobCategory::Fish, base_health: 10.0, base_damage: 2.0, dimension: None, drops_xp: false },
        MobStats { id: "rocketfish", name: "Rocketfish", category: MobCategory::Fish, base_health: 10.0, base_damage: 0.0, dimension: None, drops_xp: false },
        MobStats { id: "sapphire_strider", name: "Sapphire Strider", category: MobCategory::Fish, base_health: 10.0, base_damage: 0.0, dimension: None, drops_xp: false },
        MobStats { id: "shiny_squid", name: "Shiny Squid", category: MobCategory::Fish, base_health: 10.0, base_damage: 0.0, dimension: None, drops_xp: false },
        MobStats { id: "skelecanth", name: "Skelecanth", category: MobCategory::Fish, base_health: 15.0, base_damage: 0.0, dimension: None, drops_xp: false },
        MobStats { id: "turquoise_stripefish", name: "Turquoise Stripefish", category: MobCategory::Fish, base_health: 10.0, base_damage: 0.0, dimension: None, drops_xp: false },
        MobStats { id: "violet_skipper", name: "Violet Skipper", category: MobCategory::Fish, base_health: 10.0, base_damage: 0.0, dimension: None, drops_xp: false },
    ]
}

pub fn npc_mobs() -> Vec<MobStats> {
    vec![
        MobStats { id: "lottoman", name: "Lottoman", category: MobCategory::Npc, base_health: 30.0, base_damage: 0.0, dimension: None, drops_xp: false },
        MobStats { id: "skill_master", name: "Skill Master", category: MobCategory::Npc, base_health: 30.0, base_damage: 0.0, dimension: None, drops_xp: false },
        MobStats { id: "undead_herald", name: "Undead Herald", category: MobCategory::Npc, base_health: 30.0, base_damage: 0.0, dimension: None, drops_xp: false },
        MobStats { id: "corrupted_traveller", name: "Corrupted Traveller", category: MobCategory::Npc, base_health: 30.0, base_damage: 0.0, dimension: None, drops_xp: false },
    ]
}

pub fn boss_mobs() -> Vec<MobStats> {
    vec![
        MobStats { id: "king_bambambam", name: "King BamBamBam", category: MobCategory::Boss, base_health: 3000.0, base_damage: 15.0, dimension: None, drops_xp: true },
        MobStats { id: "smash", name: "Smash", category: MobCategory::Boss, base_health: 2000.0, base_damage: 12.0, dimension: None, drops_xp: true },
        MobStats { id: "skeletron", name: "Skeletron", category: MobCategory::Boss, base_health: 2500.0, base_damage: 14.0, dimension: None, drops_xp: true },
        MobStats { id: "nethengeic_wither", name: "Nethengeic Wither", category: MobCategory::Boss, base_health: 4000.0, base_damage: 18.0, dimension: Some(DimensionId::Abyss), drops_xp: true },
        MobStats { id: "tyrosaur", name: "Tyrosaur", category: MobCategory::Boss, base_health: 3500.0, base_damage: 16.0, dimension: Some(DimensionId::Precasia), drops_xp: true },
        MobStats { id: "elite_king_bambambam", name: "Elite King BamBamBam", category: MobCategory::Boss, base_health: 5000.0, base_damage: 20.0, dimension: None, drops_xp: true },
        MobStats { id: "elite_smash", name: "Elite Smash", category: MobCategory::Boss, base_health: 3500.0, base_damage: 16.0, dimension: None, drops_xp: true },
        MobStats { id: "elite_skeletron", name: "Elite Skeletron", category: MobCategory::Boss, base_health: 4000.0, base_damage: 18.0, dimension: None, drops_xp: true },
        MobStats { id: "elite_nethengeic_wither", name: "Elite Nethengeic Wither", category: MobCategory::Boss, base_health: 6000.0, base_damage: 24.0, dimension: Some(DimensionId::Abyss), drops_xp: true },
        MobStats { id: "elite_tyrosaur", name: "Elite Tyrosaur", category: MobCategory::Boss, base_health: 5500.0, base_damage: 22.0, dimension: Some(DimensionId::Precasia), drops_xp: true },
        MobStats { id: "wounded_tyrosaur", name: "Wounded Tyrosaur", category: MobCategory::Boss, base_health: 1500.0, base_damage: 10.0, dimension: Some(DimensionId::Precasia), drops_xp: true },
    ]
}

pub fn all_mobs() -> Vec<MobStats> {
    let mut all = Vec::new();
    all.extend(overworld_mobs());
    all.extend(nether_mobs());
    all.extend(precasia_mobs());
    all.extend(haven_mobs());
    all.extend(deep_mobs());
    all.extend(aquatic_mobs());
    all.extend(giant_mobs());
    all.extend(fish_mobs());
    all.extend(npc_mobs());
    all.extend(boss_mobs());
    all
}

pub fn hostile_mob_count() -> usize {
    all_mobs().iter().filter(|m| m.category == MobCategory::Hostile).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_total_mob_count() {
        assert!(all_mobs().len() >= 80, "got {}", all_mobs().len());
    }

    #[test]
    fn test_hostile_have_damage() {
        for mob in all_mobs() {
            if mob.category == MobCategory::Hostile || mob.category == MobCategory::Boss {
                assert!(mob.base_damage > 0.0, "{} should have damage", mob.name);
            }
        }
    }

    #[test]
    fn test_passive_no_damage() {
        for mob in all_mobs() {
            if mob.category == MobCategory::Passive {
                assert!(mob.base_damage == 0.0, "{} should not deal damage", mob.name);
            }
        }
    }

    #[test]
    fn test_fish_category() {
        assert_eq!(fish_mobs().len(), 17);
        assert!(fish_mobs().iter().all(|m| m.category == MobCategory::Fish));
    }

    #[test]
    fn test_npc_no_xp() {
        assert!(npc_mobs().iter().all(|m| !m.drops_xp));
    }

    #[test]
    fn test_precasia_mobs_have_dimension() {
        assert!(precasia_mobs().iter().all(|m| m.dimension == Some(DimensionId::Precasia)));
    }

    #[test]
    fn test_hostile_have_health() {
        for mob in all_mobs() {
            assert!(mob.base_health > 0.0, "{} needs health", mob.name);
        }
    }

    #[test]
    fn test_boss_mobs_high_hp() {
        for mob in boss_mobs() {
            assert!(mob.base_health >= 1500.0, "boss {} should have high HP", mob.name);
        }
    }

    #[test]
    fn test_elite_bosses_harder() {
        let elites: Vec<_> = boss_mobs().into_iter().filter(|m| m.id.starts_with("elite_")).collect();
        assert!(elites.len() >= 5, "should have elite variants");
        for elite in &elites {
            let base_id = elite.id.strip_prefix("elite_").unwrap();
            if let Some(base) = boss_mobs().iter().find(|m| m.id == base_id) {
                assert!(elite.base_health > base.base_health, "elite {} should have more HP", elite.name);
            }
        }
    }

    #[test]
    fn test_dimension_mob_groups() {
        assert!(!deep_mobs().is_empty());
        assert!(!aquatic_mobs().is_empty());
        assert!(!giant_mobs().is_empty());
    }
}
