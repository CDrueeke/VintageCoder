#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""vc-dialoge-messen.py: oeffnet einen breiten Dialog der laufenden VintageCoder-Oberflaeche (Tauri/WebKitGTK) und misst seine Hoehe
ueber die Barrierefreiheitsschnittstelle (AT-SPI). Urteil FEHLER, wenn der Dialog zusammengefallen ist (Hoehe < min(300, 50 % der Fensterhoehe)).
Aufruf:  python3 vc-dialoge-messen.py <neu|beispiele|export|turbo|zu>      (die App muss laufen; Beispielprojekt oeffnen fuer export/turbo)
Voraussetzungen: python3-pyatspi, Barrierefreiheit an (gsettings set org.gnome.desktop.interface toolkit-accessibility true), App danach gestartet.
Ausgabe: eine JSON-Zeile je Aufruf (frame, dialog, urteil). Exit 0 = OK, 1 = FEHLER, 2 = nicht bedienbar."""
import sys, re, json, time
import pyatspi

def app():
    d = pyatspi.Registry.getDesktop(0)
    for i in range(d.childCount):
        a = d.getChildAtIndex(i)
        if a and re.search('vintagecoder', a.name or '', re.I): return a
def ext(o):
    try:
        e = o.queryComponent().getExtents(pyatspi.DESKTOP_COORDS); return [e.x, e.y, e.width, e.height]
    except Exception: return None
def showing(o):
    try: return o.getState().contains(pyatspi.STATE_SHOWING)
    except Exception: return False
def walk(o, out=None, depth=0):
    out = out if out is not None else []
    try: out.append((o.getRoleName(), o.name or '', ext(o), o))
    except Exception: return out
    if depth < 40:
        for i in range(o.childCount):
            try: c = o.getChildAtIndex(i)
            except Exception: continue
            if c: walk(c, out, depth + 1)
    return out
def act(pat, role=None, needshow=True):
    for r, n, e, o in walk(app()):
        if r in ('menu', 'landmark', 'menu bar'): continue
        if re.search(pat, n, re.I) and (showing(o) or not needshow) and (not role or r == role):
            # bei Textskalierung 150 % und kleinem Fenster rutscht die Karte „Beispiel öffnen“ unter den sichtbaren Rand der Startseite (sie scrollt):
            # erst in den sichtbaren Bereich holen, dann auslösen
            try: o.queryComponent().scrollTo(pyatspi.SCROLL_ANYWHERE)
            except Exception: pass
            try: o.queryAction().doAction(0); return True
            except Exception: pass
    return False

OPENER = {
    'neu': lambda: act('^(New project|Neues Projekt)$', 'push button'),
    'beispiele': lambda: act('^(Open example|Beispiel .ffnen)$', 'combo box', False),   # needshow False: unter dem sichtbaren Rand (Startseite scrollt) ist STATE_SHOWING aus, der Knopf aber bedienbar
    'export': lambda: act(r'^(Export \.\.\.|Exportieren)', 'menu item', False),
    'turbo': lambda: act('Provide Turbo BASIC XL disk|Turbo BASIC XL.*bereitstellen', 'menu item', False),
}
cmd = sys.argv[1] if len(sys.argv) > 1 else 'neu'
if app() is None: print(json.dumps({'fehler': 'App nicht gefunden (laeuft sie, Barrierefreiheit an?)'})); sys.exit(2)
if cmd == 'zu':
    # nur Schaltflaechen INNERHALB eines sichtbaren Dialogs (unter Wayland ist die Fensterschaltflaeche 'Close' des Fensterrahmens sonst ein Treffer und beendet die App)
    for r, n, e, o in walk(app()):
        if r == 'dialog' and showing(o):
            for r2, n2, e2, o2 in walk(o):
                if r2 == 'push button' and showing(o2) and re.search('^(Cancel|Close|Abbrechen|Schlie)', n2, re.I):
                    try: o2.queryAction().doAction(0)
                    except Exception: pass
                    sys.exit(0)
    sys.exit(0)
if not OPENER[cmd](): print(json.dumps({'dialog': cmd, 'fehler': 'Oeffner nicht bedienbar'})); sys.exit(2)
time.sleep(2.5)
it = walk(app())
frame = [e for r, n, e, o in it if r == 'frame' and e]
dlg = [(n, e) for r, n, e, o in it if r == 'dialog' and e and showing(o)]
fh = frame[0][3] if frame else 0
res = {'dialog': cmd, 'frame': frame[0] if frame else None, 'dialoge': dlg}
if dlg:
    h = dlg[0][1][3]; soll = min(300, int(fh * 0.5)); res['hoehe'] = h; res['mindestens'] = soll
    res['urteil'] = 'OK' if h >= soll else 'FEHLER'
else:
    res['urteil'] = 'kein Dialog'
print(json.dumps(res, ensure_ascii=False))
sys.exit(0 if res['urteil'] == 'OK' else 1)