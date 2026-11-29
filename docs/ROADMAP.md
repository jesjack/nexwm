# Hoja de ruta

Cada fase deja algo usable. El orden prioriza que sea **usable a diario** antes que vistoso.

## Fase 0 — Esqueleto ✅
- [x] Workspace Cargo, perfil release optimizado.
- [x] `nexfluid-tokens`: 6 temas, 5 formas, 8 presets de movimiento, 4 direcciones, densidades.
- [x] Generador desde npm + prueba de contraste WCAG + resorte analítico con pruebas.
- [x] Compositor smallvil (backend winit, anidado) con fondo del tema.
- [x] CI en GitHub Actions.

## Fase 1 — Compositor real
- [ ] Backend **udev/DRM/KMS + libinput + libseat** para arrancar desde una TTY (sesión propia).
- [ ] Multi-monitor, escalado fraccional, hotplug.
- [ ] Configuración en `~/.config/nexwm/config.toml`: tema, dirección, densidad, atajos, programas al inicio.
- [ ] Atajos de teclado (lanzar terminal, cerrar, cambiar de foco, mover a escritorio).
- [ ] Escritorios virtuales.
- [ ] Xwayland (apps X11).

## Fase 2 — Identidad NexFluid
- [ ] Decoraciones de servidor (xdg-decoration) con forma `membrane`: squircle por shader, borde
      `edge`/`edge_active` del tema, sombra teñida con `depth`.
- [ ] Esquinas redondeadas de las ventanas cliente (recorte por shader).
- [ ] Animaciones con resortes NexFluid: abrir (`content`/calm), mover y redimensionar (`surface`/viscous),
      foco (`indicator`/magnetic). Respetar «movimiento reducido».
- [ ] Separación entre ventanas `gap` de la dirección.
- [ ] Modo de mosaico (tiling) opcional además de flotante.

## Fase 3 — Shell
- [ ] Protocolos `wlr-layer-shell`, `ext-session-lock`, `wlr-screencopy`, `xdg-activation`,
      `foreign-toplevel` para que funcionen barras, bloqueadores y capturas existentes.
- [ ] Barra y lanzador propios con NexFluid. Opción a evaluar: cliente layer-shell en Rust
      (mismo crate de tokens) para mantener el consumo mínimo.
- [ ] Exportar el tema a GTK4/libadwaita y Qt para que las apps combinen.

## Fase 4 — Distribución
- [ ] Archivo de sesión `nexwm.desktop` para GDM/SDDM/greetd.
- [ ] Paquetes: AUR, `.deb`, `.rpm`, Nix.

## Presupuestos de rendimiento (a medir desde la fase 1)
| Métrica | Objetivo |
|---|---|
| CPU en reposo | ~0 % (ningún fotograma sin daño) |
| RAM del compositor | < 60 MB con 10 ventanas |
| Latencia de entrada → fotograma | ≤ 1 fotograma |
| Fotogramas perdidos durante animación | 0 a 60 Hz en iGPU |
