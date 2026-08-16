// [TRACE: MAP_PIPELINE.md]
use bevy::prelude::*;
use bevy_yoleck::bevy_egui::egui;
use bevy_yoleck::prelude::*;
use bevy_yoleck::vpeol::prelude::*;

use crate::map::schema::{PlaceableSize, PlaceableSurface, SurfaceKind, TerrainGrid};

pub fn edit_terrain(mut ui: ResMut<YoleckUi>, mut edit: YoleckEdit<&mut TerrainGrid>) {
    let Ok(mut grid) = edit.get_single_mut() else {
        return;
    };
    ui.label("Terrain grid");
    let mut half = grid.half_size;
    if ui
        .add(egui::Slider::new(&mut half, 1..=32).text("Half size"))
        .changed()
    {
        if let Err(err) = grid.resize_keep(half) {
            ui.label(err.0);
        }
    }
    ui.add(egui::Slider::new(&mut grid.tile_size, 0.5..=8.0).text("Tile size"));
    if ui.button("Fill grass").clicked() {
        *grid = TerrainGrid::filled(grid.half_size, grid.tile_size, SurfaceKind::Grass);
    }
}

pub fn edit_placeable_size(mut ui: ResMut<YoleckUi>, mut edit: YoleckEdit<&mut PlaceableSize>) {
    let Ok(mut size) = edit.get_single_mut() else {
        return;
    };
    ui.add(egui::Slider::new(&mut size.width, 0.1..=8.0).text("Width"));
    ui.add(egui::Slider::new(&mut size.height, 0.1..=8.0).text("Height"));
    ui.add(egui::Slider::new(&mut size.depth, 0.1..=8.0).text("Depth"));
}

pub fn edit_placeable_surface(
    mut ui: ResMut<YoleckUi>,
    mut edit: YoleckEdit<&mut PlaceableSurface>,
) {
    let Ok(mut surface) = edit.get_single_mut() else {
        return;
    };
    ui.horizontal(|ui| {
        ui.label("Surface");
        for (label, kind) in [
            ("Grass", SurfaceKind::Grass),
            ("Dirt", SurfaceKind::Dirt),
            ("Stone", SurfaceKind::Stone),
        ] {
            ui.selectable_value(&mut surface.surface, kind, label);
        }
    });
}

pub fn edit_yaw(mut ui: ResMut<YoleckUi>, mut edit: YoleckEdit<&mut Vpeol3dRotation>) {
    let Ok(mut rotation) = edit.get_single_mut() else {
        return;
    };
    let (axis, mut angle) = rotation.0.to_axis_angle();
    if axis.y < 0.0 {
        angle = -angle;
    }
    let mut degrees = angle.to_degrees();
    if ui
        .add(egui::Slider::new(&mut degrees, -180.0..=180.0).text("Yaw"))
        .changed()
    {
        rotation.0 = Quat::from_rotation_y(degrees.to_radians());
    }
}
