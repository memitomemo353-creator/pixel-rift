//! pixel_rift_game/src/items.rs
//! Monedas, checkpoints, meta y HUD mínimo.

use macroquad::prelude::*;
use pixel_rift_engine::physics::AABB;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemType {
    CoinBronze,
    CoinSilver,
    CoinGold,
    Checkpoint,
    Goal,
}

pub struct Item {
    pub position: Vec2,
    pub size: Vec2,
    pub item_type: ItemType,
    pub collected: bool,
    pub value: i32,
}

impl Item {
    pub fn new(x: f32, y: f32, item_type: ItemType) -> Self {
        let (size, value) = match item_type {
            ItemType::CoinBronze => (Vec2::new(16.0, 16.0), 1),
            ItemType::CoinSilver => (Vec2::new(16.0, 16.0), 5),
            ItemType::CoinGold => (Vec2::new(16.0, 16.0), 25),
            ItemType::Checkpoint => (Vec2::new(24.0, 32.0), 0),
            ItemType::Goal => (Vec2::new(32.0, 48.0), 0),
        };

        Item {
            position: Vec2::new(x, y),
            size,
            item_type,
            collected: false,
            value,
        }
    }

    pub fn get_aabb(&self) -> AABB {
        AABB::new(self.position.x, self.position.y, self.size.x, self.size.y)
    }

    pub fn is_collectible(&self) -> bool {
        matches!(self.item_type, ItemType::CoinBronze | ItemType::CoinSilver | ItemType::CoinGold)
    }

    pub fn is_checkpoint(&self) -> bool {
        matches!(self.item_type, ItemType::Checkpoint)
    }

    pub fn is_goal(&self) -> bool {
        matches!(self.item_type, ItemType::Goal)
    }
}

/// HUD del juego.
pub struct Hud {
    pub font_size: u16,
}

impl Hud {
    pub fn new() -> Self {
        Hud { font_size: 24 }
    }

    pub fn draw(&self, player_lives: i32, player_coins: i32, level_name: &str) {
        // Dibujar vidas
        draw_text(
            &format!("LIVES: {}", player_lives),
            20.0,
            20.0,
            self.font_size as f32,
            WHITE,
        );

        // Dibujar monedas
        draw_text(
            &format!("COINS: {}", player_coins),
            20.0,
            50.0,
            self.font_size as f32,
            GOLD,
        );

        // Dibujar nivel
        draw_text(
            level_name,
            20.0,
            80.0,
            self.font_size as f32,
            LIGHTGRAY,
        );
    }
}
