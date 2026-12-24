//! Boss mechanics: phase transitions, arena management, and boss-specific behaviors.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BossId {
    KingBamBamBam,
    EliteKingBamBamBam,
    Smash,
    EliteSmash,
    Skeletron,
    EliteSkeletron,
    NethengeicWither,
    EliteNethengeicWither,
    Tyrosaur,
    EliteTyrosaur,
    KingCharger,
    Cyclops,
    StoneGiant,
    SandGiant,
    IceGiant,
    LeafyGiant,
    WoodGiant,
    EmperorBeast,
    NethengeicBeast,
    Horndron,
    Hydrone,
    SkeletalAbomination,
}

#[derive(Debug, Clone)]
pub struct BossStats {
    pub id: BossId,
    pub name: &'static str,
    pub base_health: f64,
    pub phases: u32,
    pub dimension: Option<DimensionId>,
    pub arena_required: bool,
    pub multiplayer_scaling: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BossPhase {
    Phase1,
    Phase2,
    Phase3,
    Enraged,
}

#[derive(Debug, Clone)]
pub struct BossState {
    pub id: BossId,
    pub max_health: f64,
    pub current_health: f64,
    pub phase: BossPhase,
    pub phase_count: u32,
    pub invulnerable_ticks: u32,
    pub arena_active: bool,
}

impl BossState {
    pub fn new(stats: &BossStats, player_count: u32) -> Self {
        let health = if stats.multiplayer_scaling && player_count > 1 {
            stats.base_health * multiplayer_health_bonus(player_count)
        } else {
            stats.base_health
        };
        Self {
            id: stats.id,
            max_health: health,
            current_health: health,
            phase: BossPhase::Phase1,
            phase_count: stats.phases,
            invulnerable_ticks: 0,
            arena_active: stats.arena_required,
        }
    }

    pub fn health_fraction(&self) -> f64 {
        (self.current_health / self.max_health).clamp(0.0, 1.0)
    }

    pub fn take_damage(&mut self, amount: f64) -> BossDamageResult {
        if self.invulnerable_ticks > 0 {
            return BossDamageResult::Invulnerable;
        }

        self.current_health = (self.current_health - amount).max(0.0);

        if self.current_health <= 0.0 {
            return BossDamageResult::Killed;
        }

        let new_phase = self.compute_phase();
        if new_phase != self.phase {
            let old = self.phase;
            self.phase = new_phase;
            self.invulnerable_ticks = phase_transition_invuln_ticks();
            return BossDamageResult::PhaseTransition { from: old, to: new_phase };
        }

        BossDamageResult::Damaged
    }

    pub fn tick(&mut self) {
        if self.invulnerable_ticks > 0 {
            self.invulnerable_ticks -= 1;
        }
    }

    fn compute_phase(&self) -> BossPhase {
        let frac = self.health_fraction();
        match self.phase_count {
            1 => BossPhase::Phase1,
            2 => {
                if frac <= 0.5 { BossPhase::Phase2 } else { BossPhase::Phase1 }
            }
            3 => {
                if frac <= 0.25 {
                    BossPhase::Phase3
                } else if frac <= 0.5 {
                    BossPhase::Phase2
                } else {
                    BossPhase::Phase1
                }
            }
            _ => {
                if frac <= 0.1 {
                    BossPhase::Enraged
                } else if frac <= 0.33 {
                    BossPhase::Phase3
                } else if frac <= 0.66 {
                    BossPhase::Phase2
                } else {
                    BossPhase::Phase1
                }
            }
        }
    }

    pub fn is_dead(&self) -> bool {
        self.current_health <= 0.0
    }

    pub fn is_invulnerable(&self) -> bool {
        self.invulnerable_ticks > 0
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BossDamageResult {
    Damaged,
    Invulnerable,
    Killed,
    PhaseTransition { from: BossPhase, to: BossPhase },
}

pub fn multiplayer_health_bonus(player_count: u32) -> f64 {
    1.0 + (player_count.saturating_sub(1) as f64) * 0.25
}

pub fn phase_transition_invuln_ticks() -> u32 {
    40
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DimensionId {
    Abyss,
    Barathos,
    Candyland,
    Celeve,
    Creeponia,
    Crystevia,
    Deeplands,
    Dustopia,
    Gardencia,
    Greckon,
    Haven,
    Iromine,
    Lborean,
    Lelyetia,
    Lunalus,
    Mysterium,
    Nowhere,
    Precasia,
    Runandor,
    Shyrelands,
    VoxPonds,
}

impl DimensionId {
    pub fn all() -> &'static [DimensionId] {
        &[
            Self::Abyss, Self::Barathos, Self::Candyland, Self::Celeve,
            Self::Creeponia, Self::Crystevia, Self::Deeplands, Self::Dustopia,
            Self::Gardencia, Self::Greckon, Self::Haven, Self::Iromine,
            Self::Lborean, Self::Lelyetia, Self::Lunalus, Self::Mysterium,
            Self::Nowhere, Self::Precasia, Self::Runandor, Self::Shyrelands,
            Self::VoxPonds,
        ]
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::Abyss => "Abyss",
            Self::Barathos => "Barathos",
            Self::Candyland => "Candyland",
            Self::Celeve => "Celeve",
            Self::Creeponia => "Creeponia",
            Self::Crystevia => "Crystevia",
            Self::Deeplands => "Deeplands",
            Self::Dustopia => "Dustopia",
            Self::Gardencia => "Gardencia",
            Self::Greckon => "Greckon",
            Self::Haven => "Haven",
            Self::Iromine => "Iromine",
            Self::Lborean => "L'Borean",
            Self::Lelyetia => "Lelyetia",
            Self::Lunalus => "Lunalus",
            Self::Mysterium => "Mysterium",
            Self::Nowhere => "Nowhere",
            Self::Precasia => "Precasia",
            Self::Runandor => "Runandor",
            Self::Shyrelands => "Shyrelands",
            Self::VoxPonds => "Vox Ponds",
        }
    }

    pub fn registry_id(&self) -> &'static str {
        match self {
            Self::Abyss => "aoa3:abyss",
            Self::Barathos => "aoa3:barathos",
            Self::Candyland => "aoa3:candyland",
            Self::Celeve => "aoa3:celeve",
            Self::Creeponia => "aoa3:creeponia",
            Self::Crystevia => "aoa3:crystevia",
            Self::Deeplands => "aoa3:deeplands",
            Self::Dustopia => "aoa3:dustopia",
            Self::Gardencia => "aoa3:gardencia",
            Self::Greckon => "aoa3:greckon",
            Self::Haven => "aoa3:haven",
            Self::Iromine => "aoa3:iromine",
            Self::Lborean => "aoa3:lborean",
            Self::Lelyetia => "aoa3:lelyetia",
            Self::Lunalus => "aoa3:lunalus",
            Self::Mysterium => "aoa3:mysterium",
            Self::Nowhere => "aoa3:nowhere",
            Self::Precasia => "aoa3:precasia",
            Self::Runandor => "aoa3:runandor",
            Self::Shyrelands => "aoa3:shyrelands",
            Self::VoxPonds => "aoa3:vox_ponds",
        }
    }
}

pub fn boss_registry() -> Vec<BossStats> {
    vec![
        BossStats { id: BossId::KingBamBamBam, name: "King BamBamBam", base_health: 300.0, phases: 2, dimension: Some(DimensionId::Nowhere), arena_required: true, multiplayer_scaling: true },
        BossStats { id: BossId::EliteKingBamBamBam, name: "Elite King BamBamBam", base_health: 600.0, phases: 3, dimension: Some(DimensionId::Nowhere), arena_required: true, multiplayer_scaling: true },
        BossStats { id: BossId::Smash, name: "Smash", base_health: 250.0, phases: 2, dimension: Some(DimensionId::Nowhere), arena_required: true, multiplayer_scaling: true },
        BossStats { id: BossId::EliteSmash, name: "Elite Smash", base_health: 500.0, phases: 3, dimension: Some(DimensionId::Nowhere), arena_required: true, multiplayer_scaling: true },
        BossStats { id: BossId::Skeletron, name: "Skeletron", base_health: 200.0, phases: 2, dimension: Some(DimensionId::Nowhere), arena_required: true, multiplayer_scaling: true },
        BossStats { id: BossId::EliteSkeletron, name: "Elite Skeletron", base_health: 400.0, phases: 3, dimension: Some(DimensionId::Nowhere), arena_required: true, multiplayer_scaling: true },
        BossStats { id: BossId::NethengeicWither, name: "Nethengeic Wither", base_health: 300.0, phases: 2, dimension: Some(DimensionId::Nowhere), arena_required: true, multiplayer_scaling: true },
        BossStats { id: BossId::EliteNethengeicWither, name: "Elite Nethengeic Wither", base_health: 600.0, phases: 3, dimension: Some(DimensionId::Nowhere), arena_required: true, multiplayer_scaling: true },
        BossStats { id: BossId::Tyrosaur, name: "Tyrosaur", base_health: 400.0, phases: 2, dimension: Some(DimensionId::Nowhere), arena_required: true, multiplayer_scaling: true },
        BossStats { id: BossId::EliteTyrosaur, name: "Elite Tyrosaur", base_health: 800.0, phases: 3, dimension: Some(DimensionId::Nowhere), arena_required: true, multiplayer_scaling: true },
        BossStats { id: BossId::KingCharger, name: "King Charger", base_health: 350.0, phases: 2, dimension: Some(DimensionId::Nowhere), arena_required: true, multiplayer_scaling: true },
        BossStats { id: BossId::Cyclops, name: "Cyclops", base_health: 180.0, phases: 1, dimension: Some(DimensionId::Nowhere), arena_required: true, multiplayer_scaling: true },
        BossStats { id: BossId::StoneGiant, name: "Stone Giant", base_health: 500.0, phases: 2, dimension: None, arena_required: false, multiplayer_scaling: true },
        BossStats { id: BossId::SandGiant, name: "Sand Giant", base_health: 450.0, phases: 2, dimension: Some(DimensionId::Barathos), arena_required: false, multiplayer_scaling: true },
        BossStats { id: BossId::IceGiant, name: "Ice Giant", base_health: 400.0, phases: 2, dimension: None, arena_required: false, multiplayer_scaling: true },
        BossStats { id: BossId::LeafyGiant, name: "Leafy Giant", base_health: 350.0, phases: 2, dimension: None, arena_required: false, multiplayer_scaling: true },
        BossStats { id: BossId::WoodGiant, name: "Wood Giant", base_health: 300.0, phases: 2, dimension: None, arena_required: false, multiplayer_scaling: true },
        BossStats { id: BossId::EmperorBeast, name: "Emperor Beast", base_health: 700.0, phases: 3, dimension: Some(DimensionId::Precasia), arena_required: false, multiplayer_scaling: true },
        BossStats { id: BossId::NethengeicBeast, name: "Nethengeic Beast", base_health: 500.0, phases: 2, dimension: None, arena_required: false, multiplayer_scaling: true },
        BossStats { id: BossId::Horndron, name: "Horndron", base_health: 250.0, phases: 2, dimension: Some(DimensionId::Haven), arena_required: false, multiplayer_scaling: true },
        BossStats { id: BossId::Hydrone, name: "Hydrone", base_health: 300.0, phases: 2, dimension: Some(DimensionId::Lborean), arena_required: false, multiplayer_scaling: true },
        BossStats { id: BossId::SkeletalAbomination, name: "Skeletal Abomination", base_health: 350.0, phases: 2, dimension: Some(DimensionId::Precasia), arena_required: false, multiplayer_scaling: true },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_boss_count() {
        assert_eq!(boss_registry().len(), 22);
    }

    #[test]
    fn test_no_duplicate_boss_ids() {
        let bosses = boss_registry();
        let mut names: Vec<&str> = bosses.iter().map(|b| b.name).collect();
        let n = names.len();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), n);
    }

    #[test]
    fn test_boss_spawn_solo() {
        let stats = &boss_registry()[0];
        let state = BossState::new(stats, 1);
        assert!((state.max_health - 300.0).abs() < 0.01);
        assert_eq!(state.phase, BossPhase::Phase1);
    }

    #[test]
    fn test_multiplayer_scaling() {
        let stats = &boss_registry()[0];
        let solo = BossState::new(stats, 1);
        let duo = BossState::new(stats, 2);
        assert!(duo.max_health > solo.max_health);
        assert!((duo.max_health - 375.0).abs() < 0.01);
    }

    #[test]
    fn test_four_player_scaling() {
        assert!((multiplayer_health_bonus(4) - 1.75).abs() < 0.001);
    }

    #[test]
    fn test_phase_transition() {
        let stats = &boss_registry()[0]; // King BamBamBam, 300 HP, 2 phases
        let mut state = BossState::new(stats, 1);
        let r = state.take_damage(160.0);
        match r {
            BossDamageResult::PhaseTransition { from: BossPhase::Phase1, to: BossPhase::Phase2 } => {}
            other => panic!("expected phase transition, got {:?}", other),
        }
        assert!(state.is_invulnerable());
        assert_eq!(state.invulnerable_ticks, 40);
    }

    #[test]
    fn test_invulnerable_blocks_damage() {
        let stats = &boss_registry()[0];
        let mut state = BossState::new(stats, 1);
        state.take_damage(160.0); // triggers phase 2
        let r = state.take_damage(50.0);
        assert_eq!(r, BossDamageResult::Invulnerable);
    }

    #[test]
    fn test_invuln_ticks_down() {
        let stats = &boss_registry()[0];
        let mut state = BossState::new(stats, 1);
        state.take_damage(160.0);
        for _ in 0..40 { state.tick(); }
        assert!(!state.is_invulnerable());
    }

    #[test]
    fn test_boss_kill() {
        let stats = &boss_registry()[0];
        let mut state = BossState::new(stats, 1);
        let r = state.take_damage(300.0);
        assert_eq!(r, BossDamageResult::Killed);
        assert!(state.is_dead());
    }

    #[test]
    fn test_dimension_count() {
        assert_eq!(DimensionId::all().len(), 21);
    }

    #[test]
    fn test_no_duplicate_dimension_ids() {
        let dims = DimensionId::all();
        let mut ids: Vec<&str> = dims.iter().map(|d| d.registry_id()).collect();
        let n = ids.len();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), n);
    }

    #[test]
    fn test_nowhere_boss_arena() {
        let nowhere_bosses: Vec<_> = boss_registry().into_iter()
            .filter(|b| b.dimension == Some(DimensionId::Nowhere))
            .collect();
        assert!(nowhere_bosses.len() >= 10);
        assert!(nowhere_bosses.iter().all(|b| b.arena_required));
    }

    #[test]
    fn test_elite_harder() {
        let reg = boss_registry();
        let king = reg.iter().find(|b| b.id == BossId::KingBamBamBam).unwrap();
        let elite = reg.iter().find(|b| b.id == BossId::EliteKingBamBamBam).unwrap();
        assert!(elite.base_health > king.base_health);
        assert!(elite.phases > king.phases);
    }

    #[test]
    fn test_three_phase_boss() {
        let stats = BossStats {
            id: BossId::EliteSmash,
            name: "Elite Smash",
            base_health: 500.0,
            phases: 3,
            dimension: Some(DimensionId::Nowhere),
            arena_required: true,
            multiplayer_scaling: true,
        };
        let mut state = BossState::new(&stats, 1);
        state.take_damage(260.0); // below 50%
        assert_eq!(state.phase, BossPhase::Phase2);
        for _ in 0..50 { state.tick(); }
        state.take_damage(130.0); // below 25%
        assert_eq!(state.phase, BossPhase::Phase3);
    }
}
