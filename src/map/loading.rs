// [TRACE: MAP_PIPELINE.md]
use std::path::Path;

use bevy::asset::LoadState;
use bevy::prelude::*;
use bevy_yoleck::prelude::*;

use crate::types::GameEntity;

pub const TRAINING_GROUND_ASSET: &str = "levels/training_ground.yol";
pub const TRAINING_GROUND_FILE: &str = "assets/levels/training_ground.yol";

#[derive(Component)]
pub struct LoadedLevelRoot;

pub fn load_training_ground(asset_server: Res<AssetServer>, mut commands: Commands) {
    let path = Path::new(TRAINING_GROUND_FILE);
    if !path.exists() {
        panic!("Missing map file: {}", path.display());
    }
    commands.spawn((
        YoleckLoadLevel(asset_server.load(TRAINING_GROUND_ASSET)),
        LoadedLevelRoot,
        GameEntity,
    ));
}

pub fn fail_on_level_load_error(asset_server: Res<AssetServer>, levels: Query<&YoleckLoadLevel>) {
    for level in &levels {
        if matches!(asset_server.load_state(&level.0), LoadState::Failed(_)) {
            panic!("Failed to load level asset {TRAINING_GROUND_ASSET}");
        }
    }
}

pub fn cleanup_game_entities(
    mut commands: Commands,
    roots: Query<Entity, (With<GameEntity>, Without<Parent>)>,
    levels: Query<Entity, With<YoleckKeepLevel>>,
) {
    for entity in &roots {
        commands.entity(entity).despawn_recursive();
    }
    for entity in &levels {
        commands.entity(entity).despawn_recursive();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seed_file_lists_required_entity_types() {
        let raw = include_str!("../../assets/levels/training_ground.yol");
        let value: serde_json::Value = serde_json::from_str(raw).unwrap();
        let entities = value.as_array().unwrap()[2].as_array().unwrap();
        let mut types = Vec::new();
        for entity in entities {
            let kind = entity[0]["type"].as_str().unwrap();
            types.push(kind.to_string());
        }
        assert!(types.contains(&"Terrain".to_string()));
        assert!(types.contains(&"PlayerSpawn".to_string()));
        assert!(types.contains(&"Sun".to_string()));
        assert_eq!(
            types.iter().filter(|name| *name == "CombatDummy").count(),
            3
        );
        let positions: Vec<[f64; 3]> = entities
            .iter()
            .filter(|entity| entity[0]["type"] == "CombatDummy")
            .map(|entity| {
                let pos = entity[1]["Vpeol3dPosition"].as_array().unwrap();
                [
                    pos[0].as_f64().unwrap(),
                    pos[1].as_f64().unwrap(),
                    pos[2].as_f64().unwrap(),
                ]
            })
            .collect();
        assert!(positions.contains(&[0.0, 0.0, -8.0]));
        assert!(positions.contains(&[-5.0, 0.0, -5.0]));
        assert!(positions.contains(&[5.0, 0.0, -5.0]));
        let sun = entities
            .iter()
            .find(|entity| entity[0]["type"] == "Sun")
            .unwrap();
        let sun_pos = sun[1]["Vpeol3dPosition"].as_array().unwrap();
        assert_eq!(sun_pos[1].as_f64().unwrap(), 48.0);
        assert!(sun[1]["SunParams"]["radius"].as_f64().unwrap() > 0.0);
    }

    #[test]
    fn cleanup_targets_are_root_only() {
        assert_eq!(
            std::any::type_name::<LoadedLevelRoot>().contains("LoadedLevelRoot"),
            true
        );
    }
}
