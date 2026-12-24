//! Melee weapon registry: swords, greatblades, mauls.
//! IDs from data/aoa3/tags and data/minecraft/tags; damage values assumed from tier patterns.

use crate::melee::MeleeStats;

pub fn swords() -> Vec<(&'static str, &'static str, MeleeStats)> {
    vec![
        ("baron_sword", "Baron Sword", MeleeStats::sword(8.0)),
        ("bloodfury", "Bloodfury", MeleeStats::sword(13.0)),
        ("bloodstone_sword", "Bloodstone Sword", MeleeStats::sword(11.0)),
        ("candlefire_sword", "Candlefire Sword", MeleeStats::sword(9.5)),
        ("caramel_carver", "Caramel Carver", MeleeStats::sword(8.5)),
        ("coralstorm_sword", "Coralstorm Sword", MeleeStats::sword(10.0)),
        ("creepified_sword", "Creepified Sword", MeleeStats::sword(9.0)),
        ("crystallite_sword", "Crystallite Sword", MeleeStats::sword(10.5)),
        ("emberstone_sword", "Emberstone Sword", MeleeStats::sword(11.5)),
        ("explochron_sword", "Explochron Sword", MeleeStats::sword(12.0)),
        ("fireborne_sword", "Fireborne Sword", MeleeStats::sword(10.0)),
        ("guardians_sword", "Guardian's Sword", MeleeStats::sword(13.0)),
        ("harvester_sword", "Harvester Sword", MeleeStats::sword(8.5)),
        ("holy_sword", "Holy Sword", MeleeStats::sword(14.0)),
        ("illusion_sword", "Illusion Sword", MeleeStats::sword(11.0)),
        ("jade_sword", "Jade Sword", MeleeStats::sword(9.0)),
        ("legbone_sword", "Legbone Sword", MeleeStats::sword(7.5)),
        ("lights_way", "Light's Way", MeleeStats::sword(14.5)),
        ("limonite_sword", "Limonite Sword", MeleeStats::sword(6.5)),
        ("lunal_sword", "Lunal Sword", MeleeStats::sword(10.0)),
        ("lunar_sword", "Lunar Sword", MeleeStats::sword(12.0)),
        ("noxious_sword", "Noxious Sword", MeleeStats::sword(11.5)),
        ("primal_sword", "Primal Sword", MeleeStats::sword(10.0)),
        ("rock_sword", "Rock Sword", MeleeStats::sword(7.0)),
        ("rosidian_sword", "Rosidian Sword", MeleeStats::sword(9.5)),
        ("runic_sword", "Runic Sword", MeleeStats::sword(11.0)),
        ("selyan_cutlass", "Selyan Cutlass", MeleeStats::sword(10.5)),
        ("skeletal_sword", "Skeletal Sword", MeleeStats::sword(7.0)),
        ("supremacy_sword", "Supremacy Sword", MeleeStats::sword(13.5)),
        ("sweet_sword", "Sweet Sword", MeleeStats::sword(8.5)),
        ("troll_basher_axe", "Troll-Basher Axe", MeleeStats::sword(12.5)),
        ("ultraflame_sword", "Ultraflame Sword", MeleeStats::sword(13.0)),
        ("ursa_sword", "Ursa Sword", MeleeStats::sword(11.0)),
        ("void_sword", "Void Sword", MeleeStats::sword(14.5)),
        ("voltaic_sword", "Voltaic Sword", MeleeStats::sword(12.0)),
    ]
}

pub fn greatblades() -> Vec<(&'static str, &'static str, MeleeStats)> {
    vec![
        ("baron_greatblade", "Baron Greatblade", MeleeStats::greatblade(16.0)),
        ("bloodlurker", "Bloodlurker", MeleeStats::greatblade(21.0)),
        ("candy_blade", "Candy Blade", MeleeStats::greatblade(15.0)),
        ("coral_greatblade", "Coral Greatblade", MeleeStats::greatblade(18.0)),
        ("cotton_crusher", "Cotton Crusher", MeleeStats::greatblade(14.5)),
        ("creepoid_greataxe", "Creepoid Greataxe", MeleeStats::greatblade(17.0)),
        ("crystal_greatblade", "Crystal Greatblade", MeleeStats::greatblade(19.0)),
        ("erebon_scythe", "Erebon Scythe", MeleeStats::greatblade(22.0)),
        ("gods_greatblade", "God's Greatblade", MeleeStats::greatblade(26.0)),
        ("goofy_greatblade", "Goofy Greatblade", MeleeStats::greatblade(14.0)),
        ("haunted_greatblade", "Haunted Greatblade", MeleeStats::greatblade(20.0)),
        ("knights_guard", "Knight's Guard", MeleeStats::greatblade(19.5)),
        ("lelyetian_ranseur", "Lelyetian Ranseur", MeleeStats::greatblade(18.5)),
        ("lunar_greatblade", "Lunar Greatblade", MeleeStats::greatblade(22.0)),
        ("luxon_scythe", "Luxon Scythe", MeleeStats::greatblade(23.0)),
        ("lyonic_bardiche", "Lyonic Bardiche", MeleeStats::greatblade(20.0)),
        ("millennium_greatblade", "Millennium Greatblade", MeleeStats::greatblade(24.0)),
        ("noxious_partizan", "Noxious Partizan", MeleeStats::greatblade(19.0)),
        ("pluton_scythe", "Pluton Scythe", MeleeStats::greatblade(23.5)),
        ("primordial_glaive", "Primordial Glaive", MeleeStats::greatblade(25.0)),
        ("rosidian_greatblade", "Rosidian Greatblade", MeleeStats::greatblade(17.0)),
        ("royal_greatblade", "Royal Greatblade", MeleeStats::greatblade(21.0)),
        ("runic_greatblade", "Runic Greatblade", MeleeStats::greatblade(19.5)),
        ("selyan_scythe", "Selyan Scythe", MeleeStats::greatblade(21.5)),
        ("shroomic_bardiche", "Shroomic Bardiche", MeleeStats::greatblade(16.5)),
        ("shyre_sword", "Shyre Sword", MeleeStats::greatblade(27.0)),
        ("subterranean_greatblade", "Subterranean Greatblade", MeleeStats::greatblade(18.5)),
        ("tidal_greatblade", "Tidal Greatblade", MeleeStats::greatblade(20.5)),
        ("underworld_glaive", "Underworld Glaive", MeleeStats::greatblade(22.5)),
    ]
}

pub fn mauls() -> Vec<(&'static str, &'static str, MeleeStats)> {
    vec![
        ("coralstone_maul", "Coralstone Maul", MeleeStats::maul(12.0, 2.0)),
        ("crystal_maul", "Crystal Maul", MeleeStats::maul(14.0, 2.5)),
        ("electron_maul", "Electron Maul", MeleeStats::maul(13.0, 2.0)),
        ("horizon_maul", "Horizon Maul", MeleeStats::maul(16.0, 3.0)),
        ("vulcammer_maul", "Vulcammer Maul", MeleeStats::maul(15.0, 2.5)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_swords_count() {
        assert_eq!(swords().len(), 35);
    }

    #[test]
    fn test_greatblades_count() {
        assert_eq!(greatblades().len(), 29);
    }

    #[test]
    fn test_mauls_count() {
        assert_eq!(mauls().len(), 5);
    }

    #[test]
    fn test_all_melee_positive_damage() {
        for (id, _, s) in swords().iter().chain(greatblades().iter()).chain(mauls().iter()) {
            assert!(s.damage > 0.0, "{id} has zero damage");
        }
    }

    #[test]
    fn test_no_duplicate_melee_ids() {
        let all: Vec<&str> = swords().iter()
            .chain(greatblades().iter())
            .chain(mauls().iter())
            .map(|(id, _, _)| *id)
            .collect();
        let n = all.len();
        let mut deduped = all.clone();
        deduped.sort();
        deduped.dedup();
        assert_eq!(deduped.len(), n);
    }
}
