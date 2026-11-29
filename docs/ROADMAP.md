# Hoja de ruta

Ventanas **flotantes** (como Windows/GNOME), sin tiling. Cada fase deja algo usable. El orden prioriza que sea **usable a diario** antes que vistoso.

## Fase 0 — Esqueleto ✅
- [x] Workspace Cargo, perfil release optimizado.
- [x] `nexfluid-tokens`: 6 temas, 5 formas, 8 presets de movimiento, 4 direcciones, densidades.
- [x] Generador desde npm + prueba de contraste WCAG + resorte analítico con pruebas.
- [x] Compositor smallvil (backend winit, anidado) con fondo del tema.
- [x] CI en GitHub Actions.
- [x] Render a demanda (0 % CPU en reposo) y prueba en Android con Termux:X11.

## Fase 1 — Compositor real
- [x] Backend **udev/DRM/KMS + libinput + libseat** para arrancar desde una TTY (sesión propia):
      GLES sobre GBM, linux-dmabuf, cursor NexFluid en plano de cursor, VT y salida de emergencia.
      **Escrito y compilado en CI; pendiente de probar en hardware real.**
- [ ] Multi-monitor, escalado fraccional, hotplug (hoy: primer monitor conectado).
- [x] Configuración en `~/.config/nexwm/config.toml`: tema, dirección, movimiento, terminal, programas al inicio.
- [ ] Atajos configurables y recarga sin reiniciar.
- [ ] Atajos de teclado (lanzar terminal, cerrar, cambiar de foco, mover a escritorio).
- [ ] Escritorios virtuales.
- [x] Xwayland (apps X11): ventanas X11 con marco NexFluid, barra, acople; menús override-redirect;
      arranque opcional (`xwayland` en config.toml).

## Fase 2 — Barra NexFluid propia
- [x] Integrada en el compositor (sin IPC, mismo render y resortes; decisión de optimización).
- [x] Ventanas en orden de apertura con indicador líquido (resorte magnetic) en la activa; clic activa
      o minimiza; botón minimizar en el marco; maximizar y acoplar respetan la barra.
- [x] Reloj local que despierta al compositor una vez por minuto.
- [ ] Escritorios, bandeja (StatusNotifierItem), volumen, red y batería.

## Fase 3 — Identidad NexFluid
- [x] Decoraciones de servidor (xdg-decoration) con forma `membrane`: squircle por shader, borde
      `edge`/`edge_active` del tema, sombra teñida con `depth`, título en Geist, botones cerrar/maximizar
      con hover, mover/redimensionar/maximizar desde el marco.
- [x] Cursor según la zona (modo anidado; en sesión real falta dibujarlo) y doble clic en la barra para maximizar.
- [ ] Decoración para apps con CSD (GTK) que no aceptan las de servidor.
- [x] Esquinas redondeadas de las ventanas cliente (recorte por shader de textura, conservando la región opaca salvo las esquinas).
- [x] Animaciones con resortes NexFluid: abrir (`content`/calm: escala 92→100 % y opacidad),
      foco (`indicator`/magnetic: borde, barra, sombra), hover de botones (`control`/elastic).
      `NEXWM_SIN_MOVIMIENTO=1` las vuelve inmediatas. Solo hay fotogramas mientras un resorte se mueve.
- [x] Animar cerrar: se conserva la textura del cliente (referencia, sin copia) y la ventana se encoge
      y desvanece con el resorte flow.
- [x] Acoples y maximizar se deslizan con `surface`/viscous (falta animar el cambio de tamaño).
- [x] **Acoplar ventanas** con animación de resorte `surface` (viscous):
  - [x] Maximizar, mitades, cuartos, tercios y 2/3, con el `gap` de la dirección entre ventanas.
  - [x] Arrastrar a un borde o esquina con vista previa «membrana» animada; al arrastrar una
        ventana acoplada recupera su tamaño bajo el puntero.
  - [x] Super + flechas (también Ctrl + Alt + flechas): ← ½ → ⅓ → ⅔, ↑/↓ cuartos y maximizar,
        flecha contraria restaura.
  - [x] Menú de diseños al pasar sobre el botón maximizar (Snap Layouts de Windows 11).
  - [ ] Redimensionar el borde compartido entre dos ventanas acopladas las ajusta a ambas.
  - [ ] Zonas configurables en `config.toml`.

## Fase 4 — Shell
- [ ] Protocolos `wlr-layer-shell`, `ext-session-lock`, `wlr-screencopy`, `xdg-activation`,
      `foreign-toplevel` para que funcionen barras, bloqueadores y capturas existentes.
- [x] Lanzador de apps NexFluid integrado: `.desktop` XDG (Name[es], Terminal=true), búsqueda sin
      tildes, indicador líquido, se abre con la gota, Super o Ctrl+Alt+Espacio.
- [ ] Exportar el tema a GTK4/libadwaita y Qt para que las apps combinen.

## Fase 5 — Distribución
- [x] Archivo de sesión `nexwm.desktop` para GDM/SDDM/greetd y `tools/instalar.sh`.
- [ ] Paquetes: AUR, `.deb`, `.rpm`, Nix.

## Hardware objetivo
Debe ir fluido **sin hardware gamer**. Equipos de prueba: la PC de jesjack, la de Chris y,
para compilar, un teléfono (Termux).

- Piso de GPU: **OpenGL ES 2.0** (cualquier iGPU Intel/AMD de ~2012 en adelante). Sin Vulkan obligatorio.
- Sin GPU usable (VM, driver roto): renderizador **pixman** por CPU, con efectos reducidos automáticamente.
- Efectos con coste (sombra difusa, desenfoque) escalables y desactivables; «movimiento reducido» respetado.
- [ ] Builds verificados en CI para Ubuntu/Debian, Fedora y Arch (hoy solo Ubuntu).

## Presupuestos de rendimiento (a medir desde la fase 1)
| Métrica | Objetivo |
|---|---|
| CPU en reposo | ~0 % (ningún fotograma sin daño) |
| RAM del compositor | < 60 MB con 10 ventanas |
| Latencia de entrada → fotograma | ≤ 1 fotograma |
| Fotogramas perdidos durante animación | 0 a 60 Hz en iGPU básica |
| Con pixman (sin GPU) | usable a 1080p, animaciones simplificadas |
