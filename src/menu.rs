use bevy::prelude::*;

use crate::bindings::{InputAction, KeyBindings};
use crate::constants::*;
use crate::menu_widgets::*;
use crate::types::{GameSettings, GameState, MenuUI, SettingButton};

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum MenuButton {
    Play,
    OpenSettings,
    Back,
    Quit,
}

#[derive(Component, Clone, Copy)]
pub struct BindButton(pub InputAction);

#[derive(Component, Clone, Copy)]
pub struct BindLabel(pub InputAction);

pub fn setup_main_menu(mut commands: Commands) {
    spawn_camera(&mut commands);
    spawn_framed_stage(&mut commands, 500.0, |panel| {
        spawn_corner_marks(panel);
        spawn_home_title(panel);
        spawn_nav(panel, MenuButton::Play, "Play", true);
        spawn_nav(panel, MenuButton::OpenSettings, "Settings", false);
        spawn_nav(panel, MenuButton::Quit, "Quit", false);
        spawn_text(panel, "v0.1  /  a study in steel", 11.0, GILT_DIM);
    });
}

pub fn setup_settings_menu(mut commands: Commands) {
    spawn_camera(&mut commands);
    spawn_framed_stage(&mut commands, 840.0, |panel| {
        spawn_corner_marks(panel);
        spawn_page_header(panel, "Settings");
        panel
            .spawn(NodeBundle {
                style: Style {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::FlexStart,
                    column_gap: Val::Px(22.0),
                    ..default()
                },
                ..default()
            })
            .with_children(|body| {
                spawn_options_column(body);
                spawn_vertical_rule(body);
                spawn_bindings_column(body);
            });
        spawn_nav(panel, MenuButton::Back, "Back", false);
    });
}

pub fn cleanup_menu(mut commands: Commands, query: Query<Entity, (With<MenuUI>, Without<Parent>)>) {
    for entity in &query {
        commands.entity(entity).despawn_recursive();
    }
}

pub fn nav_interaction(
    mut query: Query<
        (
            &Interaction,
            &MenuButton,
            &mut BackgroundColor,
            &mut BorderColor,
            &Children,
        ),
        (Changed<Interaction>, With<Button>),
    >,
    mut texts: Query<&mut Text>,
    mut next_state: ResMut<NextState<GameState>>,
    mut exit: EventWriter<AppExit>,
) {
    for (interaction, action, mut bg, mut border, children) in &mut query {
        let play = *action == MenuButton::Play;
        match *interaction {
            Interaction::Pressed => match action {
                MenuButton::Play => next_state.set(GameState::InGame),
                MenuButton::OpenSettings => next_state.set(GameState::Settings),
                MenuButton::Back => next_state.set(GameState::MainMenu),
                MenuButton::Quit => {
                    exit.send(AppExit::Success);
                }
            },
            Interaction::Hovered => {
                *bg = BackgroundColor(if play { GILT_BRIGHT } else { MAHOGANY });
                *border = BorderColor(GILT_BRIGHT);
                tint_children(
                    &mut texts,
                    children,
                    if play { VELVET } else { GILT_BRIGHT },
                );
            }
            Interaction::None => {
                *bg = BackgroundColor(if play { GILT } else { CLEAR });
                *border = BorderColor(if play { GILT_DIM } else { CLEAR });
                tint_children(&mut texts, children, if play { VELVET } else { IVORY });
            }
        }
    }
}

pub fn settings_interaction(
    query: Query<(&Interaction, &SettingButton), (Changed<Interaction>, With<Button>)>,
    mut settings: ResMut<GameSettings>,
) {
    for (interaction, button) in &query {
        if *interaction != Interaction::Pressed {
            continue;
        }
        match button {
            SettingButton::SensitivityLow => settings.sensitivity = 0.001,
            SettingButton::SensitivityMedium => settings.sensitivity = 0.002,
            SettingButton::SensitivityHigh => settings.sensitivity = 0.004,
            SettingButton::ShadowsOn => settings.shadows = true,
            SettingButton::ShadowsOff => settings.shadows = false,
        }
    }
}

pub fn update_settings_ui(
    settings: Res<GameSettings>,
    mut query: Query<(
        &SettingButton,
        &mut BackgroundColor,
        &mut BorderColor,
        &Children,
    )>,
    mut texts: Query<&mut Text>,
) {
    for (button, mut bg, mut border, children) in &mut query {
        let selected = match button {
            SettingButton::SensitivityLow => (settings.sensitivity - 0.001).abs() < 0.0001,
            SettingButton::SensitivityMedium => (settings.sensitivity - 0.002).abs() < 0.0001,
            SettingButton::SensitivityHigh => (settings.sensitivity - 0.004).abs() < 0.0001,
            SettingButton::ShadowsOn => settings.shadows,
            SettingButton::ShadowsOff => !settings.shadows,
        };
        *bg = BackgroundColor(if selected { GILT } else { MAHOGANY });
        *border = BorderColor(if selected { GILT_BRIGHT } else { GILT_DIM });
        tint_children(&mut texts, children, if selected { VELVET } else { IVORY });
    }
}

pub fn bind_button_interaction(
    mut query: Query<
        (
            &Interaction,
            &BindButton,
            &mut BackgroundColor,
            &mut BorderColor,
        ),
        (Changed<Interaction>, With<Button>),
    >,
    mut bindings: ResMut<KeyBindings>,
) {
    for (interaction, button, mut bg, mut border) in &mut query {
        match *interaction {
            Interaction::Pressed if bindings.capturing.is_none() => {
                bindings.capturing = Some(button.0);
                bindings.capture_armed = false;
                *bg = BackgroundColor(BURGUNDY);
                *border = BorderColor(GILT_BRIGHT);
            }
            Interaction::Hovered => {
                *bg = BackgroundColor(MAHOGANY);
                *border = BorderColor(GILT);
            }
            Interaction::None => {
                *bg = BackgroundColor(VELVET);
                *border = BorderColor(GILT_DIM);
            }
            _ => {}
        }
    }
}

pub fn update_bind_labels(bindings: Res<KeyBindings>, mut query: Query<(&BindLabel, &mut Text)>) {
    for (label, mut text) in &mut query {
        let capturing = bindings.capturing == Some(label.0);
        text.sections[0].value = if capturing {
            "press key".into()
        } else {
            bindings.get(label.0).label()
        };
        text.sections[0].style.color = if capturing { GILT_BRIGHT } else { IVORY };
    }
}

pub(crate) fn tint_children(texts: &mut Query<&mut Text>, children: &Children, color: Color) {
    for child in children.iter() {
        if let Ok(mut text) = texts.get_mut(*child) {
            text.sections[0].style.color = color;
        }
    }
}
