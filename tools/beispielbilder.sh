#!/bin/zsh
# SPDX-License-Identifier: GPL-3.0-or-later
# Erzeugt die Beispielbilder der Startseitenkarten nach release/beispielbilder/<system>-<name>.png (640×360). `release.py stage` legt sie als projektbild.png ins Paket.
# Voraussetzung: `cargo build -p vc-shell --features testbridge`, npm-Pakete in ui/. Aufruf: zsh tools/beispielbilder.sh [system/name …]   – eigener HOME unter /tmp, nie die echten Einstellungen
cd "$(dirname "$0")/.." || exit 1
pkill -f "target/debug/vintagecoder"; pkill -f "[v]ite --port 1420"; sleep 1
rm -rf /tmp/vc-bb-home; mkdir -p /tmp/vc-bb-home
(cd ui && VC_CSP=release nohup npx vite --port 1420 --strictPort > /tmp/vite-bb.txt 2>&1 &)
(HOME=/tmp/vc-bb-home VC_NO_WIZARD=1 VC_TESTBRIDGE=17420 VC_TEST_NO_SPAWN=1 VC_NO_SAVE=1 nohup target/debug/vintagecoder > /tmp/app-bb.txt 2>&1 &)
sleep 8
(cd ui && node tools/beispielbilder.mjs ../release/beispielbilder /tmp/vc-bb-work "$@"); rc=$?
pkill -f "target/debug/vintagecoder"; pkill -f "[v]ite --port 1420"
exit $rc
