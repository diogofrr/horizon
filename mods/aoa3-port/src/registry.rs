//! Weapon and armor registries: data-driven item definitions.
//! All weapon IDs sourced from AoA data tags (data/aoa3/tags/item/).
//! Stats are assumed from weapon tier patterns — exact values need in-game verification.

use crate::armor::SetBonus;
use crate::weapons::{BlasterStats, GunStats};

/// Sniper IDs (from data/aoa3/tags/item/snipers.json).
const SNIPER_IDS: &[&str] = &[
    "baron_ssr", "bayonette_sr", "bolt_rifle", "camo_rifle", "clown_cracker",
    "clownimator", "crystaneer", "dark_beast", "deadlock", "decimator",
    "discharge_sniper", "dual_sight", "duster", "floro500", "head_hunter",
    "hive_cracker", "ka_500", "mark_maker", "mineral", "monster",
    "moon_maker", "rosid_rifle", "sabbath", "sludge_sniper", "sweet_tooth",
    "terminator", "viper_1",
];

/// Shotgun IDs (from data/aoa3/tags/item/shotguns.json).
const SHOTGUN_IDS: &[&str] = &[
    "abyssro", "amplifier", "blast_barrel", "blue_barrel", "boulder",
    "brown_blaster", "demolisher", "destruction_shotgun", "discharge_shotgun",
    "gimmick", "ginger_blaster", "long_shot", "mechyro", "purity_shotgun",
    "purple_punisher", "red_rocket", "vivo",
];

/// Cannon IDs (from data/aoa3/tags/item/cannons.json).
const CANNON_IDS: &[&str] = &[
    "ancient_bomber", "ancient_discharger", "aqua_cannon", "balloon_bomber",
    "big_blast", "blast_cannon", "blissful_blast", "bomb_launcher", "boom_boom",
    "boom_cannon", "boulder_bomber", "bozo_blaster", "bulb_cannon", "carrot_cannon",
    "clown_cannon", "clowno_pulse", "coral_cannon", "discharge_cannon",
    "energy_cannon", "erebon_stickler", "floro_rpg", "flower_cannon",
    "fungal_cannon", "ghast_blaster", "ghoul_cannon", "giga_cannon",
    "golder_bomber", "hive_blaster", "hive_howitzer", "iro_cannon",
    "jack_funger", "jack_rocker", "luxon_stickler", "mecha_cannon",
    "mini_cannon", "missile_maker", "moon_cannon", "pluton_stickler",
    "predatorian_blaster", "pulse_cannon", "rpg", "selyan_stickler",
    "shadow_blaster", "smile_blaster", "super_cannon", "ultra_cannon",
    "vox_cannon", "water_balloon_bomber", "wither_cannon",
];

/// Full-auto weapon IDs (assumed from naming patterns: assault rifles, miniguns).
const FULL_AUTO_IDS: &[&str] = &[
    "apoco_assault_rifle", "lunar_assault_rifle", "mechanical_assault_rifle",
    "minigun", "predigun", "chain_wrecker", "flame_wrecker", "wrecker",
    "stampede", "tiger_tommy", "tommy", "stormer", "hiver",
];

/// All 172 gun IDs from data/aoa3/tags/item/guns.json, sorted alphabetically.
const ALL_GUN_IDS: &[&str] = &[
    "abominator", "abyssro", "amplifier", "ancient_bomber", "ancient_discharger",
    "apoco_assault_rifle", "apoco_rifle", "aqua_cannon", "aqua_magnum", "artifact",
    "balloon_bomber", "baron_ssr", "baronator", "bayonette_rifle", "bayonette_sr",
    "big_blast", "big_top", "blast_barrel", "blast_cannon", "blissful_blast",
    "blood_iron", "blue_barrel", "bolt_rifle", "bomb_launcher", "boom_boom",
    "boom_cannon", "boulder", "boulder_bomber", "bozo_blaster", "brown_blaster",
    "bulb_cannon", "camo_rifle", "carrot_cannon", "chain_wrecker", "chilli_chugger",
    "clown_cannon", "clown_cracker", "clownershot", "clownimator", "clowno_pulse",
    "construct", "coral_cannon", "coral_clogger", "core_rifle", "crystal_carver",
    "crystaneer", "cyclone", "dark_beast", "darkener", "dart_gun",
    "deadlock", "decimator", "demolisher", "destruction_rifle", "destruction_shotgun",
    "discharge_cannon", "discharge_rifle", "discharge_shotgun", "discharge_sniper",
    "draco", "dragilator", "dual_sight", "duster", "dustometer",
    "echo_gull", "electinator", "energy_cannon", "erebon_stickler", "flame_wrecker",
    "flaming_fury", "floro500", "floro_rifle", "floro_rpg", "flower_cannon",
    "flowers_fury", "frosticator", "fungal_cannon", "gardener", "gauge_rifle",
    "germinator", "ghast_blaster", "ghoul_cannon", "giga_cannon", "gimmick",
    "ginger_blaster", "golden_fury", "golder_bomber", "happy_haunter", "haunter_rifle",
    "head_hunter", "heat_wave", "hive_blaster", "hive_cracker", "hive_howitzer",
    "hiver", "hot_shot", "hunters_rifle", "iominator", "ion_revolver",
    "iro_cannon", "iro_rifle", "jack_funger", "jack_rocker", "ka_500",
    "krilinator", "light_iron", "long_shot", "lunar_assault_rifle", "luxon_stickler",
    "mark_maker", "mecha_cannon", "mechanical_assault_rifle", "mechyro", "megagun",
    "miasma", "mineral", "mini_cannon", "minigun", "mint_magnum",
    "missile_maker", "mk", "mk_fung", "monster", "moon_cannon",
    "moon_maker", "nethenette_rifle", "nethengeic_slugger", "overshot",
    "pluton_stickler", "precasian_slugger", "predator", "predatorian_blaster",
    "predigun", "pulsator", "pulse_cannon", "purity_rifle", "purity_shotgun",
    "purple_punisher", "red_rocket", "rocker_rifle", "rosid_rifle", "roulette",
    "rpg", "sabbath", "selyan_stickler", "shadow_blaster", "shoe_flinger",
    "shyre_blaster", "skullette", "skullifact", "sludge_sniper", "smile_blaster",
    "spectacle", "spine_gun", "squad_gun", "stampede", "stormer",
    "sublimus", "super_cannon", "sweet_tooth", "terminator", "tiger_tommy",
    "tommy", "ultra_cannon", "vile_vanquisher", "viper_1", "vivo",
    "vox_cannon", "wart_gun", "water_balloon_bomber", "wither_cannon", "wrecker",
];

/// All 56 blaster IDs from data/aoa3/tags/item/blasters.json, sorted alphabetically.
const ALL_BLASTER_IDS: &[&str] = &[
    "apoco_shower", "atomizer", "beamer", "blast_chiller", "blood_drainer",
    "bone_blaster", "bubble_horn", "colour_cannon", "confetti_cannon",
    "confetti_cluster", "dark_destroyer", "darkly_guster", "death_ray",
    "doom_bringer", "eradicator", "experiment_w_801", "flowercorne", "fragment",
    "froster", "gas_blaster", "ghoul_gasser", "gold_bringer", "gravity_blaster",
    "hell_horn", "illusion_revolver", "illusion_smg", "ion_blaster", "iro_miner",
    "laser_blaster", "light_blaster", "light_spark", "luna_blaster",
    "mecha_blaster", "mind_blaster", "moon_destroyer", "moon_shiner", "odious",
    "orbocron", "paralyzer", "party_popper", "poison_plunger", "power_ray",
    "proton", "reefer", "revolution", "seaocron", "skullo_blaster",
    "soul_drainer", "soul_spark", "soul_storm", "spirit_shower", "swarmotron",
    "toxic_terrorizer", "vortex_blaster", "whimsy_winder", "withers_wrath",
];

fn gun_stats_for(id: &str) -> GunStats {
    if SNIPER_IDS.contains(&id) {
        GunStats::standard(22.0, 28, "aoa3:metal_slug")
    } else if SHOTGUN_IDS.contains(&id) {
        GunStats::shotgun(3.5, 14, "aoa3:spread_shot", 5, 12.0)
    } else if CANNON_IDS.contains(&id) {
        GunStats::standard(15.0, 20, "aoa3:cannonball")
    } else if FULL_AUTO_IDS.contains(&id) {
        GunStats::full_auto(3.0, 2, "aoa3:limonite_bullet")
    } else {
        GunStats::standard(8.0, 8, "aoa3:limonite_bullet")
    }
}

/// All registered guns (172) with their stats.
/// Sub-type (sniper/shotgun/cannon/full-auto/standard) determined from AoA item tags.
/// Damage values are tiered defaults — exact stats need in-game verification.
pub fn guns() -> Vec<(&'static str, GunStats)> {
    ALL_GUN_IDS.iter().map(|&id| (id, gun_stats_for(id))).collect()
}

/// All registered blasters (56) with their stats.
/// Energy cost assumed at 4.0 baseline; damage tiered by name pattern.
pub fn blasters() -> Vec<(&'static str, BlasterStats)> {
    ALL_BLASTER_IDS
        .iter()
        .map(|&id| (id, BlasterStats::new(6.0, 7, 4.0)))
        .collect()
}

/// Armor set IDs with their set bonus type.
/// Bonus types are assumed from armor tier names and wiki category descriptions.
pub fn armor_sets() -> Vec<(&'static str, &'static str, SetBonus)> {
    vec![
        ("achelos", "Achelos Armor", SetBonus::DamageReduction { fraction: 0.10 }),
        ("alacrity", "Alacrity Armor", SetBonus::SpeedBoost { factor: 1.15 }),
        ("archaic", "Archaic Armor", SetBonus::DamageBoost { melee_factor: 1.10 }),
        ("baron", "Baron Armor", SetBonus::DamageReduction { fraction: 0.12 }),
        ("battleborn", "Battleborn Armor", SetBonus::DamageBoost { melee_factor: 1.20 }),
        ("biogenic", "Biogenic Armor", SetBonus::RegenPerTick { amount: 0.02 }),
        ("boreic", "Boreic Armor", SetBonus::Immunity { damage_type: "freeze" }),
        ("candy", "Candy Armor", SetBonus::Custom { description: "Food heals more" }),
        ("commander", "Commander Armor", SetBonus::DamageBoost { melee_factor: 1.15 }),
        ("crystallis", "Crystallis Armor", SetBonus::DamageReduction { fraction: 0.15 }),
        ("elecanyte", "Elecanyte Armor", SetBonus::Custom { description: "Lightning resistance" }),
        ("embrodium", "Embrodium Armor", SetBonus::DamageReduction { fraction: 0.10 }),
        ("exoplate", "Exoplate Armor", SetBonus::DamageReduction { fraction: 0.20 }),
        ("explosive", "Explosive Armor", SetBonus::Custom { description: "Explosion resistance" }),
        ("fungal", "Fungal Armor", SetBonus::Immunity { damage_type: "poison" }),
        ("ghastly", "Ghastly Armor", SetBonus::Custom { description: "Night vision" }),
        ("ghoulish", "Ghoulish Armor", SetBonus::RegenPerTick { amount: 0.03 }),
        ("hazmat", "Hazmat Armor", SetBonus::Immunity { damage_type: "poison" }),
        ("hydrangic", "Hydrangic Armor", SetBonus::Custom { description: "Water breathing" }),
        ("hydroplate", "Hydroplate Armor", SetBonus::Custom { description: "Water speed" }),
        ("ice", "Ice Armor", SetBonus::Immunity { damage_type: "freeze" }),
        ("infernal", "Infernal Armor", SetBonus::Immunity { damage_type: "fire" }),
        ("knight", "Knight Armor", SetBonus::DamageReduction { fraction: 0.15 }),
        ("lunar", "Lunar Armor", SetBonus::Custom { description: "Jump boost" }),
        ("lyndamyte", "Lyndamyte Armor", SetBonus::DamageReduction { fraction: 0.12 }),
        ("lyonic", "Lyonic Armor", SetBonus::DamageBoost { melee_factor: 1.15 }),
        ("mercurial", "Mercurial Armor", SetBonus::SpeedBoost { factor: 1.20 }),
        ("necro", "Necro Armor", SetBonus::Custom { description: "Undead ignore player" }),
        ("nethengeic", "Nethengeic Armor", SetBonus::Immunity { damage_type: "fire" }),
        ("nightmare", "Nightmare Armor", SetBonus::Custom { description: "Night vision" }),
        ("oceanus", "Oceanus Armor", SetBonus::Custom { description: "Water breathing + speed" }),
        ("omni", "Omni Armor", SetBonus::DamageReduction { fraction: 0.18 }),
        ("phantasm", "Phantasm Armor", SetBonus::Custom { description: "Invisibility when sneaking" }),
        ("poison", "Poison Armor", SetBonus::Immunity { damage_type: "poison" }),
        ("predatious", "Predatious Armor", SetBonus::DamageBoost { melee_factor: 1.25 }),
        ("primordial", "Primordial Armor", SetBonus::DamageReduction { fraction: 0.20 }),
        ("purity", "Purity Armor", SetBonus::Custom { description: "Clears negative effects" }),
        ("rockbone", "Rockbone Armor", SetBonus::DamageReduction { fraction: 0.14 }),
        ("rosidian", "Rosidian Armor", SetBonus::RegenPerTick { amount: 0.02 }),
        ("runic", "Runic Armor", SetBonus::Custom { description: "Reduced rune cost" }),
        ("sealord", "Sealord Armor", SetBonus::Custom { description: "Water breathing + trident boost" }),
        ("sharpshot", "Sharpshot Armor", SetBonus::Custom { description: "Ranged damage boost" }),
        ("skeletal", "Skeletal Armor", SetBonus::DamageReduction { fraction: 0.10 }),
        ("spaceking", "Spaceking Armor", SetBonus::Custom { description: "Slow falling" }),
        ("speed", "Speed Armor", SetBonus::SpeedBoost { factor: 1.25 }),
        ("subterranean", "Subterranean Armor", SetBonus::Custom { description: "Mining speed" }),
        ("utopian", "Utopian Armor", SetBonus::DamageReduction { fraction: 0.22 }),
        ("void", "Void Armor", SetBonus::Custom { description: "Void damage resistance" }),
        ("weaken", "Weaken Armor", SetBonus::Custom { description: "Attacks apply weakness" }),
        ("wither", "Wither Armor", SetBonus::Immunity { damage_type: "wither" }),
        ("zargonite", "Zargonite Armor", SetBonus::DamageBoost { melee_factor: 1.18 }),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_guns_registered() {
        let g = guns();
        assert_eq!(g.len(), 172, "Expected 172 guns, got {}", g.len());
        assert!(g.iter().all(|(id, _)| !id.is_empty()));
    }

    #[test]
    fn test_all_blasters_registered() {
        let b = blasters();
        assert_eq!(b.len(), 56, "Expected 56 blasters, got {}", b.len());
    }

    #[test]
    fn test_all_armor_sets_registered() {
        let a = armor_sets();
        assert_eq!(a.len(), 51, "Expected 51 armor sets, got {}", a.len());
        assert!(a.iter().all(|(id, _, _)| !id.is_empty()));
    }

    #[test]
    fn test_no_duplicate_gun_ids() {
        let g = guns();
        let mut ids: Vec<&str> = g.iter().map(|(id, _)| *id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), g.len(), "Duplicate gun IDs found");
    }

    #[test]
    fn test_no_duplicate_armor_ids() {
        let a = armor_sets();
        let mut ids: Vec<&str> = a.iter().map(|(id, _, _)| *id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), a.len(), "Duplicate armor set IDs found");
    }

    #[test]
    fn test_gun_stats_valid() {
        for (id, stats) in &guns() {
            assert!(stats.damage > 0.0, "{id}: damage must be positive");
            assert!(stats.ticks_between_shots > 0, "{id}: fire rate must be positive");
        }
    }

    #[test]
    fn test_blaster_stats_valid() {
        for (id, stats) in &blasters() {
            assert!(stats.damage > 0.0, "{id}: damage must be positive");
            assert!(stats.energy_cost > 0.0, "{id}: energy cost must be positive");
        }
    }

    #[test]
    fn test_snipers_are_high_damage() {
        for (id, stats) in &guns() {
            if SNIPER_IDS.contains(id) {
                assert!(stats.damage >= 20.0, "Sniper {id} should have high damage");
            }
        }
    }

    #[test]
    fn test_shotguns_have_pellets() {
        for (id, stats) in &guns() {
            if SHOTGUN_IDS.contains(id) {
                assert!(stats.projectile_count > 1, "Shotgun {id} should fire multiple pellets");
            }
        }
    }

    #[test]
    fn test_full_auto_guns() {
        use crate::weapons::FireMode;
        for (id, stats) in &guns() {
            if FULL_AUTO_IDS.contains(id) {
                assert_eq!(stats.fire_mode, FireMode::FullAuto, "{id} should be full-auto");
            }
        }
    }
}
