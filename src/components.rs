//! Shared components, events, resources and small helpers.

use bevy::prelude::*;

#[derive(States, Default, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GameState {
    #[default]
    Loading,
    Playing,
    GameOver,
}

/// Per-frame gameplay ordering. Configured as a chain in `main`.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GameSet {
    Input,
    Ai,
    Movement,
    Combat,
    Resolve,
    Post,
}

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Team {
    Drifters,
    Syndicate,
    Neutral,
}

impl Team {
    pub fn opponent(self) -> Team {
        match self {
            Team::Drifters => Team::Syndicate,
            Team::Syndicate => Team::Drifters,
            Team::Neutral => Team::Neutral,
        }
    }
    pub fn idx(self) -> usize {
        match self {
            Team::Drifters => 0,
            Team::Syndicate => 1,
            Team::Neutral => 2,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Team::Drifters => "Drifters",
            Team::Syndicate => "Syndicate",
            Team::Neutral => "Outlaws",
        }
    }
    /// Prefix used for material lookups.
    pub fn key(self) -> &'static str {
        match self {
            Team::Drifters => "drifter",
            Team::Syndicate => "syndicate",
            Team::Neutral => "outlaw",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Lane {
    Top,
    Mid,
    Bot,
}

impl Lane {
    pub const ALL: [Lane; 3] = [Lane::Top, Lane::Mid, Lane::Bot];
    pub fn name(self) -> &'static str {
        match self {
            Lane::Top => "Ion Run",
            Lane::Mid => "Neon Strip",
            Lane::Bot => "Rust Belt",
        }
    }
}

/// Everything spawned for a match; despawned on restart.
#[derive(Component)]
pub struct MatchEntity;

/// Alive and targetable. Heroes lose this while waiting to respawn.
#[derive(Component)]
pub struct Unit;

#[derive(Component, Clone, Copy, Debug)]
pub struct Health {
    pub current: f32,
    pub max: f32,
}

impl Health {
    pub fn new(max: f32) -> Self {
        Self { current: max, max }
    }
    pub fn frac(&self) -> f32 {
        (self.current / self.max).clamp(0.0, 1.0)
    }
}

#[derive(Component)]
pub struct Regen(pub f32);

/// Body radius, used for reach, clicks and skillshot hits.
#[derive(Component)]
pub struct Radius(pub f32);

/// Height of the health bar above the entity's origin.
#[derive(Component)]
pub struct BarHeight(pub f32);

#[derive(Component, Clone)]
pub struct Attacker {
    pub damage: f32,
    pub range: f32,
    pub cooldown: f32,
    pub timer: f32,
    pub ranged: bool,
}

#[derive(Component, Default)]
pub struct AttackTarget(pub Option<Entity>);

/// Units with this pick their own targets automatically (drones, relays).
#[derive(Component)]
pub struct AcquireRange(pub f32);

#[derive(Component)]
pub struct MoveSpeed(pub f32);

#[derive(Component, Default)]
pub struct MoveGoal(pub Option<Vec3>);

#[derive(Component, Clone, Copy, Debug)]
pub struct Bounty {
    pub gold: f32,
    pub xp: f32,
}

#[derive(Component)]
pub struct LastHitter {
    pub entity: Option<Entity>,
    pub team: Team,
}

#[derive(Component)]
pub struct Invulnerable;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StructureKind {
    Relay,
    Depot,
    Mothership,
}

#[derive(Component)]
pub struct Structure {
    pub kind: StructureKind,
    pub lane: Option<Lane>,
    pub tier: u8,
}

#[derive(Component)]
pub struct Hero {
    pub name: &'static str,
    pub level: u32,
    pub xp: f32,
    pub respawn: Option<f32>,
    pub kills: u32,
    pub deaths: u32,
}

impl Hero {
    pub fn new(name: &'static str) -> Self {
        Self { name, level: 1, xp: 0.0, respawn: None, kills: 0, deaths: 0 }
    }
    pub fn xp_to_next(&self) -> f32 {
        100.0 + 60.0 * self.level as f32
    }
}

#[derive(Component)]
pub struct Player;

#[derive(Component)]
pub struct Bot;

/// Outgoing damage multiplier (Surge, buffs).
#[derive(Component)]
pub struct DamageMult(pub f32);

/// Energy meter. Filled by hits and by charging; spent on Surge.
#[derive(Component)]
pub struct Flux {
    pub current: f32,
    pub max: f32,
}

impl Flux {
    pub fn add(&mut self, v: f32) {
        self.current = (self.current + v).min(self.max);
    }
    pub fn full(&self) -> bool {
        self.current >= self.max
    }
}

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum NeutralReward {
    Heat,
    Overdrive,
    WarlordMark,
}

#[derive(Event, Clone)]
pub struct DamageEvent {
    pub target: Entity,
    pub amount: f32,
    pub source: Option<Entity>,
    pub team: Team,
}

#[derive(Event, Clone)]
pub struct DeathEvent {
    pub entity: Entity,
    pub name: String,
    pub team: Team,
    pub pos: Vec3,
    pub killer: Option<Entity>,
    pub killer_team: Option<Team>,
    pub bounty: Option<Bounty>,
    pub hero: bool,
    pub structure: Option<(StructureKind, Option<Lane>)>,
    pub reward: Option<NeutralReward>,
}

/// A line for the on-screen feed.
#[derive(Event, Clone)]
pub struct Announce(pub String, pub Color);

#[derive(Resource, Default)]
pub struct MatchStats {
    pub time: f32,
    /// Hero kills by team index.
    pub kills: [u32; 2],
    pub winner: Option<Team>,
}

#[derive(Resource, Default)]
pub struct TeamBuffs {
    pub overdrive: [f32; 2],
    pub warlord: [f32; 2],
}

impl TeamBuffs {
    pub fn overdrive(&self, t: Team) -> bool {
        t.idx() < 2 && self.overdrive[t.idx()] > 0.0
    }
    pub fn warlord(&self, t: Team) -> bool {
        t.idx() < 2 && self.warlord[t.idx()] > 0.0
    }
}

/// Destroyed depots waiting to rebuild: (seconds left, team, lane, position).
#[derive(Resource, Default)]
pub struct DepotRespawns(pub Vec<(f32, Team, Lane, Vec3)>);

/// Distance on the ground plane.
pub fn flat_dist(a: Vec3, b: Vec3) -> f32 {
    Vec2::new(a.x - b.x, a.z - b.z).length()
}

pub fn flat_dir(from: Vec3, to: Vec3) -> Option<Vec3> {
    let d = Vec3::new(to.x - from.x, 0.0, to.z - from.z);
    let len = d.length();
    (len > 0.001).then(|| d / len)
}
