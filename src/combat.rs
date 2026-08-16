use crate::bindings::{InputAction, KeyBindings};
use crate::constants::{SHIELD_BLOCK_POS, SHIELD_HAND_REST_POS};
use crate::equipment::{ItemId, Loadout};
use crate::types::{
    CombatDummy, DamageNumber, DeathAnimation, GameEntity, Player, ScreenShake, Shield, Sword,
};
use bevy::prelude::*;
use bevy::window::CursorGrabMode;

#[derive(Component)]
pub struct HitSpark {
    pub lifetime: f32,
}

// ==========================================
// COMBAT INPUT
// ==========================================

pub fn player_combat_input(
    mouse_button_input: Res<ButtonInput<MouseButton>>,
    key_input: Res<ButtonInput<KeyCode>>,
    bindings: Res<KeyBindings>,
    loadout: Res<Loadout>,
    mut query: Query<&mut Player>,
    windows: Query<&Window>,
) {
    let Ok(window) = windows.get_single() else {
        return;
    };
    if window.cursor.grab_mode != CursorGrabMode::Locked {
        return;
    }

    if let Ok(mut player) = query.get_single_mut() {
        if bindings.just_pressed(InputAction::Attack, &key_input, &mouse_button_input)
            && loadout.wears(ItemId::TrainingSword)
            && !player.is_swinging
            && !player.is_blocking
        {
            player.is_swinging = true;
            player.swing_progress = 0.0;
            player.has_hit_this_swing.clear();
        }

        if bindings.pressed(InputAction::Block, &key_input, &mouse_button_input)
            && loadout.wears(ItemId::TrainingShield)
            && !player.is_swinging
        {
            player.is_blocking = true;
        } else if !bindings.pressed(InputAction::Block, &key_input, &mouse_button_input) {
            player.is_blocking = false;
        }
    }
}

// ==========================================
// SWORD SWING ANIMATION
// ==========================================

pub fn sword_swing_animation(
    time: Res<Time>,
    mut player_query: Query<&mut Player>,
    mut sword_query: Query<&mut Transform, With<Sword>>,
) {
    let Ok(mut player) = player_query.get_single_mut() else {
        return;
    };
    let Ok(mut sword_transform) = sword_query.get_single_mut() else {
        return;
    };

    let rest_rot = Quat::from_rotation_x(-0.8) * Quat::from_rotation_z(0.3);
    let wind_up = Quat::from_rotation_y(1.2) * Quat::from_rotation_x(-0.3);
    let strike_rot =
        Quat::from_rotation_y(-1.6) * Quat::from_rotation_x(-0.8) * Quat::from_rotation_z(-0.5);

    if player.is_swinging {
        player.swing_progress += time.delta_seconds() * 3.3;

        if player.swing_progress >= 1.0 {
            player.is_swinging = false;
            player.swing_progress = 0.0;
            player.has_hit_this_swing.clear();
            sword_transform.rotation = rest_rot;
        } else if player.swing_progress < 0.25 {
            let t = player.swing_progress / 0.25;
            sword_transform.rotation = rest_rot.slerp(wind_up, t);
        } else {
            let t = (player.swing_progress - 0.25) / 0.75;
            sword_transform.rotation = wind_up.slerp(strike_rot, t);
        }
    } else {
        // Smoothly return to rest
        sword_transform.rotation = sword_transform
            .rotation
            .slerp(rest_rot, time.delta_seconds() * 15.0);
    }
}

// ==========================================
// SHIELD BLOCK ANIMATION
// ==========================================

pub fn shield_block_animation(
    time: Res<Time>,
    player_query: Query<&Player>,
    mut shield_query: Query<&mut Transform, With<Shield>>,
) {
    let Ok(player) = player_query.get_single() else {
        return;
    };
    let Ok(mut shield_transform) = shield_query.get_single_mut() else {
        return;
    };

    let (target_trans, target_rot) = if player.is_blocking {
        (
            SHIELD_BLOCK_POS,
            Quat::from_rotation_y(0.7) * Quat::from_rotation_x(0.2),
        )
    } else {
        (SHIELD_HAND_REST_POS, Quat::IDENTITY)
    };

    let smooth = time.delta_seconds() * 15.0;
    shield_transform.translation = shield_transform.translation.lerp(target_trans, smooth);
    shield_transform.rotation = shield_transform.rotation.slerp(target_rot, smooth);
}

// ==========================================
// HIT DETECTION
// ==========================================

pub fn melee_hit_detection(
    mut commands: Commands,
    mut player_query: Query<(&mut Player, &Transform)>,
    mut dummy_query: Query<(Entity, &mut CombatDummy, &Transform)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    loadout: Res<Loadout>,
) {
    let Ok((mut player, player_transform)) = player_query.get_single_mut() else {
        return;
    };

    if !player.is_swinging
        || !loadout.wears(ItemId::TrainingSword)
        || !(0.35..=0.75).contains(&player.swing_progress)
    {
        return;
    }

    let forward_flat = {
        let f = player_transform.forward();
        Vec3::new(f.x, 0.0, f.z).normalize_or_zero()
    };

    for (dummy_entity, mut dummy, dummy_transform) in &mut dummy_query {
        if player.has_hit_this_swing.contains(&dummy_entity) {
            continue;
        }

        let to_dummy = dummy_transform.translation - player_transform.translation;
        let distance = to_dummy.length();

        if distance < 1.8 && forward_flat.angle_between(to_dummy.normalize_or_zero()) < 1.0 {
            dummy.health = (dummy.health - 25.0).max(0.0);
            player.has_hit_this_swing.push(dummy_entity);

            // Screen shake
            commands.insert_resource(ScreenShake { trauma: 0.35 });

            // Spark burst (8 particles)
            let hit_pos = dummy_transform.translation + Vec3::Y * 0.9;
            let spark_mat = materials.add(StandardMaterial {
                base_color: Color::srgb(1.0, 0.8, 0.3),
                emissive: LinearRgba::new(4.0, 3.0, 1.0, 1.0),
                ..default()
            });
            let offsets = [
                Vec3::new(0.20, 0.0, 0.0),
                Vec3::new(-0.20, 0.0, 0.0),
                Vec3::new(0.0, 0.20, 0.0),
                Vec3::new(0.0, -0.10, 0.0),
                Vec3::new(0.15, 0.10, 0.15),
                Vec3::new(-0.15, 0.10, -0.15),
                Vec3::new(0.10, 0.15, -0.10),
                Vec3::new(-0.10, -0.05, 0.10),
            ];
            for &offset in &offsets {
                commands.spawn((
                    PbrBundle {
                        mesh: meshes.add(Cuboid::new(0.04, 0.04, 0.04)),
                        material: spark_mat.clone(),
                        transform: Transform::from_translation(hit_pos + offset),
                        ..default()
                    },
                    HitSpark { lifetime: 0.35 },
                    GameEntity,
                ));
            }

            // Flash overlay
            let flash_mat = materials.add(StandardMaterial {
                base_color: Color::srgba(1.0, 1.0, 1.0, 0.6),
                emissive: LinearRgba::new(5.0, 5.0, 5.0, 1.0),
                alpha_mode: AlphaMode::Blend,
                unlit: true,
                ..default()
            });
            commands.spawn((
                PbrBundle {
                    mesh: meshes.add(Sphere::new(0.5)),
                    material: flash_mat,
                    transform: Transform::from_translation(hit_pos),
                    ..default()
                },
                HitSpark { lifetime: 0.15 },
                GameEntity,
            ));

            // Damage number
            commands.spawn((
                Text2dBundle {
                    text: Text::from_section(
                        "25",
                        TextStyle {
                            font_size: 28.0,
                            color: Color::srgb(1.0, 0.85, 0.25),
                            ..default()
                        },
                    ),
                    transform: Transform::from_translation(hit_pos + Vec3::Y * 0.6)
                        .looking_at(Vec3::ZERO, Vec3::Y),
                    ..default()
                },
                DamageNumber { timer: 0.8 },
                GameEntity,
            ));
        }
    }
}

// ==========================================
// DUMMY HEALTH & FLASH FEEDBACK
// ==========================================

pub fn dummy_system(mut commands: Commands, mut dummy_query: Query<(Entity, &mut CombatDummy)>) {
    for (entity, dummy) in &mut dummy_query {
        if dummy.health <= 0.0 {
            commands
                .entity(entity)
                .remove::<CombatDummy>()
                .insert(DeathAnimation { timer: 0.8 });
        }
    }
}

pub fn death_animation_system(
    time: Res<Time>,
    mut commands: Commands,
    mut query: Query<(Entity, &mut DeathAnimation, &mut Transform)>,
) {
    for (entity, mut anim, mut transform) in &mut query {
        anim.timer -= time.delta_seconds();
        if anim.timer <= 0.0 {
            commands.entity(entity).despawn_recursive();
        } else {
            let progress = 1.0 - anim.timer / 0.8;
            transform.translation.y = -progress * 0.6;
            transform.scale = Vec3::splat(1.0 - progress * 0.8);
        }
    }
}

// ==========================================
// HIT SPARK PARTICLES
// ==========================================

pub fn spark_lifetime(
    time: Res<Time>,
    mut commands: Commands,
    mut query: Query<(Entity, &mut HitSpark, &mut Transform)>,
) {
    for (entity, mut spark, mut transform) in &mut query {
        spark.lifetime -= time.delta_seconds();
        if spark.lifetime <= 0.0 {
            commands.entity(entity).despawn_recursive();
        } else {
            transform.translation.y += time.delta_seconds() * 2.0;
            let max_life = 0.35_f32.max(0.01);
            transform.scale = Vec3::splat((spark.lifetime / max_life).max(0.01));
        }
    }
}

pub fn damage_number_system(
    time: Res<Time>,
    mut commands: Commands,
    mut query: Query<(Entity, &mut DamageNumber, &mut Transform, &mut Text)>,
) {
    for (entity, mut dn, mut transform, mut text) in &mut query {
        dn.timer -= time.delta_seconds();
        transform.translation.y += time.delta_seconds() * 1.5;
        if dn.timer <= 0.0 {
            commands.entity(entity).despawn_recursive();
        } else {
            text.sections[0]
                .style
                .color
                .set_alpha((dn.timer / 0.8).min(1.0));
        }
    }
}
