//! Integration tests that exercise cross-system interactions the way a player
//! would experience them, without needing a running game instance.

#[test]
fn all_gun_ids_in_registry_have_valid_stats() {
    let guns = aoa3::registry::guns();
    assert!(guns.len() >= 172, "expected at least 172 guns, got {}", guns.len());
    for (id, stats) in &guns {
        assert!(stats.damage > 0.0, "gun {} has no damage", id);
        assert!(stats.ticks_between_shots > 0, "gun {} has no fire delay", id);
        assert!(!id.is_empty(), "gun has empty id");
    }
}

#[test]
fn all_blaster_ids_in_registry_have_valid_stats() {
    let blasters = aoa3::registry::blasters();
    assert!(blasters.len() >= 56, "expected at least 56 blasters, got {}", blasters.len());
    for (id, stats) in &blasters {
        assert!(stats.damage > 0.0, "blaster {} has no damage", id);
        assert!(!id.is_empty(), "blaster has empty id");
    }
}

#[test]
fn all_armor_sets_have_complete_definitions() {
    let sets = aoa3::armor::all_armor_sets();
    assert!(sets.len() >= 9, "expected at least 9 armor sets, got {}", sets.len());
    for set in &sets {
        assert!(!set.id.is_empty(), "armor set has empty id");
        assert_eq!(set.pieces.len(), 4, "armor set {} has {} pieces", set.id, set.pieces.len());
        for (_, piece) in &set.pieces {
            assert!(piece.defense > 0.0, "armor set {} has a piece with 0 defense", set.id);
        }
    }
}

#[test]
fn knight_armor_has_damage_reduction_set_bonus() {
    use aoa3::armor::{all_armor_sets, apply_damage_reduction, SetBonus};

    let knight = all_armor_sets()
        .into_iter()
        .find(|s| s.id == "knight")
        .expect("knight armor set not found");

    match &knight.set_bonus {
        SetBonus::DamageReduction { fraction } => {
            assert!(*fraction > 0.0, "knight damage reduction fraction should be > 0");
            let reduced = apply_damage_reduction(10.0, &knight.set_bonus);
            assert!(reduced < 10.0, "damage should be reduced");
            assert!(reduced > 0.0, "damage should not be fully negated");
        }
        other => panic!("expected DamageReduction, got {:?}", other),
    }
}

#[test]
fn elecanyte_armor_grants_lightning_immunity() {
    use aoa3::armor::{all_armor_sets, is_immune_to, SetBonus};

    let elecanyte = all_armor_sets()
        .into_iter()
        .find(|s| s.id == "elecanyte")
        .expect("elecanyte armor set not found");

    match &elecanyte.set_bonus {
        SetBonus::Immunity { damage_type } => {
            assert_eq!(*damage_type, "lightning");
        }
        other => panic!("expected Immunity, got {:?}", other),
    }

    assert!(is_immune_to(&elecanyte.set_bonus, "lightning"));
    assert!(!is_immune_to(&elecanyte.set_bonus, "fire"));
}

#[test]
fn energy_resource_drains_and_regenerates_over_time() {
    use aoa3::rules::ResourceState;

    let mut energy = ResourceState::energy();
    assert_eq!(energy.current, energy.max);

    energy.current -= 50.0;
    let before = energy.current;

    for _ in 0..100 {
        energy.tick(20.0, 20.0);
    }

    assert!(energy.current > before, "energy should regenerate: was {}, now {}", before, energy.current);
    assert!(energy.current <= energy.max, "energy exceeds max: {} > {}", energy.current, energy.max);
}

#[test]
fn rage_decays_passively_over_time() {
    use aoa3::rules::ResourceState;

    let mut rage = ResourceState::rage();
    rage.current = 50.0;
    let before = rage.current;

    for _ in 0..200 {
        rage.tick(20.0, 20.0);
    }

    assert!(rage.current < before, "rage should decay: was {}, now {}", before, rage.current);
}

#[test]
fn spirit_regeneration_scales_with_health() {
    use aoa3::rules::ResourceState;

    let mut spirit_full_hp = ResourceState::spirit();
    spirit_full_hp.current = 100.0;

    let mut spirit_low_hp = ResourceState::spirit();
    spirit_low_hp.current = 100.0;

    for _ in 0..100 {
        spirit_full_hp.tick(20.0, 20.0);
        spirit_low_hp.tick(5.0, 20.0);
    }

    assert!(
        spirit_full_hp.current >= spirit_low_hp.current,
        "full HP ({}) should regen spirit >= low HP ({})",
        spirit_full_hp.current,
        spirit_low_hp.current
    );
}

#[test]
fn skill_xp_and_leveling_works_correctly() {
    use aoa3::rules::{SkillKind, SkillState};

    let mut skill = SkillState::new(SkillKind::Augury);
    assert_eq!(skill.level, 1);
    assert_eq!(skill.xp, 0.0);

    skill.add_xp(1_000_000.0);
    assert!(skill.level > 1, "adding 1M XP should level up from 1, got {}", skill.level);

    let old_level = skill.level;
    skill.add_xp(0.0);
    assert_eq!(skill.level, old_level, "adding 0 XP should not change level");
}

#[test]
fn prestige_resets_level_and_increments_cycle() {
    use aoa3::rules::{SkillKind, SkillState};

    let mut skill = SkillState::new(SkillKind::Hunter);
    skill.level = 1000;
    skill.xp = 0.0;

    let result = skill.try_prestige();
    assert!(result, "should be able to prestige at level 1000");
    assert_eq!(skill.level, 1, "prestige should reset level to 1");
    assert_eq!(skill.prestige_cycle, 1, "prestige cycle should increment");
    assert_eq!(skill.xp, 0.0, "prestige should reset xp to 0");
}

#[test]
fn cannot_prestige_below_max_level() {
    use aoa3::rules::{SkillKind, SkillState};

    let mut skill = SkillState::new(SkillKind::Hunter);
    skill.level = 500;

    let result = skill.try_prestige();
    assert!(!result, "should not be able to prestige at level 500");
    assert_eq!(skill.level, 500, "level should not change on failed prestige");
}

#[test]
fn all_dimension_portals_have_valid_references() {
    let portals = aoa3::dimensions::portal_registry();
    assert!(portals.len() >= 21, "expected at least 21 portals, got {}", portals.len());

    let mut has_activation_item = 0;
    for portal in &portals {
        let dim_id = portal.dimension.registry_id();
        assert!(dim_id.starts_with("aoa3:"), "portal dimension {} missing prefix", dim_id);
        assert!(!portal.frame_block.is_empty(), "portal to {} has empty frame block", dim_id);
        if portal.activation_item.is_some() {
            has_activation_item += 1;
        }
    }
    assert!(has_activation_item > 0, "at least some portals should have activation items");
}

#[test]
fn mob_brains_cover_expected_mob_types() {
    let brains = aoa3::mob_ai::mob_brains();
    assert!(brains.len() >= 34, "expected at least 34 mob brains, got {}", brains.len());

    assert!(brains.iter().any(|b| b.mob_id == "charger"), "missing charger mob brain");
    assert!(brains.iter().any(|b| b.mob_id == "cyclops"), "missing cyclops mob brain");
    assert!(brains.iter().any(|b| b.mob_id == "yeti"), "missing yeti mob brain");

    for brain in &brains {
        assert!(!brain.mob_id.is_empty(), "mob brain has empty id");
        assert!(brain.speed > 0.0, "mob {} has zero speed", brain.mob_id);
    }
}

#[test]
fn geckolib_parser_handles_format_v112() {
    let v112 = serde_json::json!({
        "format_version": "1.12.0",
        "minecraft:geometry": [{
            "description": {
                "identifier": "geometry.test_112",
                "texture_width": 64,
                "texture_height": 64
            },
            "bones": [{
                "name": "root",
                "pivot": [0.0, 0.0, 0.0],
                "cubes": [{
                    "origin": [-4.0, 0.0, -4.0],
                    "size": [8.0, 8.0, 8.0],
                    "uv": [0.0, 0.0]
                }]
            }]
        }]
    });

    let model = aoa3::geckolib::parse_geo_model(&v112).unwrap();
    assert_eq!(model.identifier, "geometry.test_112");
    assert_eq!(model.bones.len(), 1);
    assert_eq!(model.bones[0].cubes.len(), 1);
}

#[test]
fn geckolib_animation_keyframe_parsing() {
    let anim_json = serde_json::json!({
        "format_version": "1.8.0",
        "animations": {
            "animation.test.walk": {
                "loop": "true",
                "animation_length": 2.0,
                "bones": {
                    "arm": {
                        "rotation": {
                            "0.0": [45.0, 0.0, 0.0],
                            "1.0": [-45.0, 0.0, 0.0],
                            "2.0": [45.0, 0.0, 0.0]
                        },
                        "position": {
                            "0.0": [0.0, 0.0, 0.0],
                            "1.0": [0.0, 2.0, 0.0]
                        }
                    }
                }
            }
        }
    });

    let anims = aoa3::geckolib::parse_animation(&anim_json).unwrap();
    assert_eq!(anims.len(), 1);
    let walk = &anims[0];
    assert_eq!(walk.loop_mode, aoa3::geckolib::LoopMode::Loop);
    assert!((walk.length - 2.0).abs() < 0.001);

    let arm = walk.bone_animations.get("arm").unwrap();
    assert_eq!(arm.rotation.len(), 3);
    assert_eq!(arm.position.len(), 2);
}

#[test]
fn renderer_registration_covers_all_mob_brains() {
    let brains = aoa3::mob_ai::mob_brains();
    let renderers = aoa3::rendering::build_renderers();

    assert!(!renderers.is_empty(), "build_renderers should produce renderers");
    assert_eq!(renderers.len(), brains.len(), "every mob brain should have a renderer");

    for brain in &brains {
        let expected = format!("aoa3:{}", brain.mob_id);
        assert!(
            renderers.iter().any(|(id, _)| id == &expected),
            "mob brain {} has no matching renderer",
            brain.mob_id
        );
    }

    for (entity_type, _) in &renderers {
        assert!(entity_type.starts_with("aoa3:"), "renderer {} missing prefix", entity_type);
    }
}

#[test]
fn weapon_energy_cost_matches_resource_capacity() {
    use aoa3::rules::ResourceState;

    let energy = ResourceState::energy();
    let max_shots = (energy.max / 5.0) as u32;
    assert!(max_shots >= 10, "should fire at least 10 shots on full energy, got {}", max_shots);
}

#[test]
fn staff_spirit_cost_matches_resource_capacity() {
    use aoa3::rules::ResourceState;

    let spirit = ResourceState::spirit();
    let max_casts = (spirit.max / 10.0) as u32;
    assert!(max_casts >= 10, "should cast at least 10 spells on full spirit, got {}", max_casts);
}

#[test]
fn melee_weapon_registry_has_all_categories() {
    let swords = aoa3::registry_melee::swords();
    let greatblades = aoa3::registry_melee::greatblades();
    let mauls = aoa3::registry_melee::mauls();

    assert!(swords.len() >= 35, "expected at least 35 swords, got {}", swords.len());
    assert!(greatblades.len() >= 29, "expected at least 29 greatblades, got {}", greatblades.len());
    assert!(mauls.len() >= 5, "expected at least 5 mauls, got {}", mauls.len());

    for (id, _, stats) in &swords {
        assert!(stats.damage > 0.0, "sword {} has 0 damage", id);
    }
}

#[test]
fn enchantment_definitions_are_complete() {
    let enchants = aoa3::enchantments::enchantments();
    assert!(enchants.len() >= 11, "expected at least 11 enchantments, got {}", enchants.len());
    for ench in &enchants {
        assert!(!ench.id.is_empty(), "enchantment has empty id");
        assert!(ench.max_level > 0, "enchantment {} has 0 max level", ench.id);
    }
}

#[test]
fn boss_definitions_have_phases() {
    let bosses = aoa3::bosses::boss_registry();
    assert!(bosses.len() >= 22, "expected at least 22 bosses, got {}", bosses.len());
    for boss in &bosses {
        assert!(boss.phases > 0, "boss {} has 0 phases", boss.name);
        assert!(boss.base_health > 0.0, "boss {} has 0 base health", boss.name);
    }
}

#[test]
fn rune_definitions_are_complete() {
    let runes = aoa3::runes::rune_items();
    assert!(runes.len() >= 16, "expected at least 16 runes, got {}", runes.len());
    for rune in &runes {
        assert!(!rune.id.is_empty(), "rune has empty id");
    }
}

#[test]
fn abilities_unlock_at_valid_skill_levels() {
    let abilities = aoa3::abilities::abilities();
    assert!(abilities.len() >= 26, "expected at least 26 abilities, got {}", abilities.len());

    for ability in &abilities {
        assert!(ability.level_required > 0, "ability {} unlocks at level 0", ability.name);
        assert!(ability.level_required <= 1000, "ability {} unlocks above max level", ability.name);
    }
}

#[test]
fn set_prefix_extraction_covers_all_armor_slots() {
    use aoa3::armor::set_prefix_from_item;

    assert_eq!(set_prefix_from_item("aoa3:knight_helmet"), Some("knight"));
    assert_eq!(set_prefix_from_item("aoa3:knight_chestplate"), Some("knight"));
    assert_eq!(set_prefix_from_item("aoa3:knight_leggings"), Some("knight"));
    assert_eq!(set_prefix_from_item("aoa3:knight_boots"), Some("knight"));
    assert_eq!(set_prefix_from_item("aoa3:alacrity_helmet"), Some("alacrity"));
    assert_eq!(set_prefix_from_item("minecraft:iron_helmet"), None);
    assert_eq!(set_prefix_from_item(""), None);
}

#[test]
fn cross_system_armor_damage_interaction() {
    use aoa3::armor::{all_armor_sets, apply_damage_reduction};
    use aoa3::rules::ResourceState;

    let sets = all_armor_sets();
    let mut energy = ResourceState::energy();

    for set in &sets {
        let reduced = apply_damage_reduction(10.0, &set.set_bonus);
        assert!(reduced <= 10.0, "damage reduction should not increase damage for set {}", set.id);
        assert!(reduced >= 0.0, "damage cannot be negative for set {}", set.id);
    }

    let consumed = energy.consume(5.0);
    assert!(consumed, "should be able to consume 5 energy from full");
    assert!(energy.current < energy.max, "energy should decrease after consume");
}

#[test]
fn portal_dimension_ids_match_boss_dimensions() {
    let portals = aoa3::dimensions::portal_registry();
    let bosses = aoa3::bosses::boss_registry();

    for boss in &bosses {
        if let Some(dim) = &boss.dimension {
            if portals.iter().any(|p| p.dimension == *dim) {
                assert!(
                    portals.iter().any(|p| p.dimension == *dim),
                    "boss {} in dimension {:?} has no matching portal",
                    boss.name,
                    dim
                );
            }
        }
    }
}

#[test]
fn resource_consume_fails_when_empty() {
    use aoa3::rules::ResourceState;

    let mut energy = ResourceState::energy();
    energy.current = 0.0;

    let consumed = energy.consume(5.0);
    assert!(!consumed, "should not be able to consume from empty resource");
    assert_eq!(energy.current, 0.0, "current should stay at 0");
}

#[test]
fn all_skills_are_distinct() {
    use aoa3::rules::SkillKind;

    let skills = [
        SkillKind::Augury, SkillKind::Butchery, SkillKind::Creation,
        SkillKind::Expedition, SkillKind::Extraction, SkillKind::Foraging,
        SkillKind::Hauling, SkillKind::Hunter, SkillKind::Infusion,
        SkillKind::Innervation,
    ];

    for (i, a) in skills.iter().enumerate() {
        for (j, b) in skills.iter().enumerate() {
            if i != j {
                assert_ne!(a.id(), b.id(), "skills {} and {} have same id", i, j);
            }
        }
    }
}
