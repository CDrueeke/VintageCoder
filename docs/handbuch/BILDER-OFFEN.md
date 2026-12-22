# Handbuchbilder: Stand

Stand 2026-12-21 (Oberfläche 0.5.0; zehn Bilder neu: herausgelöste Fenster, Zeitlupe, Register-Designer, scrollende Karte, ToDo, Syntaxfarben, Zielmenü mit Denise, DATA-Loader, Tour). Alle Bilder, auf die Handbuch und Hilfe verweisen, stammen aus der heutigen Oberfläche (`ui/` mit `crates/vc-shell`), im dunklen Farbschema, je einmal auf Deutsch (`bilder/`) und auf Englisch (`bilder/en/`).

## So entstehen die Bilder

1. Bauen: `cargo build -p vc-shell -p vc-cli --features testbridge`.
2. Aufnehmen: `zsh ui/tools/handbuchbilder.sh <Ausgabeordner> [--lang de|en] [kennung …]`. Die Szenen stehen in `ui/tools/handbuchbilder.mjs`. Der Lauf benutzt einen eigenen Benutzerordner und neutrale Pfade; nach `docs/` schreibt er nicht. Für die Debugger-Bilder mit echtem Emulator muss VICE installiert sein.
3. Übernehmen: die geprüften Bilder nach `docs/handbuch/bilder/` bzw. `bilder/en/` kopieren, Alt-Text und Unterschrift in `bilder/manifest.json` pflegen (beide Sprachen).
4. `python3 tools/bilder_einsetzen.py`, `python3 tools/hilfebilder.py` (Bilder für das Paket, braucht `cwebp`) und `python3 tools/check_bildplatzhalter.py`.

Bildbeschreibungen immer gegen das Bild prüfen, nicht aus dem Kopf schreiben.

## Offen

Kein Platzhalter im Text ist offen.

Ohne Bild und ohne Platzhalter sind die Kapitel „Projekt weitergeben“ (21), „ROM-Dateien und Emulatoren unter Linux“ (22), „Tastenkürzel, FAQ, Fehlersuche“ (23), „Stichwortverzeichnis“ (24) und „Lizenz“ (25). Sinnvoll wäre vor allem für Kapitel 21 ein Bild des Paketdialogs (neue Szene).

Im Manifest stehen weitere Einträge mit `status: offen` oder ohne Verweis im Text (Planungen früherer Fassungen) und im Ordner Bilddateien, die kein Text mehr zeigt. Sie werden nicht ausgeliefert; `check_bildplatzhalter.py --liste` führt sie auf.

Hinweis: Ohne Kennungen läuft `handbuchbilder.sh` dreimal, der dritte Lauf (Debugger mit echtem Emulator) braucht VICE; `HB_OHNE_ECHT=1` lässt ihn aus. Die Bilder dieses dritten Laufs (debug-ueberblick, live-bild, debug-register, debug-speicher, debug-beobachten, debug-bedingung, debug-momentaufnahme, debug-disassembler, debug-test-sitzung) und `mega65-hello-geraet` (Gerätefoto) wurden am 2026-12-21 nicht neu aufgenommen.
