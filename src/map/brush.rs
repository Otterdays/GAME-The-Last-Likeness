// [TRACE: MAP_PIPELINE.md]
use crate::map::schema::{SurfaceKind, TerrainGrid};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BrushMode {
    #[default]
    Raise,
    Lower,
    Flatten,
    Paint,
}

impl BrushMode {
    pub const ALL: [(BrushMode, &'static str); 4] = [
        (Self::Raise, "1"),
        (Self::Lower, "2"),
        (Self::Flatten, "3"),
        (Self::Paint, "4"),
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Raise => "Raise",
            Self::Lower => "Lower",
            Self::Flatten => "Flatten",
            Self::Paint => "Paint",
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            Self::Raise => "Lifts tiles. Hold Ctrl and click (or drag).",
            Self::Lower => "Sinks tiles. Hold Ctrl and click (or drag).",
            Self::Flatten => "Sets tile height back to 0.",
            Self::Paint => "Changes grass, dirt, or stone. Height stays.",
        }
    }

    pub fn uses_strength(self) -> bool {
        matches!(self, Self::Raise | Self::Lower)
    }

    pub fn uses_surface(self) -> bool {
        matches!(self, Self::Paint)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BrushSettings {
    pub mode: BrushMode,
    pub radius: i32,
    pub strength: f32,
    pub surface: SurfaceKind,
}

impl Default for BrushSettings {
    fn default() -> Self {
        Self {
            mode: BrushMode::Paint,
            radius: 1,
            strength: 0.25,
            surface: SurfaceKind::Dirt,
        }
    }
}

pub fn apply_brush(
    grid: &mut TerrainGrid,
    world_x: f32,
    world_z: f32,
    settings: BrushSettings,
) -> Result<usize, String> {
    if settings.radius < 0 {
        return Err("brush radius must be >= 0".into());
    }
    let Some((cx, cz)) = grid.world_to_cell(world_x, world_z) else {
        return Ok(0);
    };
    let mut changed = 0usize;
    for gz in (cz - settings.radius)..=(cz + settings.radius) {
        for gx in (cx - settings.radius)..=(cx + settings.radius) {
            if let Some(cell) = grid.cell_mut(gx, gz) {
                match settings.mode {
                    BrushMode::Raise => cell.height += settings.strength,
                    BrushMode::Lower => cell.height -= settings.strength,
                    BrushMode::Flatten => cell.height = 0.0,
                    BrushMode::Paint => cell.surface = settings.surface,
                }
                changed += 1;
            }
        }
    }
    Ok(changed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::schema::SurfaceKind;

    #[test]
    fn paint_stays_inside_bounds() {
        let mut grid = TerrainGrid::filled(2, 2.0, SurfaceKind::Grass);
        let changed = apply_brush(
            &mut grid,
            -4.0,
            -4.0,
            BrushSettings {
                mode: BrushMode::Paint,
                radius: 3,
                strength: 1.0,
                surface: SurfaceKind::Stone,
            },
        )
        .unwrap();
        assert!(changed > 0);
        assert_eq!(grid.cell(-2, -2).unwrap().surface, SurfaceKind::Stone);
    }

    #[test]
    fn raise_and_flatten() {
        let mut grid = TerrainGrid::filled(2, 2.0, SurfaceKind::Grass);
        apply_brush(
            &mut grid,
            0.0,
            0.0,
            BrushSettings {
                mode: BrushMode::Raise,
                radius: 0,
                strength: 1.5,
                surface: SurfaceKind::Grass,
            },
        )
        .unwrap();
        assert!((grid.cell(0, 0).unwrap().height - 1.5).abs() < f32::EPSILON);
        apply_brush(
            &mut grid,
            0.0,
            0.0,
            BrushSettings {
                mode: BrushMode::Flatten,
                radius: 0,
                strength: 0.0,
                surface: SurfaceKind::Grass,
            },
        )
        .unwrap();
        assert_eq!(grid.cell(0, 0).unwrap().height, 0.0);
    }

    #[test]
    fn miss_returns_zero() {
        let mut grid = TerrainGrid::filled(1, 2.0, SurfaceKind::Grass);
        let changed = apply_brush(&mut grid, 50.0, 50.0, BrushSettings::default()).unwrap();
        assert_eq!(changed, 0);
    }
}
