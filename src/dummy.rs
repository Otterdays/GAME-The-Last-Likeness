use bevy::ecs::system::EntityCommands;
use bevy::prelude::*;

use crate::constants::*;
use crate::types::{CombatDummy, GameEntity};
use bevy_yoleck::vpeol::prelude::VpeolWillContainClickableChildren;

struct DummyMats {
    wood: Handle<StandardMaterial>,
    wood_dark: Handle<StandardMaterial>,
    straw: Handle<StandardMaterial>,
    sack: Handle<StandardMaterial>,
    rope: Handle<StandardMaterial>,
    iron: Handle<StandardMaterial>,
    target: Handle<StandardMaterial>,
    shadow: Handle<StandardMaterial>,
}

impl DummyMats {
    fn new(materials: &mut Assets<StandardMaterial>) -> Self {
        Self {
            wood: rough(materials, WOOD_MAT, 0.88, 0.0),
            wood_dark: rough(materials, WOOD_DARK, 0.92, 0.0),
            straw: rough(materials, STRAW_MAT, 0.92, 0.0),
            sack: rough(materials, SACK_MAT, 0.90, 0.0),
            rope: rough(materials, ROPE_MAT, 0.95, 0.0),
            iron: rough(materials, IRON_MAT, 0.55, 0.6),
            target: rough(materials, TARGET_RED, 0.7, 0.0),
            shadow: materials.add(StandardMaterial {
                base_color: Color::srgba(0.0, 0.0, 0.0, 0.35),
                alpha_mode: AlphaMode::Blend,
                unlit: true,
                ..default()
            }),
        }
    }
}

fn rough(
    materials: &mut Assets<StandardMaterial>,
    color: Color,
    roughness: f32,
    metallic: f32,
) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
        base_color: color,
        perceptual_roughness: roughness,
        metallic,
        ..default()
    })
}

pub fn attach_combat_dummy(
    entity: &mut EntityCommands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let mats = DummyMats::new(materials);
    entity.insert((
        CombatDummy { health: 100.0 },
        GameEntity,
        VpeolWillContainClickableChildren,
    ));
    entity.with_children(|d| {
        spawn_dummy_base(d, meshes, &mats);
        spawn_dummy_body(d, meshes, &mats);
        spawn_dummy_head(d, meshes, &mats);
    });
}

fn spawn_dummy_base(d: &mut ChildBuilder, meshes: &mut Assets<Mesh>, mats: &DummyMats) {
    d.spawn(PbrBundle {
        mesh: meshes.add(Plane3d::default().mesh().size(1.2, 1.2)),
        material: mats.shadow.clone(),
        transform: Transform::from_xyz(0.0, 0.005, 0.0),
        ..default()
    });
    d.spawn(PbrBundle {
        mesh: meshes.add(Cuboid::new(0.80, 0.06, 0.14)),
        material: mats.wood_dark.clone(),
        transform: Transform::from_xyz(0.0, 0.03, 0.0).with_rotation(Quat::from_rotation_y(0.78)),
        ..default()
    });
    d.spawn(PbrBundle {
        mesh: meshes.add(Cuboid::new(0.80, 0.06, 0.14)),
        material: mats.wood_dark.clone(),
        transform: Transform::from_xyz(0.0, 0.03, 0.0).with_rotation(Quat::from_rotation_y(-0.78)),
        ..default()
    });
    d.spawn(PbrBundle {
        mesh: meshes.add(Capsule3d::new(0.08, 0.80)),
        material: mats.wood.clone(),
        transform: Transform::from_xyz(0.0, 0.46, 0.0),
        ..default()
    });
    d.spawn(PbrBundle {
        mesh: meshes.add(Capsule3d::new(0.065, 0.80)),
        material: mats.wood.clone(),
        transform: Transform::from_xyz(0.0, 1.26, 0.0),
        ..default()
    });
}

fn spawn_dummy_body(d: &mut ChildBuilder, meshes: &mut Assets<Mesh>, mats: &DummyMats) {
    let half_pi = std::f32::consts::FRAC_PI_2;
    let arm_angle = 0.52;
    d.spawn(PbrBundle {
        mesh: meshes.add(Capsule3d::new(0.045, 0.75)),
        material: mats.wood.clone(),
        transform: Transform::from_xyz(0.0, 1.32, 0.0)
            .with_rotation(Quat::from_rotation_z(half_pi)),
        ..default()
    });
    d.spawn(PbrBundle {
        mesh: meshes.add(Sphere::new(0.10)),
        material: mats.rope.clone(),
        transform: Transform::from_xyz(0.0, 1.32, 0.0).with_scale(Vec3::new(1.2, 0.8, 1.2)),
        ..default()
    });
    d.spawn(PbrBundle {
        mesh: meshes.add(Capsule3d::new(0.20, 0.50)),
        material: mats.straw.clone(),
        transform: Transform::from_xyz(0.0, 0.90, 0.0),
        ..default()
    });
    d.spawn(PbrBundle {
        mesh: meshes.add(Sphere::new(0.18)),
        material: mats.straw.clone(),
        transform: Transform::from_xyz(0.0, 0.78, -0.05).with_scale(Vec3::new(1.0, 0.8, 0.9)),
        ..default()
    });
    d.spawn(PbrBundle {
        mesh: meshes.add(Capsule3d::new(0.04, 0.35)),
        material: mats.wood.clone(),
        transform: Transform::from_xyz(-0.52, 1.23, 0.0)
            .with_rotation(Quat::from_rotation_z(half_pi - arm_angle)),
        ..default()
    });
    d.spawn(PbrBundle {
        mesh: meshes.add(Capsule3d::new(0.04, 0.35)),
        material: mats.wood.clone(),
        transform: Transform::from_xyz(0.52, 1.23, 0.0)
            .with_rotation(Quat::from_rotation_z(-(half_pi - arm_angle))),
        ..default()
    });
    for band_y in [0.72_f32, 0.90, 1.08] {
        d.spawn(PbrBundle {
            mesh: meshes.add(Torus::new(0.19, 0.21)),
            material: mats.rope.clone(),
            transform: Transform::from_xyz(0.0, band_y, 0.0)
                .with_rotation(Quat::from_rotation_x(half_pi)),
            ..default()
        });
    }
    d.spawn(PbrBundle {
        mesh: meshes.add(Torus::new(0.10, 0.13)),
        material: mats.target.clone(),
        transform: Transform::from_xyz(0.0, 0.92, -0.20).with_scale(Vec3::new(1.0, 1.0, 0.3)),
        ..default()
    });
    d.spawn(PbrBundle {
        mesh: meshes.add(Sphere::new(0.04)),
        material: mats.target.clone(),
        transform: Transform::from_xyz(0.0, 0.92, -0.22),
        ..default()
    });
}

fn spawn_dummy_head(d: &mut ChildBuilder, meshes: &mut Assets<Mesh>, mats: &DummyMats) {
    let half_pi = std::f32::consts::FRAC_PI_2;
    d.spawn(PbrBundle {
        mesh: meshes.add(Capsule3d::new(0.055, 0.12)),
        material: mats.wood.clone(),
        transform: Transform::from_xyz(0.0, 1.52, 0.0),
        ..default()
    });
    d.spawn(PbrBundle {
        mesh: meshes.add(Sphere::new(0.18)),
        material: mats.sack.clone(),
        transform: Transform::from_xyz(0.0, 1.68, 0.0).with_scale(Vec3::new(1.0, 1.12, 0.95)),
        ..default()
    });
    d.spawn(PbrBundle {
        mesh: meshes.add(Sphere::new(0.20)),
        material: mats.iron.clone(),
        transform: Transform::from_xyz(0.0, 1.72, 0.0).with_scale(Vec3::new(1.0, 0.65, 1.0)),
        ..default()
    });
    d.spawn(PbrBundle {
        mesh: meshes.add(Torus::new(0.17, 0.21)),
        material: mats.iron.clone(),
        transform: Transform::from_xyz(0.0, 1.68, 0.0)
            .with_rotation(Quat::from_rotation_x(half_pi))
            .with_scale(Vec3::new(1.0, 1.0, 0.4)),
        ..default()
    });
    d.spawn(PbrBundle {
        mesh: meshes.add(Cuboid::new(0.14, 0.03, 0.02)),
        material: mats.rope.clone(),
        transform: Transform::from_xyz(0.0, 1.66, -0.17).with_rotation(Quat::from_rotation_z(0.78)),
        ..default()
    });
    d.spawn(PbrBundle {
        mesh: meshes.add(Cuboid::new(0.14, 0.03, 0.02)),
        material: mats.rope.clone(),
        transform: Transform::from_xyz(0.0, 1.66, -0.17)
            .with_rotation(Quat::from_rotation_z(-0.78)),
        ..default()
    });
}
