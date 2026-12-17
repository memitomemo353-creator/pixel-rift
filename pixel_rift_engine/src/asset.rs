//! Pixel Rift Engine — Asset loader.
//! Carga PNG, OGG, XML atlas (Kenney spritesheets), RON (niveles, datos).

use crate::{EngineError, EngineResult};
use image::GenericImageView;
use macroquad::prelude::*;
use serde::de::DeserializeOwned;
use std::collections::HashMap;
use std::path::Path;

// ── Tipos de assets ──────────────────────────────────────────────────────────

/// Entrada de un sub-textura en un spritesheet XML (formato Kenney TextureAtlas).
#[derive(Debug, Clone, PartialEq)]
pub struct SubTexture {
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

/// Spritesheet cargado: textura + mapa de sub-texturas.
pub struct SpriteAtlas {
    pub texture: Texture2D,
    pub sub_textures: HashMap<String, SubTexture>,
    pub source_path: String,
}

/// Sonido cargado.
pub struct SoundAsset {
    pub data: Vec<u8>,
    pub format: AudioFormat,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AudioFormat {
    Ogg,
    Mp3,
    Wav,
}

/// Nivel cargado desde RON (estructura base).
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct LevelData {
    pub id: String,
    pub name: String,
    pub world_id: u8,
    pub level_number: u8,
    pub width: f32,
    pub height: f32,
    pub background_color: [f32; 4],
    pub tiles: Vec<TileData>,
    pub entities: Vec<EntityData>,
    pub checkpoints: Vec<CheckpointData>,
    pub secrets: Vec<SecretData>,
    pub spawn_point: (f32, f32),
    pub goal_point: (f32, f32),
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct TileData {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub tile_type: String,
    pub solid: bool,
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct EntityData {
    pub x: f32,
    pub y: f32,
    pub entity_type: String,
    pub properties: HashMap<String, String>,
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct CheckpointData {
    pub x: f32,
    pub y: f32,
    pub id: String,
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct SecretData {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub secret_type: String,
}

/// Configuración de mundo desde RON.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct WorldData {
    pub id: u8,
    pub name: String,
    pub theme: String,
    pub levels: Vec<u8>,
    pub boss_level: Option<u8>,
    pub background_color: [f32; 4],
    pub parallax_layers: Vec<String>,
}

/// Configuración de enemigos desde RON.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct EnemyConfig {
    pub id: String,
    pub name: String,
    pub hp: i32,
    pub speed: f32,
    pub damage: i32,
    pub sprite_atlas: String,
    pub sprite_frame: String,
    pub ai_type: String,
}

// ── AssetManager ─────────────────────────────────────────────────────────────

/// Gestor central de assets del juego.
pub struct AssetManager {
    pub atlases: HashMap<String, SpriteAtlas>,
    pub sounds: HashMap<String, SoundAsset>,
    pub levels: HashMap<String, LevelData>,
    pub worlds: HashMap<String, WorldData>,
    pub enemies: HashMap<String, EnemyConfig>,
}

impl AssetManager {
    pub fn new() -> Self {
        AssetManager {
            atlases: HashMap::new(),
            sounds: HashMap::new(),
            levels: HashMap::new(),
            worlds: HashMap::new(),
            enemies: HashMap::new(),
        }
    }

    /// Carga un spritesheet Kenney (PNG + XML atlas).
    pub async fn load_atlas(&mut self, key: &str, png_path: &str, xml_path: &str) -> EngineResult<()> {
        let texture = load_texture(png_path).await
            .map_err(|e| EngineError::Asset(format!("No se pudo cargar textura {png_path}: {e}")))?;

        let xml_content = std::fs::read_to_string(xml_path)
            .map_err(|e| EngineError::Asset(format!("No se pudo leer atlas XML {xml_path}: {e}")))?;

        let sub_textures = parse_kenney_xml(&xml_content)?;

        let atlas = SpriteAtlas {
            texture,
            sub_textures,
            source_path: png_path.to_string(),
        };

        self.atlases.insert(key.to_string(), atlas);
        Ok(())
    }

    /// Obtiene un sub-textura de un atlas por nombre de frame.
    pub fn get_sub_texture(&self, atlas_key: &str, frame_name: &str) -> Option<&SubTexture> {
        self.atlases
            .get(atlas_key)
            .and_then(|atlas| atlas.sub_textures.get(frame_name))
    }

    /// Dibuja un frame de un atlas en coordenadas del mundo.
    pub fn draw_atlas_frame(
        &self,
        atlas_key: &str,
        frame_name: &str,
        x: f32,
        y: f32,
        flip_x: bool,
        flip_y: bool,
        color: Color,
    ) -> EngineResult<()> {
        let atlas = self
            .atlases
            .get(atlas_key)
            .ok_or_else(|| EngineError::Asset(format!("Atlas no encontrado: {atlas_key}")))?;

        let sub = atlas
            .sub_textures
            .get(frame_name)
            .ok_or_else(|| EngineError::Asset(frame_name.to_string()))?;

        let rect = Rect {
            x: sub.x as f32 / atlas.texture.width() as f32,
            y: sub.y as f32 / atlas.texture.height() as f32,
            w: sub.width as f32 / atlas.texture.width() as f32,
            h: sub.height as f32 / atlas.texture.height() as f32,
        };

        let params = DrawTextureParams {
            source: Some(rect),
            flip_x,
            flip_y,
            ..Default::default()
        };

        draw_texture_ex(&atlas.texture, x, y, color, params);
        Ok(())
    }

    /// Carga un sonido desde archivo.
    pub fn load_sound(&mut self, key: &str, path: &str) -> EngineResult<()> {
        let path = Path::new(path);
        let data = std::fs::read(path)
            .map_err(|e| EngineError::Asset(format!("No se pudo leer sonido {path:?}: {e}")))?;

        let format = match path.extension().and_then(|e| e.to_str()) {
            Some("ogg") => AudioFormat::Ogg,
            Some("mp3") => AudioFormat::Mp3,
            Some("wav") => AudioFormat::Wav,
            _ => return Err(EngineError::Asset(format!("Formato de audio no soportado: {path:?}"))),
        };

        self.sounds.insert(key.to_string(), SoundAsset { data, format });
        Ok(())
    }

    /// Carga un nivel desde archivo RON.
    pub fn load_level_ron(&mut self, key: &str, path: &str) -> EngineResult<()> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| EngineError::Asset(format!("No se pudo leer nivel {path:?}: {e}")))?;

        let level: LevelData = ron::from_str(&content)
            .map_err(|e| EngineError::Asset(format!("Error parseando RON de nivel {path:?}: {e}")))?;

        self.levels.insert(key.to_string(), level);
        Ok(())
    }

    /// Carga configuración de mundo desde RON.
    pub fn load_world_ron(&mut self, key: &str, path: &str) -> EngineResult<()> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| EngineError::Asset(format!("No se pudo leer mundo {path:?}: {e}")))?;

        let world: WorldData = ron::from_str(&content)
            .map_err(|e| EngineError::Asset(format!("Error parseando RON de mundo {path:?}: {e}")))?;

        self.worlds.insert(key.to_string(), world);
        Ok(())
    }

    /// Carga configuración de enemigos desde RON.
    pub fn load_enemies_ron(&mut self, path: &str) -> EngineResult<()> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| EngineError::Asset(format!("No se pudo leer enemigos {path:?}: {e}")))?;

        let enemies: Vec<EnemyConfig> = ron::from_str(&content)
            .map_err(|e| EngineError::Asset(format!("Error parseando RON de enemigos {path:?}: {e}")))?;

        for enemy in enemies {
            self.enemies.insert(enemy.id.clone(), enemy);
        }
        Ok(())
    }

    /// Obtiene datos de un nivel.
    pub fn get_level(&self, key: &str) -> Option<&LevelData> {
        self.levels.get(key)
    }

    /// Obtiene datos de un mundo.
    pub fn get_world(&self, key: &str) -> Option<&WorldData> {
        self.worlds.get(key)
    }

    /// Obtiene configuración de un enemigo.
    pub fn get_enemy(&self, id: &str) -> Option<&EnemyConfig> {
        self.enemies.get(id)
    }

    /// Lista de IDs de niveles cargados.
    pub fn list_levels(&self) -> Vec<String> {
        self.levels.keys().cloned().collect()
    }

    /// Lista de IDs de mundos cargados.
    pub fn list_worlds(&self) -> Vec<String> {
        self.worlds.keys().cloned().collect()
    }
}

impl Default for AssetManager {
    fn default() -> Self {
        Self::new()
    }
}

// ── Parser de XML de Kenney TextureAtlas ────────────────────────────────────

/// Parsea el XML de un spritesheet de Kenney y retorna el mapa de sub-texturas.
fn parse_kenney_xml(xml: &str) -> EngineResult<HashMap<String, SubTexture>> {
    let mut sub_textures = HashMap::new();

    // Kenney XML format: <TextureAtlas imagePath="..."><SubTexture name="..." x="0" y="0" width="32" height="32"/></TextureAtlas>
    let mut remaining = xml;
    while let Some(start) = remaining.find("<SubTexture") {
        let end = remaining[start..].find("/>").map(|i| start + i + 2).unwrap_or(start + 1);
        let tag = &remaining[start..end];

        let name = extract_attribute(tag, "name")
            .ok_or_else(|| EngineError::Asset("SubTexture sin nombre en XML".to_string()))?;
        let x: i32 = extract_attribute(tag, "x")
            .and_then(|v| v.parse().ok())
            .unwrap_or(0);
        let y: i32 = extract_attribute(tag, "y")
            .and_then(|v| v.parse().ok())
            .unwrap_or(0);
        let width: i32 = extract_attribute(tag, "width")
            .and_then(|v| v.parse().ok())
            .unwrap_or(0);
        let height: i32 = extract_attribute(tag, "height")
            .and_then(|v| v.parse().ok())
            .unwrap_or(0);

        sub_textures.insert(
            name.clone(),
            SubTexture { name, x, y, width, height },
        );

        remaining = &remaining[end..];
    }

    if sub_textures.is_empty() {
        return Err(EngineError::Asset("No se encontraron SubTexture en el XML".to_string()));
    }

    Ok(sub_textures)
}

/// Extrae el valor de un atributo XML por nombre.
fn extract_attribute(tag: &str, attr_name: &str) -> Option<String> {
    let pattern = format!("{attr_name}=\"");
    let start = tag.find(&pattern)?;
    let start = start + pattern.len();
    let end = tag[start..].find('"')?;
    Some(tag[start..start + end].to_string())
}

/// Carga un archivo RON genérico (para cualquier tipo que implemente Deserialize).
pub fn load_ron<T: DeserializeOwned>(path: &str) -> EngineResult<T> {
    let content = std::fs::read_to_string(path)
        .map_err(|e| EngineError::Asset(format!("No se pudo leer RON {path}: {e}")))?;
    ron::from_str(&content).map_err(|e| EngineError::Asset(format!("Error parseando RON {path}: {e}")))
}

/// Guarda un archivo RON genérico.
pub fn save_ron<T: serde::Serialize>(data: &T, path: &str) -> EngineResult<()> {
    let content = ron::to_string(data).map_err(|e| EngineError::Asset(format!("Error serializando RON: {e}")))?;
    std::fs::write(path, content).map_err(|e| EngineError::Asset(format!("No se pudo escribir RON {path}: {e}")))
}

/// Carga una imagen PNG y la convierte en Texture2D de macroquad.
pub async fn load_texture_from_png(path: &str) -> EngineResult<Texture2D> {
    load_texture(path).await.map_err(|e| EngineError::Asset(format!("No se pudo cargar PNG {path}: {e}")))
}

/// Obtiene las dimensiones de un PNG sin cargarlo en GPU.
pub fn png_dimensions(path: &str) -> EngineResult<(u32, u32)> {
    let img = image::open(path)
        .map_err(|e| EngineError::Asset(format!("No se pudo abrir PNG {path}: {e}")))?;
    Ok(img.dimensions())
}
