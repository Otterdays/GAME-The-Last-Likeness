use bevy::prelude::*;
use bevy_yoleck::bevy_egui::{egui, EguiContexts};
use bevy_yoleck::vpeol::prelude::*;

use bun_rust_game::constants::TILE_SIZE;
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

#[derive(Clone, Copy)]
pub struct HoverInfo {
    pub world: Vec3,
    pub cell: Option<(i32, i32)>,
    pub height: Option<f32>,
    pub surface: Option<SurfaceKind>,
}

#[derive(Resource, Default)]
pub struct EditorHud {
    pub help_open: bool,
    pub last_status: String,
    pub status_age: f32,
    pub hover: Option<HoverInfo>,
    pub paint_cooldown: f32,
}

impl EditorHud {
    pub fn tick(&mut self, dt: f32) {
        self.status_age += dt;
        self.paint_cooldown = (self.paint_cooldown - dt).max(0.0);
    }

    pub fn set_status(&mut self, text: impl Into<String>) {
        self.last_status = text.into();
        self.status_age = 0.0;
    }

    pub fn status(&self) -> Option<&str> {
        if self.last_status.is_empty() || self.status_age > 4.0 {
            None
        } else {
            Some(self.last_status.as_str())
        }
    }
}

pub fn brush_shortcuts(
    keys: Res<ButtonInput<KeyCode>>,
    mut tools: ResMut<EditorTools>,
    mut hud: ResMut<EditorHud>,
    mut contexts: EguiContexts,
) {
    let Some(ctx) = contexts.try_ctx_mut() else {
        return;
    };
    if ctx.wants_keyboard_input() {
        return;
    }
    if keys.just_pressed(KeyCode::F1) {
        hud.help_open = !hud.help_open;
    }
    if keys.just_pressed(KeyCode::Escape) {
        hud.help_open = false;
    }
    apply_mode_keys(&keys, &mut tools);
    apply_adjust_keys(&keys, &mut tools);
}

fn apply_mode_keys(keys: &ButtonInput<KeyCode>, tools: &mut EditorTools) {
    for (mode, _) in BrushMode::ALL {
        let pressed = match mode {
            BrushMode::Raise => keys.just_pressed(KeyCode::Digit1),
            BrushMode::Lower => keys.just_pressed(KeyCode::Digit2),
            BrushMode::Flatten => keys.just_pressed(KeyCode::Digit3),
            BrushMode::Paint => keys.just_pressed(KeyCode::Digit4),
        };
        if pressed {
            tools.brush.mode = mode;
        }
    }
}

fn apply_adjust_keys(keys: &ButtonInput<KeyCode>, tools: &mut EditorTools) {
    if keys.just_pressed(KeyCode::BracketLeft) {
        tools.brush.radius = (tools.brush.radius - 1).max(0);
    }
    if keys.just_pressed(KeyCode::BracketRight) {
        tools.brush.radius = (tools.brush.radius + 1).min(6);
    }
    if keys.just_pressed(KeyCode::Comma) {
        tools.brush.strength = (tools.brush.strength - 0.05).max(0.05);
    }
    if keys.just_pressed(KeyCode::Period) {
        tools.brush.strength = (tools.brush.strength + 0.05).min(2.0);
    }
    if keys.just_pressed(KeyCode::KeyG) {
        tools.snap = !tools.snap;
    }
}

pub fn update_hover(
    time: Res<Time>,
    cameras: Query<&VpeolCameraState>,
    terrains: Query<&TerrainGrid>,
    mut hud: ResMut<EditorHud>,
) {
    hud.tick(time.delta_seconds());
    hud.hover = cursor_on_xz(&cameras).map(|world| hover_at(world, &terrains));
}

fn hover_at(world: Vec3, terrains: &Query<&TerrainGrid>) -> HoverInfo {
    let Some(grid) = terrains.iter().next() else {
        return HoverInfo {
            world,
            cell: None,
            height: None,
            surface: None,
        };
    };
    let cell = grid.world_to_cell(world.x, world.z);
    let sample = cell.and_then(|(gx, gz)| grid.cell(gx, gz).copied());
    HoverInfo {
        world,
        cell,
        height: sample.map(|cell| cell.height),
        surface: sample.map(|cell| cell.surface),
    }
}

pub fn paint_terrain(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut contexts: EguiContexts,
    cameras: Query<&VpeolCameraState>,
    mut terrains: Query<&mut TerrainGrid>,
    tools: Res<EditorTools>,
    mut objects: Query<&mut Vpeol3dPosition, Without<TerrainGrid>>,
    mut hud: ResMut<EditorHud>,
) {
    snap_objects(&tools, &mouse, &terrains, &mut objects);
    let Some(ctx) = contexts.try_ctx_mut() else {
        return;
    };
    if ctx.wants_pointer_input() {
        return;
    }
    let ctrl = keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::ControlRight);
    let just = mouse.just_pressed(MouseButton::Left);
    let held = mouse.pressed(MouseButton::Left) && hud.paint_cooldown <= 0.0;
    if !ctrl || !(just || held) {
        return;
    }
    let Some(hit) = cursor_on_xz(&cameras) else {
        if just {
            hud.set_status("Aim at the ground to paint.");
        }
        return;
    };
    apply_paint_at(&mut terrains, &tools, &mut hud, hit, just);
}

fn snap_objects(
    tools: &EditorTools,
    mouse: &ButtonInput<MouseButton>,
    terrains: &Query<&mut TerrainGrid>,
    objects: &mut Query<&mut Vpeol3dPosition, Without<TerrainGrid>>,
) {
    if !tools.snap || mouse.pressed(MouseButton::Left) {
        return;
    }
    let tile = terrains
        .iter()
        .next()
        .map(|grid| grid.tile_size)
        .filter(|size| *size > 0.0)
        .unwrap_or(TILE_SIZE);
    for mut position in objects.iter_mut() {
        position.0.x = (position.0.x / tile).round() * tile;
        position.0.z = (position.0.z / tile).round() * tile;
    }
}

fn apply_paint_at(
    terrains: &mut Query<&mut TerrainGrid>,
    tools: &EditorTools,
    hud: &mut EditorHud,
    hit: Vec3,
    just: bool,
) {
    let mut changed = 0usize;
    for mut grid in terrains.iter_mut() {
        if let Ok(count) = apply_brush(&mut grid, hit.x, hit.z, tools.brush) {
            changed += count;
        }
    }
    hud.paint_cooldown = 0.1;
    if changed == 0 && just {
        hud.set_status("Off the terrain grid");
    } else if changed > 0 {
        hud.set_status(format!("{changed} tiles · {}", tools.brush.mode.label()));
    }
}

fn cursor_on_xz(cameras: &Query<&VpeolCameraState>) -> Option<Vec3> {
    let camera = cameras.get_single().ok()?;
    let ray = camera.cursor_ray?;
    if ray.direction.y.abs() < 0.0001 {
        return None;
    }
    let t = -ray.origin.y / ray.direction.y;
    (t >= 0.0).then_some(ray.origin + ray.direction * t)
}

pub fn draw_guides(
    mut gizmos: Gizmos,
    hud: Res<EditorHud>,
    tools: Res<EditorTools>,
    terrains: Query<&TerrainGrid>,
) {
    gizmos.line(Vec3::ZERO, Vec3::X * 4.0, Color::srgb(0.78, 0.22, 0.18));
    gizmos.line(Vec3::ZERO, Vec3::Z * 4.0, Color::srgb(0.22, 0.48, 0.86));
    draw_brush_cells(&mut gizmos, &hud, &tools, &terrains);
}

fn draw_brush_cells(
    gizmos: &mut Gizmos,
    hud: &EditorHud,
    tools: &EditorTools,
    terrains: &Query<&TerrainGrid>,
) {
    let Some(hover) = hud.hover else {
        return;
    };
    let color = brush_color(tools.brush.mode, tools.brush.surface);
    gizmos.circle(hover.world + Vec3::Y * 0.06, Dir3::Y, 0.28, color);
    let Some(grid) = terrains.iter().next() else {
        return;
    };
    let Some((cx, cz)) = hover.cell else {
        return;
    };
    let radius = tools.brush.radius;
    for gz in (cz - radius)..=(cz + radius) {
        for gx in (cx - radius)..=(cx + radius) {
            let Some(cell) = grid.cell(gx, gz) else {
                continue;
            };
            let pos = Vec3::new(
                gx as f32 * grid.tile_size,
                cell.height + 0.05,
                gz as f32 * grid.tile_size,
            );
            gizmos.rect(
                pos,
                Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2),
                Vec2::splat(grid.tile_size * 0.9),
                color,
            );
        }
    }
}

fn brush_color(mode: BrushMode, surface: SurfaceKind) -> Color {
    match mode {
        BrushMode::Raise => Color::srgb(0.35, 0.85, 0.45),
        BrushMode::Lower => Color::srgb(0.95, 0.55, 0.2),
        BrushMode::Flatten => Color::srgb(0.95, 0.85, 0.3),
        BrushMode::Paint => {
            let [r, g, b] = surface.rgb();
            Color::srgb(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0)
        }
    }
}
