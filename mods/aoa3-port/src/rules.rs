//! Pure gameplay rules: no game types, no host, testable in milliseconds.

/// Maximum skill level before prestige.
pub const MAX_LEVEL: u32 = 1000;
/// Maximum prestige cycles.
pub const MAX_PRESTIGE: u32 = 10;
/// XP multiplier per prestige cycle.
pub const PRESTIGE_XP_MULTIPLIER: f64 = 3.0;
/// Maximum XP that can be stored in a single level.
pub const MAX_XP: f64 = 544_132_359.0;

/// Energy resource defaults.
pub const ENERGY_MAX: f64 = 100.0;
pub const ENERGY_REGEN_PER_TICK: f64 = 0.3;
pub const ENERGY_HIT_DELAY_TICKS: u32 = 60; // assumed: 3 seconds
pub const ENERGY_EMPTY_DELAY_TICKS: u32 = 100; // assumed: 5 seconds

/// Rage resource defaults.
pub const RAGE_MAX: f64 = 100.0;
pub const RAGE_DRAIN_PER_TICK: f64 = 0.01;

/// Spirit resource defaults.
pub const SPIRIT_MAX: f64 = 200.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SkillKind {
    Augury,
    Butchery,
    Creation,
    Expedition,
    Extraction,
    Foraging,
    Hauling,
    Hunter,
    Infusion,
    Innervation,
}

impl SkillKind {
    pub const ALL: [SkillKind; 10] = [
        Self::Augury,
        Self::Butchery,
        Self::Creation,
        Self::Expedition,
        Self::Extraction,
        Self::Foraging,
        Self::Hauling,
        Self::Hunter,
        Self::Infusion,
        Self::Innervation,
    ];

    pub fn id(&self) -> &'static str {
        match self {
            Self::Augury => "augury",
            Self::Butchery => "butchery",
            Self::Creation => "creation",
            Self::Expedition => "expedition",
            Self::Extraction => "extraction",
            Self::Foraging => "foraging",
            Self::Hauling => "hauling",
            Self::Hunter => "hunter",
            Self::Infusion => "infusion",
            Self::Innervation => "innervation",
        }
    }
}

/// XP required to reach a given level (1-indexed).
/// Formula: assumed polynomial growth. Each level needs more XP than the last.
/// Level 1 = 0 XP, Level 2 = 50 XP, scaling up.
pub fn xp_for_level(level: u32) -> f64 {
    if level <= 1 {
        return 0.0;
    }
    let l = (level - 1) as f64;
    // assumed: quadratic-ish growth capped at MAX_XP
    let raw = 50.0 * l * l;
    raw.min(MAX_XP)
}

/// Total XP from level 1 to reach a target level.
pub fn total_xp_to_level(level: u32) -> f64 {
    (1..level).map(|l| xp_for_level(l + 1) - xp_for_level(l)).sum::<f64>().max(0.0)
}

/// Apply prestige XP multiplier.
pub fn prestige_multiplier(cycle: u32) -> f64 {
    PRESTIGE_XP_MULTIPLIER.powi(cycle.min(MAX_PRESTIGE) as i32)
}

/// XP needed for a given level accounting for prestige cycle.
pub fn effective_xp_for_level(level: u32, prestige_cycle: u32) -> f64 {
    xp_for_level(level) * prestige_multiplier(prestige_cycle)
}

/// Can the player prestige (level == MAX_LEVEL)?
pub fn can_prestige(level: u32, prestige_cycle: u32) -> bool {
    level >= MAX_LEVEL && prestige_cycle < MAX_PRESTIGE
}

/// After prestige: reset level to 1, increment cycle.
pub fn prestige(level: u32, cycle: u32) -> Option<(u32, u32)> {
    if can_prestige(level, cycle) {
        Some((1, cycle + 1))
    } else {
        None
    }
}

#[derive(Debug, Clone)]
pub struct SkillState {
    pub kind: SkillKind,
    pub level: u32,
    pub xp: f64,
    pub prestige_cycle: u32,
    pub xp_modifier: f64,
}

impl SkillState {
    pub fn new(kind: SkillKind) -> Self {
        Self {
            kind,
            level: 1,
            xp: 0.0,
            prestige_cycle: 0,
            xp_modifier: 1.0,
        }
    }

    /// Add XP, applying modifiers and prestige multiplier. Returns levels gained.
    pub fn add_xp(&mut self, raw_xp: f64) -> u32 {
        let effective = raw_xp * self.xp_modifier;
        self.xp += effective;
        let mut levels_gained = 0;
        while self.level < MAX_LEVEL {
            let needed = effective_xp_for_level(self.level + 1, self.prestige_cycle);
            if self.xp >= needed {
                self.xp -= needed;
                self.level += 1;
                levels_gained += 1;
            } else {
                break;
            }
        }
        self.xp = self.xp.min(MAX_XP);
        levels_gained
    }

    pub fn try_prestige(&mut self) -> bool {
        if let Some((new_level, new_cycle)) = prestige(self.level, self.prestige_cycle) {
            self.level = new_level;
            self.prestige_cycle = new_cycle;
            self.xp = 0.0;
            true
        } else {
            false
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResourceKind {
    Energy,
    Rage,
    Spirit,
}

#[derive(Debug, Clone)]
pub struct ResourceState {
    pub kind: ResourceKind,
    pub current: f64,
    pub max: f64,
    pub regen_delay_ticks: u32,
}

impl ResourceState {
    pub fn energy() -> Self {
        Self {
            kind: ResourceKind::Energy,
            current: ENERGY_MAX,
            max: ENERGY_MAX,
            regen_delay_ticks: 0,
        }
    }

    pub fn rage() -> Self {
        Self {
            kind: ResourceKind::Rage,
            current: 0.0,
            max: RAGE_MAX,
            regen_delay_ticks: 0,
        }
    }

    pub fn spirit() -> Self {
        Self {
            kind: ResourceKind::Spirit,
            current: SPIRIT_MAX,
            max: SPIRIT_MAX,
            regen_delay_ticks: 0,
        }
    }

    /// Tick the resource. Called every server tick for the player.
    pub fn tick(&mut self, player_health: f64, player_max_health: f64) {
        match self.kind {
            ResourceKind::Energy => {
                if self.regen_delay_ticks > 0 {
                    self.regen_delay_ticks -= 1;
                } else {
                    self.current = (self.current + ENERGY_REGEN_PER_TICK).min(self.max);
                }
            }
            ResourceKind::Rage => {
                self.current = (self.current - RAGE_DRAIN_PER_TICK).max(0.0);
            }
            ResourceKind::Spirit => {
                // assumed: regen proportional to health ratio
                let health_ratio = if player_max_health > 0.0 {
                    player_health / player_max_health
                } else {
                    0.0
                };
                let regen = 0.1 * health_ratio; // assumed: base regen rate
                self.current = (self.current + regen).min(self.max);
            }
        }
    }

    /// Consume some amount. Returns true if enough was available.
    pub fn consume(&mut self, amount: f64) -> bool {
        if self.current >= amount {
            self.current -= amount;
            if self.kind == ResourceKind::Energy && self.current <= 0.0 {
                self.regen_delay_ticks = ENERGY_EMPTY_DELAY_TICKS;
            }
            true
        } else {
            false
        }
    }

    /// Add to the resource (e.g. Rage gained from damage).
    pub fn add(&mut self, amount: f64) {
        self.current = (self.current + amount).min(self.max);
    }

    /// Delay energy regen (called when player takes damage).
    pub fn on_player_hit(&mut self) {
        if self.kind == ResourceKind::Energy {
            self.regen_delay_ticks = ENERGY_HIT_DELAY_TICKS;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_skill_new_starts_at_level_1() {
        let skill = SkillState::new(SkillKind::Augury);
        assert_eq!(skill.level, 1);
        assert_eq!(skill.xp, 0.0);
        assert_eq!(skill.prestige_cycle, 0);
    }

    #[test]
    fn test_skill_add_xp_levels_up() {
        let mut skill = SkillState::new(SkillKind::Hunter);
        let needed = effective_xp_for_level(2, 0);
        let gained = skill.add_xp(needed + 1.0);
        assert!(gained >= 1);
        assert!(skill.level >= 2);
    }

    #[test]
    fn test_skill_cannot_exceed_max_level() {
        let mut skill = SkillState::new(SkillKind::Butchery);
        skill.level = MAX_LEVEL;
        let gained = skill.add_xp(1_000_000.0);
        assert_eq!(gained, 0);
        assert_eq!(skill.level, MAX_LEVEL);
    }

    #[test]
    fn test_prestige_resets_level() {
        let mut skill = SkillState::new(SkillKind::Creation);
        skill.level = MAX_LEVEL;
        assert!(skill.try_prestige());
        assert_eq!(skill.level, 1);
        assert_eq!(skill.prestige_cycle, 1);
        assert_eq!(skill.xp, 0.0);
    }

    #[test]
    fn test_prestige_max_cycles() {
        let mut skill = SkillState::new(SkillKind::Expedition);
        skill.level = MAX_LEVEL;
        skill.prestige_cycle = MAX_PRESTIGE;
        assert!(!skill.try_prestige());
    }

    #[test]
    fn test_prestige_multiplier_increases() {
        assert_eq!(prestige_multiplier(0), 1.0);
        assert_eq!(prestige_multiplier(1), 3.0);
        assert_eq!(prestige_multiplier(2), 9.0);
    }

    #[test]
    fn test_energy_regen() {
        let mut energy = ResourceState::energy();
        energy.current = 50.0;
        energy.tick(20.0, 20.0);
        assert!((energy.current - 50.3).abs() < 0.001);
    }

    #[test]
    fn test_energy_regen_delayed_on_hit() {
        let mut energy = ResourceState::energy();
        energy.current = 50.0;
        energy.on_player_hit();
        assert_eq!(energy.regen_delay_ticks, ENERGY_HIT_DELAY_TICKS);
        energy.tick(20.0, 20.0);
        assert_eq!(energy.current, 50.0); // no regen during delay
        assert_eq!(energy.regen_delay_ticks, ENERGY_HIT_DELAY_TICKS - 1);
    }

    #[test]
    fn test_energy_consume() {
        let mut energy = ResourceState::energy();
        assert!(energy.consume(30.0));
        assert!((energy.current - 70.0).abs() < 0.001);
        assert!(!energy.consume(80.0)); // not enough
    }

    #[test]
    fn test_rage_drains_passively() {
        let mut rage = ResourceState::rage();
        rage.current = 50.0;
        rage.tick(20.0, 20.0);
        assert!((rage.current - 49.99).abs() < 0.001);
    }

    #[test]
    fn test_rage_gained_from_damage() {
        let mut rage = ResourceState::rage();
        rage.add(5.0);
        assert_eq!(rage.current, 5.0);
    }

    #[test]
    fn test_spirit_regen_scales_with_health() {
        let mut spirit = ResourceState::spirit();
        spirit.current = 100.0;
        spirit.tick(20.0, 20.0); // full health
        let full_regen = spirit.current - 100.0;

        let mut spirit2 = ResourceState::spirit();
        spirit2.current = 100.0;
        spirit2.tick(10.0, 20.0); // half health
        let half_regen = spirit2.current - 100.0;

        assert!(full_regen > half_regen);
    }

    #[test]
    fn test_resource_clamped_to_max() {
        let mut energy = ResourceState::energy();
        energy.add(200.0);
        assert_eq!(energy.current, ENERGY_MAX);
    }

    #[test]
    fn test_all_skills_have_unique_ids() {
        let ids: Vec<&str> = SkillKind::ALL.iter().map(|s| s.id()).collect();
        for (i, a) in ids.iter().enumerate() {
            for b in ids.iter().skip(i + 1) {
                assert_ne!(a, b);
            }
        }
    }
}
