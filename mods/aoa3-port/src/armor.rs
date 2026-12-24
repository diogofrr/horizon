//! Armor set bonus system: equipping a full set grants special effects.
//! Pure logic — no game types.

/// A slot in the armor set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ArmorSlot {
    Head,
    Chest,
    Legs,
    Feet,
}

impl ArmorSlot {
    pub const ALL: [ArmorSlot; 4] = [
        ArmorSlot::Head,
        ArmorSlot::Chest,
        ArmorSlot::Legs,
        ArmorSlot::Feet,
    ];
}

/// Per-piece stats.
#[derive(Debug, Clone)]
pub struct ArmorPieceStats {
    pub defense: f64,
    pub toughness: f64,
    pub knockback_resistance: f64,
}

/// Stats for an armor set.
#[derive(Debug, Clone)]
pub struct ArmorSetDef {
    pub id: &'static str,
    pub pieces: [(ArmorSlot, ArmorPieceStats); 4],
    pub total_defense: f64,
    pub total_toughness: f64,
    pub set_bonus: SetBonus,
}

/// Set bonus effects (what happens when the full set is worn).
#[derive(Debug, Clone, PartialEq)]
pub enum SetBonus {
    None,
    DamageReduction { fraction: f64 },
    SpeedBoost { factor: f64 },
    Immunity { damage_type: &'static str },
    RegenPerTick { amount: f64 },
    DamageBoost { melee_factor: f64 },
    Custom { description: &'static str },
}

/// Checks whether a player has a full set equipped.
pub fn has_full_set(equipped: &[(&str, ArmorSlot)], set_id: &str) -> bool {
    ArmorSlot::ALL.iter().all(|slot| {
        equipped.iter().any(|(id, s)| s == slot && *id == set_id)
    })
}

/// Applies set bonus effects to a damage value.
pub fn apply_damage_reduction(damage: f64, bonus: &SetBonus) -> f64 {
    match bonus {
        SetBonus::DamageReduction { fraction } => damage * (1.0 - fraction),
        _ => damage,
    }
}

/// Applies melee damage boost from set bonus.
pub fn apply_damage_boost(damage: f64, bonus: &SetBonus) -> f64 {
    match bonus {
        SetBonus::DamageBoost { melee_factor } => damage * melee_factor,
        _ => damage,
    }
}

/// Calculates per-tick regen from set bonus.
pub fn regen_per_tick(bonus: &SetBonus) -> f64 {
    match bonus {
        SetBonus::RegenPerTick { amount } => *amount,
        _ => 0.0,
    }
}

/// Checks if the set grants immunity to a damage type.
pub fn is_immune_to(bonus: &SetBonus, incoming_type: &str) -> bool {
    match bonus {
        SetBonus::Immunity { damage_type } => *damage_type == incoming_type,
        _ => false,
    }
}

/// Speed multiplier from set bonus.
pub fn speed_multiplier(bonus: &SetBonus) -> f64 {
    match bonus {
        SetBonus::SpeedBoost { factor } => *factor,
        _ => 1.0,
    }
}

/// Extracts the set prefix from an AoA armor item ID.
/// E.g., "aoa3:alacrity_helmet" -> Some("alacrity"),
///       "aoa3:knight_chestplate" -> Some("knight").
pub fn set_prefix_from_item(item_id: &str) -> Option<&str> {
    let name = item_id.strip_prefix("aoa3:")?;
    let suffixes = ["_helmet", "_chestplate", "_leggings", "_boots"];
    for suffix in &suffixes {
        if let Some(prefix) = name.strip_suffix(suffix) {
            return Some(prefix);
        }
    }
    None
}

/// Returns all known AoA armor sets.
pub fn all_armor_sets() -> Vec<ArmorSetDef> {
    vec![
        make_set("alacrity", 15.0, 1.0, SetBonus::SpeedBoost { factor: 1.15 }),
        make_set("knight", 20.0, 2.0, SetBonus::DamageReduction { fraction: 0.10 }),
        make_set("sharpshotting", 14.0, 0.5, SetBonus::Custom { description: "Increases ranged damage by 10%" }),
        make_set("elecanyte", 16.0, 1.0, SetBonus::Immunity { damage_type: "lightning" }),
        make_set("hydrangic", 15.0, 1.0, SetBonus::Custom { description: "Breathe underwater" }),
        make_set("void", 18.0, 1.5, SetBonus::DamageReduction { fraction: 0.15 }),
        make_set("primordial", 22.0, 3.0, SetBonus::RegenPerTick { amount: 0.025 }),
        make_set("ghostly", 12.0, 0.0, SetBonus::Custom { description: "Invisibility" }),
        make_set("imbued", 17.0, 1.5, SetBonus::Custom { description: "Increased spirit regen" }),
    ]
}

fn make_set(id: &'static str, defense: f64, toughness: f64, bonus: SetBonus) -> ArmorSetDef {
    let per_piece = defense / 4.0;
    let per_tough = toughness / 4.0;
    ArmorSetDef {
        id,
        pieces: [
            (ArmorSlot::Head, ArmorPieceStats { defense: per_piece, toughness: per_tough, knockback_resistance: 0.0 }),
            (ArmorSlot::Chest, ArmorPieceStats { defense: per_piece * 1.6, toughness: per_tough, knockback_resistance: 0.0 }),
            (ArmorSlot::Legs, ArmorPieceStats { defense: per_piece * 1.2, toughness: per_tough, knockback_resistance: 0.0 }),
            (ArmorSlot::Feet, ArmorPieceStats { defense: per_piece * 0.8, toughness: per_tough, knockback_resistance: 0.0 }),
        ],
        total_defense: defense,
        total_toughness: toughness,
        set_bonus: bonus,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_full_set_detection() {
        let equipped = vec![
            ("aoa3:knight", ArmorSlot::Head),
            ("aoa3:knight", ArmorSlot::Chest),
            ("aoa3:knight", ArmorSlot::Legs),
            ("aoa3:knight", ArmorSlot::Feet),
        ];
        assert!(has_full_set(&equipped, "aoa3:knight"));
        assert!(!has_full_set(&equipped, "aoa3:alacrity"));
    }

    #[test]
    fn test_partial_set() {
        let equipped = vec![
            ("aoa3:knight", ArmorSlot::Head),
            ("aoa3:knight", ArmorSlot::Chest),
            ("aoa3:alacrity", ArmorSlot::Legs),
            ("aoa3:knight", ArmorSlot::Feet),
        ];
        assert!(!has_full_set(&equipped, "aoa3:knight"));
    }

    #[test]
    fn test_damage_reduction() {
        let bonus = SetBonus::DamageReduction { fraction: 0.15 };
        let result = apply_damage_reduction(10.0, &bonus);
        assert!((result - 8.5).abs() < 0.001);
    }

    #[test]
    fn test_no_bonus_passthrough() {
        let bonus = SetBonus::None;
        assert_eq!(apply_damage_reduction(10.0, &bonus), 10.0);
        assert_eq!(apply_damage_boost(10.0, &bonus), 10.0);
        assert_eq!(regen_per_tick(&bonus), 0.0);
        assert!(!is_immune_to(&bonus, "fire"));
        assert_eq!(speed_multiplier(&bonus), 1.0);
    }

    #[test]
    fn test_damage_boost() {
        let bonus = SetBonus::DamageBoost { melee_factor: 1.25 };
        let result = apply_damage_boost(10.0, &bonus);
        assert!((result - 12.5).abs() < 0.001);
    }

    #[test]
    fn test_immunity() {
        let bonus = SetBonus::Immunity { damage_type: "fire" };
        assert!(is_immune_to(&bonus, "fire"));
        assert!(!is_immune_to(&bonus, "poison"));
    }

    #[test]
    fn test_regen() {
        let bonus = SetBonus::RegenPerTick { amount: 0.05 };
        assert!((regen_per_tick(&bonus) - 0.05).abs() < 0.001);
    }

    #[test]
    fn test_speed_boost() {
        let bonus = SetBonus::SpeedBoost { factor: 1.3 };
        assert!((speed_multiplier(&bonus) - 1.3).abs() < 0.001);
    }

    #[test]
    fn test_set_prefix_extraction() {
        assert_eq!(set_prefix_from_item("aoa3:alacrity_helmet"), Some("alacrity"));
        assert_eq!(set_prefix_from_item("aoa3:knight_chestplate"), Some("knight"));
        assert_eq!(set_prefix_from_item("aoa3:void_leggings"), Some("void"));
        assert_eq!(set_prefix_from_item("aoa3:ghostly_boots"), Some("ghostly"));
        assert_eq!(set_prefix_from_item("aoa3:diamond_sword"), None);
        assert_eq!(set_prefix_from_item("minecraft:iron_helmet"), None);
    }

    #[test]
    fn test_all_armor_sets() {
        let sets = all_armor_sets();
        assert!(sets.len() >= 9);
        let alacrity = sets.iter().find(|s| s.id == "alacrity").unwrap();
        assert!(matches!(alacrity.set_bonus, SetBonus::SpeedBoost { .. }));
        assert!((alacrity.total_defense - 15.0).abs() < 0.001);
    }
}
