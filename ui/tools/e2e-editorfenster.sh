#!/bin/zsh
# SPDX-License-Identifier: GPL-3.0-or-later
# NUR der Ablauftest der Editorfenster (e2e-editorfenster.mjs), mit eigenen Ports, eigenem HOME/Konfigurationsordner und eigenen Projektkopien
# (lauf-lib.sh): beendet nur selbst gestartete Prozesse. Zweiter Lauf nach einem Neustart des Kerns.
# Voraussetzung: `cargo build -p vc-shell --features testbridge`. Aufruf: zsh ui/tools/e2e-editorfenster.sh [Bilderordner]
source "$(dirname "$0")/lauf-lib.sh"
cd "$HB_ROOT/ui" || exit 1
hb_vite
mkdir -p "$HB_TMP/proj"; cp -R "$HB_ROOT/examples/c64/jumprun" "$HB_TMP/proj/jumprun"; cp -R "$HB_ROOT/examples/c64/hello" "$HB_TMP/proj/anderes"; [ -d "$HB_ROOT/examples/common" ] && cp -R "$HB_ROOT/examples/common" "$HB_TMP/"
cp "$HB_ROOT/testdata/beispiele/mega65/pal_demo/graphics/pal65.vcpal" "$HB_TMP/proj/jumprun/graphics/"
umgebung=(VC_NO_WIZARD=1 VC_CONFIG_DIR="$HB_TMP/home/cfg" VC_DATA="$HB_ROOT/data")
hb_app "$HB_TMP/home" $umgebung
VC_E2E_VITE=$HB_PORT VC_E2E_BRIDGE=$HB_BRIDGE node --import ./tools/e2e-zeit.mjs tools/e2e-editorfenster.mjs "$HB_TMP/proj/jumprun" "$HB_TMP/proj/anderes" "$@"; r=$?
hb_app_ende
(cd "$HB_ROOT" && env HOME="$HB_TMP/home" VC_TESTBRIDGE="$HB_BRIDGE" VC_TEST_NO_SPAWN=1 VC_NO_SAVE=1 $umgebung nohup "$HB_APP" > "$HB_TMP/app2.txt" 2>&1 & echo $! > "$HB_TMP/app.pid"); HB_APP_PID=$(cat "$HB_TMP/app.pid"); HB_PIDS+=("$HB_APP_PID"); sleep 4
VC_E2E_NEUSTART=1 VC_E2E_VITE=$HB_PORT VC_E2E_BRIDGE=$HB_BRIDGE node --import ./tools/e2e-zeit.mjs tools/e2e-editorfenster.mjs "$HB_TMP/proj/jumprun" "$HB_TMP/proj/anderes" "$@" || r=1
exit $r
