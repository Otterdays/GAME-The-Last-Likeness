// [TRACE: MAP_PIPELINE.md]
use crate::map::brush::BrushMode;

/// Clippy-style copy for the map-builder mascot. Editor-only; never saved into `.yol`.
pub const GREETING: &str =
    "It looks like you're making a map! I'm Skelly. Click me if you need a bone to pick.";

pub const NEED_LEVEL: &str =
    "It looks like you have no level open! Level Editor → Open training_ground.yol.";

const IDLE: &[&str] = &[
    "Save from the Yoleck panel. Unsaved maps haunt me.",
    "Ctrl+click paints terrain. I don't have skin, so I borrowed a brush.",
    "One PlayerSpawn is plenty. Two and I'll rattle.",
    "Walls and doors are layout only — they won't stop a ghost yet.",
    "Drag the sun's yellow knob to raise it. Light aims at origin in Play.",
    "Snap keeps props on tiles. I stay in this corner on purpose.",
];

pub fn assistant_line(
    greeting: bool,
    level_open: bool,
    selected: Option<&str>,
    brush: BrushMode,
    idle: usize,
) -> &'static str {
    if greeting {
        return GREETING;
    }
    if !level_open {
        return NEED_LEVEL;
    }
    if let Some(kind) = selected {
        return selected_line(kind, brush);
    }
    IDLE[idle % IDLE.len()]
}

fn selected_line(kind: &str, brush: BrushMode) -> &'static str {
    match kind {
        "Terrain" => terrain_line(brush),
        "Floor" => "Floor is a thin slab. Drag it onto the grid, then size it in the inspector.",
        "Wall" => "Walls are stone blocks. Layout only — collision comes later.",
        "Door" => "Doors are wood slabs. They don't open or block yet.",
        "Prop" => "Prop crates yaw-rotate. Snap will kiss them to the tile grid.",
        "CombatDummy" => "That's a training dummy. Hits only count when you Play the game.",
        "PlayerSpawn" => "Cyan capsule here. That's where you pop in on Play.",
        "Sun" => "Sky disc and the world's key light. Drag the knob up so it isn't soup.",
        _ => "Selected object. Inspector sliders on the left, drag in the viewport.",
    }
}

fn terrain_line(brush: BrushMode) -> &'static str {
    match brush {
        BrushMode::Raise => {
            "It looks like you're raising dirt! Hold Ctrl and click. Radius is in World Maker."
        }
        BrushMode::Lower => "Lower sinks tiles. Ctrl+click. I already live underground, no rush.",
        BrushMode::Flatten => "Flatten sets height back to 0. Surfaces stay put.",
        BrushMode::Paint => "Paint swaps grass, dirt, or stone. Height stays. Ctrl+click to stamp.",
    }
}

pub fn idle_len() -> usize {
    IDLE.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greeting_wins() {
        let line = assistant_line(true, false, Some("Wall"), BrushMode::Paint, 0);
        assert_eq!(line, GREETING);
    }

    #[test]
    fn asks_to_open_level() {
        let line = assistant_line(false, false, None, BrushMode::Paint, 0);
        assert_eq!(line, NEED_LEVEL);
    }

    #[test]
    fn selected_wall_is_specific() {
        let line = assistant_line(false, true, Some("Wall"), BrushMode::Raise, 0);
        assert!(line.contains("layout"));
    }

    #[test]
    fn terrain_follows_brush() {
        let raise = assistant_line(false, true, Some("Terrain"), BrushMode::Raise, 0);
        let paint = assistant_line(false, true, Some("Terrain"), BrushMode::Paint, 0);
        assert!(raise.contains("raising"));
        assert!(paint.contains("Paint"));
        assert_ne!(raise, paint);
    }

    #[test]
    fn idle_rotates() {
        let a = assistant_line(false, true, None, BrushMode::Paint, 0);
        let b = assistant_line(false, true, None, BrushMode::Paint, 1);
        assert_ne!(a, b);
        assert_eq!(
            a,
            assistant_line(false, true, None, BrushMode::Paint, idle_len())
        );
    }
}
