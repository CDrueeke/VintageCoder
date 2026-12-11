# SPDX-License-Identifier: GPL-3.0-or-later
# Gemeinsame Hilfen der Bildwerkzeuge (mit `source` laden). Startet Vite und die App mit freien Ports,
# eigenem HOME/Arbeitsordner (mktemp) und einer Kopie der App-Binärdatei; beendet beim Ende NUR die selbst gestarteten Prozesse
# (andere Sitzungen mit Vite/App auf Standardports bleiben unberührt). Vorgaben überschreibbar: HB_PORT (Vite), HB_BRIDGE (Prüfbrücke).
HB_ROOT=$(cd "$(dirname "$0")/../.." && pwd)
HB_TMP=$(mktemp -d "${TMPDIR:-/tmp}/vc-hb.XXXXXX")
HB_PIDS=()
hb_frei() { node -e 'const s=require("net").createServer();s.listen(0,"127.0.0.1",()=>{console.log(s.address().port);s.close()})'; }
hb_aufraeumen() { local p; trap - EXIT INT TERM; for p in "${HB_PIDS[@]}"; do pkill -P "$p" 2>/dev/null; kill "$p" 2>/dev/null; done; sleep 1; for p in "${HB_PIDS[@]}"; do pkill -9 -P "$p" 2>/dev/null; kill -9 "$p" 2>/dev/null; done; rm -rf "$HB_TMP"; }   # npx → node: erst die Kinder
trap hb_aufraeumen EXIT INT TERM
export HB_PORT=${HB_PORT:-$(hb_frei)}; export HB_BRIDGE=${HB_BRIDGE:-$(hb_frei)}
# eigene Kopie der App unter eigenem Namen (die Kopie wird nie mit Prozessen anderer Sitzungen verwechselt)
HB_APP="$HB_TMP/vintagecoder-hb"; cp "$HB_ROOT/target/debug/vintagecoder" "$HB_APP" || { echo "target/debug/vintagecoder fehlt: cargo build -p vc-shell --features testbridge"; exit 1; }
hb_vite() { (cd "$HB_ROOT/ui" && VC_CSP=release nohup npx vite --port "$HB_PORT" --strictPort > "$HB_TMP/vite.txt" 2>&1 & echo $! > "$HB_TMP/vite.pid"); HB_PIDS+=("$(cat "$HB_TMP/vite.pid")")
  local i; for i in $(seq 1 60); do curl -fs "http://127.0.0.1:$HB_PORT/" >/dev/null && return 0; sleep 0.5; done; echo "Vite startet nicht, siehe $HB_TMP/vite.txt"; exit 1; }
# hb_app <HOME-Ordner> [weitere Umgebung NAME=WERT …]  – startet die App (altes Exemplar dieses Laufs wird vorher beendet)
hb_app() { local home=$1; shift; hb_app_ende; rm -rf "$home"; mkdir -p "$home"
  (cd "$HB_ROOT" && env HOME="$home" VC_TESTBRIDGE="$HB_BRIDGE" ${HB_NOSPAWN-VC_TEST_NO_SPAWN=1} VC_NO_SAVE=1 "$@" nohup "$HB_APP" > "$HB_TMP/app.txt" 2>&1 & echo $! > "$HB_TMP/app.pid"); HB_APP_PID=$(cat "$HB_TMP/app.pid"); HB_PIDS+=("$HB_APP_PID")
  local i; for i in $(seq 1 60); do curl -fs "http://127.0.0.1:$HB_BRIDGE/" >/dev/null 2>&1 || nc -z 127.0.0.1 "$HB_BRIDGE" 2>/dev/null && return 0; sleep 0.5; done; echo "App startet nicht, siehe $HB_TMP/app.txt"; exit 1; }
hb_app_ende() { [ -n "$HB_APP_PID" ] && kill "$HB_APP_PID" 2>/dev/null; HB_APP_PID=; sleep 1; }
