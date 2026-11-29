# Arquitectura

## Por qué un compositor Wayland y no un WM de X11
En Wayland el gestor de ventanas *es* el servidor gráfico: compone, recibe la entrada
y decide dónde va cada ventana. Eso permite animar y decorar con la GPU sin
compositor aparte (picom) y sin copias extra. X11 está en mantenimiento; GNOME y KDE ya
priorizan Wayland. Las apps X11 seguirán funcionando con Xwayland (fase 1).

## Por qué Smithay
Biblioteca Rust para compositores (la usan COSMIC de System76 y niri). Da los protocolos,
backends (DRM/KMS, libinput, winit para desarrollo) y renderizadores (GLES2, pixman) con
damage tracking incluido. Alternativa descartada: wlroots en C, con gestión de memoria manual
y más superficie para errores.

## Cómo entra NexFluid
NexFluid es web (CSS + React). Un compositor no puede usar el DOM, así que se toma el
**lenguaje**, no los componentes:

| NexFluid | NexWM |
|---|---|
| `THEMES` (`--nx-*`) | `nexfluid_tokens::Theme` → color de fondo, bordes, sombras |
| `SHAPES` (squircle, `smoothing`) | shader de esquinas para decoraciones y recorte de ventanas |
| `MOTION_PRESETS` + `stepSpring` | `Spring::step`, mismo resultado numérico que el JS |
| `DIRECTIONS` (`edge`, `glow`, `gap`…) | grosor de borde, brillo de foco, separación de ventanas |
| `DENSITY` | altura de la barra de título |

## Renderizado según el equipo
```
¿EGL + GLES2 disponible? ── sí ──► GlesRenderer: shaders de squircle, sombra, resortes completos
        │
        no
        ▼
PixmanRenderer (CPU): rectángulos y esquinas simples, sin sombra difusa
```
La elección se hace al arrancar y se puede forzar con `NEXWM_RENDERER=gles|pixman`.

## Bucle de fotogramas (objetivo)
```
evento (entrada / commit de cliente / resorte activo)
  → actualizar estado → marcar daño
  → si hay daño: renderizar solo esa región, enviar frame callbacks
  → si hay resortes sin asentar: programar el siguiente vblank
  → si no: dormir en calloop hasta el próximo evento
```
