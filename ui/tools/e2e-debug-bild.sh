#!/bin/zsh
# SPDX-License-Identifier: GPL-3.0-or-later
# Führt NUR den Ablauftest „Debugger, Etappe E2 Bild“ (e2e-debug-bild.mjs) aus: zwei Läufe mit eigener Attrappe (vice: Bild mit Strahl und VIC-II-Zustand; ohne: Gerät ohne Bild),
# eigene Ports, eigenes HOME und eigene Projektkopie (lauf-lib.sh): beendet nur selbst gestartete Prozesse.
# Voraussetzung: `cargo build -p vc-shell --features testbridge`. Aufruf: zsh ui/tools/e2e-debug-bild.sh [Bilderordner]
source "$(dirname "$0")/lauf-lib.sh"
cd "$HB_ROOT/ui" || exit 1
hb_vite
mkdir -p "$HB_TMP/proj"; cp -R "$HB_ROOT/examples/c64/jumprun" "$HB_TMP/proj/jumprun"; [ -d "$HB_ROOT/examples/common" ] && cp -R "$HB_ROOT/examples/common" "$HB_TMP/proj/"
rc=0
hb_app "$HB_TMP/home" VC_NO_WIZARD=1 VC_TEST_FAKE_DEBUG=1 VC_TEST_FAKE_BILD=vice VC_TEST_FAKE_EMU=6 VC_DATA="$HB_ROOT/data"
VC_E2E_VITE=$HB_PORT VC_E2E_BRIDGE=$HB_BRIDGE node tools/e2e-debug-bild.mjs vice "$HB_TMP/proj/jumprun" "$@" || rc=1
rm -rf "$HB_TMP/proj2"; mkdir -p "$HB_TMP/proj2"; cp -R "$HB_ROOT/examples/c64/jumprun" "$HB_TMP/proj2/jumprun"; [ -d "$HB_ROOT/examples/common" ] && cp -R "$HB_ROOT/examples/common" "$HB_TMP/proj2/"
hb_app "$HB_TMP/home2" VC_NO_WIZARD=1 VC_TEST_FAKE_DEBUG=ultimate VC_TEST_FAKE_EMU=6 VC_DATA="$HB_ROOT/data"
VC_E2E_VITE=$HB_PORT VC_E2E_BRIDGE=$HB_BRIDGE node tools/e2e-debug-bild.mjs ohne "$HB_TMP/proj2/jumprun" "$@" || rc=1
exit $rc
