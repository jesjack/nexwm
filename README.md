# NexWM

Gestor de ventanas (compositor **Wayland**) para Linux con el lenguaje de diseño
[NexFluidUI](https://github.com/gibran564/nexfluid): temas *Editorial*, *Pulse*,
*Monochrome Ink* y *Chromatic Fluid*, membranas con esquinas squircle y movimiento
por resortes físicos, no por curvas de tiempo.
Ventanas flotantes normales y barra propia NexFluid. Pensado para ir fluido en equipos modestos.

> Estado: **temprano**. Corre anidado (dentro de otra sesión o en Termux:X11), con
> decoraciones NexFluid: barra con esquinas superelípticas, borde de acento con el foco,
> sombra teñida, título en Geist y botones cerrar/maximizar; animaciones con resortes
> NexFluid y acople en mitades, cuartos y tercios (arrastrando a los bordes o con
> Super/Ctrl+Alt + flechas). Lo pendiente está en
> [docs/ROADMAP.md](docs/ROADMAP.md).

## Principio: la optimización es un requisito

Un WM corre siempre, así que cada milisegundo cuenta:

- **Rust nativo + [Smithay](https://github.com/Smithay/smithay)**, sin runtime JS ni GC.
- **Damage tracking**: solo se repinta lo que cambió. Si no cambia nada, no se renderiza
  ningún fotograma y la CPU/GPU queda en reposo.
- **Animación dirigida por eventos**: se piden fotogramas solo mientras un resorte no se ha
  asentado. El resorte es analítico ([`spring.rs`](crates/nexfluid-tokens/src/spring.rs)),
  así que un fotograma perdido no cambia la trayectoria.
- **Tokens en tiempo de compilación**: los colores, formas y presets son `const`, no se parsea
  JSON/CSS al arrancar.
- **Decoraciones del lado del servidor dibujadas con shaders** (GLES2), no con texturas
  rasterizadas por CPU.
- **Equipos modestos**: piso OpenGL ES 2.0 y respaldo por CPU (pixman) si no hay GPU usable.
- Release con `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`.

## Estructura

```
crates/nexfluid-tokens   tokens NexFluid como constantes Rust + resorte analítico (sin dependencias)
crates/nexwm             el compositor (basado en smallvil de Smithay 0.7)
tools/gen-tokens.mjs     genera generated.rs desde los paquetes npm @nexfluid/foundation y @nexfluid/core
docs/                    arquitectura y hoja de ruta
```

Los tokens **no se copian a mano**: `tools/gen-tokens.mjs` los lee de npm. Para actualizar
NexFluid, sube la versión en `tools/package.json` y ejecuta:

```sh
cd tools && npm ci && npm run tokens
```

El CI falla si `generated.rs` no coincide con lo que generan los paquetes.

## Compilar y probar

Dependencias (Debian/Ubuntu):

```sh
sudo apt install build-essential pkg-config libwayland-dev libxkbcommon-dev \
  libegl1-mesa-dev libgles2-mesa-dev libudev-dev libinput-dev libgbm-dev \
  libseat-dev libdrm-dev foot xwayland
```

Fedora: `wayland-devel libxkbcommon-devel mesa-libEGL-devel mesa-libgbm-devel systemd-devel libinput-devel libseat-devel libdrm-devel foot xorg-x11-server-Xwayland`.
Arch: `wayland libxkbcommon mesa libinput seatd libdrm foot xorg-xwayland`.

Xwayland (opcional, para apps solo X11) necesita también `xkbcomp` (paquete `x11-xkb-utils` en Debian).

### Dentro de tu escritorio actual (anidado)

```sh
cargo run --release -p nexwm                 # se abre en una ventana de tu sesión (X11 o Wayland)
cargo run --release -p nexwm -- -c alacritty # con otro programa inicial
```

### Como sesión propia

```sh
tools/instalar.sh     # compila e instala nexwm y su archivo de sesión
```

Después, en la pantalla de inicio de sesión elige **NexWM** (o ejecuta `nexwm` desde una TTY).
Necesita `systemd-logind` o `seatd`. **Ctrl+Alt+Retroceso** cierra NexWM; Ctrl+Alt+F1…F12 cambia
de terminal virtual. Alcance actual: una GPU y el primer monitor conectado.

El backend se elige solo (anidado si hay `WAYLAND_DISPLAY`/`DISPLAY`, sesión real si no); se puede
forzar con `--anidado` o `--tty`.

### En un teléfono Android (sin PC)

Con [Termux](https://termux.dev), la app [Termux:X11](https://github.com/termux/termux-x11/releases) y
`pkg install proot-distro termux-x11-nightly && proot-distro install debian`:

```sh
tools/android/probar.sh preparar   # una vez: Rust y librerías dentro de Debian
tools/android/probar.sh            # compila y abre NexWM en Termux:X11
```

Renderiza por CPU (llvmpipe), así que sirve también como prueba de equipo sin GPU.

## Configuración

`~/.config/nexwm/config.toml` (se crea al primer arranque; ejemplo en
[`config.example.toml`](config.example.toml)): tema, dirección de diseño, movimiento
reducido, terminal y programas al iniciar. Se lee una vez al iniciar sesión.

## Uso

| Acción | Cómo |
|---|---|
| Lanzador de apps | Gota de la barra, Super sola o Ctrl+Alt+Espacio |
| Acoplar | Arrastrar a bordes/esquinas, Super/Ctrl+Alt + flechas, o el menú del botón maximizar |
| Maximizar / restaurar | Botón, doble clic en la barra de título o Super/Ctrl+Alt + ↑/↓ |
| Minimizar / activar | Botón «–» o clic en la tarea de la barra |

## Licencia

MIT. `crates/nexwm` parte de *smallvil* (Smithay, MIT). La fuente Geist
(`crates/nexwm/assets/fonts`) es de The Geist Project Authors, bajo SIL OFL 1.1.
