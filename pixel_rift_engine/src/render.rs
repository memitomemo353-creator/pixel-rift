//! Pixel Rift Engine — Rendering with macroquad.
//! Camera with multi-layer parallax support.

use macroquad::prelude::*;

// ── Utilidades ──────────────────────────────────────────────────────────────

fn shake_random(seed: u32) -> f32 {
    let x = ((seed * 1103515245 + 12345) >> 16) as f32 / 32768.0;
    x * 2.0 - 1.0
}

/// Una capa de parallax con velocidad de scroll y textura repetible.
pub struct ParallaxLayer {
    pub texture: Texture2D,
    pub scroll_speed: f32,
    pub offset: f32,
    pub layer_index: i32,
}

impl ParallaxLayer {
    pub fn new(texture: Texture2D, scroll_speed: f32, layer_index: i32) -> Self {
        ParallaxLayer {
            texture,
            scroll_speed,
            offset: 0.0,
            layer_index,
        }
    }

    pub fn update(&mut self, dt: f32, camera_x: f32) {
        self.offset = (camera_x * self.scroll_speed) % self.texture.width() as f32;
    }

    pub fn draw(&self, screen_w: f32, screen_h: f32) {
        let texture_w = self.texture.width() as f32;
        let texture_h = self.texture.height() as f32;
        let scale_x = screen_w / texture_w;
        let scale_y = screen_h / texture_h;

        // Dibujar dos copias para scroll infinito
        draw_texture_ex(
            &self.texture,
            -self.offset,
            0.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(texture_w * scale_x, texture_h * scale_y)),
                ..Default::default()
            },
        );
        draw_texture_ex(
            &self.texture,
            texture_w * scale_x - self.offset,
            0.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(texture_w * scale_x, texture_h * scale_y)),
                ..Default::default()
            },
        );
    }
}

/// Cámara del juego con posición, zoom y capas de parallax.
pub struct Camera {
    pub x: f32,
    pub y: f32,
    pub zoom: f32,
    pub screen_w: f32,
    pub screen_h: f32,
    pub parallax_layers: Vec<ParallaxLayer>,
    pub shake_timer: f32,
    pub shake_intensity: f32,
}

impl Camera {
    pub fn new(screen_w: f32, screen_h: f32) -> Self {
        Camera {
            x: 0.0,
            y: 0.0,
            zoom: 1.0,
            screen_w,
            screen_h,
            parallax_layers: Vec::new(),
            shake_timer: 0.0,
            shake_intensity: 0.0,
        }
    }

    pub fn add_parallax_layer(&mut self, layer: ParallaxLayer) {
        self.parallax_layers.push(layer);
    }

    pub fn follow(&mut self, target_x: f32, target_y: f32, lerp: f32) {
        let target_x = target_x - self.screen_w / 2.0;
        let target_y = target_y - self.screen_h / 2.0;
        self.x += (target_x - self.x) * lerp;
        self.y += (target_y - self.y) * lerp;

        // Actualizar capas parallax
        for layer in &mut self.parallax_layers {
            layer.update(1.0 / 120.0, self.x);
        }
    }

    pub fn shake(&mut self, intensity: f32, duration: f32) {
        self.shake_intensity = intensity;
        self.shake_timer = duration;
    }

    pub fn update_shake(&mut self, dt: f32) {
        if self.shake_timer > 0.0 {
            self.shake_timer -= dt;
            if self.shake_timer <= 0.0 {
                self.shake_intensity = 0.0;
            }
        }
    }

    pub fn get_shake_offset(&self) -> (f32, f32) {
        if self.shake_timer > 0.0 {
            let seed = (self.shake_timer * 1000.0) as u32;
            let rand_x = shake_random(seed) * self.shake_intensity;
            let rand_y = shake_random(seed.wrapping_add(1)) * self.shake_intensity;
            (rand_x, rand_y)
        } else {
            (0.0, 0.0)
        }
    }

    /// Convierte coordenadas del mundo a coordenadas de pantalla.
    pub fn world_to_screen(&self, wx: f32, wy: f32) -> (f32, f32) {
        let (sx, sy) = self.get_shake_offset();
        (
            (wx - self.x) * self.zoom + sx,
            (wy - self.y) * self.zoom + sy,
        )
    }

    /// Convierte coordenadas de pantalla a coordenadas del mundo.
    pub fn screen_to_world(&self, sx: f32, sy: f32) -> (f32, f32) {
        let (shake_x, shake_y) = self.get_shake_offset();
        (
            (sx - shake_x) / self.zoom + self.x,
            (sy - shake_y) / self.zoom + self.y,
        )
    }
}

/// Sistema de renderizado principal.
pub struct Renderer {
    pub camera: Camera,
    pub background_color: Color,
}

impl Renderer {
    pub fn new(screen_w: f32, screen_h: f32) -> Self {
        Renderer {
            camera: Camera::new(screen_w, screen_h),
            background_color: Color::new(0.1, 0.1, 0.2, 1.0),
        }
    }

    pub fn begin_frame(&mut self) {
        clear_background(self.background_color);
        self.camera.update_shake(1.0 / 120.0);

        // Dibujar capas parallax (de atrás hacia adelante)
        for layer in &self.camera.parallax_layers {
            layer.draw(self.camera.screen_w, self.camera.screen_h);
        }
    }

    pub fn end_frame(&self) {
        // placeholder para efectos post-proceso
    }

    pub fn draw_texture(
        &self,
        texture: &Texture2D,
        world_x: f32,
        world_y: f32,
        color: Color,
    ) {
        let (sx, sy) = self.camera.world_to_screen(world_x, world_y);
        draw_texture_ex(
            texture,
            sx,
            sy,
            color,
            DrawTextureParams::default(),
        );
    }

    pub fn draw_texture_ex(
        &self,
        texture: &Texture2D,
        world_x: f32,
        world_y: f32,
        color: Color,
        params: DrawTextureParams,
    ) {
        let (sx, sy) = self.camera.world_to_screen(world_x, world_y);
        draw_texture_ex(texture, sx, sy, color, params);
    }

    pub fn draw_rectangle(&self, world_x: f32, world_y: f32, w: f32, h: f32, color: Color) {
        let (sx, sy) = self.camera.world_to_screen(world_x, world_y);
        draw_rectangle(sx, sy, w * self.camera.zoom, h * self.camera.zoom, color);
    }

    pub fn draw_text(
        &self,
        text: &str,
        world_x: f32,
        world_y: f32,
        font_size: u16,
        color: Color,
    ) {
        let (sx, sy) = self.camera.world_to_screen(world_x, world_y);
        draw_text(text, sx, sy, font_size as f32, color);
    }
}
