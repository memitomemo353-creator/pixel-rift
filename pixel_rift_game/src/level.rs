//! pixel_rift_game/src/level.rs
//! Carga de niveles desde RON y colisiones AABB contra tiles.

use macroquad::prelude::*;
use pixel_rift_engine::asset::load_ron;
use pixel_rift_engine::physics::AABB;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct LevelData {
    pub id: String,
    pub name: String,
    pub width: f32,
    pub height: f32,
    pub background_color: [f32; 4],
    pub tiles: Vec<TileData>,
    pub entities: Vec<EntityData>,
    pub checkpoints: Vec<CheckpointData>,
    pub spawn_point: (f32, f32),
    pub goal_point: (f32, f32),
}

#[derive(Debug, Clone, Deserialize)]
pub struct TileData {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub tile_type: String,
    pub solid: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct EntityData {
    pub x: f32,
    pub y: f32,
    pub entity_type: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CheckpointData {
    pub x: f32,
    pub y: f32,
    pub id: String,
}

pub struct Level {
    pub data: LevelData,
    pub solid_tiles: Vec<AABB>,
    pub checkpoints: Vec<CheckpointData>,
    pub goal: AABB,
    pub spawn: (f32, f32),
    pub enemies: Vec<(f32, f32)>,
}

impl Level {
    pub fn load_from_ron(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let data: LevelData = load_ron(path)?;

        let mut solid_tiles = Vec::new();
        let mut enemies = Vec::new();
        let mut goal = AABB::new(0.0, 0.0, 32.0, 32.0);

        for tile in &data.tiles {
            if tile.solid {
                solid_tiles.push(AABB::new(tile.x, tile.y, tile.w, tile.h));
            }
            if tile.tile_type == "goal" || tile.tile_type == "flag" {
                goal = AABB::new(tile.x, tile.y, tile.w, tile.h);
            }
        }

        for entity in &data.entities {
            if entity.entity_type == "enemy" {
                enemies.push((entity.x, entity.y));
            }
        }

        Ok(Level {
            data: data.clone(),
            solid_tiles,
            checkpoints: data.checkpoints.clone(),
            goal,
            spawn: data.spawn_point,
            enemies,
        })
    }

    pub fn get_solid_tiles(&self) -> &[AABB] {
        &self.solid_tiles
    }
}
