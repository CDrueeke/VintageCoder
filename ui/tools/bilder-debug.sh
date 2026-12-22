#!/bin/zsh
# SPDX-License-Identifier: GPL-3.0-or-later
# Bilder des Debuggers im Rahmen (0.5.0, Etappe 2) mit der Attrappe (VC_TEST_FAKE_DEBUG): kein Emulator, kein echtes Gerät.
# Voraussetzung: `cargo build -p vc-shell --features testbridge`. Aufruf: zsh ui/tools/bilder-debug.sh <Ausgabeordner> [dunkel|hell]
# VC_FAKE=ultimate: Gerät ohne Register (Sperren). Eigene Ports und eigener HOME (lauf-lib.sh), Projekt = Kopie von examples/c64/jumprun in einem Wegwerfordner.
source "$(dirname "$0")/lauf-lib.sh"
cd "$HB_ROOT/ui" || exit 1
out=${1:?Ausgabeordner angeben}; mkdir -p "$out"; out=$(cd "$out" && pwd)
hb_vite
mkdir -p "$HB_TMP/proj"; cp -R "$HB_ROOT/examples/c64/jumprun" "$HB_TMP/proj/jumprun"; [ -d "$HB_ROOT/examples/common" ] && cp -R "$HB_ROOT/examples/common" "$HB_TMP/proj/"
hb_app "$HB_TMP/home" VC_NO_WIZARD=1 VC_TEST_FAKE_DEBUG=${VC_FAKE:-1} VC_DATA="$HB_ROOT/data"
# VC_SKRIPT=bilder-e6: die ältere Abnahmestrecke E6 (Attrappe) statt der Rahmenbilder
VC_E2E_VITE=$HB_PORT VC_E2E_BRIDGE=$HB_BRIDGE node tools/${VC_SKRIPT:-bilder-debug}.mjs "$HB_TMP/proj/jumprun" "$out" "${2:-dunkel}"
