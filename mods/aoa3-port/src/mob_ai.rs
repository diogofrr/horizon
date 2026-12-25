use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

use mod_api::{GoalSpec, MobFilter, ServerHost, SpawnReason};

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

// --- Boss phase attack system ---

const BOSS_IDS: &[&str] = &[
    "king_bambambam", "smash", "skeletron",
    "nethengeic_wither", "tyrosaur_boss", "emperor_beast",
];

pub fn is_boss(mob_id: &str) -> bool {
    BOSS_IDS.contains(&mob_id)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BossAttackType {
    Melee,
    Ranged,
    AreaOfEffect,
    Charge,
    Summon,
    Special,
}

#[derive(Debug, Clone)]
pub struct BossAttack {
    pub name: &'static str,
    pub cooldown_ticks: u32,
    pub damage: f64,
    pub range: f64,
    pub attack_type: BossAttackType,
}

#[derive(Debug, Clone)]
pub struct BossAttackPattern {
    pub boss_id: &'static str,
    pub phase: u32,
    pub attacks: Vec<BossAttack>,
}

pub fn boss_attack_patterns() -> Vec<BossAttackPattern> {
    vec![
        BossAttackPattern {
            boss_id: "king_bambambam",
            phase: 1,
            attacks: vec![
                BossAttack { name: "Ground Pound", cooldown_ticks: 60, damage: 12.0, range: 5.0, attack_type: BossAttackType::AreaOfEffect },
                BossAttack { name: "Summon Bams", cooldown_ticks: 200, damage: 0.0, range: 0.0, attack_type: BossAttackType::Summon },
            ],
        },
        BossAttackPattern {
            boss_id: "king_bambambam",
            phase: 2,
            attacks: vec![
                BossAttack { name: "Enraged Pound", cooldown_ticks: 40, damage: 18.0, range: 7.0, attack_type: BossAttackType::AreaOfEffect },
                BossAttack { name: "Charge", cooldown_ticks: 80, damage: 15.0, range: 12.0, attack_type: BossAttackType::Charge },
                BossAttack { name: "Summon Elites", cooldown_ticks: 300, damage: 0.0, range: 0.0, attack_type: BossAttackType::Summon },
            ],
        },
        BossAttackPattern {
            boss_id: "smash",
            phase: 1,
            attacks: vec![
                BossAttack { name: "Smash Attack", cooldown_ticks: 40, damage: 15.0, range: 4.0, attack_type: BossAttackType::Melee },
                BossAttack { name: "Shockwave", cooldown_ticks: 100, damage: 10.0, range: 8.0, attack_type: BossAttackType::AreaOfEffect },
            ],
        },
        BossAttackPattern {
            boss_id: "smash",
            phase: 2,
            attacks: vec![
                BossAttack { name: "Heavy Smash", cooldown_ticks: 30, damage: 22.0, range: 5.0, attack_type: BossAttackType::Melee },
                BossAttack { name: "Ground Shatter", cooldown_ticks: 80, damage: 14.0, range: 10.0, attack_type: BossAttackType::AreaOfEffect },
            ],
        },
        BossAttackPattern {
            boss_id: "skeletron",
            phase: 1,
            attacks: vec![
                BossAttack { name: "Bone Throw", cooldown_ticks: 30, damage: 8.0, range: 16.0, attack_type: BossAttackType::Ranged },
                BossAttack { name: "Melee Swipe", cooldown_ticks: 20, damage: 10.0, range: 3.0, attack_type: BossAttackType::Melee },
            ],
        },
        BossAttackPattern {
            boss_id: "skeletron",
            phase: 2,
            attacks: vec![
                BossAttack { name: "Bone Barrage", cooldown_ticks: 20, damage: 10.0, range: 20.0, attack_type: BossAttackType::Ranged },
                BossAttack { name: "Summon Skeletons", cooldown_ticks: 150, damage: 0.0, range: 0.0, attack_type: BossAttackType::Summon },
            ],
        },
        BossAttackPattern {
            boss_id: "nethengeic_wither",
            phase: 1,
            attacks: vec![
                BossAttack { name: "Wither Skull", cooldown_ticks: 40, damage: 12.0, range: 24.0, attack_type: BossAttackType::Ranged },
                BossAttack { name: "Dash", cooldown_ticks: 80, damage: 10.0, range: 10.0, attack_type: BossAttackType::Charge },
            ],
        },
        BossAttackPattern {
            boss_id: "nethengeic_wither",
            phase: 2,
            attacks: vec![
                BossAttack { name: "Triple Skull", cooldown_ticks: 30, damage: 14.0, range: 24.0, attack_type: BossAttackType::Ranged },
                BossAttack { name: "Wither Nova", cooldown_ticks: 120, damage: 16.0, range: 8.0, attack_type: BossAttackType::AreaOfEffect },
            ],
        },
        BossAttackPattern {
            boss_id: "tyrosaur_boss",
            phase: 1,
            attacks: vec![
                BossAttack { name: "Bite", cooldown_ticks: 25, damage: 14.0, range: 4.0, attack_type: BossAttackType::Melee },
                BossAttack { name: "Tail Sweep", cooldown_ticks: 60, damage: 10.0, range: 6.0, attack_type: BossAttackType::AreaOfEffect },
            ],
        },
        BossAttackPattern {
            boss_id: "tyrosaur_boss",
            phase: 2,
            attacks: vec![
                BossAttack { name: "Frenzy Bite", cooldown_ticks: 15, damage: 20.0, range: 5.0, attack_type: BossAttackType::Melee },
                BossAttack { name: "Stomp", cooldown_ticks: 50, damage: 16.0, range: 8.0, attack_type: BossAttackType::AreaOfEffect },
                BossAttack { name: "Summon Pack", cooldown_ticks: 200, damage: 0.0, range: 0.0, attack_type: BossAttackType::Summon },
            ],
        },
        BossAttackPattern {
            boss_id: "emperor_beast",
            phase: 1,
            attacks: vec![
                BossAttack { name: "Crush", cooldown_ticks: 35, damage: 18.0, range: 5.0, attack_type: BossAttackType::Melee },
                BossAttack { name: "Tremor", cooldown_ticks: 80, damage: 12.0, range: 10.0, attack_type: BossAttackType::AreaOfEffect },
            ],
        },
        BossAttackPattern {
            boss_id: "emperor_beast",
            phase: 2,
            attacks: vec![
                BossAttack { name: "Emperor Crush", cooldown_ticks: 25, damage: 25.0, range: 6.0, attack_type: BossAttackType::Melee },
                BossAttack { name: "Earthquake", cooldown_ticks: 60, damage: 18.0, range: 14.0, attack_type: BossAttackType::AreaOfEffect },
                BossAttack { name: "Summon Guards", cooldown_ticks: 250, damage: 0.0, range: 0.0, attack_type: BossAttackType::Summon },
            ],
        },
    ]
}

struct BossState {
    phase: u32,
    cooldowns: Vec<u32>,
    tick: u32,
}

static BOSS_STATES: Mutex<Option<HashMap<u32, BossState>>> = Mutex::new(None);

fn get_or_init_boss(entity_id: u32, attack_count: usize) -> bool {
    let mut guard = BOSS_STATES.lock().unwrap_or_else(|e| e.into_inner());
    let map = guard.get_or_insert_with(HashMap::new);
    if map.contains_key(&entity_id) {
        return false;
    }
    map.insert(entity_id, BossState {
        phase: 1,
        cooldowns: vec![0; attack_count],
        tick: 0,
    });
    true
}

fn summon_type_for_boss(boss_id: &str) -> &str {
    match boss_id {
        "king_bambambam" => "aoa3:goblin",
        "skeletron" => "minecraft:skeleton",
        "tyrosaur_boss" => "aoa3:veloraptor",
        "emperor_beast" => "aoa3:charger",
        _ => "aoa3:goblin",
    }
}

pub fn tick_boss(host: &mut dyn ServerHost, entity_kind: &str, entity_id: u32) {
    let mob_id = entity_kind.strip_prefix("aoa3:").unwrap_or(entity_kind);
    if !is_boss(mob_id) {
        return;
    }

    let patterns = boss_attack_patterns();
    let all_for_boss: Vec<&BossAttackPattern> = patterns.iter()
        .filter(|p| p.boss_id == mob_id)
        .collect();
    if all_for_boss.is_empty() {
        return;
    }

    let max_attacks = all_for_boss.iter().map(|p| p.attacks.len()).max().unwrap_or(0);
    get_or_init_boss(entity_id, max_attacks);

    let entity_ref = match host.entity(entity_id) {
        Some(e) => e,
        None => return,
    };
    let living = match host.living(entity_ref) {
        Some(l) => l,
        None => return,
    };
    let mob = match host.mob(entity_ref) {
        Some(m) => m,
        None => return,
    };

    let health = living.health(host).unwrap_or(1.0);
    let max_hp = living.max_health(host).unwrap_or(1.0);
    let hp_pct = if max_hp > 0.0 { health / max_hp } else { 1.0 };
    let current_phase = if hp_pct > 0.5 { 1u32 } else { 2 };

    let boss_pos = match entity_ref.position(host) {
        Some(p) => p,
        None => return,
    };
    let level = match entity_ref.level(host) {
        Some(l) => l,
        None => return,
    };

    let target_ref = mob.target(host);
    let target_pos = target_ref.and_then(|t| t.entity().position(host));

    let pattern = match all_for_boss.iter().find(|p| p.phase == current_phase) {
        Some(p) => *p,
        None => return,
    };

    let mut guard = BOSS_STATES.lock().unwrap_or_else(|e| e.into_inner());
    let state = match guard.as_mut().and_then(|m| m.get_mut(&entity_id)) {
        Some(s) => s,
        None => return,
    };

    state.phase = current_phase;
    state.tick += 1;

    for cd in state.cooldowns.iter_mut() {
        *cd = cd.saturating_sub(1);
    }

    let mut chosen_attack: Option<(usize, BossAttackType, f64, f64)> = None;
    for (i, attack) in pattern.attacks.iter().enumerate() {
        if i >= state.cooldowns.len() {
            break;
        }
        if state.cooldowns[i] > 0 {
            continue;
        }

        let in_range = match target_pos {
            Some(tp) => {
                let dx = boss_pos[0] - tp[0];
                let dz = boss_pos[2] - tp[2];
                let dist_sq = dx * dx + dz * dz;
                dist_sq <= attack.range * attack.range
            }
            None => false,
        };

        if !in_range && !matches!(attack.attack_type, BossAttackType::Summon) {
            continue;
        }

        chosen_attack = Some((i, attack.attack_type, attack.damage, attack.range));
        state.cooldowns[i] = attack.cooldown_ticks;
        break;
    }

    drop(guard);

    let Some((_, attack_type, damage, range)) = chosen_attack else {
        return;
    };

    match attack_type {
        BossAttackType::Melee => {
            if let Some(target) = target_ref {
                mob.attack(host, target);
            }
        }
        BossAttackType::Ranged => {
            if let Some(target) = target_ref {
                target.entity().hurt(
                    host,
                    "minecraft:mob_attack",
                    damage as f32,
                    Some(entity_ref),
                    Some(entity_ref),
                );
            }
        }
        BossAttackType::AreaOfEffect => {
            let min = [boss_pos[0] - range, boss_pos[1] - 2.0, boss_pos[2] - range];
            let max = [boss_pos[0] + range, boss_pos[1] + 4.0, boss_pos[2] + range];
            if let Some(entities) = level.entities_in(host, min, max) {
                for ent in entities {
                    if ent.id() == entity_id {
                        continue;
                    }
                    ent.hurt(
                        host,
                        "minecraft:mob_attack",
                        damage as f32,
                        Some(entity_ref),
                        Some(entity_ref),
                    );
                }
            }
        }
        BossAttackType::Charge => {
            if let Some(tp) = target_pos {
                mob.move_to(host, tp, 2.0);
                if let Some(target) = target_ref {
                    mob.attack(host, target);
                }
            }
        }
        BossAttackType::Summon => {
            let summon_kind = format!("{}", summon_type_for_boss(mob_id));
            for i in 0..2u32 {
                let offset = (i as f64) * 2.0 - 1.0;
                let spawn_pos = [boss_pos[0] + offset, boss_pos[1], boss_pos[2] + offset];
                level.spawn_mob(host, &summon_kind, spawn_pos, SpawnReason::MobSummoned);
            }
        }
        BossAttackType::Special => {}
    }
}

pub fn cleanup_boss(entity_id: u32) {
    let mut guard = BOSS_STATES.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(map) = guard.as_mut() {
        map.remove(&entity_id);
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
            mob.add_goal(host, 2, &GoalSpec::MeleeAttackTimed {
                speed: brain.speed * 1.1,
                follow_unseen: true,
                delay: 30,
                hit_tick: 15,
                reach_sqr: brain.attack_range * brain.attack_range,
            });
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
            mob.add_goal(host, 2, &GoalSpec::MeleeAttackTimed {
                speed: brain.speed * 1.5,
                follow_unseen: true,
                delay: 20,
                hit_tick: 10,
                reach_sqr: brain.attack_range * brain.attack_range,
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
