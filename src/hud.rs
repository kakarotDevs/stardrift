//! HUD: hero panel, ability bar, kill feed, shop, minimap, end screen.

use crate::{
    components::*,
    hero::{Abilities, Charging, Gold, HeroBuffs, Loadout, Surge, ABILITY_NAMES, SHOP},
    map::{fountain, DOCK_RADIUS, MAP_HALF},
    theme::*,
};
use bevy::prelude::*;

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_hud)
            .add_systems(
                Update,
                (hud_text, hud_bars, hud_slots, minimap_spawn_dots, minimap_update)
                    .run_if(not(in_state(GameState::Loading))),
            )
            .add_systems(Update, (hud_announce, fade_announcements))
            .add_systems(Update, restart.run_if(in_state(GameState::GameOver)))
            .add_systems(OnEnter(GameState::GameOver), show_game_over)
            .add_systems(OnEnter(GameState::Loading), hide_game_over);
    }
}

#[derive(Component, Clone, Copy, PartialEq)]
enum HudText {
    TopLeft,
    Stats,
    Hp,
    Flux,
    Ability(usize),
    Buffs,
    Shop,
    Respawn,
    GameOverTitle,
    GameOverSub,
}

#[derive(Component, Clone, Copy)]
enum HudBar {
    Hp,
    Flux,
    Xp,
}

#[derive(Component)]
struct AbilitySlot(usize);

#[derive(Component)]
struct GameOverRoot;

#[derive(Component)]
struct AnnounceFeed;

#[derive(Component)]
struct Fading(f32);

#[derive(Component)]
struct Minimap;

#[derive(Component)]
struct MinimapDot {
    unit: Entity,
    size: f32,
}

/// Marks world units that already have a minimap dot.
#[derive(Component)]
struct HasDot;

const MINIMAP: f32 = 220.0;
const PANEL_BG: Color = Color::srgba(0.02, 0.03, 0.07, 0.86);

fn text(commands: &mut Commands, s: &str, size: f32, color: Color, field: Option<HudText>) -> Entity {
    let mut e = commands.spawn((Text::new(s), TextFont { font_size: size, ..default() }, TextColor(color)));
    if let Some(f) = field {
        e.insert(f);
    }
    e.id()
}

fn bar(commands: &mut Commands, kind: HudBar, fill: Color, height: f32, label: Option<HudText>) -> Entity {
    let bg = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(height),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.1, 0.1, 0.15, 0.9)),
        ))
        .id();
    let fill = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            BackgroundColor(fill),
            kind,
        ))
        .id();
    commands.entity(bg).add_child(fill);
    if let Some(l) = label {
        let t = text(commands, "", (height - 4.0).max(10.0), Color::WHITE, Some(l));
        commands.entity(bg).add_child(t);
    }
    bg
}

fn setup_hud(mut commands: Commands) {
    // Top-left: clock and score.
    let tl = text(&mut commands, "", 20.0, TEXT, Some(HudText::TopLeft));
    commands.entity(tl).insert(Node {
        position_type: PositionType::Absolute,
        left: Val::Px(16.0),
        top: Val::Px(12.0),
        ..default()
    });

    // Top-center: announcement feed.
    commands.spawn((
        AnnounceFeed,
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(12.0),
            left: Val::Percent(25.0),
            width: Val::Percent(50.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: Val::Px(4.0),
            ..default()
        },
    ));

    // Bottom-center: hero panel.
    let panel = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(14.0),
                left: Val::Percent(50.0),
                margin: UiRect { left: Val::Px(-340.0), ..default() },
                width: Val::Px(680.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(Val::Px(10.0)),
                row_gap: Val::Px(6.0),
                border: UiRect::all(Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(PANEL_BG),
            BorderColor(DRIFTER.with_alpha(0.5)),
        ))
        .id();
    let stats = text(&mut commands, "", 17.0, GOLD, Some(HudText::Stats));
    let hp = bar(&mut commands, HudBar::Hp, Color::srgb(0.2, 0.85, 0.45), 20.0, Some(HudText::Hp));
    let fx = bar(&mut commands, HudBar::Flux, FLUX, 16.0, Some(HudText::Flux));
    let xp = bar(&mut commands, HudBar::Xp, Color::srgb(0.7, 0.5, 1.0), 5.0, None);
    let row = commands
        .spawn(Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(8.0), ..default() })
        .id();
    for i in 0..5 {
        let slot = commands
            .spawn((
                Node {
                    width: Val::Px(124.0),
                    height: Val::Px(52.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: UiRect::all(Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.1, 0.12, 0.2, 0.9)),
                BorderColor(DIM),
                AbilitySlot(i),
            ))
            .id();
        let t = text(&mut commands, "", 14.0, Color::WHITE, Some(HudText::Ability(i)));
        commands.entity(slot).add_child(t);
        commands.entity(row).add_child(slot);
    }
    let buffs = text(&mut commands, "", 14.0, OUTLAW, Some(HudText::Buffs));
    commands.entity(panel).add_children(&[stats, hp, fx, xp, row, buffs]);

    // Right side: shop (only shown on the dock pad).
    let shop = text(&mut commands, "", 15.0, GOLD, Some(HudText::Shop));
    commands.entity(shop).insert((
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(16.0),
            top: Val::Px(60.0),
            padding: UiRect::all(Val::Px(10.0)),
            ..default()
        },
        BackgroundColor(PANEL_BG),
    ));

    // Center: respawn countdown.
    let respawn = text(&mut commands, "", 40.0, SYNDICATE, Some(HudText::Respawn));
    commands.entity(respawn).insert(Node {
        position_type: PositionType::Absolute,
        top: Val::Percent(40.0),
        left: Val::Percent(38.0),
        ..default()
    });

    // Bottom-left: controls.
    let help = text(
        &mut commands,
        "RMB  move / attack\nQ  Flux Bolt (skillshot)\nW  Jet Dash\nE  Shockwave\nR  Surge (needs full Flux)\nhold F  charge Flux\nS  stop     Y  camera lock\nSpace  center camera\n1-4  shop (on your Dock Pad)",
        13.0,
        DIM,
        None,
    );
    commands.entity(help).insert((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(14.0),
            bottom: Val::Px(14.0),
            padding: UiRect::all(Val::Px(8.0)),
            ..default()
        },
        BackgroundColor(PANEL_BG),
    ));

    // Bottom-right: minimap, with lane and river guides.
    let mm = commands
        .spawn((
            Minimap,
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(14.0),
                bottom: Val::Px(14.0),
                width: Val::Px(MINIMAP),
                height: Val::Px(MINIMAP),
                border: UiRect::all(Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.03, 0.06, 0.92)),
            BorderColor(DRIFTER.with_alpha(0.5)),
        ))
        .id();
    let guide = Color::srgba(0.3, 0.8, 1.0, 0.25);
    let river = Color::srgba(0.6, 0.3, 1.0, 0.35);
    let to_px = |v: f32| (v + MAP_HALF) / (2.0 * MAP_HALF) * MINIMAP;
    let mut guides = Vec::new();
    // Straight lane legs: (x0, z0, x1, z1) in world units.
    for (x0, z0, x1, z1) in [
        (-80.0, -80.0, -80.0, 80.0),
        (-80.0, -80.0, 80.0, -80.0),
        (-80.0, 80.0, 80.0, 80.0),
        (80.0, -80.0, 80.0, 80.0),
    ] {
        let (l, t) = (to_px(f32::min(x0, x1)) - 1.5, to_px(f32::min(z0, z1)) - 1.5);
        let (w, h) = (to_px(f32::max(x0, x1)) - to_px(f32::min(x0, x1)) + 3.0, to_px(f32::max(z0, z1)) - to_px(f32::min(z0, z1)) + 3.0);
        guides.push((l, t, w, h, guide));
    }
    for i in 0..=32 {
        let f = -80.0 + 160.0 * i as f32 / 32.0;
        guides.push((to_px(f) - 1.5, to_px(-f) - 1.5, 3.0, 3.0, guide)); // mid lane
        let g = -100.0 + 200.0 * i as f32 / 32.0;
        guides.push((to_px(g) - 2.5, to_px(g) - 2.5, 5.0, 5.0, river)); // river
    }
    for (l, t, w, h, c) in guides {
        let g = commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(l),
                    top: Val::Px(t),
                    width: Val::Px(w),
                    height: Val::Px(h),
                    ..default()
                },
                BackgroundColor(c),
            ))
            .id();
        commands.entity(mm).add_child(g);
    }

    // End screen.
    let over = commands
        .spawn((
            GameOverRoot,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: Val::Px(16.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.02, 0.7)),
            Visibility::Hidden,
            GlobalZIndex(10),
        ))
        .id();
    let title = text(&mut commands, "", 72.0, GOLD, Some(HudText::GameOverTitle));
    let sub = text(&mut commands, "", 22.0, TEXT, Some(HudText::GameOverSub));
    commands.entity(over).add_children(&[title, sub]);
}

fn fmt_time(t: f32) -> String {
    let s = t as u32;
    format!("{:02}:{:02}", s / 60, s % 60)
}

#[allow(clippy::type_complexity)]
fn hud_text(
    stats: Res<MatchStats>,
    team_buffs: Res<TeamBuffs>,
    player: Query<
        (&Hero, &Health, &Flux, &Abilities, &Surge, &HeroBuffs, &Gold, &Loadout, &Transform, Has<Unit>, Has<Charging>),
        With<Player>,
    >,
    bot: Query<&Hero, (With<Bot>, Without<Player>)>,
    mut texts: Query<(&HudText, &mut Text, &mut Visibility)>,
) {
    let Ok((hero, hp, flux, ab, surge, buffs, gold, loadout, tf, alive, charging)) = player.single() else {
        return;
    };
    let bot_line = bot
        .single()
        .map(|b| format!("Enemy: {} Lv {}  K/D {}/{}", b.name, b.level, b.kills, b.deaths))
        .unwrap_or_default();
    let in_dock = alive && flat_dist(tf.translation, fountain(Team::Drifters)) < DOCK_RADIUS;

    for (field, mut t, mut vis) in &mut texts {
        let mut show = true;
        t.0 = match *field {
            HudText::TopLeft => format!(
                "{}    DRIFTERS {}  vs  {} SYNDICATE\n{}",
                fmt_time(stats.time),
                stats.kills[0],
                stats.kills[1],
                bot_line
            ),
            HudText::Stats => {
                let items = if loadout.items.is_empty() { "none".to_string() } else { loadout.items.join(", ") };
                format!(
                    "{}   Lv {}   Gold {}   K/D {}/{}   Items: {}",
                    hero.name.to_uppercase(),
                    hero.level,
                    gold.0 as u32,
                    hero.kills,
                    hero.deaths,
                    items
                )
            }
            HudText::Hp => format!("{} / {}", hp.current.max(0.0) as u32, hp.max as u32),
            HudText::Flux => {
                if surge.active() {
                    format!("SURGING  {:.1}s", surge.0)
                } else if flux.full() {
                    "FLUX FULL - press R to SURGE".to_string()
                } else if charging {
                    format!("CHARGING...  {} / {}", flux.current as u32, flux.max as u32)
                } else {
                    format!("FLUX {} / {}", flux.current as u32, flux.max as u32)
                }
            }
            HudText::Ability(i) => {
                let key = ["Q", "W", "E", "R", "F"][i];
                let status = match i {
                    0 => cd_text(ab.q),
                    1 => cd_text(ab.w),
                    2 => cd_text(ab.e),
                    3 if surge.active() => format!("active {:.0}s", surge.0),
                    3 if flux.full() => "READY".to_string(),
                    3 => format!("{}%", (flux.current / flux.max * 100.0) as u32),
                    _ if charging => "charging".to_string(),
                    _ => "hold".to_string(),
                };
                format!("[{key}] {}\n{status}", ABILITY_NAMES[i])
            }
            HudText::Buffs => {
                let mut parts = Vec::new();
                if buffs.heat > 0.0 {
                    parts.push(format!("Bounty Heat {:.0}s", buffs.heat));
                }
                if team_buffs.overdrive(Team::Drifters) {
                    parts.push(format!("Overdrive {:.0}s", team_buffs.overdrive[0]));
                }
                if team_buffs.warlord(Team::Drifters) {
                    parts.push(format!("Warlord's Mark {:.0}s", team_buffs.warlord[0]));
                }
                if team_buffs.overdrive(Team::Syndicate) {
                    parts.push(format!("ENEMY Overdrive {:.0}s", team_buffs.overdrive[1]));
                }
                if team_buffs.warlord(Team::Syndicate) {
                    parts.push(format!("ENEMY Warlord's Mark {:.0}s", team_buffs.warlord[1]));
                }
                parts.join("   ")
            }
            HudText::Shop => {
                show = in_dock;
                let mut s = String::from("DOCK SHOP\n");
                for (i, item) in SHOP.iter().enumerate() {
                    s += &format!("[{}] {:<15} {:<15} {}g\n", i + 1, item.name, item.desc, item.cost as u32);
                }
                s
            }
            HudText::Respawn => {
                show = !alive;
                format!("RESPAWNING IN {}", hero.respawn.unwrap_or(0.0).ceil() as u32)
            }
            HudText::GameOverTitle | HudText::GameOverSub => continue,
        };
        *vis = if show { Visibility::Inherited } else { Visibility::Hidden };
    }
}

fn cd_text(cd: f32) -> String {
    if cd <= 0.0 { "ready".to_string() } else { format!("{cd:.1}s") }
}

fn hud_bars(player: Query<(&Health, &Flux, &Hero), With<Player>>, mut bars: Query<(&HudBar, &mut Node)>) {
    let Ok((hp, flux, hero)) = player.single() else { return };
    for (kind, mut node) in &mut bars {
        let f = match kind {
            HudBar::Hp => hp.frac(),
            HudBar::Flux => flux.current / flux.max,
            HudBar::Xp => {
                if hero.level >= 18 { 1.0 } else { hero.xp / hero.xp_to_next() }
            }
        };
        node.width = Val::Percent(f.clamp(0.0, 1.0) * 100.0);
    }
}

fn hud_slots(
    player: Query<(&Abilities, &Flux, &Surge, Has<Charging>, Has<Unit>), With<Player>>,
    mut slots: Query<(&AbilitySlot, &mut BackgroundColor, &mut BorderColor)>,
) {
    let Ok((ab, flux, surge, charging, alive)) = player.single() else { return };
    for (slot, mut bg, mut border) in &mut slots {
        let (ready, highlight) = match slot.0 {
            0 => (ab.q <= 0.0, false),
            1 => (ab.w <= 0.0, false),
            2 => (ab.e <= 0.0, false),
            3 => (flux.full() && !surge.active(), surge.active()),
            _ => (true, charging),
        };
        let ready = ready && alive;
        bg.0 = if highlight {
            GOLD.with_alpha(0.45)
        } else if ready {
            Color::srgba(0.1, 0.25, 0.4, 0.95)
        } else {
            Color::srgba(0.08, 0.08, 0.1, 0.95)
        };
        border.0 = if slot.0 == 3 && ready { GOLD } else if ready { DRIFTER } else { DIM.with_alpha(0.4) };
    }
}

fn hud_announce(mut commands: Commands, mut events: EventReader<Announce>, feed: Query<Entity, With<AnnounceFeed>>) {
    let Ok(feed) = feed.single() else { return };
    for Announce(msg, color) in events.read() {
        let t = commands
            .spawn((
                Text::new(msg.clone()),
                TextFont { font_size: 20.0, ..default() },
                TextColor(*color),
                Fading(6.0),
            ))
            .id();
        commands.entity(feed).add_child(t);
    }
}

fn fade_announcements(mut commands: Commands, time: Res<Time>, mut q: Query<(Entity, &mut Fading, &mut TextColor)>) {
    for (e, mut f, mut color) in &mut q {
        f.0 -= time.delta_secs();
        if f.0 <= 0.0 {
            commands.entity(e).despawn();
        } else {
            color.0 = color.0.with_alpha(f.0.min(1.0));
        }
    }
}

#[allow(clippy::type_complexity)]
fn minimap_spawn_dots(
    mut commands: Commands,
    map: Query<Entity, With<Minimap>>,
    new_units: Query<(Entity, &Team, Has<Hero>, Has<Structure>, Has<Player>), (With<Unit>, Without<HasDot>)>,
) {
    let Ok(mm) = map.single() else { return };
    for (e, team, hero, structure, player) in &new_units {
        let size = if hero { 11.0 } else if structure { 9.0 } else { 5.0 };
        let color = if player { Color::WHITE } else { team_color(*team) };
        let mut dot = commands.spawn((
            Node { position_type: PositionType::Absolute, width: Val::Px(size), height: Val::Px(size), ..default() },
            BackgroundColor(color),
            MinimapDot { unit: e, size },
        ));
        if hero {
            dot.insert((BorderRadius::MAX, BorderColor(team_color(*team)), ZIndex(2)));
        }
        let dot = dot.id();
        commands.entity(mm).add_child(dot);
        commands.entity(e).try_insert(HasDot);
    }
}

fn minimap_update(
    mut commands: Commands,
    mut dots: Query<(Entity, &MinimapDot, &mut Node, &mut Visibility)>,
    units: Query<(&Transform, Has<Unit>)>,
) {
    for (e, dot, mut node, mut vis) in &mut dots {
        let Ok((tf, alive)) = units.get(dot.unit) else {
            commands.entity(e).despawn();
            continue;
        };
        let p = tf.translation;
        node.left = Val::Px((p.x + MAP_HALF) / (2.0 * MAP_HALF) * MINIMAP - dot.size * 0.5);
        node.top = Val::Px((p.z + MAP_HALF) / (2.0 * MAP_HALF) * MINIMAP - dot.size * 0.5);
        *vis = if alive { Visibility::Inherited } else { Visibility::Hidden };
    }
}

fn show_game_over(
    stats: Res<MatchStats>,
    mut root: Query<&mut Visibility, With<GameOverRoot>>,
    mut texts: Query<(&HudText, &mut Text)>,
) {
    if let Ok(mut v) = root.single_mut() {
        *v = Visibility::Inherited;
    }
    let won = stats.winner == Some(Team::Drifters);
    for (field, mut t) in &mut texts {
        match field {
            HudText::GameOverTitle => {
                t.0 = if won { "VICTORY".into() } else { "DEFEAT".into() };
            }
            HudText::GameOverSub => {
                t.0 = format!(
                    "{}\nMatch time {}   Hero kills {} - {}\n\nPress ENTER to drift again",
                    if won {
                        "The Syndicate Mothership is scrap. Bounty collected."
                    } else {
                        "Your Mothership went down in flames. See you, space drifter."
                    },
                    fmt_time(stats.time),
                    stats.kills[0],
                    stats.kills[1]
                );
            }
            _ => {}
        }
    }
}

fn hide_game_over(mut root: Query<&mut Visibility, With<GameOverRoot>>) {
    if let Ok(mut v) = root.single_mut() {
        *v = Visibility::Hidden;
    }
}

fn restart(keys: Res<ButtonInput<KeyCode>>, mut next: ResMut<NextState<GameState>>) {
    if keys.just_pressed(KeyCode::Enter) {
        next.set(GameState::Loading);
    }
}
