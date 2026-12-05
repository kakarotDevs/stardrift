# STARDRIFT: Bounty Lanes

A three-lane MOBA prototype built with [Bevy](https://bevyengine.org) 0.16. It has
League-style mechanics in an original space-western / energy-anime setting.
See [GAME_DESIGN.md](GAME_DESIGN.md) for the full design, and
[docs/characters/ROSTER.md](docs/characters/ROSTER.md) for the champion roster.
Art direction and the 4-step art pipeline (references, concept, 3D model, avatar)
are in [docs/art/README.md](docs/art/README.md).

## Run it

1. Install Rust (one time):
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```
   Then open a new terminal so `cargo` is on your PATH.
2. Clone and run:
   ```bash
   git clone git@github.com:kakarotDevs/stardrift.git
   cd stardrift
   cargo run --release
   ```
   The first build compiles Bevy and takes a few minutes. Later builds are fast.

## Controls

| Input | Action |
|---|---|
| Right-click | Move, or attack an enemy |
| Q | Flux Bolt (skillshot toward cursor) |
| W | Jet Dash |
| E | Shockwave |
| R | Surge (needs full Flux) |
| Hold F | Charge Flux |
| S | Stop |
| 1-4 | Buy items while on your Dock Pad |
| Y | Toggle camera lock (arrows / screen edge to pan) |
| Space | Center camera on your hero |
| Mouse wheel | Zoom |
| Enter | Play again (end screen) |

## Code layout

| File | What it does |
|---|---|
| `src/map.rs` | Map geometry, shared meshes/materials, match setup |
| `src/combat.rs` | Targeting, attacks, projectiles, damage, deaths, structures |
| `src/hero.rs` | Player input, abilities, Flux/Surge, leveling, shop, respawn |
| `src/minions.rs` | Drone waves and lane pathing |
| `src/jungle.rs` | Outlaw camps, Bounty Board, river bosses |
| `src/ai.rs` | Enemy bot hero |
| `src/hud.rs` | HUD, kill feed, minimap, end screen |
| `src/camera.rs` | Camera and cursor picking |
