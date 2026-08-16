// [TRACE: STORY_SYSTEMS.md]
use bevy::prelude::*;
use bevy::window::CursorGrabMode;

use crate::bindings::{InputAction, KeyBindings};
use crate::constants::*;
use crate::menu_widgets::{spawn_text, ASH, IVORY};
use crate::types::{GameEntity, Player, PlayerModel};

const SLOT_COUNT: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EquipSlot {
    Head,
    Chest,
    Legs,
    MainHand,
    OffHand,
}

impl EquipSlot {
    pub const ALL: [EquipSlot; SLOT_COUNT] = [
        EquipSlot::Head,
        EquipSlot::Chest,
        EquipSlot::Legs,
        EquipSlot::MainHand,
        EquipSlot::OffHand,
    ];

    pub fn label(self) -> &'static str {
        match self {
            EquipSlot::Head => "Head",
            EquipSlot::Chest => "Chest",
            EquipSlot::Legs => "Legs",
            EquipSlot::MainHand => "Main Hand",
            EquipSlot::OffHand => "Off Hand",
        }
    }

    fn index(self) -> usize {
        self as usize
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ItemId {
    LinenLoincloth,
    TrainingSword,
    TrainingShield,
}

impl ItemId {
    pub fn name(self) -> &'static str {
        match self {
            ItemId::LinenLoincloth => "Linen Loincloth",
            ItemId::TrainingSword => "Training Sword",
            ItemId::TrainingShield => "Training Shield",
        }
    }

    pub fn slot(self) -> EquipSlot {
        match self {
            ItemId::LinenLoincloth => EquipSlot::Legs,
            ItemId::TrainingSword => EquipSlot::MainHand,
            ItemId::TrainingShield => EquipSlot::OffHand,
        }
    }
}

#[derive(Component, Clone, Copy)]
pub struct GearVisual(pub ItemId);

#[derive(Component)]
pub struct EquipmentUi;

#[derive(Component, Clone, Copy)]
struct SlotButton(EquipSlot);

#[derive(Component, Clone, Copy)]
struct BagButton(usize);

#[derive(Resource, Default, PartialEq, Eq)]
pub struct EquipmentMenuOpen(pub bool);

#[derive(Resource, Clone, Debug)]
pub struct Loadout {
    equipped: [Option<ItemId>; SLOT_COUNT],
    bag: Vec<ItemId>,
}

impl Default for Loadout {
    fn default() -> Self {
        let mut equipped = [None; SLOT_COUNT];
        equipped[EquipSlot::Legs.index()] = Some(ItemId::LinenLoincloth);
        equipped[EquipSlot::MainHand.index()] = Some(ItemId::TrainingSword);
        equipped[EquipSlot::OffHand.index()] = Some(ItemId::TrainingShield);
        Self {
            equipped,
            bag: Vec::new(),
        }
    }
}

impl Loadout {
    pub fn get(&self, slot: EquipSlot) -> Option<ItemId> {
        self.equipped[slot.index()]
    }

    pub fn wears(&self, item: ItemId) -> bool {
        self.get(item.slot()) == Some(item)
    }

    pub fn unequip(&mut self, slot: EquipSlot) -> Option<ItemId> {
        let item = self.equipped[slot.index()].take()?;
        self.bag.push(item);
        Some(item)
    }

    pub fn equip_from_bag(&mut self, bag_index: usize) -> Option<ItemId> {
        if bag_index >= self.bag.len() {
            return None;
        }
        let item = self.bag[bag_index];
        let slot = item.slot();
        if let Some(worn) = self.equipped[slot.index()] {
            self.bag[bag_index] = worn;
        } else {
            self.bag.remove(bag_index);
        }
        self.equipped[slot.index()] = Some(item);
        Some(item)
    }
}

pub fn reset_session(mut loadout: ResMut<Loadout>, mut open: ResMut<EquipmentMenuOpen>) {
    *loadout = Loadout::default();
    open.0 = false;
}

pub fn toggle_menu(
    mut commands: Commands,
    key_input: Res<ButtonInput<KeyCode>>,
    mouse_input: Res<ButtonInput<MouseButton>>,
    bindings: Res<KeyBindings>,
    loadout: Res<Loadout>,
    mut open: ResMut<EquipmentMenuOpen>,
    mut windows: Query<&mut Window>,
    mut player: Query<&mut Player>,
    ui_roots: Query<Entity, (With<EquipmentUi>, Without<Parent>)>,
) {
    let toggle = bindings.just_pressed(InputAction::Equipment, &key_input, &mouse_input);
    let cancel =
        open.0 && bindings.just_pressed(InputAction::UnlockCursor, &key_input, &mouse_input);
    if !toggle && !cancel {
        return;
    }

    open.0 = if cancel { false } else { !open.0 };
    despawn_ui(&mut commands, &ui_roots);
    if open.0 {
        spawn_panel(&mut commands, &loadout, &bindings);
        if let Ok(mut player) = player.get_single_mut() {
            player.is_swinging = false;
            player.swing_progress = 0.0;
            player.is_blocking = false;
        }
        set_cursor(&mut windows, false);
    } else {
        set_cursor(&mut windows, true);
    }
}

pub fn slot_clicks(
    query: Query<(&Interaction, &SlotButton), (Changed<Interaction>, With<Button>)>,
    mut loadout: ResMut<Loadout>,
    mut player: Query<&mut Player>,
) {
    for (interaction, button) in &query {
        if *interaction != Interaction::Pressed {
            continue;
        }
        if let Some(item) = loadout.unequip(button.0) {
            clear_combat_for_item(&mut player, item);
        }
    }
}

pub fn bag_clicks(
    query: Query<(&Interaction, &BagButton), (Changed<Interaction>, With<Button>)>,
    mut loadout: ResMut<Loadout>,
) {
    for (interaction, button) in &query {
        if *interaction != Interaction::Pressed {
            continue;
        }
        loadout.equip_from_bag(button.0);
    }
}

pub fn refresh_ui(
    mut commands: Commands,
    loadout: Res<Loadout>,
    bindings: Res<KeyBindings>,
    open: Res<EquipmentMenuOpen>,
    ui_roots: Query<Entity, (With<EquipmentUi>, Without<Parent>)>,
) {
    if !open.0 || !loadout.is_changed() {
        return;
    }
    despawn_ui(&mut commands, &ui_roots);
    spawn_panel(&mut commands, &loadout, &bindings);
}

pub fn sync_gear_visibility(
    player_query: Query<&Player>,
    loadout: Res<Loadout>,
    mut query: Query<(&GearVisual, &mut Visibility, Option<&PlayerModel>)>,
) {
    let first_person = player_query
        .get_single()
        .map(|player| player.camera_mode == crate::types::CameraModeSetting::FirstPerson)
        .unwrap_or(false);
    for (gear, mut visibility, model) in &mut query {
        let hide_body = first_person && model.is_some();
        *visibility = if loadout.wears(gear.0) && !hide_body {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}

fn clear_combat_for_item(player: &mut Query<&mut Player>, item: ItemId) {
    let Ok(mut player) = player.get_single_mut() else {
        return;
    };
    match item {
        ItemId::TrainingSword => {
            player.is_swinging = false;
            player.swing_progress = 0.0;
        }
        ItemId::TrainingShield => player.is_blocking = false,
        ItemId::LinenLoincloth => {}
    }
}

fn set_cursor(windows: &mut Query<&mut Window>, locked: bool) {
    let Ok(mut window) = windows.get_single_mut() else {
        return;
    };
    if locked {
        window.cursor.grab_mode = CursorGrabMode::Locked;
        window.cursor.visible = false;
    } else {
        window.cursor.grab_mode = CursorGrabMode::None;
        window.cursor.visible = true;
    }
}

fn despawn_ui(
    commands: &mut Commands,
    roots: &Query<Entity, (With<EquipmentUi>, Without<Parent>)>,
) {
    for entity in roots.iter() {
        commands.entity(entity).despawn_recursive();
    }
}

fn spawn_panel(commands: &mut Commands, loadout: &Loadout, bindings: &KeyBindings) {
    let bind = bindings.get(InputAction::Equipment).label();
    commands
        .spawn((
            NodeBundle {
                style: Style {
                    position_type: PositionType::Absolute,
                    left: Val::Px(36.0),
                    top: Val::Px(36.0),
                    width: Val::Px(320.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(10.0),
                    padding: UiRect::all(Val::Px(16.0)),
                    border: UiRect::all(Val::Px(2.0)),
                    ..default()
                },
                border_color: BorderColor(GILT_DIM),
                background_color: BackgroundColor(Color::srgba(0.025, 0.018, 0.016, 0.92)),
                ..default()
            },
            EquipmentUi,
            GameEntity,
        ))
        .with_children(|panel| {
            spawn_text(panel, "Equipment", 22.0, GILT);
            spawn_text(
                panel,
                &format!("{bind} close  ·  click a slot to stow"),
                12.0,
                ASH,
            );
            for slot in EquipSlot::ALL {
                spawn_slot_row(panel, slot, loadout.get(slot));
            }
            spawn_text(panel, "Stowed", 15.0, GILT_BRIGHT);
            if loadout.bag.is_empty() {
                spawn_text(panel, "Nothing stowed", 13.0, ASH);
            } else {
                for (index, item) in loadout.bag.iter().copied().enumerate() {
                    spawn_bag_row(panel, index, item);
                }
            }
        });
}

fn spawn_slot_row(parent: &mut ChildBuilder, slot: EquipSlot, item: Option<ItemId>) {
    parent
        .spawn(NodeBundle {
            style: Style {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                column_gap: Val::Px(8.0),
                ..default()
            },
            ..default()
        })
        .with_children(|row| {
            spawn_text(row, slot.label(), 13.0, ASH);
            row.spawn((
                ButtonBundle {
                    style: Style {
                        width: Val::Px(168.0),
                        height: Val::Px(28.0),
                        border: UiRect::all(Val::Px(1.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    border_color: BorderColor(GILT_DIM),
                    background_color: BackgroundColor(MAHOGANY),
                    ..default()
                },
                SlotButton(slot),
            ))
            .with_children(|button| {
                let (label, color) = match item {
                    Some(item) => (item.name(), IVORY),
                    None => ("Empty", GILT_DIM),
                };
                spawn_text(button, label, 12.0, color);
            });
        });
}

fn spawn_bag_row(parent: &mut ChildBuilder, index: usize, item: ItemId) {
    parent
        .spawn((
            ButtonBundle {
                style: Style {
                    width: Val::Percent(100.0),
                    height: Val::Px(28.0),
                    border: UiRect::all(Val::Px(1.0)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                border_color: BorderColor(GILT_DIM),
                background_color: BackgroundColor(VELVET),
                ..default()
            },
            BagButton(index),
        ))
        .with_children(|button| spawn_text(button, item.name(), 12.0, IVORY));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starting_kit_is_worn() {
        let loadout = Loadout::default();
        assert_eq!(loadout.get(EquipSlot::Legs), Some(ItemId::LinenLoincloth));
        assert_eq!(
            loadout.get(EquipSlot::MainHand),
            Some(ItemId::TrainingSword)
        );
        assert_eq!(loadout.get(EquipSlot::Head), None);
        assert!(loadout.bag.is_empty());
    }

    #[test]
    fn unequip_moves_item_to_bag() {
        let mut loadout = Loadout::default();
        assert_eq!(
            loadout.unequip(EquipSlot::MainHand),
            Some(ItemId::TrainingSword)
        );
        assert_eq!(loadout.get(EquipSlot::MainHand), None);
        assert_eq!(loadout.bag, vec![ItemId::TrainingSword]);
    }

    #[test]
    fn equip_from_bag_swaps_occupied_slot() {
        let mut loadout = Loadout::default();
        loadout.unequip(EquipSlot::MainHand);
        loadout.equip_from_bag(0);
        assert_eq!(
            loadout.get(EquipSlot::MainHand),
            Some(ItemId::TrainingSword)
        );
        assert!(loadout.bag.is_empty());
    }
}
