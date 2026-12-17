//! pixel_rift_game/src/main.rs
//! Bucle principal del juego — Vertical Slice Mundo 1, Nivel 1-1.

use macroquad::prelude::*;
use pixel_rift_engine::{
    input::{GameAction, InputSystem},
    state::{GameState, StateMachine},
    asset::AssetManager,
    physics::{AABB, PhysicsSystem, PhysicsConfig},
    audio::AudioSystem,
};

mod player;
mod level;
mod enemy;
mod items;

use player::{Player, Facing};
use level::Level;
use enemy::{Enemy, EnemyState};
use items::{Item, ItemType, Hud};

#[macroquad::main("Pixel Rift")]
async fn main() {
    // Configurar ventana
    // set_window_size(1280, 720);  // optional
    // set_target_fps(120);         // optional

    // Inicializar sistemas
    let mut input = InputSystem::new();
    let mut state_machine = StateMachine::new();
    let mut _assets = AssetManager::new();
    let mut audio = AudioSystem::new().unwrap();
    let mut _physics = PhysicsSystem::new(PhysicsConfig::default());

    // Cargar nivel 1-1
    let mut level = match Level::load_from_ron("assets/levels/w01_l01.ron") {
        Ok(l) => l,
        Err(_) => {
            // Nivel por defecto si no hay archivo RON
            Level {
                data: level::LevelData {
                    id: "w01_l01".to_string(),
                    name: "Primer Paso".to_string(),
                    width: 2400.0,
                    height: 600.0,
                    background_color: [0.2, 0.6, 0.9, 1.0],
                    tiles: vec![],
                    entities: vec![],
                    checkpoints: vec![],
                    spawn_point: (100.0, 400.0),
                    goal_point: (2250.0, 400.0),
                },
                solid_tiles: vec![
                    // Suelo principal
                    AABB::new(0.0, 500.0, 400.0, 50.0),
                    AABB::new(500.0, 450.0, 300.0, 50.0),
                    AABB::new(900.0, 400.0, 400.0, 50.0),
                    AABB::new(1400.0, 350.0, 300.0, 50.0),
                    AABB::new(1800.0, 450.0, 400.0, 50.0),
                    // Plataformas flotantes
                    AABB::new(300.0, 350.0, 150.0, 20.0),
                    AABB::new(800.0, 300.0, 150.0, 20.0),
                    AABB::new(1300.0, 250.0, 150.0, 20.0),
                    AABB::new(1900.0, 300.0, 150.0, 20.0),
                ],
                checkpoints: vec![],
                goal: AABB::new(2250.0, 400.0, 32.0, 48.0),
                spawn: (100.0, 400.0),
                enemies: vec![(500.0, 430.0), (1200.0, 380.0)],
            }
        }
    };

    // Crear jugador en el spawn
    let mut player = Player::new(level.spawn.0, level.spawn.1);

    // Crear enemigos
    let mut enemies: Vec<Enemy> = level
        .enemies
        .iter()
        .map(|(x, y)| Enemy::new(*x, *y, *x - 50.0, *x + 100.0))
        .collect();

    // Crear ítems
    let mut items: Vec<Item> = vec![
        Item::new(200.0, 450.0, ItemType::CoinBronze),
        Item::new(240.0, 450.0, ItemType::CoinBronze),
        Item::new(280.0, 450.0, ItemType::CoinBronze),
        Item::new(600.0, 400.0, ItemType::CoinSilver),
        Item::new(1000.0, 350.0, ItemType::CoinGold),
        Item::new(level.goal.x - 40.0, level.goal.y - 60.0, ItemType::Checkpoint),
    ];

    let mut hud = Hud::new();
    let mut camera_x = 0.0;
    let mut frame_count = 0u32;
    let mut level_completed = false;
    let mut level_completed_timer = 0.0f32;

    state_machine.switch(GameState::Playing).unwrap();

    loop {
        let dt = get_frame_time();
        frame_count += 1;

        // Limpiar pantalla
        clear_background(Color::from_hex(0x87CEEBFF)); // cielo azul

        // Actualizar input
        input.update();

        // Salir con ESC
        if input.is_pressed(GameAction::Pause) {
            break;
        }

        // Reiniciar con R si murió
        if player.health <= 0 && input.is_pressed(GameAction::MenuConfirm) {
            player = Player::new(level.spawn.0, level.spawn.1);
            player.lives = 3;
            level_completed = false;
            level_completed_timer = 0.0;
        }

        // Actualizar solo si estamos jugando y no murió
        if state_machine.is_playing() && player.health > 0 && !level_completed {
            // Actualizar jugador
            player.update(dt, &input, &level.solid_tiles);

            // Actualizar enemigos
            for enemy in &mut enemies {
                enemy.update(dt, &level.solid_tiles);
            }

            // Colisión jugador con enemigos
            let player_aabb = player.get_aabb();
            for enemy in &mut enemies {
                if enemy.state != EnemyState::Dead && player_aabb.overlaps(&enemy.get_aabb()) {
                    // Rebote si caemos encima
                    if player.velocity.y > 0.0 && player.position.y + player.size.y < enemy.position.y + enemy.size.y - 4.0 {
                        player.enemy_bounce();
                        if enemy.take_damage() {
                            // enemigo muerto, reproducir sonido
                            let _ = audio.play_sfx("sfx_disappear");
                        }
                    } else if player.invulnerable_timer <= 0.0 {
                        player.take_damage(1);
                        let _ = audio.play_sfx("sfx_hurt");
                    }
                }
            }

            // Colisión jugador con ítems
            for item in &mut items {
                if !item.collected && player_aabb.overlaps(&item.get_aabb()) {
                    item.collected = true;
                    match item.item_type {
                        ItemType::CoinBronze | ItemType::CoinSilver | ItemType::CoinGold => {
                            player.add_coin(item.value);
                            let _ = audio.play_sfx("sfx_coin");
                        }
                        ItemType::Checkpoint => {
                            let _ = audio.play_sfx("sfx_select");
                        }
                        ItemType::Goal => {
                            // Nivel completado
                            let _ = audio.play_sfx("sfx_gem");
                            level_completed = true;
                            level_completed_timer = 2.0;
                        }
                    }
                }
            }

            // Cámara sigue al jugador
            camera_x = (player.position.x - 640.0).clamp(0.0, level.data.width - 1280.0);
        }

        if level_completed {
            level_completed_timer -= dt;
        }

        // Dibujar mundo (con cámara)
        set_camera(&Camera2D {
            target: Vec2::new(camera_x + 640.0, 360.0),
            offset: Vec2::new(640.0, 360.0),
            zoom: Vec2::new(1.0, 1.0),
            rotation: 0.0,
            render_target: None,
            viewport: None,
        });

        // Dibujar fondo
        draw_rectangle(0.0, 0.0, level.data.width, level.data.height, Color::from_hex(0x87CEEBFF));

        // Dibujar tiles
        for tile in &level.solid_tiles {
            draw_rectangle(
                tile.x,
                tile.y,
                tile.w,
                tile.h,
                Color::from_hex(0x556B2FFF), // verde oscuro
            );
        }

        // Dibujar meta
        draw_rectangle(
            level.goal.x,
            level.goal.y,
            level.goal.w,
            level.goal.h,
            RED,
        );
        draw_rectangle_lines(
            level.goal.x,
            level.goal.y,
            level.goal.w,
            level.goal.h,
            2.0,
            YELLOW,
        );

        // Dibujar ítems
        for item in &items {
            if !item.collected {
                let color = match item.item_type {
                    ItemType::CoinBronze => BROWN,
                    ItemType::CoinSilver => Color::from_hex(0xC0C0C0FF),
                    ItemType::CoinGold => GOLD,
                    ItemType::Checkpoint => BLUE,
                    ItemType::Goal => RED,
                };
                draw_rectangle(item.position.x, item.position.y, item.size.x, item.size.y, color);
            }
        }

        // Dibujar enemigos
        for enemy in &enemies {
            if enemy.state != EnemyState::Dead {
                let color = if enemy.invulnerable_timer > 0.0 {
                    PINK
                } else {
                    RED
                };
                draw_rectangle(enemy.position.x, enemy.position.y, enemy.size.x, enemy.size.y, color);
            }
        }

        // Dibujar jugador
        let player_color = if player.invulnerable_timer > 0.0 && frame_count % 4 < 2 {
            WHITE
        } else {
            match player.facing {
                Facing::Right => BLUE,
                Facing::Left => DARKBLUE,
            }
        };
        draw_rectangle(
            player.position.x,
            player.position.y,
            player.size.x,
            player.size.y,
            player_color,
        );

        // Resetear cámara para HUD
        set_default_camera();

        // Dibujar HUD
        hud.draw(player.lives, player.coins, &level.data.name);

        // Dibujar instrucciones
        draw_text(
            "Flechas/AD: Mover | Espacio: Saltar | Shift: Correr | S: Agacharse/Slide | X: Interactuar",
            20.0,
            700.0,
            20.0,
            LIGHTGRAY,
        );

        // Pantallas de estado
        if player.health <= 0 {
            draw_text("GAME OVER", 500.0, 300.0, 50.0, RED);
            draw_text("Presiona R para reiniciar", 460.0, 360.0, 25.0, WHITE);
        } else if level_completed && level_completed_timer > 0.0 {
            draw_text("¡NIVEL COMPLETADO!", 450.0, 300.0, 50.0, GOLD);
        }

        // Audio update
        audio.update();

        next_frame().await;
    }
}
