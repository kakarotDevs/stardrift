//! STARDRIFT: Bounty Lanes. A three-lane MOBA prototype in Bevy.
//! See GAME_DESIGN.md for the design and how it maps onto League of Legends.

mod ai;
mod camera;
mod combat;
mod components;
mod hero;
mod hud;
mod jungle;
mod map;
mod minions;
mod theme;

use bevy::prelude::*;
use components::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "STARDRIFT: Bounty Lanes".into(),
                resolution: (1600.0_f32, 900.0_f32).into(),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::srgb(0.005, 0.005, 0.02)))
        .insert_resource(AmbientLight {
            color: Color::srgb(0.6, 0.65, 0.95),
            brightness: 350.0,
            ..default()
        })
        .init_state::<GameState>()
        .add_event::<DamageEvent>()
        .add_event::<DeathEvent>()
        .add_event::<Announce>()
        .init_resource::<MatchStats>()
        .init_resource::<TeamBuffs>()
        .init_resource::<DepotRespawns>()
        .configure_sets(
            Update,
            (
                GameSet::Input,
                GameSet::Ai,
                GameSet::Movement,
                GameSet::Combat,
                GameSet::Resolve,
                GameSet::Post,
            )
                .chain()
                .run_if(in_state(GameState::Playing)),
        )
        .add_plugins((
            map::MapPlugin,
            camera::CameraPlugin,
            combat::CombatPlugin,
            hero::HeroPlugin,
            minions::MinionPlugin,
            jungle::JunglePlugin,
            ai::AiPlugin,
            hud::HudPlugin,
        ))
        .run();
}
