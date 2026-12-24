//! Ranged weapon registry: bows, crossbows, staves, cannons, snipers, shotguns.
//! Item IDs from data/aoa3/tags/item/*.json and assets/aoa3/lang/en_us.json.
//! Stats assumed from tier patterns (evidence: `assumed:`).

use crate::ranged::{BowStats, CannonStats, CrossbowStats};
use crate::weapons::{StaffStats, RuneCost};

pub fn all_bows() -> Vec<(&'static str, &'static str, BowStats)> {
    vec![
        ("alacrity_bow", "Alacrity Bow", BowStats::fast(8.0)),
        ("ancient_bow", "Ancient Bow", BowStats::new(10.0, 20)),
        ("atlantic_bow", "Atlantic Bow", BowStats::new(9.0, 18)),
        ("baron_bow", "Baron Bow", BowStats::new(7.5, 16)),
        ("boreic_bow", "Boreic Bow", BowStats::new(11.0, 22)),
        ("coral_bow", "Coral Bow", BowStats::new(8.5, 18)),
        ("crystal_bow", "Crystal Bow", BowStats::new(9.5, 18)),
        ("daybreaker_bow", "Daybreaker Bow", BowStats::new(13.0, 20)),
        ("deep_bow", "Deep Bow", BowStats::new(12.0, 24)),
        ("ember_bow", "Ember Bow", BowStats::new(9.0, 18)),
        ("event_bow", "Event Bow", BowStats::new(7.0, 14)),
        ("explosive_bow", "Explosive Bow", BowStats::new(8.0, 18)),
        ("haunted_bow", "Haunted Bow", BowStats::new(10.5, 20)),
        ("holly_bow", "Holly Bow", BowStats::new(7.0, 14)),
        ("infernal_bow", "Infernal Bow", BowStats::new(11.5, 22)),
        ("justice_bow", "Justice Bow", BowStats::new(14.0, 24)),
        ("lunar_bow", "Lunar Bow", BowStats::new(12.5, 22)),
        ("luxon_bow", "Luxon Bow", BowStats::new(13.0, 22)),
        ("mecha_bow", "Mecha Bow", BowStats::new(13.5, 20)),
        ("nightmare_bow", "Nightmare Bow", BowStats::new(11.0, 20)),
        ("pluton_bow", "Pluton Bow", BowStats::new(12.0, 22)),
        ("poison_bow", "Poison Bow", BowStats::new(8.5, 18)),
        ("predator_bow", "Predator Bow", BowStats::new(10.0, 18)),
        ("primordial_bow", "Primordial Bow", BowStats::new(15.0, 24)),
        ("rosidian_bow", "Rosidian Bow", BowStats::new(9.0, 16)),
        ("runic_bow", "Runic Bow", BowStats::new(11.0, 20)),
        ("selyan_bow", "Selyan Bow", BowStats::new(12.5, 22)),
        ("shyre_bow", "Shyre Bow", BowStats::new(16.0, 24)),
        ("skeletal_bow", "Skeletal Bow", BowStats::new(7.0, 14)),
        ("spectral_bow", "Spectral Bow", BowStats::new(10.0, 20)),
        ("speed_bow", "Speed Bow", BowStats::fast(6.0)),
        ("void_bow", "Void Bow", BowStats::new(14.5, 24)),
        ("weaken_bow", "Weaken Bow", BowStats::new(8.0, 16)),
    ]
}

pub fn all_crossbows() -> Vec<(&'static str, &'static str, CrossbowStats)> {
    vec![
        ("coral_crossbow", "Coral Crossbow", CrossbowStats::new(10.0, 25)),
        ("incomplete_mecha_crossbow", "Incomplete Mecha Crossbow", CrossbowStats::new(8.0, 30)),
        ("lunar_crossbow", "Lunar Crossbow", CrossbowStats::new(14.0, 25)),
        ("mecha_crossbow", "Mecha Crossbow", CrossbowStats::new(16.0, 25)),
        ("nether_crossbow", "Nether Crossbow", CrossbowStats::new(12.0, 25)),
        ("runic_crossbow", "Runic Crossbow", CrossbowStats::new(13.0, 25)),
        ("selyan_crossbow", "Selyan Crossbow", CrossbowStats::new(14.5, 25)),
        ("shyre_crossbow", "Shyre Crossbow", CrossbowStats::new(18.0, 25)),
        ("spectral_crossbow", "Spectral Crossbow", CrossbowStats::new(11.0, 25)),
        ("stickler_crossbow", "Stickler Crossbow", CrossbowStats::new(9.0, 25)),
        ("tangle_crossbow", "Tangle Crossbow", CrossbowStats::new(10.5, 25)),
    ]
}

pub fn all_snipers() -> Vec<(&'static str, &'static str)> {
    vec![
        ("baron_ssr", "Baron SSR"),
        ("bayonette_sr", "Bayonette SR"),
        ("bolt_rifle", "Bolt Rifle"),
        ("camo_rifle", "Camo Rifle"),
        ("clown_cracker", "Clown Cracker"),
        ("clownimator", "Clownimator"),
        ("crystaneer", "Crystaneer"),
        ("dark_beast", "Dark Beast"),
        ("deadlock", "Deadlock"),
        ("decimator", "Decimator"),
        ("discharge_sniper", "Discharge Sniper"),
        ("dual_sight", "Dual Sight"),
        ("duster", "Duster"),
        ("floro500", "Floro500"),
        ("head_hunter", "Head Hunter"),
        ("hive_cracker", "Hive Cracker"),
        ("ka_500", "Ka 500"),
        ("mark_maker", "Mark Maker"),
        ("mineral", "Mineral"),
        ("monster", "Monster"),
        ("moon_maker", "Moon Maker"),
        ("rosid_rifle", "Rosid Rifle"),
        ("sabbath", "Sabbath"),
        ("sludge_sniper", "Sludge Sniper"),
        ("sweet_tooth", "Sweet Tooth"),
        ("terminator", "Terminator"),
        ("viper_1", "Viper-1"),
    ]
}

pub fn all_shotguns() -> Vec<(&'static str, &'static str)> {
    vec![
        ("abyssro", "Abyssro"),
        ("amplifier", "Amplifier"),
        ("blast_barrel", "Blast Barrel"),
        ("blue_barrel", "Blue Barrel"),
        ("boulder", "Boulder"),
        ("brown_blaster", "Brown Blaster"),
        ("demolisher", "Demolisher"),
        ("destruction_shotgun", "Destruction Shotgun"),
        ("discharge_shotgun", "Discharge Shotgun"),
        ("gimmick", "Gimmick"),
        ("ginger_blaster", "Ginger Blaster"),
        ("long_shot", "Long Shot"),
        ("mechyro", "Mechyro"),
        ("purity_shotgun", "Purity Shotgun"),
        ("purple_punisher", "Purple Punisher"),
        ("red_rocket", "Red Rocket"),
        ("vivo", "Vivo"),
    ]
}

pub fn all_cannons() -> Vec<(&'static str, &'static str, CannonStats)> {
    vec![
        ("ancient_bomber", "Ancient Bomber", CannonStats::new(14.0, 2.5, 30, "aoa3:cannonball")),
        ("ancient_discharger", "Ancient Discharger", CannonStats::new(16.0, 3.0, 32, "aoa3:cannonball")),
        ("aqua_cannon", "Aqua Cannon", CannonStats::new(15.0, 2.0, 30, "aoa3:cannonball")),
        ("balloon_bomber", "Balloon Bomber", CannonStats::new(10.0, 2.0, 25, "aoa3:cannonball")),
        ("big_blast", "Big Blast", CannonStats::new(22.0, 4.0, 40, "aoa3:cannonball")),
        ("blast_cannon", "Blast Cannon", CannonStats::new(20.0, 3.0, 35, "aoa3:cannonball")),
        ("blissful_blast", "Blissful Blast", CannonStats::new(12.0, 2.5, 28, "aoa3:cannonball")),
        ("bomb_launcher", "Bomb Launcher", CannonStats::new(18.0, 3.5, 35, "aoa3:cannonball")),
        ("boom_boom", "Boom Boom", CannonStats::new(16.0, 3.0, 30, "aoa3:cannonball")),
        ("boom_cannon", "Boom Cannon", CannonStats::new(18.0, 4.0, 40, "aoa3:cannonball")),
        ("boulder_bomber", "Boulder Bomber", CannonStats::new(20.0, 3.5, 35, "aoa3:cannonball")),
        ("bozo_blaster", "Bozo Blaster", CannonStats::new(11.0, 2.0, 25, "aoa3:cannonball")),
        ("bulb_cannon", "Bulb Cannon", CannonStats::new(12.0, 2.5, 25, "aoa3:cannonball")),
        ("carrot_cannon", "Carrot Cannon", CannonStats::new(8.0, 1.5, 20, "aoa3:cannonball")),
        ("clown_cannon", "Clown Cannon", CannonStats::new(10.0, 2.0, 25, "aoa3:cannonball")),
        ("clowno_pulse", "Clowno Pulse", CannonStats::new(14.0, 2.5, 28, "aoa3:cannonball")),
        ("coral_cannon", "Coral Cannon", CannonStats::new(14.0, 2.5, 28, "aoa3:cannonball")),
        ("discharge_cannon", "Discharge Cannon", CannonStats::new(16.0, 3.0, 30, "aoa3:cannonball")),
        ("energy_cannon", "Energy Cannon", CannonStats::new(22.0, 3.5, 35, "aoa3:cannonball")),
        ("erebon_stickler", "Erebon Stickler", CannonStats::new(15.0, 2.5, 28, "aoa3:cannonball")),
        ("floro_rpg", "Floro RPG", CannonStats::new(18.0, 3.0, 32, "aoa3:cannonball")),
        ("flower_cannon", "Flower Cannon", CannonStats::new(11.0, 2.0, 25, "aoa3:cannonball")),
        ("fungal_cannon", "Fungal Cannon", CannonStats::new(13.0, 2.5, 28, "aoa3:cannonball")),
        ("ghast_blaster", "Ghast Blaster", CannonStats::new(19.0, 3.5, 35, "aoa3:cannonball")),
        ("ghoul_cannon", "Ghoul Cannon", CannonStats::new(17.0, 3.0, 32, "aoa3:cannonball")),
        ("giga_cannon", "Giga Cannon", CannonStats::new(30.0, 5.0, 50, "aoa3:cannonball")),
        ("golder_bomber", "Golder Bomber", CannonStats::new(15.0, 2.5, 28, "aoa3:cannonball")),
        ("hive_blaster", "Hive Blaster", CannonStats::new(14.0, 2.5, 28, "aoa3:cannonball")),
        ("hive_howitzer", "Hive Howitzer", CannonStats::new(24.0, 4.0, 40, "aoa3:cannonball")),
        ("iro_cannon", "Iro Cannon", CannonStats::new(16.0, 3.0, 30, "aoa3:cannonball")),
        ("jack_funger", "Jack Funger", CannonStats::new(13.0, 2.5, 28, "aoa3:cannonball")),
        ("jack_rocker", "Jack Rocker", CannonStats::new(15.0, 3.0, 30, "aoa3:cannonball")),
        ("luxon_stickler", "Luxon Stickler", CannonStats::new(17.0, 3.0, 32, "aoa3:cannonball")),
        ("mecha_cannon", "Mecha Cannon", CannonStats::new(20.0, 3.5, 35, "aoa3:cannonball")),
        ("mini_cannon", "Mini Cannon", CannonStats::new(10.0, 2.0, 22, "aoa3:cannonball")),
        ("missile_maker", "Missile Maker", CannonStats::new(22.0, 4.0, 38, "aoa3:cannonball")),
        ("moon_cannon", "Moon Cannon", CannonStats::new(21.0, 3.5, 35, "aoa3:cannonball")),
        ("pluton_stickler", "Pluton Stickler", CannonStats::new(18.0, 3.0, 32, "aoa3:cannonball")),
        ("predatorian_blaster", "Predatorian Blaster", CannonStats::new(16.0, 3.0, 30, "aoa3:cannonball")),
        ("pulse_cannon", "Pulse Cannon", CannonStats::new(19.0, 3.0, 32, "aoa3:cannonball")),
        ("rpg", "RPG", CannonStats::new(25.0, 4.5, 45, "aoa3:cannonball")),
        ("selyan_stickler", "Selyan Stickler", CannonStats::new(16.0, 3.0, 30, "aoa3:cannonball")),
        ("shadow_blaster", "Shadow Blaster", CannonStats::new(17.0, 3.0, 32, "aoa3:cannonball")),
        ("smile_blaster", "Smile Blaster", CannonStats::new(12.0, 2.0, 25, "aoa3:cannonball")),
        ("super_cannon", "Super Cannon", CannonStats::new(26.0, 4.5, 42, "aoa3:cannonball")),
        ("ultra_cannon", "Ultra Cannon", CannonStats::new(28.0, 4.5, 45, "aoa3:cannonball")),
        ("vox_cannon", "Vox Cannon", CannonStats::new(24.0, 3.5, 38, "aoa3:cannonball")),
        ("water_balloon_bomber", "Water Balloon Bomber", CannonStats::new(6.0, 1.0, 15, "aoa3:cannonball")),
        ("wither_cannon", "Wither Cannon", CannonStats::new(23.0, 4.0, 40, "aoa3:cannonball")),
    ]
}

pub fn all_staves() -> Vec<(&'static str, &'static str, StaffStats)> {
    vec![
        ("amber_staff", "Amber Staff", StaffStats::new(8.0, vec![RuneCost::new("aoa3:wind_rune", 2)])),
        ("aquatic_staff", "Aquatic Staff", StaffStats::new(9.0, vec![RuneCost::new("aoa3:water_rune", 3)])),
        ("atlantic_staff", "Atlantic Staff", StaffStats::new(10.0, vec![RuneCost::new("aoa3:water_rune", 2), RuneCost::new("aoa3:wind_rune", 1)])),
        ("baron_staff", "Baron Staff", StaffStats::new(7.0, vec![RuneCost::new("aoa3:strike_rune", 2)])),
        ("candy_staff", "Candy Staff", StaffStats::new(6.0, vec![RuneCost::new("aoa3:life_rune", 1)])),
        ("celestial_staff", "Celestial Staff", StaffStats::new(14.0, vec![RuneCost::new("aoa3:lunar_rune", 3), RuneCost::new("aoa3:wind_rune", 2)])),
        ("cobalt_staff", "Cobalt Staff", StaffStats::new(10.5, vec![RuneCost::new("aoa3:compass_rune", 2), RuneCost::new("aoa3:strike_rune", 1)])),
        ("commander_staff", "Commander Staff", StaffStats::new(12.0, vec![RuneCost::new("aoa3:strike_rune", 2), RuneCost::new("aoa3:life_rune", 1)])),
        ("coral_staff", "Coral Staff", StaffStats::new(8.5, vec![RuneCost::new("aoa3:water_rune", 2)])),
        ("creation_staff", "Creation Staff", StaffStats::new(11.0, vec![RuneCost::new("aoa3:life_rune", 3)])),
        ("crystal_staff", "Crystal Staff", StaffStats::new(9.5, vec![RuneCost::new("aoa3:compass_rune", 2)])),
        ("dark_staff", "Dark Staff", StaffStats::new(11.0, vec![RuneCost::new("aoa3:wither_rune", 2), RuneCost::new("aoa3:life_rune", 1)])),
        ("destruction_staff", "Destruction Staff", StaffStats::new(16.0, vec![RuneCost::new("aoa3:fire_rune", 3), RuneCost::new("aoa3:strike_rune", 2)])),
        ("distortion_staff", "Distortion Staff", StaffStats::new(13.0, vec![RuneCost::new("aoa3:compass_rune", 3), RuneCost::new("aoa3:wind_rune", 1)])),
        ("ember_staff", "Ember Staff", StaffStats::new(9.0, vec![RuneCost::new("aoa3:fire_rune", 2)])),
        ("ember_web_staff", "Ember Web Staff", StaffStats::new(7.5, vec![RuneCost::new("aoa3:fire_rune", 1), RuneCost::new("aoa3:poison_rune", 1)])),
        ("ender_staff", "Ender Staff", StaffStats::new(12.0, vec![RuneCost::new("aoa3:wither_rune", 3)])),
        ("explosive_staff", "Explosive Staff", StaffStats::new(14.0, vec![RuneCost::new("aoa3:fire_rune", 3), RuneCost::new("aoa3:wind_rune", 2)])),
        ("fire_staff", "Fire Staff", StaffStats::new(10.0, vec![RuneCost::new("aoa3:fire_rune", 3)])),
        ("floro_staff", "Floro Staff", StaffStats::new(8.0, vec![RuneCost::new("aoa3:life_rune", 2)])),
        ("fungal_staff", "Fungal Staff", StaffStats::new(8.0, vec![RuneCost::new("aoa3:life_rune", 2)])),
        ("ghoul_staff", "Ghoul Staff", StaffStats::new(11.0, vec![RuneCost::new("aoa3:wither_rune", 2), RuneCost::new("aoa3:life_rune", 1)])),
        ("harvest_staff", "Harvest Staff", StaffStats::new(7.0, vec![RuneCost::new("aoa3:life_rune", 2)])),
        ("haunted_staff", "Haunted Staff", StaffStats::new(10.5, vec![RuneCost::new("aoa3:wither_rune", 3)])),
        ("hive_staff", "Hive Staff", StaffStats::new(7.0, vec![RuneCost::new("aoa3:life_rune", 2)])),
        ("ice_staff", "Ice Staff", StaffStats::new(9.5, vec![RuneCost::new("aoa3:water_rune", 2), RuneCost::new("aoa3:wind_rune", 1)])),
        ("illusion_staff", "Illusion Staff", StaffStats::new(10.0, vec![RuneCost::new("aoa3:compass_rune", 2)])),
        ("kaiyu_staff", "Kaiyu Staff", StaffStats::new(11.5, vec![RuneCost::new("aoa3:water_rune", 3), RuneCost::new("aoa3:life_rune", 1)])),
        ("light_staff", "Light Staff", StaffStats::new(9.0, vec![RuneCost::new("aoa3:lunar_rune", 2)])),
        ("lunar_staff", "Lunar Staff", StaffStats::new(11.5, vec![RuneCost::new("aoa3:lunar_rune", 3)])),
        ("luxon_staff", "Luxon Staff", StaffStats::new(13.0, vec![RuneCost::new("aoa3:lunar_rune", 2), RuneCost::new("aoa3:strike_rune", 2)])),
        ("mecha_staff", "Mecha Staff", StaffStats::new(14.5, vec![RuneCost::new("aoa3:compass_rune", 3), RuneCost::new("aoa3:strike_rune", 2)])),
        ("meteor_staff", "Meteor Staff", StaffStats::new(15.0, vec![RuneCost::new("aoa3:fire_rune", 3), RuneCost::new("aoa3:lunar_rune", 2)])),
        ("moon_staff", "Moon Staff", StaffStats::new(11.0, vec![RuneCost::new("aoa3:lunar_rune", 2)])),
        ("nature_staff", "Nature Staff", StaffStats::new(8.0, vec![RuneCost::new("aoa3:life_rune", 2), RuneCost::new("aoa3:wind_rune", 1)])),
        ("noxious_staff", "Noxious Staff", StaffStats::new(9.5, vec![RuneCost::new("aoa3:poison_rune", 2)])),
        ("phantom_staff", "Phantom Staff", StaffStats::new(10.0, vec![RuneCost::new("aoa3:wither_rune", 2)])),
        ("pluton_staff", "Pluton Staff", StaffStats::new(13.5, vec![RuneCost::new("aoa3:wither_rune", 3), RuneCost::new("aoa3:fire_rune", 1)])),
        ("poison_staff", "Poison Staff", StaffStats::new(7.5, vec![RuneCost::new("aoa3:poison_rune", 2)])),
        ("power_staff", "Power Staff", StaffStats::new(12.0, vec![RuneCost::new("aoa3:power_rune", 3)])),
        ("primordial_staff", "Primordial Staff", StaffStats::new(16.0, vec![RuneCost::new("aoa3:power_rune", 3), RuneCost::new("aoa3:life_rune", 2)])),
        ("rejuvenation_staff", "Rejuvenation Staff", StaffStats::new(5.0, vec![RuneCost::new("aoa3:life_rune", 3)])),
        ("rosidian_staff", "Rosidian Staff", StaffStats::new(8.5, vec![RuneCost::new("aoa3:life_rune", 2)])),
        ("runic_staff", "Runic Staff", StaffStats::new(11.0, vec![RuneCost::new("aoa3:compass_rune", 2), RuneCost::new("aoa3:power_rune", 1)])),
        ("selyan_staff", "Selyan Staff", StaffStats::new(14.0, vec![RuneCost::new("aoa3:wither_rune", 3), RuneCost::new("aoa3:power_rune", 2)])),
        ("shadow_staff", "Shadow Staff", StaffStats::new(12.0, vec![RuneCost::new("aoa3:wither_rune", 2), RuneCost::new("aoa3:compass_rune", 1)])),
        ("show_staff", "Show Staff", StaffStats::new(6.0, vec![RuneCost::new("aoa3:compass_rune", 1)])),
        ("shyre_staff", "Shyre Staff", StaffStats::new(17.0, vec![RuneCost::new("aoa3:power_rune", 3), RuneCost::new("aoa3:lunar_rune", 2)])),
        ("spectral_staff", "Spectral Staff", StaffStats::new(10.0, vec![RuneCost::new("aoa3:wind_rune", 3)])),
        ("sun_staff", "Sun Staff", StaffStats::new(13.0, vec![RuneCost::new("aoa3:fire_rune", 2), RuneCost::new("aoa3:lunar_rune", 2)])),
        ("tangle_staff", "Tangle Staff", StaffStats::new(7.0, vec![RuneCost::new("aoa3:life_rune", 2)])),
        ("tide_staff", "Tide Staff", StaffStats::new(12.5, vec![RuneCost::new("aoa3:water_rune", 3), RuneCost::new("aoa3:wind_rune", 1)])),
        ("ultimatum_staff", "Ultimatum Staff", StaffStats::new(18.0, vec![RuneCost::new("aoa3:power_rune", 3), RuneCost::new("aoa3:fire_rune", 2), RuneCost::new("aoa3:lunar_rune", 1)])),
        ("void_staff", "Void Staff", StaffStats::new(13.0, vec![RuneCost::new("aoa3:wither_rune", 2), RuneCost::new("aoa3:fire_rune", 2)])),
        ("water_staff", "Water Staff", StaffStats::new(8.0, vec![RuneCost::new("aoa3:water_rune", 2)])),
        ("wind_staff", "Wind Staff", StaffStats::new(9.0, vec![RuneCost::new("aoa3:wind_rune", 3)])),
        ("wither_staff", "Wither Staff", StaffStats::new(12.0, vec![RuneCost::new("aoa3:wither_rune", 3)])),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bows_count() {
        assert_eq!(all_bows().len(), 33);
    }

    #[test]
    fn test_crossbows_count() {
        assert_eq!(all_crossbows().len(), 11);
    }

    #[test]
    fn test_snipers_count() {
        assert_eq!(all_snipers().len(), 27);
    }

    #[test]
    fn test_shotguns_count() {
        assert_eq!(all_shotguns().len(), 17);
    }

    #[test]
    fn test_cannons_count() {
        assert_eq!(all_cannons().len(), 49);
    }

    #[test]
    fn test_staves_count() {
        assert_eq!(all_staves().len(), 57);
    }

    #[test]
    fn test_all_bows_positive_damage() {
        for (id, _, s) in &all_bows() {
            assert!(s.damage > 0.0, "{id}");
        }
    }

    #[test]
    fn test_all_staves_have_rune_costs() {
        for (id, _, s) in &all_staves() {
            assert!(!s.rune_costs.is_empty(), "{id} has no rune costs");
        }
    }

    #[test]
    fn test_no_duplicate_ranged_ids() {
        let mut all: Vec<&str> = all_bows().iter().map(|(id, _, _)| *id)
            .chain(all_crossbows().iter().map(|(id, _, _)| *id))
            .chain(all_cannons().iter().map(|(id, _, _)| *id))
            .chain(all_staves().iter().map(|(id, _, _)| *id))
            .collect();
        let n = all.len();
        all.sort();
        all.dedup();
        assert_eq!(all.len(), n);
    }
}
