// [TRACE: MAP_PIPELINE.md]
use bevy::prelude::*;
use bevy_yoleck::bevy_egui::egui;
use bevy_yoleck::prelude::*;
use bevy_yoleck::vpeol::prelude::*;
use bevy_yoleck::YoleckManaged;

use crate::map::labels::{placeable_blurb, placeable_title};
use crate::map::schema::{PlaceableSize, PlaceableSurface, SunParams, SurfaceKind, TerrainGrid};

pub fn edit_selection_intro(mut ui: ResMut<YoleckUi>, edit: YoleckEdit<&YoleckManaged>) {
    let Ok(managed) = edit.get_single() else {
        return;
    };
    ui.label(
        egui::RichText::new(placeable_title(&managed.type_name))
            .strong()
            .size(16.0),
    );
    ui.label(placeable_blurb(&managed.type_name));
    ui.separator();
}

pub fn edit_terrain(mut ui: ResMut<YoleckUi>, mut edit: YoleckEdit<&mut TerrainGrid>) {
    let Ok(mut grid) = edit.get_single_mut() else {
        return;
    };
    let width = grid.width();
    let meters = width as f32 * grid.tile_size;
    ui.label(format!("{width} × {width} tiles ({meters:.0} m across)"));
    ui.small("Cannot drag terrain. Paint with Ctrl+click in World Maker.");
    let mut half = grid.half_size;
    if ui
        .add(egui::Slider::new(&mut half, 1..=32).text("Half-size"))
        .on_hover_text("Tiles from center to edge. 20 makes a 40×40 grid.")
        .changed()
    {
        if let Err(err) = grid.resize_keep(half) {
            ui.colored_label(egui::Color32::from_rgb(220, 80, 60), err.0);
        }
    }
    ui.add(
        egui::Slider::new(&mut grid.tile_size, 0.5..=8.0)
            .text("Tile size")
            .suffix(" m"),
    );
    paint_all_surfaces(ui.as_mut(), &mut grid);
    flatten_or_replace(ui.as_mut(), &mut grid);
}

fn paint_all_surfaces(ui: &mut YoleckUi, grid: &mut TerrainGrid) {
    ui.horizontal(|ui| {
        ui.label("Paint all");
        for kind in SurfaceKind::ALL {
            if surface_button(ui, kind, false).clicked() {
                for cell in &mut grid.cells {
                    cell.surface = kind;
                }
            }
        }
    });
}

fn flatten_or_replace(ui: &mut YoleckUi, grid: &mut TerrainGrid) {
    ui.horizontal(|ui| {
        if ui
            .button("Flatten heights")
            .on_hover_text("Sets every tile height to 0. Surfaces stay.")
            .clicked()
        {
            for cell in &mut grid.cells {
                cell.height = 0.0;
            }
        }
        if ui
            .button("Replace with flat grass")
            .on_hover_text("Wipes heights and surfaces.")
            .clicked()
        {
            *grid = TerrainGrid::filled(grid.half_size, grid.tile_size, SurfaceKind::Grass);
        }
    });
}

pub fn edit_placeable_size(mut ui: ResMut<YoleckUi>, mut edit: YoleckEdit<&mut PlaceableSize>) {
    let Ok(mut size) = edit.get_single_mut() else {
        return;
    };
    ui.label("Size in meters");
    ui.add(
        egui::Slider::new(&mut size.width, 0.1..=8.0)
            .text("Width")
            .suffix(" m"),
    );
    ui.add(
        egui::Slider::new(&mut size.height, 0.1..=8.0)
            .text("Height")
            .suffix(" m"),
    );
    ui.add(
        egui::Slider::new(&mut size.depth, 0.1..=8.0)
            .text("Depth")
            .suffix(" m"),
    );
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
        for kind in SurfaceKind::ALL {
            if surface_button(ui, kind, surface.surface == kind).clicked() {
                surface.surface = kind;
            }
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
        .add(
            egui::Slider::new(&mut degrees, -180.0..=180.0)
                .text("Yaw")
                .suffix("°"),
        )
        .changed()
    {
        rotation.0 = Quat::from_rotation_y(degrees.to_radians());
    }
    ui.horizontal(|ui| {
        ui.label("Snap");
        for (label, deg) in [("0°", 0.0), ("90°", 90.0), ("-90°", -90.0), ("180°", 180.0)] {
            if ui.button(label).clicked() {
                rotation.0 = Quat::from_rotation_y(deg.to_radians());
            }
        }
    });
}

pub fn edit_sun_params(mut ui: ResMut<YoleckUi>, mut edit: YoleckEdit<&mut SunParams>) {
    let Ok(mut params) = edit.get_single_mut() else {
        return;
    };
    ui.small("Drag in the viewport. The yellow knob moves height. Light aims at origin in Play.");
    ui.add(
        egui::Slider::new(&mut params.radius, 1.0..=16.0)
            .text("Radius")
            .suffix(" m"),
    );
    ui.add(
        egui::Slider::new(&mut params.illuminance, 2_000.0..=80_000.0)
            .text("Illuminance")
            .logarithmic(true),
    );
}

fn surface_button(ui: &mut egui::Ui, kind: SurfaceKind, selected: bool) -> egui::Response {
    let [r, g, b] = kind.rgb();
    let color = egui::Color32::from_rgb(r, g, b);
    let mut button = egui::Button::new(egui::RichText::new(kind.label()).color(color));
    if selected {
        button = button.fill(egui::Color32::from_rgb(50, 36, 22));
    }
    ui.add(button)
}
