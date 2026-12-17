//! Pixel Rift Engine — Game State Machine.
//! States: Menu, Playing, Paused, Cutscene, WorldMap, GameOver, Credits.

use crate::EngineResult;

/// Estados posibles del juego.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameState {
    /// Menú principal con perfil, tienda, opciones, extras.
    Menu,
    /// Nivel en ejecución.
    Playing,
    /// Pausa completa.
    Paused,
    /// Cinemática corta (intro, diálogos, créditos).
    Cutscene,
    /// Mapa del mundo navegable.
    WorldMap,
    /// Game Over con estadísticas.
    GameOver,
    /// Créditos finales.
    Credits,
}

impl Default for GameState {
    fn default() -> Self {
        GameState::Menu
    }
}

/// Máquina de estados del juego.
#[derive(Debug, Clone)]
pub struct StateMachine {
    pub current: GameState,
    pub previous: Option<GameState>,
    pub stack: Vec<GameState>,
}

impl StateMachine {
    pub fn new() -> Self {
        StateMachine {
            current: GameState::Menu,
            previous: None,
            stack: vec![GameState::Menu],
        }
    }

    /// Cambia a un nuevo estado, guardando el anterior.
    pub fn switch(&mut self, new_state: GameState) -> EngineResult<()> {
        if self.current != new_state {
            self.previous = Some(self.current);
            self.current = new_state;
            self.stack.push(new_state);
        }
        Ok(())
    }

    /// Vuelve al estado anterior.
    pub fn pop(&mut self) -> EngineResult<Option<GameState>> {
        if self.stack.len() > 1 {
            self.stack.pop();
            let prev = self.stack.last().copied();
            self.current = prev.unwrap_or(GameState::Menu);
            Ok(prev)
        } else {
            Ok(None)
        }
    }

    /// Pausa el estado actual (guarda en stack).
    pub fn pause(&mut self) -> EngineResult<()> {
        if self.current != GameState::Paused {
            self.previous = Some(self.current);
            self.current = GameState::Paused;
            self.stack.push(GameState::Paused);
        }
        Ok(())
    }

    /// Reanuda desde el estado antes de la pausa.
    pub fn resume(&mut self) -> EngineResult<Option<GameState>> {
        if self.current == GameState::Paused {
            if let Some(prev) = self.previous.take() {
                self.current = prev;
                // Remove Paused from stack
                self.stack.retain(|s| *s != GameState::Paused);
                Ok(Some(prev))
            } else {
                Ok(None)
            }
        } else {
            Ok(None)
        }
    }

    pub fn is_playing(&self) -> bool {
        self.current == GameState::Playing
    }

    pub fn is_paused(&self) -> bool {
        self.current == GameState::Paused
    }

    pub fn is_menu(&self) -> bool {
        self.current == GameState::Menu
    }
}

impl Default for StateMachine {
    fn default() -> Self {
        Self::new()
    }
}
