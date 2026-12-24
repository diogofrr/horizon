//! Rune item definitions and thrown weapon registry.

use crate::ranged::ThrownStats;

#[derive(Debug, Clone)]
pub struct RuneItem {
    pub id: &'static str,
    pub name: &'static str,
    pub tier: RuneTier,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuneTier {
    Basic,
    Charged,
    Unpowered,
}

pub fn rune_items() -> Vec<RuneItem> {
    vec![
        RuneItem { id: "compass_rune", name: "Compass Rune", tier: RuneTier::Basic },
        RuneItem { id: "distortion_rune", name: "Distortion Rune", tier: RuneTier::Basic },
        RuneItem { id: "energy_rune", name: "Energy Rune", tier: RuneTier::Basic },
        RuneItem { id: "fire_rune", name: "Fire Rune", tier: RuneTier::Basic },
        RuneItem { id: "kinetic_rune", name: "Kinetic Rune", tier: RuneTier::Basic },
        RuneItem { id: "life_rune", name: "Life Rune", tier: RuneTier::Basic },
        RuneItem { id: "lunar_rune", name: "Lunar Rune", tier: RuneTier::Basic },
        RuneItem { id: "poison_rune", name: "Poison Rune", tier: RuneTier::Basic },
        RuneItem { id: "power_rune", name: "Power Rune", tier: RuneTier::Basic },
        RuneItem { id: "storm_rune", name: "Storm Rune", tier: RuneTier::Basic },
        RuneItem { id: "strike_rune", name: "Strike Rune", tier: RuneTier::Basic },
        RuneItem { id: "water_rune", name: "Water Rune", tier: RuneTier::Basic },
        RuneItem { id: "wind_rune", name: "Wind Rune", tier: RuneTier::Basic },
        RuneItem { id: "wither_rune", name: "Wither Rune", tier: RuneTier::Basic },
        RuneItem { id: "charged_rune", name: "Charged Rune", tier: RuneTier::Charged },
        RuneItem { id: "unpowered_rune", name: "Unpowered Rune", tier: RuneTier::Unpowered },
    ]
}

pub fn thrown_weapons() -> Vec<(&'static str, &'static str, ThrownStats)> {
    vec![
        ("chakram", "Chakram", ThrownStats::reusable(6.0, 15)),
        ("grenade", "Grenade", ThrownStats::consumable(10.0, 20)),
        ("slice_star", "Slice Star", ThrownStats::reusable(5.0, 12)),
        ("vulkram", "Vulkram", ThrownStats::reusable(8.0, 18)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rune_count() {
        assert_eq!(rune_items().len(), 16);
    }

    #[test]
    fn test_basic_rune_count() {
        let basic = rune_items().into_iter().filter(|r| r.tier == RuneTier::Basic).count();
        assert_eq!(basic, 14);
    }

    #[test]
    fn test_no_duplicate_rune_ids() {
        let items = rune_items();
        let mut ids: Vec<&str> = items.iter().map(|r| r.id).collect();
        let n = ids.len();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), n);
    }

    #[test]
    fn test_thrown_count() {
        assert_eq!(thrown_weapons().len(), 4);
    }

    #[test]
    fn test_thrown_positive_damage() {
        for (id, _, stats) in &thrown_weapons() {
            assert!(stats.damage > 0.0, "{id}");
        }
    }

    #[test]
    fn test_vulkram_is_reusable() {
        let v = thrown_weapons().into_iter().find(|(id, _, _)| *id == "vulkram").unwrap();
        assert!(!v.2.consumes_item);
    }

    #[test]
    fn test_grenade_is_consumable() {
        let g = thrown_weapons().into_iter().find(|(id, _, _)| *id == "grenade").unwrap();
        assert!(g.2.consumes_item);
    }
}
