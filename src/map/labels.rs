// [TRACE: MAP_PIPELINE.md]
pub struct PlaceableKind {
    pub type_name: &'static str,
    pub title: &'static str,
    pub blurb: &'static str,
}

pub const PLACEABLES: &[PlaceableKind] = &[
    PlaceableKind {
        type_name: "Terrain",
        title: "Terrain",
        blurb: "Ground grid. Paint with Ctrl+click. Keep one per level.",
    },
    PlaceableKind {
        type_name: "Floor",
        title: "Floor",
        blurb: "Thin slab. Drag it onto the grid.",
    },
    PlaceableKind {
        type_name: "Wall",
        title: "Wall [WIP]",
        blurb: "Stone block. Layout only — does not block yet.",
    },
    PlaceableKind {
        type_name: "Door",
        title: "Door [WIP]",
        blurb: "Wood slab. Layout only — does not block yet.",
    },
    PlaceableKind {
        type_name: "Prop",
        title: "Prop crate",
        blurb: "Placeholder crate. Drag and yaw-rotate.",
    },
    PlaceableKind {
        type_name: "CombatDummy",
        title: "Combat dummy",
        blurb: "Training dummy. Hits register when you Play the game.",
    },
    PlaceableKind {
        type_name: "PlayerSpawn",
        title: "Player spawn",
        blurb: "Cyan capsule here. Becomes the player in Play.",
    },
    PlaceableKind {
        type_name: "Sun",
        title: "Sun",
        blurb: "Sky disc, corona, and the world's key light. Drag the knob to raise it.",
    },
];

pub fn placeable_title(type_name: &str) -> &str {
    PLACEABLES
        .iter()
        .find(|kind| kind.type_name == type_name)
        .map(|kind| kind.title)
        .unwrap_or(type_name)
}

pub fn placeable_blurb(type_name: &str) -> &'static str {
    PLACEABLES
        .iter()
        .find(|kind| kind.type_name == type_name)
        .map(|kind| kind.blurb)
        .unwrap_or("Selected object.")
}

pub fn placeable_is_unique(type_name: &str) -> bool {
    matches!(type_name, "Terrain" | "PlayerSpawn" | "Sun")
}
