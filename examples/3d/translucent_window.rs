//! Demonstrates coloured shadows cast through four translucent window panes.
//!
//! A single window stands on the left; on the right, two identical windows are
//! placed in series with a 1.20 m air gap between them, so their projected
//! pane shadows overlap and multiply where light passes through both. The
//! directional light has `translucent_shadows: true`, so each pane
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
const ORBIT_ANGULAR_SPEED: f32 = 0.35;
const WINDOW_FRAME_DEPTH: f32 = 0.16;
const SERIES_WINDOW_GAP: f32 = 1.20;
const SERIES_WINDOW_SPACING: f32 = WINDOW_FRAME_DEPTH + SERIES_WINDOW_GAP;
const SINGLE_WINDOW_ORIGIN: Vec3 = Vec3::new(-3.3, 0.0, 0.0);
const SERIES_WINDOW_ORIGIN: Vec3 = Vec3::new(3.0, 0.0, 0.0);
const GLASS_ALPHA: f32 = 0.65;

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

#[derive(Component)]
struct OrbitCamera {
    center: Vec3,
    radius: f32,
    camera_height: f32,
    azimuth_radians: f32,
    angular_speed_radians_per_second: f32,
}

impl OrbitCamera {
    fn from_transform(center: Vec3, camera_transform: &Transform, angular_speed: f32) -> Self {
        let offset = camera_transform.translation - center;
        Self {
            center,
            radius: offset.xz().length(),
            camera_height: camera_transform.translation.y,
            azimuth_radians: offset.z.atan2(offset.x),
            angular_speed_radians_per_second: angular_speed,
        }
    }
}

struct PaneDesign {
    offset: Vec2,
    color: Color,
}

struct WindowPane {
    offset: Vec2,
    material: Handle<StandardMaterial>,
}

struct FrameBar {
    offset: Vec3,
    scale: Vec3,
}

struct WindowKit {
    frame_mesh: Handle<Mesh>,
    frame_material: Handle<StandardMaterial>,
    pane_mesh: Handle<Mesh>,
    panes: Vec<WindowPane>,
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
        .add_systems(Startup, setup)
        .add_systems(Update, orbit_camera);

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
        Mesh3d(meshes.add(Plane3d::default().mesh().size(24.0, 20.0))),
        MeshMaterial3d(floor),
        Transform::from_xyz(0.0, 0.0, 1.5),
    ));

    let frame_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.055, 0.05, 0.045),
        metallic: 0.25,
        perceptual_roughness: 0.55,
        ..default()
    });
    let frame_mesh = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let pane_mesh = meshes.add(Cuboid::new(1.62, 1.62, 0.025));

    let pane_designs = [
        PaneDesign {
            offset: Vec2::new(-0.86, 0.99),
            color: Color::srgb(0.95, 0.31, 0.13),
        },
        PaneDesign {
            offset: Vec2::new(0.86, 0.99),
            color: Color::srgb(0.50, 0.73, 0.00),
        },
        PaneDesign {
            offset: Vec2::new(-0.86, 2.71),
            color: Color::srgb(0.00, 0.64, 0.94),
        },
        PaneDesign {
            offset: Vec2::new(0.86, 2.71),
            color: Color::srgb(1.00, 0.73, 0.00),
        },
    ];
    let panes = pane_designs
        .into_iter()
        .map(|design| WindowPane {
            offset: design.offset,
            material: materials.add(StandardMaterial {
                base_color: design.color.with_alpha(GLASS_ALPHA),
                alpha_mode: AlphaMode::Blend,
                perceptual_roughness: 0.22,
                ..default()
            }),
        })
        .collect();
    let window = WindowKit {
        frame_mesh,
        frame_material,
        pane_mesh,
        panes,
    };

    spawn_window(&mut commands, &window, SINGLE_WINDOW_ORIGIN);
    spawn_window(&mut commands, &window, SERIES_WINDOW_ORIGIN);
    spawn_window(
        &mut commands,
        &window,
        SERIES_WINDOW_ORIGIN - Vec3::Z * SERIES_WINDOW_SPACING,
    );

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

    let camera_transform =
        Transform::from_xyz(2.4, 5.2, 14.0).looking_at(Vec3::new(-0.15, 1.4, 0.0), Vec3::Y);
    commands.spawn((
        Camera3d::default(),
        camera_transform,
        OrbitCamera::from_transform(
            Vec3::new(-0.15, 1.4, 0.0),
            &camera_transform,
            ORBIT_ANGULAR_SPEED,
        ),
    ));
}

fn spawn_window(commands: &mut Commands, kit: &WindowKit, origin: Vec3) {
    // Outer frame around a 3.70 m x 3.70 m opening, centred 1.85 m above the
    // window's bottom edge.
    let frame_bars = [
        FrameBar {
            offset: Vec3::new(-1.76, 1.85, 0.0),
            scale: Vec3::new(0.18, 3.70, WINDOW_FRAME_DEPTH),
        },
        FrameBar {
            offset: Vec3::new(1.76, 1.85, 0.0),
            scale: Vec3::new(0.18, 3.70, WINDOW_FRAME_DEPTH),
        },
        FrameBar {
            offset: Vec3::new(0.0, 0.09, 0.0),
            scale: Vec3::new(3.70, 0.18, WINDOW_FRAME_DEPTH),
        },
        FrameBar {
            offset: Vec3::new(0.0, 3.61, 0.0),
            scale: Vec3::new(3.70, 0.18, WINDOW_FRAME_DEPTH),
        },
        // Cross mullion dividing the opening into four panes.
        FrameBar {
            offset: Vec3::new(0.0, 1.85, 0.0),
            scale: Vec3::new(0.10, 3.34, 0.12),
        },
        FrameBar {
            offset: Vec3::new(0.0, 1.85, 0.0),
            scale: Vec3::new(3.34, 0.10, 0.12),
        },
    ];
    for bar in frame_bars {
        commands.spawn((
            Mesh3d(kit.frame_mesh.clone()),
            MeshMaterial3d(kit.frame_material.clone()),
            Transform::from_translation(origin + bar.offset).with_scale(bar.scale),
        ));
    }

    for pane in &kit.panes {
        // Two glass sheets per pane, and two windows in series on the right,
        // multiply their transmittances wherever their shadows overlap.
        for sheet_z in [-0.02_f32, 0.02] {
            commands.spawn((
                Mesh3d(kit.pane_mesh.clone()),
                MeshMaterial3d(pane.material.clone()),
                Transform::from_translation(
                    origin + Vec3::new(pane.offset.x, pane.offset.y, sheet_z),
                ),
            ));
        }
    }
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

fn orbit_camera(time: Res<Time>, mut cameras: Query<(&mut Transform, &mut OrbitCamera)>) {
    for (mut transform, mut orbit) in &mut cameras {
        orbit.azimuth_radians += orbit.angular_speed_radians_per_second * time.delta_secs();
        transform.translation = orbit.center
            + Vec3::new(
                orbit.radius * orbit.azimuth_radians.cos(),
                orbit.camera_height - orbit.center.y,
                orbit.radius * orbit.azimuth_radians.sin(),
            );
        transform.look_at(orbit.center, Vec3::Y);
    }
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
