// [TRACE: MAP_PIPELINE.md]
use bevy::prelude::*;
use bevy_yoleck::prelude::*;
use serde::{Deserialize, Serialize};

use crate::constants::{GRID_HALF_SIZE, TILE_SIZE};

pub const MAP_SCHEMA_VERSION: u32 = 1;
pub const MAX_GRID_HALF_SIZE: i32 = 32;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapError(pub String);

impl std::fmt::Display for MapError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::error::Error for MapError {}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum SurfaceKind {
    #[default]
    Grass,
    Dirt,
    Stone,
}

impl SurfaceKind {
    pub const ALL: [SurfaceKind; 3] = [Self::Grass, Self::Dirt, Self::Stone];

    pub fn label(self) -> &'static str {
        match self {
            Self::Grass => "Grass",
            Self::Dirt => "Dirt",
            Self::Stone => "Stone",
        }
    }

    pub fn rgb(self) -> [u8; 3] {
        match self {
            Self::Grass => [89, 166, 89],
            Self::Dirt => [140, 97, 56],
            Self::Stone => [148, 145, 135],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct TerrainCell {
    pub height: f32,
    pub surface: SurfaceKind,
}

impl Default for TerrainCell {
    fn default() -> Self {
        Self {
            height: 0.0,
            surface: SurfaceKind::Grass,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Component, YoleckComponent)]
pub struct TerrainGrid {
    pub version: u32,
    pub half_size: i32,
    pub tile_size: f32,
    pub cells: Vec<TerrainCell>,
}

impl Default for TerrainGrid {
    fn default() -> Self {
        Self::filled(GRID_HALF_SIZE, TILE_SIZE, SurfaceKind::Grass)
    }
}

impl TerrainGrid {
    pub fn filled(half_size: i32, tile_size: f32, surface: SurfaceKind) -> Self {
        let width = (half_size * 2).max(0) as usize;
        Self {
            version: MAP_SCHEMA_VERSION,
            half_size,
            tile_size,
            cells: vec![
                TerrainCell {
                    height: 0.0,
                    surface
                };
                width * width
            ],
        }
    }

    pub fn width(&self) -> i32 {
        self.half_size * 2
    }

    pub fn expected_len(&self) -> usize {
        let width = self.width() as usize;
        width * width
    }

    pub fn index(&self, gx: i32, gz: i32) -> Option<usize> {
        if gx < -self.half_size || gx >= self.half_size {
            return None;
        }
        if gz < -self.half_size || gz >= self.half_size {
            return None;
        }
        let x = (gx + self.half_size) as usize;
        let z = (gz + self.half_size) as usize;
        Some(z * self.width() as usize + x)
    }

    pub fn cell(&self, gx: i32, gz: i32) -> Option<&TerrainCell> {
        self.cells.get(self.index(gx, gz)?)
    }

    pub fn cell_mut(&mut self, gx: i32, gz: i32) -> Option<&mut TerrainCell> {
        let index = self.index(gx, gz)?;
        self.cells.get_mut(index)
    }

    pub fn world_to_cell(&self, world_x: f32, world_z: f32) -> Option<(i32, i32)> {
        if self.tile_size <= 0.0 {
            return None;
        }
        let gx = (world_x / self.tile_size).round() as i32;
        let gz = (world_z / self.tile_size).round() as i32;
        if self.index(gx, gz).is_some() {
            Some((gx, gz))
        } else {
            None
        }
    }

    pub fn cell_to_world(&self, gx: i32, gz: i32) -> Vec3 {
        let height = self.cell(gx, gz).map(|cell| cell.height).unwrap_or(0.0);
        Vec3::new(
            gx as f32 * self.tile_size,
            height,
            gz as f32 * self.tile_size,
        )
    }

    pub fn normalize(&mut self) -> Result<(), MapError> {
        self.validate_header()?;
        if self.cells.is_empty() {
            *self = Self::filled(self.half_size, self.tile_size, SurfaceKind::Grass);
            return Ok(());
        }
        if self.cells.len() != self.expected_len() {
            return Err(MapError(format!(
                "terrain cells {} != expected {}",
                self.cells.len(),
                self.expected_len()
            )));
        }
        Ok(())
    }

    pub fn validate_header(&self) -> Result<(), MapError> {
        if self.version != MAP_SCHEMA_VERSION {
            return Err(MapError(format!(
                "unsupported map schema version {}",
                self.version
            )));
        }
        if self.half_size <= 0 || self.half_size > MAX_GRID_HALF_SIZE {
            return Err(MapError(format!(
                "half_size {} out of range",
                self.half_size
            )));
        }
        if self.tile_size <= 0.0 {
            return Err(MapError("tile_size must be > 0".into()));
        }
        Ok(())
    }

    pub fn resize_keep(&mut self, new_half: i32) -> Result<(), MapError> {
        let mut next = Self::filled(new_half, self.tile_size, SurfaceKind::Grass);
        next.validate_header()?;
        let old_half = self.half_size;
        for gz in -old_half..old_half {
            for gx in -old_half..old_half {
                if let (Some(src), Some(dst)) = (self.cell(gx, gz), next.cell_mut(gx, gz)) {
                    *dst = *src;
                }
            }
        }
        *self = next;
        Ok(())
    }
}

pub fn normalize_live_terrain(mut grids: Query<&mut TerrainGrid>) {
    for mut grid in &mut grids {
        if grid.cells.is_empty() {
            if let Err(err) = grid.normalize() {
                panic!("invalid terrain: {err}");
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Component, YoleckComponent)]
pub struct PlaceableSize {
    pub width: f32,
    pub height: f32,
    pub depth: f32,
}

impl Default for PlaceableSize {
    fn default() -> Self {
        Self::floor()
    }
}

impl PlaceableSize {
    pub fn floor() -> Self {
        Self {
            width: TILE_SIZE,
            height: 0.12,
            depth: TILE_SIZE,
        }
    }

    pub fn wall() -> Self {
        Self {
            width: TILE_SIZE,
            height: 2.4,
            depth: 0.28,
        }
    }

    pub fn door() -> Self {
        Self {
            width: 1.2,
            height: 2.2,
            depth: 0.16,
        }
    }

    pub fn prop() -> Self {
        Self {
            width: 0.8,
            height: 0.8,
            depth: 0.8,
        }
    }

    pub fn validate(&self) -> Result<(), MapError> {
        if self.width <= 0.0 || self.height <= 0.0 || self.depth <= 0.0 {
            return Err(MapError("placeable size must be positive".into()));
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Component, YoleckComponent)]
pub struct PlaceableSurface {
    pub surface: SurfaceKind,
}

impl Default for PlaceableSurface {
    fn default() -> Self {
        Self {
            surface: SurfaceKind::Stone,
        }
    }
}

#[derive(Component, Clone, Copy, Default)]
pub struct FloorMarker;

#[derive(Component, Clone, Copy, Default)]
pub struct WallMarker;

#[derive(Component, Clone, Copy, Default)]
pub struct DoorMarker;

#[derive(Component, Clone, Copy, Default)]
pub struct PropMarker;

#[derive(Component, Clone, Copy, Default)]
pub struct CombatDummyMarker;

#[derive(Component, Clone, Copy, Default)]
pub struct PlayerSpawnMarker;

#[derive(Component, Clone, Copy, Default)]
pub struct SunMarker;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Component, YoleckComponent)]
pub struct SunParams {
    pub radius: f32,
    pub illuminance: f32,
}

impl Default for SunParams {
    fn default() -> Self {
        Self {
            radius: crate::constants::SUN_DEFAULT_RADIUS,
            illuminance: crate::constants::SUN_DEFAULT_ILLUMINANCE,
        }
    }
}

impl SunParams {
    pub fn validate(&self) -> Result<(), MapError> {
        if self.radius <= 0.0 {
            return Err(MapError("sun radius must be positive".into()));
        }
        if self.illuminance < 0.0 {
            return Err(MapError("sun illuminance must be >= 0".into()));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_matches_world_loop() {
        let grid = TerrainGrid::filled(20, 2.0, SurfaceKind::Grass);
        assert_eq!(grid.expected_len(), 1600);
        assert_eq!(grid.index(-20, -20), Some(0));
        assert_eq!(grid.index(19, 19), Some(1599));
        assert_eq!(grid.index(-21, 0), None);
        let (gx, gz) = grid.world_to_cell(-8.0, -8.0).unwrap();
        assert_eq!((gx, gz), (-4, -4));
    }

    #[test]
    fn empty_cells_normalize_to_filled_grid() {
        let mut grid = TerrainGrid {
            version: MAP_SCHEMA_VERSION,
            half_size: 2,
            tile_size: 2.0,
            cells: Vec::new(),
        };
        grid.normalize().unwrap();
        assert_eq!(grid.cells.len(), 16);
    }

    #[test]
    fn rejects_bad_header() {
        let grid = TerrainGrid {
            version: 99,
            half_size: 2,
            tile_size: 2.0,
            cells: Vec::new(),
        };
        assert!(grid.validate_header().is_err());
    }

    #[test]
    fn size_round_trip() {
        let size = PlaceableSize::wall();
        let json = serde_json::to_string(&size).unwrap();
        let back: PlaceableSize = serde_json::from_str(&json).unwrap();
        assert_eq!(size, back);
        size.validate().unwrap();
    }

    #[test]
    fn sun_params_round_trip() {
        let sun = SunParams::default();
        let json = serde_json::to_string(&sun).unwrap();
        let back: SunParams = serde_json::from_str(&json).unwrap();
        assert_eq!(sun, back);
        sun.validate().unwrap();
    }

    #[test]
    fn sun_params_reject_non_positive_radius() {
        let sun = SunParams {
            radius: 0.0,
            illuminance: 1_000.0,
        };
        assert!(sun.validate().is_err());
    }
}
