//! Demonstrates a point light shining through a translucent half-cube shell.
//!
//! A single point light sits at the centre of a cube assembled from two
//! open-sided half-cubes: the left half is opaque and blocks its light, while
//! the right half is red `AlphaMode::Blend` glass, so light escaping through
//! that half is tinted red onto the floor. The light uses
//! `translucent_shadows: true`.
//!
//! Run with `cargo run --example translucent_shadow_point_light`.
//! Pass `--shot output.png` to save one frame and exit; add `--opaque` to
//! compare against the default opaque shadow casting.

use std::{env, path::PathBuf};

use bevy::{
    light::PointLightShadowMap,
    prelude::*,
    render::view::screenshot::{save_to_disk, Screenshot},
};

const SHOT_SETTLE_FRAMES: u32 = 300;
const SHOT_EXIT_DELAY_FRAMES: u32 = 60;
const ORBIT_ANGULAR_SPEED: f32 = 0.35;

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

fn main() {
    let translucent_shadows = !env::args().any(|arg| arg == "--opaque");
    let mut app = App::new();
    app.add_plugins(DefaultPlugins)
        .insert_resource(ClearColor(Color::srgb(0.018, 0.020, 0.024)))
        .insert_resource(PointLightShadowMap { size: 1024 })
        .insert_resource(GlobalAmbientLight {
            color: Color::srgb(0.68, 0.74, 0.84),
            brightness: 40.0,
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
        Mesh3d(meshes.add(Plane3d::default().mesh().size(20.0, 20.0))),
        MeshMaterial3d(floor),
    ));

    let opaque_shell = materials.add(StandardMaterial {
        base_color: Color::srgb(0.20, 0.22, 0.25),
        metallic: 0.15,
        perceptual_roughness: 0.55,
        ..default()
    });
    let red_shell = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 0.035, 0.035, 0.92),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 0.16,
        ..default()
    });
    let base_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.08, 0.085, 0.10),
        perceptual_roughness: 0.8,
        ..default()
    });
    let wall_mesh = meshes.add(Cuboid::new(1.0, 1.0, 1.0));

    // Two open-sided 2.9 m half-cubes form one 2.9 m cube around a single point
    // light: the left half is opaque, the right half is red glass. Each half has
    // an outer side wall, half of the front/back walls, half of the roof, and a
    // dark base plate; the shared face at x = 0 is open where the halves meet.
    let outer_half_extent = 1.45;
    let half_width = 1.45;
    let height = 2.9;
    let wall = 0.1;
    let top_y = height + wall * 0.5;

    for (side, material) in [(-1.0_f32, opaque_shell), (1.0, red_shell)] {
        let half_center_x = side * half_width * 0.5;
        let outer_x = side * outer_half_extent;

        // Outer side wall.
        commands.spawn((
            Mesh3d(wall_mesh.clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_xyz(outer_x, height * 0.5, 0.0).with_scale(Vec3::new(
                wall,
                height,
                outer_half_extent * 2.0 + wall,
            )),
        ));
        // Front and back walls for this half.
        for z in [-outer_half_extent, outer_half_extent] {
            commands.spawn((
                Mesh3d(wall_mesh.clone()),
                MeshMaterial3d(material.clone()),
                Transform::from_xyz(half_center_x, height * 0.5, z)
                    .with_scale(Vec3::new(half_width, height, wall)),
            ));
        }
        // Half of the roof.
        commands.spawn((
            Mesh3d(wall_mesh.clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_xyz(half_center_x, top_y, 0.0).with_scale(Vec3::new(
                half_width,
                wall,
                outer_half_extent * 2.0 + wall,
            )),
        ));
        // Dark inner base so the bright floor under the light does not shine
        // through the red glass wall from the camera's side.
        commands.spawn((
            Mesh3d(wall_mesh.clone()),
            MeshMaterial3d(base_material.clone()),
            Transform::from_xyz(half_center_x, 0.04, 0.0).with_scale(Vec3::new(
                half_width,
                0.08,
                outer_half_extent * 2.0 + wall,
            )),
        ));
    }

    commands.spawn((
        PointLight {
            color: Color::WHITE,
            intensity: 70_000.0,
            range: 12.0,
            radius: 0.12,
            shadow_maps_enabled: true,
            translucent_shadows: settings.translucent_shadows,
            shadow_depth_bias: 0.03,
            shadow_normal_bias: 0.6,
            ..default()
        },
        Transform::from_xyz(0.0, height * 0.5, 0.0),
    ));

    let camera_transform =
        Transform::from_xyz(2.2, 4.4, 9.4).looking_at(Vec3::new(0.0, 1.1, 0.0), Vec3::Y);
    commands.spawn((
        Camera3d::default(),
        camera_transform,
        OrbitCamera::from_transform(
            Vec3::new(0.0, 1.1, 0.0),
            &camera_transform,
            ORBIT_ANGULAR_SPEED,
        ),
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
