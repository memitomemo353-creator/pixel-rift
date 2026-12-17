//! Pixel Rift Engine — Audio simple (sin rodio, dependencias mínimas).
//! Estructura lista para integrar rodio cuando se necesite.

use crate::{EngineError, EngineResult};

// ── Configuración de audio ───────────────────────────────────────────────

#[derive(Debug, Clone, Default)]
pub struct AudioConfig {
    pub master_volume: f32,
    pub music_volume: f32,
    pub sfx_volume: f32,
}

impl AudioConfig {
    pub fn new() -> Self {
        AudioConfig {
            master_volume: 1.0,
            music_volume: 0.7,
            sfx_volume: 1.0,
        }
    }
}

// ── Sonido cargado en memoria ────────────────────────────────────────────

pub struct Sound {
    pub data: Vec<u8>,
    pub format: AudioFormat,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AudioFormat {
    Ogg,
    Mp3,
    Wav,
}

// ── Sistema de audio simple (placeholder para rodio) ─────────────────────

pub struct AudioSystem {
    pub config: AudioConfig,
    pub loaded_sounds: std::collections::HashMap<String, Sound>,
    pub music_playing: bool,
    pub current_track: Option<String>,
}

impl AudioSystem {
    pub fn new() -> EngineResult<Self> {
        Ok(AudioSystem {
            config: AudioConfig::new(),
            loaded_sounds: std::collections::HashMap::new(),
            music_playing: false,
            current_track: None,
        })
    }

    pub fn load_sound(&mut self, key: &str, path: &str) -> EngineResult<()> {
        let path = std::path::Path::new(path);
        let data = std::fs::read(path)
            .map_err(|e| EngineError::Audio(format!("No se pudo leer {path:?}: {e}")))?;

        let format = match path.extension().and_then(|e| e.to_str()) {
            Some("ogg") => AudioFormat::Ogg,
            Some("mp3") => AudioFormat::Mp3,
            Some("wav") => AudioFormat::Wav,
            _ => return Err(EngineError::Audio(format!("Formato no soportado: {path:?}"))),
        };

        self.loaded_sounds.insert(key.to_string(), Sound { data, format });
        Ok(())
    }

    pub fn play_music(&mut self, key: &str, loop_track: bool) -> EngineResult<()> {
        if self.loaded_sounds.contains_key(key) {
            self.music_playing = true;
            self.current_track = Some(key.to_string());
            Ok(())
        } else {
            Err(EngineError::Audio(format!("Música no cargada: {key}")))
        }
    }

    pub fn play_sfx(&mut self, key: &str) -> EngineResult<()> {
        if self.loaded_sounds.contains_key(key) {
            Ok(())
        } else {
            Err(EngineError::Audio(format!("SFX no cargado: {key}")))
        }
    }

    pub fn stop_music(&mut self) {
        self.music_playing = false;
        self.current_track = None;
    }

    pub fn toggle_music_pause(&mut self) {}

    pub fn set_master_volume(&mut self, volume: f32) {
        self.config.master_volume = volume.clamp(0.0, 1.0);
    }

    pub fn set_music_volume(&mut self, volume: f32) {
        self.config.music_volume = volume.clamp(0.0, 1.0);
    }

    pub fn set_sfx_volume(&mut self, volume: f32) {
        self.config.sfx_volume = volume.clamp(0.0, 1.0);
    }

    pub fn update(&mut self) {}

    pub fn is_music_playing(&self) -> bool {
        self.music_playing
    }
}

impl Default for AudioSystem {
    fn default() -> Self {
        Self::new().unwrap()
    }
}
