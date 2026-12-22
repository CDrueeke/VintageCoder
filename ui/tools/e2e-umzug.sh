#!/bin/zsh
# SPDX-License-Identifier: GPL-3.0-or-later
# NUR der Ablauftest zu Umbenennen/Verschieben geöffneter Mediendateien (e2e-umzug.mjs, dev#123), mit eigenen Ports, eigenem HOME und eigener Projektkopie (lauf-lib.sh):
# beendet nur selbst gestartete Prozesse. Voraussetzung: `cargo build -p vc-shell --features testbridge`. Aufruf: zsh ui/tools/e2e-umzug.sh
source "$(dirname "$0")/lauf-lib.sh"
cd "$HB_ROOT/ui" || exit 1
hb_vite
mkdir -p "$HB_TMP/proj"; cp -R "$HB_ROOT/examples/c64/jumprun" "$HB_TMP/proj/jumprun"; [ -d "$HB_ROOT/examples/common" ] && cp -R "$HB_ROOT/examples/common" "$HB_TMP/"
cp "$HB_ROOT/testdata/beispiele/mega65/pal_demo/graphics/pal65.vcpal" "$HB_TMP/proj/jumprun/graphics/"
hb_app "$HB_TMP/home" VC_NO_WIZARD=1 VC_CONFIG_DIR="$HB_TMP/home/cfg" VC_DATA="$HB_ROOT/data"
VC_E2E_VITE=$HB_PORT VC_E2E_BRIDGE=$HB_BRIDGE node tools/e2e-umzug.mjs "$HB_TMP/proj/jumprun" "$@"
