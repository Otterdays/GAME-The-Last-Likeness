use std::path::Path;

use bevy::prelude::*;
use bevy_yoleck::bevy_egui::EguiPlugin;
use bevy_yoleck::prelude::*;
use bevy_yoleck::vpeol::prelude::*;
use bevy_yoleck::{YoleckEditorLevelsDirectoryPath, YoleckEditorSections};

use bun_rust_game::map::{self, PopulateMode};
use bun_rust_game::types::GameSettings;

mod camera;
mod skelly;
mod skelly_model;
mod theme;
mod tools;
mod ui;

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "The Last Likeness — World Maker".into(),
            ..default()
        }),
        ..default()
    }))
    .insert_resource(ClearColor(Color::srgb(0.08, 0.09, 0.10)))
    .insert_resource(PopulateMode::Editor)
    .init_resource::<GameSettings>()
    .init_resource::<tools::EditorTools>()
    .init_resource::<skelly::SkellyState>()
    .init_resource::<tools::EditorHud>()
    .add_plugins(EguiPlugin)
    .add_plugins(YoleckPluginForEditor)
    .insert_resource(YoleckEditorLevelsDirectoryPath(
        Path::new(".").join("assets").join("levels"),
    ))
    .add_plugins(Vpeol3dPluginForEditor::topdown())
    .add_plugins(VpeolSelectionCuePlugin::default());
    map::add_map_shared(&mut app);
    map::add_map_editor(&mut app);
    app.world_mut()
        .resource_mut::<YoleckEditorSections>()
        .0
        .insert(0, ui::level_editor_hint.into());
    app.add_systems(Startup, (camera::setup_editor_world, skelly::spawn_skelly))
        .add_systems(
            Update,
            (
                ui::apply_editor_theme,
                skelly::fit_viewport,
                skelly::update_tips,
                ui::world_maker_ui,
                skelly::speech_panel,
                tools::brush_shortcuts,
                tools::update_hover,
                tools::paint_terrain,
                skelly::animate_skelly,
                tools::draw_guides,
            )
                .chain(),
        )
        .run();
}
