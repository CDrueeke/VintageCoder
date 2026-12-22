#!/bin/zsh
# SPDX-License-Identifier: GPL-3.0-or-later
# Erzeugt die Handbuchbilder der neuen Oberfläche (siehe handbuchbilder.mjs). Voraussetzung: `cargo build -p vc-shell -p vc-cli --features testbridge`.
# Aufruf: zsh ui/tools/handbuchbilder.sh <Ausgabeordner> [--lang de|en] [kennung …]
# Eigene Ports (HB_PORT/HB_BRIDGE sonst frei gewählt), eigene Ordner unter mktemp, eigener HOME – nie die echten Einstellungen, keine fremden Prozesse beendet.
source "$(dirname "$0")/lauf-lib.sh"
cd "$HB_ROOT/ui" || exit 1
out=${1:?Ausgabeordner angeben}; shift
if [ "$1" = "--lang" ]; then export HB_SPRACHE=${2:?de oder en}; shift 2; fi   # Sprache der Bilder (Vorgabe de)
mkdir -p "$out"; out=$(cd "$out" && pwd)
hb_vite
# Neutraler Pfad in der Kopfzeile der Bilder (kein Benutzername, kein /var/folders): eigener Ordner unter /tmp, am Ende entfernt
DEMO=$(mktemp -d /tmp/vc-demo.XXXXXX)
trap 'rm -rf "$DEMO"; hb_aufraeumen' EXIT INT TERM
hb_app "$HB_TMP/home" VC_TEST_SONG_SRC="$DEMO/Retro/amusic/music/tune_pokey.vcsong" VC_NO_WIZARD=1 VC_TEST_FAKE_DEBUG=1 VC_TEST_FAKE_BILD=vice VC_DATA="$HB_ROOT/data"
node tools/handbuchbilder.mjs "$out" "$DEMO/Retro" "$@"   # neutraler Pfad: erscheint in der Kopfzeile der Bilder
rc=$?
# Zweiter Lauf: Erstkonfiguration in einem Kern ohne Einstellungen (Startbild, Einrichtungsassistent)
if [ $# -eq 0 ]; then
  hb_app "$DEMO/home" VC_DATA="$HB_ROOT/data"   # neutraler Pfad: der Assistent zeigt den Projektordner
  HB_MODUS=assistent node tools/handbuchbilder.mjs "$out" "$DEMO/Retro2" || rc=$?
fi
# Dritter Lauf: Debugger mit echtem Emulator (VICE muss installiert sein; sein Fenster erscheint kurz). HB_OHNE_ECHT=1 lässt ihn aus (ohne Gerät/Emulator).
if { [ $# -eq 0 ] && [ -z "$HB_OHNE_ECHT" ]; } || [ -n "$HB_ECHT" ]; then
  HB_NOSPAWN= hb_app "$DEMO/home3" VC_NO_WIZARD=1 VC_DATA="$HB_ROOT/data"
  HB_MODUS=echt node tools/handbuchbilder.mjs "$out" "$DEMO/Retro3" "$@" || rc=$?
fi
exit $rc
