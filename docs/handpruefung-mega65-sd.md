# Handprüfung MEGA65: Disketten über Ethernet auf die SD-Karte (eigene Umsetzung)

**Stand 2026-12-09: Schritte 1 bis 11 und F5 aus der IDE sind an einem MEGA65 R6 mit einer Zweitkarte bestanden** (Ergebnisse in `handpruefung-mega65-hauptfeature.md`, Block E). Mit der täglich benutzten Karte ist es nicht gelaufen. Ein Fehler beim Schreiben kann die SD-Karte unbrauchbar machen.

Jeder Schritt sendet etwas an das Gerät und läuft **nur auf ausdrückliches Wort des Inhabers**, vorher mit Angabe, was gesendet und was geschrieben wird. Beim ersten Fehlschlag oder bei einer unerwarteten Ausgabe anhalten.

## Vorher: SD-Karte sichern (Pflicht ab Schritt 4)
- MEGA65 ausschalten, die benutzte SD-Karte herausnehmen und am PC **als ganzes Abbild** sichern (unter Windows z. B. Win32 Disk Imager „Read“, unter macOS/Linux `dd` vom Gerät in eine Datei), mindestens aber alle Dateien der FAT32-Partition kopieren. Die Systempartition sieht der PC nicht als Laufwerk, sie ist nur im ganzen Abbild enthalten.
- Am besten eine **Zweitkarte** zum Prüfen verwenden (am MEGA65 mit dem Formatierer vorbereitet, offizielle SD-Dateien samt `ETHLOAD.M65` darauf). Der externe microSD-Schacht hat Vorrang vor dem internen.

## Voraussetzungen
Wie in `handpruefung-mega65-ethernet.md`: DIP-Schalter 2, `ETHLOAD.M65` im Stammverzeichnis, Netzwerkkabel, **Shift + £** (nach jedem Reset und nach jedem „zurück ins BASIC“ neu).

Alle Befehle beginnen mit `cargo run -p vc-emu --example m65sd -- `; die Schnittstelle (z. B. `en0`, Windows die Nummer) kann hinten angefügt werden. Ohne Schritt zeigt das Programm nur die Hilfe und sendet nichts.

## Bei jedem Schritt gesendet
Ein Weckpaket (128 Byte) und der Echo-Ethlet (1280 Byte), wie schon geprüft. Danach je Sektor ein Ethlet-Paket (1280 Byte): `sdlesen` (liest), `sdschreiben` (schreibt) oder `einhaengen`.

## Schritte (kleinste zuerst)

| Nr | Befehl | Gesendet | Geschrieben auf die Karte | Erwartung |
|---|---|---|---|---|
| 1 | `sektor 0` | 1 Lese-Ethlet | **nichts** | Ende des Sektors `55 AA`; „SDHC ja“; Steckplatz wie erwartet |
| 2 | `info` | Lese-Ethlets | **nichts** | eine Partition Typ `$0B`/`$0C`, eine Typ `$41`; die Dateien des Stammverzeichnisses wie am PC |
| 3 | `planen test.d81` | Lese-Ethlets | **nichts** | „neue Datei“ mit Clustern und Sektoren; Daten ab einem Sektor innerhalb der FAT32-Partition |
| 4 | `schreibprobe` | Lese-Ethlets, 1 Schreib-Ethlet | **ein freier Sektor, mit genau seinem bisherigen Inhalt** | „gleich“ |
| 5 | `kopieren test.d81` | etwa 3200 Sektorpakete | 1600 Datensektoren, je ein bis zwei Sektoren in FAT 1 und FAT 2, ein Verzeichnissektor, FSInfo; jeder wird zurückgelesen | „neu, … Sektoren geschrieben“, Dauer notieren |
| 6 | `vergleichen test.d81` | Lese-Ethlets | **nichts** | „abweichende Sektoren: 0“ |
| 7 | `einhaengen TEST.D81` | 1 Einhänge-Ethlet, Speicher schreiben, BASIC-Start | **nichts** | „eingehängt“, das Gerät steht im BASIC; `DIR` zeigt den Inhalt des Abbilds |
| 8 | Karte am PC prüfen | – | – | `TEST.D81` vorhanden, alle anderen Dateien unverändert; `chkdsk`/`fsck_msdos -n` ohne Beanstandung |
| 9 | `test.d81` lokal ändern, erneut `kopieren` | Lese-Ethlets | **nichts** | Abbruch „liegt schon auf der SD-Karte und hat einen anderen Inhalt“ |
| 10 | `ersetzen test.d81` | Lese-Ethlets, wenige Schreib-Ethlets | **nur die abweichenden Datensektoren** | „ersetzt, N Sektoren geschrieben, … unverändert“ |
| 11 | noch einmal `kopieren test.d81` | Lese-Ethlets | **nichts** | „ersetzt, 0 Sektoren geschrieben, 1600 unverändert“ (gleicher Inhalt) |

Erst nach diesen Schritten aus der IDE prüfen: F5 auf ein Projekt mit D81-Diskette und einer MEGA65-Maschine auf Ethernet kopiert die Startdiskette, hängt sie ein und startet das Programm (am Gerät ungeprüft).

Als `test.d81` eine mit dem Disk-Editor erzeugte Diskette mit ein, zwei kleinen Programmen verwenden (819200 Byte). Namen auf der Karte: 8.3 in Großbuchstaben; längere Namen werden zu vier Zeichen plus vier Hexziffern (die Ausgabe nennt den Namen).

## Was auf dem Gerät und am PC verhindert, dass Falsches geschrieben wird
- PC: nur FAT32-Datenbereich, beide FATs und FSInfo; nie Sektor 0, nie die Systempartition, nie der Startsektor. Neue Dateien nur in freie, zusammenhängende Cluster; vorhandene nur bei gleichem Namen, gleicher Größe und zusammenhängender Lage, bei anderem Inhalt nur nach Bestätigung (`ersetzen`); sonst Abbruch, ohne etwas zu schreiben. `MEGA65.D81` wird nie ersetzt.
- Gerät (im Schreib-Ethlet): Sektornummer doppelt, Prüfsumme über die Daten, Grenzen der Partition, SDHC; geöffnet wird nur das Schreib-Tor `$57`, nie das für Sektor 0 (`$4D`).
- Nie: Flashen, Core- oder ROM-Wechsel, `$D6CF`, Umschalten des Karten-Steckplatzes.

## Offene Fragen, die nur das Gerät beantwortet
- Nimmt der PC die Antworten an, deren UDP-Prüfsumme das Ethlet nachführt? (Schritt 1; bleibt die Antwort aus, anhalten und den Verkehr mitschneiden)
- Antwortet `ETHLOAD` nach einem Abbruch ohne neues Wecken weiter und meldet sich das Gerät noch von selbst? (Schritt 10 direkt nach 9)
- Antwortet `$D680` mit SDHC-Bit 4 und den Fehlerbits wie beschrieben? Reicht das Warten von zwei Rasterzeilen nach dem Befehl? (Schritte 1 und 4)
- Sieht die CPU im ETHLOAD-Zustand den Sektorpuffer `$FFD6E00` mit gesetztem `$D689` Bit 7? (Schritt 1: Inhalt plausibel, sonst anhalten)
- Findet der Hypervisor die Datei unter dem 8.3-Namen und akzeptiert er sie als zusammenhängend? (Schritt 7)
- Bleibt das eingehängte Abbild nach dem Kaltstart ins BASIC erhalten? (Schritt 7)
- Fensterbreite 2 beim Lesen: kommen Wiederholungen vor, wie lange dauert Schritt 5?

Nach einem Abbruch steht das Gerät noch in `ETHLOAD`: Reset-Knopf drücken.

## Nach einem abgebrochenen Kopieren
| Abbruch | Zustand der Karte | Ausweg |
|---|---|---|
| beim Schreiben der Datensektoren (neue Datei) | unverändert benutzbar, die Cluster gelten als frei | erneut kopieren |
| während FAT 1 / FAT 2 | **FAT 1 und FAT 2 verschieden**; weitere Läufe brechen mit dieser Meldung ab und schreiben nichts | Karte in den PC, reparieren lassen (`chkdsk /f`, Festplattendienstprogramm „Erste Hilfe“ bzw. `fsck_msdos -y`, `fsck.vfat`) |
| zwischen FATs und Verzeichniseintrag | belegte, unbenutzte Cluster | dieselben Werkzeuge |
| beim Ersetzen | Datei halb alt, halb neu | `ersetzen` wiederholen |

Der Ausweg ist nur an Abbilddateien mit `fsck_msdos` geprüft (Test `abbruch_zwischen_den_fats_und_der_ausweg`), nicht an einer Karte.

## Ergebnis
Siehe `handpruefung-mega65-hauptfeature.md`, Block E (2026-12-09, Mac und Windows-Prüfung der Karte, bestanden).
