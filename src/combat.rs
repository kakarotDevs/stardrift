//! Targeting, movement, attacks, projectiles, damage, deaths and match flow.

use crate::{components::*, map, map::GameAssets, theme::*};
use bevy::prelude::*;
use std::f32::consts::FRAC_PI_2;

pub struct CombatPlugin;

impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, configure_gizmos)
            .add_systems(
                Update,
                (
                    (update_vulnerability, acquire_targets).chain().in_set(GameSet::Ai),
                    move_units.in_set(GameSet::Movement),
                    (perform_attacks, move_projectiles).chain().in_set(GameSet::Combat),
                    (apply_damage, handle_deaths, regen).chain().in_set(GameSet::Resolve),
                    (match_flow, update_effects).in_set(GameSet::Post),
                ),
            )
            .add_systems(
                Update,
                (draw_health_bars, draw_indicators).run_if(not(in_state(GameState::Loading))),
            );
    }
}

/// Auto-attack projectile that follows its target.
#[derive(Component)]
pub struct Homing {
    pub target: Entity,
    pub damage: f32,
    pub speed: f32,
    pub source: Entity,
    pub team: Team,
}

/// Ability projectile that flies straight and hits the first enemy.
#[derive(Component)]
pub struct Skillshot {
    pub dir: Vec3,
    pub speed: f32,
    pub range_left: f32,
    pub damage: f32,
    pub source: Entity,
    pub team: Team,
    pub radius: f32,
}

/// Short-lived visual that scales from `from` to `to`.
#[derive(Component)]
pub struct Effect {
    pub timer: f32,
    pub duration: f32,
    pub from: f32,
    pub to: f32,
}

pub fn spawn_skillshot(
    commands: &mut Commands,
    a: &GameAssets,
    origin: Vec3,
    dir: Vec3,
    damage: f32,
    source: Entity,
    team: Team,
    mat: &str,
) {
    commands.spawn((
        MatchEntity,
        Skillshot { dir, speed: 42.0, range_left: 22.0, damage, source, team, radius: 0.9 },
        Mesh3d(a.sphere.clone()),
        MeshMaterial3d(a.m(mat)),
        Transform::from_translation(origin)
            .looking_to(dir, Vec3::Y)
            .with_scale(Vec3::new(0.45, 0.45, 1.0)),
    ));
}

pub fn spawn_ring(commands: &mut Commands, a: &GameAssets, pos: Vec3, mat: &str, from: f32, to: f32, duration: f32) {
    commands.spawn((
        MatchEntity,
        Effect { timer: 0.0, duration, from, to },
        Mesh3d(a.torus.clone()),
        MeshMaterial3d(a.m(mat)),
        Transform::from_translation(pos.with_y(0.15)).with_scale(Vec3::new(from, 1.0, from)),
    ));
}

fn configure_gizmos(mut store: ResMut<GizmoConfigStore>) {
    let (config, _) = store.config_mut::<DefaultGizmoConfigGroup>();
    config.line.width = 5.0;
    config.depth_bias = -1.0;
}

/// Relays protect each other in order (outer -> inner -> depot). The
/// Mothership is shielded until one of its depots falls.
fn update_vulnerability(mut commands: Commands, q: Query<(Entity, &Structure, &Team, Has<Invulnerable>)>) {
    let alive: Vec<(Team, Option<Lane>, StructureKind, u8)> =
        q.iter().map(|(_, s, t, _)| (*t, s.lane, s.kind, s.tier)).collect();
    for (e, s, team, inv) in &q {
        let protected = match s.kind {
            StructureKind::Mothership => {
                alive.iter().filter(|(t, _, k, _)| t == team && *k == StructureKind::Depot).count() >= 3
            }
            _ => alive
                .iter()
                .any(|(t, l, k, tier)| t == team && *l == s.lane && *k != StructureKind::Mothership && *tier < s.tier),
        };
        if protected && !inv {
            commands.entity(e).insert(Invulnerable);
        } else if !protected && inv {
            commands.entity(e).remove::<Invulnerable>();
        }
    }
}

/// Drones and relays pick the nearest enemy, preferring drones over heroes.
pub fn acquire_targets(
    units: Query<(Entity, &Transform, &Team, Has<Hero>, Has<Invulnerable>), With<Unit>>,
    mut seekers: Query<(&Transform, &Team, &AcquireRange, &mut AttackTarget, Has<Structure>), With<Unit>>,
) {
    let snapshot: Vec<(Entity, Vec3, Team, bool)> = units
        .iter()
        .filter(|(_, _, t, _, inv)| **t != Team::Neutral && !inv)
        .map(|(e, tf, t, h, _)| (e, tf.translation, *t, h))
        .collect();

    for (tf, team, range, mut target, is_structure) in &mut seekers {
        let pos = tf.translation;
        if let Some(t) = target.0 {
            let leash = if is_structure { range.0 } else { range.0 * 1.4 };
            if let Ok((_, ttf, _, _, inv)) = units.get(t) {
                if !inv && flat_dist(ttf.translation, pos) <= leash {
                    continue;
                }
            }
            target.0 = None;
        }
        let mut best: Option<(Entity, f32)> = None;
        for (e, p, t, is_hero) in &snapshot {
            if t == team {
                continue;
            }
            let mut d = flat_dist(*p, pos);
            if d > range.0 {
                continue;
            }
            if *is_hero {
                d += if is_structure { 100.0 } else { 6.0 };
            }
            if best.is_none_or(|b| d < b.1) {
                best = Some((*e, d));
            }
        }
        target.0 = best.map(|b| b.0);
    }
}

fn move_units(time: Res<Time>, mut q: Query<(&mut Transform, &MoveGoal, &MoveSpeed), With<Unit>>) {
    let dt = time.delta_secs();
    for (mut tf, goal, speed) in &mut q {
        let Some(g) = goal.0 else { continue };
        let Some(dir) = flat_dir(tf.translation, g) else { continue };
        let dist = flat_dist(tf.translation, g);
        let step = (speed.0 * dt).min(dist);
        tf.translation += dir * step;
        tf.translation.x = tf.translation.x.clamp(-98.0, 98.0);
        tf.translation.z = tf.translation.z.clamp(-98.0, 98.0);
        let look = tf.translation + dir;
        tf.look_at(look, Vec3::Y);
    }
}

#[allow(clippy::type_complexity)]
fn perform_attacks(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<GameAssets>,
    mut attackers: Query<
        (
            Entity,
            &Transform,
            &Team,
            &mut Attacker,
            &AttackTarget,
            Option<&DamageMult>,
            Option<&BarHeight>,
            Option<&Radius>,
            Option<&mut Flux>,
        ),
        With<Unit>,
    >,
    targets: Query<(&Transform, Option<&Radius>, Has<Invulnerable>), With<Unit>>,
    mut dmg: EventWriter<DamageEvent>,
) {
    let dt = time.delta_secs();
    for (e, tf, team, mut atk, target, mult, bar, rad, flux) in &mut attackers {
        atk.timer = (atk.timer - dt).max(0.0);
        let Some(t) = target.0 else { continue };
        let Ok((ttf, trad, inv)) = targets.get(t) else { continue };
        if inv {
            continue;
        }
        let reach = atk.range + rad.map_or(0.5, |r| r.0) + trad.map_or(0.5, |r| r.0);
        if flat_dist(tf.translation, ttf.translation) > reach || atk.timer > 0.0 {
            continue;
        }
        atk.timer = atk.cooldown;
        let damage = atk.damage * mult.map_or(1.0, |m| m.0);
        if let Some(mut f) = flux {
            f.add(5.0);
        }
        if atk.ranged {
            let h = bar.map_or(1.5, |b| b.0 * 0.8);
            commands.spawn((
                MatchEntity,
                Homing { target: t, damage, speed: 38.0, source: e, team: *team },
                Mesh3d(assets.sphere.clone()),
                MeshMaterial3d(assets.m(&format!("proj_{}", team.key()))),
                Transform::from_translation(tf.translation + Vec3::Y * h).with_scale(Vec3::splat(0.3)),
            ));
        } else {
            dmg.write(DamageEvent { target: t, amount: damage, source: Some(e), team: *team });
        }
    }
}

#[allow(clippy::type_complexity)]
fn move_projectiles(
    mut commands: Commands,
    time: Res<Time>,
    mut homing: Query<(Entity, &mut Transform, &Homing), Without<Unit>>,
    mut shots: Query<(Entity, &mut Transform, &mut Skillshot), (Without<Unit>, Without<Homing>)>,
    units: Query<(Entity, &Transform, &Team, Option<&Radius>, Has<Invulnerable>, Has<Structure>), With<Unit>>,
    mut flux: Query<&mut Flux>,
    mut dmg: EventWriter<DamageEvent>,
) {
    let dt = time.delta_secs();
    for (e, mut tf, h) in &mut homing {
        let Ok((_, ttf, _, _, _, _)) = units.get(h.target) else {
            commands.entity(e).despawn();
            continue;
        };
        let aim = ttf.translation + Vec3::Y * 0.8;
        let to = aim - tf.translation;
        let step = h.speed * dt;
        if to.length() <= step.max(0.6) {
            dmg.write(DamageEvent { target: h.target, amount: h.damage, source: Some(h.source), team: h.team });
            commands.entity(e).despawn();
        } else {
            tf.translation += to.normalize() * step;
        }
    }

    for (e, mut tf, mut s) in &mut shots {
        let step = s.speed * dt;
        tf.translation += s.dir * step;
        s.range_left -= step;
        let hit = units.iter().find(|(_, utf, team, r, inv, structure)| {
            **team != s.team
                && !inv
                && !structure
                && flat_dist(utf.translation, tf.translation) < s.radius + r.map_or(0.5, |r| r.0)
        });
        if let Some((target, ..)) = hit {
            dmg.write(DamageEvent { target, amount: s.damage, source: Some(s.source), team: s.team });
            if let Ok(mut f) = flux.get_mut(s.source) {
                f.add(8.0);
            }
            commands.entity(e).despawn();
        } else if s.range_left <= 0.0 {
            commands.entity(e).despawn();
        }
    }
}

fn apply_damage(
    mut commands: Commands,
    mut events: EventReader<DamageEvent>,
    mut q: Query<(&mut Health, Has<Invulnerable>), With<Unit>>,
) {
    for ev in events.read() {
        let Ok((mut hp, inv)) = q.get_mut(ev.target) else { continue };
        if inv || hp.current <= 0.0 {
            continue;
        }
        hp.current -= ev.amount;
        commands.entity(ev.target).try_insert(LastHitter { entity: ev.source, team: ev.team });
    }
}

#[allow(clippy::type_complexity)]
fn handle_deaths(
    mut commands: Commands,
    q: Query<
        (
            Entity,
            &Health,
            &Transform,
            &Team,
            Option<&LastHitter>,
            Option<&Bounty>,
            Option<&Structure>,
            Has<Hero>,
            Option<&NeutralReward>,
            Option<&Name>,
        ),
        With<Unit>,
    >,
    mut deaths: EventWriter<DeathEvent>,
) {
    for (e, hp, tf, team, last, bounty, structure, is_hero, reward, name) in &q {
        if hp.current > 0.0 {
            continue;
        }
        if is_hero {
            commands.entity(e).remove::<Unit>();
        } else {
            commands.entity(e).despawn();
        }
        deaths.write(DeathEvent {
            entity: e,
            name: name.map(|n| n.as_str().to_string()).unwrap_or_default(),
            team: *team,
            pos: tf.translation,
            killer: last.and_then(|l| l.entity),
            killer_team: last.map(|l| l.team),
            bounty: bounty.copied(),
            hero: is_hero,
            structure: structure.map(|s| (s.kind, s.lane)),
            reward: reward.copied(),
        });
    }
}

fn regen(time: Res<Time>, mut q: Query<(&mut Health, &Regen), With<Unit>>) {
    let dt = time.delta_secs();
    for (mut hp, r) in &mut q {
        if hp.current > 0.0 {
            hp.current = (hp.current + r.0 * dt).min(hp.max);
        }
    }
}

/// Announcements for structures, depot rebuilds, buff timers, victory.
#[allow(clippy::too_many_arguments)]
fn match_flow(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<GameAssets>,
    mut deaths: EventReader<DeathEvent>,
    mut stats: ResMut<MatchStats>,
    mut buffs: ResMut<TeamBuffs>,
    mut depots: ResMut<DepotRespawns>,
    mut next: ResMut<NextState<GameState>>,
    mut announce: EventWriter<Announce>,
) {
    let dt = time.delta_secs();
    stats.time += dt;
    for i in 0..2 {
        buffs.overdrive[i] = (buffs.overdrive[i] - dt).max(0.0);
        buffs.warlord[i] = (buffs.warlord[i] - dt).max(0.0);
    }

    for ev in deaths.read() {
        let Some((kind, lane)) = ev.structure else { continue };
        let color = team_color(ev.team.opponent());
        match kind {
            StructureKind::Relay => {
                announce.write(Announce(
                    format!("{} destroyed on {}!", ev.name, lane.map_or("?", |l| l.name())),
                    color,
                ));
            }
            StructureKind::Depot => {
                let lane = lane.unwrap_or(Lane::Mid);
                announce.write(Announce(
                    format!("{} destroyed! Bruiser Mechs now push {}.", ev.name, lane.name()),
                    color,
                ));
                depots.0.push((120.0, ev.team, lane, ev.pos));
            }
            StructureKind::Mothership => {
                stats.winner = Some(ev.team.opponent());
                next.set(GameState::GameOver);
            }
        }
    }

    let mut rebuilt = Vec::new();
    for entry in depots.0.iter_mut() {
        entry.0 -= dt;
        if entry.0 <= 0.0 {
            rebuilt.push((entry.1, entry.2, entry.3));
        }
    }
    depots.0.retain(|e| e.0 > 0.0);
    for (team, lane, pos) in rebuilt {
        map::spawn_structure(&mut commands, &assets, team, StructureKind::Depot, Some(lane), 2, pos);
        announce.write(Announce(format!("{} Fuel Depot on {} rebuilt.", team.name(), lane.name()), team_color(team)));
    }
}

fn update_effects(mut commands: Commands, time: Res<Time>, mut q: Query<(Entity, &mut Transform, &mut Effect)>) {
    for (e, mut tf, mut fx) in &mut q {
        fx.timer += time.delta_secs();
        let t = (fx.timer / fx.duration).min(1.0);
        let s = fx.from + (fx.to - fx.from) * t;
        tf.scale = Vec3::new(s, 1.0, s);
        if t >= 1.0 {
            commands.entity(e).despawn();
        }
    }
}

#[allow(clippy::type_complexity)]
fn draw_health_bars(
    mut gizmos: Gizmos,
    q: Query<(&Transform, &Health, &Team, &BarHeight, Option<&Radius>, Has<Invulnerable>, Has<Hero>), With<Unit>>,
) {
    for (tf, hp, team, bar, r, inv, hero) in &q {
        let w = if hero { 2.6 } else { (r.map_or(0.5, |r| r.0) * 1.6).clamp(1.2, 6.0) };
        let base = tf.translation.with_y(0.0) + Vec3::Y * (tf.translation.y + bar.0);
        let left = base - Vec3::X * w * 0.5;
        let right = base + Vec3::X * w * 0.5;
        gizmos.line(left, right, Color::srgba(0.02, 0.02, 0.05, 0.9));
        let col = if inv { Color::srgb(0.55, 0.55, 0.6) } else { team_color(*team) };
        let lift = Vec3::new(0.0, 0.03, 0.06);
        gizmos.line(left + lift, left.lerp(right, hp.frac()) + lift, col);
    }
}

/// Player attack range, plus danger rings for nearby enemy relays.
fn draw_indicators(
    mut gizmos: Gizmos,
    player: Query<(&Transform, &Attacker), (With<Player>, With<Unit>)>,
    towers: Query<(&Transform, &Team, &Attacker), (With<Structure>, With<Unit>)>,
) {
    let Ok((ptf, patk)) = player.single() else { return };
    let flat = Quat::from_rotation_x(FRAC_PI_2);
    gizmos.circle(
        Isometry3d::new(ptf.translation.with_y(0.08), flat),
        patk.range + 1.0,
        Color::srgba(0.4, 0.9, 1.0, 0.18),
    );
    for (tf, team, atk) in &towers {
        if *team == Team::Drifters || flat_dist(tf.translation, ptf.translation) > atk.range + 10.0 {
            continue;
        }
        gizmos.circle(
            Isometry3d::new(tf.translation.with_y(0.08), flat),
            atk.range + 1.5,
            Color::srgba(1.0, 0.3, 0.3, 0.5),
        );
    }
}
