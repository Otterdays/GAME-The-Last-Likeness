// [TRACE: MAP_PIPELINE.md]
use bevy::pbr::NotShadowCaster;
use bevy::prelude::*;
use bevy::render::view::RenderLayers;

use crate::skelly::{SkellyJoint, SkellyRest, LAYER};

const BONE: Color = Color::srgb(0.93, 0.89, 0.80);
const BONE_DIM: Color = Color::srgb(0.78, 0.72, 0.63);
const SOCKET: Color = Color::srgb(0.10, 0.08, 0.09);
const GLOW: Color = Color::srgb(1.0, 0.78, 0.38);
const BLUSH: Color = Color::srgb(0.90, 0.52, 0.48);
const BANDANA: Color = Color::srgb(0.62, 0.14, 0.16);
const SHADOW: Color = Color::srgba(0.02, 0.02, 0.03, 0.45);

struct SkellyMats {
    bone: Handle<StandardMaterial>,
    bone_dim: Handle<StandardMaterial>,
    socket: Handle<StandardMaterial>,
    glow: Handle<StandardMaterial>,
    shine: Handle<StandardMaterial>,
    blush: Handle<StandardMaterial>,
    cloth: Handle<StandardMaterial>,
    shadow: Handle<StandardMaterial>,
}

impl SkellyMats {
    fn new(materials: &mut Assets<StandardMaterial>) -> Self {
        let mat = |materials: &mut Assets<StandardMaterial>, color: Color, roughness: f32| {
            materials.add(StandardMaterial {
                base_color: color,
                perceptual_roughness: roughness,
                ..default()
            })
        };
        Self {
            bone: mat(materials, BONE, 0.72),
            bone_dim: mat(materials, BONE_DIM, 0.82),
            socket: mat(materials, SOCKET, 0.95),
            glow: materials.add(StandardMaterial {
                base_color: GLOW,
                emissive: LinearRgba::rgb(6.0, 3.2, 0.6),
                unlit: true,
                ..default()
            }),
            shine: materials.add(StandardMaterial {
                base_color: Color::WHITE,
                unlit: true,
                ..default()
            }),
            blush: mat(materials, BLUSH, 0.88),
            cloth: mat(materials, BANDANA, 0.90),
            shadow: materials.add(StandardMaterial {
                base_color: SHADOW,
                alpha_mode: AlphaMode::Blend,
                unlit: true,
                ..default()
            }),
        }
    }
}

pub fn spawn_skelly_model(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let mats = SkellyMats::new(materials);
    let root_rest = Transform::IDENTITY;
    commands
        .spawn((
            SpatialBundle::from_transform(root_rest),
            SkellyJoint::Root,
            SkellyRest(root_rest),
            RenderLayers::layer(LAYER),
        ))
        .with_children(|root| {
            bone(
                root,
                meshes.add(Plane3d::default().mesh().size(0.42, 0.28)),
                mats.shadow.clone(),
                Transform::from_xyz(0.0, 0.001, 0.04),
            );
            spawn_torso(root, meshes, &mats);
            spawn_legs(root, meshes, &mats);
            spawn_idle_arm(root, meshes, &mats);
            spawn_wave_arm(root, meshes, &mats);
            spawn_head(root, meshes, &mats);
        });
}

fn spawn_torso(root: &mut ChildBuilder, meshes: &mut Assets<Mesh>, mats: &SkellyMats) {
    bone(
        root,
        meshes.add(Capsule3d::new(0.018, 0.16)),
        mats.bone_dim.clone(),
        Transform::from_xyz(0.0, 0.20, 0.0),
    );
    bone(
        root,
        meshes.add(Sphere::new(0.055)),
        mats.bone.clone(),
        Transform::from_xyz(0.0, 0.10, 0.0).with_scale(Vec3::new(1.35, 0.55, 1.05)),
    );
    let rib = meshes.add(Torus::new(0.042, 0.055));
    for (y, scale) in [(0.18_f32, 0.95_f32), (0.22, 1.05), (0.26, 0.88)] {
        bone(
            root,
            rib.clone(),
            mats.bone.clone(),
            Transform::from_xyz(0.0, y, 0.0)
                .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                .with_scale(Vec3::new(scale, 0.55, scale)),
        );
    }
}

fn spawn_legs(root: &mut ChildBuilder, meshes: &mut Assets<Mesh>, mats: &SkellyMats) {
    for x in [-0.045_f32, 0.045] {
        bone(
            root,
            meshes.add(Capsule3d::new(0.016, 0.07)),
            mats.bone.clone(),
            Transform::from_xyz(x, 0.07, 0.0),
        );
        bone(
            root,
            meshes.add(Sphere::new(0.022)),
            mats.bone_dim.clone(),
            Transform::from_xyz(x, 0.018, 0.02).with_scale(Vec3::new(1.3, 0.55, 1.6)),
        );
    }
}

fn spawn_idle_arm(root: &mut ChildBuilder, meshes: &mut Assets<Mesh>, mats: &SkellyMats) {
    bone(
        root,
        meshes.add(Capsule3d::new(0.014, 0.09)),
        mats.bone.clone(),
        Transform::from_xyz(-0.09, 0.22, 0.02).with_rotation(Quat::from_rotation_z(0.85)),
    );
    bone(
        root,
        meshes.add(Sphere::new(0.02)),
        mats.bone.clone(),
        Transform::from_xyz(-0.14, 0.16, 0.03),
    );
}

fn spawn_wave_arm(root: &mut ChildBuilder, meshes: &mut Assets<Mesh>, mats: &SkellyMats) {
    let rest = Transform::from_xyz(0.08, 0.26, 0.02).with_rotation(Quat::from_rotation_z(-0.55));
    root.spawn((
        SpatialBundle::from_transform(rest),
        SkellyJoint::WaveArm,
        SkellyRest(rest),
    ))
    .with_children(|arm| {
        bone(
            arm,
            meshes.add(Capsule3d::new(0.014, 0.10)),
            mats.bone.clone(),
            Transform::from_xyz(0.06, 0.0, 0.0).with_rotation(Quat::from_rotation_z(-1.1)),
        );
        bone(
            arm,
            meshes.add(Sphere::new(0.022)),
            mats.bone.clone(),
            Transform::from_xyz(0.12, 0.04, 0.01),
        );
        bone(
            arm,
            meshes.add(Cuboid::new(0.012, 0.036, 0.012)),
            mats.bone_dim.clone(),
            Transform::from_xyz(0.13, 0.07, 0.02),
        );
    });
}

fn spawn_head(root: &mut ChildBuilder, meshes: &mut Assets<Mesh>, mats: &SkellyMats) {
    let rest = Transform::from_xyz(0.0, 0.38, 0.0);
    root.spawn((
        SpatialBundle::from_transform(rest),
        SkellyJoint::Head,
        SkellyRest(rest),
    ))
    .with_children(|head| {
        spawn_skull(head, meshes, mats);
        spawn_face(head, meshes, mats);
        spawn_bandana(head, meshes, mats);
        spawn_jaw(head, meshes, mats);
    });
}

fn spawn_skull(head: &mut ChildBuilder, meshes: &mut Assets<Mesh>, mats: &SkellyMats) {
    bone(
        head,
        meshes.add(Sphere::new(0.13)),
        mats.bone.clone(),
        Transform::from_xyz(0.0, 0.02, 0.02).with_scale(Vec3::new(1.08, 1.0, 1.12)),
    );
    bone(
        head,
        meshes.add(Sphere::new(0.04)),
        mats.bone.clone(),
        Transform::from_xyz(0.0, -0.04, 0.06).with_scale(Vec3::new(1.4, 0.7, 1.1)),
    );
}

fn spawn_face(head: &mut ChildBuilder, meshes: &mut Assets<Mesh>, mats: &SkellyMats) {
    for x in [-0.045_f32, 0.045] {
        bone(
            head,
            meshes.add(Sphere::new(0.038)),
            mats.socket.clone(),
            Transform::from_xyz(x, 0.03, 0.11).with_scale(Vec3::new(1.05, 1.15, 0.55)),
        );
        let eye_rest = Transform::from_xyz(x * 0.92, 0.028, 0.13);
        head.spawn((
            PbrBundle {
                mesh: meshes.add(Sphere::new(0.016)),
                material: mats.glow.clone(),
                transform: eye_rest,
                ..default()
            },
            RenderLayers::layer(LAYER),
            NotShadowCaster,
            SkellyJoint::Eye,
            SkellyRest(eye_rest),
        ));
        bone(
            head,
            meshes.add(Sphere::new(0.006)),
            mats.shine.clone(),
            Transform::from_xyz(x * 0.85, 0.036, 0.142),
        );
        bone(
            head,
            meshes.add(Sphere::new(0.028)),
            mats.blush.clone(),
            Transform::from_xyz(x * 1.35, -0.02, 0.09).with_scale(Vec3::new(1.1, 0.55, 0.4)),
        );
    }
    bone(
        head,
        meshes.add(Sphere::new(0.012)),
        mats.socket.clone(),
        Transform::from_xyz(0.0, -0.01, 0.135).with_scale(Vec3::new(0.7, 1.1, 0.5)),
    );
}

fn spawn_bandana(head: &mut ChildBuilder, meshes: &mut Assets<Mesh>, mats: &SkellyMats) {
    bone(
        head,
        meshes.add(Cuboid::new(0.22, 0.035, 0.18)),
        mats.cloth.clone(),
        Transform::from_xyz(0.0, 0.10, 0.0).with_rotation(Quat::from_rotation_z(0.08)),
    );
    bone(
        head,
        meshes.add(Cuboid::new(0.05, 0.09, 0.02)),
        mats.cloth.clone(),
        Transform::from_xyz(-0.12, 0.08, -0.02).with_rotation(Quat::from_rotation_z(0.6)),
    );
}

fn spawn_jaw(head: &mut ChildBuilder, meshes: &mut Assets<Mesh>, mats: &SkellyMats) {
    let rest = Transform::from_xyz(0.0, -0.06, 0.04);
    head.spawn((
        SpatialBundle::from_transform(rest),
        SkellyJoint::Jaw,
        SkellyRest(rest),
    ))
    .with_children(|jaw| {
        bone(
            jaw,
            meshes.add(Cuboid::new(0.10, 0.03, 0.07)),
            mats.bone.clone(),
            Transform::from_xyz(0.0, 0.0, 0.04),
        );
        for x in [-0.018_f32, 0.018] {
            bone(
                jaw,
                meshes.add(Cuboid::new(0.014, 0.018, 0.012)),
                mats.bone.clone(),
                Transform::from_xyz(x, 0.018, 0.07),
            );
        }
    });
}

fn bone(
    parent: &mut ChildBuilder,
    mesh: Handle<Mesh>,
    material: Handle<StandardMaterial>,
    transform: Transform,
) {
    parent.spawn((
        PbrBundle {
            mesh,
            material,
            transform,
            ..default()
        },
        RenderLayers::layer(LAYER),
        NotShadowCaster,
    ));
}
