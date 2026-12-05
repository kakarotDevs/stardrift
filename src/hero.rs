//! Heroes: player controls, abilities, Flux/Surge, leveling, shop, respawn.

use crate::{
    ai::BotBrain,
    camera::CursorWorld,
    combat::{spawn_ring, spawn_skillshot},
    components::*,
    map::{fountain, GameAssets, DOCK_RADIUS},
    theme::*,
};
use bevy::prelude::*;

pub struct HeroPlugin;

impl Plugin for HeroPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                (player_input, shop).in_set(GameSet::Input),
                player_controller.in_set(GameSet::Ai),
                hero_dash.in_set(GameSet::Movement),
                (on_hero_death, rewards, hero_tick, hero_stats, hero_respawn, hero_visuals)
                    .chain()
                    .in_set(GameSet::Post),
            ),
        );
    }
}

#[derive(Component, Default, Clone, Copy, PartialEq)]
pub enum PlayerOrder {
    #[default]
    Idle,
    Move(Vec3),
    Attack(Entity),
}

/// Remaining cooldowns (seconds) and the cooldown multiplier.
#[derive(Component)]
pub struct Abilities {
    pub q: f32,
    pub w: f32,
    pub e: f32,
    pub cd_mult: f32,
}

/// Seconds of Surge remaining.
#[derive(Component, Default)]
pub struct Surge(pub f32);

impl Surge {
    pub fn active(&self) -> bool {
        self.0 > 0.0
    }
}

#[derive(Component)]
pub struct Charging;

#[derive(Component)]
pub struct Dash {
    pub dir: Vec3,
    pub remaining: f32,
}

#[derive(Component)]
pub struct Gold(pub f32);

#[derive(Component, Default)]
pub struct Loadout {
    pub items: Vec<&'static str>,
    pub dmg: f32,
    pub hp: f32,
    pub speed: f32,
    pub haste: u32,
}

#[derive(Component, Default)]
pub struct HeroBuffs {
    pub heat: f32,
}

#[derive(Component)]
pub struct HeroVisuals {
    pub surge: Entity,
    pub charge: Entity,
}

#[derive(Component)]
pub struct BaseStats {
    pub hp: f32,
    pub hp_lvl: f32,
    pub dmg: f32,
    pub dmg_lvl: f32,
    pub speed: f32,
    pub attack_cd: f32,
}

pub const ABILITY_NAMES: [&str; 5] = ["Flux Bolt", "Jet Dash", "Shockwave", "Surge", "Charge"];
pub const Q_CD: f32 = 5.0;
pub const W_CD: f32 = 10.0;
pub const E_CD: f32 = 8.0;
pub const SHOCKWAVE_RADIUS: f32 = 7.5;

pub fn bolt_damage(level: u32) -> f32 {
    80.0 + 18.0 * level as f32
}
pub fn shockwave_damage(level: u32) -> f32 {
    60.0 + 14.0 * level as f32
}

pub struct ShopItem {
    pub name: &'static str,
    pub desc: &'static str,
    pub cost: f32,
}

pub const SHOP: [ShopItem; 4] = [
    ShopItem { name: "Blaster Mod", desc: "+18 damage", cost: 400.0 },
    ShopItem { name: "Armor Plating", desc: "+180 HP", cost: 400.0 },
    ShopItem { name: "Thruster Boots", desc: "+1.8 speed", cost: 350.0 },
    ShopItem { name: "Flux Capacitor", desc: "-12% cooldowns", cost: 450.0 },
];

pub fn spawn_heroes(commands: &mut Commands, a: &GameAssets) {
    let p = spawn_hero(
        commands,
        a,
        Team::Drifters,
        "Vega Rook",
        BaseStats { hp: 650.0, hp_lvl: 85.0, dmg: 55.0, dmg_lvl: 4.0, speed: 9.0, attack_cd: 0.8 },
    );
    commands.entity(p).insert((Player, PlayerOrder::default(), Gold(500.0)));

    let b = spawn_hero(
        commands,
        a,
        Team::Syndicate,
        "Redline Voss",
        BaseStats { hp: 700.0, hp_lvl: 80.0, dmg: 50.0, dmg_lvl: 3.5, speed: 8.5, attack_cd: 0.85 },
    );
    commands.entity(b).insert((Bot, BotBrain::default()));
}

fn spawn_hero(commands: &mut Commands, a: &GameAssets, team: Team, name: &'static str, stats: BaseStats) -> Entity {
    let pos = fountain(team) + Vec3::Y * 1.3;
    let id = commands
        .spawn((
            MatchEntity,
            Unit,
            team,
            Name::new(name),
            Hero::new(name),
            Health::new(stats.hp),
            Regen(3.0),
            Radius(0.8),
            BarHeight(1.6),
            Attacker { damage: stats.dmg, range: 7.0, cooldown: stats.attack_cd, timer: 0.0, ranged: true },
            AttackTarget::default(),
            MoveGoal::default(),
            MoveSpeed(stats.speed),
        ))
        .insert((
            Flux { current: 0.0, max: 100.0 },
            Abilities { q: 0.0, w: 0.0, e: 0.0, cd_mult: 1.0 },
            Surge(0.0),
            HeroBuffs::default(),
            Loadout::default(),
            stats,
            DamageMult(1.0),
            Bounty { gold: 300.0, xp: 150.0 },
            Mesh3d(a.capsule.clone()),
            MeshMaterial3d(a.m(&format!("{}_hero", team.key()))),
            Transform::from_translation(pos).with_scale(Vec3::splat(1.3)),
            Visibility::default(),
        ))
        .id();

    let surge = commands
        .spawn((
            Mesh3d(a.sphere.clone()),
            MeshMaterial3d(a.m("surge_aura")),
            Transform::from_scale(Vec3::new(1.3, 1.6, 1.3)),
            Visibility::Hidden,
        ))
        .id();
    let charge = commands
        .spawn((
            Mesh3d(a.sphere.clone()),
            MeshMaterial3d(a.m("charge_aura")),
            Transform::from_scale(Vec3::new(1.1, 1.4, 1.1)),
            Visibility::Hidden,
        ))
        .id();
    // Blaster held forward, and a glowing visor so facing reads clearly.
    let gun = commands
        .spawn((
            Mesh3d(a.cube.clone()),
            MeshMaterial3d(a.m("gun")),
            Transform::from_xyz(0.35, 0.1, -0.55).with_scale(Vec3::new(0.15, 0.15, 0.7)),
        ))
        .id();
    let visor = commands
        .spawn((
            Mesh3d(a.cube.clone()),
            MeshMaterial3d(a.m(&format!("{}_glow", team.key()))),
            Transform::from_xyz(0.0, 0.55, -0.42).with_scale(Vec3::new(0.6, 0.12, 0.1)),
        ))
        .id();
    commands
        .entity(id)
        .add_children(&[surge, charge, gun, visor])
        .insert(HeroVisuals { surge, charge });
    id
}

fn hostile_to_player(team: Team) -> bool {
    team != Team::Drifters
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn player_input(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    cursor: Res<CursorWorld>,
    assets: Res<GameAssets>,
    mut player: Query<
        (
            Entity,
            &Transform,
            &Hero,
            &mut PlayerOrder,
            &mut AttackTarget,
            &mut Abilities,
            &mut Flux,
            &mut Surge,
            &DamageMult,
            Has<Charging>,
        ),
        (With<Player>, With<Unit>),
    >,
    units: Query<(Entity, &Transform, &Team, Option<&Radius>, Has<Invulnerable>), (With<Unit>, Without<Player>)>,
    mut dmg: EventWriter<DamageEvent>,
    mut announce: EventWriter<Announce>,
) {
    let Ok((me, tf, hero, mut order, mut target, mut ab, mut flux, mut surge, mult, charging)) = player.single_mut()
    else {
        return;
    };
    let pos = tf.translation;
    let cd_scale = ab.cd_mult;
    let mut cancel_charge = false;

    if mouse.just_pressed(MouseButton::Right) {
        if let Some(p) = cursor.0 {
            let picked = units
                .iter()
                .filter(|(_, _, t, _, inv)| hostile_to_player(**t) && !inv)
                .map(|(e, utf, _, r, _)| (e, flat_dist(utf.translation, p) - r.map_or(0.5, |r| r.0)))
                .filter(|(_, d)| *d < 1.2)
                .min_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((e, _)) = picked {
                *order = PlayerOrder::Attack(e);
                target.0 = Some(e);
                spawn_ring(&mut commands, &assets, p, "shockwave_red", 1.6, 0.4, 0.3);
            } else {
                *order = PlayerOrder::Move(p);
                target.0 = None;
                spawn_ring(&mut commands, &assets, p, "click", 1.2, 0.3, 0.3);
            }
            cancel_charge = true;
        }
    }

    if keys.just_pressed(KeyCode::KeyS) {
        *order = PlayerOrder::Idle;
        target.0 = None;
    }

    let aim = cursor.0.and_then(|c| flat_dir(pos, c));

    if keys.just_pressed(KeyCode::KeyQ) && ab.q <= 0.0 {
        if let Some(dir) = aim {
            spawn_skillshot(
                &mut commands,
                &assets,
                pos.with_y(1.3) + dir,
                dir,
                bolt_damage(hero.level) * mult.0,
                me,
                Team::Drifters,
                "flux_bolt",
            );
            ab.q = Q_CD * cd_scale;
            cancel_charge = true;
        }
    }

    if keys.just_pressed(KeyCode::KeyW) && ab.w <= 0.0 {
        if let Some(dir) = aim {
            commands.entity(me).insert(Dash { dir, remaining: 11.0 });
            *order = PlayerOrder::Idle;
            target.0 = None;
            ab.w = W_CD * cd_scale;
            cancel_charge = true;
        }
    }

    if keys.just_pressed(KeyCode::KeyE) && ab.e <= 0.0 {
        let damage = shockwave_damage(hero.level) * mult.0;
        for (e, utf, t, r, inv) in &units {
            if hostile_to_player(*t) && !inv && flat_dist(utf.translation, pos) < SHOCKWAVE_RADIUS + r.map_or(0.5, |r| r.0) {
                dmg.write(DamageEvent { target: e, amount: damage, source: Some(me), team: Team::Drifters });
                flux.add(6.0);
            }
        }
        spawn_ring(&mut commands, &assets, pos, "shockwave", 1.0, SHOCKWAVE_RADIUS, 0.3);
        ab.e = E_CD * cd_scale;
        cancel_charge = true;
    }

    if keys.just_pressed(KeyCode::KeyR) {
        if flux.full() && !surge.active() {
            surge.0 = 10.0;
            flux.current = 0.0;
            announce.write(Announce(format!("{} unleashes SURGE!", hero.name), GOLD));
            spawn_ring(&mut commands, &assets, pos, "gold_glow", 1.0, 10.0, 0.5);
        } else if !surge.active() {
            announce.write(Announce("Surge needs full Flux. Land hits or hold F to charge.".into(), DIM));
        }
    }

    if keys.just_pressed(KeyCode::KeyF) && !surge.active() {
        commands.entity(me).insert(Charging);
        *order = PlayerOrder::Idle;
        target.0 = None;
    }
    if (keys.just_released(KeyCode::KeyF) || cancel_charge) && charging {
        commands.entity(me).remove::<Charging>();
    }
}

#[allow(clippy::type_complexity)]
fn player_controller(
    mut player: Query<
        (&Transform, &Attacker, &Radius, &mut PlayerOrder, &mut AttackTarget, &mut MoveGoal, Has<Charging>, Has<Dash>),
        (With<Player>, With<Unit>),
    >,
    units: Query<(Entity, &Transform, &Team, Option<&Radius>, Has<Invulnerable>), (With<Unit>, Without<Player>)>,
) {
    let Ok((tf, atk, rad, mut order, mut target, mut goal, charging, dashing)) = player.single_mut() else {
        return;
    };
    let pos = tf.translation;
    if charging || dashing {
        goal.0 = None;
        return;
    }
    let in_reach = |e: Entity| -> Option<(Vec3, bool)> {
        units.get(e).ok().filter(|u| !u.4).map(|(_, utf, _, r, _)| {
            let reach = atk.range + rad.0 + r.map_or(0.5, |r| r.0);
            (utf.translation, flat_dist(utf.translation, pos) <= reach)
        })
    };

    match *order {
        PlayerOrder::Attack(e) => match in_reach(e) {
            Some((p, close)) => {
                target.0 = Some(e);
                goal.0 = if close { None } else { Some(p) };
            }
            None => {
                *order = PlayerOrder::Idle;
                target.0 = None;
                goal.0 = None;
            }
        },
        PlayerOrder::Move(p) => {
            goal.0 = Some(p);
            target.0 = None;
            if flat_dist(pos, p) < 0.3 {
                *order = PlayerOrder::Idle;
                goal.0 = None;
            }
        }
        PlayerOrder::Idle => {
            goal.0 = None;
            // Keep shooting a target in range, otherwise pick the closest
            // enemy (not neutral outlaws, they must be right-clicked).
            if let Some(t) = target.0 {
                if !in_reach(t).is_some_and(|(_, close)| close) {
                    target.0 = None;
                }
            }
            if target.0.is_none() {
                target.0 = units
                    .iter()
                    .filter(|(_, _, t, _, inv)| **t == Team::Syndicate && !inv)
                    .map(|(e, utf, _, r, _)| (e, flat_dist(utf.translation, pos) - r.map_or(0.5, |r| r.0)))
                    .filter(|(_, d)| *d <= atk.range + rad.0)
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                    .map(|(e, _)| e);
            }
        }
    }
}

fn hero_dash(mut commands: Commands, time: Res<Time>, mut q: Query<(Entity, &mut Transform, &mut Dash)>) {
    for (e, mut tf, mut dash) in &mut q {
        let step = (70.0 * time.delta_secs()).min(dash.remaining);
        tf.translation += dash.dir * step;
        tf.translation.x = tf.translation.x.clamp(-98.0, 98.0);
        tf.translation.z = tf.translation.z.clamp(-98.0, 98.0);
        dash.remaining -= step;
        if dash.remaining <= 0.0 {
            commands.entity(e).remove::<Dash>();
        }
    }
}

fn shop(
    keys: Res<ButtonInput<KeyCode>>,
    mut player: Query<(&Transform, &Team, &mut Gold, &mut Loadout), (With<Player>, With<Unit>)>,
    mut announce: EventWriter<Announce>,
) {
    let Ok((tf, team, mut gold, mut loadout)) = player.single_mut() else { return };
    let keys_map = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4];
    for (i, key) in keys_map.iter().enumerate() {
        if !keys.just_pressed(*key) {
            continue;
        }
        let item = &SHOP[i];
        if flat_dist(tf.translation, fountain(*team)) > DOCK_RADIUS {
            announce.write(Announce("Return to your Dock Pad to shop.".into(), DIM));
        } else if gold.0 < item.cost {
            announce.write(Announce(format!("Not enough gold for {} ({}g).", item.name, item.cost), DIM));
        } else {
            gold.0 -= item.cost;
            loadout.items.push(item.name);
            match i {
                0 => loadout.dmg += 18.0,
                1 => loadout.hp += 180.0,
                2 => loadout.speed += 1.8,
                _ => loadout.haste += 1,
            }
            announce.write(Announce(format!("Bought {} ({}).", item.name, item.desc), GOLD));
        }
    }
}

#[allow(clippy::type_complexity)]
fn on_hero_death(
    mut commands: Commands,
    mut deaths: EventReader<DeathEvent>,
    mut heroes: Query<(&mut Hero, &mut Visibility, &mut AttackTarget, &mut MoveGoal, Option<&mut PlayerOrder>, &mut Surge)>,
    mut stats: ResMut<MatchStats>,
    mut announce: EventWriter<Announce>,
) {
    for ev in deaths.read().filter(|ev| ev.hero) {
        let Ok((mut hero, mut vis, mut target, mut goal, order, mut surge)) = heroes.get_mut(ev.entity) else {
            continue;
        };
        hero.deaths += 1;
        hero.respawn = Some(5.0 + 2.5 * hero.level as f32);
        *vis = Visibility::Hidden;
        target.0 = None;
        goal.0 = None;
        surge.0 = 0.0;
        if let Some(mut o) = order {
            *o = PlayerOrder::Idle;
        }
        let victim = hero.name;
        commands.entity(ev.entity).remove::<(Charging, Dash)>();

        let killer_team = ev.killer_team.unwrap_or(ev.team.opponent());
        if killer_team.idx() < 2 {
            stats.kills[killer_team.idx()] += 1;
        }
        let killer_name = ev.killer.and_then(|k| heroes.get_mut(k).ok()).map(|(mut h, ..)| {
            h.kills += 1;
            h.name
        });
        let first = stats.kills[0] + stats.kills[1] == 1;
        let msg = match killer_name {
            Some(k) => format!("{k} took down {victim}!"),
            None => format!("{victim} was shot down by the {}.", killer_team.name()),
        };
        let msg = if first { format!("FIRST BLOOD! {msg}") } else { msg };
        announce.write(Announce(msg, team_color(killer_team)));
    }
}

#[allow(clippy::type_complexity)]
fn rewards(
    mut deaths: EventReader<DeathEvent>,
    mut team_buffs: ResMut<TeamBuffs>,
    mut heroes: Query<(Entity, &Transform, &Team, &mut Hero, &mut HeroBuffs, &mut Flux, Option<&mut Gold>, Has<Unit>)>,
    mut announce: EventWriter<Announce>,
) {
    for ev in deaths.read() {
        if let Some(b) = ev.bounty {
            if let Some(k) = ev.killer {
                if let Ok((.., Some(mut gold), _)) = heroes.get_mut(k) {
                    gold.0 += b.gold;
                }
            }
            for (_, tf, team, mut hero, _, _, _, alive) in &mut heroes {
                if alive && *team != ev.team && flat_dist(tf.translation, ev.pos) < 28.0 {
                    hero.xp += b.xp;
                }
            }
        }

        if ev.structure.is_some() && ev.killer_team == Some(Team::Drifters) {
            for (.., gold, _) in &mut heroes {
                if let Some(mut g) = gold {
                    g.0 += 125.0;
                }
            }
        }

        let Some(reward) = ev.reward else { continue };
        let Some(kt) = ev.killer_team.filter(|t| t.idx() < 2) else { continue };
        match reward {
            NeutralReward::Heat => {
                if let Some(Ok((_, _, _, hero, mut buffs, ..))) = ev.killer.map(|k| heroes.get_mut(k)) {
                    buffs.heat = 60.0;
                    announce.write(Announce(
                        format!("{} cashed the MOST WANTED bounty! Bounty Heat: +25% damage.", hero.name),
                        GOLD,
                    ));
                }
            }
            NeutralReward::Overdrive => {
                team_buffs.overdrive[kt.idx()] = 90.0;
                for (_, _, team, _, _, mut flux, ..) in &mut heroes {
                    if *team == kt {
                        flux.current = flux.max;
                    }
                }
                announce.write(Announce(
                    format!("The {} slew the Void Leviathan! OVERDRIVE: empowered drones + full Flux.", kt.name()),
                    VOID,
                ));
            }
            NeutralReward::WarlordMark => {
                team_buffs.warlord[kt.idx()] = 90.0;
                announce.write(Announce(
                    format!("The {} defeated the Iron Warlord! Warlord's Mark: +30% hero damage.", kt.name()),
                    OUTLAW,
                ));
            }
        }
    }
}

#[allow(clippy::type_complexity)]
fn hero_tick(
    time: Res<Time>,
    mut heroes: Query<(
        &Transform,
        &Team,
        &mut Hero,
        &mut Health,
        &mut Abilities,
        &mut Flux,
        &mut Surge,
        &mut HeroBuffs,
        Option<&mut Gold>,
        Has<Charging>,
        Has<Unit>,
        Has<Player>,
    )>,
    mut announce: EventWriter<Announce>,
) {
    let dt = time.delta_secs();
    for (tf, team, mut hero, mut hp, mut ab, mut flux, mut surge, mut buffs, gold, charging, alive, is_player) in
        &mut heroes
    {
        ab.q = (ab.q - dt).max(0.0);
        ab.w = (ab.w - dt).max(0.0);
        ab.e = (ab.e - dt).max(0.0);
        surge.0 = (surge.0 - dt).max(0.0);
        buffs.heat = (buffs.heat - dt).max(0.0);
        if let Some(mut g) = gold {
            g.0 += 2.0 * dt;
        }
        if !alive {
            continue;
        }
        if charging {
            flux.add(30.0 * dt);
        }
        if flat_dist(tf.translation, fountain(*team)) < DOCK_RADIUS {
            hp.current = (hp.current + hp.max * 0.12 * dt).min(hp.max);
        }
        while hero.level < 18 && hero.xp >= hero.xp_to_next() {
            hero.xp -= hero.xp_to_next();
            hero.level += 1;
            if is_player {
                announce.write(Announce(format!("Level up! {} is now level {}.", hero.name, hero.level), FLUX));
            }
        }
    }
}

#[allow(clippy::type_complexity)]
fn hero_stats(
    team_buffs: Res<TeamBuffs>,
    mut q: Query<(
        &Hero,
        &Team,
        &BaseStats,
        &Loadout,
        &Surge,
        &HeroBuffs,
        &mut Health,
        &mut Attacker,
        &mut MoveSpeed,
        &mut DamageMult,
        &mut Abilities,
        &mut Regen,
        &mut Bounty,
    )>,
) {
    for (hero, team, base, loadout, surge, buffs, mut hp, mut atk, mut speed, mut mult, mut ab, mut regen, mut bounty) in
        &mut q
    {
        let lvl = (hero.level - 1) as f32;
        let max = base.hp + base.hp_lvl * lvl + loadout.hp;
        if (max - hp.max).abs() > f32::EPSILON {
            if hp.current > 0.0 {
                hp.current += max - hp.max;
            }
            hp.max = max;
        }
        let surging = surge.active();
        let warlord = team_buffs.warlord(*team);
        atk.damage = base.dmg + base.dmg_lvl * lvl + loadout.dmg;
        atk.cooldown = base.attack_cd * if surging { 0.7 } else { 1.0 };
        speed.0 = (base.speed + loadout.speed) * if surging { 1.25 } else { 1.0 };
        mult.0 = (if surging { 1.5 } else { 1.0 })
            * (if warlord { 1.3 } else { 1.0 })
            * (if buffs.heat > 0.0 { 1.25 } else { 1.0 });
        ab.cd_mult = 0.88f32.powi(loadout.haste as i32) * if surging { 0.5 } else { 1.0 };
        regen.0 = 3.0 + 0.5 * hero.level as f32 + if warlord { 10.0 } else { 0.0 };
        bounty.gold = 300.0;
        bounty.xp = 120.0 + 30.0 * hero.level as f32;
    }
}

#[allow(clippy::type_complexity)]
fn hero_respawn(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<
        (Entity, &mut Hero, &mut Transform, &mut Health, &mut Visibility, &mut Flux, &Team, Has<Player>),
        Without<Unit>,
    >,
    mut announce: EventWriter<Announce>,
) {
    for (e, mut hero, mut tf, mut hp, mut vis, mut flux, team, is_player) in &mut q {
        let Some(t) = hero.respawn else { continue };
        let t = t - time.delta_secs();
        if t > 0.0 {
            hero.respawn = Some(t);
            continue;
        }
        hero.respawn = None;
        tf.translation = fountain(*team) + Vec3::Y * 1.3;
        hp.current = hp.max;
        flux.current = 0.0;
        *vis = Visibility::Inherited;
        commands.entity(e).insert(Unit);
        if is_player {
            commands.entity(e).insert(PlayerOrder::Idle);
            announce.write(Announce(format!("{} is back in the fight.", hero.name), DRIFTER));
        }
    }
}

fn hero_visuals(
    heroes: Query<(&HeroVisuals, &Surge, Has<Charging>)>,
    mut vis: Query<&mut Visibility, Without<Hero>>,
) {
    for (v, surge, charging) in &heroes {
        if let Ok(mut s) = vis.get_mut(v.surge) {
            *s = if surge.active() { Visibility::Inherited } else { Visibility::Hidden };
        }
        if let Ok(mut c) = vis.get_mut(v.charge) {
            *c = if charging { Visibility::Inherited } else { Visibility::Hidden };
        }
    }
}
