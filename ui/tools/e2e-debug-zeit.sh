#!/bin/zsh
# SPDX-License-Identifier: GPL-3.0-or-later
# Führt NUR den Ablauftest „Debugger, Etappe E3 Zeit“ (e2e-debug-zeit.mjs) aus: drei Läufe mit eigener Attrappe (vice: CPU-Verlauf wie VICE 3.10; alt: VICE 3.8, gesperrt;
# ohne: anderes Gerät, gesperrt), eigene Ports, eigenes HOME und eigene Projektkopie (lauf-lib.sh): beendet nur selbst gestartete Prozesse.
# Voraussetzung: `cargo build -p vc-shell --features testbridge`. Aufruf: zsh ui/tools/e2e-debug-zeit.sh [Bilderordner]
source "$(dirname "$0")/lauf-lib.sh"
cd "$HB_ROOT/ui" || exit 1
hb_vite
rc=0
lauf() {   # lauf <Modus> <FAKE_DEBUG> <mit Bild>
  rm -rf "$HB_TMP/proj_$1"; mkdir -p "$HB_TMP/proj_$1"; cp -R "$HB_ROOT/examples/c64/jumprun" "$HB_TMP/proj_$1/jumprun"; [ -d "$HB_ROOT/examples/common" ] && cp -R "$HB_ROOT/examples/common" "$HB_TMP/proj_$1/"
  if [ "$3" = "bild" ]; then
    hb_app "$HB_TMP/home_$1" VC_NO_WIZARD=1 VC_TEST_FAKE_DEBUG=$2 VC_TEST_FAKE_BILD=vice VC_TEST_FAKE_EMU=6 VC_DATA="$HB_ROOT/data"
  else
    hb_app "$HB_TMP/home_$1" VC_NO_WIZARD=1 VC_TEST_FAKE_DEBUG=$2 VC_TEST_FAKE_EMU=6 VC_DATA="$HB_ROOT/data"
  fi
  VC_E2E_VITE=$HB_PORT VC_E2E_BRIDGE=$HB_BRIDGE node tools/e2e-debug-zeit.mjs "$1" "$HB_TMP/proj_$1/jumprun" "${@:4}" || rc=1
}
lauf vice 1 bild "$@"
lauf alt vice-alt bild "$@"
lauf ohne ultimate nein "$@"
exit $rc
