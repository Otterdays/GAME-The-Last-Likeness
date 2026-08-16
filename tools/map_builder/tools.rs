use bevy::prelude::*;
use bevy_yoleck::bevy_egui::{egui, EguiContexts};
use bevy_yoleck::vpeol::prelude::*;

use bun_rust_game::map::brush::{apply_brush, BrushMode, BrushSettings};
use bun_rust_game::map::schema::{SurfaceKind, TerrainGrid};

#[derive(Resource)]
pub struct EditorTools {
    pub brush: BrushSettings,
    pub snap: bool,
}

impl Default for EditorTools {
    fn default() -> Self {
        Self {
            brush: BrushSettings::default(),
            snap: true,
        }
    }
}

pub fn tools_panel(mut contexts: EguiContexts, mut tools: ResMut<EditorTools>) {
    let Some(ctx) = contexts.try_ctx_mut() else {
        return;
    };
    egui::Window::new("Map Tools").show(ctx, |ui| {
        ui.label("Ctrl+LMB paints the selected terrain.");
        ui.checkbox(&mut tools.snap, "Snap placed objects to tiles");
        ui.separator();
        ui.label("Brush");
        ui.horizontal(|ui| {
            for (label, mode) in [
                ("Raise", BrushMode::Raise),
                ("Lower", BrushMode::Lower),
                ("Flatten", BrushMode::Flatten),
                ("Paint", BrushMode::Paint),
            ] {
                ui.selectable_value(&mut tools.brush.mode, mode, label);
            }
        });
        ui.add(egui::Slider::new(&mut tools.brush.radius, 0..=6).text("Radius"));
        ui.add(egui::Slider::new(&mut tools.brush.strength, 0.05..=2.0).text("Strength"));
        ui.horizontal(|ui| {
            ui.label("Surface");
            for (label, kind) in [
                ("Grass", SurfaceKind::Grass),
                ("Dirt", SurfaceKind::Dirt),
                ("Stone", SurfaceKind::Stone),
            ] {
                ui.selectable_value(&mut tools.brush.surface, kind, label);
            }
        });
        ui.separator();
        ui.label("Palette: Terrain, Floor, Wall, Door, Prop, CombatDummy, PlayerSpawn.");
        ui.label("Save from the Yoleck level panel into assets/levels.");
    });
}

pub fn paint_terrain(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    cameras: Query<&VpeolCameraState>,
    mut terrains: Query<&mut TerrainGrid>,
    tools: Res<EditorTools>,
    mut objects: Query<&mut Vpeol3dPosition, Without<TerrainGrid>>,
) {
    if tools.snap && !mouse.pressed(MouseButton::Left) {
        for mut position in &mut objects {
            position.0.x = (position.0.x / 2.0).round() * 2.0;
            position.0.z = (position.0.z / 2.0).round() * 2.0;
        }
    }

    let ctrl = keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::ControlRight);
    if !ctrl || !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    let Ok(camera) = cameras.get_single() else {
        return;
    };
    let Some(ray) = camera.cursor_ray else {
        return;
    };
    if ray.direction.y.abs() < 0.0001 {
        return;
    }
    let t = -ray.origin.y / ray.direction.y;
    if t < 0.0 {
        return;
    }
    let hit = ray.origin + ray.direction * t;
    for mut grid in &mut terrains {
        let _ = apply_brush(&mut grid, hit.x, hit.z, tools.brush);
    }
}
