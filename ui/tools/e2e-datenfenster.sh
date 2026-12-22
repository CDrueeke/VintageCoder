#!/bin/zsh
# SPDX-License-Identifier: GPL-3.0-or-later
# NUR der Ablauftest der Daten-Fenster (e2e-datenfenster.mjs: Hex, Speicher-Karte, Register-Designer im eigenen Fenster), mit eigenen Ports, eigenem HOME/Konfigurationsordner
# und eigenen Projektkopien (lauf-lib.sh): beendet nur selbst gestartete Prozesse.
# Voraussetzung: `cargo build -p vc-shell --features testbridge`. Aufruf: zsh ui/tools/e2e-datenfenster.sh [Bilderordner]
source "$(dirname "$0")/lauf-lib.sh"
cd "$HB_ROOT/ui" || exit 1
hb_vite
mkdir -p "$HB_TMP/proj"; cp -R "$HB_ROOT/examples/c64/jumprun" "$HB_TMP/proj/jumprun"; cp -R "$HB_ROOT/examples/c64/hello" "$HB_TMP/proj/anderes"; [ -d "$HB_ROOT/examples/common" ] && cp -R "$HB_ROOT/examples/common" "$HB_TMP/"
umgebung=(VC_NO_WIZARD=1 VC_CONFIG_DIR="$HB_TMP/home/cfg" VC_DATA="$HB_ROOT/data")
hb_app "$HB_TMP/home" $umgebung
VC_E2E_VITE=$HB_PORT VC_E2E_BRIDGE=$HB_BRIDGE node --import ./tools/e2e-zeit.mjs tools/e2e-datenfenster.mjs "$HB_TMP/proj/jumprun" "$HB_TMP/proj/anderes" "$@"; r=$?
exit $r
