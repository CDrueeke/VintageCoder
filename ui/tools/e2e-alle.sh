#!/bin/zsh
# SPDX-License-Identifier: GPL-3.0-or-later
# Läuft alle Ablauftests nacheinander gegen den echten Kern (Prüfbrücke, kein sichtbares Fenster) und frische Projektkopien aus examples/.
# VC_E2E_SLOW=5 verlängert alle Wartezeiten der Tests (langsame Rechner, Container). Voraussetzung: `cargo build -p vc-shell --features testbridge` ist gelaufen und Vite (VC_CSP=release) läuft auf Port 1420. Aufruf: zsh ui/tools/e2e-alle.sh
# Mac: Vite auf 1420 starten (`VC_CSP=release npx vite --port 1420 --strictPort`); das echte Fenster der Prüfbrücke bleibt dank `testbridge` auf about:blank (VC_TEST_HAUPTFENSTER_ECHT=1 lädt devUrl wie früher). Fensterbreiten der Tests so wählen, dass die adaptive Kopfzeile nicht faltet (Tooltips: 1700 px).
# Eigene Läufe neben anderen Sitzungen: VC_E2E_VITE (Vite-Port, Vorgabe 1420), VC_E2E_BRIDGE (Prüfbrücke, Vorgabe 17420) und VC_E2E_TMP (Arbeitsordner statt /tmp) umstellen.
# Beendet wird nur der Kern, der auf der eigenen Brücke lauscht, nie fremde Instanzen.
cd "$(dirname "$0")/.." || exit 1
T=${VC_E2E_TMP:-/tmp}; BR=${VC_E2E_BRIDGE:-17420}; mkdir -p "$T"; FEHLERLAEUFE=0
export VC_E2E_BRIDGE=$BR VC_TEST_PNG=$T/vc-spr-a.png; [ -n "$VC_E2E_VITE" ] && export VC_E2E_VITE
stoppe() { if command -v lsof > /dev/null; then lsof -ti "tcp:$BR" -sTCP:LISTEN 2> /dev/null | xargs kill 2> /dev/null; else stoppe; fi; }
stoppe; sleep 1
rm -rf $T/vc-str $T/vc-pgm $T/vc-rand $T/vc-bhi $T/vc-edi $T/vc-ff $T/vc-auswahl $T/vc-tip $T/vc-sprf $T/vc-bef $T/vc-home $T/vc-karten $T/vc-en3 $T/vc-en4 $T/vc-en5 $T/vc-en $T/vc-en2 $T/vc-enneu $T/vc-rfr $T/vc-md $T/vc-inc $T/vc-konfig $T/vc-dat $T/vc-dbg $T/vc-dbk $T/vc-verd $T/vc-abl $T/vc-abl-ext $T/vc-spr $T/vc-disk $T/vc-home $T/vc-e2e-proj2 $T/vc-bau $T/vc-lsp $T/vc-sitz $T/vc-lay $T/vc-split $T/vc-proj $T/vc-ablb $T/vc-abla $T/vc-edi $T/vc-pal $T/vc-kach $T/vc-bild $T/vc-trk $T/vc-trk-a $T/vc-np $T/vc-st $T/vc-reg $T/vc-reg-a $T/vc-reg-p4 $T/vc-reg-m65 $T/vc-reg-pet
printf '{"format":1,"sequence":4,"channel":"stable","published":"2026-12-02T09:00:00Z","latest":"9.9.9","releases":[{"version":"9.9.9","title":"Testversion","notes":"- Neues Zeug\\n- Noch mehr"}]}' > $T/vc-manifest.json; mkdir -p $T/vc-konfig $T/vc-disk $T/vc-home $T/vc-bau/c64 $T/vc-sitz $T/vc-np $T/vc-st/zielordner
rm -rf $T/vc-st; mkdir -p $T/vc-st/zielordner   # Zielordner des Kopierdialogs leer: sonst schlägt er nach früheren Läufen „jumprun Kopie 2“ vor
for d in $T/vc-str $T/vc-pgm $T/vc-bef $T/vc-abl $T/vc-e2e-proj2 $T/vc-lsp $T/vc-lay $T/vc-split $T/vc-proj $T/vc-st/A_jumprun $T/vc-st/B_jumprun $T/vc-auswahl $T/vc-tip $T/vc-bhi $T/vc-rand; do cp -R ../examples/c64/jumprun $d; done
cp -R ../examples/c64/hello_basic $T/vc-ablb; cp -R ../examples/c64/jumprun $T/vc-abla; cp -R ../examples/c64/jumprun $T/vc-dbg; cp -R ../examples/c64/jumprun $T/vc-dbk; cp -R ../examples/c64/jumprun $T/vc-verd; cp -R ../examples/c64/jumprun $T/vc-dat; cp -R ../examples/c64/musik $T/vc-trk; cp -R ../examples/atari/musik $T/vc-trk-a
cp -R ../testdata/beispiele/c64/gfx_demo $T/vc-bild
cp -R ../testdata/beispiele/c64/sprite_demo $T/vc-edi
cp -R ../testdata/beispiele/c64/gfx_demo $T/vc-karten
cp -R ../testdata/beispiele/c64/gfx_demo $T/vc-kach
cp -R ../testdata/beispiele/mega65/pal_demo $T/vc-pal
cp -R ../testdata/beispiele/c64/sprite_demo $T/vc-inc; cp -R ../testdata/beispiele/c64/sprite_demo $T/vc-sprf; cp -R ../examples/c64/jumprun $T/vc-md; cp -R ../examples/c64/jumprun $T/vc-en; cp -R ../testdata/beispiele/c64/sprite_demo $T/vc-en2; cp -R ../testdata/beispiele/c64/gfx_demo $T/vc-en3; cp -R ../testdata/beispiele/mega65/pal_demo $T/vc-en4; cp -R ../examples/c64/musik $T/vc-en5; mkdir -p $T/vc-enneu; cp -R ../examples/c64/jumprun $T/vc-rfr; cp -R ../testdata/beispiele/c64/sprite_demo $T/vc-spr; cp ../testdata/beispiele/c64/sprite_demo/graphics/hero.vcsprite $T/vc-spr/graphics/hero2.vcsprite; cp ../testdata/beispiele/atari/pmg_ship/graphics/ship.vcpmg $T/vc-spr/graphics/ship.vcpmg; cp ../testdata/beispiele/c64/gfx_demo/graphics/font.vcchar $T/vc-spr/graphics/font.vcchar; printf '10 REM DATEN\n20 END\n' > $T/vc-spr/daten.bas; printf '.target c64\n.org $0801\nstart: rts\n' > $T/vc-spr/leer.asm
mkdir -p $T/vc-ff; cp -R ../testdata/beispiele/c64/gfx_demo $T/vc-ff/gfx; cp -R ../testdata/beispiele/mega65/pal_demo $T/vc-ff/pal
cp -R ../examples/c64/jumprun $T/vc-reg; cp -R ../testdata/beispiele/atari/pmg_ship $T/vc-reg-a; cp -R ../examples/plus4/hello $T/vc-reg-p4; cp -R ../testdata/beispiele/mega65/pal_demo $T/vc-reg-m65; cp -R ../examples/pet/hello $T/vc-reg-pet
cp -R ../examples/c64/jumprun $T/vc-sitz/; cp -R ../examples/c64/jumprun $T/vc-bau/c64/; [ -d ../examples/common ] && cp -R ../examples/common $T/vc-bau/
# Disketten für den Disk-Editor (Fremddateien als Programme auf Abbilder gelegt)
for i in 1 2 3; do head -c $((300 * i * 7)) /dev/urandom > $T/vc-disk/f$i.bin; done
cp -R ../examples/c64/jumprun $T/vc-disk/proj; [ -d ../examples/common ] && cp -R ../examples/common $T/vc-disk/
../target/debug/vcc disk d64 -o $T/vc-disk/proj/test.d64 --name TEST --id 01 --add $T/vc-disk/f1.bin:EINS --add $T/vc-disk/f2.bin:ZWEI --add $T/vc-disk/f3.bin:DREI > /dev/null
../target/debug/vcc disk d81 -o $T/vc-disk/proj/test.d81 --name GROSS --id 02 --add $T/vc-disk/f1.bin:EINS > /dev/null
printf '.target c64\n.org $c000\n rts\n' > $T/vc-disk/proj/hello.asm   # e2e-disk zieht hello.asm aus dem Baum
cp $T/vc-disk/proj/test.d64 $T/vc-disk/pick.d64; echo kaputt > $T/vc-disk/proj/kaputt.d64
[ -n "$VC_ATR_ECHT" ] && [ -f "$VC_ATR_ECHT/MYDOS45D.ATR" ] && cp "$VC_ATR_ECHT/MYDOS45D.ATR" $T/vc-disk/proj/mydos.atr   # echtes MyDOS-Abbild (nicht im Repository), wenn der Ordner angegeben ist
(cd .. && HOME=$T/vc-home VC_TEST_SONG_SRC=$T/vc-trk-a/music/tune_pokey.vcsong VC_NO_WIZARD=1 VC_UPDATE_URL=$T/vc-manifest.json VC_TEST_FAKE_DEBUG=1 VC_TEST_KONFIG_OUT=$T/vc-konfig/out.json VC_TEST_KONFIG_IN=$T/vc-konfig/in.json VC_TEST_PNG=$T/vc-spr-a.png VC_TEST_DISK=$T/vc-disk/pick.d64 VC_TEST_ADD=$T/vc-disk/f1.bin VC_TEST_SAVEAS=$T/vc-disk/proj/saved.d64 VC_TEST_DIR=$T/vc-st/zielordner VC_TEST_PICK_FILE=$T/vc-st/B_jumprun/jumprun.vcprj VC_TESTBRIDGE=$BR VC_TEST_NO_SPAWN=1 VC_TEST_FAKE_EMU=6 VC_NO_SAVE=1 nohup target/debug/vintagecoder > $T/app.txt 2>&1 &)
sleep 6
run() {
  n=$1; shift; [ -n "$VC_E2E_NUR" ] && [[ " $VC_E2E_NUR " != *" $n "* ]] && return   # VC_E2E_NUR="rand start": nur diese Tests
  timeout 10 node tools/e2e-aufraeumen.mjs; timeout $((290 * ${VC_E2E_SLOW:-1})) node --import ./tools/e2e-zeit.mjs tools/e2e-$n.mjs "$@" > $T/e2e-$n.txt 2>&1
  zeile=$(grep -E 'Prüfungen' $T/e2e-$n.txt | tail -1); fz=$(grep -cE '^FEHLER|Error:' $T/e2e-$n.txt)
  # Ein Test ohne Ergebniszeile ist nicht gelaufen (abgestürzt, Zeitüberschreitung, falsche Aufrufe): das zählt als Fehler, nicht als „0 Fehlerzeilen“
  if [ -z "$zeile" ]; then fz=$((fz + 1)); zeile="KEINE ERGEBNISZEILE (Test nicht gelaufen oder abgebrochen)"; fi
  case "$zeile" in *", 0 Fehler"*) ;; *Fehler*) fz=$((fz + 1));; esac
  [ "$fz" -gt 0 ] && FEHLERLAEUFE=$((FEHLERLAEUFE + 1))
  echo "$n: $zeile $fz Fehlerzeilen"
}
run start $T/vc-st/A_jumprun $T/vc-st/B_jumprun $T/vc-st/zielordner
run editor $T/vc-e2e-proj2
run auswahlfarbe $T/vc-auswahl
run tooltips $T/vc-tip
run befehle $T/vc-bef
run lsp $T/vc-lsp
run befehlshilfe $T/vc-bhi
VC_TEST_FAKE_EMU=6 run bau $T/vc-bau
run layout $T/vc-lay
run kopf $T/vc-lay
run rand $T/vc-rand
run ablage $T/vc-ablb $T/vc-abla
run dialoge $T/vc-lay
rm -rf $T/vc-zd $T/vc-zdb; cp -R ../testdata/beispiele/c64/sprite_demo $T/vc-zd; cp -R ../examples/c64/hello_basic $T/vc-zdb
run zoomdialoge $T/vc-zd $T/vc-zdb   # Dialoge und Überlagerungen bei Zoom im Fenster (dev#100)
run split $T/vc-split
run sitzung $T/vc-sitz/jumprun $T/vc-home
rm -rf $T/vc-sd $T/vc-sd-q $T/vc-sd-r; cp -R ../examples/c64/jumprun $T/vc-sd
run startdatei $T/vc-sd $T/vc-sd-q $T/vc-sd-r   # Projekt öffnen zeigt Start-Programm, sonst zuletzt geöffnete, sonst erste Quelldatei
rm -f $T/vc-home/.config/vintagecoder/scratch.json   # der Sitzungstest lässt gesicherte Reiter zurück: sie würden den folgenden Tests die Wiederherstellen-Frage zeigen
run disk $T/vc-disk/proj
run sprite $T/vc-spr
run spritefarbe $T/vc-sprf
rm -rf $T/vc-zs; cp -R ../testdata/beispiele/c64/sprite_demo $T/vc-zs; cp ../testdata/beispiele/c64/gfx_demo/graphics/font.vcchar $T/vc-zs/graphics/font.vcchar   # eigene frische Kopie: vc-spr hat e2e-sprite vorher verändert
run zeichensatz $T/vc-zs
run palette $T/vc-pal
run farbfeld $T/vc-ff/gfx $T/vc-ff/pal
run kacheln $T/vc-kach
run bildschirm $T/vc-bild
run karten $T/vc-karten
run include $T/vc-inc
run markdown $T/vc-md
run rueckfragen $T/vc-rfr
VC_E2E_LANG=en run en $T/vc-en $T/vc-en2 $T/vc-enneu $T/vc-en3 $T/vc-en4 $T/vc-en5   # englische Oberfläche: Beschriftungen aus dem Katalog
run tracker $T/vc-trk $T/vc-trk-a
run debug $T/vc-dbg
run debugkopf $T/vc-dbk
run verdeckt vice $T/vc-verd   # nichts unter der Statuszeile (dev#92); das Gerät ohne Register prüft zusätzlich e2e-verdeckt.sh
run daten $T/vc-dat
run register $T/vc-reg $T/vc-reg-a $T/vc-reg-p4 $T/vc-reg-m65 $T/vc-reg-pet
run einstellungen $T/vc-konfig
# Einrichtungsassistent (E12.3): eigener Kernstart ohne Einstellungen, ohne VC_NO_WIZARD
stoppe; sleep 1; rm -rf $T/vc-wiz-home $T/vc-wiz-proj; mkdir -p $T/vc-wiz-home $T/vc-wiz-proj
(cd .. && HOME=$T/vc-wiz-home VC_TESTBRIDGE=$BR VC_TEST_NO_SPAWN=1 VC_NO_SAVE=1 nohup target/debug/vintagecoder > $T/app.txt 2>&1 &)
sleep 7
run assistent $T/vc-wiz-home $T/vc-wiz-proj
# Erststart-Fehlerauftrag: frischer Start, „Später“, Karte „Einrichtung starten“, Rückgängig setzt wizard.json zurück, Start ohne Projekt = Startseite
stoppe; sleep 1; rm -rf $T/vc-es $T/vc-esb $T/vc-esp; mkdir -p $T/vc-es; cp -R ../examples/c64/jumprun $T/vc-esp
(cd .. && HOME=$T/vc-es VC_TESTBRIDGE=$BR VC_TEST_NO_SPAWN=1 VC_NO_SAVE=1 nohup target/debug/vintagecoder > $T/app.txt 2>&1 &)
sleep 7
run erststart $T/vc-es $T/vc-esb $T/vc-esp
# Haltepunkte über Neustart: eigener Kernstart (Sitzungsdatei im eigenen HOME)
stoppe; sleep 1; rm -rf $T/vc-hp $T/vc-hph; mkdir -p $T/vc-hph; cp -R ../examples/c64/jumprun $T/vc-hp
(cd .. && HOME=$T/vc-hph VC_NO_WIZARD=1 VC_TESTBRIDGE=$BR VC_TEST_NO_SPAWN=1 VC_NO_SAVE=1 nohup target/debug/vintagecoder > $T/app.txt 2>&1 &)
sleep 7
run haltepunkte $T/vc-hp $T/vc-hph
# Hilfe (E13): Handbuchbilder nur aus dem Zwischenspeicher (Adresse nie erreichbar)
stoppe; sleep 1; rm -rf $T/vc-hlp $T/vc-hcache $T/vc-hhome; mkdir -p $T/vc-hhome $T/vc-hcache; cp -R ../examples/c64/jumprun $T/vc-hlp
(cd .. && HOME=$T/vc-hhome VC_NO_WIZARD=1 VC_HELP_IMAGES=https://example.invalid/bilder VC_HELP_CACHE=$T/vc-hcache VC_TESTBRIDGE=$BR VC_TEST_NO_SPAWN=1 VC_NO_SAVE=1 nohup target/debug/vintagecoder > $T/app.txt 2>&1 &)
sleep 7
run hilfe $T/vc-hlp $T/vc-hcache
# Zusatzfenster (dev#116): Hilfe im eigenen Fenster (zweite Seite an der Brücke); eigener Kernstart mit leerem HOME
stoppe; sleep 1; rm -rf $T/vc-fe $T/vc-fehome; mkdir -p $T/vc-fehome; cp -R ../examples/c64/jumprun $T/vc-fe
(cd .. && HOME=$T/vc-fehome VC_NO_WIZARD=1 VC_TESTBRIDGE=$BR VC_TEST_NO_SPAWN=1 VC_NO_SAVE=1 nohup target/debug/vintagecoder > $T/app.txt 2>&1 &)
sleep 7
run fenster $T/vc-fe $T/vc-fehome
# Neustart des Kerns mit gleichem HOME: das zuletzt gelesene Hilfethema steht wieder im Hilfefenster
stoppe; sleep 1
(cd .. && HOME=$T/vc-fehome VC_NO_WIZARD=1 VC_TESTBRIDGE=$BR VC_TEST_NO_SPAWN=1 VC_NO_SAVE=1 nohup target/debug/vintagecoder > $T/app.txt 2>&1 &)
sleep 7
VC_E2E_NEUSTART=1 run fenster $T/vc-fe $T/vc-fehome
# Daten-Ansichten im eigenen Fenster (dev#116, E4): Hex, Speicher-Karte, Register-Designer; eigener Kernstart mit leerem HOME, zwei Projekte
stoppe; sleep 1; rm -rf $T/vc-daf $T/vc-daf2 $T/vc-dafhome; mkdir -p $T/vc-dafhome; cp -R ../examples/c64/jumprun $T/vc-daf; cp -R ../examples/c64/hello $T/vc-daf2; [ -d ../examples/common ] && cp -R ../examples/common $T/
(cd .. && HOME=$T/vc-dafhome VC_NO_WIZARD=1 VC_TESTBRIDGE=$BR VC_TEST_NO_SPAWN=1 VC_NO_SAVE=1 nohup target/debug/vintagecoder > $T/app.txt 2>&1 &)
sleep 7
run datenfenster $T/vc-daf $T/vc-daf2
# Neues Projekt zuletzt (braucht VC_TEST_DIR=$T/vc-np: eigener Kernstart)
stoppe; sleep 1; rm -rf $T/vc-home; mkdir -p $T/vc-home
(cd .. && HOME=$T/vc-home VC_NO_WIZARD=1 VC_TEST_DIR=$T/vc-np VC_TESTBRIDGE=$BR VC_TEST_NO_SPAWN=1 VC_NO_SAVE=1 nohup target/debug/vintagecoder > $T/app.txt 2>&1 &)
sleep 6
run ablegen $T/vc-abl $T/vc-abl-ext $T/vc-disk/pick.d64
run projekt $T/vc-proj
run programm $T/vc-pgm
run struktur $T/vc-str
run editoren $T/vc-edi
run neuprojekt $T/vc-np
# ROM-Import (E12): eigener Kernstart mit eigenem ROM-Ordner und festen Auswahldateien
stoppe; sleep 1; rm -rf $T/vc-rh $T/vc-rom-src $T/vc-rom-d; mkdir -p $T/vc-rh $T/vc-rom-src $T/vc-rom-d
(cd .. && HOME=$T/vc-rh VC_ROMS=$T/vc-rom-d VC_NO_WIZARD=1 VC_TEST_ROM_PICK="$T/vc-rom-src/zz.bin|$T/vc-rom-src/pack.zip" VC_TESTBRIDGE=$BR VC_TEST_NO_SPAWN=1 VC_NO_SAVE=1 nohup target/debug/vintagecoder > $T/app.txt 2>&1 &)
sleep 6
run roms $T/vc-rom-src $T/vc-rom-d
# Emulator-Installation (E12.2b): Attrappe aus lokaler Zip-Datei, VC_EMU_DIR im Temp-Ordner, nie echtes Netz
stoppe; sleep 1; rm -rf $T/vc-emu $T/vc-fake $T/vc-eh; mkdir -p $T/vc-emu $T/vc-fake $T/vc-eh
# Attrappe als tar.gz (nicht ZIP): `tar -xf` packt unter Linux (GNU tar) kein ZIP aus, und die Linux-Pakete des Katalogs sind `file` oder `tar.gz`; die Prüfsumme mit Python (shasum fehlt auf schlanken Linux-Images)
python3 -c "import tarfile, io; t=tarfile.open('$T/vc-fake/fake.tar.gz','w:gz'); b=b'#!/bin/sh\\necho fake\\n'; i=tarfile.TarInfo('atari800'); i.size=len(b); i.mode=0o755; t.addfile(i, io.BytesIO(b)); t.close()"
SHA=$(python3 -c "import hashlib,sys; print(hashlib.sha256(open(sys.argv[1],'rb').read()).hexdigest())" $T/vc-fake/fake.tar.gz)
(cd .. && HOME=$T/vc-eh VC_EMU_DIR=$T/vc-emu VC_NO_WIZARD=1 VC_TEST_EMU_PKG="atari800|9.9.9|file://$T/vc-fake/fake.tar.gz|$SHA|tar.gz|atari800" VC_TESTBRIDGE=$BR VC_TEST_NO_SPAWN=1 VC_NO_SAVE=1 nohup target/debug/vintagecoder > $T/app.txt 2>&1 &)
sleep 6
run emuinstall $T/vc-emu $T/vc-fake
stoppe
# Registry (R0): zweite App mit Erweiterungspaket (VC_EXTENSIONS_DEV) und Release-Auswahl (VC_RELEASE); die erste App wird dafür beendet
stoppe; sleep 1
rm -rf $T/vc-reg $T/vc-reg-proj $T/vc-reg-home; mkdir -p $T/vc-reg/autor.demo $T/vc-reg/kaputt $T/vc-reg/falsch $T/vc-reg-home
printf '{"id":"autor.demo","version":"1.2.3","name":"Demo","commands":[{"id":"hallo","title":{"de":"Hallo sagen","en":"Say hello"},"needs":"none"},{"id":"sprite_nur","title":{"en":"Sprite only"},"feature":"sprite"},{"id":"ohne_titel"}]}' > $T/vc-reg/autor.demo/extension.json
mkdir -p $T/vc-reg/autor.demo/examples/c64/demobsp $T/vc-reg/autor.demo/data/templates; printf '{"project":{"name":"Demo-Beispiel","description":"aus dem Paket"}}' > $T/vc-reg/autor.demo/examples/c64/demobsp/demobsp.vcprj; printf '{"structures":[{"id":"demo-struktur","name":"Demo-Struktur","description":"aus dem Paket","dirs":["x"],"layout":{},"roles":{}}]}' > $T/vc-reg/autor.demo/data/templates/structures.json
echo '{ kein json' > $T/vc-reg/kaputt/extension.json; printf '{"id":"anders","version":"1"}' > $T/vc-reg/falsch/extension.json
printf '{"format":1,"studios":["tracker","disk"]}' > $T/vc-reg-release.json
cp -R ../examples/c64/jumprun $T/vc-reg-proj
(cd .. && HOME=$T/vc-reg-home VC_NO_WIZARD=1 VC_EXTENSIONS_DEV=$T/vc-reg VC_RELEASE=$T/vc-reg-release.json VC_TESTBRIDGE=$BR VC_TEST_NO_SPAWN=1 VC_NO_SAVE=1 nohup target/debug/vintagecoder $T/vc-reg-proj --open hal_c64.asm --view disk > $T/app-reg.txt 2>&1 &)
sleep 6
run registry $T/vc-reg-proj
stoppe
# BASIC: Projekt-Einstellungen/Build (e2e-basic) und Umwandeln im Editor (e2e-basicconv); je eine Projektkopie, eigener Kernstart
for t in basic basicconv; do
  stoppe; sleep 1; rm -rf $T/vc-$t-proj $T/vc-$t-home; mkdir -p $T/vc-$t-home; cp -R ../examples/c64/hello_basic $T/vc-$t-proj
  (cd .. && HOME=$T/vc-$t-home VC_NO_WIZARD=1 VC_TESTBRIDGE=$BR VC_TEST_NO_SPAWN=1 VC_NO_SAVE=1 nohup target/debug/vintagecoder > $T/app-$t.txt 2>&1 &)
  sleep 6
  VC_SPRITE="$PWD/../testdata/beispiele/c64/sprite_demo/graphics/hero.vcsprite" run $t $T/vc-$t-proj
done
# Projektpaket (.vcpack) und „ROMs im Projekt“: eigener Kernstart mit festen Auswahlpfaden, nur erfundene ROM-Dateien
stoppe; sleep 1; rm -rf $T/vc-pk $T/vc-pk-home $T/vc-pk-proj; mkdir -p $T/vc-pk/src $T/vc-pk/out $T/vc-pk/ziel $T/vc-pk-home; cp -R ../examples/c64/jumprun $T/vc-pk-proj
(cd .. && HOME=$T/vc-pk-home VC_NO_WIZARD=1 VC_TEST_PAKET_OUT=$T/vc-pk/out/jumprun.vcpack VC_TEST_PAKET=$T/vc-pk/out/jumprun.vcpack VC_TEST_DIR=$T/vc-pk/ziel VC_TEST_PROJROM_PICK="$T/vc-pk/src/kernal.rom|$T/vc-pk/src/notiz.bin" VC_TESTBRIDGE=$BR VC_TEST_NO_SPAWN=1 VC_NO_SAVE=1 nohup target/debug/vintagecoder > $T/app-paket.txt 2>&1 &)
sleep 6
run paket $T/vc-pk-proj $T/vc-pk
stoppe
echo "Läufe mit Fehlern: $FEHLERLAEUFE"; [ "$FEHLERLAEUFE" -eq 0 ]
