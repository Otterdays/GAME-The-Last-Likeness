// [TRACE: MAP_PIPELINE.md]
use bevy::ecs::system::EntityCommands;
use bevy::pbr::NotShadowCaster;
use bevy::prelude::*;
use bevy_yoleck::prelude::*;
use bevy_yoleck::vpeol::prelude::*;

use crate::constants::*;
use crate::map::schema::{SunMarker, SunParams};
use crate::map::PopulateMode;
use crate::types::{GameEntity, GameSettings};

#[derive(Component)]
pub struct SunGlow {
    pub base: f32,
}

pub fn populate_sun(
    mut populate: YoleckPopulate<(&Vpeol3dPosition, &SunParams), With<SunMarker>>,
    mode: Res<PopulateMode>,
    settings: Option<Res<GameSettings>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    populate.populate(|_ctx, mut cmd, (pos, params)| {
        if let Err(err) = params.validate() {
            panic!("invalid sun: {err}");
        }
        cmd.insert((GameEntity, VpeolWillContainClickableChildren));
        cmd.despawn_descendants();
        let shadows = settings.as_ref().map(|value| value.shadows).unwrap_or(true);
        attach_sun(
            &mut cmd,
            &mut meshes,
            &mut materials,
            pos.0,
            *params,
            *mode,
            shadows,
        );
    });
}

fn attach_sun(
    cmd: &mut EntityCommands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    world_pos: Vec3,
    params: SunParams,
    mode: PopulateMode,
    shadows: bool,
) {
    let mats = SunMats::new(materials);
    let sphere = meshes.add(Sphere::new(1.0));
    let cube = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let ring = meshes.add(Torus::new(params.radius * 1.08, params.radius * 1.28));
    cmd.with_children(|parent| {
        spawn_core(parent, &sphere, &mats, params.radius);
        spawn_corona(parent, &sphere, &ring, &mats, params.radius);
        spawn_flares(parent, &cube, &mats, params.radius);
        if mode == PopulateMode::Game {
            spawn_sun_light(parent, world_pos, params, shadows);
        }
    });
}

struct SunMats {
    core: Handle<StandardMaterial>,
    photosphere: Handle<StandardMaterial>,
    corona_inner: Handle<StandardMaterial>,
    corona_outer: Handle<StandardMaterial>,
    flare: Handle<StandardMaterial>,
    ring: Handle<StandardMaterial>,
}

impl SunMats {
    fn new(materials: &mut Assets<StandardMaterial>) -> Self {
        Self {
            core: materials.add(glow(
                SUN_CORE,
                LinearRgba::rgb(20.0, 17.0, 10.0),
                AlphaMode::Opaque,
            )),
            photosphere: materials.add(glow(
                SUN_PHOTOSPHERE,
                LinearRgba::rgb(14.0, 8.0, 1.8),
                AlphaMode::Add,
            )),
            corona_inner: materials.add(glow(
                SUN_CORONA,
                LinearRgba::rgb(8.0, 3.4, 0.4),
                AlphaMode::Add,
            )),
            corona_outer: materials.add(glow(
                Color::srgba(1.0, 0.42, 0.12, 0.22),
                LinearRgba::rgb(3.2, 1.1, 0.12),
                AlphaMode::Add,
            )),
            flare: materials.add(glow(
                SUN_FLARE,
                LinearRgba::rgb(11.0, 6.5, 1.4),
                AlphaMode::Add,
            )),
            ring: materials.add(glow(
                SUN_RING,
                LinearRgba::rgb(13.0, 7.0, 1.2),
                AlphaMode::Add,
            )),
        }
    }
}

fn glow(color: Color, emissive: LinearRgba, alpha_mode: AlphaMode) -> StandardMaterial {
    StandardMaterial {
        base_color: color,
        emissive,
        alpha_mode,
        unlit: true,
        fog_enabled: false,
        cull_mode: None,
        ..default()
    }
}

fn spawn_core(parent: &mut ChildBuilder, sphere: &Handle<Mesh>, mats: &SunMats, radius: f32) {
    parent.spawn((
        PbrBundle {
            mesh: sphere.clone(),
            material: mats.core.clone(),
            transform: Transform::from_scale(Vec3::splat(radius)),
            ..default()
        },
        NotShadowCaster,
    ));
    parent.spawn((
        PbrBundle {
            mesh: sphere.clone(),
            material: mats.photosphere.clone(),
            transform: Transform::from_scale(Vec3::splat(radius * 1.12)),
            ..default()
        },
        NotShadowCaster,
    ));
}

fn spawn_corona(
    parent: &mut ChildBuilder,
    sphere: &Handle<Mesh>,
    ring: &Handle<Mesh>,
    mats: &SunMats,
    radius: f32,
) {
    parent.spawn((
        PbrBundle {
            mesh: sphere.clone(),
            material: mats.corona_inner.clone(),
            transform: Transform::from_scale(Vec3::splat(radius * 1.45)),
            ..default()
        },
        NotShadowCaster,
        SunGlow {
            base: radius * 1.45,
        },
    ));
    parent.spawn((
        PbrBundle {
            mesh: sphere.clone(),
            material: mats.corona_outer.clone(),
            transform: Transform::from_scale(Vec3::splat(radius * 2.15)),
            ..default()
        },
        NotShadowCaster,
        SunGlow {
            base: radius * 2.15,
        },
    ));
    spawn_halo_ring(parent, ring, mats, 0.35, 0.0);
    spawn_halo_ring(parent, ring, mats, -0.22, 0.7);
}

fn spawn_halo_ring(
    parent: &mut ChildBuilder,
    ring: &Handle<Mesh>,
    mats: &SunMats,
    pitch: f32,
    yaw: f32,
) {
    parent.spawn((
        PbrBundle {
            mesh: ring.clone(),
            material: mats.ring.clone(),
            transform: Transform::from_rotation(Quat::from_euler(EulerRot::YXZ, yaw, pitch, 0.0)),
            ..default()
        },
        NotShadowCaster,
    ));
}

fn spawn_flares(parent: &mut ChildBuilder, cube: &Handle<Mesh>, mats: &SunMats, radius: f32) {
    let length = radius * 3.4;
    let thick = radius * 0.07;
    let dirs = [
        Vec3::X,
        Vec3::Y,
        Vec3::Z,
        Vec3::new(1.0, 1.0, 0.0),
        Vec3::new(1.0, 0.0, 1.0),
        Vec3::new(0.0, 1.0, 1.0),
        Vec3::new(1.0, -1.0, 0.2),
        Vec3::new(-0.4, 1.0, 0.8),
    ];
    for dir in dirs {
        let axis = dir.normalize_or_zero();
        if axis.length_squared() < 0.01 {
            continue;
        }
        parent.spawn((
            PbrBundle {
                mesh: cube.clone(),
                material: mats.flare.clone(),
                transform: Transform {
                    translation: Vec3::ZERO,
                    rotation: Quat::from_rotation_arc(Vec3::Y, axis),
                    scale: Vec3::new(thick, length, thick),
                },
                ..default()
            },
            NotShadowCaster,
        ));
    }
}

fn spawn_sun_light(parent: &mut ChildBuilder, world_pos: Vec3, params: SunParams, shadows: bool) {
    let target = -world_pos;
    if target.length_squared() < 0.01 {
        return;
    }
    parent.spawn(DirectionalLightBundle {
        directional_light: DirectionalLight {
            color: SUN_LIGHT,
            illuminance: params.illuminance,
            shadows_enabled: shadows,
            ..default()
        },
        transform: Transform::IDENTITY.looking_at(target, Vec3::Y),
        ..default()
    });
}

pub fn pulse_sun_glow(time: Res<Time>, mut glows: Query<(&SunGlow, &mut Transform)>) {
    let wave = (time.elapsed_seconds() * 0.42).sin();
    for (glow, mut transform) in &mut glows {
        transform.scale = Vec3::splat(glow.base * (1.0 + wave * 0.045));
    }
}
