#!/bin/zsh
# SPDX-License-Identifier: GPL-3.0-or-later
# Führt NUR den Ablauftest „Dialoge im Fenster“ (e2e-zoomdialoge.mjs) aus, mit eigenen Ports, eigenem HOME und eigenen Projektkopien (lauf-lib.sh): beendet nur selbst gestartete Prozesse.
# Voraussetzung: `cargo build -p vc-shell --features testbridge`. Aufruf: zsh ui/tools/e2e-zoomdialoge.sh [Bilderordner]
source "$(dirname "$0")/lauf-lib.sh"
cd "$HB_ROOT/ui" || exit 1
hb_vite
mkdir -p "$HB_TMP/proj"; cp -R "$HB_ROOT/testdata/beispiele/c64/sprite_demo" "$HB_TMP/proj/sprite_demo"; cp -R "$HB_ROOT/examples/c64/hello_basic" "$HB_TMP/proj/hello_basic"
hb_app "$HB_TMP/home" VC_NO_WIZARD=1 VC_CONFIG_DIR="$HB_TMP/home/cfg" VC_DATA="$HB_ROOT/data"
VC_E2E_VITE=$HB_PORT VC_E2E_BRIDGE=$HB_BRIDGE node tools/e2e-zoomdialoge.mjs "$HB_TMP/proj/sprite_demo" "$HB_TMP/proj/hello_basic" "$@"
