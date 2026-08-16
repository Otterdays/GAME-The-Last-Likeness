use bevy::prelude::*;

use crate::bindings::InputAction;
use crate::constants::*;
use crate::menu::{BindButton, BindLabel, MenuButton};
use crate::types::{MenuUI, SettingButton};

pub(crate) const CLEAR: Color = Color::srgba(0.0, 0.0, 0.0, 0.0);
pub(crate) const ASH: Color = Color::srgb(0.53, 0.46, 0.36);
pub(crate) const IVORY: Color = Color::srgb(0.82, 0.74, 0.58);

pub(crate) fn spawn_camera(commands: &mut Commands) {
    commands.spawn((Camera2dBundle::default(), MenuUI));
}

pub(crate) fn spawn_framed_stage(
    commands: &mut Commands,
    width: f32,
    content: impl FnOnce(&mut ChildBuilder),
) {
    commands
        .spawn((
            NodeBundle {
                style: Style {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                background_color: BackgroundColor(VELVET),
                ..default()
            },
            MenuUI,
        ))
        .with_children(|root| {
            root.spawn(NodeBundle {
                style: frame_style(width, 7.0),
                border_color: BorderColor(GILT_DIM),
                background_color: BackgroundColor(Color::srgb(0.045, 0.028, 0.021)),
                ..default()
            })
            .with_children(|outer| {
                outer
                    .spawn(NodeBundle {
                        style: frame_style(100.0, 2.0),
                        border_color: BorderColor(GILT),
                        background_color: BackgroundColor(MAHOGANY),
                        ..default()
                    })
                    .with_children(|inner| {
                        inner
                            .spawn(NodeBundle {
                                style: Style {
                                    width: Val::Percent(100.0),
                                    flex_direction: FlexDirection::Column,
                                    align_items: AlignItems::Center,
                                    row_gap: Val::Px(14.0),
                                    padding: UiRect::axes(Val::Px(34.0), Val::Px(26.0)),
                                    border: UiRect::all(Val::Px(1.0)),
                                    position_type: PositionType::Relative,
                                    ..default()
                                },
                                border_color: BorderColor(GILT_DIM),
                                background_color: BackgroundColor(Color::srgb(0.075, 0.042, 0.030)),
                                ..default()
                            })
                            .with_children(content);
                    });
            });
        });
}

fn frame_style(width: f32, border: f32) -> Style {
    Style {
        width: if width > 100.0 {
            Val::Px(width)
        } else {
            Val::Percent(width)
        },
        flex_direction: FlexDirection::Column,
        padding: UiRect::all(Val::Px(5.0)),
        border: UiRect::all(Val::Px(border)),
        ..default()
    }
}

pub(crate) fn spawn_home_title(parent: &mut ChildBuilder) {
    parent
        .spawn(NodeBundle {
            style: Style {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(9.0),
                margin: UiRect::bottom(Val::Px(24.0)),
                padding: UiRect::axes(Val::Px(28.0), Val::Px(18.0)),
                border: UiRect::vertical(Val::Px(1.0)),
                ..default()
            },
            border_color: BorderColor(GILT_DIM),
            background_color: BackgroundColor(Color::srgb(0.055, 0.032, 0.025)),
            ..default()
        })
        .with_children(|title| {
            spawn_rule(title, 62.0);
            spawn_text(title, "The Last Likeness", 38.0, GILT);
            spawn_rule(title, 150.0);
            spawn_text(title, "Steel behind the gilt", 14.0, ASH);
        });
}

pub(crate) fn spawn_page_header(parent: &mut ChildBuilder, heading: &str) {
    spawn_text(parent, heading, 28.0, GILT);
    spawn_rule(parent, 120.0);
}

pub(crate) fn spawn_options_column(parent: &mut ChildBuilder) {
    parent.spawn(column_style(45.0)).with_children(|column| {
        spawn_section_heading(column, "Options");
        spawn_setting_group(column, "Look Sensitivity", &mut |row| {
            spawn_setting_btn(row, "Slow", SettingButton::SensitivityLow);
            spawn_setting_btn(row, "Medium", SettingButton::SensitivityMedium);
            spawn_setting_btn(row, "Fast", SettingButton::SensitivityHigh);
        });
        spawn_setting_group(column, "Shadows", &mut |row| {
            spawn_setting_btn(row, "On", SettingButton::ShadowsOn);
            spawn_setting_btn(row, "Off", SettingButton::ShadowsOff);
        });
    });
}

pub(crate) fn spawn_bindings_column(parent: &mut ChildBuilder) {
    parent.spawn(column_style(48.0)).with_children(|column| {
        spawn_section_heading(column, "Keybinds");
        spawn_text(
            column,
            "Click a bind, then press a key. Esc cancels.",
            12.0,
            ASH,
        );
        spawn_locked_row(column, "Look", "Mouse");
        for action in InputAction::ALL {
            spawn_bind_row(column, action);
        }
    });
}

fn column_style(width: f32) -> NodeBundle {
    NodeBundle {
        style: Style {
            width: Val::Percent(width),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(8.0),
            ..default()
        },
        ..default()
    }
}

fn spawn_section_heading(parent: &mut ChildBuilder, label: &str) {
    spawn_text(parent, label, 17.0, GILT_BRIGHT);
    spawn_rule(parent, 64.0);
}

pub(crate) fn spawn_nav(parent: &mut ChildBuilder, action: MenuButton, label: &str, play: bool) {
    parent
        .spawn((
            ButtonBundle {
                style: Style {
                    width: Val::Px(if play { 260.0 } else { 200.0 }),
                    height: Val::Px(if play { 50.0 } else { 36.0 }),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: if play {
                        UiRect::all(Val::Px(2.0))
                    } else {
                        UiRect::bottom(Val::Px(1.0))
                    },
                    ..default()
                },
                border_color: BorderColor(if play { GILT_DIM } else { CLEAR }),
                background_color: BackgroundColor(if play { GILT } else { CLEAR }),
                ..default()
            },
            action,
        ))
        .with_children(|button| {
            spawn_text(
                button,
                label,
                if play { 21.0 } else { 16.0 },
                if play { VELVET } else { IVORY },
            );
        });
}

fn spawn_setting_group(
    parent: &mut ChildBuilder,
    label: &str,
    buttons: &mut dyn FnMut(&mut ChildBuilder),
) {
    spawn_text(parent, label, 13.0, ASH);
    parent
        .spawn(NodeBundle {
            style: Style {
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(6.0),
                margin: UiRect::bottom(Val::Px(9.0)),
                ..default()
            },
            ..default()
        })
        .with_children(buttons);
}

fn spawn_setting_btn(parent: &mut ChildBuilder, label: &str, setting: SettingButton) {
    parent
        .spawn((
            ButtonBundle {
                style: Style {
                    width: Val::Px(90.0),
                    height: Val::Px(32.0),
                    border: UiRect::all(Val::Px(1.0)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                border_color: BorderColor(GILT_DIM),
                background_color: BackgroundColor(MAHOGANY),
                ..default()
            },
            setting,
        ))
        .with_children(|button| spawn_text(button, label, 13.0, IVORY));
}

fn spawn_bind_row(parent: &mut ChildBuilder, action: InputAction) {
    parent.spawn(row_style()).with_children(|row| {
        spawn_text(row, action.label(), 13.0, ASH);
        row.spawn((
            ButtonBundle {
                style: Style {
                    width: Val::Px(104.0),
                    height: Val::Px(26.0),
                    border: UiRect::all(Val::Px(1.0)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                border_color: BorderColor(GILT_DIM),
                background_color: BackgroundColor(VELVET),
                ..default()
            },
            BindButton(action),
        ))
        .with_children(|button| {
            button.spawn((
                TextBundle::from_section("", text_style(12.0, IVORY)),
                BindLabel(action),
            ));
        });
    });
}

fn spawn_locked_row(parent: &mut ChildBuilder, label: &str, value: &str) {
    parent.spawn(row_style()).with_children(|row| {
        spawn_text(row, label, 13.0, ASH);
        spawn_text(row, value, 12.0, GILT_DIM);
    });
}

fn row_style() -> NodeBundle {
    NodeBundle {
        style: Style {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            ..default()
        },
        ..default()
    }
}

pub(crate) fn spawn_vertical_rule(parent: &mut ChildBuilder) {
    parent.spawn(NodeBundle {
        style: Style {
            width: Val::Px(1.0),
            height: Val::Px(350.0),
            ..default()
        },
        background_color: BackgroundColor(GILT_DIM),
        ..default()
    });
}

pub(crate) fn spawn_corner_marks(parent: &mut ChildBuilder) {
    for (top, left) in [(true, true), (true, false), (false, true), (false, false)] {
        spawn_corner_bar(parent, top, left, true);
        spawn_corner_bar(parent, top, left, false);
    }
}

fn spawn_corner_bar(parent: &mut ChildBuilder, top: bool, left: bool, wide: bool) {
    parent.spawn(NodeBundle {
        style: Style {
            position_type: PositionType::Absolute,
            width: Val::Px(if wide { 22.0 } else { 3.0 }),
            height: Val::Px(if wide { 3.0 } else { 15.0 }),
            top: if top { Val::Px(9.0) } else { Val::Auto },
            bottom: if top { Val::Auto } else { Val::Px(9.0) },
            left: if left { Val::Px(9.0) } else { Val::Auto },
            right: if left { Val::Auto } else { Val::Px(9.0) },
            ..default()
        },
        background_color: BackgroundColor(GILT),
        ..default()
    });
}

fn spawn_rule(parent: &mut ChildBuilder, width: f32) {
    parent.spawn(NodeBundle {
        style: Style {
            width: Val::Px(width),
            height: Val::Px(1.0),
            ..default()
        },
        background_color: BackgroundColor(GILT_DIM),
        ..default()
    });
}

pub(crate) fn spawn_text(parent: &mut ChildBuilder, value: &str, size: f32, color: Color) {
    parent.spawn(TextBundle::from_section(value, text_style(size, color)));
}

fn text_style(size: f32, color: Color) -> TextStyle {
    TextStyle {
        font_size: size,
        color,
        ..default()
    }
}
