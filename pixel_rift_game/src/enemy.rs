//! pixel_rift_game/src/enemy.rs
//! IA básica de enemigos: patrulla, giro en bordes, pisar para derrotar, daño con invulnerabilidad.

use macroquad::prelude::*;
use pixel_rift_engine::physics::AABB;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnemyState {
    PatrolLeft,
    PatrolRight,
    Stunned,
    Dead,
}

pub struct Enemy {
    pub position: Vec2,
    pub velocity: Vec2,
    pub size: Vec2,
    pub state: EnemyState,
    pub patrol_start: f32,
    pub patrol_end: f32,
    pub speed: f32,
    pub hp: i32,
    pub invulnerable_timer: f32,
    pub facing_right: bool,
}

impl Enemy {
    pub fn new(x: f32, y: f32, patrol_start: f32, patrol_end: f32) -> Self {
        Enemy {
            position: Vec2::new(x, y),
            velocity: Vec2::new(60.0, 0.0),
            size: Vec2::new(24.0, 24.0),
            state: EnemyState::PatrolRight,
            patrol_start,
            patrol_end,
            speed: 60.0,
            hp: 1,
            invulnerable_timer: 0.0,
            facing_right: true,
        }
    }

    pub fn update(&mut self, dt: f32, tiles: &[AABB]) {
        if self.invulnerable_timer > 0.0 {
            self.invulnerable_timer -= dt;
        }

        match self.state {
            EnemyState::PatrolRight => {
                self.position.x += self.speed * dt;
                self.facing_right = true;
                if self.position.x >= self.patrol_end {
                    self.position.x = self.patrol_end;
                    self.state = EnemyState::PatrolLeft;
                    self.velocity.x = -self.speed;
                }
                let ahead_x = self.position.x + self.size.x + 4.0;
                let ground_y = self.position.y + self.size.y + 4.0;
                if !tiles.iter().any(|t| ahead_x >= t.x && ahead_x < t.x + t.w && ground_y >= t.y && ground_y <= t.y + 4.0) {
                    self.state = EnemyState::PatrolLeft;
                    self.velocity.x = -self.speed;
                    self.facing_right = false;
                }
            }
            EnemyState::PatrolLeft => {
                self.position.x -= self.speed * dt;
                self.facing_right = false;
                if self.position.x <= self.patrol_start {
                    self.position.x = self.patrol_start;
                    self.state = EnemyState::PatrolRight;
                    self.velocity.x = self.speed;
                }
                let ahead_x = self.position.x - 4.0;
                let ground_y = self.position.y + self.size.y + 4.0;
                if !tiles.iter().any(|t| ahead_x <= t.x + t.w && ahead_x > t.x && ground_y >= t.y && ground_y <= t.y + 4.0) {
                    self.state = EnemyState::PatrolRight;
                    self.velocity.x = self.speed;
                    self.facing_right = true;
                }
            }
            EnemyState::Stunned => {}
            EnemyState::Dead => {}
        }
    }

    pub fn get_aabb(&self) -> AABB {
        AABB::new(self.position.x, self.position.y, self.size.x, self.size.y)
    }

    pub fn take_damage(&mut self) -> bool {
        if self.invulnerable_timer > 0.0 {
            return false;
        }
        self.hp -= 1;
        self.invulnerable_timer = 0.5;
        if self.hp <= 0 {
            self.state = EnemyState::Dead;
            true
        } else {
            false
        }
    }
}