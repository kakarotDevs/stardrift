//! The Drift Sector: map geometry, shared render assets, and match setup.

use crate::{components::*, hero, jungle, minions::WaveTimer};
use bevy::prelude::*;
use rand::Rng;
use std::collections::HashMap;

pub const MAP_HALF: f32 = 100.0;
pub const BLUE_BASE: Vec3 = Vec3::new(-80.0, 0.0, 80.0);
pub const RED_BASE: Vec3 = Vec3::new(80.0, 0.0, -80.0);
/// Distance from the fountain within which you heal and can shop.
pub const DOCK_RADIUS: f32 = 22.0;
pub const RIVER_WIDTH: f32 = 16.0;

pub struct MapPlugin;

impl Plugin for MapPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GameAssets>()
            .add_systems(OnEnter(GameState::Loading), setup_match)
            .add_systems(Update, finish_loading.run_if(in_state(GameState::Loading)));
    }
}

pub fn base_center(team: Team) -> Vec3 {
    match team {
        Team::Syndicate => RED_BASE,
        _ => BLUE_BASE,
    }
}

pub fn fountain(team: Team) -> Vec3 {
    match team {
        Team::Syndicate => Vec3::new(91.0, 0.0, -91.0),
        _ => Vec3::new(-91.0, 0.0, 91.0),
    }
}

/// Lane waypoints from the Drifter base to the Syndicate base.
pub fn lane_path(lane: Lane) -> Vec<Vec3> {
    match lane {
        Lane::Top => vec![BLUE_BASE, Vec3::new(-80.0, 0.0, -80.0), RED_BASE],
        Lane::Mid => vec![BLUE_BASE, RED_BASE],
        Lane::Bot => vec![BLUE_BASE, Vec3::new(80.0, 0.0, 80.0), RED_BASE],
    }
}

/// Lane waypoints from `team`'s base toward the enemy.
pub fn path_for(team: Team, lane: Lane) -> Vec<Vec3> {
    let mut p = lane_path(lane);
    if team == Team::Syndicate {
        p.reverse();
    }
    p
}

pub fn point_along(path: &[Vec3], t: f32) -> Vec3 {
    let total: f32 = path.windows(2).map(|w| w[0].distance(w[1])).sum();
    let mut remaining = total * t.clamp(0.0, 1.0);
    for w in path.windows(2) {
        let seg = w[0].distance(w[1]);
        if remaining <= seg {
            return w[0].lerp(w[1], remaining / seg);
        }
        remaining -= seg;
    }
    *path.last().unwrap()
}

pub fn dist_to_segment(p: Vec3, a: Vec3, b: Vec3) -> f32 {
    let (p, a, b) = (p.xz(), a.xz(), b.xz());
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}

/// Shared meshes and materials.
#[derive(Resource)]
pub struct GameAssets {
    pub sphere: Handle<Mesh>,
    pub cube: Handle<Mesh>,
    pub capsule: Handle<Mesh>,
    pub cylinder: Handle<Mesh>,
    pub torus: Handle<Mesh>,
    pub cone: Handle<Mesh>,
    mats: HashMap<String, Handle<StandardMaterial>>,
}

impl GameAssets {
    pub fn m(&self, key: &str) -> Handle<StandardMaterial> {
        self.mats
            .get(key)
            .cloned()
            .unwrap_or_else(|| panic!("missing material '{key}'"))
    }
}

fn solid(base: Color, emissive: LinearRgba) -> StandardMaterial {
    StandardMaterial {
        base_color: base,
        emissive,
        perceptual_roughness: 0.55,
        metallic: 0.3,
        ..default()
    }
}

fn glass(base: Color, emissive: LinearRgba) -> StandardMaterial {
    StandardMaterial {
        base_color: base,
        emissive,
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 0.3,
        ..default()
    }
}

impl FromWorld for GameAssets {
    fn from_world(world: &mut World) -> Self {
        let (sphere, cube, capsule, cylinder, torus, cone) = {
            let mut meshes = world.resource_mut::<Assets<Mesh>>();
            (
                meshes.add(Sphere::new(1.0)),
                meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
                meshes.add(Capsule3d::new(0.5, 1.0)),
                meshes.add(Cylinder::new(1.0, 1.0)),
                meshes.add(Torus::new(0.9, 1.0)),
                meshes.add(Cone { radius: 0.5, height: 1.0 }),
            )
        };

        let rgb = LinearRgba::rgb;
        let none = LinearRgba::BLACK;
        let defs: Vec<(&str, StandardMaterial)> = vec![
            (
                "ground",
                StandardMaterial {
                    base_color: Color::srgb(0.03, 0.04, 0.07),
                    metallic: 0.7,
                    perceptual_roughness: 0.45,
                    ..default()
                },
            ),
            ("lane", solid(Color::srgb(0.07, 0.1, 0.16), rgb(0.0, 0.02, 0.05))),
            ("lane_line", solid(Color::srgb(0.3, 0.9, 1.0), rgb(0.3, 1.4, 2.2))),
            ("river", glass(Color::srgba(0.45, 0.15, 0.8, 0.6), rgb(0.3, 0.06, 0.6))),
            ("base_drifter", solid(Color::srgb(0.05, 0.14, 0.24), rgb(0.0, 0.1, 0.22))),
            ("base_syndicate", solid(Color::srgb(0.24, 0.05, 0.07), rgb(0.22, 0.02, 0.03))),
            ("drifter_body", solid(Color::srgb(0.3, 0.36, 0.46), none)),
            ("drifter_glow", solid(Color::srgb(0.25, 0.8, 1.0), rgb(0.4, 1.8, 3.2))),
            ("syndicate_body", solid(Color::srgb(0.4, 0.3, 0.32), none)),
            ("syndicate_glow", solid(Color::srgb(1.0, 0.3, 0.35), rgb(3.2, 0.4, 0.5))),
            ("drifter_minion", solid(Color::srgb(0.25, 0.75, 1.0), rgb(0.1, 0.4, 0.9))),
            ("syndicate_minion", solid(Color::srgb(1.0, 0.3, 0.35), rgb(0.9, 0.1, 0.15))),
            ("overdrive_minion", solid(Color::srgb(0.7, 0.35, 1.0), rgb(1.6, 0.5, 2.8))),
            ("drifter_hero", solid(Color::srgb(0.85, 0.95, 1.0), rgb(0.3, 1.0, 1.8))),
            ("syndicate_hero", solid(Color::srgb(1.0, 0.85, 0.85), rgb(1.8, 0.3, 0.3))),
            ("gun", solid(Color::srgb(0.15, 0.15, 0.18), rgb(0.2, 0.2, 0.25))),
            ("surge_aura", glass(Color::srgba(1.0, 0.85, 0.2, 0.25), rgb(3.0, 2.2, 0.4))),
            ("charge_aura", glass(Color::srgba(0.4, 0.9, 1.0, 0.22), rgb(0.5, 1.6, 3.2))),
            ("outlaw", solid(Color::srgb(0.6, 0.38, 0.2), rgb(0.5, 0.18, 0.0))),
            ("outlaw_big", solid(Color::srgb(0.45, 0.3, 0.25), rgb(0.6, 0.25, 0.0))),
            ("leviathan", solid(Color::srgb(0.35, 0.2, 0.6), rgb(0.9, 0.3, 1.8))),
            ("warlord", solid(Color::srgb(0.5, 0.12, 0.1), rgb(2.0, 1.0, 0.1))),
            (
                "rock",
                StandardMaterial {
                    base_color: Color::srgb(0.2, 0.19, 0.22),
                    perceptual_roughness: 0.95,
                    ..default()
                },
            ),
            (
                "star",
                StandardMaterial {
                    base_color: Color::WHITE,
                    emissive: rgb(5.0, 5.0, 6.0),
                    unlit: true,
                    ..default()
                },
            ),
            ("proj_drifter", solid(Color::WHITE, rgb(1.0, 3.0, 5.0))),
            ("proj_syndicate", solid(Color::WHITE, rgb(5.0, 1.0, 1.0))),
            ("proj_outlaw", solid(Color::WHITE, rgb(4.0, 2.0, 0.4))),
            ("flux_bolt", solid(Color::WHITE, rgb(2.0, 7.0, 9.0))),
            ("red_bolt", solid(Color::WHITE, rgb(9.0, 2.0, 1.0))),
            ("click", solid(Color::WHITE, rgb(0.5, 3.0, 1.0))),
            ("shockwave", solid(Color::WHITE, rgb(2.0, 5.0, 7.0))),
            ("shockwave_red", solid(Color::WHITE, rgb(7.0, 1.5, 1.0))),
            ("gold_glow", solid(GOLD_BASE, rgb(4.0, 3.0, 0.5))),
        ];

        let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
        let mats = defs
            .into_iter()
            .map(|(k, m)| (k.to_string(), materials.add(m)))
            .collect();

        Self { sphere, cube, capsule, cylinder, torus, cone, mats }
    }
}

const GOLD_BASE: Color = Color::srgb(1.0, 0.82, 0.25);

fn finish_loading(mut next: ResMut<NextState<GameState>>) {
    next.set(GameState::Playing);
}

/// Wipe the previous match (if any) and build a fresh one.
fn setup_match(
    mut commands: Commands,
    assets: Res<GameAssets>,
    existing: Query<Entity, With<MatchEntity>>,
) {
    for e in &existing {
        commands.entity(e).despawn();
    }
    commands.insert_resource(MatchStats::default());
    commands.insert_resource(TeamBuffs::default());
    commands.insert_resource(DepotRespawns::default());
    commands.insert_resource(WaveTimer::default());
    commands.insert_resource(jungle::BountyBoard::default());

    spawn_world(&mut commands, &assets);

    for team in [Team::Drifters, Team::Syndicate] {
        for lane in Lane::ALL {
            let path = lane_path(lane);
            let layout: [(f32, StructureKind, u8); 3] = [
                (0.36, StructureKind::Relay, 0),
                (0.22, StructureKind::Relay, 1),
                (0.10, StructureKind::Depot, 2),
            ];
            for (t, kind, tier) in layout {
                let t = if team == Team::Drifters { t } else { 1.0 - t };
                spawn_structure(&mut commands, &assets, team, kind, Some(lane), tier, point_along(&path, t));
            }
        }
        spawn_structure(&mut commands, &assets, team, StructureKind::Mothership, None, 3, base_center(team));
    }

    jungle::spawn_camps(&mut commands);
    hero::spawn_heroes(&mut commands, &assets);
}

fn spawn_world(commands: &mut Commands, a: &GameAssets) {
    let mut rng = rand::rng();

    // Deck plating.
    commands.spawn((
        MatchEntity,
        Mesh3d(a.cube.clone()),
        MeshMaterial3d(a.m("ground")),
        Transform::from_xyz(0.0, -0.1, 0.0).with_scale(Vec3::new(MAP_HALF * 2.1, 0.2, MAP_HALF * 2.1)),
    ));

    // Nebula Rift (river), drawn under the lanes so lanes read as bridges.
    let (r0, r1) = (Vec3::new(-MAP_HALF, 0.0, -MAP_HALF), Vec3::new(MAP_HALF, 0.0, MAP_HALF));
    spawn_strip(commands, a, r0, r1, RIVER_WIDTH, 0.0, 0.02, "river");

    // Hyperlanes.
    for lane in Lane::ALL {
        for w in lane_path(lane).windows(2) {
            spawn_strip(commands, a, w[0], w[1], 10.0, 0.01, 0.06, "lane");
            spawn_strip(commands, a, w[0], w[1], 0.3, 0.03, 0.08, "lane_line");
        }
    }

    // Docks.
    for team in [Team::Drifters, Team::Syndicate] {
        let c = base_center(team);
        commands.spawn((
            MatchEntity,
            Mesh3d(a.cylinder.clone()),
            MeshMaterial3d(a.m(&format!("base_{}", team.key()))),
            Transform::from_translation(c + Vec3::Y * 0.05).with_scale(Vec3::new(30.0, 0.1, 30.0)),
        ));
        commands.spawn((
            MatchEntity,
            Mesh3d(a.torus.clone()),
            MeshMaterial3d(a.m(&format!("{}_glow", team.key()))),
            Transform::from_translation(c + Vec3::Y * 0.1).with_scale(Vec3::new(30.0, 0.5, 30.0)),
        ));
        commands.spawn((
            MatchEntity,
            Mesh3d(a.cylinder.clone()),
            MeshMaterial3d(a.m(&format!("{}_glow", team.key()))),
            Transform::from_translation(fountain(team) + Vec3::Y * 0.2).with_scale(Vec3::new(4.0, 0.4, 4.0)),
        ));
    }

    // Scrapyard debris (decorative; avoids lanes, river, docks and camps).
    let camps: Vec<Vec3> = jungle::camp_layout().into_iter().map(|(_, p)| p).collect();
    let mut placed = 0;
    let mut tries = 0;
    while placed < 90 && tries < 4000 {
        tries += 1;
        let p = Vec3::new(rng.random_range(-96.0..96.0), 0.0, rng.random_range(-96.0..96.0));
        let near_lane = Lane::ALL
            .iter()
            .flat_map(|l| lane_path(*l).windows(2).map(|w| (w[0], w[1])).collect::<Vec<_>>())
            .any(|(s, e)| dist_to_segment(p, s, e) < 9.0);
        let near_river = dist_to_segment(p, r0, r1) < RIVER_WIDTH * 0.5 + 3.0;
        let near_base = flat_dist(p, BLUE_BASE) < 34.0 || flat_dist(p, RED_BASE) < 34.0;
        let near_camp = camps.iter().any(|c| flat_dist(*c, p) < 9.0);
        if near_lane || near_river || near_base || near_camp {
            continue;
        }
        placed += 1;
        let s = Vec3::new(rng.random_range(0.6..2.4), rng.random_range(0.4..1.6), rng.random_range(0.6..2.4));
        commands.spawn((
            MatchEntity,
            Mesh3d(a.sphere.clone()),
            MeshMaterial3d(a.m("rock")),
            Transform::from_translation(p + Vec3::Y * s.y * 0.4)
                .with_rotation(Quat::from_rotation_y(rng.random_range(0.0..6.28)))
                .with_scale(s),
        ));
    }

    // Starfield below the deck, visible past the map edges.
    for _ in 0..500 {
        let p = Vec3::new(
            rng.random_range(-280.0..280.0),
            rng.random_range(-60.0..-12.0),
            rng.random_range(-280.0..280.0),
        );
        commands.spawn((
            MatchEntity,
            Mesh3d(a.sphere.clone()),
            MeshMaterial3d(a.m("star")),
            Transform::from_translation(p).with_scale(Vec3::splat(rng.random_range(0.1..0.35))),
        ));
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_strip(commands: &mut Commands, a: &GameAssets, from: Vec3, to: Vec3, width: f32, y: f32, thick: f32, mat: &str) {
    let len = from.distance(to);
    let mid = (from + to) * 0.5 + Vec3::Y * y;
    commands.spawn((
        MatchEntity,
        Mesh3d(a.cube.clone()),
        MeshMaterial3d(a.m(mat)),
        Transform::from_translation(mid)
            .looking_to(to - from, Vec3::Y)
            .with_scale(Vec3::new(width, thick, len + width * 0.5)),
    ));
}

pub fn spawn_structure(
    commands: &mut Commands,
    a: &GameAssets,
    team: Team,
    kind: StructureKind,
    lane: Option<Lane>,
    tier: u8,
    pos: Vec3,
) {
    let body = a.m(&format!("{}_body", team.key()));
    let glow = a.m(&format!("{}_glow", team.key()));
    let base = (
        MatchEntity,
        Unit,
        team,
        Structure { kind, lane, tier },
        AttackTarget::default(),
        Regen(0.0),
        Transform::from_translation(pos),
        Visibility::default(),
    );
    match kind {
        StructureKind::Relay => {
            commands
                .spawn((
                    base,
                    Name::new(format!("{} Flak Relay", team.name())),
                    Health::new(2200.0),
                    Radius(1.6),
                    BarHeight(8.2),
                    Attacker { damage: 120.0, range: 13.0, cooldown: 1.1, timer: 0.0, ranged: true },
                    AcquireRange(14.5),
                    Bounty { gold: 0.0, xp: 60.0 },
                ))
                .with_children(|p| {
                    p.spawn((
                        Mesh3d(a.cylinder.clone()),
                        MeshMaterial3d(body.clone()),
                        Transform::from_xyz(0.0, 3.0, 0.0).with_scale(Vec3::new(1.2, 6.0, 1.2)),
                    ));
                    p.spawn((
                        Mesh3d(a.cone.clone()),
                        MeshMaterial3d(body.clone()),
                        Transform::from_xyz(0.0, 0.6, 0.0).with_scale(Vec3::new(4.0, 1.2, 4.0)),
                    ));
                    p.spawn((
                        Mesh3d(a.sphere.clone()),
                        MeshMaterial3d(glow.clone()),
                        Transform::from_xyz(0.0, 6.8, 0.0).with_scale(Vec3::splat(0.9)),
                    ));
                    p.spawn((
                        Mesh3d(a.torus.clone()),
                        MeshMaterial3d(glow.clone()),
                        Transform::from_xyz(0.0, 5.6, 0.0).with_scale(Vec3::new(1.6, 1.0, 1.6)),
                    ));
                });
        }
        StructureKind::Depot => {
            commands
                .spawn((
                    base,
                    Name::new(format!("{} Fuel Depot", team.name())),
                    Health::new(3000.0),
                    Radius(2.8),
                    BarHeight(5.5),
                    Bounty { gold: 0.0, xp: 80.0 },
                ))
                .with_children(|p| {
                    p.spawn((
                        Mesh3d(a.cylinder.clone()),
                        MeshMaterial3d(body.clone()),
                        Transform::from_xyz(0.0, 1.8, 0.0).with_scale(Vec3::new(2.4, 3.6, 2.4)),
                    ));
                    p.spawn((
                        Mesh3d(a.torus.clone()),
                        MeshMaterial3d(glow.clone()),
                        Transform::from_xyz(0.0, 2.6, 0.0).with_scale(Vec3::new(3.0, 2.0, 3.0)),
                    ));
                    p.spawn((
                        Mesh3d(a.torus.clone()),
                        MeshMaterial3d(glow.clone()),
                        Transform::from_xyz(0.0, 1.0, 0.0).with_scale(Vec3::new(3.0, 2.0, 3.0)),
                    ));
                });
        }
        StructureKind::Mothership => {
            commands
                .spawn((
                    base,
                    Name::new(format!("{} Mothership", team.name())),
                    Health::new(5500.0),
                    Radius(5.0),
                    BarHeight(10.0),
                    Attacker { damage: 170.0, range: 15.0, cooldown: 0.9, timer: 0.0, ranged: true },
                    AcquireRange(16.0),
                    Bounty { gold: 0.0, xp: 0.0 },
                ))
                .with_children(|p| {
                    p.spawn((
                        Mesh3d(a.sphere.clone()),
                        MeshMaterial3d(body.clone()),
                        Transform::from_xyz(0.0, 4.5, 0.0).with_scale(Vec3::new(5.0, 3.0, 7.0)),
                    ));
                    p.spawn((
                        Mesh3d(a.sphere.clone()),
                        MeshMaterial3d(glow.clone()),
                        Transform::from_xyz(0.0, 7.0, 0.0).with_scale(Vec3::splat(1.6)),
                    ));
                    p.spawn((
                        Mesh3d(a.torus.clone()),
                        MeshMaterial3d(glow.clone()),
                        Transform::from_xyz(0.0, 4.5, 0.0).with_scale(Vec3::new(8.0, 3.0, 8.0)),
                    ));
                });
        }
    }
}
