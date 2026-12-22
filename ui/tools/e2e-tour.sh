#!/bin/zsh
# SPDX-License-Identifier: GPL-3.0-or-later
# Führt NUR den Ablauftest der geführten Tour (e2e-tour.mjs) aus, mit eigenen Ports, eigenem HOME/Konfigurationsordner und eigener Projektkopie (lauf-lib.sh):
# beendet nur selbst gestartete Prozesse. Ohne VC_NO_WIZARD, damit Willkommensfenster und Erststart-Hinweis wie beim ersten Start erscheinen.
# Voraussetzung: `cargo build -p vc-shell --features testbridge`. Aufruf: zsh ui/tools/e2e-tour.sh [Bilderordner]
source "$(dirname "$0")/lauf-lib.sh"
cd "$HB_ROOT/ui" || exit 1
hb_vite
mkdir -p "$HB_TMP/proj"; cp -R "$HB_ROOT/examples/c64/jumprun" "$HB_TMP/proj/jumprun"; cp -R "$HB_ROOT/examples/c64/jumprun" "$HB_TMP/proj/anderes"
hb_app "$HB_TMP/home" VC_TEST_FAKE_DEBUG=1 VC_TEST_FAKE_EMU=6 VC_CONFIG_DIR="$HB_TMP/home/cfg" VC_DATA="$HB_ROOT/data"
VC_E2E_VITE=$HB_PORT VC_E2E_BRIDGE=$HB_BRIDGE node tools/e2e-tour.mjs "$HB_TMP/proj" "$HB_TMP/home/cfg" "$@"
