#!/bin/zsh
# SPDX-License-Identifier: GPL-3.0-or-later
# NUR der Ablauftest des Debugger-Fensters (e2e-debugfenster.mjs), mit eigenen Ports, eigenem HOME/Konfigurationsordner und eigener Projektkopie
# (lauf-lib.sh): beendet nur selbst gestartete Prozesse.
# Voraussetzung: `cargo build -p vc-shell --features testbridge`. Aufruf: zsh ui/tools/e2e-debugfenster.sh [Bilderordner]
source "$(dirname "$0")/lauf-lib.sh"
cd "$HB_ROOT/ui" || exit 1
hb_vite
mkdir -p "$HB_TMP/proj"; cp -R "$HB_ROOT/examples/c64/jumprun" "$HB_TMP/proj/jumprun"; [ -d "$HB_ROOT/examples/common" ] && cp -R "$HB_ROOT/examples/common" "$HB_TMP/proj/"
umgebung=(VC_NO_WIZARD=1 VC_CONFIG_DIR="$HB_TMP/home/cfg" VC_DATA="$HB_ROOT/data" VC_TEST_FAKE_DEBUG=${VC_FAKE:-1} VC_TEST_FAKE_EMU=6)
hb_app "$HB_TMP/home" $umgebung
VC_E2E_VITE=$HB_PORT VC_E2E_BRIDGE=$HB_BRIDGE node tools/e2e-debugfenster.mjs "$HB_TMP/proj/jumprun" "$@"; r=$?
exit $r
