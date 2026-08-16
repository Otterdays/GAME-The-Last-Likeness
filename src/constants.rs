use bevy::prelude::*;

// ==========================================
// APPLICATION & META CONSTANTS
// ==========================================
pub const GAME_TITLE: &str = "The Last Likeness";

// ==========================================
// PLAYER MODEL COLORS & MATERIALS
// ==========================================
/// Sun-kissed Mediterranean tan skin tone
pub const SKIN_TAN: Color = Color::srgb(0.84, 0.60, 0.42);
pub const SKIN_SHADOW: Color = Color::srgb(0.72, 0.48, 0.34);
pub const SKIN_ROUGHNESS: f32 = 0.62;

/// Warm chestnut brown hair with a lighter clump highlight
pub const HAIR_BROWN: Color = Color::srgb(0.28, 0.15, 0.08);
pub const HAIR_HIGHLIGHT: Color = Color::srgb(0.42, 0.24, 0.12);
pub const HAIR_ROUGHNESS: f32 = 0.82;

/// Ivory linen loincloth (front flap, back flap, crotch wrap)
pub const LOINCLOTH: Color = Color::srgb(0.93, 0.88, 0.78);
pub const LOINCLOTH_FOLD: Color = Color::srgb(0.82, 0.76, 0.64);
pub const LOINCLOTH_ROUGHNESS: f32 = 0.88;

/// Leather waist cord tying the loincloth
pub const WAIST_CORD: Color = Color::srgb(0.38, 0.22, 0.12);
pub const CORD_ROUGHNESS: f32 = 0.80;

/// Polished gold clasp, pommel & shield rim
pub const GOLD_TRIM: Color = Color::srgb(0.85, 0.65, 0.15);
pub const GOLD_METALLIC: f32 = 0.90;
pub const GOLD_ROUGHNESS: f32 = 0.25;

/// Grip wrap leftover for weapons
pub const LEATHER_SANDAL: Color = Color::srgb(0.36, 0.22, 0.12);
pub const LEATHER_ROUGHNESS: f32 = 0.80;

/// Nintendo-style eyes: white, brown iris, pupil, shine, lash
pub const EYE_WHITE: Color = Color::srgb(0.98, 0.97, 0.95);
pub const EYE_IRIS: Color = Color::srgb(0.34, 0.18, 0.09);
pub const EYE_DARK: Color = Color::srgb(0.08, 0.05, 0.04);
pub const EYE_SHINE: Color = Color::srgb(1.0, 1.0, 1.0);
pub const EYE_LASH: Color = Color::srgb(0.12, 0.07, 0.05);

/// Soft rosy cheek blush and tiny lip
pub const BLUSH_PINK: Color = Color::srgb(0.90, 0.50, 0.46);
pub const LIP_ROSE: Color = Color::srgb(0.78, 0.42, 0.38);

/// Weapons materials
pub const BLADE_STEEL: Color = Color::srgb(0.70, 0.70, 0.75);
pub const STEEL_METALLIC: f32 = 0.80;
pub const STEEL_ROUGHNESS: f32 = 0.20;
pub const SHIELD_RED: Color = Color::srgb(0.65, 0.15, 0.12);

// ==========================================
// PLAYER DIMENSIONS & CAMERA OFFSETS
// ==========================================
pub const PLAYER_DEFAULT_HEALTH: f32 = 100.0;
pub const PLAYER_DEFAULT_SPEED: f32 = 6.0;
pub const PLAYER_RUN_MULTIPLIER: f32 = 10.0 / 6.0;

/// Camera eye height in first-person mode (chibi eye line)
pub const CAMERA_FP_OFFSET: Vec3 = Vec3::new(0.0, 0.90, 0.0);

/// Camera target focal point in third-person mode
pub const CAMERA_TP_TARGET_OFFSET: Vec3 = Vec3::new(0.0, 0.72, 0.0);

/// Over-shoulder offset so the big chibi head/face reads in third person
pub const CAMERA_TP_SHOULDER: f32 = 0.55;

/// Camera distance behind player in third-person mode
pub const CAMERA_TP_DISTANCE: f32 = 3.4;

/// Walking head/body bobbing amplitude & frequency
pub const WALK_BOB_FREQUENCY: f32 = 9.0;
pub const WALK_BOB_AMPLITUDE: f32 = 0.04;

// ==========================================
// WEAPON REST & COMBAT ANIMATION OFFSETS
// ==========================================
pub const SWORD_HAND_POS: Vec3 = Vec3::new(0.32, 0.38, 0.02);
pub const SHIELD_HAND_REST_POS: Vec3 = Vec3::new(-0.32, 0.40, -0.12);
pub const SHIELD_BLOCK_POS: Vec3 = Vec3::new(-0.10, 0.42, -0.30);

// ==========================================
// WORLD & ENVIRONMENT COLORS
// ==========================================
pub const GRASS_LIGHT: Color = Color::srgb(0.35, 0.65, 0.35);
pub const GRASS_DARK: Color = Color::srgb(0.25, 0.55, 0.25);
pub const DIRT_LIGHT: Color = Color::srgb(0.55, 0.38, 0.22);
pub const DIRT_DARK: Color = Color::srgb(0.42, 0.28, 0.16);
pub const STONE_LIGHT: Color = Color::srgb(0.58, 0.57, 0.53);
pub const STONE_DARK: Color = Color::srgb(0.40, 0.40, 0.38);
pub const WALL_STONE: Color = Color::srgb(0.48, 0.46, 0.42);
pub const DOOR_WOOD: Color = Color::srgb(0.40, 0.24, 0.12);
pub const PROP_CRATE: Color = Color::srgb(0.50, 0.32, 0.16);
pub const TILE_SIZE: f32 = 2.0;
pub const GRID_HALF_SIZE: i32 = 20;

/// Stylized sun disc, corona, and key light
pub const SUN_CORE: Color = Color::srgb(1.0, 0.98, 0.90);
pub const SUN_PHOTOSPHERE: Color = Color::srgb(1.0, 0.78, 0.28);
pub const SUN_CORONA: Color = Color::srgb(1.0, 0.52, 0.16);
pub const SUN_FLARE: Color = Color::srgb(1.0, 0.84, 0.48);
pub const SUN_RING: Color = Color::srgb(1.0, 0.72, 0.32);
pub const SUN_LIGHT: Color = Color::srgb(1.0, 0.94, 0.82);
pub const SUN_AMBIENT: Color = Color::srgb(1.0, 0.93, 0.84);
pub const SKY_CLEAR: Color = Color::srgb(0.38, 0.60, 0.88);
pub const SUN_DEFAULT_RADIUS: f32 = 5.5;
pub const SUN_DEFAULT_ILLUMINANCE: f32 = 22_000.0;

// Dummy Materials
pub const WOOD_MAT: Color = Color::srgb(0.42, 0.28, 0.13);
pub const WOOD_DARK: Color = Color::srgb(0.30, 0.20, 0.10);
pub const STRAW_MAT: Color = Color::srgb(0.72, 0.58, 0.28);
pub const STRAW_LIGHT: Color = Color::srgb(0.80, 0.68, 0.38);
pub const SACK_MAT: Color = Color::srgb(0.58, 0.44, 0.22);
pub const ROPE_MAT: Color = Color::srgb(0.38, 0.30, 0.18);
pub const IRON_MAT: Color = Color::srgb(0.35, 0.33, 0.30);
pub const TARGET_RED: Color = Color::srgb(0.65, 0.12, 0.08);

// ==========================================
// UI / MENU PALETTE
// ==========================================
pub const VELVET: Color = Color::srgb(0.025, 0.018, 0.016);
pub const MAHOGANY: Color = Color::srgb(0.10, 0.055, 0.038);
pub const CREAM: Color = Color::srgb(0.90, 0.83, 0.68);
pub const CREAM_DEEP: Color = Color::srgb(0.84, 0.76, 0.60);
pub const INK: Color = Color::srgb(0.16, 0.10, 0.07);
pub const INK_SOFT: Color = Color::srgb(0.38, 0.28, 0.18);
pub const GILT: Color = Color::srgb(0.57, 0.41, 0.16);
pub const GILT_DIM: Color = Color::srgb(0.31, 0.22, 0.10);
pub const GILT_BRIGHT: Color = Color::srgb(0.78, 0.61, 0.28);
pub const BURGUNDY: Color = Color::srgb(0.25, 0.065, 0.045);
pub const BURGUNDY_HOT: Color = Color::srgb(0.36, 0.10, 0.065);
