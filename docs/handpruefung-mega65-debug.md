# Handprüfung: Debuggen am echten MEGA65 über USB (für die Windows-Sitzung)

Stand 2026-12-03. Ergänzt `docs/handpruefung-mega65-usb.md`. Vorbereitet war alles nur gegen eine Attrappe;
am 2026-12-07/08 lief das Debuggen am Gerät (Windows-Sitzung). Offen unten: „Bekannt und offen“.

## Regeln

- Jede Stufe nur auf Wort des Inhabers; ab Stufe 2 muss er am Gerät sein (Reset, notfalls Aus- und Einschalten).
- **Ausgeschlossen:** Flashen, Core- oder ROM-Wechsel, Core-Plätze, `$D6CF`, der Befehl `!`, SD-Zugriffe, `mega65_ftp`, `etherload`.
- **Beim ersten Fehlschlag anhalten**, Ausgabe sichern, berichten. Nicht wiederholen, nicht abwandeln.
- Vor jedem Schritt: Gerät zeigt `READY.` im MEGA65-Modus, kein Dateihelfer läuft, M65Connect, `m65`, IDE und Terminals sind zu.
- Nach jedem Schritt ab Stufe 2 das Gerät zurücksetzen (die Testschleife läuft mit gesperrten Interrupts weiter).

## Bekannt und offen

Am Gerät bestanden: `t1`, Einzelschritt (Leerzeile), `t0`, `r`, `M`, `s` (physisch), `g`, Laden und Starten (auch aus der IDE, am 2026-12-07).
Aus den Mitschnitten vom 2026-11-29: `be183` (ohne Leerzeichen) hielt die Maschine an, der PC stand **nach** dem Befehl am Haltepunkt
(`$E186`); fortgesetzt wurde mit `t0`; ein `b` ohne Adresse ging dem Weiterlaufen voraus.
Nie gesendet: `b <adr>` **mit** Leerzeichen (so sendet es die IDE), `b ffff` (so nimmt die IDE den Haltepunkt zurück), `s` an `777xxxx`
unterhalb `$2000` mit Rücklesen, Einzelschritte nach `g`.

Der Monitor-Quelltext lag bei der Vorbereitung nicht lokal vor.

## CPU-Sicht `777xxxx`: Folgen laut Code

| Stelle | Verhalten | Folge |
|---|---|---|
| Speicheransicht, Disassembler, Stack, Beobachten-Ausdrücke, Chip-Fenster, Momentaufnahme | lesen `M 777xxxx` | zeigen, was die CPU **im Moment des Halts** sieht. Beim Halt in BASIC/KERNAL steht ab `$2000` ROM statt Programm. Messpunkt (Stufe 1, 4) |
| Laden und Start (IDE) | physisch (`000xxxx`) | am Gerät bestanden, auch aus der IDE |
| Haltepunkt `b` | 16-Bit-Adresse des PC | vermutlich auch ROM-Code an derselben Adresse: `RUN` läuft durch ROM in `$2000`-`$7FFF`, ein Haltepunkt im Programm ab `$2001` kann dort zu früh auslösen. Messpunkt (Stufe 4) |
| Schreib-Beobachtung | vergleicht `M 777xxxx` nach jedem Schritt | wechselt die Belegung (Interrupt, ROM-Aufruf), kann ein Treffer gemeldet werden, ohne dass geschrieben wurde. Messpunkt |
| Testläufer mit Fallen auf der Hardware | `write_mem` schreibt `s 777xxxx` ohne Rücklesen | in verdeckten Bereichen ohne Wirkung und ohne Fehlermeldung (am Gerät bei `READY.` gesehen). Nicht Teil dieses Plans, offen |

Gemessen: Beim laufenden `hello` stand `MAPH=8300 MAPL=E000` (Versatz 0), bei `READY.` `B300 E300`.

## Behoben (ohne Gerät belegt, mit Tests)

- Beim Schließen der Verbindung blieb ein gesetzter Haltepunkt im Gerät; es konnte später stehen bleiben. Jetzt: `b ffff`, `t0`.
- Der Monitor hat nur einen Haltepunkt. „Schritt über“ und „bis hierher laufen“ verdrängten den Haltepunkt des Benutzers endgültig;
  er wird jetzt wieder gesetzt.

## Bekannte Grenzen, nicht geändert (Entscheidung nach den Messungen)

- Mehrere Haltepunkte werden angezeigt, wirksam ist nur der zuletzt gesetzte (beim Debug-Start in beliebiger Reihenfolge): **nur einen setzen**.
- **Am Gerät gemessen (2026-12-07):** Die Hardware hält **vor** dem Befehl am Haltepunkt (PC = Adresse), Xemu erst danach. Der
  Adapter erkennt beides; `t0` allein führt von dort nur diesen Befehl aus und hält wieder; „Weiter“ macht deshalb erst einen Einzelschritt, dann `t0`. Bei `jmp` hält die Hardware erst am Sprungziel; der Adapter erkennt das bei `jmp`, `jsr` und kurzen Verzweigungen, nicht bei `rts` und `jmp ()`.
- Umgekehrt kann eine kurze laufende Schleife zufällig zweimal denselben PC liefern und als Halt gelten.
- Schreib-Beobachtung: ein Befehl je Abfrage (`""` und `M`, zusammen etwa 60 ms): rund 15 Befehle je Sekunde.

## Bau (Windows)

Auf dem Rechner mit dem Repository (ZIP erst auf Wort weitergeben):

```bash
git archive --format=zip -o vc-m65-debug.zip claude/mega65-usb-0-4-0-848258
```

Unter Windows in einem leeren Ordner entpacken. Tests nie mit dem echten Benutzerprofil; in PowerShell:

```powershell
$env:CARGO_HOME="$env:USERPROFILE\.cargo"; $env:RUSTUP_HOME="$env:USERPROFILE\.rustup"
New-Item -ItemType Directory -Force testprofil, berichte
$echt=@($env:USERPROFILE,$env:APPDATA,$env:LOCALAPPDATA)
$env:HOME="$PWD\testprofil"; $env:USERPROFILE=$env:HOME; $env:APPDATA="$env:HOME\appdata"; $env:LOCALAPPDATA="$env:HOME\local"
cargo test -p vc-emu --lib
cargo build --release -p vc-emu --example m65probe
cargo build --release -p vc-cli
$env:USERPROFILE,$env:APPDATA,$env:LOCALAPPDATA=$echt
target\release\vcc.exe asm examples\mega65\hello\hello.asm --target mega65 --cpu 45gs02 -o hello.prg
```

Die Ausgaben jedes Schritts vollständig sichern (`cmd /c` vermeidet die Fehlerobjekte von PowerShell):

```powershell
cmd /c "target\release\examples\m65probe.exe COM5 sicht 2001 > berichte\d1-sicht.log 2>&1"; $LASTEXITCODE
```

Jede Zeile an den Monitor endet mit CR. Jeder Aufruf beginnt mit `r`. `>>` gesendet, `<<` empfangen.

**Testprogramm** (im Prüfprogramm eingebaut, ab `$1800`, Zähler `$1900`; dass beide Bereiche frei sind, ist nicht belegt, `$1800` lief):

```
1800  78        sei
1801  A9 00     lda #$00
1803  8D 00 19  sta $1900
1806  EE 00 19  inc $1900     ; Schleife
1809  AD 00 19  lda $1900
180C  8D 20 D0  sta $d020
180F  4C 06 18  jmp $1806
```

Ladezeilen („LADEN“): `t1`, `r`, `s 0001800 78 a9 00 8d 00 19 ee 00 19 ad 00 19 8d 20 d0 4c`, `s 0001810 06 18`.
„PRÜFEN“: nach 300 ms `r`, `M 7771900`, nach 100 ms `r`, `M 7771900` (angehalten = PC und Zähler gleich).
„ERKENNEN“: wie die IDE wiederholt `r`, bei passendem PC nach 15 ms noch ein `r`.

**Abbruch:** Das Prüfprogramm bricht selbst ab und sendet beim Beenden `b ffff` (falls ein Haltepunkt gesetzt ist) und `t0`.
Wurde es von Hand abgebrochen: einmal `m65probe COM5 frei` (`r`, `b ffff`, `t0`, `r`), nur auf Wort. Antwortet der Monitor nicht:
nichts mehr senden, Inhaber schaltet aus und ein.

## Stufe 1: Sicht vergleichen (nur lesen, kurz anhalten)

`m65probe COM5 sicht 2001`, danach `sicht 1800`

Gesendet: `r`, `r`, `M 7772001`, `M 0002001`, `t1`, `r`, `M 7772001`, `M 0002001`, `t0`

Testprogramm: keines. Erwartet bei `READY.`: `$2001` „VERSCHIEDEN“ (ROM gegen RAM), `$1800` „gleich“; `MAPL` notieren.
Risiko: gering (`t1`/`t0` bekannt; einmal blieb früher nach `t0` eine Antwort aus).
Abbruch: fehlende Antwort, `$1800` verschieden.

## Stufe 2: ein Byte über die CPU-Sicht schreiben

`m65probe COM5 schreibsicht`

Gesendet: `r`, `t1`, `M 0001900`, `s 7771900 5a` (`a5`, falls dort schon `5A` steht), `M 7771900`, `M 0001900`, `s 0001900 <alt>`, `M 0001900`, `t0`

Erwartet: beide Sichten zeigen den neuen Wert, danach den alten. Risiko: gering (1 Byte, wird wiederhergestellt).
Abbruch: jede Zeile mit `FEHLER`.

## Stufe 3a: Haltepunkt, weiter bis Haltepunkt, Einzelschritt

`m65probe COM5 haltepunkt`

Gesendet: LADEN, `b 1809`, `g 1800`, `t0`, PRÜFEN, ERKENNEN, `r`, Leerzeile, `t0`, PRÜFEN, ERKENNEN, dreimal (Leerzeile, `r`),
`b ffff`, `t0`, PRÜFEN

Erwartet: erster Halt PC `$1809`, Zähler 1; nach „Weiter“ `$1809`, Zähler 2; Schritte `$180C`, `$180F`, `$1806`; danach läuft die
Schleife (Rahmenfarbe wechselt). Risiko: mittel (`b` in dieser Schreibweise und `b ffff` neu).
Abbruch: jede `FEHLER`-Zeile. Läufe 2026-12-07: Halt bei `$1809` (vor dem Befehl), Zähler 1; `t0` allein von dort führte nur `lda` aus und hielt bei `$180C`. Dritter Lauf **bestanden** („Weiter“ hält bei `$1809` mit Zähler 2, Schritte und `b ffff` wie erwartet).

## Stufe 3b: Haltepunkt auf `jmp` (nur nach bestandener 3a)

`m65probe COM5 sprung`

Gesendet: LADEN, `b 180f`, `g 1800`, `t0`, PRÜFEN, ERKENNEN (1 s), `b ffff`, `t1`, `t0`

Erwartet: Maschine steht mit PC `$1806` (der `jmp` ist ausgeführt), Zähler 1; „der Adapter erkennt den Halt: ja“.
Risiko: mittel. Abbruch: Maschine steht nicht. Erster Lauf 2026-12-07: Halt bei `$1806`, Adapter erkannte ihn noch nicht (nachgebessert). Zweiter Lauf **bestanden**.

## Stufe 3c: Schreib-Beobachtung (nur nach bestandener 3a)

`m65probe COM5 beobachtung`

Gesendet: LADEN, `s 0001900 55`, `M 7771900`, `g 1800`, dann je Befehl `\r` und `M 7771900` bis zur Änderung (3 Schritte), `r`, `M 7771900`,
weiter `\r`, `M 7771900` (1 Schritt), `r`, `M 7771900`, `t0`

Erwartet: Treffer 1 PC `$1806`, Wert `00`; Treffer 2 PC `$1809`, Wert `01`; Dauer je Treffer notieren.
Risiko: mittel (erstmals Einzelschritt nach `g` ohne `t0`). Abbruch: `FEHLER`, kein Treffer nach 10 s.
Läufe 2026-12-07: erster abgebrochen (Gerät stand nicht bei `READY.`), zweiter **bestanden**; rund 5 s je Befehl (Treffer nach 16,3 s und 4,9 s), zu klären.

## Stufe 4: Programm ab `$2001` mit Haltepunkt (wie die IDE)

`m65probe COM5 programm-haltepunkt hello.prg 2027`

Gesendet: `r`, `t1`, `s 0002001 …` (wie Schritt 8 im USB-Plan), `s 0000082 ad 20`, `b 2027`, `s 00002b0 52 55 4e 3a 0d`,
`s 00000d0 05`, `t0`, ERKENNEN (bis 5 s), `r`, `M 7772020`, `M 0002020`, `b ffff`, `t0`

Testprogramm: `hello`; `$2027` ist `lda #$00` nach der Begrüßung und vor den Streifen. Die Datei hat 174 Bytes (sonst anhalten und die
Adresse neu bestimmen).
Erwartet im Idealfall: Halt mit PC `$2027`, beide Sichten „gleich“, Begrüßung zu sehen, Rahmen noch ohne Streifen, nach `t0` Streifen.
Möglich und zu notieren: Halt schon im ROM (Sichten „VERSCHIEDEN“, noch keine Begrüßung); oder Zeitablauf (Halt an einer nicht erkannten Stelle).
Risiko: mittel bis hoch (BASIC wird im ROM angehalten; Reset kann nötig sein). Abbruch: jede `FEHLER`-Zeile.
Lauf 2026-12-07 **bestanden**: kein Halt im ROM; Halt bei `$2029` (hier nach dem Befehl), Sichten gleich (`MAPH=8300 MAPL=E000`).

## Stufe 5: IDE-Debugsitzung (nur nach bestandenen Stufen 3a und 4)

IDE aus demselben Stand mit eingebetteter Oberfläche (`custom-protocol`), eigenes Testprofil, vorher aus der Konsole mit
`$env:VC_M65_LOG="<absoluter Pfad>\d5-m65.log"` starten (keine Umleitung der Fehlerausgabe). Projekt `examples\mega65\hello`,
Startziel MEGA65 USB `COM5`. **Genau ein Haltepunkt** auf der ersten Zeile `lda #$00` nach `mega65_enable_vic4` (`$2027`), keine Beobachtung.

Einzeln, jeweils auf Wort:

1. Debuggen starten. Gesendet: `r`, `t1`, Programmzeilen, `s 0000082 ad 20`, `b 2027`, `s 00002b0 52 55 4e 3a 0d`, `s 00000d0 05`, `t0`,
   dann laufend `r`. Erwartet: Halt, Zeile markiert (PC `$2027` oder `$2029`, also diese oder die folgende Zeile).
2. Beim Halt: Register, Disassembler, Speicher `$2001` und `$D020` ansehen. Gesendet: nur `r` und `M 777xxxx`.
3. „Schritt hinein“ einmal. Gesendet: `\r`, `r`, `M 777xxxx`.
4. „Weiter“, dann „Pause“. Gesendet: `t0`, `r` …, `t1`.
5. Sitzung beenden. Gesendet: `b ffff`, `t0` (am Ende des Protokolls prüfen). Danach muss die Maschine weiterlaufen.
6. Nur wenn 1 bis 5 bestanden: neue Sitzung ohne Haltepunkt, „Pause“, Beobachtung Schreiben auf `$D020` anlegen, „Weiter“.
   Gesendet: `M 777d020`, dann `\r` und `M 777d020` je Schritt. Erwartung offen (Messpunkt); nach höchstens 30 s „Pause“.

Lauf 2026-12-07: Schritt 1 **bestanden** (Halt `$2029`, Zeile 42, Register, Disassembler, Speicher). Schritte 2 bis 5 laut Inhaber
ausprobiert und in Ordnung (ohne Foto oder Mitschnitt). Schritt 6 (Beobachtung auf `$D020`) **bestanden am 2026-12-09** (Mac, USB, `hello`, Stand 89d53f52 mit Protokoll): Die Art „Schreiben“ wird im Bereich **Haltepunkte** angelegt (nicht unter **Beobachten**, das ist nur die Wertanzeige eines Ausdrucks). Nach „Weiter“ meldete die IDE den Treffer in unter einer Sekunde; im Mitschnitt kostet ein Einzelschritt samt `M` rund 20 bis 50 ms (unter Windows am 2026-12-07 waren es etwa 5 s je Befehl, dort ungeklärt). Der frühere „unbelegte Hänger“ war vermutlich dieselbe Verwechslung (Ausdruck statt Schreib-Haltepunkt): „Weiter“ ohne Schreib-Haltepunkt läuft frei weiter. Ein erster Versuch mit
`VC_M65_LOG=1` und umgeleiteter Fehlerausgabe blieb hängen (vermutlich blockierte die Umleitung); für Mitschnitte den Dateipfad nehmen.

„Schritt über“, „Raus“ und die Testläufe auf der Hardware gehören nicht zu diesem Plan.
Risiko: mittel bis hoch. Abbruch: Fehlermeldung in der IDE, Anzeige und Gerät widersprechen sich, keine Antwort.
