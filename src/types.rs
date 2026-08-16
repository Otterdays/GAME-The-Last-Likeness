use bevy::prelude::*;

#[derive(States, Clone, Copy, Default, Eq, PartialEq, Hash, Debug)]
pub enum GameState {
    #[default]
    MainMenu,
    Settings,
    InGame,
}

#[derive(Default, PartialEq, Eq, Clone, Copy, Debug)]
pub enum CameraModeSetting {
    #[default]
    ThirdPerson,
    FirstPerson,
}

#[derive(Resource, Clone, Debug)]
pub struct GameSettings {
    pub sensitivity: f32,
    pub speed: f32,
    pub shadows: bool,
}

impl Default for GameSettings {
    fn default() -> Self {
        Self {
            sensitivity: 0.002, // Medium
            speed: 6.0,         // Normal
            shadows: true,      // On
        }
    }
}

#[derive(Component)]
pub struct Player {
    pub health: f32,
    pub max_health: f32,
    pub speed: f32,
    pub pitch: f32,
    pub yaw: f32,
    pub camera_mode: CameraModeSetting,
    pub is_swinging: bool,
    pub swing_progress: f32,
    pub is_blocking: bool,
    pub has_hit_this_swing: Vec<Entity>,
    pub walk_time: f32,
    pub was_moving: bool,
    pub is_running: bool,
}

#[derive(Component)]
pub struct PlayerHealthBar;

#[derive(Component)]
pub struct PlayerModel;

#[derive(Component)]
pub struct Sword;

#[derive(Component)]
pub struct Shield;

#[derive(Component)]
pub struct CombatDummy {
    pub health: f32,
}

#[derive(Component)]
pub struct MainCamera;

#[derive(Component)]
pub struct MenuUI;

#[derive(Component)]
pub struct GameEntity;

#[derive(Resource, Default)]
pub struct ScreenShake {
    pub trauma: f32,
}

#[derive(Component)]
pub struct DeathAnimation {
    pub timer: f32,
}

#[derive(Component)]
pub struct DamageNumber {
    pub timer: f32,
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingButton {
    SensitivityLow,
    SensitivityMedium,
    SensitivityHigh,
    ShadowsOn,
    ShadowsOff,
}
