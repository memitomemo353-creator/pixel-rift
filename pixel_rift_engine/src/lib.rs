//! Pixel Rift Engine — Core crates for the professional 2D platformer.
//! Modules: state, render, physics, audio, input, asset, ecs.

pub mod state;
pub mod render;
pub mod physics;
pub mod audio;
pub mod input;
pub mod asset;
pub mod ecs;

// Re-exports for convenience
pub use macroquad::prelude::*;

/// Result type used across the engine.
pub type EngineResult<T> = Result<T, EngineError>;

/// Engine-level error.
#[derive(Debug, thiserror::Error)]
pub enum EngineError {
    #[error("Asset load error: {0}")]
    Asset(String),
    #[error("Physics error: {0}")]
    Physics(String),
    #[error("Audio error: {0}")]
    Audio(String),
    #[error("Render error: {0}")]
    Render(String),
    #[error("State error: {0}")]
    State(String),
}
