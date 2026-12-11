#!/bin/bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Mint 22.3 (X11): Dialoghoehen messen bei Skalierung 100/150/200 und Fensterhoehen. Aufruf: bash mint-matrix.sh <x11|wayland>
SESS=${1:-x11}
export DISPLAY=:0 XAUTHORITY=/home/mint/.Xauthority DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/1000 XDG_RUNTIME_DIR=/run/user/1000
export DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/1000/bus
if [ "$SESS" = "wayland" ]; then export WAYLAND_DISPLAY=$(ls /run/user/1000 | grep -E "^wayland-[0-9]+$" | head -1); export XDG_SESSION_TYPE=wayland GDK_BACKEND=wayland; fi
export VC_NO_WIZARD=1 LIBGL_ALWAYS_SOFTWARE=1 WEBKIT_DISABLE_COMPOSITING_MODE=1
gsettings set org.gnome.desktop.interface toolkit-accessibility true
gsettings set org.cinnamon.desktop.a11y.applications screen-reader-enabled false 2>/dev/null
setscale() {
  case $1 in
    100) gsettings set org.cinnamon.desktop.interface scaling-factor 1; gsettings set org.cinnamon.desktop.interface text-scaling-factor 1.0 ;;
    150) gsettings set org.cinnamon.desktop.interface scaling-factor 1; gsettings set org.cinnamon.desktop.interface text-scaling-factor 1.5 ;;
    200) gsettings set org.cinnamon.desktop.interface scaling-factor 2; gsettings set org.cinnamon.desktop.interface text-scaling-factor 1.0 ;;
  esac
  sleep 4
}
echo "== Sitzung=$SESS XDG_SESSION_TYPE=$XDG_SESSION_TYPE"
echo "== WebKitGTK: $(dpkg -l | grep libwebkit2gtk-4.1-0 | awk '{print $3}')  vintagecoder $(dpkg -l | grep -E '^ii +vintagecoder ' | awk '{print $3}')"
echo "== Aufloesung: $(xrandr 2>/dev/null | grep -E '\*' | head -1 | tr -s ' ')"
for sc in ${SCALES:-100 150 200}; do
  setscale $sc
  pkill -x vintagecoder 2>/dev/null; sleep 2
  if [ $sc = 200 ] && [ "$SESS" = "x11" ]; then export GDK_SCALE=2; else unset GDK_SCALE; fi; (vintagecoder > /tmp/vc-app.log 2>&1 &)
  sleep 14
  echo "-- Skalierung $sc: Fenster: $(xdotool search --name VintageCoder 2>/dev/null | head -1 | xargs -I{} xdotool getwindowgeometry {} 2>/dev/null | tr '\n' ' ')"
  for h in ohne 600 500; do
    if [ "$h" != "ohne" ] && [ "$SESS" = "x11" ]; then
      W=$(xdotool search --class vintagecoder | tail -1); wmctrl -ir $W -b remove,maximized_vert,maximized_horz 2>/dev/null; xdotool windowsize $W 1100 $h 2>/dev/null; sleep 3
    fi
    for v in neu beispiele; do
      echo -n "$SESS $sc H=$h $v: "; timeout 60 python3 ${VC_MESSEN:-/tmp/vc-dialoge-messen.py} $v 2>&1 | tail -1 | cut -c1-300
      timeout 30 python3 ${VC_MESSEN:-/tmp/vc-dialoge-messen.py} zu >/dev/null 2>&1
    done
  done
  pkill -x vintagecoder 2>/dev/null
done
setscale 100
