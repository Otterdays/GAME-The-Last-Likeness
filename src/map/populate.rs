// [TRACE: MAP_PIPELINE.md]
use bevy::ecs::system::EntityCommands;
use bevy::prelude::*;
use bevy_yoleck::prelude::*;
use bevy_yoleck::vpeol::prelude::*;

use crate::constants::*;
use crate::dummy::attach_combat_dummy;
use crate::map::schema::{
    CombatDummyMarker, DoorMarker, FloorMarker, PlaceableSize, PlaceableSurface, PlayerSpawnMarker,
    PropMarker, SurfaceKind, TerrainGrid, WallMarker,
};
use crate::map::PopulateMode;
use crate::player::insert_player;
use crate::types::GameEntity;

#[derive(Component)]
struct TerrainVisuals;

pub fn populate_terrain(
    mut populate: YoleckPopulate<&TerrainGrid>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    populate.populate(|ctx, mut cmd, grid| {
        let mut grid = grid.clone();
        if let Err(err) = grid.normalize() {
            panic!("invalid terrain: {err}");
        }
        cmd.insert(GameEntity);
        cmd.insert(VpeolWillContainClickableChildren);
        cmd.despawn_descendants();
        let tile_mesh = meshes.add(
            Plane3d::default()
                .mesh()
                .size(grid.tile_size, grid.tile_size),
        );
        let mats = TerrainMats::new(&mut materials);
        cmd.with_children(|parent| {
            let half = grid.half_size;
            for gz in -half..half {
                for gx in -half..half {
                    let Some(cell) = grid.cell(gx, gz) else {
                        continue;
                    };
                    let checker = (gx + gz).rem_euclid(2) == 0;
                    parent.spawn((
                        PbrBundle {
                            mesh: tile_mesh.clone(),
                            material: mats.pick(cell.surface, checker),
                            transform: Transform::from_xyz(
                                gx as f32 * grid.tile_size,
                                cell.height,
                                gz as f32 * grid.tile_size,
                            ),
                            ..default()
                        },
                        TerrainVisuals,
                    ));
                }
            }
        });
        let _ = ctx;
    });
}

struct TerrainMats {
    grass_a: Handle<StandardMaterial>,
    grass_b: Handle<StandardMaterial>,
    dirt_a: Handle<StandardMaterial>,
    dirt_b: Handle<StandardMaterial>,
    stone_a: Handle<StandardMaterial>,
    stone_b: Handle<StandardMaterial>,
}

impl TerrainMats {
    fn new(materials: &mut Assets<StandardMaterial>) -> Self {
        Self {
            grass_a: mat(materials, GRASS_LIGHT),
            grass_b: mat(materials, GRASS_DARK),
            dirt_a: mat(materials, DIRT_LIGHT),
            dirt_b: mat(materials, DIRT_DARK),
            stone_a: mat(materials, STONE_LIGHT),
            stone_b: mat(materials, STONE_DARK),
        }
    }

    fn pick(&self, surface: SurfaceKind, checker: bool) -> Handle<StandardMaterial> {
        match (surface, checker) {
            (SurfaceKind::Grass, true) => self.grass_a.clone(),
            (SurfaceKind::Grass, false) => self.grass_b.clone(),
            (SurfaceKind::Dirt, true) => self.dirt_a.clone(),
            (SurfaceKind::Dirt, false) => self.dirt_b.clone(),
            (SurfaceKind::Stone, true) => self.stone_a.clone(),
            (SurfaceKind::Stone, false) => self.stone_b.clone(),
        }
    }
}

fn mat(materials: &mut Assets<StandardMaterial>, color: Color) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
        base_color: color,
        perceptual_roughness: 0.9,
        ..default()
    })
}

pub fn populate_floor(
    mut populate: YoleckPopulate<(&PlaceableSize, &PlaceableSurface), With<FloorMarker>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    populate.populate(|_ctx, mut cmd, (size, surface)| {
        if let Err(err) = size.validate() {
            panic!("invalid floor: {err}");
        }
        cmd.despawn_descendants();
        let color = match surface.surface {
            SurfaceKind::Grass => GRASS_DARK,
            SurfaceKind::Dirt => DIRT_DARK,
            SurfaceKind::Stone => STONE_LIGHT,
        };
        spawn_box(&mut cmd, &mut meshes, &mut materials, *size, color);
    });
}

pub fn populate_wall(
    mut populate: YoleckPopulate<&PlaceableSize, With<WallMarker>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    populate.populate(|_ctx, mut cmd, size| {
        if let Err(err) = size.validate() {
            panic!("invalid wall: {err}");
        }
        cmd.despawn_descendants();
        spawn_box(&mut cmd, &mut meshes, &mut materials, *size, WALL_STONE);
    });
}

pub fn populate_door(
    mut populate: YoleckPopulate<&PlaceableSize, With<DoorMarker>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    populate.populate(|_ctx, mut cmd, size| {
        if let Err(err) = size.validate() {
            panic!("invalid door: {err}");
        }
        cmd.despawn_descendants();
        spawn_box(&mut cmd, &mut meshes, &mut materials, *size, DOOR_WOOD);
    });
}

pub fn populate_prop(
    mut populate: YoleckPopulate<&PlaceableSize, With<PropMarker>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    populate.populate(|_ctx, mut cmd, size| {
        if let Err(err) = size.validate() {
            panic!("invalid prop: {err}");
        }
        cmd.despawn_descendants();
        spawn_box(&mut cmd, &mut meshes, &mut materials, *size, PROP_CRATE);
    });
}

pub fn populate_combat_dummy(
    mut populate: YoleckPopulate<(), With<CombatDummyMarker>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    populate.populate(|ctx, mut cmd, ()| {
        if !ctx.is_first_time() {
            return;
        }
        attach_combat_dummy(&mut cmd, &mut meshes, &mut materials);
    });
}

pub fn populate_player_spawn(
    mut populate: YoleckPopulate<(), With<PlayerSpawnMarker>>,
    mode: Res<PopulateMode>,
    settings: Option<Res<crate::types::GameSettings>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    populate.populate(|ctx, mut cmd, ()| {
        if !ctx.is_first_time() {
            return;
        }
        match *mode {
            PopulateMode::Editor => {
                cmd.insert((GameEntity, VpeolWillContainClickableChildren));
                let mesh = meshes.add(Capsule3d::new(0.18, 0.55));
                let material = materials.add(StandardMaterial {
                    base_color: Color::srgb(0.2, 0.75, 0.85),
                    unlit: true,
                    ..default()
                });
                cmd.with_children(|parent| {
                    parent.spawn(PbrBundle {
                        mesh,
                        material,
                        transform: Transform::from_xyz(0.0, 0.45, 0.0),
                        ..default()
                    });
                });
            }
            PopulateMode::Game => {
                let speed = settings
                    .as_ref()
                    .map(|value| value.speed)
                    .unwrap_or(PLAYER_DEFAULT_SPEED);
                insert_player(&mut cmd, &mut meshes, &mut materials, speed);
            }
        }
    });
}

fn spawn_box(
    cmd: &mut EntityCommands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    size: PlaceableSize,
    color: Color,
) {
    cmd.insert((GameEntity, VpeolWillContainClickableChildren));
    cmd.with_children(|parent| {
        parent.spawn(PbrBundle {
            mesh: meshes.add(Cuboid::new(size.width, size.height, size.depth)),
            material: materials.add(StandardMaterial {
                base_color: color,
                perceptual_roughness: 0.85,
                ..default()
            }),
            transform: Transform::from_xyz(0.0, size.height * 0.5, 0.0),
            ..default()
        });
    });
}
