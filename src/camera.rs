//! Isometric-style camera that follows the player, plus cursor-to-ground picking.

use crate::components::*;
use bevy::core_pipeline::bloom::Bloom;
use bevy::input::mouse::MouseWheel;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CursorWorld>()
            .insert_resource(CameraRig { locked: true, focus: Vec3::ZERO, zoom: 1.0 })
            .add_systems(Startup, spawn_camera)
            .add_systems(PreUpdate, update_cursor)
            .add_systems(Update, camera_control.after(GameSet::Post));
    }
}

#[derive(Component)]
pub struct MainCamera;

/// Where the mouse cursor hits the ground plane, if anywhere.
#[derive(Resource, Default)]
pub struct CursorWorld(pub Option<Vec3>);

#[derive(Resource)]
pub struct CameraRig {
    pub locked: bool,
    pub focus: Vec3,
    pub zoom: f32,
}

const OFFSET: Vec3 = Vec3::new(0.0, 44.0, 28.0);

fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        MainCamera,
        Camera3d::default(),
        Camera { hdr: true, ..default() },
        Bloom::NATURAL,
        Transform::from_translation(OFFSET).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        DirectionalLight { illuminance: 9000.0, shadows_enabled: false, ..default() },
        Transform::from_xyz(30.0, 80.0, 40.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

fn update_cursor(
    windows: Query<&Window, With<PrimaryWindow>>,
    cams: Query<(&Camera, &GlobalTransform), With<MainCamera>>,
    mut cursor: ResMut<CursorWorld>,
) {
    cursor.0 = None;
    let Ok(window) = windows.single() else { return };
    let Some(screen) = window.cursor_position() else { return };
    let Ok((cam, gt)) = cams.single() else { return };
    let Ok(ray) = cam.viewport_to_world(gt, screen) else { return };
    let Some(d) = ray.intersect_plane(Vec3::ZERO, InfinitePlane3d::new(Vec3::Y)) else { return };
    cursor.0 = Some(ray.get_point(d));
}

fn camera_control(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut wheel: EventReader<MouseWheel>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut rig: ResMut<CameraRig>,
    player: Query<&Transform, (With<Player>, Without<MainCamera>)>,
    mut cam: Query<&mut Transform, With<MainCamera>>,
) {
    let dt = time.delta_secs();
    let player_pos = player.single().ok().map(|t| t.translation.with_y(0.0));

    if keys.just_pressed(KeyCode::KeyY) {
        rig.locked = !rig.locked;
    }
    for ev in wheel.read() {
        rig.zoom = (rig.zoom - ev.y.signum() * 0.08).clamp(0.55, 1.7);
    }

    if let Some(p) = player_pos {
        if rig.locked || keys.pressed(KeyCode::Space) {
            let f = rig.focus;
            rig.focus = f.lerp(p, (dt * 10.0).min(1.0));
        }
    }

    if !rig.locked {
        let mut pan = Vec3::ZERO;
        if keys.pressed(KeyCode::ArrowLeft) { pan.x -= 1.0; }
        if keys.pressed(KeyCode::ArrowRight) { pan.x += 1.0; }
        if keys.pressed(KeyCode::ArrowUp) { pan.z -= 1.0; }
        if keys.pressed(KeyCode::ArrowDown) { pan.z += 1.0; }
        if let Ok(w) = windows.single() {
            if let Some(c) = w.cursor_position() {
                let edge = 14.0;
                if c.x < edge { pan.x -= 1.0; }
                if c.x > w.width() - edge { pan.x += 1.0; }
                if c.y < edge { pan.z -= 1.0; }
                if c.y > w.height() - edge { pan.z += 1.0; }
            }
        }
        rig.focus += pan.normalize_or_zero() * 70.0 * dt;
        rig.focus.x = rig.focus.x.clamp(-100.0, 100.0);
        rig.focus.z = rig.focus.z.clamp(-100.0, 100.0);
    }

    if let Ok(mut tf) = cam.single_mut() {
        *tf = Transform::from_translation(rig.focus + OFFSET * rig.zoom).looking_at(rig.focus, Vec3::Y);
    }
}
