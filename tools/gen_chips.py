#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Erzeugt data/chips/*.chip.json (Registerlisten) für Atari 8-Bit und C64."""
import argparse, json, os
_ap = argparse.ArgumentParser(
    description="""Erzeugt data/chips/*.chip.json (Registerlisten der Chips) für Atari 8-Bit, C64, VC-20 u. a.: u. a. gtia, pokey, antic, pia, os, vic1, via1, via2 (Dateien im Format chip-2, derzeit vic2, sid, cia1, cia2, ted, vic1, antic, gtia, pokey, sind von Hand gepflegt und werden übersprungen).

Liest nichts und schreibt je Chip eine Datei data/chips/<kennung>.chip.json (UTF-8; vorhandene werden überschrieben; der Ordner wird bei Bedarf angelegt und relativ
zum Ort des Skripts bestimmt, der Arbeitsordner ist egal). Die MEGA65-Chips erzeugt tools/gen_chips_mega65.py.""",
    epilog="""Beispiele:
  python3 tools/gen_chips.py
  cd tools && python3 gen_chips.py

Das Werkzeug hat keine weiteren Optionen; -h/--help zeigt nur diesen Text und fuehrt nichts aus.""",
    formatter_class=argparse.RawDescriptionHelpFormatter)
_ap.parse_args()
OUT = os.path.join(os.path.dirname(__file__), "..", "data", "chips")
os.makedirs(OUT, exist_ok=True)

def reg(name, addr, access, doc, bits=None):
    r = {"name": name, "addr": f"${addr:04X}", "access": access, "doc": doc}
    if bits: r["bits"] = [{"name": n, "bit": b, **({"width": w} if w else {}), "doc": d} for n, b, w, d in bits]
    return r

def write(cid, name, start, end, regs, extra=None):
    d = {"$schema": "https://vintagecoder.dev/schema/chip-1.json", "id": cid, "name": name,
         "window": {"space": "cpu16", "start": f"${start:04X}", "end": f"${end:04X}"}}
    if extra: d.update(extra)
    d["regs"] = regs
    text = "{\n" + ",\n".join(f'  {json.dumps(k)}: {json.dumps(v, ensure_ascii=False)}' for k, v in d.items() if k != "regs")
    text += ',\n  "regs": [\n' + ",\n".join("    " + json.dumps(r, ensure_ascii=False) for r in regs) + "\n  ]\n}\n"
    ziel = os.path.join(OUT, f"{cid}.chip.json")
    if os.path.exists(ziel) and "chip-2" in open(ziel, encoding="utf-8").read(400):
        print("übersprungen (von Hand gepflegt, chip-2):", cid); return
    open(ziel, "w", encoding="utf-8").write(text)
    names = [r["name"] for r in regs]; assert len(names) == len(set(names)), cid

# ---------------------------------------------------------------- Atari
gtia = [reg(f"hposp{i}", 0xD000 + i, "w", f"Horizontale Position Spieler {i}") for i in range(4)]
gtia += [reg(f"hposm{i}", 0xD004 + i, "w", f"Horizontale Position Missile {i}") for i in range(4)]
gtia += [reg(f"sizep{i}", 0xD008 + i, "w", f"Breite Spieler {i} (0=1x, 1=2x, 3=4x)") for i in range(4)]
gtia += [reg("sizem", 0xD00C, "w", "Breite der Missiles"), *[reg(f"grafp{i}", 0xD00D + i, "w", f"Grafikdaten Spieler {i}") for i in range(4)],
         reg("grafm", 0xD011, "w", "Grafikdaten der Missiles")]
gtia += [reg(f"colpm{i}", 0xD012 + i, "w", f"Farbe Spieler/Missile {i}") for i in range(4)]
gtia += [reg(f"colpf{i}", 0xD016 + i, "w", f"Farbe Playfield {i}") for i in range(4)]
gtia += [reg("colbk", 0xD01A, "w", "Hintergrundfarbe/Rahmen"),
         reg("prior", 0xD01B, "w", "Prioritäten und GTIA-Modi", [("PRI0-3", 0, 4, "Prioritätstabelle"), ("5TH", 4, None, "Missiles = 5. Spieler"), ("MULTI", 5, None, "Multicolor-Spieler"), ("GTIA", 6, 2, "GTIA-Modus 9/10/11")]),
         reg("vdelay", 0xD01C, "w", "Vertikale Verzögerung"),
         reg("gractl", 0xD01D, "w", "Grafik-Steuerung", [("MISSILE", 0, None, "Missile-DMA-Daten übernehmen"), ("PLAYER", 1, None, "Spieler-DMA-Daten übernehmen"), ("LATCH", 2, None, "Trigger-Eingänge zwischenspeichern")]),
         reg("hitclr", 0xD01E, "w", "Kollisionsregister löschen"), reg("consol", 0xD01F, "rw", "Konsolentasten / Lautsprecher")]
gtia += [reg(f"m{i}pf", 0xD000 + i, "r", f"Kollision Missile {i} mit Playfield") for i in range(4)]
gtia += [reg(f"p{i}pf", 0xD004 + i, "r", f"Kollision Spieler {i} mit Playfield") for i in range(4)]
gtia += [reg(f"m{i}pl", 0xD008 + i, "r", f"Kollision Missile {i} mit Spielern") for i in range(4)]
gtia += [reg(f"p{i}pl", 0xD00C + i, "r", f"Kollision Spieler {i} mit Spielern") for i in range(4)]
gtia += [reg(f"trig{i}", 0xD010 + i, "r", f"Joystick-Feuerknopf {i}") for i in range(4)] + [reg("pal", 0xD014, "r", "PAL-/NTSC-Kennung (Bits 1-3: 1=PAL, 15=NTSC)")]
write("gtia", "GTIA", 0xD000, 0xD01F, gtia)

pokey = []
for i in range(4): pokey += [reg(f"audf{i+1}", 0xD200 + 2 * i, "w", f"Frequenz Kanal {i+1}"), reg(f"audc{i+1}", 0xD201 + 2 * i, "w", f"Verzerrung/Lautstärke Kanal {i+1}")]
pokey += [reg("audctl", 0xD208, "w", "Audio-Steuerung", [("POLY9", 7, None, "9-Bit statt 17-Bit-Polynom"), ("CH1_179", 6, None, "Kanal 1 mit 1,79 MHz"), ("CH3_179", 5, None, "Kanal 3 mit 1,79 MHz"), ("J12", 4, None, "Kanäle 1+2 als 16 Bit"), ("J34", 3, None, "Kanäle 3+4 als 16 Bit"), ("HP1", 2, None, "Hochpass Kanal 1 mit 3"), ("HP2", 1, None, "Hochpass Kanal 2 mit 4"), ("CLK15", 0, None, "15 kHz statt 64 kHz")]),
          reg("stimer", 0xD209, "w", "Timer starten"), reg("skrest", 0xD20A, "w", "Serielle Statusbits löschen"), reg("potgo", 0xD20B, "w", "Paddle-Abtastung starten"),
          reg("serout", 0xD20D, "w", "Serielle Ausgabe"), reg("irqen", 0xD20E, "w", "IRQ-Freigabe"), reg("skctl", 0xD20F, "w", "Serielle Steuerung")]
pokey += [reg(f"pot{i}", 0xD200 + i, "r", f"Paddle {i}") for i in range(8)]
pokey += [reg("allpot", 0xD208, "r", "Paddle-Status"), reg("kbcode", 0xD209, "r", "Tastaturcode"), reg("random", 0xD20A, "r", "Zufallszahl"),
          reg("serin", 0xD20D, "r", "Serielle Eingabe"), reg("irqst", 0xD20E, "r", "IRQ-Status"), reg("skstat", 0xD20F, "r", "Serieller Status")]
write("pokey", "POKEY", 0xD200, 0xD20F, pokey)

antic = [reg("dmactl", 0xD400, "w", "DMA-Steuerung", [("PFW", 0, 2, "Playfield-Breite (0=aus, 1=schmal, 2=normal, 3=breit)"), ("MISSILE", 2, None, "Missile-DMA"), ("PLAYER", 3, None, "Spieler-DMA"), ("ONELINE", 4, None, "Einzeilige PM-Auflösung"), ("DLIST", 5, None, "Display-List-DMA")]),
         reg("chactl", 0xD401, "w", "Zeichensatz-Steuerung"), reg("dlistl", 0xD402, "w", "Display-List-Adresse (Low)"), reg("dlisth", 0xD403, "w", "Display-List-Adresse (High)"),
         reg("hscrol", 0xD404, "w", "Horizontales Scrollen"), reg("vscrol", 0xD405, "w", "Vertikales Scrollen"), reg("pmbase", 0xD407, "w", "PMG-Basisadresse (High-Byte)"),
         reg("chbase", 0xD409, "w", "Zeichensatz-Basisadresse (High-Byte)"), reg("wsync", 0xD40A, "w", "Auf Zeilenende warten"),
         reg("nmien", 0xD40E, "w", "NMI-Freigabe", [("VBI", 6, None, "Vertical-Blank-NMI"), ("DLI", 7, None, "Display-List-NMI")]),
         reg("nmires", 0xD40F, "w", "NMI-Status löschen"), reg("vcount", 0xD40B, "r", "Vertikaler Zeilenzähler (Zeile / 2)"),
         reg("penh", 0xD40C, "r", "Lichtgriffel horizontal"), reg("penv", 0xD40D, "r", "Lichtgriffel vertikal"), reg("nmist", 0xD40F, "r", "NMI-Status")]
write("antic", "ANTIC", 0xD400, 0xD40F, antic)
write("pia", "PIA 6520", 0xD300, 0xD303, [reg("porta", 0xD300, "rw", "Port A (Joysticks 1+2)"), reg("portb", 0xD301, "rw", "Port B (XL/XE: Speicher-Banking)"),
      reg("pactl", 0xD302, "rw", "Port-A-Steuerung"), reg("pbctl", 0xD303, "rw", "Port-B-Steuerung")])
os_ = [("vdslst", 0x0200, "DLI-Vektor"), ("vvblki", 0x0222, "Immediate-VBI-Vektor"), ("vvblkd", 0x0224, "Deferred-VBI-Vektor"), ("vimirq", 0x0216, "IRQ-Vektor"),
       ("sdmctl", 0x022F, "DMACTL-Schatten"), ("sdlstl", 0x0230, "Display-List-Schatten (Low)"), ("sdlsth", 0x0231, "Display-List-Schatten (High)"),
       ("gprior", 0x026F, "PRIOR-Schatten"), ("pcolr0", 0x02C0, "COLPM0-Schatten"), ("pcolr1", 0x02C1, "COLPM1-Schatten"), ("pcolr2", 0x02C2, "COLPM2-Schatten"),
       ("pcolr3", 0x02C3, "COLPM3-Schatten"), ("color0", 0x02C4, "COLPF0-Schatten"), ("color1", 0x02C5, "COLPF1-Schatten"), ("color2", 0x02C6, "COLPF2-Schatten"),
       ("color3", 0x02C7, "COLPF3-Schatten"), ("color4", 0x02C8, "COLBK-Schatten"), ("runad", 0x02E0, "Startadresse (XEX)"), ("initad", 0x02E2, "Init-Adresse (XEX)"),
       ("memtop", 0x02E5, "Obergrenze des freien Speichers"), ("ch", 0x02FC, "Letzter Tastencode"), ("rtclok", 0x0012, "Systemuhr (3 Byte, 50/60 Hz)"),
       ("atract", 0x004D, "Attract-Modus-Zähler"), ("coldst", 0x0244, "Kaltstart-Flag"), ("ramtop", 0x006A, "Obergrenze RAM (Seiten)")]
write("os", "Atari-OS-Variablen", 0x0000, 0x02FF, [reg(n, a, "rw", d) for n, a, d in os_])

# ---------------------------------------------------------------- C64
# vic2, sid, cia1 und cia2 (Format chip-2: Bitfelder, Aufzählungen, Standardwerte, Quellen) werden seit der Register-Designer-Etappe von Hand gepflegt
# und von diesem Skript nicht mehr geschrieben; Prüfung: crates/vc-target/tests/chipdaten.rs.

# ---------------------------------------------------------------- VC-20 (VIC-I 6560/6561, 2 × VIA 6522)
vic1 = [reg("origin_x", 0x9000, "rw", "Horizontaler Bildursprung (Bit 0-6), Bit 7 = Interlace", [("INTERLACE", 7, None, "Interlace-Modus"), ("ORIGIN_X", 0, 7, "Bildursprung X in 4-Pixel-Schritten")]),
        reg("origin_y", 0x9001, "rw", "Vertikaler Bildursprung (in Rasterzeilen/2)"),
        reg("cols", 0x9002, "rw", "Spaltenzahl (Bit 0-6), Bit 7 = Bildschirmadresse Bit 9", [("SCRN_A9", 7, None, "Bildschirmspeicher-Adresse Bit 9"), ("COLUMNS", 0, 7, "Zeichen pro Zeile (Standard 22)")]),
        reg("rows", 0x9003, "rw", "Zeilenzahl (Bit 1-6), Bit 0 = 8×16-Zeichen, Bit 7 = Rasterzeile Bit 0", [("RASTER0", 7, None, "Rasterzeile Bit 0 (nur lesen)"), ("ROWS", 1, 6, "Zeichenzeilen (Standard 23)"), ("CHAR16", 0, None, "Zeichen 8×16 statt 8×8")]),
        reg("raster", 0x9004, "r", "Rasterzeile (Bit 8-1)"),
        reg("memptr", 0x9005, "rw", "Speicherzeiger: Bit 4-7 Bildschirm (A13-A10), Bit 0-3 Zeichensatz (A13-A10)", [("SCRN", 4, 4, "Bildschirmspeicher (A13-A10; A9 in $9002)"), ("CHAR", 0, 4, "Zeichensatz (0=$8000 ROM, 8=$0000 RAM, 12=$1000 RAM …)")]),
        reg("lpx", 0x9006, "r", "Lichtgriffel X"), reg("lpy", 0x9007, "r", "Lichtgriffel Y"),
        reg("potx", 0x9008, "r", "Paddle X"), reg("poty", 0x9009, "r", "Paddle Y"),
        reg("bass", 0x900A, "rw", "Bassstimme: Tonhöhe (Bit 0-6), Bit 7 = ein", [("ON", 7, None, "Stimme eingeschaltet")]),
        reg("alto", 0x900B, "rw", "Altstimme: Tonhöhe (Bit 0-6), Bit 7 = ein", [("ON", 7, None, "Stimme eingeschaltet")]),
        reg("soprano", 0x900C, "rw", "Sopranstimme: Tonhöhe (Bit 0-6), Bit 7 = ein", [("ON", 7, None, "Stimme eingeschaltet")]),
        reg("noise", 0x900D, "rw", "Rauschen: Frequenz (Bit 0-6), Bit 7 = ein", [("ON", 7, None, "Rauschen eingeschaltet")]),
        reg("volume", 0x900E, "rw", "Lautstärke (Bit 0-3), Hilfsfarbe (Bit 4-7)", [("AUX", 4, 4, "Hilfsfarbe für Multicolor"), ("VOL", 0, 4, "Lautstärke 0-15")]),
        reg("color", 0x900F, "rw", "Hintergrund (Bit 4-7), Normal/Invers (Bit 3), Rahmen (Bit 0-2)", [("BG", 4, 4, "Hintergrundfarbe 0-15"), ("NORMAL", 3, None, "1 = normal, 0 = invers"), ("BORDER", 0, 3, "Rahmenfarbe 0-7")])]
write("vic1", "VIC 6560/6561 (VIC-I)", 0x9000, 0x900F, vic1)
via_names = [("orb", "Port B"), ("ora", "Port A"), ("ddrb", "Datenrichtung B"), ("ddra", "Datenrichtung A"), ("t1c_lo", "Timer 1 Zähler Low"), ("t1c_hi", "Timer 1 Zähler High"),
             ("t1l_lo", "Timer 1 Latch Low"), ("t1l_hi", "Timer 1 Latch High"), ("t2c_lo", "Timer 2 Zähler Low"), ("t2c_hi", "Timer 2 Zähler High"), ("sr", "Schieberegister"),
             ("acr", "Hilfssteuerregister"), ("pcr", "Peripherie-Steuerregister"), ("ifr", "Interrupt-Flags"), ("ier", "Interrupt-Freigabe"), ("ora_nh", "Port A (ohne Handshake)")]
via_doc = {0x9110: {"orb": "Port B: Userport", "ora": "Port A: Joystick, Kassettentaste, serielle Leitungen"},
           0x9120: {"orb": "Port B: Tastaturspalten, Joystick rechts", "ora": "Port A: Tastaturzeilen"}}
for n, base, d in (("via1", 0x9110, "VIA 6522 #1 (NMI, Userport, Joystick, serieller Bus)"), ("via2", 0x9120, "VIA 6522 #2 (IRQ-Timer, Tastatur)")):
    write(n, d, base, base + 0x0F, [reg(x, base + i, "rw", via_doc[base].get(x, t)) for i, (x, t) in enumerate(via_names)])
print("ok", sorted(os.listdir(OUT)))
