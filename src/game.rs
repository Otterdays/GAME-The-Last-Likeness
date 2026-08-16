use crate::bindings::{InputAction, KeyBindings};
use crate::types::{GameEntity, GameSettings, MainCamera, Player, PlayerHealthBar, ScreenShake};
use bevy::prelude::*;
use bevy::window::CursorGrabMode;

pub fn setup_game(
    mut commands: Commands,
    mut windows: Query<&mut Window>,
    settings: Res<GameSettings>,
) {
    let Ok(mut window) = windows.get_single_mut() else {
        return;
    };
    window.cursor.grab_mode = CursorGrabMode::Locked;
    window.cursor.visible = false;

    commands.spawn((
        DirectionalLightBundle {
            directional_light: DirectionalLight {
                shadows_enabled: settings.shadows,
                illuminance: 10_000.0,
                ..default()
            },
            transform: Transform {
                translation: Vec3::new(10.0, 20.0, 10.0),
                rotation: Quat::from_rotation_x(-1.0) * Quat::from_rotation_y(0.5),
                ..default()
            },
            ..default()
        },
        GameEntity,
    ));

    commands.insert_resource(AmbientLight {
        color: Color::WHITE,
        brightness: 400.0,
    });

    commands.spawn((Camera3dBundle::default(), MainCamera, GameEntity));
    spawn_health_ui(&mut commands);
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
    mut windows: Query<&mut Window>,
) {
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
