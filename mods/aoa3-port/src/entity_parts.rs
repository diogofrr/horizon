use mod_api::{
    self, Activity, Behavior, BehaviorCx, BehaviorRegistrar, BrainMemory, EntityPart,
    GeneralEntityTickEvent, MemoryStatus, ServerHost,
};
use crate::mob_ai::{self, AiType};

pub struct AoaMobPart;

#[mod_api::horizon_part]
impl EntityPart for AoaMobPart {
    fn register_behaviors(&self, behaviors: &mut BehaviorRegistrar<'_>) {
        let mob_type = behaviors.mob().id().to_owned();
        let mob_id = mob_type.strip_prefix("aoa3:").unwrap_or(&mob_type);

        let brains = mob_ai::mob_brains();
        let brain = match brains.iter().find(|b| b.mob_id == mob_id) {
            Some(b) => b,
            None => return,
        };

        match brain.ai_type {
            AiType::Melee | AiType::Boss | AiType::Flying => {
                let _ = behaviors.add(
                    Activity::Fight,
                    2,
                    200,
                    600,
                    &[(BrainMemory::AttackTarget, MemoryStatus::Present)],
                    MeleeApproach {
                        speed: brain.speed,
                        reach: brain.attack_range as i32,
                    },
                );
            }
            AiType::Ranged => {
                let _ = behaviors.add(
                    Activity::Fight,
                    2,
                    200,
                    600,
                    &[(BrainMemory::AttackTarget, MemoryStatus::Present)],
                    RangedApproach {
                        speed: brain.speed,
                        stand_off: (brain.attack_range * 0.6) as i32,
                    },
                );
            }
            AiType::Passive => {
                let _ = behaviors.add(
                    Activity::Idle,
                    5,
                    120,
                    400,
                    &[],
                    Wander { speed: brain.speed * 0.8 },
                );
            }
            _ => {}
        }

        if brain.ai_type != AiType::Boss {
            let _ = behaviors.add(
                Activity::Idle,
                6,
                200,
                600,
                &[],
                Wander { speed: brain.speed * 0.6 },
            );
        }
    }

    fn general_entity_tick(
        &self,
        host: &mut dyn ServerHost,
        event: &mut GeneralEntityTickEvent<'_>,
    ) {
        mob_ai::tick_brain(host, event.kind, event.entity.id());
    }
}

struct MeleeApproach {
    speed: f64,
    reach: i32,
}

impl Behavior for MeleeApproach {
    fn check_extra_start_conditions(&mut self, cx: &mut BehaviorCx<'_>) -> bool {
        cx.attack_target().is_some()
    }

    fn start(&mut self, cx: &mut BehaviorCx<'_>) {
        if let Some(target) = cx.attack_target() {
            if let Some(pos) = target.entity().position(cx.host()) {
                cx.set_walk_target(
                    [pos[0] as i32, pos[1] as i32, pos[2] as i32],
                    self.speed,
                    self.reach.max(1),
                );
            }
        }
    }

    fn can_still_use(&mut self, cx: &mut BehaviorCx<'_>) -> bool {
        cx.attack_target().is_some()
    }

    fn tick(&mut self, cx: &mut BehaviorCx<'_>) {
        if let Some(target) = cx.attack_target() {
            if let Some(pos) = target.entity().position(cx.host()) {
                cx.set_walk_target(
                    [pos[0] as i32, pos[1] as i32, pos[2] as i32],
                    self.speed,
                    self.reach.max(1),
                );
            }
        }
    }

    fn name(&self) -> &'static str {
        "aoa3:melee_approach"
    }
}

struct RangedApproach {
    speed: f64,
    stand_off: i32,
}

impl Behavior for RangedApproach {
    fn check_extra_start_conditions(&mut self, cx: &mut BehaviorCx<'_>) -> bool {
        cx.attack_target().is_some()
    }

    fn start(&mut self, cx: &mut BehaviorCx<'_>) {
        if let Some(target) = cx.attack_target() {
            if let Some(pos) = target.entity().position(cx.host()) {
                cx.set_walk_target(
                    [pos[0] as i32, pos[1] as i32, pos[2] as i32],
                    self.speed,
                    self.stand_off.max(4),
                );
            }
        }
    }

    fn can_still_use(&mut self, cx: &mut BehaviorCx<'_>) -> bool {
        cx.attack_target().is_some()
    }

    fn tick(&mut self, cx: &mut BehaviorCx<'_>) {
        if let Some(target) = cx.attack_target() {
            if let Some(pos) = target.entity().position(cx.host()) {
                cx.set_walk_target(
                    [pos[0] as i32, pos[1] as i32, pos[2] as i32],
                    self.speed,
                    self.stand_off.max(4),
                );
            }
        }
    }

    fn name(&self) -> &'static str {
        "aoa3:ranged_approach"
    }
}

struct Wander {
    speed: f64,
}

impl Behavior for Wander {
    fn start(&mut self, cx: &mut BehaviorCx<'_>) {
        if let Some(pos) = cx.mob().entity().position(cx.host()) {
            cx.set_walk_target(
                [pos[0] as i32 + 5, pos[1] as i32, pos[2] as i32 + 5],
                self.speed,
                1,
            );
        }
    }

    fn can_still_use(&mut self, cx: &mut BehaviorCx<'_>) -> bool {
        cx.walk_target().is_some()
    }

    fn name(&self) -> &'static str {
        "aoa3:wander"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mob_part_is_send_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<AoaMobPart>();
    }

    #[test]
    fn all_brains_have_valid_speed() {
        for brain in mob_ai::mob_brains() {
            assert!(brain.speed > 0.0, "{} has zero speed", brain.mob_id);
        }
    }

    #[test]
    fn melee_approach_name() {
        let b = MeleeApproach { speed: 0.3, reach: 2 };
        assert_eq!(b.name(), "aoa3:melee_approach");
    }

    #[test]
    fn ranged_approach_name() {
        let b = RangedApproach { speed: 0.3, stand_off: 8 };
        assert_eq!(b.name(), "aoa3:ranged_approach");
    }

    #[test]
    fn wander_name() {
        let b = Wander { speed: 0.25 };
        assert_eq!(b.name(), "aoa3:wander");
    }
}
