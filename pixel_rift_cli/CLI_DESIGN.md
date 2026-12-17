# Pixel Rift CLI — Herramientas de Desarrollo

Diseño de herramientas de línea de comandos para el desarrollo de Pixel Rift, juego de plataformas 2D en Rust.

Workspace: `/root/pixel_rift/`
Crate: `pixel_rift_cli`
Binario: `pixel-rift-cli`

---

## 1. Estructura de comandos

```
pixel-rift-cli <command> [args]

Comandos disponibles:
  level     Editor de niveles .ron (crear, editar, validar)
  atlas     Builder de texturas atlas (PNG + XML metadata)
  validate  Validador de datos .ron (niveles, mundos, enemigos, items)
  convert   Convertidor de assets (SVG → PNG, WAV → OGG, etc.)
  audio     Organizador de música y SFX (renombrar, categorizar)
  world     Gestor de mundos (12 mundos, 10 niveles cada uno)
  boss      Generador de datos de jefes (FSM, fases, diálogos)
  help      Mostrar ayuda
  version   Mostrar versión
```

---

## 2. Comando `level` — Editor de niveles

### `pixel-rift-cli level new <world> <level> [--theme <theme>] [--size <w>x<h>]`

Crea un archivo de nivel vacío con estructura base.

**Argumentos:**
- `<world>` — Número de mundo (1-12)
- `<level>` — Número de nivel (1-10, o "secret" para niveles secretos)
- `--theme <theme>` — Bioma/tema del nivel (pradera, cueva, nieve, desierto, playa, castillo, cielo, selva, volcan, neon, espacio, nucleo)
- `--size <w>x<h>` — Dimensiones en tiles (default: 200x20)

**Salida:** `/root/pixel_rift/assets/levels/world_{world}/level_{level}.ron`

**Formato de salida (ejemplo):**
```ron
Level {
    id: "w1_l01",
    world: 1,
    level: 1,
    theme: "pradera",
    size: (200, 20),
    background_parallax: [
        ParallaxLayer { speed: 0.1, texture: "bg_clouds.png" },
        ParallaxLayer { speed: 0.3, texture: "bg_hills.png" },
    ],
    tiles: Vec<TileDef>,
    entities: Vec<EntityDef>,
    checkpoints: Vec<Checkpoint>,
    secrets: Vec<Secret>,
    boss: Option<BossRef>,
    music: "world_01_pradera.ogg",
    ambient: "ambient_forest.ogg",
}
```

### `pixel-rift-cli level edit <path> [--add-entity <type> <x> <y>] [--add-tile <type> <x> <y>] [--add-checkpoint <x> <y>]`

Edita un nivel existente añadiendo entidades o tiles.

### `pixel-rift-cli level validate <path>`

Valida que el archivo .ron del nivel sea sintáctica y lógicamente correcto.

**Checks realizados:**
- Archivo .ron parseable
- Coordenadas dentro de los límites del nivel
- No hay tiles solapados en posición de colisión
- Al menos un punto de spawn del jugador definido
- Si hay jefe, el boss ref existe en el mundo correspondiente
- Música y ambient referenciados existen en assets/

---

## 3. Comando `atlas` — Builder de texturas atlas

### `pixel-rift-cli atlas build <input_dir> <output_name> [--sheet-size <w>x<h>] [--padding <n>]`

Combina múltiples PNG de un directorio en un solo spritesheet con metadata XML (formato Kenney TextureAtlas).

**Argumentos:**
- `<input_dir>` — Directorio con imágenes PNG fuente
- `<output_name>` — Nombre base del atlas (sin extensión)
- `--sheet-size <w>x<h>` — Tamaño máximo del atlas (default: 2048x2048)
- `--padding <n>` — Padding entre sprites en píxeles (default: 1)

**Salida:**
- `/root/pixel_rift/assets/sprites/atlases/{output_name}.png`
- `/root/pixel_rift/assets/sprites/atlases/{output_name}.xml`

**Formato XML (Kenney TextureAtlas compatible):**
```xml
<TextureAtlas imagePath="{output_name}.png">
    <SubTexture name="sprite_name" x="0" y="0" width="32" height="32"/>
    ...
</TextureAtlas>
```

### `pixel-rift-cli atlas merge <atlas1.xml> <atlas2.xml> <output_name>`

Combina dos atlas existentes en uno nuevo.

---

## 4. Comando `validate` — Validador de datos

### `pixel-rift-cli validate levels <path>`

Valida todos los archivos .ron de niveles en un directorio.

### `pixel-rift-cli validate worlds <path>`

Valida la estructura de mundos (world manifest).

**Formato world.ron:**
```ron
World {
    id: 1,
    name: "Pradera Rota",
    theme: "pradera",
    levels: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10],
    secret_levels: [11, 12],
    boss: "rey_hongo",
    unlock_condition: "completar_nivel_10",
    background_music: "world_01.ogg",
}
```

### `pixel-rift-cli validate enemies <path>`

Valida definiciones de enemigos (tipos, stats, drops, AI).

### `pixel-rift-cli validate all <root_path>`

Ejecuta todas las validaciones y genera reporte.

**Salida del validador:**
```
/root/pixel_rift/assets/data/validation_report.txt
```

---

## 5. Comando `convert` — Convertidor de assets

### `pixel-rift-cli convert svg-to-png <input.svg> <output.png> [--width <n>] [--height <n>]`

Convierte SVG vectorial a PNG raster para runtime.

### `pixel-rift-cli convert audio <input.wav|mp3> <output.ogg> [--bitrate <n>]`

Convierte audio a OGG Vorbis (formato usado por el motor).

### `pixel-rift-cli convert batch <input_dir> <output_dir> <format>`

Conversión por lotes de múltiples archivos.

---

## 6. Comando `audio` — Organizador de música y SFX

### `pixel-rift-cli audio organize <source_dir> <target_dir>`

Escanea un directorio de audio y lo organiza por categoría.

**Estructura de salida:**
```
/root/pixel_rift/assets/audio/
  music/
    world_01_pradera.ogg
    world_02_cueva.ogg
    boss_01_rey_hongo.ogg
    menu_main.ogg
    ...
  sfx/
    steps/
      grass_1.ogg
      grass_2.ogg
      ...
    jumps/
      jump_normal.ogg
      jump_high.ogg
    hits/
      hurt.ogg
      bump.ogg
    powerups/
      gem.ogg
      coin.ogg
      magic.ogg
    ambient/
      forest.ogg
      cave.ogg
```

### `pixel-rift-cli audio rename <file> <new_name> [--category <music|sfx|ambient>] [--subcategory <steps|jumps|hits|...>]`

Renombra un archivo de audio siguiendo la convención de nombres del proyecto.

**Convención de nombres:**
- Música: `world_{nn}_{nombre}.ogg`, `boss_{nn}_{nombre}.ogg`, `menu_{nombre}.ogg`
- SFX: `sfx_{categoria}_{nombre}_{n}.ogg`
- Pasos: `step_{material}_{n}.ogg`

---

## 7. Comando `world` — Gestor de mundos

### `pixel-rift-cli world new <id> <nombre> <tema>`

Crea la estructura de un nuevo mundo con sus 10 niveles + secretos.

**Salida:** Carpeta `/root/pixel_rift/assets/levels/world_{id}/` con:
- `world.ron` — manifiesto del mundo
- `level_01.ron` a `level_10.ron`
- `level_secret_11.ron`, `level_secret_12.ron`

### `pixel-rift-cli world list`

Lista todos los mundos definidos y su estado (completo/incompleto).

### `pixel-rift-cli world unlock <id> <nivel>`

Marca un nivel como desbloqueado en el mundo.

---

## 8. Comando `boss` — Generador de datos de jefes

### `pixel-rift-cli boss new <nombre> <mundo> <fases>`

Genera plantilla de jefe con FSM multi-fase.

**Formato boss.ron:**
```ron
Boss {
    id: "rey_hongo",
    name: "Rey Hongo",
    world: 1,
    portrait: "portraits/rey_hongo.png",
    health_bar: true,
    phases: [
        BossPhase {
            id: 1,
            health_pct: 100,
            name: "Fase 1: Esporas",
            dialogues: [
                Dialogue { speaker: "rey_hongo", text: "¡Nadie pasa!", portrait: "angry" },
            ],
            attacks: ["salto", "esporas", "minions"],
            reward: "hongo_dorado",
        },
        BossPhase {
            id: 2,
            health_pct: 60,
            name: "Fase 2: Ira Fúngica",
            dialogues: [
                Dialogue { speaker: "rey_hongo", text: "¡Te aplastaré!", portrait: "furious" },
            ],
            attacks: ["salto_doble", "nube_toxica", "esporas_gigantes"],
            reward: "esencia_hongo",
        },
    ],
    secret_phase: Option<BossPhase>, // Solo al 100% coleccionables
}
```

---

## 9. Flujo de trabajo sugerido (desarrollo)

```
1. pixel-rift-cli world new 1 "Pradera Rota" pradera
   → Crea estructura del mundo 1 con 10 niveles + 2 secretos

2. pixel-rift-cli level new 1 1 --theme pradera --size 300x25
   → Crea nivel 1-1 vacío

3. pixel-rift-cli level edit assets/levels/world_1/level_1.ron \
     --add-entity slime_normal 150 12 \
     --add-tile terrain_grass_block 200 18 \
     --add-checkpoint 100 15

4. pixel-rift-cli atlas build assets/sprites/enemies/default/ enemies_atlas \
   --sheet-size 1024x1024 --padding 2
   → Genera enemies_atlas.png + enemies_atlas.xml

5. pixel-rift-cli convert svg-to-png assets/sprites/vector/bosses/rey_hongo.svg \
   assets/sprites/bosses/rey_hongo.png --width 256 --height 256

6. pixel-rift-cli audio organize downloads/music/ assets/audio/music/
   → Organiza música por mundo y categoría

7. pixel-rift-cli boss new rey_hongo 1 3
   → Genera plantilla de jefe con 3 fases

8. pixel-rift-cli validate all assets/
   → Valida todo y genera reporte de errores

9. Iterar: editar niveles, validar, compilar, probar en el juego
```

---

## 10. Formatos de archivo de salida

| Herramienta | Entrada | Salida | Ubicación |
|-------------|---------|--------|-----------|
| `level new` | Argumentos CLI | `.ron` | `assets/levels/world_{n}/level_{m}.ron` |
| `atlas build` | Directorio PNG | `.png` + `.xml` | `assets/sprites/atlases/` |
| `validate all` | Directorio raíz | `validation_report.txt` | `assets/data/` |
| `convert svg-to-png` | `.svg` | `.png` | `assets/sprites/` |
| `convert audio` | `.wav`/`.mp3` | `.ogg` | `assets/audio/` |
| `audio organize` | Directorio fuente | Archivos renombrados | `assets/audio/{categoria}/` |
| `world new` | Argumentos CLI | `world.ron` + niveles | `assets/levels/world_{n}/` |
| `boss new` | Argumentos CLI | `boss_{id}.ron` | `assets/data/bosses/` |

---

## 11. Estructura de datos RON sugerida

Todos los archivos de configuración usan RON (Rust Object Notation) para ser legibles y editables manualmente.

**Archivos clave:**
- `assets/data/worlds.ron` — Lista de todos los mundos
- `assets/data/enemies.ron` — Definición de todos los tipos de enemigos
- `assets/data/items.ron` — Items, power-ups, economía
- `assets/data/bosses/` — Un archivo por jefe
- `assets/levels/world_{n}/world.ron` — Manifiesto de cada mundo
- `assets/levels/world_{n}/level_{m}.ron` — Cada nivel individual

---

## 12. Próximos pasos para implementar

1. Escribir `Cargo.toml` de `pixel_rift_cli` con dependencias (clap, serde, ron, image, resvg, rodio)
2. Implementar comando `level new` y `level validate`
3. Implementar comando `atlas build`
4. Implementar comando `validate all`
5. Implementar comando `audio organize`
6. Implementar comando `world new` y `boss new`
7. Implementar comando `convert svg-to-png`

Cada comando es independiente y puede desarrollarse en paralelo.