#!/bin/zsh
# SPDX-License-Identifier: GPL-3.0-or-later
# NUR der Ablauftest zu Syntaxfarben (e2e-syntaxfarben.mjs, dev#115), mit eigenen Ports, eigenem HOME und eigener Projektkopie (lauf-lib.sh):
# beendet nur selbst gestartete Prozesse. Voraussetzung: `cargo build -p vc-shell --features testbridge`. Aufruf: zsh ui/tools/e2e-syntaxfarben.sh
source "$(dirname "$0")/lauf-lib.sh"
cd "$HB_ROOT/ui" || exit 1
hb_vite
mkdir -p "$HB_TMP/proj"; cp -R "$HB_ROOT/examples/c64/hello" "$HB_TMP/proj/hello"
hb_app "$HB_TMP/home" VC_NO_WIZARD=1 VC_CONFIG_DIR="$HB_TMP/home/cfg" VC_DATA="$HB_ROOT/data"
VC_E2E_VITE=$HB_PORT VC_E2E_BRIDGE=$HB_BRIDGE node tools/e2e-syntaxfarben.mjs "$HB_TMP/proj/hello" "$@"
