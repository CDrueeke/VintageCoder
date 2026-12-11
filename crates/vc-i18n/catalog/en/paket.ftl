# SPDX-License-Identifier: GPL-3.0-or-later
# Messages for the VintageCoder package (.vcpack)

paket-kein-paket = This is not a VintageCoder package.
paket-beschaedigt = The package is damaged or does not follow the rules ({ $detail }).
paket-zu-viele-dateien = The package contains too many files.
paket-zu-gross = The package or a file in it is too large.
paket-groessenbombe = “{ $name }” would grow disproportionately when unpacked; the package is rejected.
paket-verknuepfung = “{ $name }” is a link or special file; the package is rejected.
paket-pfad-unzulaessig = Path not allowed in the package: { $name }
paket-ausfuehrbar = The package contains an executable file ({ $name }) and is rejected.
paket-doppelt = The name { $name } appears twice in the package.
paket-pruefsumme = The checksum of “{ $name }” does not match.
paket-format-neuer = This package has format { $f } and comes from a newer version. Update VintageCoder; the content can also be unpacked with any ZIP program.
paket-projektdatei-ungueltig = The project file is invalid: { $detail }
paket-fehler-in-pruefliste = The checklist contains errors; no package was written.
paket-warnungen-bestaetigen = Confirm the warnings of the checklist first.
paket-ziel-im-projekt = The package cannot be saved inside the project folder itself.
paket-ordner-nicht-absolut = The destination folder needs a full path.
err-paket-fehler = { $detail }

# vcc pack / vcc unpack
paket-cli-warnung = Warning: { $text }
paket-cli-fehler = Error: { $text }
paket-cli-bestaetigen-warnungen = Warnings: { $n }. Create the package anyway? [y/N]
paket-cli-braucht-yes = Nothing written: without a terminal, please pass --yes.
paket-cli-vorhanden = { $path } already exists; nothing is overwritten.
paket-cli-entpacken-frage = Unpack to { $path }? [y/N]
paket-cli-gueltig = Package is fine: { $path } (files: { $n }, identifier { $id })
paket-cli-sha-falsch = The SHA-256 checksum does not match: expected { $soll }, the file has { $ist }.
paket-cli-bericht-nur-report = --report is only available with --preset report.
paket-cli-vorgabe = Unknown preset “{ $name }” (share, report, archive).
