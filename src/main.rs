use bevy::prelude::*;
use bevy_yoleck::prelude::*;
use bevy_yoleck::vpeol::prelude::*;

use bun_rust_game::bindings::{capture_rebind, InputAction, KeyBindings};
use bun_rust_game::combat;
use bun_rust_game::constants::GAME_TITLE;
use bun_rust_game::equipment::{self, EquipmentMenuOpen, Loadout};
use bun_rust_game::game;
use bun_rust_game::map::{self, loading, PopulateMode};
use bun_rust_game::menu;
use bun_rust_game::player;
use bun_rust_game::types::{GameSettings, GameState, ScreenShake};

fn main() {
    let mut app = App::new();
    app.init_resource::<GameSettings>()
        .init_resource::<KeyBindings>()
        .init_resource::<Loadout>()
        .init_resource::<EquipmentMenuOpen>()
        .insert_resource(PopulateMode::Game)
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: GAME_TITLE.into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(YoleckPluginForGame)
        .add_plugins(Vpeol3dPluginForGame)
        .init_resource::<ScreenShake>()
        .init_state::<GameState>();
    map::add_map_shared(&mut app);
    app.add_systems(OnEnter(GameState::MainMenu), menu::setup_main_menu)
        .add_systems(OnEnter(GameState::Settings), menu::setup_settings_menu)
        .add_systems(OnExit(GameState::MainMenu), menu::cleanup_menu)
        .add_systems(OnExit(GameState::Settings), menu::cleanup_menu)
        .add_systems(OnExit(GameState::InGame), loading::cleanup_game_entities)
        .add_systems(Update, menu::nav_interaction.run_if(in_menu))
        .add_systems(
            Update,
            (
                menu::settings_interaction,
                menu::update_settings_ui,
                menu::bind_button_interaction,
                capture_rebind,
                menu::update_bind_labels,
            )
                .chain()
                .run_if(in_state(GameState::Settings)),
        )
        .add_systems(
            OnEnter(GameState::InGame),
            (
                game::setup_game,
                loading::load_training_ground,
                equipment::reset_session,
            ),
        )
        .add_systems(
            Update,
            loading::fail_on_level_load_error.run_if(in_state(GameState::InGame)),
        )
        .add_systems(
            Update,
            (
                game::handle_cursor_grab,
                equipment::toggle_menu,
                equipment::slot_clicks,
                equipment::bag_clicks,
                equipment::refresh_ui,
                equipment::sync_gear_visibility,
            )
                .chain()
                .run_if(in_state(GameState::InGame)),
        )
        .add_systems(
            Update,
            (
                player::player_movement,
                player::player_look,
                player::camera_toggle,
                player::update_camera,
                player::toggle_player_visibility,
                game::screen_shake_decay,
                game::update_health_ui,
                combat::player_combat_input,
                combat::sword_swing_animation,
                combat::shield_block_animation,
                combat::melee_hit_detection,
                combat::dummy_system,
                combat::spark_lifetime,
                combat::death_animation_system,
                combat::damage_number_system,
            )
                .run_if(in_state(GameState::InGame)),
        )
        .add_systems(Update, toggle_fullscreen)
        .run();
}

fn in_menu(state: Res<State<GameState>>) -> bool {
    matches!(state.get(), GameState::MainMenu | GameState::Settings)
}

fn toggle_fullscreen(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    bindings: Res<KeyBindings>,
    mut windows: Query<&mut Window>,
) {
    if bindings.capturing.is_some() {
        return;
    }
    if !bindings.just_pressed(InputAction::Fullscreen, &keys, &mouse) {
        return;
    }
    if let Ok(mut window) = windows.get_single_mut() {
        window.mode = match window.mode {
            bevy::window::WindowMode::Windowed => bevy::window::WindowMode::BorderlessFullscreen,
            _ => bevy::window::WindowMode::Windowed,
        };
    }
}
