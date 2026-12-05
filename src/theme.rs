//! Palette for the neon space-western look.

use crate::components::Team;
use bevy::prelude::*;

pub const DRIFTER: Color = Color::srgb(0.25, 0.8, 1.0);
pub const SYNDICATE: Color = Color::srgb(1.0, 0.3, 0.35);
pub const OUTLAW: Color = Color::srgb(1.0, 0.6, 0.2);
pub const GOLD: Color = Color::srgb(1.0, 0.82, 0.25);
pub const FLUX: Color = Color::srgb(0.55, 0.95, 1.0);
pub const VOID: Color = Color::srgb(0.75, 0.45, 1.0);
pub const TEXT: Color = Color::srgb(0.9, 0.92, 1.0);
pub const DIM: Color = Color::srgb(0.55, 0.6, 0.7);

pub fn team_color(t: Team) -> Color {
    match t {
        Team::Drifters => DRIFTER,
        Team::Syndicate => SYNDICATE,
        Team::Neutral => OUTLAW,
    }
}
