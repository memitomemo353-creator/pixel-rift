# Pixel Rift — UI/UX Design Document
**Professional 2D Platformer — Rust Engine**

- **Resolución base:** 1920x1080 (16:9), escalable con letterbox
- **Escala UI:** 1.0x en 1080p, ajuste automático según resolución
- **Paleta Kenney UI Pack:** Blue, Green, Grey, Red, Yellow
- **Fuente:** Pixel art bitmap (Kenney HUD characters 0-9, %) escalada con filtro nearest-neighbor
- **Idiomas:** ES, EN, JA, KO, ZH-CN (UTF-8, fuente por idioma si es necesario)

---

## 1. ESTRUCTURA DE MENÚS

### 1.1 MainMenu (Menú Principal)
**Fondo:** Parallax 3 capas (cielo, montañas, árboles) del mundo 1 (Pradera Rota)

```
┌─────────────────────────────────────────────────────────────┐
│                    [ LOGO PIXEL RIFT ]                      │
│                    (animado, centro-top)                    │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│   [ JUGAR        ]   ← highlight azul (Kenney button_blue)  │
│   [ CONTINUAR    ]   (grises si no hay save)                │
│   [ MUNDO        ]   → abre WorldMap                        │
│   [ TIENDA       ]   → abre Store                           │
│   [ OPCIONES     ]   → abre Options                         │
│   [ EXTRAS       ]   → abre Extras                          │
│   [ CRÉDITOS     ]   → abre Credits                         │
│   [ SALIR        ]                                          │
│                                                             │
├─────────────────────────────────────────────────────────────┤
│  Perfil: [NombreJugador]  |  Monedas: [999]  |  Vidas: [♥♥♥]│
└─────────────────────────────────────────────────────────────┘
```

**Elementos:**
- Logo animado (parteículas + destellos Kenney Particle Pack)
- 8 botones rectangulares Kenney (color azul por defecto, hover = glow)
- Footer: nombre del perfil, monedas totales, vidas máximas desbloqueadas
- SFX: `sfx_select` al navegar, `click-a` al seleccionar

### 1.2 Profile (Perfil de Jugador)
```
┌─────────────────────────────────────────────────────────────┐
│                    PERFIL DE JUGADOR                        │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│  [Avatar Rift beige]                                        │
│                                                             │
│  Nombre: _______________  (editable)                        │
│  Nivel: 12    XP: 8400/10000   [████████████░░░░]          │
│                                                             │
│  Estadísticas:                                              │
│    • Niveles completados: 87 / 120                          │
│    • Secretos encontrados: 23 / 45                          │
│    • Jefes derrotados: 11 / 12                              │
│    • Monedas totales: 15,420                                │
│    • Tiempo jugado: 42h 15m                                 │
│                                                             │
│  Logros desbloqueados: 14 / 30                              │
│                                                             │
│  [ VOLVER ]  [ EDITAR NOMBRE ]                              │
└─────────────────────────────────────────────────────────────┘
```

### 1.3 Stats (Estadísticas Detalladas)
```
┌─────────────────────────────────────────────────────────────┐
│                    ESTADÍSTICAS                             │
├─────────────────────────────────────────────────────────────┤
│  Mundo 1: Pradera Rota    [★★★☆☆]  8/10 niveles            │
│  Mundo 2: Cueva Cristal   [★★★★☆]  10/10 niveles           │
│  Mundo 3: Nieve Eterna    [★★★★★]  10/10 + secreto         │
│  ...                                                        │
│  Mundo 12: Núcleo Rift    [ ⚫ ]  0/10 (bloqueado)          │
│                                                             │
│  Enemigos derrotados: [tipo] × [cantidad]                   │
│  Power-ups recogidos: [tipo] × [cantidad]                   │
│  Muertes totales: 234                                       │
│  Saltos totales: 12,450                                     │
│                                                             │
│  [ EXPORTAR ]  [ REINICIAR ESTADÍSTICAS ]                   │
└─────────────────────────────────────────────────────────────┘
```

### 1.4 Store (Tienda)
```
┌─────────────────────────────────────────────────────────────┐
│                      TIENDA DE POWER-UPS                    │
├─────────────────────────────────────────────────────────────┤
│  Monedas disponibles: [1,542]  [💰]                         │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│  [ Vida Extra        ]  200 monedas  [ COMPRAR ]           │
│  [ Llave Maestra     ]  500 monedas  [ COMPRAR ]           │
│  [ Escudo Inicial    ]  300 monedas  [ COMPRAR ]           │
│  [ Velocidad +1      ]  400 monedas  [ COMPRAR ]           │
│  [ Pluma/Planeo      ]  600 monedas  [ COMPRAR ]           │
│                                                             │
│  [ CAPAS MÁGICAS     ]                                      │
│  [ Capa Roja (fuego) ]  Desbloqueada  [ EQUIPAR ]          │
│  [ Capa Azul (pluma) ]  800 monedas  [ COMPRAR ]           │
│  [ Capa Verde (velocidad)] 1000 mon [ COMPRAR ]            │
│                                                             │
│  [ VOLVER ]                                                 │
└─────────────────────────────────────────────────────────────┘
```

### 1.5 Options (Opciones)
```
┌─────────────────────────────────────────────────────────────┐
│                      OPCIONES / AJUSTES                     │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│  AUDIO                                                      │
│  ─────────────────────                                      │
│  Música:      [████████████░░░░]  70%   [🔊]                │
│  SFX:         [████████████████████]  100%  [🔊]            │
│  Voces:       [████████░░░░░░░░░░]  50%   [🔊]                │
│                                                             │
│  VIDEO                                                      │
│  ─────────────────────                                      │
│  Resolución:  [ 1920x1080 ▼ ]                               │
│  Pantalla:    [ Pantalla completa ▼ ]                       │
│  V-Sync:      [✓]                                           │
│  Escala UI:   [████████████░░░░]  100%                       │
│                                                             │
│  CONTROLES                                                  │
│  ─────────────────────                                      │
│  Saltar:      [ Espacio   ]  [ CAMBIAR ]                    │
│  Atacar:      [ Z         ]  [ CAMBIAR ]                    │
│  Interactuar: [ E         ]  [ CAMBIAR ]                    │
│  [ RESTABLECER POR DEFECTO ]                                │
│                                                             │
│  [ VOLVER ]  [ APLICAR CAMBIOS ]                            │
└─────────────────────────────────────────────────────────────┘
```

### 1.6 Extras (Extras / Galería)
```
┌─────────────────────────────────────────────────────────────┐
│                      EXTRAS                                 │
├─────────────────────────────────────────────────────────────┤
│  [ Galería de Arte ]  [ Música ]  [ Modelos 3D ]  [ Vídeos ]│
│                                                             │
│  Concept art desbloqueado:                                  │
│  [ img1 ]  [ img2 ]  [ img3 ]  [ img4 ]  [ img5 ]          │
│                                                             │
│  Banda sonora desbloqueada:                                 │
│  [ Track 1 - Pradera ]  [ PLAY ]                            │
│  [ Track 2 - Cueva ]     [ PLAY ]                           │
│                                                             │
│  [ VOLVER ]                                                 │
└─────────────────────────────────────────────────────────────┘
```

### 1.7 Credits (Créditos)
```
┌─────────────────────────────────────────────────────────────┐
│                      CRÉDITOS                               │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│  PIXEL RIFT                                                 │
│  Un juego de plataformas 2D original                        │
│                                                             │
│  Desarrollador: [Tu Nombre]                                 │
│  Diseñador:     [Tu Nombre]                                 │
│  Música:        Kevin MacLeod (incompetech.com)             │
│  Assets:        Kenney.nl (CC0)                             │
│                                                             │
│  Gracias por jugar                                          │
│                                                             │
│  [ VOLVER ]                                                 │
└─────────────────────────────────────────────────────────────┘
```

---

## 2. HUD COMPLETO (Juego en curso)

### 2.1 Layout de pantalla (1920x1080)

```
┌─────────────────────────────────────────────────────────────┐
│  [♥♥♥]   [💰 999]   [⏱ 02:34:56]   [★ 12,500]               │
│  Vidas   Monedas     Tiempo        Puntos                   │
│                                                              │
│  [🔥]  [⚡]  [🛡]  [🎯]                                         │
│  Power-ups activos (iconos con temporizador)                │
│                                                              │
│                                                              │
│                    [ 🗺 MINIMAPA ]                           │
                    (esquina inferior izquierda, 200x200)     │
                                                              │
│                                                              │
│  [████████████████████]  JEFE: NEXO                          │
│  Barra de jefe (solo durante combate, centro-top)           │
│                                                              │
│                                                              │
│  [Coleccionables: 3/5]  [Progreso: 45%]                      │
│  (esquina inferior derecha)                                 │
└─────────────────────────────────────────────────────────────┘
```

### 2.2 Elementos HUD y posiciones

| Elemento | Posición | Tamaño | Descripción |
|----------|----------|--------|-------------|
| Vidas | Top-left (20, 20) | 32x32 ×3 | Kenney hud_heart full/empty/half |
| Monedas | Top-left (120, 20) | 32x32 | Kenney hud_coin + número |
| Tiempo | Top-center | 200x40 | Formato MM:SS:mm |
| Puntos | Top-right | 200x40 | Kenney hud_character_0-9 |
| Power-up activo | Top-center-bajo | 48x48 ×4 | Iconos Kenney con countdown |
| Minimapa | Bottom-left | 200x200 | Tiles reducidos + icono jugador |
| Barra jefe | Top-center (cuando aplica) | 600x30 | Rojo + nombre + retrato |
| Coleccionables | Bottom-right | 300x60 | X de Y encontrados |
| Progreso mundo | Bottom-right | 300x30 | Barra + porcentaje |

### 2.3 Minimapa
- **Capas:** Tiles del nivel actual reducidos 10x
- **Iconos:** Jugador (punto blanco), salida (bandera Kenney), secretos (estrella), jefe (calavera)
- **Zoom:** Rueda del mouse o pinch en táctil
- **Transparencia:** 80% opaco, fondo negro semitransparente

---

## 3. PANTALLA DE PAUSA

```
┌─────────────────────────────────────────────────────────────┐
│                    ⏸ PAUSA                                  │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│  Juego congelado, fondo oscurecido 70%                      │
│                                                             │
│  [ CONTINUAR      ]                                         │
│  [ AJUSTES        ]                                         │
│  [ MAPA MUNDIAL   ]                                         │
│  [ SALIR AL MENÚ  ]                                         │
│                                                             │
│  Tiempo de pausa: 00:02:15                                  │
│                                                             │
│  [ CONTROLES TÁCTILES ] (solo móvil)                        │
└─────────────────────────────────────────────────────────────┘
```

**Comportamiento:**
- Tecla `Esc` o botón pausa abre/cierra
- Música se atenúa 50%, SFX se pausan
- Tiempo del juego se detiene (fixed-timestep paused)
- Selección ciclica con teclado o gamepad

---

## 4. GAME OVER

```
┌─────────────────────────────────────────────────────────────┐
│                    ⚰ GAME OVER                              │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│           ¡Has perdido todas tus vidas!                     │
│                                                             │
│  ┌─────────────────────────────────────────────────────┐   │
│  │  ESTADÍSTICAS DE LA PARTIDA                         │   │
│  │                                                     │   │
│  │  Nivel alcanzado:     Mundo 5, Nivel 3              │   │
│  │  Monedas recogidas:   240                           │   │
│  │  Enemigos derrotados: 12                            │   │
│  │  Tiempo jugado:       00:18:45                      │   │
│  │  Secretos encontrados: 2 / 5                        │   │
│  └─────────────────────────────────────────────────────┘   │
│                                                             │
│  [ CONTINUAR (usar vida extra) ]    [ cuesta 100 monedas ]  │
│  [ REINTENTAR NIVEL                              ]           │
│  [ SALIR AL MENÚ PRINCIPAL                    ]           │
│                                                             │
└─────────────────────────────────────────────────────────────┘
```

---

## 5. SISTEMA DE DIÁLOGOS

### 5.1 Formato de datos (RON)

```ron
// assets/data/dialogues/intro_world1.ron
Dialogue {
    id: "intro_world1",
    speaker: "Anciano del Bosque",
    portrait: "portraits/elder_beige.png",
    background_dim: 0.6,
    choices: [
        DialogueChoice {
            text: "¿Quién eres?",
            next: "elder_answer_1",
        },
        DialogueChoice {
            text: "Necesito pasar al nivel 2.",
            next: "elder_answer_2",
        },
    ],
    lines: [
        DialogueLine {
            speaker: "Anciano del Bosque",
            text: "Bienvenido, viajero. El mundo de Aether se rompió...",
            duration: 4.0,
        },
        DialogueLine {
            speaker: "Rift",
            text: "¿Y yo qué tengo que ver con esto?",
            duration: 3.0,
        },
    ],
}
```

### 5.2 Layout del diálogo

```
┌─────────────────────────────────────────────────────────────┐
│  [Retrato: Anciano]     Anciano del Bosque                  │
│                                                             │
│  "Bienvenido, viajero. El mundo de Aether se rompió en     │
│   doce fragmentos. Tú eres Rift, el elegido para..."        │
│                                                             │
│  ⬜ Continuar                                                │
│                                                             │
│  [Opción 1] ¿Quién eres?                                    │
│  [Opción 2] Necesito pasar al nivel 2.                      │
└─────────────────────────────────────────────────────────────┘
```

**Comportamiento:**
- Texto aparece letra por letra (typewriter effect)
- `Espacio` o clic avanza línea o salta escritura
- Las elecciones aparecen solo cuando hay `choices` definidas
- Retrato cambia según hablante (diferentes expresiones: idle, hit, happy, sad)
- Fondo oscurecido 60%
- Puede pausar el juego o no (configurable por diálogo)

---

## 6. CONFIGURACIÓN Y ACCESIBILIDAD

### 6.1 Opciones de audio

| Opción | Rango | Default | Efecto |
|--------|-------|---------|--------|
| Volumen Música | 0-100% | 70% | Banda sonora |
| Volumen SFX | 0-100% | 100% | Efectos de sonido |
| Volumen Voces | 0-100% | 50% | Diálogos, grunts |

### 6.2 Opciones de video

| Opción | Valores | Default |
|--------|---------|---------|
| Resolución | 1280x720, 1920x1080, 2560x1440 | 1920x1080 |
| Pantalla | Ventana, Pantalla completa, Bordless | Pantalla completa |
| V-Sync | On/Off | On |
| Escala UI | 75%, 100%, 125%, 150% | 100% |

### 6.3 Opciones de accesibilidad

| Opción | Valores | Default | Impacto |
|--------|---------|---------|---------|
| Tamaño de texto | Pequeño, Normal, Grande, Extra Grande | Normal | HUD, menús, diálogos |
| Daltonismo | Ninguno, Protanopia, Deuteranopia, Tritanopia | Ninguno | Recoloreado UI y elementos clave |
| Reducción de flashes | On/Off | Off | Desactiva destellos blancos, reduce screen shake |
| Velocidad de juego | 0.5x, 0.75x, 1.0x, 1.25x, 1.5x | 1.0x | Todo el juego se ralentiza/acelera |
| Modo un solo botón | On/Off | Off | Saltar y atacar con mismo botón (táctil) |

### 6.4 Idiomas

| Código | Idioma | Fuente |
|--------|--------|--------|
| es | Español | Kenney HUD + acentos |
| en | Inglés | Kenney HUD |
| ja | Japonés | Fuente japonesa pixel art |
| ko | Coreano | Fuente coreana pixel art |
| zh-CN | Chino simplificado | Fuente CJK pixel art |

**Aplicación:** Los strings se cargan desde archivos `.ron` por idioma. El sistema detecta el idioma del sistema por defecto, pero el usuario puede cambiarlo en Opciones.

---

## 7. CONTROLES TÁCTILES (MÓVIL)

### 7.1 Layout de pantalla (táctil)

```
┌─────────────────────────────────────────────────────────────┐
│  [⏸]                                                    [🗺]  │
│  Pausa                                                Mapa   │
│                                                              │
│                                                              │
│                                                              │
│                                                              │
│                                                              │
│  [🅰 Saltar]          [🅱 Atacar]          [💥 Power-up]      │
│                                                              │
│                                                              │
│                                                              │
│           [ D-pad virtual (izquierda) ]                      │
│                                                              │
│           [ 🏃 Correr (doble toque) ]                        │
└─────────────────────────────────────────────────────────────┐
```

### 7.2 Elementos táctiles

| Elemento | Posición | Tamaño | Descripción |
|----------|----------|--------|-------------|
| D-pad virtual | Bottom-left | 160x160 | 4 direcciones + diagonal |
| Botón Saltar | Bottom-right | 80x80 | Kenney button_round |
| Botón Atacar | Bottom-right (alto) | 80x80 | Kenney button_round |
| Botón Power-up | Bottom-right (arriba) | 80x80 | Icono del poder activo |
| Pausa | Top-left | 60x60 | Kenney button_square |
| Mapa | Top-right | 60x60 | Kenney button_square |
| Correr | Bottom-center | 120x60 | Doble toque en D-pad o botón dedicado |

**Gestos:**
- Doble toque en lado derecho = doble salto (si disponible)
- Deslizar hacia abajo en D-pad = agacharse/slide
- Tocar y mantener en D-pad = correr continuo

**Retroalimentación:** Vibración leve en dispositivos que lo soporten, SFX `sfx_select` al tocar botones.

---

## 8. WORLD MAP NAVEGABLE

### 8.1 Diseño visual

```
┌─────────────────────────────────────────────────────────────┐
│                    MAPA MUNDIAL - AETHER                    │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│                    [🏰 NEXO - MUNDO 12]                     │
│                              ▲                              │
│                          [camino]                           │
│                              ▲                              │
│                    [🐍 MUNDO 8]  [🌋 MUNDO 9]                │
│                              ▲                              │
│                          [camino]                           │
│                              ▲                              │
│                    [🏰 MUNDO 6]  [🏝 MUNDO 5]                │
│                              ▲                              │
│                          [camino]                           │
│                              ▲                              │
│                    [❄ MUNDO 3]  [🏜 MUNDO 4]                │
│                              ▲                              │
│                          [camino]                           │
│                              ▲                              │
│                    [🕷 MUNDO 2]  [🍄 MUNDO 1 ← INICIO]       │
│                                                             │
│  [🔓 Mundo 1 desbloqueado]  [🔒 Mundo 2 bloqueado]           │
│                                                             │
│  [ VOLVER AL MENÚ ]                                         │
└─────────────────────────────────────────────────────────────┘
```

### 8.2 Elementos del mapa

| Elemento | Icono Kenney | Descripción |
|----------|--------------|-------------|
| Nodo de nivel | `flag_*` (color por mundo) | Nivel seleccionable |
| Nodo completado | `flag_*` + estrella dorada | Nivel terminado |
| Nodo secreto | `star` | Nivel secreto desbloqueable |
| Jefe | `hud_heart` rojo grande + retrato | Jefe del mundo |
| Llave maestra | `key_*` | Requerido para desbloquear camino |
| Camino bloqueado | `lock_*` | Requiere llave o completar nivel anterior |
| Camino libre | `bridge` | Conecta nodos |
| Jugador | Personaje Kenney (idle) | Posición actual en el mapa |

### 8.3 Flujo de navegación

1. El jugador aparece en el nodo de inicio (Mundo 1)
2. Al moverse a un nodo conectado, se muestra preview del nivel (nombre, dificultad, estrellas)
3. Al entrar, carga el nivel correspondiente
4. Al completar un nivel, se desbloquea el siguiente nodo(s)
5. Los jefes están en nodos especiales al final de cada mundo (cada 10 niveles)
6. Los nodos secretos requieren encontrar llaves o completar condiciones especiales

### 8.4 Transiciones
- Movimiento entre nodos: animación de desplazamiento suave (0.5s)
- Entrada a nivel: fade out + carga + fade in
- Desbloqueo: partículas + sonido `sfx_magic` + destello

---

## 9. SISTEMA DE TEMAS POR MUNDO

Cada mundo tiene su propia paleta de colores para UI:

| Mundo | Tema | Color primario | Color secundario |
|-------|------|----------------|------------------|
| 1 Pradera | Verde bosque | #4CAF50 | #8BC34A |
| 2 Cueva | Cristal | #00BCD4 | #00ACC1 |
| 3 Nieve | Blanco/azul | #E1F5FE | #B3E5FC |
| 4 Desierto | Arena | #FFEB3B | #FFC107 |
| 5 Playa | Turquesa | #00E676 | #69F0AE |
| 6 Castillo | Piedra | #78909C | #90A4AE |
| 7 Cielo | Violeta | #9C27B0 | #BA68C8 |
| 8 Selva | Verde oscuro | #2E7D32 | #43A047 |
| 9 Volcán | Rojo/naranja | #D32F2F | #FF5722 |
| 10 Ciudad Neón | Cian/negro | #00BFA5 | #26A69A |
| 11 Espacio | Azul oscuro | #3F51B5 | #5C6BC0 |
| 12 Núcleo | Púrpura/negro | #673AB7 | #7986CB |

La UI se tiñe dinámicamente según el mundo actual usando los colores base de Kenney UI Pack (Blue, Green, Red, Yellow, Grey) como base para hacer palette-swap.

---

## 10. FLUJO DE NAVEGACIÓN (ESTADOS)

```
MainMenu
    │
    ├─► Profile ──┐
    ├─► Stats ────┤
    ├─► Store ────┤
    ├─► Options ──┤
    ├─► Extras ───┤
    ├─► Credits ──┤
    ├─► WorldMap ─┤
    │               │
    │               ├─► Nivel ──► Playing ──► Pausa ──┐
    │               │           │          │          │
    │               │           │          └─► GameOver┘
    │               │           │
    │               │           └─► Victoria ──► WorldMap
    │               │
    │               └─► Jefe ──► BossBattle ──► WorldMap
    │
    └─► Salir
```

---

## 11. NOTAS DE IMPLEMENTACIÓN (para el equipo de código)

- **Motor:** macroquad para render, legion para ECS
- **Assets UI:** Cargar PNG de Kenney UI Pack como texturas, usar 9-slice para botones que se estiran
- **Fuente:** Cargar caracteres 0-9, % de Kenney HUD como atlas de bitmap font
- **Colores:** Los colores de Kenney UI Pack se aplican como tint en el shader
- **Resolución:** Renderizar a canvas interno 1920x1080, escalar con letterbox a la ventana real
- **Entrada:** Abstraer teclado, gamepad y táctil bajo una misma interfaz `InputAction`

---

**Fin del documento UI/UX**

Próximo paso: pasar este diseño a código en `pixel_rift_ui/src/` con pantallas concretas en macroquad.
