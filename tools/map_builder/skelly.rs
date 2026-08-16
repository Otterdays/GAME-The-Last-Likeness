// [TRACE: MAP_PIPELINE.md]
use bevy::prelude::*;
use bevy::render::camera::{ClearColorConfig, Viewport};
use bevy::render::view::RenderLayers;
use bevy::window::PrimaryWindow;
use bevy_yoleck::bevy_egui::{egui, EguiContexts};
use bevy_yoleck::prelude::YoleckKeepLevel;
use bevy_yoleck::{YoleckEditMarker, YoleckManaged};

use bun_rust_game::map::brush::BrushMode;
use bun_rust_game::map::skelly::{assistant_line, idle_len};

use crate::skelly_model;
use crate::theme::GILT;
use crate::tools::EditorTools;

pub const LAYER: usize = 1;
const VIEW_PX: u32 = 220;
const MARGIN_PX: u32 = 12;
const TIP_SECS: f32 = 14.0;
const GREETING_SECS: f32 = 16.0;

#[derive(Component, Clone, Copy)]
pub enum SkellyJoint {
    Root,
    Head,
    Jaw,
    WaveArm,
    Eye,
}

#[derive(Component, Clone, Copy)]
pub struct SkellyRest(pub Transform);

#[derive(Component)]
struct SkellyCamera;

#[derive(Resource)]
pub struct SkellyState {
    pub visible: bool,
    greeting: bool,
    force_idle: bool,
    idle_slot: usize,
    last_selected: String,
    last_brush: BrushMode,
    level_open: bool,
    tip_age: f32,
    wave: f32,
    talk: f32,
    look: Vec2,
}

impl Default for SkellyState {
    fn default() -> Self {
        Self {
            visible: true,
            greeting: true,
            force_idle: false,
            idle_slot: 0,
            last_selected: String::new(),
            last_brush: BrushMode::Paint,
            level_open: false,
            tip_age: 0.0,
            wave: 1.0,
            talk: 1.4,
            look: Vec2::ZERO,
        }
    }
}

impl SkellyState {
    fn poke(&mut self) {
        self.greeting = false;
        self.force_idle = true;
        self.idle_slot = self.idle_slot.wrapping_add(1);
        self.tip_age = 0.0;
        self.wave = 1.0;
        self.talk = 1.1;
    }

    fn on_context_change(&mut self) {
        self.greeting = false;
        self.force_idle = false;
        self.tip_age = 0.0;
        self.wave = 1.0;
        self.talk = 1.0;
    }

    fn selected_kind(&self) -> Option<&str> {
        if self.force_idle || self.last_selected.is_empty() {
            None
        } else {
            Some(self.last_selected.as_str())
        }
    }
}

pub fn spawn_skelly(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Camera3dBundle {
            camera: Camera {
                order: 1,
                clear_color: ClearColorConfig::None,
                ..default()
            },
            transform: Transform::from_xyz(0.52, 0.40, 0.92)
                .looking_at(Vec3::new(0.0, 0.26, 0.0), Vec3::Y),
            ..default()
        },
        RenderLayers::layer(LAYER),
        SkellyCamera,
    ));
    commands.spawn((
        DirectionalLightBundle {
            directional_light: DirectionalLight {
                illuminance: 6_500.0,
                shadows_enabled: false,
                ..default()
            },
            transform: Transform::from_xyz(1.6, 2.4, 2.2).looking_at(Vec3::ZERO, Vec3::Y),
            ..default()
        },
        RenderLayers::layer(LAYER),
    ));
    skelly_model::spawn_skelly_model(&mut commands, &mut meshes, &mut materials);
}

pub fn fit_viewport(
    windows: Query<&Window, With<PrimaryWindow>>,
    mut cameras: Query<&mut Camera, With<SkellyCamera>>,
    state: Res<SkellyState>,
) {
    let Ok(window) = windows.get_single() else {
        return;
    };
    let Ok(mut camera) = cameras.get_single_mut() else {
        return;
    };
    camera.is_active = state.visible;
    let Some(viewport) = corner_viewport(
        window.physical_width(),
        window.physical_height(),
        window.scale_factor(),
    ) else {
        camera.is_active = false;
        return;
    };
    camera.viewport = Some(viewport);
}

pub fn corner_viewport(width: u32, height: u32, scale: f32) -> Option<Viewport> {
    let bar = (38.0 * scale.max(0.5)).ceil() as u32;
    if width < VIEW_PX + MARGIN_PX + 80 || height < VIEW_PX + MARGIN_PX + bar + 80 {
        return None;
    }
    Some(Viewport {
        physical_position: UVec2::new(
            width.saturating_sub(VIEW_PX + MARGIN_PX),
            height.saturating_sub(VIEW_PX + MARGIN_PX + bar),
        ),
        physical_size: UVec2::new(VIEW_PX, VIEW_PX),
        depth: 0.0..1.0,
    })
}

pub fn update_tips(
    time: Res<Time>,
    tools: Res<EditorTools>,
    selected: Query<&YoleckManaged, With<YoleckEditMarker>>,
    levels: Query<Entity, With<YoleckKeepLevel>>,
    mut state: ResMut<SkellyState>,
) {
    let dt = time.delta_seconds();
    state.tip_age += dt;
    state.wave = (state.wave - dt * 1.15).max(0.0);
    state.talk = (state.talk - dt).max(0.0);
    state.level_open = !levels.is_empty();
    let kind = selected
        .get_single()
        .ok()
        .map(|managed| managed.type_name.as_str())
        .unwrap_or("");
    if kind != state.last_selected {
        state.last_selected = kind.to_string();
        state.on_context_change();
    }
    if tools.brush.mode != state.last_brush {
        state.last_brush = tools.brush.mode;
        if kind == "Terrain" {
            state.on_context_change();
        }
    }
    if state.greeting && state.tip_age > GREETING_SECS {
        state.greeting = false;
        state.tip_age = 0.0;
        state.wave = 0.7;
    }
    if !state.greeting && kind.is_empty() && state.tip_age > TIP_SECS {
        state.idle_slot = state.idle_slot.wrapping_add(1) % idle_len().max(1);
        state.tip_age = 0.0;
        state.wave = 0.8;
        state.talk = 0.9;
    }
}

pub fn speech_panel(
    mut contexts: EguiContexts,
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<&Camera, With<SkellyCamera>>,
    tools: Res<EditorTools>,
    mut state: ResMut<SkellyState>,
) {
    let Some(ctx) = contexts.try_ctx_mut() else {
        return;
    };
    if !state.visible {
        show_reopen_chip(ctx, &mut state);
        return;
    }
    let scale = ctx.pixels_per_point().max(0.5);
    let view_h = VIEW_PX as f32 / scale + 38.0;
    if let (Ok(window), Ok(camera)) = (windows.get_single(), cameras.get_single()) {
        track_look_and_hitbox(ctx, window, camera, &mut state);
    }
    let line = assistant_line(
        state.greeting,
        state.level_open,
        state.selected_kind(),
        tools.brush.mode,
        state.idle_slot,
    );
    egui::Window::new("Skelly")
        .anchor(egui::Align2::RIGHT_BOTTOM, [-8.0, -(view_h + 18.0)])
        .collapsible(false)
        .resizable(false)
        .show(ctx, |ui| {
            ui.set_max_width(280.0);
            ui.label(egui::RichText::new("It looks like…").color(GILT).small());
            ui.label(line);
            ui.horizontal(|ui| {
                if ui.button("Another tip").clicked() {
                    state.poke();
                }
                if ui.button("Hide").clicked() {
                    state.visible = false;
                }
            });
        });
}

fn show_reopen_chip(ctx: &egui::Context, state: &mut SkellyState) {
    egui::Window::new("skelly-chip")
        .title_bar(false)
        .anchor(egui::Align2::RIGHT_BOTTOM, [-12.0, -44.0])
        .resizable(false)
        .show(ctx, |ui| {
            if ui.button("Skelly").clicked() {
                state.visible = true;
                state.wave = 1.0;
                state.talk = 0.8;
            }
        });
}

fn track_look_and_hitbox(
    ctx: &egui::Context,
    window: &Window,
    camera: &Camera,
    state: &mut SkellyState,
) {
    let Some(viewport) = camera.viewport.as_ref() else {
        return;
    };
    let scale = ctx.pixels_per_point().max(0.5);
    let min = egui::pos2(
        viewport.physical_position.x as f32 / scale,
        viewport.physical_position.y as f32 / scale,
    );
    let size = egui::vec2(
        viewport.physical_size.x as f32 / scale,
        viewport.physical_size.y as f32 / scale,
    );
    let rect = egui::Rect::from_min_size(min, size);
    egui::Area::new(egui::Id::new("skelly-hitbox"))
        .fixed_pos(rect.min)
        .order(egui::Order::Middle)
        .show(ctx, |ui| {
            let response = ui.allocate_exact_size(size, egui::Sense::click()).0;
            if response.clicked() {
                state.poke();
            }
            if let Some(pos) = window.cursor_position() {
                let pos = egui::pos2(pos.x, pos.y);
                let half = (rect.size() * 0.5).max(egui::vec2(1.0, 1.0));
                let local = (pos - rect.center()) / half;
                state.look = Vec2::new(local.x.clamp(-1.0, 1.0), (-local.y).clamp(-1.0, 1.0));
            }
        });
}

pub fn animate_skelly(
    time: Res<Time>,
    state: Res<SkellyState>,
    mut joints: Query<(&SkellyJoint, &SkellyRest, &mut Transform)>,
) {
    if !state.visible {
        return;
    }
    let t = time.elapsed_seconds();
    let motion = SkellyMotion::from_time(t, &state);
    for (joint, rest, mut transform) in &mut joints {
        *transform = rest.0;
        motion.apply(*joint, rest.0, &mut transform);
    }
}

#[derive(Clone, Copy)]
struct SkellyMotion {
    bob: f32,
    sway: f32,
    blink: f32,
    wave: f32,
    jaw: f32,
    look: Vec2,
}

impl SkellyMotion {
    fn from_time(t: f32, state: &SkellyState) -> Self {
        let wave = if state.wave > 0.0 {
            (t * 11.0).sin() * 0.55 * state.wave
        } else {
            (t * 1.6).sin() * 0.08
        };
        let jaw = if state.talk > 0.0 {
            (t * 18.0).sin().abs() * 0.09 * state.talk
        } else {
            0.0
        };
        Self {
            bob: (t * 2.15).sin() * 0.016,
            sway: (t * 0.85).sin() * 0.10,
            blink: if (t * 0.35).sin() > 0.92 { 0.12 } else { 1.0 },
            wave,
            jaw,
            look: state.look,
        }
    }

    fn apply(self, joint: SkellyJoint, rest: Transform, transform: &mut Transform) {
        match joint {
            SkellyJoint::Root => {
                transform.translation.y += self.bob;
                transform.rotation = Quat::from_rotation_y(self.sway * 0.35);
            }
            SkellyJoint::Head => {
                transform.rotation = Quat::from_euler(
                    EulerRot::YXZ,
                    self.look.x * 0.35 + self.sway * 0.4,
                    self.look.y * 0.18,
                    self.sway * 0.5,
                );
            }
            SkellyJoint::Jaw => {
                transform.rotation = Quat::from_rotation_x(self.jaw);
            }
            SkellyJoint::WaveArm => {
                transform.rotation = rest.rotation * Quat::from_rotation_z(self.wave);
            }
            SkellyJoint::Eye => {
                transform.scale = Vec3::new(1.0, self.blink, 1.0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::corner_viewport;

    #[test]
    fn viewport_sits_in_bottom_right() {
        let view = corner_viewport(1280, 720, 1.0).expect("room for mascot");
        assert_eq!(view.physical_size.x, 220);
        assert_eq!(view.physical_position.x, 1280 - 220 - 12);
        assert_eq!(view.physical_position.y, 720 - 220 - 12 - 38);
    }

    #[test]
    fn tiny_window_hides_viewport() {
        assert!(corner_viewport(200, 200, 1.0).is_none());
    }
}
