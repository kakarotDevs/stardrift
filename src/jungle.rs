//! The Scrapyard: outlaw camps, the Bounty Board, and the two river bosses.

use crate::{components::*, map::GameAssets, theme::*};
use bevy::prelude::*;
use rand::Rng;
use std::collections::HashMap;
use std::f32::consts::FRAC_PI_2;

pub struct JunglePlugin;

impl Plugin for JunglePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<BountyBoard>()
            .add_systems(
                Update,
                ((jungle_aggro, jungle_ai).chain().in_set(GameSet::Ai), (camp_respawn, bounty_board).in_set(GameSet::Post)),
            )
            .add_systems(Update, draw_camp_markers.run_if(not(in_state(GameState::Loading))));
    }
}

const LEASH: f32 = 18.0;
pub const BOUNTY_INTERVAL: f32 = 75.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CampKind {
    ScrapRats,
    BigOx,
    Leviathan,
    Warlord,
}

impl CampKind {
    pub fn name(self) -> &'static str {
        match self {
            CampKind::ScrapRats => "Scrap Rat Gang",
            CampKind::BigOx => "Big Ox",
            CampKind::Leviathan => "Void Leviathan",
            CampKind::Warlord => "Iron Warlord",
        }
    }
    fn respawn_secs(self) -> f32 {
        match self {
            CampKind::ScrapRats => 45.0,
            CampKind::BigOx => 60.0,
            CampKind::Leviathan | CampKind::Warlord => 150.0,
        }
    }
    fn first_spawn(self) -> f32 {
        match self {
            CampKind::ScrapRats | CampKind::BigOx => 1.0,
            CampKind::Leviathan => 90.0,
            CampKind::Warlord => 150.0,
        }
    }
    fn is_boss(self) -> bool {
        matches!(self, CampKind::Leviathan | CampKind::Warlord)
    }
}

#[derive(Component)]
pub struct Camp {
    pub kind: CampKind,
    pub home: Vec3,
    pub respawn: Option<f32>,
    pub most_wanted: bool,
}

#[derive(Component)]
pub struct JungleMob {
    pub camp: Entity,
    pub home: Vec3,
    pub resetting: bool,
}

#[derive(Resource)]
pub struct BountyBoard {
    pub timer: f32,
}

impl Default for BountyBoard {
    fn default() -> Self {
        Self { timer: 50.0 }
    }
}

/// Camp positions. Defined for one quadrant and mirrored to the other three.
pub fn camp_layout() -> Vec<(CampKind, Vec3)> {
    let quadrant = [(CampKind::ScrapRats, -55.0, 15.0), (CampKind::BigOx, -35.0, -5.0)];
    let mut out = Vec::new();
    for (kind, x, z) in quadrant {
        // Drifter top-side, Drifter bot-side, and their point mirrors.
        for (px, pz) in [(x, z), (-z, -x), (-x, -z), (z, x)] {
            out.push((kind, Vec3::new(px, 0.0, pz)));
        }
    }
    out.push((CampKind::Leviathan, Vec3::new(-42.0, 0.0, -42.0)));
    out.push((CampKind::Warlord, Vec3::new(42.0, 0.0, 42.0)));
    out
}

pub fn spawn_camps(commands: &mut Commands) {
    for (kind, home) in camp_layout() {
        commands.spawn((
            MatchEntity,
            Camp { kind, home, respawn: Some(kind.first_spawn()), most_wanted: false },
            Transform::from_translation(home),
        ));
    }
}

fn area_name(p: Vec3) -> String {
    let side = if p.z - p.x > 0.0 { "Drifter" } else { "Syndicate" };
    let half = if p.z + p.x < 0.0 { "top" } else { "bottom" };
    format!("{side} Scrapyard, {half} side")
}

struct MobSpec {
    offset: Vec3,
    hp: f32,
    dmg: f32,
    range: f32,
    cd: f32,
    speed: f32,
    gold: f32,
    xp: f32,
    radius: f32,
    bar: f32,
    scale: Vec3,
    y: f32,
    capsule: bool,
    mat: &'static str,
}

fn mob_specs(kind: CampKind) -> Vec<MobSpec> {
    let rat = |offset: Vec3| MobSpec {
        offset,
        hp: 320.0,
        dmg: 16.0,
        range: 1.6,
        cd: 1.0,
        speed: 7.0,
        gold: 22.0,
        xp: 30.0,
        radius: 0.6,
        bar: 1.2,
        scale: Vec3::splat(0.8),
        y: 0.8,
        capsule: true,
        mat: "outlaw",
    };
    match kind {
        CampKind::ScrapRats => vec![
            rat(Vec3::ZERO),
            rat(Vec3::new(1.8, 0.0, 1.0)),
            rat(Vec3::new(-1.6, 0.0, 1.3)),
        ],
        CampKind::BigOx => vec![MobSpec {
            offset: Vec3::ZERO,
            hp: 1200.0,
            dmg: 42.0,
            range: 2.2,
            cd: 1.3,
            speed: 6.0,
            gold: 95.0,
            xp: 120.0,
            radius: 1.6,
            bar: 1.6,
            scale: Vec3::new(2.4, 2.0, 3.0),
            y: 1.0,
            capsule: false,
            mat: "outlaw_big",
        }],
        CampKind::Leviathan => vec![MobSpec {
            offset: Vec3::ZERO,
            hp: 4200.0,
            dmg: 85.0,
            range: 4.0,
            cd: 1.5,
            speed: 5.0,
            gold: 300.0,
            xp: 400.0,
            radius: 3.5,
            bar: 3.2,
            scale: Vec3::new(4.0, 2.5, 6.0),
            y: 2.5,
            capsule: false,
            mat: "leviathan",
        }],
        CampKind::Warlord => vec![MobSpec {
            offset: Vec3::ZERO,
            hp: 3600.0,
            dmg: 110.0,
            range: 3.0,
            cd: 1.4,
            speed: 5.5,
            gold: 250.0,
            xp: 350.0,
            radius: 2.0,
            bar: 3.6,
            scale: Vec3::splat(3.0),
            y: 3.0,
            capsule: true,
            mat: "warlord",
        }],
    }
}

fn spawn_mobs(commands: &mut Commands, a: &GameAssets, camp: Entity, kind: CampKind, home: Vec3) {
    let reward = match kind {
        CampKind::Leviathan => Some(NeutralReward::Overdrive),
        CampKind::Warlord => Some(NeutralReward::WarlordMark),
        _ => None,
    };
    for s in mob_specs(kind) {
        let pos = home + s.offset;
        let mesh = if s.capsule { a.capsule.clone() } else if kind == CampKind::Leviathan { a.sphere.clone() } else { a.cube.clone() };
        let mut e = commands.spawn((
            (
                MatchEntity,
                Unit,
                Team::Neutral,
                Name::new(kind.name()),
                JungleMob { camp, home: pos, resetting: false },
                Health::new(s.hp),
                Regen(0.0),
                Radius(s.radius),
                BarHeight(s.bar),
                Attacker { damage: s.dmg, range: s.range, cooldown: s.cd, timer: 0.0, ranged: false },
                AttackTarget::default(),
                MoveGoal::default(),
                MoveSpeed(s.speed),
                Bounty { gold: s.gold, xp: s.xp },
            ),
            Mesh3d(mesh),
            MeshMaterial3d(a.m(s.mat)),
            Transform::from_translation(pos.with_y(s.y)).with_scale(s.scale),
        ));
        if let Some(r) = reward {
            e.insert(r);
        }
    }
}

/// When one outlaw is hit, the whole camp turns on the attacker.
fn jungle_aggro(mut events: EventReader<DamageEvent>, mut mobs: Query<(&JungleMob, &mut AttackTarget)>) {
    let mut provoked: Vec<(Entity, Entity)> = Vec::new();
    for ev in events.read() {
        let (Some(src), Ok((mob, _))) = (ev.source, mobs.get(ev.target)) else { continue };
        provoked.push((mob.camp, src));
    }
    for (camp, src) in provoked {
        for (mob, mut target) in &mut mobs {
            if mob.camp == camp && !mob.resetting && target.0.is_none() {
                target.0 = Some(src);
            }
        }
    }
}

#[allow(clippy::type_complexity)]
fn jungle_ai(
    time: Res<Time>,
    mut mobs: Query<(&Transform, &mut JungleMob, &mut AttackTarget, &mut MoveGoal, &mut Health, &Attacker, &Radius)>,
    targets: Query<(&Transform, Option<&Radius>), (With<Unit>, Without<JungleMob>)>,
) {
    let dt = time.delta_secs();
    for (tf, mut mob, mut target, mut goal, mut hp, atk, rad) in &mut mobs {
        let pos = tf.translation;
        let from_home = flat_dist(pos, mob.home);
        if mob.resetting {
            target.0 = None;
            goal.0 = Some(mob.home);
            hp.current = (hp.current + hp.max * 0.3 * dt).min(hp.max);
            if from_home < 0.5 {
                mob.resetting = false;
                goal.0 = None;
                hp.current = hp.max;
            }
            continue;
        }
        match target.0.and_then(|t| targets.get(t).ok()) {
            Some((ttf, tr)) if from_home < LEASH && flat_dist(ttf.translation, mob.home) < LEASH + 6.0 => {
                let reach = atk.range + rad.0 + tr.map_or(0.5, |r| r.0);
                goal.0 = if flat_dist(pos, ttf.translation) > reach { Some(ttf.translation) } else { None };
            }
            Some(_) => {
                target.0 = None;
                mob.resetting = true;
            }
            None => {
                target.0 = None;
                if from_home > 0.5 {
                    mob.resetting = true;
                }
            }
        }
    }
}

fn camp_respawn(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<GameAssets>,
    mut camps: Query<(Entity, &mut Camp)>,
    mobs: Query<&JungleMob>,
    mut announce: EventWriter<Announce>,
) {
    let mut alive: HashMap<Entity, usize> = HashMap::new();
    for m in &mobs {
        *alive.entry(m.camp).or_default() += 1;
    }
    for (e, mut camp) in &mut camps {
        if alive.get(&e).copied().unwrap_or(0) > 0 {
            continue;
        }
        match camp.respawn {
            None => {
                camp.respawn = Some(camp.kind.respawn_secs());
                camp.most_wanted = false;
            }
            Some(t) if t - time.delta_secs() <= 0.0 => {
                camp.respawn = None;
                spawn_mobs(&mut commands, &assets, e, camp.kind, camp.home);
                if camp.kind.is_boss() {
                    let color = if camp.kind == CampKind::Leviathan { VOID } else { OUTLAW };
                    announce.write(Announce(format!("The {} has surfaced in the Nebula Rift!", camp.kind.name()), color));
                }
            }
            Some(t) => camp.respawn = Some(t - time.delta_secs()),
        }
    }
}

/// Every so often, post one outlaw camp as MOST WANTED for double bounty.
fn bounty_board(
    mut commands: Commands,
    time: Res<Time>,
    mut board: ResMut<BountyBoard>,
    mut camps: Query<(Entity, &mut Camp)>,
    mut mobs: Query<(Entity, &JungleMob, &mut Bounty)>,
    mut announce: EventWriter<Announce>,
) {
    board.timer -= time.delta_secs();
    if board.timer > 0.0 {
        return;
    }
    board.timer = BOUNTY_INTERVAL;
    let candidates: Vec<Entity> = camps
        .iter()
        .filter(|(_, c)| !c.kind.is_boss() && c.respawn.is_none() && !c.most_wanted)
        .map(|(e, _)| e)
        .collect();
    if candidates.is_empty() {
        return;
    }
    let pick = candidates[rand::rng().random_range(0..candidates.len())];
    let Ok((_, mut camp)) = camps.get_mut(pick) else { return };
    camp.most_wanted = true;
    for (e, mob, mut bounty) in &mut mobs {
        if mob.camp == pick {
            bounty.gold *= 2.0;
            commands.entity(e).try_insert(NeutralReward::Heat);
        }
    }
    announce.write(Announce(
        format!("MOST WANTED: {} ({}). Double bounty + Bounty Heat!", camp.kind.name(), area_name(camp.home)),
        GOLD,
    ));
}

fn draw_camp_markers(time: Res<Time>, mut gizmos: Gizmos, camps: Query<&Camp>) {
    let flat = Quat::from_rotation_x(FRAC_PI_2);
    let pulse = (time.elapsed_secs() * 3.0).sin() * 0.5 + 0.5;
    for camp in &camps {
        if camp.respawn.is_some() {
            continue;
        }
        let iso = Isometry3d::new(camp.home.with_y(0.08), flat);
        if camp.most_wanted {
            gizmos.circle(iso, 5.0 + pulse, GOLD);
            gizmos.circle(iso, 6.5 + pulse, GOLD.with_alpha(0.4));
        } else if camp.kind == CampKind::Leviathan {
            gizmos.circle(iso, 7.0, VOID.with_alpha(0.6));
        } else if camp.kind == CampKind::Warlord {
            gizmos.circle(iso, 6.0, OUTLAW.with_alpha(0.6));
        } else {
            gizmos.circle(iso, 3.5, OUTLAW.with_alpha(0.25));
        }
    }
}
