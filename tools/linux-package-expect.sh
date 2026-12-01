#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Prueft, dass der Paketordner die erwarteten Pakete enthaelt (reine Shell, ohne Container und ohne dpkg/rpm):
#   tools/linux-package-expect.sh <deb|rpm> <paketordner>
# Erwartet: genau ein vintagecoder-cli-Paket; ein IDE-Paket (vintagecoder_*.deb / vintagecoder-*.rpm ohne -cli) genau dann, wenn die IDE gewaehlt war:
# `release.py package` legt dazu die versteckte Datei .ide-erwartet in den Paketordner (oder Umgebung IDE_ERWARTET=1). Fehlt dann das IDE-Paket (z. B. weil rpm es
# ablehnte und nur die CLI entstand), endet das Skript mit Exit-Code 1 und der Pakettest ist rot. Wird von tools/linux-package-test.sh aufgerufen.
set -uo pipefail
kind="${1:?Aufruf: tools/linux-package-expect.sh <deb|rpm> <paketordner>}"
dir="${2:?Paketordner fehlt}"
fails=0
cli=(); ide=()
for p in "$dir"/*."$kind"; do
  [ -e "$p" ] || continue
  case "$(basename "$p")" in vintagecoder-cli*|vintagecoder-cli_*) cli+=("$p") ;; *) ide+=("$p") ;; esac
done
[ ${#cli[@]} -eq 1 ] || { echo "FEHLER:  genau ein vintagecoder-cli-Paket erwartet, gefunden ${#cli[@]}"; fails=$((fails + 1)); }
if [ "${IDE_ERWARTET:-}" = 1 ] || [ -e "$dir/.ide-erwartet" ]; then
  [ ${#ide[@]} -eq 1 ] || { echo "FEHLER:  IDE-Paket erwartet (die IDE ist gewaehlt), gefunden ${#ide[@]}: das Paket 'vintagecoder' fehlt im Ordner (Bau fehlgeschlagen?)"; fails=$((fails + 1)); }
else
  [ ${#ide[@]} -le 1 ] || { echo "FEHLER:  hoechstens ein vintagecoder-Paket erwartet, gefunden ${#ide[@]}"; fails=$((fails + 1)); }
fi
[ $fails -eq 0 ] && echo "OK:      erwartete Pakete vorhanden (cli ${#cli[@]}, ide ${#ide[@]})"
exit $((fails > 0))
