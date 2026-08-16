use std::path::Path;

use bevy::prelude::*;
use bevy_yoleck::bevy_egui::EguiPlugin;
use bevy_yoleck::prelude::*;
use bevy_yoleck::vpeol::prelude::*;
use bevy_yoleck::YoleckEditorLevelsDirectoryPath;

use bun_rust_game::map::{self, PopulateMode};
use bun_rust_game::types::GameSettings;

mod camera;
mod tools;

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "The Last Likeness — Map Builder".into(),
            ..default()
        }),
        ..default()
    }))
    .insert_resource(ClearColor(Color::srgb(0.08, 0.09, 0.10)))
    .insert_resource(PopulateMode::Editor)
    .init_resource::<GameSettings>()
    .init_resource::<tools::EditorTools>()
    .add_plugins(EguiPlugin)
    .add_plugins(YoleckPluginForEditor)
    .insert_resource(YoleckEditorLevelsDirectoryPath(
        Path::new(".").join("assets").join("levels"),
    ))
    .add_plugins(Vpeol3dPluginForEditor::topdown())
    .add_plugins(VpeolSelectionCuePlugin::default());
    map::add_map_shared(&mut app);
    map::add_map_editor(&mut app);
    app.add_systems(Startup, camera::setup_editor_world)
        .add_systems(Update, (tools::tools_panel, tools::paint_terrain))
        .run();
}
