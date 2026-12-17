# Pixel Rift - GDD ↔ Kenney Asset Mapping
*Generado automáticamente - completar manualmente*

## 1. ENEMIGOS - Inventario Kenney (Default resolution)

| Tipo Base | Variantes Animación | Frames | GDD Mundo Objetivo | Notas |
|-----------|---------------------|--------|-------------------|-------|
| saw | idle, a, b | 3 | 6 Castillo, 10 Ciudad | Sierra giratoria, trampa |
| fly | a, b, rest | 3 | 1 Pradera, 8 Selva | Mosca genérica |
| fish_purple | rest, down, up | 3 | 5 Playa, 9 Volcán (lava) | Pez vertical |
| bee | a, b, rest | 3 | 8 Selva | Abeja voladora |
| barnacle_attack | a, b, rest | 3 | 2 Cueva, 6 Castillo | Barnacle techo |
| worm_ring | move_a, move_b, rest | 3 | 4 Desierto, 11 Espacio | Gusano anillo |
| worm_normal | move_a, move_b, rest | 3 | 2 Cueva, 4 Desierto | Gusano tierra |
| snail | walk_a, walk_b, rest, shell | 4 | 1 Pradera, 3 Nieve | Caracol con caparazón |
| slime_spike | walk_a, walk_b, rest, flat | 4 | 9 Volcán | Slime pinchos |
| slime_normal | walk_a, walk_b, rest, flat | 4 | 1 Pradera | Slime base |
| slime_fire | walk_a, walk_b, rest, flat | 4 | 9 Volcán | Slime fuego |
| slime_block | walk_a, walk_b, rest, flat, jump | 5 | 6 Castillo | Slime bloque |
| mouse | walk_a, walk_b, rest | 3 | 1 Pradera, 4 Desierto | Ratón |
| ladybug | fly, rest, walk_a, walk_b | 4 | 8 Selva | Mariquita |
| frog | idle, jump, rest | 3 | 3 Nieve, 5 Playa | Rana |
| fish_yellow | swim_a, swim_b, rest | 3 | 5 Playa | Pez nadar |
| fish_blue | swim_a, swim_b, rest | 3 | 5 Playa, 11 Espacio | Pez burbuja |
| block | idle, fall, rest | 3 | 6 Castillo, 10 Ciudad | Bloque cayente |

**Total base: ~19 tipos únicos** → GDD pide 20+ por mundo = **CREAR 200+ enemigos custom**

---

## 2. TILES - Inventario Kenney por Bioma (6 biomas × ~50 variants)

### Biomas Kenney → GDD Mapping
| Kenney Bioma | Tiles Principales | GDD Mundos Cubiertos | Cobertura |
|--------------|-------------------|----------------------|-----------|
| grass | block, corners(4), edges(4), ramps(4), clouds(5) | 1 Pradera | 90% |
| dirt | block, corners(4), edges(4), ramps(4), clouds(5) | 2 Cueva (base) | 60% |
| sand | block, corners(4), edges(4), ramps(4), clouds(5) | 4 Desierto, 5 Playa | 80% |
| snow | block, corners(4), edges(4), ramps(4), clouds(5) | 3 Nieve | 90% |
| stone | block, corners(4), edges(4), ramps(4), clouds(5) | 6 Castillo, 9 Volcán (base) | 60% |
| purple | block, corners(4), edges(4), ramps(4), clouds(5) | 7 Cielo, 11 Espacio, 12 Núcleo | 50% |

### Objetos Funcionales Kenney
| Categoría | Assets | Uso GDD |
|-----------|--------|---------|
| Coins | bronze, silver, gold (side views) | Economía 3 tiers |
| Gems | blue, green, red, yellow | 4 gemas poder / coleccionables |
| Hearts | full, empty, half | Vidas HUD |
| Keys | blue, green, red, yellow + HUD | Llaves maestra / progreso |
| Flags | blue, red, green, yellow (a/b) | Checkpoints / meta nivel |
| Switches | blue, green, red, yellow (pressed) | Puzzles 4 colores |
| Locks | blue, green, red, yellow | Puertas coloreadas |
| Levers | left, right, center | Interruptores |
| Doors | closed, open, top variants | Transiciones |
| Ladders | top, middle, bottom | Escalada |
| Ropes | straight, attached | Cuerdas |
| Springs | normal, out | Rebote |
| Spikes | static | Daño |
| Bombs | normal, active | Explosivos |
| Conveyors | animated | Cintas transportadoras |
| Bridges | normal, logs | Puentes |
| Fences | normal, broken | Vallas |
| Bushes | decorative | Decoración |
| Cactus | decorative | Desierto |
| Hills | top, smile | Fondos decorativos |
| Torches | off, on_a, on_b | Iluminación animada |
| Water/Lava | normal, top, top_low | Fluidos animados |
| Signs | exit, left, right | Señales |
| Chains | vertical | Cadenas |
| Weights | physics | Pesas puzzles |
| Windows | decorative | Castillo/Ciudad |
| Mushrooms | brown, red | Power-up base / decoración |

---

## 3. PERSONAJES - Kenney (5 colores × 8 anims = 40 sprites)

| Animación | Frames | Uso GDD |
|-----------|--------|---------|
| idle | 1 | Base |
| walk_a, walk_b | 2 | Correr |
| jump | 1 | Salto |
| climb_a, climb_b | 2 | Escalar/cuerdas |
| duck | 1 | Agacharse/Slide |
| hit | 1 | Daño |
| front | 1 | Menú/HUD |

**Gap GDD**: Rift necesita **capa dinámica** + **10 power-up visual states** (crecer, pluma, fuego, escudo, velocidad, linterna, aleta, imán, invencibilidad, estrella)
→ Sistema overlay: base character + cape layer + power-up particle layer

---

## 4. FONDOS / PARALLAX - Kenney (7 capas × 2 res)

| Capa | Variantes | GDD Uso |
|------|-----------|---------|
| clouds | nubes suaves | Capa lejana todos mundos |
| color_hills | colinas coloridas | Capa media 1, 8 |
| color_desert | dunas | Capa media 4 |
| color_mushrooms | hongos gigantes | Capa media 1, 8 |
| color_trees | árboles | Capa media 1, 8 |
| fade_desert/hills/mushrooms/trees | gradientes | Transición horizonte |
| solid_sky/dirt/grass/sand/color | colores sólidos | Capa base |

**Falta GDD**: 12 mundos × 3-5 capas únicas + weather (lluvia, nieve, viento, ceniza, neón, estrellas) + parallax configurabile por nivel

---

## 5. AUDIO - Kenney (10 SFX)

| SFX | GDD Uso |
|-----|---------|
| sfx_jump, sfx_jump-high | Salto simple/doble |
| sfx_coin | Monedas |
| sfx_gem | Gemas/Power-ups |
| sfx_hurt | Daño jugador |
| sfx_bump | Rebote pared/suelo |
| sfx_disappear | Muerte enemigo/recogida |
| sfx_magic | Power-up mágico |
| sfx_select | UI menús |
| sfx_throw | Lanzar objetos |

**FALTA CRÍTICA GDD**:
- 12 temas musicales principales + variaciones (boss, tension, victory, menu)
- Ambientes por bioma (viento, agua, cueva, ciudad, espacio)
- SFX pasos por material (hierba, piedra, nieve, arena, metal, hielo, madera, agua)
- SFX power-ups específicos (crecer, pluma, fuego, escudo, velocidad, linterna, aleta, imán)
- Voces/grunts personaje
- Música jefes (12 + fases + secreto)

---

## 6. JEFES - Kenney: **CERO** → 100% CUSTOM

| Jefe GDD | Mundo | Referencia Visual Necesaria |
|----------|-------|----------------------------|
| Rey Hongo | 1 | Hongo gigante coronado, fases: salta, esporas, minions |
| Araña Reina | 2 | Araña grande, telarañas, huevos, ácido |
| Yeti Gigante | 3 | Yeti, avalancha, bloques hielo, rugido pantalla |
| Faraón Hueco | 4 | Momia faraón, arena, escarabajos, maldición |
| Kraken Pequeño | 5 | Pulpo, tentáculos, agua, tinta |
| Caballero Hueco | 6 | Armadura vacía, espada, sombrras, teleport |
| Ángel Caído | 7 | Alas rotas, luz/oscuridad, plumas proyectiles |
| Serpiente Emplumada | 8 | Serpiente voladora, veneno, plumas, ritual |
| Golem Magma | 9 | Roca viva, lava, meteoros, erupción |
| Hacker Fantasma | 10 | Glitch, código, drones, realidad virtual |
| Almirante Vacío | 11 | Traje espacial, gravedad, agujeros negros |
| NEXO (Final) | 12 | Sombra pura, múltiples formas, consume fragmentos |
| RIFT OSCURO (Secreto 100%) | ? | Rift corrupto, todas las capas, mirror fight |

---

## 7. EFECTOS / PARTÍCULAS / SHADERS - 100% CUSTOM

| Efecto | GDD Requerimiento |
|--------|-------------------|
| Polvo salto/aterrizaje | Por material (6 biomas) |
| Estela dash/ground pound | Color por power-up |
| Impacto enemigo | Hit flash + partículas tipo |
| Muerte enemigo | Poof + score popup |
| Power-up spawn/collect | Brillo + sonido único |
| Screen shake | Configurable intensidad |
| Flash daño/invencibilidad | Accesibilidad (reducir flashes) |
| Weather: lluvia, nieve, viento, ceniza, hojas, burbujas | Por mundo |
| Parallax shader | Capas infinitas scroll |
| Water/lava shader | Animación UV + distorsión |
| Glitch shader | Mundo 10, boss hacker |
| Portal/teleport shader | Mundos 7, 11, 12 |

---

## 8. UI / HUD / MENÚS - Kenney parcial

| Kenney HUD | Cobertura GDD |
|------------|---------------|
| Números 0-9, %, × | Score, monedas, tiempo |
| Corazón full/empty/half | Vidas (3-9 según dificultad) |
| Moneda icon | HUD moneda |
| Llaves 4 colores + icon | Progreso |
| Player icons 5 colores + casco | Perfil / selección |

**FALTA GDD**:
- Minimapa (tiles mini + icons)
- Barra vida boss + retrato + nombre
- Diálogos: retratos, nombre, choices, textbox
- Menú principal: logo animado, fondo parallax, botones
- World map: nodos, caminos, secretos, iconos mundo
- Tienda: items, precios, descripciones, preview
- Árbol habilidades / mejoras
- Logros / trofeos
- Pantalla pausa: resume, settings, map, quit
- Game Over: stats, continue, retry, menu
- Créditos finales
- Settings: audio, video, controls, accessibility, language
- Touch controls layout (móvil)

---

## 9. TEXTURAS EXTERNAS RECOMENDADAS (URLs gratuitas/CC0)

### Kenney.nl (mismo autor - packs compatibles)
- **Platformer Art Deluxe** (paid, $15) - más tiles, enemigos, UI: https://kenney.nl/assets/platformer-art-deluxe
- **Abstract Platformer** - estilo geométrico para mundo 10/11: https://kenney.nl/assets/abstract-platformer
- **Mini Dungeon** - tiles castillo/mazmorra extra: https://kenney.nl/assets/mini-dungeon
- **Roguelike Dungeon** - estilo pixel art alternativo: https://kenney.nl/assets/roguelike-dungeon
- **UI Pack** - botones, panels, sliders, iconos completos: https://kenney.nl/assets/ui-pack
- **Audio Pack** - 100+ SFX + música loops: https://kenney.nl/assets/impact-sounds / https://kenney.nl/assets/music-jingles

### Itch.io / OpenGameArt (CC0 / CC-BY)
- **Pixel Platformer Tilesets** (Ansimuz - paid pero barato): https://ansimuz.itch.io/
- **Sunny Land** (free, 100+ tiles): https://ansimuz.itch.io/sunny-land
- **Pixel Adventure** (free, characters + tiles): https://pixel-poem.itch.io/pixel-adventure-1
- **2D Platformer Assets** (free): https://opengameart.org/content/2d-platformer-tileset
- **Boss Sprites** (free): https://opengameart.org/content/boss-monsters
- **Particle Effects** (free): https://opengameart.org/content/particle-effects-pixel-art
- **UI Packs** (free): https://opengameart.org/content/ui-pack-1

### Música (CC-BY / Free)
- **Kevin MacLeod** (incompetech.com) - cientos tracks CC-BY
- **Eric Matyas** (soundimage.org) - loops por género
- **OpenGameArt Music**: https://opengameart.org/content/music
- **Freesound.org** - SFX específicos (requiere cuenta)

### Herramientas Pipeline
- **TexturePacker** (paid) / **libgdx texturepacker** (free) - atlas generation
- **Tiled Map Editor** (free) - nivel design: https://www.mapeditor.org/
- **Aseprite** (paid) / **LibreSprite** (free) - pixel art animation
- **RON Editor** - data-driven level design

---

## 10. PRÓXIMOS PASOS RECOMENDADOS

1. **Completar este mapeo** → definir lista exacta de assets faltantes por mundo
2. **Decidir pipeline**: 
   - Runtime loading (PNG+XML+OGG) vs Compile-time bake (include_bytes + atlas)
   - Vector SVG → render runtime (resvg) vs pre-render a atlas
3. **Elegir motor** basado en pipeline decidido
4. **Crear estructura workspace Cargo** con crates: engine, game, assets, ui, audio
5. **Prototipo mínimo**: game loop + asset loader + 1 nivel test + player movement
6. **Iterar por sistemas**: movimiento → enemigos → tiles → power-ups → jefes → meta

---

*Documento vivo - actualizar conforme se tomen decisiones*
