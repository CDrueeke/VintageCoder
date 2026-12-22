#!/bin/zsh
# SPDX-License-Identifier: GPL-3.0-or-later
# Führt NUR den Ablauftest „Register-Designer“ (e2e-register.mjs) aus: eigene Ports, eigenes HOME und eigene Projektkopien (lauf-lib.sh), beendet nur selbst gestartete Prozesse.
# Voraussetzung: `cargo build -p vc-shell --features testbridge` und `cargo build -p vc-cli`. Aufruf: zsh ui/tools/e2e-register.sh [Bilderordner]
source "$(dirname "$0")/lauf-lib.sh"
cd "$HB_ROOT/ui" || exit 1
hb_vite
P="$HB_TMP/proj"; mkdir -p "$P"; [ -d "$HB_ROOT/examples/common" ] && cp -R "$HB_ROOT/examples/common" "$P/"
cp -R "$HB_ROOT/examples/c64/jumprun" "$P/c64"; cp -R "$HB_ROOT/testdata/beispiele/atari/pmg_ship" "$P/atari"
cp -R "$HB_ROOT/examples/plus4/hello" "$P/plus4"; cp -R "$HB_ROOT/testdata/beispiele/mega65/pal_demo" "$P/m65"; cp -R "$HB_ROOT/examples/pet/hello" "$P/pet"
hb_app "$HB_TMP/home" VC_NO_WIZARD=1 VC_DATA="$HB_ROOT/data"
VC_E2E_VITE=$HB_PORT VC_E2E_BRIDGE=$HB_BRIDGE node tools/e2e-register.mjs "$P/c64" "$P/atari" "$P/plus4" "$P/m65" "$P/pet" "$@"
