use bevy::prelude::*;
use bevy_yoleck::bevy_egui::{egui, EguiContexts};
use bevy_yoleck::prelude::*;
use bevy_yoleck::{YoleckDirective, YoleckEditMarker, YoleckManaged};

use bun_rust_game::map::brush::BrushMode;
use bun_rust_game::map::labels::{placeable_is_unique, placeable_title, PLACEABLES};
use bun_rust_game::map::schema::{
    CombatDummyMarker, DoorMarker, FloorMarker, PlayerSpawnMarker, PropMarker, SunMarker,
    SurfaceKind, TerrainGrid, WallMarker,
};

use crate::theme::{world_maker_visuals, GILT, WARN};
use crate::tools::{EditorHud, EditorTools};

pub struct LevelCensus {
    pub terrain: usize,
    pub floors: usize,
    pub walls: usize,
    pub doors: usize,
    pub props: usize,
    pub dummies: usize,
    pub spawns: usize,
    pub suns: usize,
    pub selected: Option<String>,
    pub level: Option<Entity>,
}

impl LevelCensus {
    fn summary(&self) -> String {
        format!(
            "{} terrain · {} walls · {} dummies · {} spawn · {} sun",
            self.terrain, self.walls, self.dummies, self.spawns, self.suns
        )
    }

    fn count(&self, type_name: &str) -> usize {
        match type_name {
            "Terrain" => self.terrain,
            "Floor" => self.floors,
            "Wall" => self.walls,
            "Door" => self.doors,
            "Prop" => self.props,
            "CombatDummy" => self.dummies,
            "PlayerSpawn" => self.spawns,
            "Sun" => self.suns,
            _ => 0,
        }
    }
}

pub fn apply_editor_theme(mut contexts: EguiContexts, mut applied: Local<bool>) {
    if *applied {
        return;
    }
    let Some(ctx) = contexts.try_ctx_mut() else {
        return;
    };
    ctx.set_visuals(world_maker_visuals());
    *applied = true;
}

pub fn level_editor_hint(_world: &mut World) -> impl FnMut(&mut World, &mut egui::Ui) {
    move |_world, ui| {
        ui.label(egui::RichText::new("Files").color(GILT).strong());
        ui.label(
            "Open training_ground.yol, edit, then Save. Game Play loads that file from \
             assets/levels/.",
        );
        ui.separator();
    }
}

pub fn world_maker_ui(
    mut contexts: EguiContexts,
    mut tools: ResMut<EditorTools>,
    mut hud: ResMut<EditorHud>,
    mut writer: EventWriter<YoleckDirective>,
    levels: Query<Entity, With<YoleckKeepLevel>>,
    terrains: Query<(), With<TerrainGrid>>,
    floors: Query<(), With<FloorMarker>>,
    walls: Query<(), With<WallMarker>>,
    doors: Query<(), With<DoorMarker>>,
    props: Query<(), With<PropMarker>>,
    dummies: Query<(), With<CombatDummyMarker>>,
    spawns: Query<(), With<PlayerSpawnMarker>>,
    suns: Query<(), With<SunMarker>>,
    selected: Query<&YoleckManaged, With<YoleckEditMarker>>,
) {
    let Some(ctx) = contexts.try_ctx_mut() else {
        return;
    };
    let census = LevelCensus {
        terrain: terrains.iter().count(),
        floors: floors.iter().count(),
        walls: walls.iter().count(),
        doors: doors.iter().count(),
        props: props.iter().count(),
        dummies: dummies.iter().count(),
        spawns: spawns.iter().count(),
        suns: suns.iter().count(),
        selected: selected
            .get_single()
            .ok()
            .map(|item| item.type_name.clone()),
        level: levels.iter().next(),
    };
    top_bar(ctx, &tools, &mut hud, &census);
    tools_window(ctx, &mut tools, &mut hud, &mut writer, &census);
    status_bar(ctx, &tools, &hud, &census);
    help_window(ctx, &mut hud);
}

fn bar_frame() -> egui::Frame {
    egui::Frame::none()
        .fill(egui::Color32::from_rgb(16, 11, 9))
        .inner_margin(egui::Margin::symmetric(10.0, 6.0))
        .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(90, 64, 28)))
}

fn top_bar(ctx: &egui::Context, tools: &EditorTools, hud: &mut EditorHud, census: &LevelCensus) {
    egui::TopBottomPanel::top("wm_top")
        .frame(bar_frame())
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("World Maker").color(GILT).strong());
                ui.separator();
                ui.label(format!("Brush  {}", tools.brush.mode.label()));
                hover_chip(ui, hud);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Help  F1").clicked() {
                        hud.help_open = !hud.help_open;
                    }
                    let sel = census
                        .selected
                        .as_deref()
                        .map(placeable_title)
                        .unwrap_or("Nothing selected");
                    ui.label(sel);
                });
            });
        });
}

fn hover_chip(ui: &mut egui::Ui, hud: &EditorHud) {
    let Some(hover) = hud.hover else {
        ui.label("Aim at the ground");
        return;
    };
    let Some((gx, gz)) = hover.cell else {
        ui.label("Off grid");
        return;
    };
    let surface = hover.surface.map(SurfaceKind::label).unwrap_or("—");
    let height = hover.height.unwrap_or(0.0);
    ui.label(format!("Tile {gx}, {gz}  {surface}  h={height:.2}"));
}

fn status_bar(ctx: &egui::Context, tools: &EditorTools, hud: &EditorHud, census: &LevelCensus) {
    egui::TopBottomPanel::bottom("wm_bottom")
        .frame(bar_frame())
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(format!(
                    "{} · r{} · snap {}",
                    tools.brush.mode.label(),
                    tools.brush.radius,
                    if tools.snap { "on" } else { "off" }
                ));
                ui.separator();
                ui.label(census.summary());
                if let Some(status) = hud.status() {
                    ui.separator();
                    ui.colored_label(GILT, status);
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label("Ctrl+click paint · Save in Level Editor");
                });
            });
        });
}

fn tools_window(
    ctx: &egui::Context,
    tools: &mut EditorTools,
    hud: &mut EditorHud,
    writer: &mut EventWriter<YoleckDirective>,
    census: &LevelCensus,
) {
    let screen = ctx.screen_rect();
    let pos = egui::pos2((screen.width() - 372.0).max(16.0), 48.0);
    egui::Window::new("World Maker")
        .default_pos(pos)
        .default_width(348.0)
        .resizable(true)
        .show(ctx, |ui| {
            ui.label("Sculpt terrain, place objects, then Save in Level Editor.");
            ui.separator();
            brush_section(ui, tools);
            ui.separator();
            place_section(ui, hud, writer, census);
            ui.separator();
            options_section(ui, tools);
        });
}

fn brush_section(ui: &mut egui::Ui, tools: &mut EditorTools) {
    ui.label(egui::RichText::new("Terrain brush").strong());
    ui.small(tools.brush.mode.hint());
    egui::Grid::new("brush_modes")
        .num_columns(2)
        .show(ui, |ui| {
            for (index, (mode, key)) in BrushMode::ALL.iter().enumerate() {
                let text = format!("{}  ({key})", mode.label());
                ui.selectable_value(&mut tools.brush.mode, *mode, text);
                if index % 2 == 1 {
                    ui.end_row();
                }
            }
        });
    ui.add(
        egui::Slider::new(&mut tools.brush.radius, 0..=6)
            .text("Radius")
            .suffix(" tiles"),
    )
    .on_hover_text("0 = one tile. Shortcuts [ and ]");
    let strength = ui.add_enabled(
        tools.brush.mode.uses_strength(),
        egui::Slider::new(&mut tools.brush.strength, 0.05..=2.0).text("Strength"),
    );
    if !tools.brush.mode.uses_strength() {
        strength.on_hover_text("Used by Raise and Lower. Shortcuts , and .");
    }
    surface_row(ui, tools);
}

fn surface_row(ui: &mut egui::Ui, tools: &mut EditorTools) {
    ui.horizontal(|ui| {
        ui.label("Surface");
        for kind in SurfaceKind::ALL {
            let [r, g, b] = kind.rgb();
            let color = egui::Color32::from_rgb(r, g, b);
            ui.selectable_value(
                &mut tools.brush.surface,
                kind,
                egui::RichText::new(kind.label()).color(color),
            );
        }
    });
    if !tools.brush.mode.uses_surface() {
        ui.small("Surface is used by the Paint brush.");
    }
}

fn place_section(
    ui: &mut egui::Ui,
    hud: &mut EditorHud,
    writer: &mut EventWriter<YoleckDirective>,
    census: &LevelCensus,
) {
    ui.label(egui::RichText::new("Place in the level").strong());
    let Some(level) = census.level else {
        ui.colored_label(WARN, "Load or create a level in Level Editor first.");
        return;
    };
    for kind in PLACEABLES {
        let taken = placeable_is_unique(kind.type_name) && census.count(kind.type_name) > 0;
        ui.horizontal(|ui| {
            let response = ui.add_enabled(
                !taken,
                egui::Button::new(kind.title).min_size(egui::vec2(118.0, 22.0)),
            );
            let response = if taken {
                response.on_hover_text("Already in this level.")
            } else {
                response
            };
            if response.clicked() {
                writer.send(YoleckDirective::spawn_entity(level, kind.type_name, true).into());
                hud.set_status(format!("Placed {}. Drag it, then Save.", kind.title));
            }
            ui.small(kind.blurb);
        });
    }
}

fn options_section(ui: &mut egui::Ui, tools: &mut EditorTools) {
    ui.checkbox(&mut tools.snap, "Snap objects to terrain tiles (G)");
    ui.small("Save: Level Editor → training_ground.yol → Save.");
    ui.small("Play: launch the game and press Play. Walls/doors [WIP] do not block yet.");
}

fn help_window(ctx: &egui::Context, hud: &mut EditorHud) {
    egui::Window::new("World Maker Help")
        .open(&mut hud.help_open)
        .collapsible(false)
        .resizable(false)
        .default_width(440.0)
        .show(ctx, |ui| {
            help_body(ui);
        });
}

fn help_body(ui: &mut egui::Ui) {
    ui.label(egui::RichText::new("Camera").strong());
    help_row(ui, "Right-drag", "Pan");
    help_row(ui, "Middle-drag", "Orbit");
    help_row(ui, "Scroll", "Zoom");
    ui.separator();
    ui.label(egui::RichText::new("Edit").strong());
    help_row(ui, "Left click", "Select an object");
    help_row(ui, "Left drag", "Move it on the ground");
    help_row(ui, "Ctrl + left click", "Paint terrain (hold to repeat)");
    help_row(ui, "1 2 3 4", "Raise, Lower, Flatten, Paint");
    help_row(ui, "[  ]", "Brush radius");
    help_row(ui, ",  .", "Brush strength");
    help_row(ui, "G", "Toggle tile snap");
    help_row(ui, "F1", "This help");
    help_row(
        ui,
        "Click Skelly",
        "Another map tip. Hide from his balloon.",
    );
    ui.separator();
    ui.label("Open training_ground.yol, edit, Save, then Play in the game.");
    ui.small("Walls and doors are [WIP] layout markers. They do not block yet.");
}

fn help_row(ui: &mut egui::Ui, key: &str, action: &str) {
    ui.horizontal(|ui| {
        ui.colored_label(GILT, key);
        ui.label(action);
    });
}
