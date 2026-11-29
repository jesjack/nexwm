#!/data/data/com.termux/files/usr/bin/bash
# Prueba NexWM en un teléfono Android: Termux:X11 + Debian en proot-distro.
# Render por CPU (llvmpipe): sirve también como prueba de «equipo sin GPU».
#   ./probar.sh preparar   instala dependencias dentro de Debian (una vez)
#   ./probar.sh            compila y abre NexWM en Termux:X11
set -euo pipefail
REPO="$(cd "$(dirname "$0")/../.." && pwd)"
DISTRO=debian

# PATH sin /data/data/com.termux/...: si no, se cuela el cargo de Termux (target Android).
DPATH=/root/.cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin
# Zona horaria del teléfono para el reloj de la barra.
TZ_ANDROID="$(getprop persist.sys.timezone 2>/dev/null)"
dentro() { proot-distro login "$DISTRO" --shared-tmp --bind "$REPO:/nexwm" -- env PATH="$DPATH" TZ="${TZ_ANDROID:-UTC}" DISPLAY=:0 LANG=C.UTF-8 NEXWM_PANTALLA_COMPLETA=1 RUST_LOG="${RUST_LOG:-info}" bash -c "$1"; }

if [[ "${1:-}" == "preparar" ]]; then
  dentro 'set -e
    apt-get update
    DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
      ca-certificates curl build-essential pkg-config \
      libwayland-dev libxkbcommon-dev libxkbcommon-x11-0 libegl-dev libgles-dev libegl1 libgles2 \
      libgl1-mesa-dri libx11-xcb1 libxcursor1 libxi6 libxrandr2 \
      foot fonts-dejavu-core xdotool tzdata xwayland x11-xkb-utils xterm
    [ -x /root/.cargo/bin/cargo ] || curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal'
  exit 0
fi

# Servidor X de Termux:X11 (la app debe estar instalada).
if ! pgrep -f "termux-x11 :0" >/dev/null; then
  termux-x11 :0 >/dev/null 2>&1 &
  sleep 2
fi
am start -n com.termux.x11/com.termux.x11.MainActivity >/dev/null 2>&1 || true

# CARGO_TARGET_DIR fuera del repo compartido: el target de Termux (Android) no sirve en Debian (glibc).
dentro 'export CARGO_TARGET_DIR=~/nexwm-target LIBGL_ALWAYS_SOFTWARE=1 XDG_RUNTIME_DIR=/tmp/nexwm-run
  mkdir -p "$XDG_RUNTIME_DIR" && chmod 700 "$XDG_RUNTIME_DIR"
  cd /nexwm && cargo build --release -p nexwm || exit 1
  ~/nexwm-target/release/nexwm '"${*:+-c \"$*\"}"' &
  # Termux:X11 no tiene gestor de ventanas: nadie da el foco de teclado a NexWM.
  xdotool search --sync --name "^NexWM$" windowfocus --sync >/dev/null 2>&1
  wait'
