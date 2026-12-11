# SPDX-License-Identifier: GPL-3.0-or-later
# Meldungen zum VintageCoder-Paket (.vcpack), Kern: crates/vc-ide/src/pack.rs

paket-kein-paket = Das ist kein VintageCoder-Paket.
paket-beschaedigt = Das Paket ist beschädigt oder nicht regelgerecht ({ $detail }).
paket-zu-viele-dateien = Das Paket enthält zu viele Dateien.
paket-zu-gross = Das Paket oder eine Datei darin ist zu groß.
paket-groessenbombe = „{ $name }“ würde beim Entpacken unverhältnismäßig groß; das Paket wird abgelehnt.
paket-verknuepfung = „{ $name }“ ist eine Verknüpfung oder Sonderdatei; das Paket wird abgelehnt.
paket-pfad-unzulaessig = Unzulässiger Pfad im Paket: { $name }
paket-ausfuehrbar = Das Paket enthält eine ausführbare Datei ({ $name }) und wird abgelehnt.
paket-doppelt = Der Name { $name } kommt im Paket doppelt vor.
paket-pruefsumme = Die Prüfsumme von „{ $name }“ stimmt nicht.
paket-format-neuer = Dieses Paket hat das Format { $f } und stammt aus einer neueren Version. Aktualisiere VintageCoder; der Inhalt lässt sich auch mit einem ZIP-Programm entpacken.
paket-projektdatei-ungueltig = Die Projektdatei ist ungültig: { $detail }
paket-fehler-in-pruefliste = Die Prüfliste enthält Fehler; es wurde kein Paket geschrieben.
paket-warnungen-bestaetigen = Die Warnungen der Prüfliste müssen erst bestätigt werden.
paket-ziel-im-projekt = Das Paket kann nicht im Projektordner selbst gespeichert werden.
paket-ordner-nicht-absolut = Der Zielordner braucht einen vollständigen Pfad.
err-paket-fehler = { $detail }

# vcc pack / vcc unpack
paket-cli-warnung = Warnung: { $text }
paket-cli-fehler = Fehler: { $text }
paket-cli-bestaetigen-warnungen = Warnungen: { $n }. Paket trotzdem erstellen? [j/N]
paket-cli-braucht-yes = Nichts geschrieben: ohne Terminal bitte --yes angeben.
paket-cli-vorhanden = { $path } gibt es schon; es wird nichts überschrieben.
paket-cli-entpacken-frage = Nach { $path } entpacken? [j/N]
paket-cli-gueltig = Paket in Ordnung: { $path } (Dateien: { $n }, Kennung { $id })
paket-cli-sha-falsch = Die SHA-256-Prüfsumme stimmt nicht: erwartet { $soll }, die Datei hat { $ist }.
paket-cli-bericht-nur-report = --report gibt es nur mit --preset report.
paket-cli-vorgabe = Unbekannte Voreinstellung „{ $name }“ (share, report, archive).
