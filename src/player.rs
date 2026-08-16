use crate::bindings::{InputAction, KeyBindings};
use crate::constants::*;
use crate::equipment::{EquipmentMenuOpen, GearVisual, ItemId};
use crate::types::{
    CameraModeSetting, GameEntity, GameSettings, MainCamera, Player, PlayerModel, ScreenShake,
    Shield, Sword,
};
use bevy::ecs::system::EntityCommands;
use bevy::input::mouse::MouseMotion;
use bevy::prelude::*;
use bevy::window::CursorGrabMode;

/// Spawns the player root and the chibi loincloth fighter plus weapons.
pub fn spawn_player(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    speed: f32,
) -> Entity {
    let mut entity = commands.spawn(SpatialBundle::from_transform(Transform::IDENTITY));
    insert_player(&mut entity, meshes, materials, speed);
    entity.id()
}

pub fn insert_player(
    entity: &mut EntityCommands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    speed: f32,
) {
    entity
        .insert((
            Player {
                health: PLAYER_DEFAULT_HEALTH,
                max_health: PLAYER_DEFAULT_HEALTH,
                speed,
                pitch: 0.0,
                yaw: 0.0,
                camera_mode: CameraModeSetting::ThirdPerson,
                is_swinging: false,
                swing_progress: 0.0,
                is_blocking: false,
                has_hit_this_swing: Vec::new(),
                walk_time: 0.0,
                was_moving: false,
                is_running: false,
            },
            GameEntity,
        ))
        .with_children(|parent| {
            spawn_player_model(parent, meshes, materials);
            spawn_player_weapons(parent, meshes, materials);
        });
}

struct ChibiMats {
    skin: Handle<StandardMaterial>,
    skin_shadow: Handle<StandardMaterial>,
    hair: Handle<StandardMaterial>,
    hair_light: Handle<StandardMaterial>,
    cloth: Handle<StandardMaterial>,
    cloth_fold: Handle<StandardMaterial>,
    cord: Handle<StandardMaterial>,
    gold: Handle<StandardMaterial>,
    eye_white: Handle<StandardMaterial>,
    iris: Handle<StandardMaterial>,
    pupil: Handle<StandardMaterial>,
    shine: Handle<StandardMaterial>,
    blush: Handle<StandardMaterial>,
    lip: Handle<StandardMaterial>,
    lash: Handle<StandardMaterial>,
}

impl ChibiMats {
    fn new(materials: &mut ResMut<Assets<StandardMaterial>>) -> Self {
        let mat =
            |materials: &mut ResMut<Assets<StandardMaterial>>, color: Color, roughness: f32| {
                materials.add(StandardMaterial {
                    base_color: color,
                    perceptual_roughness: roughness,
                    ..default()
                })
            };
        let metal = |materials: &mut ResMut<Assets<StandardMaterial>>, color: Color| {
            materials.add(StandardMaterial {
                base_color: color,
                metallic: GOLD_METALLIC,
                perceptual_roughness: GOLD_ROUGHNESS,
                ..default()
            })
        };
        Self {
            skin: mat(materials, SKIN_TAN, SKIN_ROUGHNESS),
            skin_shadow: mat(materials, SKIN_SHADOW, SKIN_ROUGHNESS),
            hair: mat(materials, HAIR_BROWN, HAIR_ROUGHNESS),
            hair_light: mat(materials, HAIR_HIGHLIGHT, HAIR_ROUGHNESS),
            cloth: mat(materials, LOINCLOTH, LOINCLOTH_ROUGHNESS),
            cloth_fold: mat(materials, LOINCLOTH_FOLD, LOINCLOTH_ROUGHNESS),
            cord: mat(materials, WAIST_CORD, CORD_ROUGHNESS),
            gold: metal(materials, GOLD_TRIM),
            eye_white: mat(materials, EYE_WHITE, 0.35),
            iris: mat(materials, EYE_IRIS, 0.45),
            pupil: mat(materials, EYE_DARK, 0.25),
            shine: materials.add(StandardMaterial {
                base_color: EYE_SHINE,
                unlit: true,
                ..default()
            }),
            blush: mat(materials, BLUSH_PINK, 0.85),
            lip: mat(materials, LIP_ROSE, 0.55),
            lash: mat(materials, EYE_LASH, 0.40),
        }
    }
}

fn part(
    parent: &mut ChildBuilder,
    mesh: Handle<Mesh>,
    material: Handle<StandardMaterial>,
    transform: Transform,
) {
    spawn_part(parent, mesh, material, transform, None);
}

fn gear_part(
    parent: &mut ChildBuilder,
    mesh: Handle<Mesh>,
    material: Handle<StandardMaterial>,
    transform: Transform,
    item: ItemId,
) {
    spawn_part(parent, mesh, material, transform, Some(item));
}

fn spawn_part(
    parent: &mut ChildBuilder,
    mesh: Handle<Mesh>,
    material: Handle<StandardMaterial>,
    transform: Transform,
    gear: Option<ItemId>,
) {
    let mut entity = parent.spawn((
        PbrBundle {
            mesh,
            material,
            transform,
            ..default()
        },
        PlayerModel,
    ));
    if let Some(item) = gear {
        entity.insert(GearVisual(item));
    }
}

/// Nintendo-chibi fighter: giant head, stubby tan body, brown hair, loincloth only.
pub fn spawn_player_model(
    parent: &mut ChildBuilder,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
) {
    let mats = ChibiMats::new(materials);
    spawn_head(parent, meshes, &mats);
    spawn_hair(parent, meshes, &mats);
    spawn_body(parent, meshes, &mats);
    spawn_loincloth(parent, meshes, &mats);
    spawn_arms(parent, meshes, &mats);
    spawn_legs(parent, meshes, &mats);
}

fn spawn_head(parent: &mut ChildBuilder, meshes: &mut ResMut<Assets<Mesh>>, mats: &ChibiMats) {
    // Oversized round head — the Nintendo silhouette
    part(
        parent,
        meshes.add(Sphere::new(0.27)),
        mats.skin.clone(),
        Transform::from_xyz(0.0, 0.86, 0.0).with_scale(Vec3::new(1.10, 1.02, 1.04)),
    );
    // Soft chin
    part(
        parent,
        meshes.add(Sphere::new(0.10)),
        mats.skin.clone(),
        Transform::from_xyz(0.0, 0.68, -0.04).with_scale(Vec3::new(1.15, 0.70, 1.0)),
    );
    // Ears + inner bowls
    for x in [-0.27, 0.27] {
        part(
            parent,
            meshes.add(Sphere::new(0.055)),
            mats.skin.clone(),
            Transform::from_xyz(x, 0.86, 0.02).with_scale(Vec3::new(0.70, 1.05, 0.85)),
        );
        part(
            parent,
            meshes.add(Sphere::new(0.028)),
            mats.skin_shadow.clone(),
            Transform::from_xyz(x * 0.92, 0.86, 0.01).with_scale(Vec3::new(0.55, 0.85, 0.50)),
        );
    }
    // Button nose
    part(
        parent,
        meshes.add(Sphere::new(0.032)),
        mats.skin.clone(),
        Transform::from_xyz(0.0, 0.82, -0.26),
    );
    spawn_eye(parent, meshes, mats, -0.095);
    spawn_eye(parent, meshes, mats, 0.095);
    // Blush
    for x in [-0.16, 0.16] {
        part(
            parent,
            meshes.add(Sphere::new(0.04)),
            mats.blush.clone(),
            Transform::from_xyz(x, 0.78, -0.20).with_scale(Vec3::new(1.35, 0.70, 0.35)),
        );
    }
    // Tiny smile
    part(
        parent,
        meshes.add(Capsule3d::new(0.008, 0.046)),
        mats.lip.clone(),
        Transform::from_xyz(0.0, 0.735, -0.255)
            .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))
            .with_scale(Vec3::new(1.0, 1.0, 0.7)),
    );
    part(
        parent,
        meshes.add(Sphere::new(0.012)),
        mats.lip.clone(),
        Transform::from_xyz(0.0, 0.728, -0.258).with_scale(Vec3::new(1.6, 0.7, 0.6)),
    );
}

fn spawn_eye(
    parent: &mut ChildBuilder,
    meshes: &mut ResMut<Assets<Mesh>>,
    mats: &ChibiMats,
    x: f32,
) {
    let tilt = -0.14 * x.signum();
    part(
        parent,
        meshes.add(Sphere::new(0.074)),
        mats.eye_white.clone(),
        Transform::from_xyz(x, 0.89, -0.215).with_scale(Vec3::new(1.12, 1.32, 0.40)),
    );
    part(
        parent,
        meshes.add(Sphere::new(0.048)),
        mats.iris.clone(),
        Transform::from_xyz(x, 0.885, -0.242).with_scale(Vec3::new(1.0, 1.12, 0.42)),
    );
    part(
        parent,
        meshes.add(Sphere::new(0.026)),
        mats.pupil.clone(),
        Transform::from_xyz(x, 0.883, -0.255).with_scale(Vec3::new(1.0, 1.08, 0.38)),
    );
    // Same-direction sparkles like a Toon Link highlight
    part(
        parent,
        meshes.add(Sphere::new(0.016)),
        mats.shine.clone(),
        Transform::from_xyz(x - 0.014, 0.908, -0.265),
    );
    part(
        parent,
        meshes.add(Sphere::new(0.008)),
        mats.shine.clone(),
        Transform::from_xyz(x + 0.012, 0.868, -0.262),
    );
    part(
        parent,
        meshes.add(Sphere::new(0.06)),
        mats.lash.clone(),
        Transform::from_xyz(x, 0.955, -0.222)
            .with_scale(Vec3::new(1.22, 0.30, 0.48))
            .with_rotation(Quat::from_rotation_x(-0.38) * Quat::from_rotation_z(tilt)),
    );
    part(
        parent,
        meshes.add(Capsule3d::new(0.009, 0.05)),
        mats.hair.clone(),
        Transform::from_xyz(x, 0.995, -0.215)
            .with_rotation(Quat::from_rotation_z(tilt * 1.4) * Quat::from_rotation_x(1.15)),
    );
}

fn spawn_hair(parent: &mut ChildBuilder, meshes: &mut ResMut<Assets<Mesh>>, mats: &ChibiMats) {
    // Helmet-cap volume sitting on the giant head
    part(
        parent,
        meshes.add(Sphere::new(0.285)),
        mats.hair.clone(),
        Transform::from_xyz(0.0, 0.92, 0.03).with_scale(Vec3::new(1.12, 0.92, 1.10)),
    );
    part(
        parent,
        meshes.add(Sphere::new(0.16)),
        mats.hair.clone(),
        Transform::from_xyz(0.0, 0.78, 0.18).with_scale(Vec3::new(1.55, 0.85, 0.75)),
    );
    // Rounded clumps instead of blocky bangs
    let clumps = [
        (
            Vec3::new(0.00, 1.08, -0.04),
            Vec3::splat(0.11),
            mats.hair.clone(),
        ),
        (
            Vec3::new(-0.10, 1.06, -0.08),
            Vec3::new(0.09, 0.10, 0.09),
            mats.hair.clone(),
        ),
        (
            Vec3::new(0.10, 1.06, -0.08),
            Vec3::new(0.09, 0.10, 0.09),
            mats.hair.clone(),
        ),
        (
            Vec3::new(-0.18, 0.98, -0.04),
            Vec3::new(0.08, 0.10, 0.08),
            mats.hair.clone(),
        ),
        (
            Vec3::new(0.18, 0.98, -0.04),
            Vec3::new(0.08, 0.10, 0.08),
            mats.hair.clone(),
        ),
        (
            Vec3::new(-0.16, 0.88, 0.12),
            Vec3::new(0.09, 0.10, 0.09),
            mats.hair.clone(),
        ),
        (
            Vec3::new(0.16, 0.88, 0.12),
            Vec3::new(0.09, 0.10, 0.09),
            mats.hair.clone(),
        ),
        (
            Vec3::new(0.00, 0.94, 0.22),
            Vec3::new(0.12, 0.10, 0.08),
            mats.hair.clone(),
        ),
        (
            Vec3::new(-0.05, 1.12, 0.02),
            Vec3::new(0.07, 0.09, 0.07),
            mats.hair_light.clone(),
        ),
        (
            Vec3::new(0.08, 1.10, 0.06),
            Vec3::new(0.06, 0.07, 0.06),
            mats.hair_light.clone(),
        ),
    ];
    for (pos, rad, mat) in clumps {
        part(
            parent,
            meshes.add(Sphere::new(1.0)),
            mat,
            Transform::from_translation(pos).with_scale(rad),
        );
    }
    // Forehead bangs as rounded capsules, leaving the eyes open
    let bangs = [
        (Vec3::new(0.00, 1.00, -0.20), 0.08, 0.10, 0.18),
        (Vec3::new(-0.09, 0.99, -0.18), 0.07, 0.11, 0.28),
        (Vec3::new(0.09, 0.99, -0.18), 0.07, 0.11, -0.28),
        (Vec3::new(-0.16, 0.96, -0.12), 0.055, 0.08, 0.45),
        (Vec3::new(0.16, 0.96, -0.12), 0.055, 0.08, -0.45),
    ];
    for (pos, r, len, z_rot) in bangs {
        part(
            parent,
            meshes.add(Capsule3d::new(r, len)),
            mats.hair.clone(),
            Transform::from_translation(pos)
                .with_rotation(Quat::from_rotation_x(0.55) * Quat::from_rotation_z(z_rot)),
        );
    }
    // Sideburns
    for x in [-0.24, 0.24] {
        part(
            parent,
            meshes.add(Capsule3d::new(0.03, 0.09)),
            mats.hair.clone(),
            Transform::from_xyz(x, 0.80, -0.08),
        );
    }
    // Cowlick tuft
    part(
        parent,
        meshes.add(Capsule3d::new(0.022, 0.10)),
        mats.hair_light.clone(),
        Transform::from_xyz(-0.03, 1.16, 0.00)
            .with_rotation(Quat::from_rotation_z(0.45) * Quat::from_rotation_x(-0.15)),
    );
}

fn spawn_body(parent: &mut ChildBuilder, meshes: &mut ResMut<Assets<Mesh>>, mats: &ChibiMats) {
    // Almost no neck — head sits on a stubby torso
    part(
        parent,
        meshes.add(Capsule3d::new(0.07, 0.05)),
        mats.skin.clone(),
        Transform::from_xyz(0.0, 0.60, 0.0),
    );
    part(
        parent,
        meshes.add(Capsule3d::new(0.15, 0.16)),
        mats.skin.clone(),
        Transform::from_xyz(0.0, 0.44, 0.0).with_scale(Vec3::new(1.12, 1.0, 0.92)),
    );
    // Soft belly
    part(
        parent,
        meshes.add(Sphere::new(0.12)),
        mats.skin.clone(),
        Transform::from_xyz(0.0, 0.38, -0.04).with_scale(Vec3::new(1.15, 0.90, 1.05)),
    );
    // Shoulders
    for x in [-0.18, 0.18] {
        part(
            parent,
            meshes.add(Sphere::new(0.08)),
            mats.skin.clone(),
            Transform::from_xyz(x, 0.54, 0.0),
        );
    }
    // Hip / butt volume the back flap sits on
    for x in [-0.09, 0.09] {
        part(
            parent,
            meshes.add(Sphere::new(0.09)),
            mats.skin.clone(),
            Transform::from_xyz(x, 0.30, 0.05).with_scale(Vec3::new(1.05, 0.90, 1.15)),
        );
    }
}

fn spawn_loincloth(parent: &mut ChildBuilder, meshes: &mut ResMut<Assets<Mesh>>, mats: &ChibiMats) {
    let cloth = ItemId::LinenLoincloth;
    // Leather cord around the waist
    gear_part(
        parent,
        meshes.add(Torus::new(0.155, 0.175)),
        mats.cord.clone(),
        Transform::from_xyz(0.0, 0.33, 0.0)
            .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
            .with_scale(Vec3::new(1.05, 1.0, 0.55)),
        cloth,
    );
    // Hip knot + gold ring clasp
    gear_part(
        parent,
        meshes.add(Sphere::new(0.035)),
        mats.cord.clone(),
        Transform::from_xyz(0.12, 0.33, -0.14),
        cloth,
    );
    gear_part(
        parent,
        meshes.add(Torus::new(0.018, 0.028)),
        mats.gold.clone(),
        Transform::from_xyz(0.12, 0.33, -0.155).with_rotation(Quat::from_rotation_y(0.4)),
        cloth,
    );
    // Front flap covering junk
    gear_part(
        parent,
        meshes.add(Cuboid::new(0.13, 0.18, 0.035)),
        mats.cloth.clone(),
        Transform::from_xyz(0.0, 0.24, -0.13).with_rotation(Quat::from_rotation_x(-0.08)),
        cloth,
    );
    gear_part(
        parent,
        meshes.add(Cuboid::new(0.05, 0.16, 0.02)),
        mats.cloth_fold.clone(),
        Transform::from_xyz(-0.03, 0.24, -0.145),
        cloth,
    );
    // Back flap covering ass
    gear_part(
        parent,
        meshes.add(Cuboid::new(0.16, 0.17, 0.035)),
        mats.cloth.clone(),
        Transform::from_xyz(0.0, 0.24, 0.13).with_rotation(Quat::from_rotation_x(0.10)),
        cloth,
    );
    gear_part(
        parent,
        meshes.add(Cuboid::new(0.05, 0.15, 0.02)),
        mats.cloth_fold.clone(),
        Transform::from_xyz(0.03, 0.24, 0.145),
        cloth,
    );
    // Crotch wrap so the cloth actually goes between the legs
    gear_part(
        parent,
        meshes.add(Cuboid::new(0.07, 0.04, 0.22)),
        mats.cloth_fold.clone(),
        Transform::from_xyz(0.0, 0.175, 0.0),
        cloth,
    );
    // Cord tails hanging off the knot
    gear_part(
        parent,
        meshes.add(Capsule3d::new(0.012, 0.10)),
        mats.cord.clone(),
        Transform::from_xyz(0.14, 0.26, -0.14).with_rotation(Quat::from_rotation_z(-0.35)),
        cloth,
    );
    gear_part(
        parent,
        meshes.add(Capsule3d::new(0.012, 0.08)),
        mats.cord.clone(),
        Transform::from_xyz(0.10, 0.25, -0.15).with_rotation(Quat::from_rotation_z(0.25)),
        cloth,
    );
}

fn spawn_arms(parent: &mut ChildBuilder, meshes: &mut ResMut<Assets<Mesh>>, mats: &ChibiMats) {
    // Hands sit on the weapon pivots so the gladius and buckler look held
    spawn_arm(parent, meshes, mats, 1.0, SWORD_HAND_POS);
    spawn_arm(parent, meshes, mats, -1.0, SHIELD_HAND_REST_POS);
}

fn spawn_arm(
    parent: &mut ChildBuilder,
    meshes: &mut ResMut<Assets<Mesh>>,
    mats: &ChibiMats,
    side: f32,
    hand: Vec3,
) {
    let shoulder = Vec3::new(0.18 * side, 0.54, 0.0);
    let elbow = Vec3::new(
        (shoulder.x + hand.x) * 0.5,
        (shoulder.y + hand.y) * 0.5,
        (shoulder.z + hand.z) * 0.5,
    );
    part(
        parent,
        meshes.add(Capsule3d::new(0.055, 0.10)),
        mats.skin.clone(),
        Transform::from_translation((shoulder + elbow) * 0.5)
            .with_rotation(Quat::from_rotation_z(-0.22 * side)),
    );
    part(
        parent,
        meshes.add(Sphere::new(0.048)),
        mats.skin.clone(),
        Transform::from_translation(elbow),
    );
    part(
        parent,
        meshes.add(Capsule3d::new(0.048, 0.08)),
        mats.skin.clone(),
        Transform::from_translation((elbow + hand) * 0.5),
    );
    part(
        parent,
        meshes.add(Sphere::new(0.055)),
        mats.skin.clone(),
        Transform::from_translation(hand),
    );
    for i in 0..3 {
        let spread = (i as f32 - 1.0) * 0.022;
        part(
            parent,
            meshes.add(Sphere::new(0.014)),
            mats.skin.clone(),
            Transform::from_xyz(hand.x + spread, hand.y - 0.012, hand.z - 0.035),
        );
    }
    part(
        parent,
        meshes.add(Sphere::new(0.015)),
        mats.skin.clone(),
        Transform::from_xyz(hand.x - 0.035 * side, hand.y + 0.004, hand.z - 0.02),
    );
}

fn spawn_legs(parent: &mut ChildBuilder, meshes: &mut ResMut<Assets<Mesh>>, mats: &ChibiMats) {
    for side in [-1.0, 1.0] {
        part(
            parent,
            meshes.add(Capsule3d::new(0.075, 0.12)),
            mats.skin.clone(),
            Transform::from_xyz(0.09 * side, 0.20, 0.0),
        );
        part(
            parent,
            meshes.add(Sphere::new(0.055)),
            mats.skin.clone(),
            Transform::from_xyz(0.09 * side, 0.12, 0.0),
        );
        part(
            parent,
            meshes.add(Capsule3d::new(0.055, 0.08)),
            mats.skin.clone(),
            Transform::from_xyz(0.09 * side, 0.06, 0.01),
        );
        // Bare round feet
        part(
            parent,
            meshes.add(Sphere::new(0.055)),
            mats.skin.clone(),
            Transform::from_xyz(0.09 * side, 0.028, -0.03).with_scale(Vec3::new(1.05, 0.70, 1.45)),
        );
        for i in 0..3 {
            let spread = (i as f32 - 1.0) * 0.018;
            part(
                parent,
                meshes.add(Sphere::new(0.014)),
                mats.skin.clone(),
                Transform::from_xyz(0.09 * side + spread, 0.018, -0.085),
            );
        }
    }
}

/// Spawns the Gladius and Hoplon buckler on the chibi's hands.
pub fn spawn_player_weapons(
    parent: &mut ChildBuilder,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
) {
    let steel = materials.add(StandardMaterial {
        base_color: BLADE_STEEL,
        metallic: STEEL_METALLIC,
        perceptual_roughness: STEEL_ROUGHNESS,
        ..default()
    });
    let gold_trim = materials.add(StandardMaterial {
        base_color: GOLD_TRIM,
        metallic: GOLD_METALLIC,
        perceptual_roughness: GOLD_ROUGHNESS,
        ..default()
    });
    let eye_dark = materials.add(StandardMaterial {
        base_color: EYE_DARK,
        perceptual_roughness: 0.3,
        ..default()
    });
    let leather = materials.add(StandardMaterial {
        base_color: LEATHER_SANDAL,
        perceptual_roughness: LEATHER_ROUGHNESS,
        ..default()
    });
    let cloth_red = materials.add(StandardMaterial {
        base_color: SHIELD_RED,
        perceptual_roughness: 0.8,
        ..default()
    });

    parent
        .spawn((
            SpatialBundle::from_transform(
                Transform::from_translation(SWORD_HAND_POS)
                    .with_rotation(Quat::from_rotation_x(-0.8) * Quat::from_rotation_z(0.3)),
            ),
            Sword,
            GearVisual(ItemId::TrainingSword),
        ))
        .with_children(|pivot| {
            pivot.spawn(PbrBundle {
                mesh: meshes.add(Cuboid::new(0.042, 0.038, 0.70)),
                material: steel.clone(),
                transform: Transform::from_xyz(0.0, 0.0, -0.36),
                ..default()
            });
            pivot.spawn(PbrBundle {
                mesh: meshes.add(Cuboid::new(0.014, 0.014, 0.50)),
                material: eye_dark.clone(),
                transform: Transform::from_xyz(0.0, 0.0, -0.28),
                ..default()
            });
            pivot.spawn(PbrBundle {
                mesh: meshes.add(Cuboid::new(0.20, 0.038, 0.038)),
                material: gold_trim.clone(),
                transform: Transform::from_xyz(0.0, 0.0, 0.0),
                ..default()
            });
            pivot.spawn(PbrBundle {
                mesh: meshes.add(Capsule3d::new(0.028, 0.14)),
                material: leather.clone(),
                transform: Transform::from_xyz(0.0, 0.0, 0.10)
                    .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
                ..default()
            });
            pivot.spawn(PbrBundle {
                mesh: meshes.add(Sphere::new(0.038)),
                material: gold_trim.clone(),
                transform: Transform::from_xyz(0.0, 0.0, 0.19),
                ..default()
            });
        });

    parent
        .spawn((
            SpatialBundle::from_transform(Transform::from_translation(SHIELD_HAND_REST_POS)),
            Shield,
            GearVisual(ItemId::TrainingShield),
        ))
        .with_children(|pivot| {
            pivot.spawn(PbrBundle {
                mesh: meshes.add(Sphere::new(0.22)),
                material: cloth_red.clone(),
                transform: Transform::from_xyz(0.0, 0.0, 0.0).with_scale(Vec3::new(1.0, 1.0, 0.15)),
                ..default()
            });
            pivot.spawn(PbrBundle {
                mesh: meshes.add(Torus::new(0.20, 0.22)),
                material: gold_trim.clone(),
                transform: Transform::from_xyz(0.0, 0.0, -0.015)
                    .with_scale(Vec3::new(1.0, 1.0, 0.25))
                    .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
                ..default()
            });
            pivot.spawn(PbrBundle {
                mesh: meshes.add(Sphere::new(0.055)),
                material: gold_trim.clone(),
                transform: Transform::from_xyz(0.0, 0.0, -0.035),
                ..default()
            });
        });
}

// ==========================================
// PLAYER SYSTEMS
// ==========================================

pub fn player_movement(
    key_input: Res<ButtonInput<KeyCode>>,
    mouse_input: Res<ButtonInput<MouseButton>>,
    bindings: Res<KeyBindings>,
    time: Res<Time>,
    open: Res<EquipmentMenuOpen>,
    mut query: Query<(&mut Player, &mut Transform)>,
) {
    if open.0 {
        return;
    }
    if let Ok((mut player, mut transform)) = query.get_single_mut() {
        let mut direction = Vec3::ZERO;
        let forward = transform.forward();
        let right = transform.right();
        let forward_vec = Vec3::new(forward.x, 0.0, forward.z).normalize_or_zero();
        let right_vec = Vec3::new(right.x, 0.0, right.z).normalize_or_zero();

        if bindings.pressed(InputAction::MoveForward, &key_input, &mouse_input) {
            direction += forward_vec;
        }
        if bindings.pressed(InputAction::MoveBack, &key_input, &mouse_input) {
            direction -= forward_vec;
        }
        if bindings.pressed(InputAction::MoveLeft, &key_input, &mouse_input) {
            direction -= right_vec;
        }
        if bindings.pressed(InputAction::MoveRight, &key_input, &mouse_input) {
            direction += right_vec;
        }

        if bindings.just_pressed(InputAction::Run, &key_input, &mouse_input) {
            player.is_running = !player.is_running;
        }

        if direction != Vec3::ZERO {
            direction = direction.normalize();
            let mut speed = player.speed;
            if player.is_running {
                speed *= PLAYER_RUN_MULTIPLIER;
            }
            if player.is_blocking {
                speed *= 0.5;
            }
            transform.translation += direction * speed * time.delta_seconds();
            transform.translation.y =
                (player.walk_time * WALK_BOB_FREQUENCY).sin() * WALK_BOB_AMPLITUDE;
            player.was_moving = true;
            player.walk_time += time.delta_seconds();
        } else {
            player.was_moving = false;
            player.walk_time = 0.0;
            transform.translation.y = 0.0;
        }
    }
}

pub fn player_look(
    mut mouse_motion_events: EventReader<MouseMotion>,
    mut query: Query<(&mut Player, &mut Transform)>,
    windows: Query<&Window>,
    settings: Res<GameSettings>,
) {
    let Ok(window) = windows.get_single() else {
        return;
    };
    if window.cursor.grab_mode != CursorGrabMode::Locked {
        return;
    }

    let mut delta = Vec2::ZERO;
    for event in mouse_motion_events.read() {
        delta += event.delta;
    }

    if delta == Vec2::ZERO {
        return;
    }

    if let Ok((mut player, mut transform)) = query.get_single_mut() {
        player.yaw -= delta.x * settings.sensitivity;
        player.pitch -= delta.y * settings.sensitivity;
        player.pitch = player.pitch.clamp(-1.4, 1.4);

        transform.rotation = Quat::from_rotation_y(player.yaw);
    }
}

pub fn camera_toggle(
    key_input: Res<ButtonInput<KeyCode>>,
    mouse_input: Res<ButtonInput<MouseButton>>,
    bindings: Res<KeyBindings>,
    open: Res<EquipmentMenuOpen>,
    mut query: Query<&mut Player>,
) {
    if open.0 {
        return;
    }
    if bindings.just_pressed(InputAction::ToggleCamera, &key_input, &mouse_input) {
        if let Ok(mut player) = query.get_single_mut() {
            player.camera_mode = match player.camera_mode {
                CameraModeSetting::FirstPerson => CameraModeSetting::ThirdPerson,
                CameraModeSetting::ThirdPerson => CameraModeSetting::FirstPerson,
            };
        }
    }
}

pub fn update_camera(
    time: Res<Time>,
    shake: Res<ScreenShake>,
    player_query: Query<(&Player, &Transform), Without<MainCamera>>,
    mut camera_query: Query<&mut Transform, With<MainCamera>>,
) {
    let Ok((player, player_transform)) = player_query.get_single() else {
        return;
    };
    let Ok(mut camera_transform) = camera_query.get_single_mut() else {
        return;
    };

    let rotation = Quat::from_rotation_y(player.yaw) * Quat::from_rotation_x(player.pitch);

    let target_pos = match player.camera_mode {
        CameraModeSetting::FirstPerson => player_transform.translation + CAMERA_FP_OFFSET,
        CameraModeSetting::ThirdPerson => {
            let target = player_transform.translation + CAMERA_TP_TARGET_OFFSET;
            target + rotation * Vec3::new(CAMERA_TP_SHOULDER, 0.0, CAMERA_TP_DISTANCE)
        }
    };

    camera_transform.translation = camera_transform
        .translation
        .lerp(target_pos, time.delta_seconds() * 8.0);
    camera_transform.rotation = camera_transform
        .rotation
        .slerp(rotation, time.delta_seconds() * 8.0);

    if shake.trauma > 0.01 {
        let seed = time.elapsed_seconds() * 100.0;
        let offset = Vec3::new(
            ((seed * 12.9898).sin() * 43758.5453).fract() - 0.5,
            ((seed * 78.233).sin() * 43758.5453).fract() - 0.5,
            0.0,
        ) * shake.trauma
            * 0.4;
        camera_transform.translation += offset;
    }
}

pub fn toggle_player_visibility(
    player_query: Query<&Player, Changed<Player>>,
    mut model_query: Query<&mut Visibility, (With<PlayerModel>, Without<GearVisual>)>,
) {
    if let Ok(player) = player_query.get_single() {
        let visibility = match player.camera_mode {
            CameraModeSetting::FirstPerson => Visibility::Hidden,
            CameraModeSetting::ThirdPerson => Visibility::Visible,
        };
        for mut vis in &mut model_query {
            *vis = visibility;
        }
    }
}
