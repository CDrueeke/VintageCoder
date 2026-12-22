#!/bin/zsh
# SPDX-License-Identifier: GPL-3.0-or-later
# Führt NUR den Ablauftest des BASIC-Debuggers (e2e-basicdbg.mjs) aus, mit eigenen Ports, eigenem HOME und eigener Projektkopie (lauf-lib.sh): beendet nur selbst gestartete Prozesse.
# Statt VICE läuft die BASIC-Attrappe. Voraussetzung: `cargo build -p vc-shell --features testbridge`. Aufruf: zsh ui/tools/e2e-basicdbg.sh [Bilderordner]
source "$(dirname "$0")/lauf-lib.sh"
cd "$HB_ROOT/ui" || exit 1
hb_vite
mkdir -p "$HB_TMP/proj"; cp -R "$HB_ROOT/examples/c64/hello_basic" "$HB_TMP/proj/basic"
printf '10 REM TEST\n20 GOSUB 100\n30 GOTO 20\n100 B=1:C=2\n110 RETURN:A=A:B$=B$:N%%=N%%:D%%(2,1)=0\n' > "$HB_TMP/proj/basic/hello_basic.bas"
hb_app "$HB_TMP/home" VC_NO_WIZARD=1 VC_TEST_FAKE_DEBUG=basic VC_TEST_FAKE_EMU=6 VC_CONFIG_DIR="$HB_TMP/home/cfg" VC_DATA="$HB_ROOT/data"
VC_E2E_VITE=$HB_PORT VC_E2E_BRIDGE=$HB_BRIDGE node tools/e2e-basicdbg.mjs "$HB_TMP/proj/basic" "$@"
