//! Pixel Rift — Sistema de jugador con game feel profesional.
//! Movimiento: aceleración/frenado/derrape, salto variable, coyote time,
//! jump buffer, doble salto, wall jump, agacharse/slide, ground pound,
//! rebote encadenado en enemigos.

use macroquad::prelude::*;

use pixel_rift_engine::physics::AABB;
use pixel_rift_engine::input::InputSystem;
use pixel_rift_engine::input::GameAction;

// ── Estados posibles del jugador ───────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerState {
    Idle,
    Walk,
    Run,
    Jump,
    Fall,
    DoubleJump,
    WallSlide,
    WallJump,
    Crouch,
    Slide,
    GroundPound,
    Hit,
    Dead,
}

/// Dirección de mirada del jugador.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Facing {
    Left,
    Right,
}

/// Configuración de movimiento del jugador.
#[derive(Debug, Clone)]
pub struct MovementConfig {
    pub max_walk_speed: f32,
    pub max_run_speed: f32,
    pub acceleration: f32,
    pub deceleration: f32,
    pub friction: f32,
    pub jump_force: f32,
    pub double_jump_force: f32,
    pub fall_gravity: f32,
    pub rise_gravity: f32,
    pub wall_slide_speed: f32,
    pub wall_jump_force: f32,
    pub wall_jump_horizontal: f32,
    pub ground_pound_force: f32,
    pub coyote_time: f32,
    pub jump_buffer_time: f32,
    pub slide_duration: f32,
    pub slide_speed: f32,
}

impl Default for MovementConfig {
    fn default() -> Self {
        MovementConfig {
            max_walk_speed: 120.0,
            max_run_speed: 200.0,
            acceleration: 1400.0,
            deceleration: 1000.0,
            friction: 0.85,
            jump_force: -420.0,
            double_jump_force: -380.0,
            fall_gravity: 1400.0,
            rise_gravity: 900.0,
            wall_slide_speed: 120.0,
            wall_jump_force: -380.0,
            wall_jump_horizontal: 260.0,
            ground_pound_force: 1000.0,
            coyote_time: 0.08,
            jump_buffer_time: 0.10,
            slide_duration: 0.35,
            slide_speed: 260.0,
        }
    }
}

/// Sistema de salto con coyote time y jump buffer.
#[derive(Debug, Clone, Default)]
pub struct JumpSystem {
    pub jumps_used: u8,
    pub max_jumps: u8,
    pub coyote_timer: f32,
    pub jump_buffer_timer: f32,
    pub was_grounded_last_frame: bool,
    pub wall_side: i8,
    pub wall_timer: f32,
}

/// El jugador completo.
pub struct Player {
    pub position: Vec2,
    pub velocity: Vec2,
    pub acceleration: Vec2,
    pub size: Vec2,
    pub state: PlayerState,
    pub facing: Facing,
    pub config: MovementConfig,
    pub jump: JumpSystem,
    pub health: i32,
    pub max_health: i32,
    pub invulnerable_timer: f32,
    pub slide_timer: f32,
    pub ground_pound_timer: f32,
    pub on_ground: bool,
    pub on_wall: bool,
    pub coins: i32,
    pub lives: i32,
}

impl Player {
    pub fn new(x: f32, y: f32) -> Self {
        Player {
            position: Vec2::new(x, y),
            velocity: Vec2::ZERO,
            acceleration: Vec2::ZERO,
            size: Vec2::new(24.0, 36.0),
            state: PlayerState::Idle,
            facing: Facing::Right,
            config: MovementConfig::default(),
            jump: JumpSystem::default(),
            health: 3,
            max_health: 3,
            invulnerable_timer: 0.0,
            slide_timer: 0.0,
            ground_pound_timer: 0.0,
            on_ground: false,
            on_wall: false,
            coins: 0,
            lives: 3,
        }
    }

    pub fn update(&mut self, dt: f32, input: &InputSystem, collidable_tiles: &[AABB]) {
        self.update_timers(dt);
        self.detect_ground(collidable_tiles);
        self.detect_walls(collidable_tiles);
        self.process_input(dt, input);
        self.apply_physics(dt);
        self.resolve_collisions(collidable_tiles);
        self.update_state();
    }

    fn update_timers(&mut self, dt: f32) {
        if self.invulnerable_timer > 0.0 {
            self.invulnerable_timer -= dt;
        }
        if self.slide_timer > 0.0 {
            self.slide_timer -= dt;
        }
        if self.ground_pound_timer > 0.0 {
            self.ground_pound_timer -= dt;
        }
        if self.jump.coyote_timer > 0.0 {
            self.jump.coyote_timer -= dt;
        }
        if self.jump.jump_buffer_timer > 0.0 {
            self.jump.jump_buffer_timer -= dt;
        }
        if self.jump.wall_timer > 0.0 {
            self.jump.wall_timer -= dt;
        }
    }

    fn detect_ground(&mut self, tiles: &[AABB]) {
        let feet_y = self.position.y + self.size.y;
        let left_x = self.position.x + 4.0;
        let right_x = self.position.x + self.size.x - 4.0;

        self.on_ground = tiles.iter().any(|tile| {
            left_x < tile.x + tile.w && right_x > tile.x &&
            feet_y >= tile.y - 2.0 && feet_y <= tile.y + 6.0
        });

        if self.on_ground && !self.jump.was_grounded_last_frame {
            self.jump.jumps_used = 0;
        }
        self.jump.was_grounded_last_frame = self.on_ground;

        if !self.on_ground && self.jump.coyote_timer <= 0.0 {
            self.jump.coyote_timer = self.config.coyote_time;
        }
    }

    fn detect_walls(&mut self, tiles: &[AABB]) {
        let center_y = self.position.y + self.size.y / 2.0;
        let mut wall_left = false;
        let mut wall_right = false;

        for tile in tiles {
            if center_y > tile.y && center_y < tile.y + tile.h {
                if self.position.x <= tile.x + tile.w && self.position.x > tile.x && self.velocity.x < 0.0 {
                    wall_left = true;
                }
                if self.position.x + self.size.x >= tile.x && self.position.x + self.size.x < tile.x + tile.w && self.velocity.x > 0.0 {
                    wall_right = true;
                }
            }
        }

        self.on_wall = wall_left || wall_right;
        self.jump.wall_side = if wall_left { -1 } else if wall_right { 1 } else { 0 };

        if self.on_wall && self.velocity.y > 0.0 {
            self.jump.wall_timer = 0.15;
        }
    }

    fn process_input(&mut self, _dt: f32, input: &InputSystem) {
        let move_input = input.move_x();

        if input.is_held(GameAction::Crouch) && self.on_ground {
            self.state = PlayerState::Crouch;
            self.size.y = 20.0;
            if move_input.abs() > 0.1 && self.slide_timer <= 0.0 {
                self.state = PlayerState::Slide;
                self.slide_timer = self.config.slide_duration;
                self.velocity.x = if self.facing == Facing::Right { self.config.slide_speed } else { -self.config.slide_speed };
            }
        } else if self.slide_timer <= 0.0 {
            self.size.y = 36.0;
        }

        let target_speed = if input.is_held(GameAction::Dash) {
            self.config.max_run_speed
        } else {
            self.config.max_walk_speed
        } * move_input.signum();

        if move_input.abs() > 0.1 {
            let accel = if self.velocity.x.signum() == move_input.signum() || move_input == 0.0 {
                self.config.acceleration
            } else {
                self.config.deceleration
            };
            self.velocity.x += move_input * accel;
            self.velocity.x = self.velocity.x.clamp(-target_speed, target_speed);
            if move_input > 0.1 { self.facing = Facing::Right; }
            if move_input < -0.1 { self.facing = Facing::Left; }
        } else if self.on_ground && self.state != PlayerState::Slide {
            self.velocity.x *= self.config.friction;
            if self.velocity.x.abs() < 5.0 {
                self.velocity.x = 0.0;
            }
        }

        if input.is_pressed(GameAction::Jump) {
            self.jump.jump_buffer_timer = self.config.jump_buffer_time;
        }

        if self.jump.jump_buffer_timer > 0.0 && self.jump.jumps_used < self.jump.max_jumps {
            let can_jump = self.on_ground || self.jump.coyote_timer > 0.0 ||
                          (self.on_wall && self.jump.wall_timer > 0.0);
            if can_jump {
                self.perform_jump();
            }
        }

        if input.is_held(GameAction::Crouch) && !self.on_ground && self.velocity.y > 0.0 {
            self.state = PlayerState::GroundPound;
            self.ground_pound_timer = 0.5;
            self.velocity.y = self.config.ground_pound_force;
        }

        if input.is_pressed(GameAction::Jump) && self.on_wall && self.jump.wall_timer > 0.0 && !self.on_ground {
            self.perform_wall_jump();
        }
    }

    fn perform_jump(&mut self) {
        self.jump.jumps_used += 1;
        self.jump.jump_buffer_timer = 0.0;
        self.jump.coyote_timer = 0.0;
        self.velocity.y = if self.jump.jumps_used == 1 {
            self.config.jump_force
        } else {
            self.config.double_jump_force
        };
        self.velocity.x *= 0.8;
        self.state = if self.jump.jumps_used == 1 { PlayerState::Jump } else { PlayerState::DoubleJump };
    }

    fn perform_wall_jump(&mut self) {
        self.jump.jump_buffer_timer = 0.0;
        self.jump.wall_timer = 0.0;
        self.velocity.y = self.config.wall_jump_force;
        self.velocity.x = -self.jump.wall_side as f32 * self.config.wall_jump_horizontal;
        self.state = PlayerState::WallJump;
        self.on_wall = false;
    }

    fn apply_physics(&mut self, dt: f32) {
        if !self.on_ground {
            let gravity = if self.velocity.y < 0.0 {
                self.config.rise_gravity
            } else {
                self.config.fall_gravity
            };
            self.velocity.y += gravity * dt;
        }
        self.position += self.velocity * dt;
        self.velocity.y = self.velocity.y.min(600.0);
    }

    fn resolve_collisions(&mut self, tiles: &[AABB]) {
        let player_aabb = AABB::new(self.position.x, self.position.y, self.size.x, self.size.y);
        for tile in tiles {
            if player_aabb.overlaps(tile) {
                if let Some((dx, dy)) = player_aabb.resolve(tile) {
                    if dx.abs() > dy.abs() {
                        self.position.x += dx;
                        self.velocity.x = 0.0;
                        self.on_wall = false;
                    } else {
                        self.position.y += dy;
                        if dy > 0.0 {
                            self.velocity.y = 0.0;
                        } else {
                            self.position.y = tile.y - self.size.y;
                            self.velocity.y = 0.0;
                            self.on_ground = true;
                            self.jump.coyote_timer = 0.0;
                        }
                    }
                }
            }
        }
    }

    fn update_state(&mut self) {
        if self.health <= 0 {
            self.state = PlayerState::Dead;
            return;
        }
        if self.invulnerable_timer > 0.0 {
            self.state = PlayerState::Hit;
            return;
        }
        if self.slide_timer > 0.0 {
            self.state = PlayerState::Slide;
            return;
        }
        if self.ground_pound_timer > 0.0 {
            self.state = PlayerState::GroundPound;
            return;
        }
        if self.on_wall && self.velocity.y > 0.0 && !self.on_ground {
            self.state = PlayerState::WallSlide;
            self.velocity.y = self.velocity.y.min(self.config.wall_slide_speed);
            return;
        }
        if !self.on_ground {
            if self.velocity.y < -50.0 {
                self.state = if self.jump.jumps_used >= 2 { PlayerState::DoubleJump } else { PlayerState::Jump };
            } else {
                self.state = PlayerState::Fall;
            }
            return;
        }
        if self.velocity.x.abs() > 10.0 {
            self.state = PlayerState::Walk;
        } else {
            self.state = PlayerState::Idle;
        }
    }

    pub fn take_damage(&mut self, amount: i32) {
        if self.invulnerable_timer > 0.0 {
            return;
        }
        self.health = (self.health - amount).max(0);
        self.invulnerable_timer = 1.5;
        self.velocity = Vec2::new(-self.facing_sign() * 150.0, -200.0);
    }

    pub fn add_coin(&mut self, value: i32) {
        self.coins += value;
        while self.coins >= 100 {
            self.coins -= 100;
            self.lives += 1;
        }
    }

    pub fn enemy_bounce(&mut self) {
        self.velocity.y = -280.0;
        self.jump.jumps_used = 0;
    }

    pub fn get_aabb(&self) -> AABB {
        AABB::new(self.position.x, self.position.y, self.size.x, self.size.y)
    }

    fn facing_sign(&self) -> f32 {
        match self.facing {
            Facing::Right => 1.0,
            Facing::Left => -1.0,
        }
    }
}