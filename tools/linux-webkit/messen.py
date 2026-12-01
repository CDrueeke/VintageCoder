# SPDX-License-Identifier: GPL-3.0-or-later
# Messwerkzeug Issue #23: Dialoghöhen im echten WebKitGTK (Container), siehe tools/linux-webkit
import gi, sys, json
gi.require_version("Gtk","3.0"); gi.require_version("WebKit2","4.1")
from gi.repository import Gtk, WebKit2, GLib
W,H=int(sys.argv[1]),int(sys.argv[2]); ZOOM=float(sys.argv[3]) if len(sys.argv)>3 else 1.0; FIX=sys.argv[4] if len(sys.argv)>4 else ''; TAG=sys.argv[5] if len(sys.argv)>5 else 'linux'
win=Gtk.Window(); win.set_default_size(W,H); wv=WebKit2.WebView(); wv.set_zoom_level(ZOOM); win.add(wv); win.show_all()
def js(code, cb): wv.evaluate_javascript(code,-1,None,None,None,cb,None)
METR='''(()=>{if(window.__FIX){const st=document.createElement('style');st.textContent=window.__FIX;document.head.appendChild(st);}const d=document.querySelector("dialog[open]");d.close();d.showModal();const r=e=>{const b=e.getBoundingClientRect();return [Math.round(b.x),Math.round(b.y),Math.round(b.width),Math.round(b.height)]};
 const db=d.querySelector(".db"); const cs=getComputedStyle(d);
 return JSON.stringify({dialog:r(d),body:db?[...r(db),db.scrollHeight,db.clientHeight]:null,pos:cs.position,disp:cs.display,top:cs.top,margin:cs.margin,height:cs.height,maxh:cs.maxHeight,inner:[innerWidth,innerHeight],modal:d.matches(":modal"),webkit:navigator.userAgent.match(/AppleWebKit\\/[\\d.]+/)[0]})})()'''
def measure():
    pass
def measure2():
    def got(src,res,_):
        v=src.evaluate_javascript_finish(res).to_string(); print(json.dumps({"w":W,"h":H,"zoom":ZOOM,"m":json.loads(v)}), flush=True)
        def ready(s2,r2,_):
            s2.get_snapshot_finish(r2).write_to_png(f"/tmp/i23/{TAG}-{W}x{H}-z{ZOOM}.png"); Gtk.main_quit()
        wv.get_snapshot(WebKit2.SnapshotRegion.VISIBLE, WebKit2.SnapshotOptions.NONE, None, ready, None)
    js(('window.__FIX='+json.dumps(FIX)+';')+METR,got); return False
wv.connect("load-changed",lambda w,e: GLib.timeout_add(1500, measure2) if e==WebKit2.LoadEvent.FINISHED else None)
wv.load_uri("file:///tmp/i23/snapshot.html")
GLib.timeout_add(30000, lambda: (print("TIMEOUT",flush=True), Gtk.main_quit(), False)[2])
Gtk.main()
