use std::collections::HashSet;
use std::sync::Mutex;

use mod_api::{GoalSpec, MobFilter, ServerHost};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AiType {
    Melee,
    Ranged,
    Passive,
    Flying,
    Aquatic,
    Boss,
    Npc,
}

#[derive(Debug, Clone)]
pub struct MobBrain {
    pub mob_id: &'static str,
    pub ai_type: AiType,
    pub attack_range: f64,
    pub follow_range: f64,
    pub speed: f64,
}

pub fn melee_brain(mob_id: &'static str, speed: f64, attack_range: f64) -> MobBrain {
    MobBrain {
        mob_id,
        ai_type: AiType::Melee,
        attack_range,
        follow_range: 24.0,
        speed,
    }
}

pub fn ranged_brain(mob_id: &'static str, speed: f64, range: f64) -> MobBrain {
    MobBrain {
        mob_id,
        ai_type: AiType::Ranged,
        attack_range: range,
        follow_range: range + 8.0,
        speed,
    }
}

pub fn passive_brain(mob_id: &'static str, speed: f64) -> MobBrain {
    MobBrain {
        mob_id,
        ai_type: AiType::Passive,
        attack_range: 0.0,
        follow_range: 16.0,
        speed,
    }
}

pub fn flying_brain(mob_id: &'static str, speed: f64, attack_range: f64) -> MobBrain {
    MobBrain {
        mob_id,
        ai_type: AiType::Flying,
        attack_range,
        follow_range: 32.0,
        speed,
    }
}

pub fn boss_brain(mob_id: &'static str, speed: f64, attack_range: f64) -> MobBrain {
    MobBrain {
        mob_id,
        ai_type: AiType::Boss,
        attack_range,
        follow_range: 64.0,
        speed,
    }
}

pub fn npc_brain(mob_id: &'static str) -> MobBrain {
    MobBrain {
        mob_id,
        ai_type: AiType::Npc,
        attack_range: 0.0,
        follow_range: 10.0,
        speed: 0.3,
    }
}

pub fn mob_brains() -> Vec<MobBrain> {
    vec![
        melee_brain("charger", 0.35, 2.0),
        melee_brain("chomper", 0.3, 2.5),
        melee_brain("cyclops", 0.25, 3.0),
        melee_brain("ghost", 0.3, 2.0),
        melee_brain("goblin", 0.35, 1.5),
        melee_brain("sasquatch", 0.25, 3.0),
        melee_brain("yeti", 0.28, 2.5),
        melee_brain("void_walker", 0.32, 2.5),
        melee_brain("embrake", 0.3, 2.0),
        melee_brain("flamewalker", 0.3, 2.0),
        melee_brain("infernal", 0.28, 2.5),
        melee_brain("hellfire", 0.3, 3.0),
        melee_brain("tyrosaur", 0.25, 4.0),
        melee_brain("veloraptor", 0.4, 2.0),
        melee_brain("spinoledon", 0.28, 3.0),
        melee_brain("smilodon", 0.35, 2.5),
        melee_brain("deinotherium", 0.22, 3.5),
        melee_brain("nospike", 0.3, 2.0),
        flying_brain("meganeuropsis", 0.35, 2.0),
        flying_brain("opteryx", 0.3, 2.5),
        passive_brain("bush_baby", 0.3),
        passive_brain("pixon", 0.25),
        passive_brain("arkback", 0.25),
        passive_brain("chocaw", 0.3),
        passive_brain("tharafly", 0.28),
        npc_brain("lottoman"),
        npc_brain("skill_master"),
        npc_brain("undead_herald"),
        boss_brain("king_bambambam", 0.3, 3.0),
        boss_brain("smash", 0.25, 4.0),
        boss_brain("skeletron", 0.3, 2.5),
        boss_brain("nethengeic_wither", 0.3, 3.5),
        boss_brain("tyrosaur_boss", 0.28, 4.0),
        boss_brain("emperor_beast", 0.2, 5.0),
    ]
}

static INITIALIZED_MOBS: Mutex<Option<HashSet<u32>>> = Mutex::new(None);

fn is_initialized(entity_id: u32) -> bool {
    let guard = INITIALIZED_MOBS.lock().unwrap_or_else(|e| e.into_inner());
    guard.as_ref().is_some_and(|set| set.contains(&entity_id))
}

fn mark_initialized(entity_id: u32) {
    let mut guard = INITIALIZED_MOBS.lock().unwrap_or_else(|e| e.into_inner());
    guard.get_or_insert_with(HashSet::new).insert(entity_id);
}

pub fn cleanup_entity(entity_id: u32) {
    let mut guard = INITIALIZED_MOBS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(set) = guard.as_mut() {
        set.remove(&entity_id);
    }
}

fn setup_goals(host: &mut dyn ServerHost, brain: &MobBrain, mob: mod_api::MobRef) {
    match brain.ai_type {
        AiType::Melee => {
            mob.add_goal(host, 0, &GoalSpec::Float);
            mob.add_goal(host, 2, &GoalSpec::MeleeAttack {
                speed: brain.speed * 1.2,
                follow_unseen: true,
            });
            mob.add_goal(host, 5, &GoalSpec::Stroll {
                speed: brain.speed,
                interval: 80,
                water_avoiding: Some(0.8),
                swim: false,
                flying: false,
            });
            mob.add_goal(host, 6, &GoalSpec::LookAtPlayer {
                range: 8.0,
                probability: 0.02,
                only_horizontal: false,
                mobs: false,
                only: None,
            });
            mob.add_goal(host, 7, &GoalSpec::RandomLookAround);

            mob.add_target_goal(host, 1, &GoalSpec::HurtByTarget { alert: true });
            mob.add_target_goal(host, 2, &GoalSpec::NearestTarget {
                prey: MobFilter::Player,
                must_see: true,
                must_reach: false,
                interval: 10,
            });
        }
        AiType::Ranged => {
            mob.add_goal(host, 0, &GoalSpec::Float);
            mob.add_goal(host, 4, &GoalSpec::Stroll {
                speed: brain.speed,
                interval: 80,
                water_avoiding: Some(0.8),
                swim: false,
                flying: false,
            });
            mob.add_goal(host, 5, &GoalSpec::LookAtPlayer {
                range: 12.0,
                probability: 0.02,
                only_horizontal: false,
                mobs: false,
                only: None,
            });
            mob.add_goal(host, 6, &GoalSpec::RandomLookAround);

            mob.add_target_goal(host, 1, &GoalSpec::HurtByTarget { alert: false });
            mob.add_target_goal(host, 2, &GoalSpec::NearestTarget {
                prey: MobFilter::Player,
                must_see: true,
                must_reach: false,
                interval: 10,
            });
        }
        AiType::Passive => {
            mob.add_goal(host, 0, &GoalSpec::Float);
            mob.add_goal(host, 1, &GoalSpec::Panic { speed: brain.speed * 1.5, water_range: None });
            mob.add_goal(host, 3, &GoalSpec::Stroll {
                speed: brain.speed,
                interval: 120,
                water_avoiding: Some(0.8),
                swim: false,
                flying: false,
            });
            mob.add_goal(host, 4, &GoalSpec::LookAtPlayer {
                range: 6.0,
                probability: 0.02,
                only_horizontal: false,
                mobs: false,
                only: None,
            });
            mob.add_goal(host, 5, &GoalSpec::RandomLookAround);
        }
        AiType::Flying => {
            mob.add_goal(host, 0, &GoalSpec::Float);
            mob.add_goal(host, 2, &GoalSpec::MeleeAttack {
                speed: brain.speed * 1.3,
                follow_unseen: true,
            });
            mob.add_goal(host, 4, &GoalSpec::Stroll {
                speed: brain.speed,
                interval: 60,
                water_avoiding: None,
                swim: false,
                flying: true,
            });
            mob.add_goal(host, 5, &GoalSpec::LookAtPlayer {
                range: 10.0,
                probability: 0.02,
                only_horizontal: false,
                mobs: false,
                only: None,
            });

            mob.add_target_goal(host, 1, &GoalSpec::HurtByTarget { alert: false });
            mob.add_target_goal(host, 2, &GoalSpec::NearestTarget {
                prey: MobFilter::Player,
                must_see: true,
                must_reach: false,
                interval: 10,
            });
        }
        AiType::Boss => {
            mob.add_goal(host, 0, &GoalSpec::Float);
            mob.add_goal(host, 2, &GoalSpec::MeleeAttack {
                speed: brain.speed * 1.5,
                follow_unseen: true,
            });
            mob.add_goal(host, 5, &GoalSpec::Stroll {
                speed: brain.speed * 0.8,
                interval: 40,
                water_avoiding: Some(1.0),
                swim: false,
                flying: false,
            });
            mob.add_goal(host, 6, &GoalSpec::LookAtPlayer {
                range: 16.0,
                probability: 0.1,
                only_horizontal: false,
                mobs: false,
                only: None,
            });

            mob.add_target_goal(host, 1, &GoalSpec::HurtByTarget { alert: false });
            mob.add_target_goal(host, 2, &GoalSpec::NearestTarget {
                prey: MobFilter::Player,
                must_see: false,
                must_reach: false,
                interval: 1,
            });
        }
        AiType::Npc => {
            mob.add_goal(host, 0, &GoalSpec::Float);
            mob.add_goal(host, 1, &GoalSpec::Panic { speed: 0.5, water_range: None });
            mob.add_goal(host, 4, &GoalSpec::Stroll {
                speed: 0.3,
                interval: 200,
                water_avoiding: Some(1.0),
                swim: false,
                flying: false,
            });
            mob.add_goal(host, 5, &GoalSpec::LookAtPlayer {
                range: 8.0,
                probability: 0.1,
                only_horizontal: false,
                mobs: true,
                only: None,
            });
            mob.add_goal(host, 6, &GoalSpec::RandomLookAround);
        }
        AiType::Aquatic => {
            mob.add_goal(host, 0, &GoalSpec::Float);
            mob.add_goal(host, 2, &GoalSpec::MeleeAttack {
                speed: brain.speed,
                follow_unseen: false,
            });
            mob.add_goal(host, 4, &GoalSpec::Stroll {
                speed: brain.speed,
                interval: 80,
                water_avoiding: None,
                swim: true,
                flying: false,
            });

            mob.add_target_goal(host, 1, &GoalSpec::HurtByTarget { alert: false });
        }
    }
}

pub fn tick_brain(host: &mut dyn ServerHost, entity_kind: &str, entity_id: u32) {
    if is_initialized(entity_id) {
        return;
    }

    let mob_id = entity_kind.strip_prefix("aoa3:").unwrap_or(entity_kind);
    let brains = mob_brains();
    let brain = match brains.iter().find(|b| b.mob_id == mob_id) {
        Some(b) => b,
        None => return,
    };

    let entity_ref = match host.entity(entity_id) {
        Some(e) => e,
        None => return,
    };
    let mob = match host.mob(entity_ref) {
        Some(m) => m,
        None => return,
    };

    setup_goals(host, brain, mob);
    mark_initialized(entity_id);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mob_brain_count() {
        assert!(mob_brains().len() >= 30);
    }

    #[test]
    fn test_melee_has_attack_range() {
        let m = melee_brain("test", 0.3, 2.0);
        assert!(m.attack_range > 0.0);
    }

    #[test]
    fn test_passive_no_attack() {
        let p = passive_brain("test", 0.3);
        assert_eq!(p.attack_range, 0.0);
    }

    #[test]
    fn test_boss_wide_follow() {
        let b = boss_brain("test", 0.3, 3.0);
        assert!(b.follow_range >= 48.0);
    }

    #[test]
    fn test_flying_type() {
        let f = flying_brain("test", 0.3, 2.0);
        assert_eq!(f.ai_type, AiType::Flying);
    }

    #[test]
    fn test_npc_type() {
        let n = npc_brain("test");
        assert_eq!(n.ai_type, AiType::Npc);
    }

    #[test]
    fn test_initialization_tracking() {
        assert!(!is_initialized(99999));
        mark_initialized(99999);
        assert!(is_initialized(99999));
        cleanup_entity(99999);
        assert!(!is_initialized(99999));
    }
}
