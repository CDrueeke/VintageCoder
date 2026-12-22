#!/bin/zsh
# SPDX-License-Identifier: GPL-3.0-or-later
# NUR der Ablauftest des Code-Fensters (e2e-codefenster.mjs), mit eigenen Ports, eigenem HOME/Konfigurationsordner und eigener Projektkopie
# (lauf-lib.sh): beendet nur selbst gestartete Prozesse.
# Voraussetzung: `cargo build -p vc-shell --features testbridge`. Aufruf: zsh ui/tools/e2e-codefenster.sh [Bilderordner]
source "$(dirname "$0")/lauf-lib.sh"
cd "$HB_ROOT/ui" || exit 1
hb_vite
mkdir -p "$HB_TMP/proj"; cp -R "$HB_ROOT/examples/c64/jumprun" "$HB_TMP/proj/jumprun"; [ -d "$HB_ROOT/examples/common" ] && cp -R "$HB_ROOT/examples/common" "$HB_TMP/"
umgebung=(VC_NO_WIZARD=1 VC_CONFIG_DIR="$HB_TMP/home/cfg" VC_DATA="$HB_ROOT/data")
hb_app "$HB_TMP/home" $umgebung
VC_E2E_VITE=$HB_PORT VC_E2E_BRIDGE=$HB_BRIDGE node --import ./tools/e2e-zeit.mjs tools/e2e-codefenster.mjs "$HB_TMP/proj/jumprun" "$@"; r=$?
# harter Abbruch des Kerns (ohne Aufräumen) und Neustart mit demselben HOME: die Zwischenkopie muss die Texte zurückbringen (N8)
[ $r -eq 0 ] || exit $r
kill -9 "$HB_APP_PID" 2>/dev/null; sleep 1
(cd "$HB_ROOT" && env HOME="$HB_TMP/home" VC_TESTBRIDGE="$HB_BRIDGE" VC_TEST_NO_SPAWN=1 VC_NO_SAVE=1 $umgebung nohup "$HB_APP" > "$HB_TMP/app2.txt" 2>&1 & echo $! > "$HB_TMP/app.pid"); HB_APP_PID=$(cat "$HB_TMP/app.pid"); HB_PIDS+=("$HB_APP_PID"); sleep 4
VC_E2E_NEUSTART=1 VC_E2E_VITE=$HB_PORT VC_E2E_BRIDGE=$HB_BRIDGE node --import ./tools/e2e-zeit.mjs tools/e2e-codefenster.mjs "$HB_TMP/proj/jumprun" "$@" || r=1
exit $r
