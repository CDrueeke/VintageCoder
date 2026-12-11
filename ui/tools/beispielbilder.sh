#!/bin/zsh
# SPDX-License-Identifier: GPL-3.0-or-later
# Erzeugt die Kartenbilder der Beispielprojekte (siehe beispielbilder.mjs). Voraussetzung: `cargo build -p vc-shell --features testbridge`.
# Aufruf: zsh ui/tools/beispielbilder.sh <Ausgabeordner> [system/name …]   – Ports/Ordner/HOME wie handbuchbilder.sh, keine fremden Prozesse beendet
source "$(dirname "$0")/lauf-lib.sh"
cd "$HB_ROOT/ui" || exit 1
out=${1:?Ausgabeordner angeben}; shift
mkdir -p "$out"; out=$(cd "$out" && pwd)
hb_vite
hb_app "$HB_TMP/home" VC_NO_WIZARD=1 VC_TEST_FAKE_DEBUG=1 VC_DATA="$HB_ROOT/data"
node tools/beispielbilder.mjs "$out" "$HB_TMP/arbeit" "$@"
