//! Drone waves that march down the three hyperlanes.

use crate::{
    combat::acquire_targets,
    components::*,
    map::{path_for, point_along, GameAssets},
};
use bevy::prelude::*;

pub struct MinionPlugin;

impl Plugin for MinionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WaveTimer>().add_systems(
            Update,
            (
                (spawn_waves, minion_controller.after(acquire_targets)).in_set(GameSet::Ai),
                separation.in_set(GameSet::Movement),
            ),
        );
    }
}

pub const WAVE_INTERVAL: f32 = 25.0;

#[derive(Resource)]
pub struct WaveTimer {
    pub timer: f32,
    pub wave: u32,
}

impl Default for WaveTimer {
    fn default() -> Self {
        Self { timer: 4.0, wave: 0 }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MinionKind {
    Scrap,
    Blaster,
    Bruiser,
}

#[derive(Component)]
#[allow(dead_code)]
pub struct Minion {
    pub lane: Lane,
    pub kind: MinionKind,
    pub path: Vec<Vec3>,
    pub waypoint: usize,
}

fn spawn_waves(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<GameAssets>,
    buffs: Res<TeamBuffs>,
    mut timer: ResMut<WaveTimer>,
    structures: Query<(&Structure, &Team)>,
    mut announce: EventWriter<Announce>,
) {
    timer.timer -= time.delta_secs();
    if timer.timer > 0.0 {
        return;
    }
    timer.timer = WAVE_INTERVAL;
    timer.wave += 1;
    if timer.wave == 1 {
        announce.write(Announce("Drones deployed. Good hunting, cowboy.".into(), Color::WHITE));
    }
    let w = timer.wave as f32;

    for team in [Team::Drifters, Team::Syndicate] {
        let empowered = buffs.overdrive(team);
        for lane in Lane::ALL {
            let enemy_depot_down = !structures
                .iter()
                .any(|(s, t)| *t == team.opponent() && s.kind == StructureKind::Depot && s.lane == Some(lane));
            let mut kinds = vec![
                MinionKind::Scrap,
                MinionKind::Scrap,
                MinionKind::Scrap,
                MinionKind::Blaster,
                MinionKind::Blaster,
            ];
            if enemy_depot_down {
                kinds.insert(0, MinionKind::Bruiser);
            }
            let path = path_for(team, lane);
            let start = point_along(&path, 0.04);
            let dir = (path[1] - path[0]).normalize();
            let side = Vec3::new(-dir.z, 0.0, dir.x);
            for (i, kind) in kinds.into_iter().enumerate() {
                let jitter = side * if i % 2 == 0 { 0.8 } else { -0.8 };
                let pos = start - dir * (1.8 * i as f32) + jitter;
                spawn_minion(&mut commands, &assets, team, lane, kind, path.clone(), pos, w, empowered);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_minion(
    commands: &mut Commands,
    a: &GameAssets,
    team: Team,
    lane: Lane,
    kind: MinionKind,
    path: Vec<Vec3>,
    pos: Vec3,
    wave: f32,
    empowered: bool,
) {
    // (hp, dmg, range, cooldown, speed, gold, xp, radius, ranged, mesh scale, y, bar, name)
    let (hp, dmg, range, cd, speed, gold, xp, radius, ranged, scale, y, bar, name) = match kind {
        MinionKind::Scrap => (220.0, 14.0, 1.6, 1.0, 5.5, 20.0, 30.0, 0.6, false, Vec3::splat(1.1), 0.55, 1.1, "Scrap Drone"),
        MinionKind::Blaster => (150.0, 20.0, 8.0, 1.4, 5.5, 15.0, 25.0, 0.55, true, Vec3::splat(0.6), 1.0, 0.9, "Blaster Drone"),
        MinionKind::Bruiser => (800.0, 45.0, 2.2, 1.3, 5.0, 60.0, 90.0, 1.2, false, Vec3::new(2.0, 2.4, 2.0), 1.2, 1.8, "Bruiser Mech"),
    };
    let boost = if empowered { 1.5 } else { 1.0 };
    let hp = (hp + 8.0 * wave) * boost;
    let dmg = (dmg + 0.6 * wave) * boost;
    let mat = if empowered { "overdrive_minion".to_string() } else { format!("{}_minion", team.key()) };
    let mesh = if kind == MinionKind::Blaster { a.sphere.clone() } else { a.cube.clone() };

    commands.spawn((
        (
            MatchEntity,
            Unit,
            team,
            Name::new(format!("{} {}", team.name(), name)),
            Minion { lane, kind, path, waypoint: 1 },
            Health::new(hp),
            Regen(0.0),
            Radius(radius),
            BarHeight(bar),
            Attacker { damage: dmg, range, cooldown: cd, timer: 0.0, ranged },
            AttackTarget::default(),
            AcquireRange(10.0),
            MoveGoal::default(),
            MoveSpeed(speed),
            Bounty { gold, xp },
        ),
        Mesh3d(mesh),
        MeshMaterial3d(a.m(&mat)),
        Transform::from_translation(pos.with_y(y)).with_scale(scale),
    ));
}

fn minion_controller(
    mut q: Query<(&Transform, &mut Minion, &AttackTarget, &Attacker, &Radius, &mut MoveGoal), With<Unit>>,
    targets: Query<(&Transform, Option<&Radius>), With<Unit>>,
) {
    for (tf, mut minion, target, atk, rad, mut goal) in &mut q {
        let pos = tf.translation;
        if let Some((ttf, tr)) = target.0.and_then(|t| targets.get(t).ok()) {
            let reach = atk.range + rad.0 + tr.map_or(0.5, |r| r.0);
            goal.0 = if flat_dist(pos, ttf.translation) > reach { Some(ttf.translation) } else { None };
            continue;
        }
        let last = minion.path.len() - 1;
        if minion.waypoint < last && flat_dist(pos, minion.path[minion.waypoint]) < 2.0 {
            minion.waypoint += 1;
        }
        goal.0 = Some(minion.path[minion.waypoint.min(last)]);
    }
}

/// Keeps drones from stacking into one blob.
fn separation(mut q: Query<(Entity, &mut Transform, &Radius), (With<Minion>, With<Unit>)>) {
    let snapshot: Vec<(Entity, Vec3, f32)> = q.iter().map(|(e, tf, r)| (e, tf.translation, r.0)).collect();
    for (e, mut tf, r) in &mut q {
        let mut push = Vec3::ZERO;
        for (oe, op, or) in &snapshot {
            if *oe == e {
                continue;
            }
            let d = flat_dist(tf.translation, *op);
            let min = r.0 + or;
            if d < min {
                let dir = flat_dir(*op, tf.translation).unwrap_or(Vec3::X);
                push += dir * (min - d) * 0.5;
            }
        }
        tf.translation += push * 0.5;
    }
}
