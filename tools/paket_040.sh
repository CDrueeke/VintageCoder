#!/bin/zsh
# SPDX-License-Identifier: GPL-3.0-or-later
# Testpaket zum Rundgang 0.4.0 (docs/rundgang-0.4.0.md): App aus dem aktuellen Stand, je Startdatei eigenes HOME, beide Bücher.
# Aufruf: PAKET_DIR=<Zielordner> zsh tools/paket_040.sh
set -e
R="$(cd "$(dirname "$0")/.." && pwd)"
P="${PAKET_DIR:?Zielordner des Pakets in PAKET_DIR angeben}"
cd $R/crates/vc-shell && CARGO_INCREMENTAL=0 ../../ui/node_modules/.bin/tauri build --config tauri.release.conf.json 2>&1 | tail -2
cd $R
mkdir -p $P; rm -rf $P/VintageCoder.app $P/beispiele $P/buecher
cp -R target/release/bundle/macos/VintageCoder.app $P/VintageCoder.app
for f in release/beispielbilder/*.png(N); do b=${f:t:r}; d=$P/VintageCoder.app/Contents/Resources/examples/${b%%-*}/${b#*-}; [ -d "$d" ] && cp "$f" "$d/projektbild.png"; done
for d in c64/jumprun c64/figur c64/hello_basic atari/jumprun mega65/jumprun; do mkdir -p $P/beispiele/$(dirname $d); cp -R examples/$d $P/beispiele/$d; done
cp -R examples/common $P/beispiele/ 2>/dev/null || true
# Prüfdateien: Kodierungen und BASIC mit gemischten Zeilennummern und Labels
printf 'Pr\374fdatei in Windows-1252: Gr\374\337e, \304pfel, \326l.\r\nZweite Zeile.\r\n' > $P/beispiele/c64/jumprun/windows1252.txt
printf '\357\273\277; UTF-8 mit BOM: Gr\303\274\303\237e\n        .org $c000\n        rts\n' > $P/beispiele/c64/jumprun/mit-bom.asm
printf '100 poke 53280,0\n@anfang: poke 53281,0\ngoto @anfang\n' > $P/beispiele/c64/hello_basic/gemischt.bas
printf 'poke 53280,0\npoke 53281,6\nfor zaehler = 1 to 10\n  print "zeile"; zaehler\nnext\n' > $P/beispiele/c64/hello_basic/hex.bas
cp docs/rundgang-0.4.0.md $P/RUNDGANG.md
cat > $P/_start.sh <<'EOT'
#!/bin/zsh
# Gemeinsamer Start: eigener Einstellungs- und Projektordner je Variante (home/<name>), echte Einstellungen bleiben unberührt.
# Aufruf: _start.sh <name> <leer|kopie> <Projekt wie c64/jumprun oder -> [--open Datei] [--view Ansicht]
cd "$(dirname "$0")" || exit 1
name=$1; seed=$2; proj=$3; shift 3
H="$PWD/home/$name"
if [ ! -d "$H" ]; then
  mkdir -p "$H/config" "$H/VintageCoder"
  [ "$seed" = kopie ] && [ -f "$HOME/.config/vintagecoder/settings.json" ] && cp "$HOME/.config/vintagecoder/settings.json" "$H/config/settings.json" \
    && sed -i.bak 's/"language": *"[a-z-]*"/"language": "de"/' "$H/config/settings.json" && rm -f "$H/config/settings.json.bak"
fi
for d in beispiele/*/*; do n=${d:h:t}-${d:t}; [ -d "$H/VintageCoder/$n" ] || cp -R "$d" "$H/VintageCoder/$n"; done
args=()
[ -n "$proj" ] && [ "$proj" != - ] && args+=("$H/VintageCoder/${proj:h:t}-${proj:t}")
while [ $# -gt 0 ]; do
  case "$1" in --open) args+=(--open "$2"); shift 2;; --view) args+=(--view "$2"); shift 2;; *) shift;; esac
done
export HOME="$H" VC_CONFIG_DIR="$H/config"
exec "$PWD/VintageCoder.app/Contents/MacOS/vintagecoder" "${args[@]}"
EOT
chmod +x $P/_start.sh
rm -f $P/start-*.command(N)
mk() { f=$P/start-$1.command; printf '#!/bin/zsh\nexec "$(dirname "$0")/_start.sh" %s\n' "$2" > $f; chmod +x $f; }
mk startseite "start leer -"
mk projekt "projekt kopie c64/jumprun --view projekt"
mk editor "editor kopie c64/jumprun --open jumprun.asm"
mk basic "basic kopie c64/hello_basic --open hex.bas"
mk hilfe "hilfe kopie c64/jumprun --open jumprun.asm"
mk sprites "grafik kopie c64/figur"
mk disk "daten kopie c64/jumprun --view daten:disk"
mk hugo-atari "atari kopie atari/jumprun"
mk hugo-mega65 "mega65 kopie mega65/jumprun"
mk englisch "englisch leer c64/jumprun --view projekt"
mkdir -p $P/home/englisch/config $P/home/englisch/VintageCoder
printf '{"schema_version":2,"language":"en","updates":{"check":"never"}}\n' > $P/home/englisch/config/settings.json
python3 tools/dokumentation_pdf.py . $P/buecher | tail -2
rm -f $P/buecher/*.html
cp tools/paket_pruefen.sh tools/check_app_start.py $P/
zsh tools/paket_pruefen.sh $P/VintageCoder.app --start
python3 tools/check_paket_rundgang.py $P
