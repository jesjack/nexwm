# Qué probar (y cómo informar)

Lista para validar NexWM en una PC. Anota en cada punto ✅, ❌ o un comentario. Si algo falla,
lo más útil es el registro: ejecuta con `RUST_LOG=nexwm=debug,info nexwm 2> nexwm.log` y adjunta
`nexwm.log`.

## A. Modo anidado (dentro de tu escritorio actual o de WSL2)

`cargo run --release -p nexwm`

1. Se abre una ventana con el fondo NexFluid, la barra abajo y una terminal.
2. Escribir en la terminal funciona.
3. Mover la ventana desde la barra de título; redimensionar desde bordes y esquinas (el cursor cambia).
4. Doble clic en la barra de título maximiza y restaura.
5. Botones: minimizar (–), maximizar (□), cerrar (✕); el cierre se anima.
6. Abrir varias terminales (`foot &`): aparecen en cascada con animación; el borde de acento sigue al foco.
7. Barra: clic en una tarea la activa; clic en la activa la minimiza; el indicador se desliza.
8. Lanzador: gota de la barra, Super sola o Ctrl+Alt+Espacio; escribir filtra; Enter abre; Esc cierra.
9. Acople arrastrando a bordes y esquinas (vista previa) y con Super/Ctrl+Alt + flechas.
10. Menú de diseños: dejar el puntero sobre □ y elegir una celda.
11. Fluidez al arrastrar ventanas (¿60 fps?) y CPU en reposo (≈ 0 % en `top`).

## B. Sesión real

`tools/instalar.sh`, cerrar sesión y elegir **NexWM** (o `nexwm` desde una TTY).

**Salida de emergencia: Ctrl+Alt+Retroceso.** Ctrl+Alt+F2 cambia de terminal virtual.

1. ¿Arranca? Si no, el mensaje de error dice en qué paso (sesión, GPU, DRM, EGL, monitor).
2. Resolución y frecuencia correctas del monitor.
3. El cursor NexFluid se mueve suave; no deja rastros.
4. Teclado (distribución `teclado` de `config.toml`, por defecto `latam`) y ratón/touchpad.
5. Todo lo de la sección A.
6. Cambiar a otra VT y volver: la pantalla se repinta bien.
7. Apps con GPU: Firefox (`MOZ_ENABLE_WAYLAND=1 firefox`), apps GTK4, un vídeo.
8. Apps X11 por Xwayland (p. ej. `xterm`, `xeyes`, Steam): abren con marco, sus menús salen en su sitio.
9. Consumo en reposo con `top` desde otra VT o por SSH.

## Pendientes conocidos

- Un solo monitor (el primero conectado); sin hotplug ni escalado HiDPI.
- Las apps GTK con barra propia (CSD) no llevan el marco NexFluid.
- Animación de cambio de tamaño al acoplar/maximizar.
