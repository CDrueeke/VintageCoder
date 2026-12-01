#!/bin/zsh
# SPDX-License-Identifier: GPL-3.0-or-later
# Prüft W10: `vcc asm` wertet .target/.cpu im Quelltext aus (Warnungen W215, W216, W217). Doppelklick im Finder öffnet ein Terminal.
cd "$(dirname "$0")" || exit 1
export VC_DATA="$PWD/../VintageCoder.app/Contents/Resources/data"
V="$PWD/vcc"; T=$(mktemp -d); fehler=0
[ -x "$V" ] || { echo "vcc nicht gefunden: $V"; exit 2; }
fall() {   # fall <Name> <erwartet (Text)> <Muster das in der Ausgabe stehen muss> <Muster das fehlen muss (oder -)> <Befehl…>
  local name=$1 erw=$2 muss=$3 darf=$4; shift 4
  echo; echo "── $name"; echo "   Erwartet: $erw"; echo "   Befehl:   ${*#$PWD/}"
  local out; out=$("$@" 2>&1); echo "$out" | sed 's/^/   | /' | head -8
  local ok=1
  echo "$out" | grep -Eq -- "$muss" || ok=0
  [ "$darf" != "-" ] && echo "$out" | grep -Eq -- "$darf" && ok=0
  if [ $ok = 1 ]; then echo "   Ergebnis: OK"; else echo "   Ergebnis: FEHLER"; fehler=$((fehler+1)); fi
}
fall "W10.1 ohne --target: das Ziel kommt aus dem Quelltext" \
  "übersetzt ohne Warnung und ohne Fehler (LDZ ist erlaubt, weil .target mega65 gilt): „… Bytes, 0 Symbole, 0 Warnung(en)“" \
  "0 Warnung" "warning|error" "$V" asm mega65.asm -o "$T/a.prg"
fall "W10.2 mit --target c64 gegen .target mega65: Widerspruch" \
  "Warnung W215 (.target ≠ --target) und W216 (.cpu passt nicht zum Ziel); danach Fehler E205 (LDZ gibt es auf dem 6510 nicht)" \
  "W215" "-" "$V" asm mega65.asm --target c64 -o "$T/b.prg"
printf '.target c64\n.cpu 45gs02\n* = $0801\n  nop\n' > "$T/w216.asm"
fall "W10.3 W216 allein (Quelltext verlangt 45gs02, Ziel c64)" \
  "genau eine Warnung W216, keine Fehler, „1 Warnung(en)“" \
  "W216" "error|W215" "$V" asm "$T/w216.asm" -o "$T/d.prg"
printf '.target gibtsnicht\n* = $0801\n  nop\n' > "$T/w217.asm"
fall "W10.4 unbekanntes Ziel im Quelltext (W217)" \
  "Warnung W217: .target „gibtsnicht“ ist kein bekanntes Zielsystem; übersetzt wird für c64" \
  "W217" "error" "$V" asm "$T/w217.asm" --target c64 -o "$T/e.prg"
echo; echo "════ $([ $fehler = 0 ] && echo "Alles wie erwartet (4 Fälle)" || echo "$fehler Fall/Fälle weichen ab")"
rm -rf "$T"; read -r "?Zum Schließen Eingabetaste drücken … "
