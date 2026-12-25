#![allow(dead_code)]

pub mod abilities;
pub mod armor;
pub mod bosses;
pub mod dimensions;
pub mod enchantments;
mod entity_parts;
pub mod geckolib;
pub mod hud;
mod melee;
pub mod mob_ai;
mod mobs;
mod portal_parts;
mod ranged;
mod recoil;
pub mod registry;
pub mod rendering;
pub mod registry_melee;
mod registry_ranged;
pub mod rules;
pub mod runes;
mod weapon_parts;
mod weapons;

use mod_api::{
    self, AttachmentCodec, AttachmentType, Compound, Flow, Holder, Hooks,
    HostSide, LevelRandomHost, LivingDamagePostEvent, LivingEquipmentChangeEvent,
    PlayerLoggedInEvent,
    ServerHost, Tag, Text, UseItemOnBlockEvent,
};
use mod_api::{RegisterEntityRenderersEvent, RegistrationContext};
use armor::SetBonus;
use rules::{ResourceKind, ResourceState, SkillKind, SkillState};

#[derive(Default)]
struct AoA;

// --- Player data attachments ---

static SKILLS: AttachmentType<Vec<SkillState>> = AttachmentType {
    namespace: "aoa3",
    name: "skills",
    default: || {
        SkillKind::ALL
            .iter()
            .map(|&k| SkillState::new(k))
            .collect()
    },
    codec: Some(AttachmentCodec {
        encode: |skills| {
            let mut entries = Compound::new();
            for skill in skills {
                let entry = Tag::compound([
                    ("level", Tag::Int(skill.level as i32)),
                    ("xp", Tag::Double(skill.xp.to_bits())),
                    ("cycle", Tag::Int(skill.prestige_cycle as i32)),
                    ("mod", Tag::Double(skill.xp_modifier.to_bits())),
                ]);
                entries.insert(skill.kind.id().into(), entry);
            }
            Ok(entries)
        },
        decode: |data: &Compound| {
            let mut skills: Vec<SkillState> = Vec::with_capacity(10);
            let root = Tag::Compound(data.clone());
            for &kind in &SkillKind::ALL {
                let mut state = SkillState::new(kind);
                if let Some(entry) = root.get(kind.id()) {
                    if let Some(&Tag::Int(l)) = entry.get("level") {
                        state.level = l.max(1) as u32;
                    }
                    if let Some(&Tag::Double(x)) = entry.get("xp") {
                        state.xp = f64::from_bits(x).max(0.0);
                    }
                    if let Some(&Tag::Int(c)) = entry.get("cycle") {
                        state.prestige_cycle = c.max(0) as u32;
                    }
                    if let Some(&Tag::Double(m)) = entry.get("mod") {
                        state.xp_modifier = f64::from_bits(m).max(0.0);
                    }
                }
                skills.push(state);
            }
            Ok(skills)
        },
    }),
    copy_on_death: true,
    sync: true,
};

static RESOURCES: AttachmentType<Vec<ResourceState>> = AttachmentType {
    namespace: "aoa3",
    name: "resources",
    default: || {
        vec![
            ResourceState::energy(),
            ResourceState::rage(),
            ResourceState::spirit(),
        ]
    },
    codec: Some(AttachmentCodec {
        encode: |resources| {
            let mut entries = Compound::new();
            for res in resources {
                let name = match res.kind {
                    ResourceKind::Energy => "energy",
                    ResourceKind::Rage => "rage",
                    ResourceKind::Spirit => "spirit",
                };
                let entry = Tag::compound([
                    ("current", Tag::Double(res.current.to_bits())),
                    ("max", Tag::Double(res.max.to_bits())),
                    ("delay", Tag::Int(res.regen_delay_ticks as i32)),
                ]);
                entries.insert(name.into(), entry);
            }
            Ok(entries)
        },
        decode: |data: &Compound| {
            let mut resources = vec![
                ResourceState::energy(),
                ResourceState::rage(),
                ResourceState::spirit(),
            ];
            let root = Tag::Compound(data.clone());
            for res in &mut resources {
                let name = match res.kind {
                    ResourceKind::Energy => "energy",
                    ResourceKind::Rage => "rage",
                    ResourceKind::Spirit => "spirit",
                };
                if let Some(entry) = root.get(name) {
                    if let Some(&Tag::Double(c)) = entry.get("current") {
                        res.current = f64::from_bits(c).clamp(0.0, res.max);
                    }
                    if let Some(&Tag::Double(m)) = entry.get("max") {
                        res.max = f64::from_bits(m).max(1.0);
                    }
                    if let Some(&Tag::Int(d)) = entry.get("delay") {
                        res.regen_delay_ticks = d.max(0) as u32;
                    }
                }
            }
            Ok(resources)
        },
    }),
    copy_on_death: true,
    sync: true,
};

#[derive(Debug, Clone, Default)]
struct ArmorTracking {
    head: String,
    chest: String,
    legs: String,
    feet: String,
}

impl ArmorTracking {
    fn set_slot(&mut self, slot: &str, item_id: String) {
        match slot {
            "head" => self.head = item_id,
            "chest" => self.chest = item_id,
            "legs" => self.legs = item_id,
            "feet" => self.feet = item_id,
            _ => {}
        }
    }

    fn active_set_bonus(&self) -> Option<SetBonus> {
        let head_prefix = armor::set_prefix_from_item(&self.head)?;
        let chest_prefix = armor::set_prefix_from_item(&self.chest)?;
        let legs_prefix = armor::set_prefix_from_item(&self.legs)?;
        let feet_prefix = armor::set_prefix_from_item(&self.feet)?;

        if head_prefix != chest_prefix
            || head_prefix != legs_prefix
            || head_prefix != feet_prefix
        {
            return None;
        }

        armor::all_armor_sets()
            .into_iter()
            .find(|s| s.id == head_prefix)
            .map(|s| s.set_bonus)
    }
}

static ARMOR_TRACKING: AttachmentType<ArmorTracking> = AttachmentType {
    namespace: "aoa3",
    name: "armor",
    default: ArmorTracking::default,
    codec: Some(AttachmentCodec {
        encode: |tracking| {
            let mut entries = Compound::new();
            entries.insert("head".into(), Tag::String(tracking.head.as_str().into()));
            entries.insert("chest".into(), Tag::String(tracking.chest.as_str().into()));
            entries.insert("legs".into(), Tag::String(tracking.legs.as_str().into()));
            entries.insert("feet".into(), Tag::String(tracking.feet.as_str().into()));
            Ok(entries)
        },
        decode: |data: &Compound| {
            let root = Tag::Compound(data.clone());
            let get_str = |key: &str| -> String {
                match root.get(key) {
                    Some(Tag::String(s)) => s.to_string().unwrap_or_default(),
                    _ => String::new(),
                }
            };
            Ok(ArmorTracking {
                head: get_str("head"),
                chest: get_str("chest"),
                legs: get_str("legs"),
                feet: get_str("feet"),
            })
        },
    }),
    copy_on_death: true,
    sync: false,
};

#[mod_api::horizon_mod]
impl Hooks for AoA {
    fn register(&self, registrar: &mut dyn mod_api::Registrar, _ctx: &mod_api::RegistrationContext) {
        registrar.item_part_tag("aoa3:guns", weapon_parts::AoaGunPart);
        registrar.item_part_tag("aoa3:staves", weapon_parts::AoaStaffPart);
        registrar.item_part_tag("aoa3:melee_weapons", weapon_parts::AoaMeleePart);

        #[cfg(not(target_arch = "wasm32"))]
        for brain in mob_ai::mob_brains() {
            let entity_id = format!("aoa3:{}", brain.mob_id);
            registrar.entity_part(&entity_id, entity_parts::AoaMobPart);
        }
    }

    fn player_logged_in(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerLoggedInEvent<'_>,
    ) {
        let holder = Holder::Player(event.player);
        let _ = SKILLS.get(host, holder);
        let _ = RESOURCES.get(host, holder);
        let _ = ARMOR_TRACKING.get(host, holder);

        if let Some(player) = host.player(event.player) {
            let welcome = Text::literal(format!("Welcome to Advent of Ascension, {}!", event.name));
            let _ = player.tell(host, welcome);
        }
    }

    fn entity_tick_listened(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut mod_api::EntityTickListenedEvent,
    ) {
        event.listened = true;
    }

    fn entity_tick_post(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::EntityTickPostEvent<'_>,
    ) {
        if event.kind == "minecraft:player" {
            let holder = Holder::Entity(event.entity);
            if let Ok(mut resources) = RESOURCES.get(host, holder) {
                for res in &mut resources {
                    res.tick(20.0, 20.0);
                }
                let _ = RESOURCES.set(host, holder, resources);
            }
            return;
        }

        if event.kind.starts_with("aoa3:") {
            mob_ai::tick_brain(host, event.kind, event.entity);
            if mob_ai::is_boss(event.kind) {
                mob_ai::tick_boss(host, event.kind, event.entity);
            }
        }
    }

    fn living_damage_post(
        &self,
        host: &mut dyn LevelRandomHost,
        event: &mut LivingDamagePostEvent<'_>,
    ) {
        let entity_id = event.entity as u32;
        let victim_holder = Holder::Entity(entity_id);

        if let Ok(tracking) = ARMOR_TRACKING.get(host, victim_holder) {
            if let Some(ref bonus) = tracking.active_set_bonus() {
                if armor::is_immune_to(bonus, event.source.damage_type) {
                    return;
                }
            }
        }

        if let Ok(mut resources) = RESOURCES.get(host, victim_holder) {
            for res in &mut resources {
                res.on_player_hit();
            }
            let _ = RESOURCES.set(host, victim_holder, resources);
        }

        let damage_dealt = event.container.health_damage() as f64;
        if damage_dealt > 0.0 && event.source.causing != 0 {
            let attacker_holder = Holder::Entity(event.source.causing as u32);
            if let Ok(mut resources) = RESOURCES.get(host, attacker_holder) {
                let rage_gain = (damage_dealt * 0.1).min(5.0);
                for res in &mut resources {
                    if matches!(res.kind, ResourceKind::Rage) {
                        res.current = (res.current + rage_gain).min(res.max);
                    }
                }
                let _ = RESOURCES.set(host, attacker_holder, resources);
            }
        }
    }

    fn use_item_on_block(
        &self,
        host: HostSide,
        event: &mut UseItemOnBlockEvent<'_>,
    ) -> Flow {
        portal_parts::handle_use_item_on_block(host, event)
    }

    fn living_equipment_change(
        &self,
        host: &mut dyn ServerHost,
        event: &mut LivingEquipmentChangeEvent<'_>,
    ) {
        if event.kind != "minecraft:player" {
            return;
        }
        if !["head", "chest", "legs", "feet"].contains(&event.slot) {
            return;
        }

        let holder = Holder::Entity(event.entity);
        let new_item_id = event
            .to
            .map(|stack| stack.item().id(host))
            .unwrap_or_default();

        if let Ok(mut tracking) = ARMOR_TRACKING.get(host, holder) {
            tracking.set_slot(event.slot, new_item_id);
            let _ = ARMOR_TRACKING.set(host, holder, tracking);
        }
    }

    fn register_entity_renderers(
        &self,
        _context: &RegistrationContext,
        event: &mut RegisterEntityRenderersEvent<'_>,
    ) {
        for (entity_type, renderer) in rendering::build_renderers() {
            event.renderers.register(entity_type, renderer);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn armor_tracking_full_set() {
        let mut t = ArmorTracking::default();
        t.set_slot("head", "aoa3:knight_helmet".into());
        t.set_slot("chest", "aoa3:knight_chestplate".into());
        t.set_slot("legs", "aoa3:knight_leggings".into());
        t.set_slot("feet", "aoa3:knight_boots".into());
        let bonus = t.active_set_bonus();
        assert!(matches!(bonus, Some(SetBonus::DamageReduction { .. })));
    }

    #[test]
    fn armor_tracking_mixed_set() {
        let mut t = ArmorTracking::default();
        t.set_slot("head", "aoa3:knight_helmet".into());
        t.set_slot("chest", "aoa3:alacrity_chestplate".into());
        t.set_slot("legs", "aoa3:knight_leggings".into());
        t.set_slot("feet", "aoa3:knight_boots".into());
        assert!(t.active_set_bonus().is_none());
    }

    #[test]
    fn armor_tracking_empty() {
        let t = ArmorTracking::default();
        assert!(t.active_set_bonus().is_none());
    }

    #[test]
    fn armor_tracking_non_aoa_items() {
        let mut t = ArmorTracking::default();
        t.set_slot("head", "minecraft:iron_helmet".into());
        t.set_slot("chest", "minecraft:iron_chestplate".into());
        t.set_slot("legs", "minecraft:iron_leggings".into());
        t.set_slot("feet", "minecraft:iron_boots".into());
        assert!(t.active_set_bonus().is_none());
    }
}
