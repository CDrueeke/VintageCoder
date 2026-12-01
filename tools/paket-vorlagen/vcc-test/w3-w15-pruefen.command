#!/bin/zsh
# SPDX-License-Identifier: GPL-3.0-or-later
# Prüft W3 (Lückenwarnung W218 bei PRG, BIN und Diskettenabbild) und W15 (Dateityp PRG/SEQ/USR bei `vcc disk … --add`, REL wird abgelehnt).
# Doppelklick im Finder öffnet ein Terminal.
cd "$(dirname "$0")" || exit 1
export VC_DATA="$PWD/../VintageCoder.app/Contents/Resources/data"
V="$PWD/vcc"; T=$(mktemp -d); fehler=0
[ -x "$V" ] || { echo "vcc nicht gefunden: $V"; exit 2; }
fall() {   # fall <Name> <erwartet> <muss-Muster> <darf-nicht-Muster oder -> <Befehl…>
  local name=$1 erw=$2 muss=$3 darf=$4; shift 4
  echo; echo "── $name"; echo "   Erwartet: $erw"; echo "   Befehl:   ${*#$PWD/}"
  local out; out=$("$@" 2>&1); echo "$out" | sed 's/^/   | /' | head -10
  local ok=1
  echo "$out" | grep -Eq -- "$muss" || ok=0
  [ "$darf" != "-" ] && echo "$out" | grep -Eq -- "$darf" && ok=0
  if [ $ok = 1 ]; then echo "   Ergebnis: OK"; else echo "   Ergebnis: FEHLER"; fehler=$((fehler+1)); fi
}
echo "════ W3: Lückenwarnung (Quelle luecke.asm: Segmente bei \$0801 und \$4000, Lücke etwa 14 000 Byte; Schwelle fest 4096 Byte)"
fall "W3.1 PRG" "Warnung W218: „Lücke von 14322 Byte zwischen \$080E und \$4000 … füllt sie mit Nullbytes“" "W218" "error" "$V" asm luecke.asm --format prg -o "$T/l.prg"
fall "W3.2 BIN" "dieselbe Warnung W218" "W218" "error" "$V" asm luecke.asm --format bin -o "$T/l.bin"
fall "W3.3 Diskettenabbild (D64)" "dieselbe Warnung W218 (auch bei d64, d71, d81)" "W218" "error" "$V" asm luecke.asm --format d64 -o "$T/l.d64"
printf '* = $0801\n  rts\n* = $0900\n  rts\n' > "$T/klein.asm"
fall "W3.4 kleine Lücke (unter 4096 Byte)" "keine Warnung: „… 0 Warnung(en)“" "0 Warnung" "W218" "$V" asm --target c64 "$T/klein.asm" -o "$T/k.prg"
echo; echo "════ W15: Dateityp bei vcc disk --add (datei:NAME:TYP)"
printf 'abc' > "$T/f.bin"
fall "W15.1 Typen PRG (Standard), SEQ, USR" "die Diskette entsteht ohne Fehler (Zeile „… Blöcke frei“)" "Blöcke frei" "error|Fehler" "$V" disk d64 -o "$T/x.d64" --name TEST --id 01 --add "$T/f.bin:EINS:SEQ" --add "$T/f.bin:ZWEI:USR" --add "$T/f.bin:DREI"
fall "W15.2 vcc disk list zeigt den Typ" "drei Zeilen: \"EINS\" SEQ, \"ZWEI\" USR, \"DREI\" PRG" "EINS\" SEQ" "-" "$V" disk list "$T/x.d64"
out=$("$V" disk list "$T/x.d64" 2>&1); echo "$out" | grep -q 'ZWEI" USR' && echo "$out" | grep -q 'DREI" PRG' && echo "   (ZWEI USR und DREI PRG gefunden: OK)" || { echo "   FEHLER: ZWEI/DREI fehlen"; fehler=$((fehler+1)); }
fall "W15.3 REL wird abgelehnt" "Meldung: „Dateityp REL wird nicht angelegt … erlaubt: PRG, SEQ, USR“" "REL wird nicht angelegt" "-" "$V" disk d64 -o "$T/y.d64" --name TEST --id 01 --add "$T/f.bin:VIER:REL"
fall "W15.4 D81 mit SEQ" "die Diskette entsteht, die Liste zeigt SEQ" "SEQ" "error" sh -c "\"$V\" disk d81 -o \"$T/z.d81\" --name GROSS --id 02 --add \"$T/f.bin:EINS:SEQ\" >/dev/null 2>&1; \"$V\" disk list \"$T/z.d81\""
echo; echo "════ $([ $fehler = 0 ] && echo "Alles wie erwartet" || echo "$fehler Fall/Fälle weichen ab")"
rm -rf "$T"; read -r "?Zum Schließen Eingabetaste drücken … "
