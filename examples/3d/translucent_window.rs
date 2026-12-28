//! Demonstrates coloured shadows cast through four translucent window panes.
//!
//! The directional light has `translucent_shadows: true`, so each pane
//! (`AlphaMode::Blend`) writes its RGB transmittance into the shadow colour
//! map; the opaque frame and mullions still cast black shadows.
//!
//! Run with `cargo run --example translucent_window`.
//! Pass `--shot output.png` to save one frame and exit; add `--opaque` to
//! compare against the default opaque shadow casting.

use std::{env, path::PathBuf};

use bevy::{
    light::{light_consts, CascadeShadowConfigBuilder},
    prelude::*,
    render::view::screenshot::{save_to_disk, Screenshot},
};

const SHOT_SETTLE_FRAMES: u32 = 300;
const SHOT_EXIT_DELAY_FRAMES: u32 = 60;

#[derive(Resource)]
struct ScreenshotRequest {
    path: PathBuf,
    frames: u32,
    requested: bool,
}

#[derive(Resource)]
struct ExampleSettings {
    translucent_shadows: bool,
}

fn main() {
    let translucent_shadows = !env::args().any(|arg| arg == "--opaque");
    let mut app = App::new();
    app.add_plugins(DefaultPlugins)
        .insert_resource(ClearColor(Color::srgb(0.018, 0.021, 0.026)))
        .insert_resource(GlobalAmbientLight {
            color: Color::srgb(0.72, 0.78, 0.88),
            brightness: 45.0,
            ..default()
        })
        .insert_resource(ExampleSettings {
            translucent_shadows,
        })
        .add_systems(Startup, setup);

    if let Some(path) = shot_path() {
        app.insert_resource(ScreenshotRequest {
            path,
            frames: 0,
            requested: false,
        })
        .add_systems(Update, capture_shot);
    }

    app.run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    settings: Res<ExampleSettings>,
) {
    let floor = materials.add(StandardMaterial {
        base_color: Color::srgb(0.84, 0.83, 0.80),
        perceptual_roughness: 0.9,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(18.0, 18.0))),
        MeshMaterial3d(floor),
        Transform::from_xyz(0.0, 0.0, 1.0),
    ));

    let frame_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.055, 0.05, 0.045),
        metallic: 0.25,
        perceptual_roughness: 0.55,
        ..default()
    });
    let frame_mesh = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let mut frame = |translation: Vec3, scale: Vec3| {
        commands.spawn((
            Mesh3d(frame_mesh.clone()),
            MeshMaterial3d(frame_material.clone()),
            Transform::from_translation(translation).with_scale(scale),
        ));
    };

    // Outer frame around a 3.70 m x 3.70 m breach, centred at y = 1.85 m.
    frame(Vec3::new(-1.76, 1.85, 0.0), Vec3::new(0.18, 3.70, 0.16));
    frame(Vec3::new(1.76, 1.85, 0.0), Vec3::new(0.18, 3.70, 0.16));
    frame(Vec3::new(0.0, 0.09, 0.0), Vec3::new(3.70, 0.18, 0.16));
    frame(Vec3::new(0.0, 3.61, 0.0), Vec3::new(3.70, 0.18, 0.16));
    // Cross mullion dividing the opening into four panes.
    frame(Vec3::new(0.0, 1.85, 0.0), Vec3::new(0.10, 3.34, 0.12));
    frame(Vec3::new(0.0, 1.85, 0.0), Vec3::new(3.34, 0.10, 0.12));

    let pane_mesh = meshes.add(Cuboid::new(1.62, 1.62, 0.025));
    let panes = [
        ((-0.86, 0.99), Color::srgb(0.95, 0.31, 0.13)),
        ((0.86, 0.99), Color::srgb(0.50, 0.73, 0.00)),
        ((-0.86, 2.71), Color::srgb(0.00, 0.64, 0.94)),
        ((0.86, 2.71), Color::srgb(1.00, 0.73, 0.00)),
    ];
    for ((x, y), color) in panes {
        let pane_material = materials.add(StandardMaterial {
            base_color: color.with_alpha(0.65),
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: 0.22,
            ..default()
        });
        // Two glass sheets per pane prove that overlapping layers multiply
        // their transmittances in the shadow colour map.
        for z in [-0.02, 0.02] {
            commands.spawn((
                Mesh3d(pane_mesh.clone()),
                MeshMaterial3d(pane_material.clone()),
                Transform::from_xyz(x, y, z),
            ));
        }
    }

    commands.spawn((
        DirectionalLight {
            color: Color::srgb(1.0, 0.97, 0.92),
            illuminance: light_consts::lux::AMBIENT_DAYLIGHT,
            shadow_maps_enabled: true,
            translucent_shadows: settings.translucent_shadows,
            ..default()
        },
        CascadeShadowConfigBuilder {
            first_cascade_far_bound: 3.0,
            maximum_distance: 24.0,
            ..default()
        }
        .build(),
        Transform::from_xyz(-3.5, 7.5, -6.5).looking_at(Vec3::new(0.0, 0.5, 1.5), Vec3::Y),
    ));

    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(4.8, 3.9, 8.8).looking_at(Vec3::new(0.0, 1.15, 2.3), Vec3::Y),
    ));
}

fn shot_path() -> Option<PathBuf> {
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--shot" {
            return Some(PathBuf::from(
                args.next().expect("--shot requires an output path"),
            ));
        }
    }
    None
}

fn capture_shot(
    mut commands: Commands,
    mut request: ResMut<ScreenshotRequest>,
    mut exit: MessageWriter<AppExit>,
) {
    if !request.requested {
        request.frames += 1;
        if request.frames >= SHOT_SETTLE_FRAMES {
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(request.path.clone()));
            request.requested = true;
            request.frames = 0;
        }
    } else {
        request.frames += 1;
        if request.frames >= SHOT_EXIT_DELAY_FRAMES {
            exit.write(AppExit::Success);
        }
    }
}
