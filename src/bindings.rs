use bevy::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InputAction {
    MoveForward,
    MoveBack,
    MoveLeft,
    MoveRight,
    Run,
    ToggleCamera,
    Attack,
    Block,
    UnlockCursor,
    Equipment,
    Fullscreen,
}

impl InputAction {
    pub const ALL: [InputAction; 11] = [
        InputAction::MoveForward,
        InputAction::MoveBack,
        InputAction::MoveLeft,
        InputAction::MoveRight,
        InputAction::Run,
        InputAction::Attack,
        InputAction::Block,
        InputAction::ToggleCamera,
        InputAction::UnlockCursor,
        InputAction::Equipment,
        InputAction::Fullscreen,
    ];

    pub fn label(self) -> &'static str {
        match self {
            InputAction::MoveForward => "Move Forward",
            InputAction::MoveBack => "Move Back",
            InputAction::MoveLeft => "Move Left",
            InputAction::MoveRight => "Move Right",
            InputAction::Run => "Run",
            InputAction::Attack => "Attack",
            InputAction::Block => "Block",
            InputAction::ToggleCamera => "Camera",
            InputAction::UnlockCursor => "Unlock Cursor",
            InputAction::Equipment => "Equipment",
            InputAction::Fullscreen => "Fullscreen",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Binding {
    Key(KeyCode),
    Mouse(MouseButton),
}

impl Binding {
    pub fn pressed(self, keys: &ButtonInput<KeyCode>, mouse: &ButtonInput<MouseButton>) -> bool {
        match self {
            Binding::Key(k) => paired_key_held(keys, k),
            Binding::Mouse(m) => mouse.pressed(m),
        }
    }

    pub fn just_pressed(
        self,
        keys: &ButtonInput<KeyCode>,
        mouse: &ButtonInput<MouseButton>,
    ) -> bool {
        match self {
            Binding::Key(k) => paired_key_just_pressed(keys, k),
            Binding::Mouse(m) => mouse.just_pressed(m),
        }
    }

    pub fn label(self) -> String {
        match self {
            Binding::Mouse(MouseButton::Left) => "LMB".into(),
            Binding::Mouse(MouseButton::Right) => "RMB".into(),
            Binding::Mouse(MouseButton::Middle) => "MMB".into(),
            Binding::Mouse(other) => format!("{other:?}"),
            Binding::Key(key) => key_label(key),
        }
    }
}

#[derive(Resource, Clone)]
pub struct KeyBindings {
    pub forward: Binding,
    pub back: Binding,
    pub left: Binding,
    pub right: Binding,
    pub run: Binding,
    pub camera: Binding,
    pub attack: Binding,
    pub block: Binding,
    pub unlock_cursor: Binding,
    pub equipment: Binding,
    pub fullscreen: Binding,
    pub capturing: Option<InputAction>,
    pub capture_armed: bool,
}

impl Default for KeyBindings {
    fn default() -> Self {
        Self {
            forward: Binding::Key(KeyCode::KeyW),
            back: Binding::Key(KeyCode::KeyS),
            left: Binding::Key(KeyCode::KeyA),
            right: Binding::Key(KeyCode::KeyD),
            run: Binding::Key(KeyCode::ShiftLeft),
            camera: Binding::Key(KeyCode::KeyC),
            attack: Binding::Mouse(MouseButton::Left),
            block: Binding::Mouse(MouseButton::Right),
            unlock_cursor: Binding::Key(KeyCode::Escape),
            equipment: Binding::Key(KeyCode::KeyI),
            fullscreen: Binding::Key(KeyCode::F12),
            capturing: None,
            capture_armed: false,
        }
    }
}

impl KeyBindings {
    pub fn get(&self, action: InputAction) -> Binding {
        match action {
            InputAction::MoveForward => self.forward,
            InputAction::MoveBack => self.back,
            InputAction::MoveLeft => self.left,
            InputAction::MoveRight => self.right,
            InputAction::Run => self.run,
            InputAction::ToggleCamera => self.camera,
            InputAction::Attack => self.attack,
            InputAction::Block => self.block,
            InputAction::UnlockCursor => self.unlock_cursor,
            InputAction::Equipment => self.equipment,
            InputAction::Fullscreen => self.fullscreen,
        }
    }

    pub fn set(&mut self, action: InputAction, binding: Binding) {
        match action {
            InputAction::MoveForward => self.forward = binding,
            InputAction::MoveBack => self.back = binding,
            InputAction::MoveLeft => self.left = binding,
            InputAction::MoveRight => self.right = binding,
            InputAction::Run => self.run = binding,
            InputAction::ToggleCamera => self.camera = binding,
            InputAction::Attack => self.attack = binding,
            InputAction::Block => self.block = binding,
            InputAction::UnlockCursor => self.unlock_cursor = binding,
            InputAction::Equipment => self.equipment = binding,
            InputAction::Fullscreen => self.fullscreen = binding,
        }
    }

    pub fn assign(&mut self, action: InputAction, binding: Binding) {
        let old = self.get(action);
        for other in InputAction::ALL {
            if other != action && self.get(other) == binding {
                self.set(other, old);
            }
        }
        self.set(action, binding);
    }

    pub fn pressed(
        &self,
        action: InputAction,
        keys: &ButtonInput<KeyCode>,
        mouse: &ButtonInput<MouseButton>,
    ) -> bool {
        self.get(action).pressed(keys, mouse)
    }

    pub fn just_pressed(
        &self,
        action: InputAction,
        keys: &ButtonInput<KeyCode>,
        mouse: &ButtonInput<MouseButton>,
    ) -> bool {
        self.get(action).just_pressed(keys, mouse)
    }
}

fn paired_key_held(keys: &ButtonInput<KeyCode>, key: KeyCode) -> bool {
    match key_pair(key) {
        Some((a, b)) => keys.pressed(a) || keys.pressed(b),
        None => keys.pressed(key),
    }
}

fn paired_key_just_pressed(keys: &ButtonInput<KeyCode>, key: KeyCode) -> bool {
    match key_pair(key) {
        Some((a, b)) => keys.just_pressed(a) || keys.just_pressed(b),
        None => keys.just_pressed(key),
    }
}

fn key_pair(key: KeyCode) -> Option<(KeyCode, KeyCode)> {
    match key {
        KeyCode::ShiftLeft | KeyCode::ShiftRight => Some((KeyCode::ShiftLeft, KeyCode::ShiftRight)),
        KeyCode::ControlLeft | KeyCode::ControlRight => {
            Some((KeyCode::ControlLeft, KeyCode::ControlRight))
        }
        KeyCode::AltLeft | KeyCode::AltRight => Some((KeyCode::AltLeft, KeyCode::AltRight)),
        _ => None,
    }
}

fn key_label(key: KeyCode) -> String {
    let raw = format!("{key:?}");
    if let Some(rest) = raw.strip_prefix("Key") {
        if rest.len() == 1 {
            return rest.to_string();
        }
    }
    if let Some(rest) = raw.strip_prefix("Digit") {
        return rest.to_string();
    }
    match key {
        KeyCode::Escape => "Esc".into(),
        KeyCode::Space => "Space".into(),
        KeyCode::Tab => "Tab".into(),
        KeyCode::Enter => "Enter".into(),
        KeyCode::ShiftLeft | KeyCode::ShiftRight => "Shift".into(),
        KeyCode::ControlLeft | KeyCode::ControlRight => "Ctrl".into(),
        KeyCode::AltLeft | KeyCode::AltRight => "Alt".into(),
        _ => raw,
    }
}

pub fn capture_rebind(
    mut bindings: ResMut<KeyBindings>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
) {
    let Some(action) = bindings.capturing else {
        return;
    };

    if !bindings.capture_armed {
        if keys.get_pressed().next().is_none() && mouse.get_pressed().next().is_none() {
            bindings.capture_armed = true;
        }
        return;
    }

    if keys.just_pressed(KeyCode::Escape) {
        bindings.capturing = None;
        bindings.capture_armed = false;
        return;
    }

    if let Some(key) = keys.get_just_pressed().next().copied() {
        bindings.assign(action, Binding::Key(key));
        bindings.capturing = None;
        bindings.capture_armed = false;
        return;
    }

    if let Some(button) = mouse.get_just_pressed().next().copied() {
        bindings.assign(action, Binding::Mouse(button));
        bindings.capturing = None;
        bindings.capture_armed = false;
    }
}
