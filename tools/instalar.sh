#!/usr/bin/env bash
# Instala NexWM en el sistema para elegirlo en la pantalla de inicio de sesión.
#   tools/instalar.sh            compila e instala en /usr/local
#   tools/instalar.sh --quitar   lo desinstala
set -euo pipefail
cd "$(dirname "$0")/.."
PREFIJO="${PREFIJO:-/usr/local}"
SESIONES=/usr/share/wayland-sessions

if [[ "${1:-}" == "--quitar" ]]; then
  sudo rm -f "$PREFIJO/bin/nexwm" "$SESIONES/nexwm.desktop"
  echo "NexWM desinstalado."
  exit 0
fi

cargo build --release -p nexwm
sudo install -Dm755 target/release/nexwm "$PREFIJO/bin/nexwm"
sudo install -Dm644 extra/nexwm.desktop "$SESIONES/nexwm.desktop"
command -v foot >/dev/null || echo "Aviso: instala «foot» (la terminal por defecto) o cambia «terminal» en ~/.config/nexwm/config.toml."
echo "Listo. Cierra sesión y elige «NexWM» en la pantalla de inicio (o ejecuta «nexwm» desde una TTY)."
echo "Si algo va mal: Ctrl+Alt+Retroceso cierra NexWM."
