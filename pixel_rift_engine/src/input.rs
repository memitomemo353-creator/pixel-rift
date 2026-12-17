//! Pixel Rift Engine — Input abstraction.
//! Teclado y controles táctiles (sin gamepad por ahora).

use macroquad::prelude::*;
use std::collections::HashMap;

// ── Acción del juego (mapeable por el usuario) ─────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GameAction {
    MoveLeft,
    MoveRight,
    Jump,
    Crouch,
    Slide,
    GroundPound,
    Dash,
    Interact,
    Pause,
    MenuConfirm,
    MenuBack,
    MenuUp,
    MenuDown,
    MenuLeft,
    MenuRight,
}

/// Estado de una acción en un frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionState {
    None,
    Pressed,
    Held,
    Released,
}

/// Configuración de controles (remapeable).
pub struct InputConfig {
    pub keyboard_map: HashMap<KeyCode, GameAction>,
    pub touch_areas: HashMap<String, GameAction>,
}

impl Default for InputConfig {
    fn default() -> Self {
        let mut keyboard_map = HashMap::new();
        keyboard_map.insert(KeyCode::Left, GameAction::MoveLeft);
        keyboard_map.insert(KeyCode::Right, GameAction::MoveRight);
        keyboard_map.insert(KeyCode::A, GameAction::MoveLeft);
        keyboard_map.insert(KeyCode::D, GameAction::MoveRight);
        keyboard_map.insert(KeyCode::Space, GameAction::Jump);
        keyboard_map.insert(KeyCode::W, GameAction::Jump);
        keyboard_map.insert(KeyCode::Up, GameAction::Jump);
        keyboard_map.insert(KeyCode::S, GameAction::Crouch);
        keyboard_map.insert(KeyCode::Down, GameAction::Crouch);
        keyboard_map.insert(KeyCode::LeftShift, GameAction::Slide);
        keyboard_map.insert(KeyCode::LeftControl, GameAction::GroundPound);
        keyboard_map.insert(KeyCode::Z, GameAction::Dash);
        keyboard_map.insert(KeyCode::X, GameAction::Interact);
        keyboard_map.insert(KeyCode::Escape, GameAction::Pause);
        keyboard_map.insert(KeyCode::Enter, GameAction::MenuConfirm);
        keyboard_map.insert(KeyCode::Backspace, GameAction::MenuBack);
        keyboard_map.insert(KeyCode::Up, GameAction::MenuUp);
        keyboard_map.insert(KeyCode::Down, GameAction::MenuDown);
        keyboard_map.insert(KeyCode::Left, GameAction::MenuLeft);
        keyboard_map.insert(KeyCode::Right, GameAction::MenuRight);

        InputConfig {
            keyboard_map,
            touch_areas: HashMap::new(),
        }
    }
}

/// Sistema de input principal.
pub struct InputSystem {
    pub config: InputConfig,
    pub action_states: HashMap<GameAction, ActionState>,
    pub previous_actions: HashMap<GameAction, bool>,
    pub current_actions: HashMap<GameAction, bool>,
    pub axis_move_x: f32,
    pub touch_touches: Vec<(f32, f32)>,
}

impl InputSystem {
    pub fn new() -> Self {
        InputSystem {
            config: InputConfig::default(),
            action_states: HashMap::new(),
            previous_actions: HashMap::new(),
            current_actions: HashMap::new(),
            axis_move_x: 0.0,
            touch_touches: Vec::new(),
        }
    }

    pub fn update(&mut self) {
        self.previous_actions = self.current_actions.clone();
        self.current_actions.clear();
        self.touch_touches.clear();

        // Teclado
        for (key, action) in &self.config.keyboard_map {
            let pressed = is_key_pressed(*key);
            let down = is_key_down(*key);
            self.current_actions.insert(*action, pressed || down);

            if down {
                self.axis_move_x = match key {
                    KeyCode::Left | KeyCode::A => -1.0,
                    KeyCode::Right | KeyCode::D => 1.0,
                    _ => self.axis_move_x,
                };
            }
        }

        // Calcular estados de acción
        for action in self.current_actions.keys() {
            let prev = self.previous_actions.get(action).copied().unwrap_or(false);
            let curr = self.current_actions.get(action).copied().unwrap_or(false);
            let state = match (prev, curr) {
                (false, true) => ActionState::Pressed,
                (true, true) => ActionState::Held,
                (true, false) => ActionState::Released,
                (false, false) => ActionState::None,
            };
            self.action_states.insert(*action, state);
        }

        for action in self.previous_actions.keys() {
            if !self.current_actions.contains_key(action) {
                let state = if self.previous_actions.get(action).copied().unwrap_or(false) {
                    ActionState::Released
                } else {
                    ActionState::None
                };
                self.action_states.insert(*action, state);
            }
        }
    }

    pub fn action_state(&self, action: GameAction) -> ActionState {
        self.action_states.get(&action).copied().unwrap_or(ActionState::None)
    }

    pub fn is_pressed(&self, action: GameAction) -> bool {
        self.action_state(action) == ActionState::Pressed
    }

    pub fn is_held(&self, action: GameAction) -> bool {
        self.action_state(action) == ActionState::Held
    }

    pub fn is_released(&self, action: GameAction) -> bool {
        self.action_state(action) == ActionState::Released
    }

    pub fn move_x(&self) -> f32 {
        self.axis_move_x
    }

    pub fn register_touch_area(&mut self, area_id: &str, action: GameAction) {
        self.config.touch_areas.insert(area_id.to_string(), action);
    }

    pub fn touch_in_area(&self, touch_x: f32, touch_y: f32, area_x: f32, area_y: f32, area_w: f32, area_h: f32) -> bool {
        touch_x >= area_x && touch_x <= area_x + area_w && touch_y >= area_y && touch_y <= area_y + area_h
    }

    pub fn remap_keyboard(&mut self, key: KeyCode, action: GameAction) {
        self.config.keyboard_map.insert(key, action);
    }

    pub fn get_key_for_action(&self, action: GameAction) -> Option<KeyCode> {
        self.config.keyboard_map.iter()
            .find(|(_, a)| **a == action)
            .map(|(k, _)| *k)
    }
}

impl Default for InputSystem {
    fn default() -> Self {
        Self::new()
    }
}
