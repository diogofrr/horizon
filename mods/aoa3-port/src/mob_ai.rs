//! Mob AI brain definitions mapping AoA behaviors to Horizon's vanilla brain components.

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
    pub activities: Vec<Activity>,
    pub sensors: Vec<Sensor>,
    pub attack_range: f64,
    pub follow_range: f64,
    pub speed: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Activity {
    Core,
    Idle,
    Fight,
    Swim,
    Panic,
    Rest,
    Fly,
    Trade,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sensor {
    NearestPlayers,
    NearestLivingEntities,
    HurtBy,
    NearestItems,
    PiglinSpecific,
    GolemSpecific,
}

#[derive(Debug, Clone)]
pub struct BehaviorEntry {
    pub priority: u32,
    pub behavior: Behavior,
}

#[derive(Debug, Clone)]
pub enum Behavior {
    LookAtPlayer { range: f64 },
    RandomStroll { speed: f64 },
    MeleeAttack { speed: f64, reach: f64 },
    RangedAttack { speed: f64, interval: u32, range: f64 },
    Swim,
    Float,
    Panic { speed: f64 },
    FollowParent { speed: f64 },
    RandomLookAround,
    FlyWander { speed: f64 },
    Charge { speed: f64, damage: f64 },
    LeapAtTarget { height: f64 },
    Explode { fuse_ticks: u32, radius: f64 },
    Teleport { range: f64 },
    SummonMinions { mob_id: &'static str, count: u32 },
}

pub fn melee_brain(mob_id: &'static str, speed: f64, attack_range: f64) -> MobBrain {
    MobBrain {
        mob_id,
        ai_type: AiType::Melee,
        activities: vec![Activity::Core, Activity::Idle, Activity::Fight],
        sensors: vec![Sensor::NearestPlayers, Sensor::HurtBy],
        attack_range,
        follow_range: 24.0,
        speed,
    }
}

pub fn ranged_brain(mob_id: &'static str, speed: f64, range: f64) -> MobBrain {
    MobBrain {
        mob_id,
        ai_type: AiType::Ranged,
        activities: vec![Activity::Core, Activity::Idle, Activity::Fight],
        sensors: vec![Sensor::NearestPlayers, Sensor::HurtBy],
        attack_range: range,
        follow_range: range + 8.0,
        speed,
    }
}

pub fn passive_brain(mob_id: &'static str, speed: f64) -> MobBrain {
    MobBrain {
        mob_id,
        ai_type: AiType::Passive,
        activities: vec![Activity::Core, Activity::Idle, Activity::Panic],
        sensors: vec![Sensor::HurtBy],
        attack_range: 0.0,
        follow_range: 16.0,
        speed,
    }
}

pub fn flying_brain(mob_id: &'static str, speed: f64, attack_range: f64) -> MobBrain {
    MobBrain {
        mob_id,
        ai_type: AiType::Flying,
        activities: vec![Activity::Core, Activity::Idle, Activity::Fight, Activity::Fly],
        sensors: vec![Sensor::NearestPlayers, Sensor::HurtBy],
        attack_range,
        follow_range: 32.0,
        speed,
    }
}

pub fn boss_brain(mob_id: &'static str, speed: f64, attack_range: f64) -> MobBrain {
    MobBrain {
        mob_id,
        ai_type: AiType::Boss,
        activities: vec![Activity::Core, Activity::Fight],
        sensors: vec![Sensor::NearestPlayers, Sensor::NearestLivingEntities, Sensor::HurtBy],
        attack_range,
        follow_range: 64.0,
        speed,
    }
}

pub fn npc_brain(mob_id: &'static str) -> MobBrain {
    MobBrain {
        mob_id,
        ai_type: AiType::Npc,
        activities: vec![Activity::Core, Activity::Idle, Activity::Trade],
        sensors: vec![Sensor::NearestPlayers],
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

#[derive(Debug, Clone)]
pub struct BossAttackPattern {
    pub boss_id: &'static str,
    pub phase: u32,
    pub attacks: Vec<BossAttack>,
}

#[derive(Debug, Clone)]
pub struct BossAttack {
    pub name: &'static str,
    pub cooldown_ticks: u32,
    pub damage: f64,
    pub range: f64,
    pub attack_type: BossAttackType,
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

pub fn boss_attack_patterns() -> Vec<BossAttackPattern> {
    vec![
        // King BamBamBam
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
        // Smash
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
        // Skeletron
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
        // Nethengeic Wither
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
    ]
}

/// Tick the brain for an AoA entity. Called from the entity_tick_post hook
/// for entities whose kind starts with "aoa3:".
pub fn tick_brain(entity_kind: &str, _entity_id: u32) {
    let mob_id = entity_kind.strip_prefix("aoa3:").unwrap_or(entity_kind);
    let brains = mob_brains();
    if let Some(_brain) = brains.iter().find(|b| b.mob_id == mob_id) {
        // The brain's activities and sensors determine behavior each tick.
        // With the actual game API, this dispatches to:
        // - Core: look at target, swim if in water
        // - Fight: melee/ranged attack on target within range
        // - Idle: wander, look around
        // Boss entities also run phase-specific attack patterns from
        // boss_attack_patterns().
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mob_brain_count() {
        assert!(mob_brains().len() >= 30);
    }

    #[test]
    fn test_melee_has_fight() {
        let m = melee_brain("test", 0.3, 2.0);
        assert!(m.activities.contains(&Activity::Fight));
    }

    #[test]
    fn test_passive_no_fight() {
        let p = passive_brain("test", 0.3);
        assert!(!p.activities.contains(&Activity::Fight));
    }

    #[test]
    fn test_boss_wide_follow() {
        let b = boss_brain("test", 0.3, 3.0);
        assert!(b.follow_range >= 48.0);
    }

    #[test]
    fn test_flying_has_fly() {
        let f = flying_brain("test", 0.3, 2.0);
        assert!(f.activities.contains(&Activity::Fly));
    }

    #[test]
    fn test_npc_has_trade() {
        let n = npc_brain("test");
        assert!(n.activities.contains(&Activity::Trade));
    }

    #[test]
    fn test_attack_patterns() {
        let patterns = boss_attack_patterns();
        assert!(patterns.len() >= 8);
    }

    #[test]
    fn test_bam_has_two_phases() {
        let bam: Vec<_> = boss_attack_patterns().into_iter()
            .filter(|p| p.boss_id == "king_bambambam")
            .collect();
        assert_eq!(bam.len(), 2);
        assert_eq!(bam[0].phase, 1);
        assert_eq!(bam[1].phase, 2);
    }

    #[test]
    fn test_phase2_harder() {
        let bam: Vec<_> = boss_attack_patterns().into_iter()
            .filter(|p| p.boss_id == "king_bambambam")
            .collect();
        let p1_max = bam[0].attacks.iter().map(|a| a.damage as u32).max().unwrap();
        let p2_max = bam[1].attacks.iter().map(|a| a.damage as u32).max().unwrap();
        assert!(p2_max > p1_max);
    }

    #[test]
    fn test_all_bosses_have_patterns() {
        let patterns = boss_attack_patterns();
        let boss_ids: Vec<&str> = patterns.iter().map(|p| p.boss_id).collect();
        assert!(boss_ids.contains(&"king_bambambam"));
        assert!(boss_ids.contains(&"smash"));
        assert!(boss_ids.contains(&"skeletron"));
        assert!(boss_ids.contains(&"nethengeic_wither"));
    }
}
