// [TRACE: MAP_PIPELINE.md]
pub mod brush;
pub mod editor;
pub mod loading;
pub mod populate;
pub mod schema;

use bevy::prelude::*;
use bevy_yoleck::prelude::*;
use bevy_yoleck::vpeol::prelude::*;

use crate::map::schema::{
    CombatDummyMarker, DoorMarker, FloorMarker, PlaceableSize, PlaceableSurface, PlayerSpawnMarker,
    PropMarker, TerrainGrid, WallMarker,
};

#[derive(Resource, Clone, Copy, PartialEq, Eq, Debug)]
pub enum PopulateMode {
    Game,
    Editor,
}

pub fn add_map_shared(app: &mut App) {
    app.add_yoleck_entity_type(YoleckEntityType::new("Terrain").with::<TerrainGrid>());
    app.add_yoleck_entity_type({
        YoleckEntityType::new("Floor")
            .with::<Vpeol3dPosition>()
            .with::<PlaceableSize>()
            .with::<PlaceableSurface>()
            .insert_on_init(|| FloorMarker)
            .insert_on_init(PlaceableSize::floor)
    });
    app.add_yoleck_entity_type({
        YoleckEntityType::new("Wall")
            .with::<Vpeol3dPosition>()
            .with::<Vpeol3dRotation>()
            .with::<PlaceableSize>()
            .insert_on_init(|| WallMarker)
            .insert_on_init(PlaceableSize::wall)
    });
    app.add_yoleck_entity_type({
        YoleckEntityType::new("Door")
            .with::<Vpeol3dPosition>()
            .with::<Vpeol3dRotation>()
            .with::<PlaceableSize>()
            .insert_on_init(|| DoorMarker)
            .insert_on_init(PlaceableSize::door)
    });
    app.add_yoleck_entity_type({
        YoleckEntityType::new("Prop")
            .with::<Vpeol3dPosition>()
            .with::<Vpeol3dRotation>()
            .with::<PlaceableSize>()
            .insert_on_init(|| PropMarker)
            .insert_on_init(PlaceableSize::prop)
    });
    app.add_yoleck_entity_type({
        YoleckEntityType::new("CombatDummy")
            .with::<Vpeol3dPosition>()
            .insert_on_init(|| CombatDummyMarker)
    });
    app.add_yoleck_entity_type({
        YoleckEntityType::new("PlayerSpawn")
            .with::<Vpeol3dPosition>()
            .with::<Vpeol3dRotation>()
            .insert_on_init(|| PlayerSpawnMarker)
    });
    app.add_systems(
        YoleckSchedule::Populate,
        (
            populate::populate_terrain,
            populate::populate_floor,
            populate::populate_wall,
            populate::populate_door,
            populate::populate_prop,
            populate::populate_combat_dummy,
            populate::populate_player_spawn,
        ),
    );
    app.add_systems(Update, schema::normalize_live_terrain);
}

pub fn add_map_editor(app: &mut App) {
    app.add_yoleck_edit_system(editor::edit_terrain);
    app.add_yoleck_edit_system(editor::edit_placeable_size);
    app.add_yoleck_edit_system(editor::edit_placeable_surface);
    app.add_yoleck_edit_system(editor::edit_yaw);
}
