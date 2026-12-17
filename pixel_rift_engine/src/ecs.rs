//! Pixel Rift Engine — ECS Simple (sin dependencias externas complejas).
//! Systems: MovementSystem, PhysicsSystem, RenderSystem, InputSystem.

use crate::EngineResult;
use std::collections::HashMap;

// ── Componentes ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position { pub x: f32, pub y: f32 }
impl Position { pub fn new(x: f32, y: f32) -> Self { Position { x, y } } }

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Velocity { pub x: f32, pub y: f32 }
impl Default for Velocity { fn default() -> Self { Velocity { x: 0.0, y: 0.0 } } }

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Acceleration { pub x: f32, pub y: f32 }
impl Default for Acceleration { fn default() -> Self { Acceleration { x: 0.0, y: 0.0 } } }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntityType { Player, Enemy, Tile, Projectile, Pickup, Decoration, Boss }

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PhysicsBody {
    pub entity_type: EntityType, pub solid: bool, pub collidable: bool,
    pub gravity_scale: f32, pub friction: f32,
}
impl Default for PhysicsBody {
    fn default() -> Self { PhysicsBody { entity_type: EntityType::Decoration, solid: false, collidable: false, gravity_scale: 1.0, friction: 0.8 } }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sprite { pub atlas_name: String, pub frame_name: String, pub flip_x: bool, pub flip_y: bool }
impl Sprite { pub fn new(atlas_name: &str, frame_name: &str) -> Self { Sprite { atlas_name: atlas_name.to_string(), frame_name: frame_name.to_string(), flip_x: false, flip_y: false } } }

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlayerState {
    pub grounded: bool, pub coyote_timer: f32, pub jump_buffer_timer: f32,
    pub can_double_jump: bool, pub wall_slide: bool, pub ground_pound: bool, pub facing_right: bool,
}
impl Default for PlayerState {
    fn default() -> Self { PlayerState { grounded: false, coyote_timer: 0.0, jump_buffer_timer: 0.0, can_double_jump: false, wall_slide: false, ground_pound: false, facing_right: true } }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EnemyAI { pub patrol_left: f32, pub patrol_right: f32, pub chase_range: f32, pub attack_cooldown: f32, pub state: EnemyState }
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EnemyState { Idle, Patrol, Chase, Attack, Stunned, Dead }
impl Default for EnemyAI {
    fn default() -> Self { EnemyAI { patrol_left: 0.0, patrol_right: 0.0, chase_range: 200.0, attack_cooldown: 0.0, state: EnemyState::Idle } }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PowerUp { pub kind: PowerUpKind, pub duration: f32, pub timer: f32, pub active: bool }
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PowerUpKind { Grow, Feather, Speed, Shield, Fire, Lantern, Fin, Magnet, Invincible, MasterKey, ExtraLife, FinalStar }

// ── ECS Simple: World con component storage por tipo ───────────────────────

pub struct World {
    pub entities: Vec<EntityId>,
    pub positions: HashMap<EntityId, Position>,
    pub velocities: HashMap<EntityId, Velocity>,
    pub accelerations: HashMap<EntityId, Acceleration>,
    pub physics_bodies: HashMap<EntityId, PhysicsBody>,
    pub sprites: HashMap<EntityId, Sprite>,
    pub player_states: HashMap<EntityId, PlayerState>,
    pub enemy_ais: HashMap<EntityId, EnemyAI>,
    pub power_ups: HashMap<EntityId, PowerUp>,
    pub entity_types: HashMap<EntityId, EntityType>,
    pub next_id: u64,
}

pub type EntityId = u64;

impl World {
    pub fn new() -> Self {
        World {
            entities: Vec::new(),
            positions: HashMap::new(),
            velocities: HashMap::new(),
            accelerations: HashMap::new(),
            physics_bodies: HashMap::new(),
            sprites: HashMap::new(),
            player_states: HashMap::new(),
            enemy_ais: HashMap::new(),
            power_ups: HashMap::new(),
            entity_types: HashMap::new(),
            next_id: 0,
        }
    }

    pub fn spawn(&mut self) -> EntityId {
        let id = self.next_id;
        self.next_id += 1;
        self.entities.push(id);
        id
    }

    pub fn add_position(&mut self, entity: EntityId, pos: Position) { self.positions.insert(entity, pos); }
    pub fn add_velocity(&mut self, entity: EntityId, vel: Velocity) { self.velocities.insert(entity, vel); }
    pub fn add_acceleration(&mut self, entity: EntityId, acc: Acceleration) { self.accelerations.insert(entity, acc); }
    pub fn add_physics_body(&mut self, entity: EntityId, body: PhysicsBody) { self.physics_bodies.insert(entity, body); }
    pub fn add_sprite(&mut self, entity: EntityId, sprite: Sprite) { self.sprites.insert(entity, sprite); }
    pub fn add_player_state(&mut self, entity: EntityId, state: PlayerState) { self.player_states.insert(entity, state); }
    pub fn add_enemy_ai(&mut self, entity: EntityId, ai: EnemyAI) { self.enemy_ais.insert(entity, ai); }
    pub fn add_power_up(&mut self, entity: EntityId, pu: PowerUp) { self.power_ups.insert(entity, pu); }
    pub fn add_entity_type(&mut self, entity: EntityId, etype: EntityType) { self.entity_types.insert(entity, etype); }
}

// ── Sistemas: usan índices en lugar de referencias simultáneas ─────────────

pub struct MovementSystem;
impl MovementSystem {
    pub fn run(world: &mut World) {
        let dt = 1.0 / 120.0;
        // Recopilar IDs de entidades que tienen todos los componentes
        let entity_ids: Vec<EntityId> = world.entities.iter()
            .filter(|id| {
                world.positions.contains_key(id) &&
                world.velocities.contains_key(id) &&
                world.accelerations.contains_key(id) &&
                world.physics_bodies.contains_key(id)
            })
            .copied()
            .collect();

        for entity in entity_ids {
            // Leer valores inmutables primero
            let acc = *world.accelerations.get(&entity).unwrap();
            let phys = *world.physics_bodies.get(&entity).unwrap();
            let max_speed = match phys.entity_type {
                EntityType::Player => 300.0,
                EntityType::Enemy => 150.0,
                _ => 500.0,
            };

            // Actualizar velocidad con mut borrow separado
            {
                let vel = world.velocities.get_mut(&entity).unwrap();
                vel.x += acc.x * dt;
                vel.y += acc.y * dt * phys.gravity_scale;
                vel.x *= phys.friction;
                vel.x = vel.x.clamp(-max_speed, max_speed);
                vel.y = vel.y.clamp(-600.0, 1000.0);
            }

            // Actualizar posición con mut borrow separado
            {
                let vel = world.velocities.get(&entity).unwrap();
                let pos = world.positions.get_mut(&entity).unwrap();
                pos.x += vel.x * dt;
                pos.y += vel.y * dt;
            }

            // Actualizar timers del jugador
            if let Some(ps) = world.player_states.get_mut(&entity) {
                if ps.coyote_timer > 0.0 { ps.coyote_timer -= dt; }
                if ps.jump_buffer_timer > 0.0 { ps.jump_buffer_timer -= dt; }
            }
        }
    }
}

pub struct PhysicsSystem;
impl PhysicsSystem {
    pub fn run(world: &mut World) {
        let entity_ids: Vec<EntityId> = world.entities.iter()
            .filter(|id| {
                world.positions.contains_key(id) &&
                world.velocities.contains_key(id) &&
                world.physics_bodies.contains_key(id)
            })
            .copied()
            .collect();

        for entity in entity_ids {
            let phys = *world.physics_bodies.get(&entity).unwrap();
            if phys.solid {
                let pos = world.positions.get_mut(&entity).unwrap();
                let vel = world.velocities.get_mut(&entity).unwrap();
                if pos.y > 720.0 {
                    pos.y = 720.0;
                    vel.y = -vel.y * 0.5;
                }
            }
        }
    }
}

pub struct RenderSystem;
impl RenderSystem {
    pub fn run(world: &World) {
        let count = world.entities.iter()
            .filter(|id| world.positions.contains_key(*id) && world.sprites.contains_key(*id))
            .count();
        let _ = count;
    }
}

pub struct InputSystem;
impl InputSystem {
    pub fn run(world: &mut World) {
        let count = world.entities.iter()
            .filter(|id| world.velocities.contains_key(*id))
            .count();
        let _ = count;
    }
}

// ── GameWorld container ─────────────────────────────────────────────────────

pub struct GameWorld {
    pub world: World,
}

impl GameWorld {
    pub fn new() -> Self {
        GameWorld { world: World::new() }
    }

    pub fn run_systems(&mut self) {
        MovementSystem::run(&mut self.world);
        PhysicsSystem::run(&mut self.world);
        RenderSystem::run(&self.world);
        InputSystem::run(&mut self.world);
    }

    pub fn spawn_player(&mut self, x: f32, y: f32) -> EntityId {
        let id = self.world.spawn();
        self.world.add_position(id, Position::new(x, y));
        self.world.add_velocity(id, Velocity::default());
        self.world.add_acceleration(id, Acceleration::default());
        self.world.add_physics_body(id, PhysicsBody { entity_type: EntityType::Player, solid: true, collidable: true, gravity_scale: 1.0, friction: 0.8 });
        self.world.add_player_state(id, PlayerState::default());
        self.world.add_entity_type(id, EntityType::Player);
        id
    }

    pub fn spawn_enemy(&mut self, x: f32, y: f32) -> EntityId {
        let id = self.world.spawn();
        self.world.add_position(id, Position::new(x, y));
        self.world.add_velocity(id, Velocity::default());
        self.world.add_acceleration(id, Acceleration::default());
        self.world.add_physics_body(id, PhysicsBody { entity_type: EntityType::Enemy, solid: false, collidable: true, gravity_scale: 1.0, friction: 0.8 });
        self.world.add_enemy_ai(id, EnemyAI::default());
        self.world.add_entity_type(id, EntityType::Enemy);
        id
    }
}

impl Default for GameWorld {
    fn default() -> Self { Self::new() }
}
