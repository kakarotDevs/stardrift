//! Redline Voss, the Syndicate's bot-controlled hero. He holds mid behind his
//! drones, refuses to dive relays, pokes with a bolt, and retreats to heal.

use crate::{
    combat::{spawn_ring, spawn_skillshot},
    components::*,
    hero::{bolt_damage, shockwave_damage, Abilities, Surge, SHOCKWAVE_RADIUS},
    map::{fountain, path_for, point_along, GameAssets},
    minions::Minion,
    theme::*,
};
use bevy::prelude::*;

pub struct AiPlugin;

impl Plugin for AiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, bot_brain.in_set(GameSet::Ai));
    }
}

#[derive(Component, Default)]
pub struct BotBrain {
    pub retreating: bool,
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn bot_brain(
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut bot: Query<
        (
            Entity,
            &Transform,
            &Team,
            &Health,
            &Hero,
            &Attacker,
            &Radius,
            &DamageMult,
            &mut AttackTarget,
            &mut MoveGoal,
            &mut Abilities,
            &mut Flux,
            &mut Surge,
            &mut BotBrain,
        ),
        (With<Bot>, With<Unit>),
    >,
    units: Query<
        (Entity, &Transform, &Team, Option<&Radius>, Has<Hero>, Option<&Structure>, Has<Invulnerable>, Option<&Minion>),
        (With<Unit>, Without<Bot>),
    >,
    mut dmg: EventWriter<DamageEvent>,
    mut announce: EventWriter<Announce>,
) {
    let Ok((me, tf, team, hp, hero, atk, rad, mult, mut target, mut goal, mut ab, mut flux, mut surge, mut brain)) =
        bot.single_mut()
    else {
        return;
    };
    let pos = tf.translation;
    let team = *team;
    let enemy = team.opponent();

    if hp.frac() < 0.3 {
        brain.retreating = true;
    }
    if brain.retreating {
        target.0 = None;
        goal.0 = Some(fountain(team));
        if hp.frac() > 0.95 {
            brain.retreating = false;
        }
        return;
    }

    let towers: Vec<Vec3> = units
        .iter()
        .filter(|u| *u.2 == enemy && u.5.is_some_and(|s| s.kind != StructureKind::Depot))
        .map(|u| u.1.translation)
        .collect();
    let allies: Vec<(Vec3, Option<Lane>)> = units
        .iter()
        .filter(|u| *u.2 == team && u.7.is_some())
        .map(|u| (u.1.translation, u.7.map(|m| m.lane)))
        .collect();
    // A spot is safe if no enemy tower covers it, or our drones are tanking that tower.
    let safe = |p: Vec3| {
        towers
            .iter()
            .all(|t| flat_dist(*t, p) > 15.5 || allies.iter().any(|(m, _)| flat_dist(*m, *t) < 13.0))
    };

    // Hold just behind the most advanced friendly drone in mid.
    let enemy_base = fountain(enemy);
    let hold = allies
        .iter()
        .filter(|(_, l)| *l == Some(Lane::Mid))
        .min_by(|a, b| flat_dist(a.0, enemy_base).total_cmp(&flat_dist(b.0, enemy_base)))
        .map(|(p, _)| *p + flat_dir(*p, fountain(team)).unwrap_or(Vec3::ZERO) * 5.0)
        .unwrap_or_else(|| point_along(&path_for(team, Lane::Mid), 0.34));

    let player = units.iter().find(|u| u.4 && *u.2 == enemy).map(|u| (u.0, u.1.translation));

    // Pick a target: prefer the enemy hero when healthy, otherwise drones,
    // and structures only while our drones are there to tank.
    let mut best: Option<(Entity, f32)> = None;
    for (e, utf, t, _, is_hero, structure, inv, _) in &units {
        if *t != enemy || inv {
            continue;
        }
        let p = utf.translation;
        let mut d = flat_dist(p, pos);
        if d > 12.0 || !safe(p) {
            continue;
        }
        if is_hero {
            if hp.frac() < 0.5 {
                continue;
            }
            d -= 4.0;
        }
        if structure.is_some() {
            if !allies.iter().any(|(m, _)| flat_dist(*m, p) < 14.0) {
                continue;
            }
            d += 6.0;
        }
        if best.is_none_or(|b| d < b.1) {
            best = Some((e, d));
        }
    }
    target.0 = best.map(|b| b.0);

    goal.0 = match target.0.and_then(|t| units.get(t).ok()) {
        Some((_, ttf, _, tr, ..)) => {
            let reach = atk.range + rad.0 + tr.map_or(0.5, |r| r.0);
            (flat_dist(pos, ttf.translation) > reach).then_some(ttf.translation)
        }
        None => Some(hold),
    };
    if !safe(pos) {
        target.0 = None;
        goal.0 = Some(hold);
    }

    // Abilities.
    if let Some((_, ppos)) = player {
        let d = flat_dist(pos, ppos);
        if ab.q <= 0.0 && d < 19.0 && safe(ppos) {
            if let Some(dir) = flat_dir(pos, ppos) {
                spawn_skillshot(&mut commands, &assets, pos.with_y(1.3) + dir, dir, bolt_damage(hero.level) * mult.0, me, team, "red_bolt");
                ab.q = 7.0 * ab.cd_mult;
            }
        }
        if flux.full() && !surge.active() && d < 12.0 {
            surge.0 = 10.0;
            flux.current = 0.0;
            announce.write(Announce(format!("{} SURGES! Watch out.", hero.name), SYNDICATE));
        }
    }
    if ab.e <= 0.0 {
        let near: Vec<Entity> = units
            .iter()
            .filter(|u| *u.2 == enemy && u.5.is_none() && flat_dist(u.1.translation, pos) < SHOCKWAVE_RADIUS)
            .map(|u| u.0)
            .collect();
        if near.len() >= 3 {
            for e in near {
                dmg.write(DamageEvent { target: e, amount: shockwave_damage(hero.level) * mult.0, source: Some(me), team });
            }
            spawn_ring(&mut commands, &assets, pos, "shockwave_red", 1.0, SHOCKWAVE_RADIUS, 0.3);
            ab.e = 10.0 * ab.cd_mult;
        }
    }
}
