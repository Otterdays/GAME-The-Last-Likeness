use crate::bindings::{InputAction, KeyBindings};
use crate::constants::{SKY_CLEAR, SUN_AMBIENT};
use crate::equipment::EquipmentMenuOpen;
use crate::types::{GameEntity, MainCamera, Player, PlayerHealthBar, ScreenShake};
use bevy::core_pipeline::bloom::BloomSettings;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::prelude::*;
use bevy::window::CursorGrabMode;

pub fn setup_game(mut commands: Commands, mut windows: Query<&mut Window>) {
    let Ok(mut window) = windows.get_single_mut() else {
        return;
    };
    window.cursor.grab_mode = CursorGrabMode::Locked;
    window.cursor.visible = false;

    commands.insert_resource(ClearColor(SKY_CLEAR));
    commands.insert_resource(AmbientLight {
        color: SUN_AMBIENT,
        brightness: 260.0,
    });
    spawn_game_camera(&mut commands);
    spawn_health_ui(&mut commands);
}

fn spawn_game_camera(commands: &mut Commands) {
    commands.spawn((
        Camera3dBundle {
            camera: Camera {
                hdr: true,
                ..default()
            },
            tonemapping: Tonemapping::TonyMcMapface,
            ..default()
        },
        BloomSettings {
            intensity: 0.28,
            ..BloomSettings::OLD_SCHOOL
        },
        FogSettings {
            color: Color::srgba(0.52, 0.70, 0.90, 1.0),
            directional_light_color: Color::srgba(1.0, 0.92, 0.72, 0.38),
            directional_light_exponent: 22.0,
            falloff: FogFalloff::from_visibility_colors(
                120.0,
                Color::srgb(0.42, 0.60, 0.84),
                Color::srgb(1.0, 0.93, 0.76),
            ),
        },
        MainCamera,
        GameEntity,
    ));
}

fn spawn_health_ui(commands: &mut Commands) {
    commands
        .spawn((
            NodeBundle {
                style: Style {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    align_items: AlignItems::FlexEnd,
                    justify_content: JustifyContent::Center,
                    padding: UiRect::bottom(Val::Px(40.0)),
                    ..default()
                },
                ..default()
            },
            GameEntity,
        ))
        .with_children(|parent| {
            parent
                .spawn(NodeBundle {
                    style: Style {
                        width: Val::Px(400.0),
                        height: Val::Px(24.0),
                        border: UiRect::all(Val::Px(2.0)),
                        padding: UiRect::all(Val::Px(2.0)),
                        ..default()
                    },
                    border_color: BorderColor(Color::srgb(0.2, 0.2, 0.2)),
                    background_color: BackgroundColor(Color::srgb(0.1, 0.1, 0.1)),
                    ..default()
                })
                .with_children(|bg| {
                    bg.spawn((
                        NodeBundle {
                            style: Style {
                                width: Val::Percent(100.0),
                                height: Val::Percent(100.0),
                                ..default()
                            },
                            background_color: BackgroundColor(Color::srgb(0.8, 0.2, 0.2)),
                            ..default()
                        },
                        PlayerHealthBar,
                    ));
                });
        });
}

pub fn handle_cursor_grab(
    mouse_button_input: Res<ButtonInput<MouseButton>>,
    key_input: Res<ButtonInput<KeyCode>>,
    bindings: Res<KeyBindings>,
    open: Res<EquipmentMenuOpen>,
    mut windows: Query<&mut Window>,
) {
    if open.0 {
        return;
    }
    let Ok(mut window) = windows.get_single_mut() else {
        return;
    };
    if mouse_button_input.just_pressed(MouseButton::Left) {
        window.cursor.grab_mode = CursorGrabMode::Locked;
        window.cursor.visible = false;
    }
    if bindings.just_pressed(InputAction::UnlockCursor, &key_input, &mouse_button_input) {
        window.cursor.grab_mode = CursorGrabMode::None;
        window.cursor.visible = true;
    }
}

pub fn screen_shake_decay(time: Res<Time>, mut shake: ResMut<ScreenShake>) {
    if shake.trauma > 0.001 {
        shake.trauma *= (1.0 - time.delta_seconds() * 3.0).max(0.0);
    }
}

pub fn update_health_ui(
    player_query: Query<&Player>,
    mut ui_query: Query<&mut Style, With<PlayerHealthBar>>,
) {
    if let Ok(player) = player_query.get_single() {
        if let Ok(mut style) = ui_query.get_single_mut() {
            let percentage = (player.health / player.max_health).clamp(0.0, 1.0) * 100.0;
            style.width = Val::Percent(percentage);
        }
    }
}
