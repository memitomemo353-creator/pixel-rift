//! Pixel Rift Engine — Physics simple (sin rapier2d, dependencias mínimas).
//! Colisiones AABB + gravedad simple.

use crate::{EngineError, EngineResult};

// ── Configuración de física ────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct PhysicsConfig {
    pub gravity: (f32, f32),
    pub dt: f32,
}

impl Default for PhysicsConfig {
    fn default() -> Self {
        PhysicsConfig {
            gravity: (0.0, 9.81 * 60.0),
            dt: 1.0 / 120.0,
        }
    }
}

/// Mundo físico simple con gravedad y colisiones AABB.
pub struct PhysicsWorld {
    pub config: PhysicsConfig,
    pub time: f32,
}

impl PhysicsWorld {
    pub fn new(config: PhysicsConfig) -> Self {
        PhysicsWorld { config, time: 0.0 }
    }

    pub fn step(&mut self, dt: f32) {
        self.time += dt;
        // La física real se aplica en MovementSystem via gravedad
    }

    /// Detecta colisión AABB entre dos rectángulos.
    pub fn aabb_overlap(a: &AABB, b: &AABB) -> bool {
        a.x < b.x + b.w && a.x + a.w > b.x && a.y < b.y + b.h && a.y + a.h > b.y
    }

    /// Resuelve colisión AABB retornando vector de penetración mínima.
    pub fn aabb_resolve(a: &AABB, b: &AABB) -> Option<(f32, f32)> {
        if !Self::aabb_overlap(a, b) {
            return None;
        }

        let overlap_x = (a.x + a.w / 2.0 - (b.x + b.w / 2.0)).abs();
        let overlap_y = (a.y + a.h / 2.0 - (b.y + b.h / 2.0)).abs();
        let min_x = (a.w + b.w) / 2.0;
        let min_y = (a.h + b.h) / 2.0;

        let dx = min_x - overlap_x;
        let dy = min_y - overlap_y;

        if dx < dy {
            let sign = if a.x < b.x { -1.0 } else { 1.0 };
            Some((dx * sign, 0.0))
        } else {
            let sign = if a.y < b.y { -1.0 } else { 1.0 };
            Some((0.0, dy * sign))
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct AABB {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl AABB {
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        AABB { x, y, w, h }
    }

    pub fn overlaps(&self, other: &AABB) -> bool {
        PhysicsWorld::aabb_overlap(self, other)
    }

    pub fn resolve(&self, other: &AABB) -> Option<(f32, f32)> {
        PhysicsWorld::aabb_resolve(self, other)
    }
}

/// Sistema de física del mundo (sin rapier2d).
pub struct PhysicsSystem {
    pub physics_world: PhysicsWorld,
}

impl PhysicsSystem {
    pub fn new(config: PhysicsConfig) -> Self {
        PhysicsSystem {
            physics_world: PhysicsWorld::new(config),
        }
    }

    pub fn update(&mut self) {
        self.physics_world.step(self.physics_world.config.dt);
    }
}

impl Default for PhysicsSystem {
    fn default() -> Self {
        Self::new(PhysicsConfig::default())
    }
}
