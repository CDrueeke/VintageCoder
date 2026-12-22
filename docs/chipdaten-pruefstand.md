<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Chipdaten: Prüfstand (Register-Designer, Stufe 6)

Stand 2026-12-13, vierter Prüflauf (VIC-I) gegen veröffentlichte Quellen. Übernommen sind nur Fakten (Adresse, Bitnummer, Name, Bedeutung); Texte und Tabellen der Quellen sind nicht kopiert, es liegen keine Quelldateien im Repository.

## Quellen

| Kürzel | Quelle | Abruf |
|---|---|---|
| PRG | *Commodore 64 Programmer's Reference Guide*, 1. Auflage, 11. Druck 1984 (Scan auf archive.org, Eintrag `commodore-64-programmers-reference-guide_202205`, Seitenzahlen = Buchseiten) | ja |
| GTIA-DB | Atari, *GTIA (NTSC)*, Datenblatt CO14805 Rev. A (Kopie der Atari Historical Society, `ftp.pigwa.net/.../atari-history.com/archives/gtia.pdf`; Scan ohne Textebene, Seiten gelesen) | ja |
| ANTIC-DB | Atari, *ANTIC (NTSC)*, Datenblatt CO12296 Rev. D (Kopie ebenda, `ANTIC.PDF`; 37 von 45 Blättern, Blattnummern wie im Dokument) | ja |
| POKEY-DB | Atari, *POKEY*, Datenblatt CO12294 Rev. B (Kopie ebenda, `pokey.pdf`; derselbe Titel und dieselbe Zeichnungsnummer wie `pokey_datasheet.pdf` von arcarc.xmission.com, dessen Titelseiten gelesen sind) | ja |
| Profibuch | *Das ATARI Profibuch*, Reschke/Wiethoff, ABBUC-Ausgabe 2010 (`atarixle.ddns.net`), Speicherplan Kapitel 1.10 | ja |
| CR | *MEGA65 Chipset Reference*, *MEGA65 Book* (`assets/Bücher/MEGA65`) | Beigabe |
| pagetable.com/109 | Linkseite zu Plus/4-Dokumenten, enthält selbst keine Registertabelle | ja, ohne Registerinhalt |
| TED-DB | Commodore, *TED 7360R0 Preliminary Data Sheet* (Apr. 1983, 23 Blätter, Scan mit schlechter Textebene; Blätter 3-4, 8-9, 13-18 im Bild gelesen), von pagetable.com/109 verlinkt | ja |
| TED-HW | Commodore, *TED System Hardware Manual* (48 Seiten, von pagetable.com/109 verlinkt); Kapitel 4 durchgesehen, enthält keine Registerbeschreibung | ja, ohne Registerinhalt |
| MOS-6560/6561-DB | Commodore/MOS Technology, *6560/6561 Video Interface Chip*, Datenblatt (Stand 2/80, 18 Seiten, Scan ohne Textebene, Seiten per OCR und im Bild gelesen), laut Wikipedia-Artikel *MOS Technology VIC* bei `mdawson.net/vic20/docs/mos_6560_6561_vic.pdf` gehostet (der Link von 6502.org lieferte HTTP 404) | ja |
| VIC-Revealed | Nick Hampshire, *VIC Revealed* (Duckworth 1982), Volltext-PDF auf archive.org (`VIC_Revealed_1982_Duckworth_GB`); Registerkapitel S. 115-119, Tonkapitel S. 144, Speicherplan S. 56 (Seitenzahlen = Buchseiten); als Gegenprobe gelesen | ja |
| Funet-Chipdaten (`6560.zip`, `VIC-I.txt`) | `commodore.ca/manuals/funet/.../chipdata/index-t.html` und `index.html` liefern HTTP 403 mit einer Cloudflare-Abfrage (Bot-Erkennung, nicht umgangen); die Dateien sind deshalb nicht gelesen, keine Spiegel gesucht | nein |
| zimmers.net Plus/4-Service-Manual | nur Bilddateien zu Schaltplan und Pinbelegung der Bausteine, keine Registertabelle | ja, ohne Registerinhalt |
| sites.google.com/site/mos6561vic | Seite zum Chipaufbau (Blockschaltbild, Die-Aufnahmen), keine Registertabelle; verweist auf ein Datenblatt, das nicht zu den freigegebenen Quellen gehört | ja, ohne Registerinhalt |
| cini.classiccmp.org/systems.htm | Verbindung abgelehnt (`ECONNREFUSED`) | nein |
| retro-commodore.eu (PRG, 600 dpi) | HTTP 403 | nein; Ersatz: derselbe Titel auf archive.org (freigegebene Adresse) |
| atarimania *Atari 800XL Service Manual* (40 MB) | Abruf möglich, aber nicht gelesen: ein Servicehandbuch, das die Chipregister nicht beschreibt | nicht benötigt |

Seit 2026-12-13 sind das TED-Datenblatt und das TED-Handbuch (von pagetable.com/109 verlinkt), das MOS-6560/6561-Datenblatt (bei mdawson.net, Link aus Wikipedia), `6560.zip` und `VIC-I.txt` im Funet-Archiv und *VIC Revealed* freigegeben. TED-DB, TED-HW, MOS-6560/6561-DB und VIC-Revealed sind abgerufen; die Funet-Seiten sind hinter einer Bot-Abfrage und nicht gelesen.

## Stand je Chip

| Chip | Stand | Quelle |
|---|---|---|
| `vic4` (59 Register) | `verified: true`; 4 Felder mit `verified: false` (siehe unten) | CR, Tabellen VIC-III und VIC-IV |
| `vic2` | `verified: true`, keine Einzelstelle offen; `irq` Bit 7 jetzt durch PRG belegt | CR, PRG S. 151 |
| `sid` | `verified: true`, keine Einzelstelle offen; Hüllkurvenzeiten und `fc_lo` jetzt durch PRG belegt | CR, PRG S. 198 und S. 327 |
| `cia1`, `cia2` | `verified: true`, keine Einzelstelle offen; `LOAD`, `tod_hr`, Joystick- und IEC-Bits jetzt durch PRG belegt | CR, PRG Anhang M und Speicherplan |
| `gtia` (53 Register) | **`verified: true`**, alle Register in Name, Adresse, Zugriff und den vorhandenen Bitfeldern gegen GTIA-DB abgeglichen; ein Fehler korrigiert (`pal`) | GTIA-DB, Profibuch |
| `antic` (15 Register) | **`verified: true`**, alle Register in Name, Adresse, Zugriff und den vorhandenen Bitfeldern gegen ANTIC-DB abgeglichen | ANTIC-DB, Profibuch |
| `pokey` (29 Register) | **`verified: true`**, alle Register in Name, Adresse, Zugriff und `audctl`-Bits gegen POKEY-DB abgeglichen | POKEY-DB |
| `ted` (34 Register) | **`verified: true`**; 10 Felder mit `verified: false` (siehe unten); vier Fehler korrigiert | TED-DB S. 3-4, 8-9, 13-18 |
| `vic1` (16 Register) | **`verified: true`**, alle Register in Adresse, Name, Bitlage und Bedeutung gegen MOS-6560/6561-DB abgeglichen, Gegenprobe mit VIC-Revealed; keine Einzelstelle mit `verified: false`; zwölf Texte ergänzt oder korrigiert (siehe unten), keine Adress- oder Bitfehler | MOS-6560/6561-DB S. 3-7, VIC-Revealed S. 56, 115-119, 144 |
| `sid2`, `sid3`, `sid4` (je 29 Register) | `verified: true`; Aufbau und Bits vom SID, Adressen um $20, $40, $60 verschoben (Block 1, 2026-12-18) | Skill mega65 `memory-map.md`, `audio.md` (vier SIDs im Abstand $20), Quellen des `sid` |
| `vic2e` (2 Register) | **`verified: false`**; Adressen und Texte aus `data/sys/c128/hardware.asm` und `input.asm`, Bits $D02F 0-2 (K0-K2), $D030 0 (2 MHz) und 1 (Test) aus den bisherigen Daten; kein Handbuch abgeglichen | `data/sys/c128` |
| `mmu128` (12), `mmu128cfg` (5) | **`verified: false`**; Register, Adressen, Namen und Kurztexte aus `data/sys/c128/hardware.asm`; keine Bitfelder, weil keine Quelle vorliegt; `guard` an allen Registern, die Bank, ROM-Sicht, Betriebsart oder Zeropage-/Stack-Lage umschalten | `data/sys/c128` |

## Aufgelöst in diesem Lauf

Alle 32 zuvor offenen Stellen von `cia1`, `cia2`, `sid` und `vic2` sind belegt:

- `cia1.cra`, `cia2.cra` Bit 4 `LOAD`: PRG Anhang M, Steuerregister A, Bit 4 = Force Load, Strobe, liest immer 0 (S. 434). Der Widerspruch zur Chipset Reference (leeres Bit) bleibt als Lücke der Chipset Reference bestehen, die Daten folgen dem 6526.
- `cia1.tod_hr`, `cia2.tod_hr`: PRG Anhang M, Uhr (S. 430 f.): Schreiben der Stunden hält die Uhr an bis zum Schreiben der Zehntelsekunden; alle vier Uhrregister werden beim Lesen der Stunden zwischengespeichert bis zum Lesen der Zehntelsekunden.
- `cia1.pra` und `prb` Bit 0-4 (Joystick): PRG, Kapitel Ein-/Ausgabe, S. 343: Port 2 bei $DC00, Port 1 bei $DC01, Bit 0 hoch, 1 runter, 2 links, 3 rechts, 4 Feuer, 0 = gedrückt.
- `cia2.pra` Bit 0-5: PRG, Speicherplan S. 331: Bit 7 Data-Eingang, 6 Clock-Eingang, 5 Data-Ausgang, 4 Clock-Ausgang, 3 ATN-Ausgang, 2 RS-232-Sendedaten, 1-0 VIC-Bank (Vorgabe 11).
- `sid` Attack, Decay und Release (9 Felder): PRG S. 198, alle 16 Werte der Attack- und der Decay/Release-Zeiten stimmen mit der Tabelle überein (PRG nennt 1 s, 3 s, 5 s, 8 s und 2,4 s, 9 s, 15 s, 24 s; die Daten führen sie in Millisekunden).
- `sid.fc_lo` Bit 0-2: PRG Speicherplan S. 327, „Filter Cutoff Frequency: Low-Nybble (Bits 2-0)“. Die Chipset Reference führt das Register als volles Byte; die Daten folgen dem SID und dem PRG.
- `vic2.irq` Bit 7 `IRQ`: PRG S. 151, Bit 7 wird bei jedem freigegebenen Interrupt gesetzt.

## Gefundene Fehler in den Daten

- `gtia.pal` ($D014, lesen): Der bisherige Text „Bits 1-3: 1=PAL, 15=NTSC“ war falsch. Das Datenblatt (GTIA-DB S. 15) gibt für die Bits D3-D1 an: 111 = NTSC, 000 = PAL; Bit 0 ist unbenutzt. Der Text lautet jetzt „Bits 1-3: 0 = PAL, 7 = NTSC“ (de und en). Das Profibuch nennt als Registerinhalt 1 (PAL) und 14 (NTSC), was mit dem Datenblatt zu den Bits 1-3 passt; den Wert von Bit 0 legt keine Quelle fest.

## Aufgelöst und korrigiert (TED)

Belegt durch TED-DB (Blattnummern wie im Dokument): alle 34 Register (Registernummer N = `$FF00`+N, 0-31, 62, 63) in Adresse und Name; Timer 1 (Nachladewert beim Schreiben, aktueller Wert beim Lesen) und Timer 2/3 (freilaufend); `ctrl1` Bit 0-6; `ctrl2` Bit 0-7; `keylatch`; `irq_status` Bit 1, 2, 3, 4, 6, 7 (Schreiben von 1 löscht); `irq_mask` Bit 0 = Rasterzeile Bit 8; `raster_cmp`; `cursor_hi` Bit 0-1 und `cursor_lo`; `snd1_lo`, `snd2_lo`; `snd_ctrl` Bit 0-6 (Lautstärke 0-8, Werte 9-15 wie 8, Bit 4-6 Ton 1, Ton 2 und Rauschen, Ton 2 geht vor Rauschen); `bitmap_snd` Bit 2-5; `video_base` Bit 3-7; die fünf Farbregister (Bit 0-3 Farbe, Bit 4-6 Helligkeit); `charpos_hi` Bit 0-1 und `charpos_lo`; `rom_on`/`ram_on` (Schreiben schaltet ROM bzw. RAM ein).

Beantwortet:

- `ted.ctrl1` Bit 7: **kein Rasterbit**, sondern ein Testbit des Herstellers, das 0 bleiben muss (TED-DB S. 13). Das Rasterzeilenbit 8 liegt in `irq_mask` Bit 0 (Vergleichswert) und `raster_hi` Bit 0 (Zähler). Die Daten führen Bit 7 jetzt als Feld `TEST`.
- `ted.charset` Bit 0-1: TED-DB beschreibt „Einzeltakt erzwingen“ und „Status“, nennt keine Bitnummern (siehe Offen).

Korrigiert (de und en):

- `ctrl1`-Text: „Bit 7 Rasterzeile 8“ war falsch (Testbit).
- `snd_ctrl` Bit 7: hieß „D/A-Modus“; TED-DB nennt es Sound-Reload (Testbit, setzt Tongeneratoren und Rauschgenerator zurück). Feld heißt jetzt `RELOAD`.
- `keylatch`: Text „Joystick/Tastatur lesen“ ersetzt: Schreiben tastet die Tastaturzeilen ab, Lesen liefert den gehaltenen Wert (kein Joystick im Datenblatt).
- `bitmap_snd` Bit 2: „Zeichensatz ROM/RAM“ gilt laut TED-DB für Zeichen- und Bitmapdaten (1 = ROM).
- Ergänzt: `irq_status` Bitfelder (IRQ, TIMER3, TIMER2, TIMER1, LIGHTPEN, RASTER), Wertebereiche und Bedeutung (Lautstärke 0-8, 38/40-Spalten- und NTSC/PAL-Bit).

## Weiter offen

**VIC-I, Schreibverhalten unbelegt (Entscheidung Inhaber 2026-12-13):** `$9004`, `$9006`-`$9009` und `$9003` Bit 7 stehen auf `verified: false`. Datenblatt und VIC-Revealed beschreiben sie nur als Lesewerte, das Datenblatt (S. 9) sagt aber auch, der Prozessor könne jedes Register lesen und schreiben. Der Zugriff „nur lesen“ ist aus der Beschreibung abgeleitet.

| Stelle | Grund |
|---|---|
| `ted.charset` ($FF13) Bit 0-7 | TED-DB beschreibt die Zeichenbasis (Bits CB5-CB0 = Adresse A15-A10, CB0 nur bei eingeschaltetem Reverse), das Bit „Einzeltakt erzwingen“ (schreibbar) und das Bit „Status“ (nur lesen, zeigt den ROM-Zustand der Register 62/63), nennt aber keine Bitnummern. Zeichenbasis und die beiden Bit 0-1 bleiben deshalb `verified: false`. Außerdem heißt Bit 0 in den Daten „Taktstatus“, laut TED-DB ist der Taktbit ein Steuerbit (erzwingt Einzeltakt), nicht ein Status; welches der beiden Bits Bit 0 und welches Bit 1 ist, ist nicht belegt (die Daten legen ROM-Status auf Bit 1 und Takt auf Bit 0). |
| `ted.snd2_hi` FREQ2_HI, `ted.bitmap_snd` FREQ1_HI | TED-DB nennt „die 2 höchstwertigen Bits“ der 10-Bit-Frequenz, aber nicht, welche Bits des Registers; in `bitmap_snd` sind Bit 2-5 belegt, Bit 0-1 und 6-7 wären frei. Bei `cursor_hi` und `charpos_hi` stehen „Bit 0 und 1“ ausdrücklich im Datenblatt. |
| `ted.raster_hi` RST8 ($FF1C), `ted.vsub_blink` (BLINK, VSUB) | TED-DB nennt Inhalt (MSB des Rasterzählers; 4 Bit Blinkrate, 3 Bit Unterzeile), aber keine Bitlage. Bei `irq_mask` Bit 0 ist die Bitlage dagegen ausdrücklich genannt (belegt). |
| `ted.raster_lo` ($FF1D), `ted.hcount` ($FF1E) Zugriff | Die Daten führen beide als „nur lesen“. TED-DB (S. 18) sagt: alle Register sind lesbar und schreibbar, sofern nicht anders vermerkt; zu diesen beiden steht kein Vermerk, beim Schreiben (Register 26-31) wird vor Flackern gewarnt, `hcount` wird invers geschrieben. Das Datenblatt ist vorläufig (Preliminary); ob die Hardware das Schreiben annimmt, ist nicht belegt. Zugriff unverändert, `verified: false`. |
| `ted.irq_mask` Bits für Timer und Raster | TED-DB sagt nur, jedes Maskenbit gehöre zu einer Interruptquelle, nennt aber keine Bitnummern außer Bit 0 (Rasterzeile Bit 8). Deshalb nicht als Felder angelegt (Annahme „wie im Status“ nicht belegt). |
| `vic1` Zugriff `r` ($9004, $9006-$9009, Bit 7 von $9003) | Beide Quellen beschreiben diese Stellen nur als Lesewerte (aktuelle Rasterzeile, gespeicherte Lichtgriffel-Position, digitalisierter Paddle-Wert). Das Datenblatt sagt zugleich, der Prozessor könne jedes der 16 Register lesen und schreiben (S. 9); ein Schreibverhalten dieser Stellen nennt keine Quelle. Die Daten führen sie als „nur lesen“ (aus der Beschreibung abgeleitet), `verified: true`. |
| `vic1` 6560 (NTSC) und 6561 (PAL) | Das Datenblatt nennt nur den Takt (6560: 14,31818 MHz, 6561: 4,436187 MHz) und die Farbausgabe; die Registerbelegung ist für beide gleich. Unterschiede der Vorgabewerte (Bildursprung) stehen in keiner der gelesenen Quellen. |
| `vic1` Lichtgriffel ($9006/$9007) | Das Datenblatt führt den Lichtgriffel-Eingang (Pin 37) nur als Option (Typ 6560-101); ob die Register im VC-20 gespeist werden, sagt keine Quelle. |
| `vic4` $D051 und $D053 | Der Zugriff je Bit (Rasterposition mit gemischten Lese- und Schreibbits) ist in keiner der freigegebenen Quellen belegt; nicht aufgenommen. |
| `vic4` `FCOLMCM` ($D063 Bit 6), `FNRSTCMP` ($D07A Bit 7), `NOBUGCOMPAT` ($D07A Bit 5), `SPTRCONT` ($D07A Bit 3) | Bitlage nur im Skill `mega65` (aus dem MEGA65 Book), nicht in der Registertabelle der Chipset Reference. Keine der neuen Quellen berührt den VIC-IV. |
| `mega65` (Hypervisor, SD-Controller) | Unverändert `chip-1`; gehört nicht zu Stufe 6. |

## Bitfelder nachgetragen (Stand 2026-12-13)

Aus den Datenblättern sind jetzt als Bitfelder angelegt (je Bit `verified: true`; die Seiten stehen in den Quellen des Chips):

- `pokey`: `audc1-4` (S. 8; die Bitmuster der Verzerrung stehen nur als schlecht lesbare Tabelle, deshalb ein Zahlenfeld ohne Einzelnamen), `skctl` (S. 20; der Serienmodus Bit 4-6 ebenfalls als Zahlenfeld, die Modustabelle S. 21 ist nicht übernommen), `irqen`, `irqst` (S. 23 f.), `skstat` (S. 22; Bit 0 ist unbenutzt und nicht angelegt; Bit 4 nur als „Pegel am seriellen Eingang“).
- `antic`: `chactl` (S. 24).
- `gtia`: `sizem` (S. 13), `vdelay` (S. 13), `consol` (S. 16; Lautsprecherbit laut Profibuch, Tastenbits 0-2 mit 0 = gedrückt).

Weiter nicht angelegt: `antic.nmien` Bit 5 (nur Profibuch), `hscrol`, `vscrol`, die Sperrbits beim Schreiben von `consol` (Bit 0-2, nur Profibuch).

## Aufgelöst und korrigiert (VIC-I)

Belegt durch MOS-6560/6561-DB (Registertabelle S. 3, Beschreibung S. 4-5, Beispiele S. 6-7) und VIC-Revealed (S. 115-119, 144): alle 16 Register ($9000-$900F, Datenblatt CR0-CRF) in Adresse und Name; `origin_x` Bit 0-6 und Bit 7 Interlace; `origin_y` (alle 8 Bit); `cols` Bit 0-6 und Bit 7 = Bit 9 der Bildschirmadresse; `rows` Bit 1-6, Bit 0 (8x8 oder 16-Zeilen-Zeichen) und Bit 7 = niedrigstes Bit der Rasterzeile; `raster` (Bit 8-1); `memptr` Bit 0-3 = A13-A10 der Zeichenadresse, Bit 4-7 = A13-A10 der Bildschirmadresse (A9 aus `cols` Bit 7); `lpx`, `lpy`, `potx`, `poty`; die vier Oszillatoren (Bit 0-6 Frequenz, Bit 7 ein); `volume` Bit 0-3 Lautstärke und Bit 4-7 Hilfsfarbe; `color` Bit 4-7 Hintergrund (16 Farben), Bit 3 normal/invers, Bit 0-2 Rahmen (8 Farben).

Korrigiert oder ergänzt (de und en):

- `origin_y`: der Text „in Rasterzeilen/2“ ist durch „in Schritten von 2 Punkthöhen“ ersetzt (Datenblatt S. 6: Wert mal 2 Punkthöhen; Gegenstück bei X: Wert mal 4 Punktbreiten).
- `memptr` `CHAR`: Wertliste vollständig nach VIC-Revealed S. 56 (VC-20: 0-3 ROM $8000-$8C00, 8 RAM $0000, 12-15 RAM $1000-$1C00, 9-11 nicht nutzbar). Das Datenblatt kennt nur die 14-Bit-Adresse A13-A10; die CPU-Adressen folgen aus der Verdrahtung des VC-20.
- Oszillatoren: Datenblatt und Buch sprechen von Oszillator 1 bis 3 (Buch: tief, mittel, hoch; „base“, „tenor“, „soprano“). Die Namen `bass`, `alto`, `soprano` stammen aus dem Repository; „Alt“ (Buch: „Tenor“) ist daher in den Texten nur als Lage angegeben. „Tonhöhe“ heißt jetzt „Frequenzwert“, weil beide Quellen nur den Frequenzeinstellwert nennen, nicht die Richtung (Buch: der Wert 128, also Frequenzwert 0 bei gesetztem Bit 7, ergibt die tiefste Frequenz).
- `volume` `AUX`: Multicolor-Code 11 (Datenblatt S. 5); `color` `NORMAL`: im Multicolor-Modus ohne Wirkung (Datenblatt S. 4, Buch S. 118-119).

Hinweis zur Schreibweise: Das Datenblatt und VIC-Revealed schreiben „16 x 8“ für die hohe Zeichenzelle, nennen aber 8 oder 16 Byte je Zelle (Datenblatt S. 2) bzw. 4096 statt 2048 Byte Zeichensatz (Buch S. 121); die Daten führen „8×16“ (8 Punkte breit, 16 Zeilen hoch). Widersprüche zwischen Datenblatt und Buch bei den Registern wurden nicht gefunden; das Buch nummeriert die Register 1 bis 16 statt CR0 bis CRF.
