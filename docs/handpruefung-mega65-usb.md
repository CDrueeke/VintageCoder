# Handprüfung: MEGA65 über USB (für die Windows-Sitzung)

Stand 2026-12-03. Die Tests laufen gegen eine Attrappe mit mitgeschnittenen Antworten.

Am Gerät bisher (Windows, Monitor `release-0.97,20250919.07,03b24c6`, Stand `39d2489a`):

| Schritt | Ergebnis |
|---|---|
| 1 lesen | gelungen, jede Zeile beantwortet; `M7772001` und `M 7772001` gleich; Meldung bei `COM99` richtig. Belegter Port siehe unten; offen: „Verbindung testen“ in der IDE |
| 2 zeilen | geschrieben und gleich zurückgelesen; Wiederherstellung quittiert, **aber nicht zurückgelesen** (alter Programmstand). Alte Bytes `$50000`: `01 08 0B 08 13 02 9E 32 30 36 31 00 00 00 A5 01` |
| 3 schnell | 16 / 256 / 4096 / 40960 Byte ohne Abweichung, 40 KB in 479 ms (zweimal) |
| 4 halt, 5 start `$1800` | gelungen (Rahmen rot) |
| 6 IDE „Starten“ | **fehlgeschlagen** (Stand `a90f069e`): alles quittiert, nichts gestartet. Ursache: Laden und `g` über die CPU-Sicht, dort liegt bei `READY.` ab `$2000` das ROM (`MAPL=E300`). Behoben in `06f134d0`, am Gerät bestätigt durch Schritt 8 |
| 8 hello ab `$2001` (Stand `76e23e69`, ROM V920413) | `$2001` beginnt mit `0B 20 0A 00 9E 38 32 30 35`, Bildschirm zeigt `RUN:`, CPU danach bei `PC=$203E` (hello-Schleife), gestartet. Roter Rahmen: vom Inhaber am Gerät gesehen und bestätigt (2026-12-09). Gerät lief danach in hello, vom Inhaber zurückgesetzt |
| belegter Port | Exit 1 nach 306 ms, Meldung „COM5: Schnittstelle ist belegt. …“, keine `>>`-Zeile; danach `lesen` wieder normal |
| `klein ffd7110` | gesendet `mffd7110\r`, empfangen `:0FFD7110:5051920912260400BD00000000069121` |
| FASTLOAD `VC_M65_FASTLOAD=1 start hello.prg` | gesendet `l2001 203e` + 61 Byte roh; Kontrolle `M 0002001` gleich dem Programm; danach `RUN:` auf dem Schirm, CPU in `BRA $203C`: gestartet |
| `rot.prg` (`$1800`) | `s 0001800 a9 02 8d 20 d0 4c 05 18`, `g 1800`, `t0` quittiert; danach `PC=$1805` (JMP), `A=02`; roter Rahmen vom Inhaber bestätigt, Gerät zurückgesetzt |

Noch nicht am Gerät (brauchen die IDE-Oberfläche): IDE „Starten“ (zweimal), IDE „nur laden“, IDE „Verbindung testen“. Bericht: `Y:\release-eingang\0.4.0-vorab\mega65-usb\berichte-76e23e69\BERICHT.md`.

Regeln: **jeder Schritt erst auf Wort des Inhabers**, vorher die Bytes unten nennen. Nie flashen, keine Core-/ROM-Wechsel, keine Core-Plätze,
nie `$D6CF`, kein SD-Zugriff, nicht den Befehl `!`. Nach einem Fehlschlag anhalten und berichten, nicht auf eigene Faust weiterprobieren.
Hängt der Monitor, hilft nur Aus- und Einschalten durch den Inhaber: er muss ab Schritt 3 am Gerät sein.

## Bau

Auf einem Rechner mit dem Repository (die ZIP-Datei erst auf Wort weitergeben):

```bash
git archive --format=zip -o vc-m65.zip claude/mega65-usb-0-4-0-848258
```

Unter Windows in einem leeren Ordner entpacken, dann:

```bash
cargo test -p vc-emu --lib
```

```bash
cargo build --release -p vc-emu --example m65probe
```

Programm: `target\release\examples\m65probe.exe`. M65Connect, `m65` und Terminals schließen.
Jede Zeile endet mit CR (`\r`, 0x0D). Das Programm zeigt alles Gesendete (`>>`) und Empfangene (`<<`); die Ausgabe bitte vollständig sichern.
Jeder Aufruf beginnt mit `r\r` (Register lesen). Beim Öffnen werden DTR und RTS gesetzt (wie bei den früheren Messungen mit pyserial).

## Schritt 1: nur lesen

`m65probe COM5 lesen`

Gesendet: `r\r`, `?\r`, `r\r`, `m0801\r`, `mffd3020\r`, `M7772001\r`, `M 7772001\r`

Risiko: sehr gering (nur Lesebefehle; bis auf `M 7772001` mit Leerzeichen schon früher so oder ähnlich gesendet).
Erwartet: Antworten mit Prompt `.`, beide `M`-Antworten gleich.

Zusätzlich ohne weitere Bytes an den Monitor: Meldung bei falschem Port (`m65probe COM99 lesen`) und bei belegtem Port
(zweites Programm hält COM5 offen). Danach in der IDE „Verbindung testen“ (USB, `COM5`): sendet nur `r\r`.

## Schritt 2: zeilenweise schreiben (16 Byte, Bank 5)

`m65probe COM5 zeilen`

Gesendet: `r\r`, `M50000\r`, `s50000 a0 a1 a2 a3 a4 a5 a6 a7 a8 a9 aa ab ac ad ae af\r`, `M50000\r`, `s50000 <alte 16 Bytes>\r`, `M50000\r`

Erwartet: „zeilenweise: gleich“ und „wiederhergestellt: gleich“ (256 Byte vorher und nachher), Rückgabewert 0.

Wiederholung mit neuem Bau: Wurde das Gerät seit dem ersten Lauf nicht zurückgesetzt oder ausgeschaltet, muss schon die erste
`M50000`-Antwort die alten Bytes aus der Tabelle zeigen; das belegt dann auch die damalige Wiederherstellung.

Risiko: gering. Schreibt 16 Byte in Chip-RAM `$50000` und stellt sie wieder her; dort wurde früher schon geschrieben.

## Schritt 3: binäres Laden `l` (neu, ungeprüft)

Nacheinander, jede Größe einzeln auf Wort, nur nach „abweichende Bytes: 0“ weiter:

`m65probe COM5 schnell 16`, dann `schnell 256`, `schnell 4096`, `schnell 40960`

Gesendet bei 16: `r\r`, `l50000 10\r`, nach dem Echo 16 Rohbytes (`(i*7 + i/256) mod 256`, also `00 07 0e 15 …`), dann `M50000\r`.
Größere Läufe: Blöcke zu höchstens 4096 Byte (`l50000 1000\r`, `l51000 2000\r`, …), zurückgelesen mit `M<adresse>\r` je 256 Byte.

Risiko: **mittel bis hoch**. Syntax nur aus dem Quelltext (`mega65-core/src/monitor/monitor.a65`, Zweig `development`, nicht der Stand
des Geräte-Cores): Start 28 Bit, Ende ausschließlich und nur 16 Bit, danach Rohdaten ohne Flusskontrolle und ohne Zeitgrenze.
Gehen Bytes verloren oder verhält sich der Core anders, wartet der Monitor endlos (Aus-/Einschalten) oder liest Rohbytes als Befehle.
Der Testinhalt überschreibt bis zu 40 KB in Bank 5 (`$50000`–`$59FFF`) ohne Wiederherstellung; danach das Gerät neu starten.
Bank 5 war beim Lauf von Schritt 2 nicht leer: vorher klären, dass dort nichts Benötigtes liegt.

## Schritt 4: anhalten, Einzelschritt, fortsetzen

`m65probe COM5 halt`

Gesendet: `r\r`, `t1\r`, `r\r`, `\r` (Leerzeile = Einzelschritt), `r\r`, `t0\r`, `r\r`

Risiko: gering bis mittel; alle Befehle wurden früher gesendet. Nach `t0` blieb damals einmal eine Antwort aus (Ursache unbekannt).

## Schritt 5: Programm laden und starten

Testdatei erzeugen (PowerShell): Rahmenfarbe auf Rot, dann Endlosschleife, ab `$1800`.

```bash
[IO.File]::WriteAllBytes("$PWD\rot.prg", [byte[]](0x00,0x18,0xA9,0x02,0x8D,0x20,0xD0,0x4C,0x05,0x18))
```

Gerät steht in BASIC (`READY.`). `m65probe COM5 start rot.prg`

Gesendet: `r\r`, `t1\r`, `s 7771800 a9 02 8d 20 d0 4c 05 18\r`, `g 1800\r`, `t0\r`

Risiko: mittel. Erstmals Schreiben in die CPU-Sicht (`777xxxx`) und erstmals `g` mit Adresse; ob `$1800` frei ist, ist nicht belegt.
Absturz bis zum Reset möglich, keine dauerhaften Änderungen. Erwartet: roter Rahmen.

## Schritt 6: Start aus der IDE und mit `vcc`

Ersetzt durch die Schritte 7 und 8.

## Schritt 7: erledigt durch die Wiederholung von Schritt 6

`M7772001` zeigte nach dem Schreiben unverändert das ROM (`2A 20 4C 11 …`): Die `s`-Zeilen an die ROM-Sicht wirken nicht, das ROM ist
nicht verändert. Kein eigener Test nötig. (`m65probe start hello.prg` mit Stand `a90f069e` sprang zudem an die Ladeadresse statt an den
Einsprung; ab dem neuen Stand startet es wie die IDE.)

## Schritt 8: Programm ab `$2001` starten (neu, ungeprüft)

Voraussetzung: Gerät zeigt `READY.` im MEGA65-Modus. `examples/mega65/hello` bauen, dann zuerst mit dem Prüfprogramm:

Vorher, nur lesend, der Ausgangszustand: `m65probe COM5 zeigen 2001` (gesendet `r\r`, `M0002001\r`; liest den Speicher selbst, nicht die
Sicht der CPU).

`m65probe COM5 start hello.prg`

Gesendet (`VC_M65_LOG` ist im Prüfprogramm an):

1. `r\r`, `t1\r`
2. Programm zu je 16 Byte: `s 0002001 0b 20 0a 00 9e 38 32 30 35 00 00 00 a9 47 8d 2f\r`, `s 0002011 …`, `s 0002021 …`, `s 0002031 …`
3. BASIC-Programmende: `s 0000082 <lo> <hi>\r` (`$2001` + Länge ohne die zwei Kopfbytes; bei 61 Byte `3e 20`)
4. Tastaturpuffer `RUN:` + RETURN: `s 00002b0 52 55 4e 3a 0d\r`, Anzahl: `s 00000d0 05\r`
5. `t0\r`

Erwartet: auf dem Bildschirm `RUN:`, roter Rahmen. Risiko: mittel. Physisches Schreiben nach Bank 0 ist ab `$2001` neu; die Adressen `$82`,
`$02B0`, `$D0` stammen aus unseren Symbolen zu ROM 920418 und aus dem Quelltext von `m65` (Gerät: ROM 920413). Passen sie nicht, kann BASIC
abstürzen (Reset genügt). Beweis danach, nur lesend: `m65probe COM5 zeigen 2001` muss mit `0B 20 0A 00 9E 38 32 30 35` beginnen. Stehen die Bytes dort, aber der
Rahmen ist nicht rot, liegt es am Start (`RUN`), sonst am Laden.

Danach einzeln, jeweils auf Wort und nach Zurücksetzen auf `READY.`:

- IDE „Starten“ (gleiche Bytes), dann ein zweites Mal (Schnittstelle muss wieder frei sein).
- IDE „nur laden“: wie oben ohne Punkt 4; danach `RUN` am Gerät eintippen.
- Mit `VC_M65_FASTLOAD=1`: statt Punkt 2 `l2001 <Ende>\r` + Rohbytes, Kontrolle mit `M 0002001\r`.
- `rot.prg` (`$1800`) wie Schritt 5; gesendet jetzt `r`, `t1`, `r`, `s 0001800 a9 02 8d 20 d0 4c 05 18`, `g 1800`, `t0`.

## Einzelne Register lesen (nur lesen)

`m65probe COM5 klein <Hexadresse>` sendet genau `m<Adresse 7-stellig>\r` und zeigt 16 Byte, z. B. `klein ffd3600` oder `klein ffd7110`.
Risiko: nur Lesen, aber auch 16 Byte im E/A-Bereich lesen die dortigen Register; manche haben beim Lesen Nebenwirkungen (z. B. Tastatur- oder Zufallsregister). `zeigen` liest 256 Byte und trifft entsprechend mehr Register: im E/A-Bereich `klein` bevorzugen.

## Test mit belegter Schnittstelle (kein Byte an den MEGA65)

Ziel: die Meldung „Schnittstelle ist belegt“ statt eines Hängers. Es wird nichts gesendet, auch nicht `r`.
1. PowerShell-Fenster A: `$p = New-Object System.IO.Ports.SerialPort COM5,2000000; $p.Open()` (hält COM5 offen; setzt dabei DTR, sendet keine Daten). Fenster offen lassen.
2. Zweites Fenster B: `m65probe.exe COM5 lesen`.
3. Erwartet: sofortiger Abbruch mit Meldung 'COM5: Schnittstelle ist belegt. Ein anderes Programm hält sie offen (z. B. M65Connect, m65 oder ein Terminal).' (Englisch bei englischer Sprache), Exit-Code 1, keine `>>`-Zeile.
4. Fenster A: `$p.Close()`; danach `m65probe.exe COM5 lesen` muss wieder normal lesen (Schnittstelle frei).
Optional: statt PowerShell die IDE „Verbindung testen“ öffnen und dazu `m65probe` starten. Beim Fehlerbild die Ausgabe vollständig sichern.
Risiko: gering; nur das Öffnen der Schnittstelle durch Fenster A (DTR/RTS-Änderung wie bei jedem Terminal).

## Nicht Teil dieses Plans

Haltepunkte (`b`), Beobachtung und IDE-Debugsitzung (eigener Plan: `docs/handpruefung-mega65-debug.md`), Kopieren auf die SD-Karte über USB (nicht gebaut; der Monitor selbst kann keine SD-Dateien schreiben),
macOS mit 2 Mbit/s über `stty`.

## Schritt 9: Shift + £ über USB (Fernsteuerung für Ethernet, neu, ungeprüft)

Ziel: klären, ob sich die Fernsteuerung, die der Ethernet-Weg braucht (Shift + £ am MEGA65), über USB auslösen lässt. Ausgeschlossen bleiben Flashen,
Core- oder ROM-Wechsel, `$D6CF`, SD-Zugriffe und der Befehl `!`.

`m65probe COM5 tastatur` (Standard: Shift = 15, £ = 48, die C64-Matrixnummern der Tasten; andere Nummern: `m65probe COM5 tastatur <Shift> <Taste>`)

Gesendet:

1. Lesen `M0FFD36E0` ($D6E0, Bit 4 = Fernsteuerung an; nur lesbar)
2. `s ffd3615 0f 30`: virtuelle Taste 1 und 2 gedrückt
3. nach 0,5 s `s ffd3615 7f 7f`: beide frei (`$7F` = keine Taste); das geschieht auch, wenn Schritt 2 fehlschlägt
4. Lesen `M0FFD36E0` noch einmal

Erwartet: Das Prüfprogramm zeigt `$D6E0` vorher und nachher. Wurde Shift + £ erkannt, sollte der Zustand der Fernsteuerung (Bit 4) wechseln; dann fragt der Ethernet-Weg
das Gerät nur noch ab, ob sie an ist. Wechselt nichts, stimmen entweder die Tastennummern nicht (andere ausprobieren) oder der Weg geht nicht; das ist dann
das Ergebnis. Risiko: gering, es werden nur zwei Tastenregister kurz beschrieben. Nichts wird gespeichert.
