#!/bin/zsh
# SPDX-License-Identifier: GPL-3.0-or-later
# NUR der Ablauftest zu alten getrennten MEGA65-Einträgen (e2e-m65alt.mjs, dev#105), eigene Ports, eigenes HOME, eigene Einstellungsdatei (VC_SETTINGS).
# Voraussetzung: `cargo build -p vc-shell --features testbridge`. Aufruf: zsh ui/tools/e2e-m65alt.sh
source "$(dirname "$0")/lauf-lib.sh"
cd "$HB_ROOT/ui" || exit 1
hb_vite
cat > "$HB_TMP/settings.json" <<'JSON'
{"machines":[{"id":"m1","name":"MEGA65","kind":"mega65","target":"mega65","device":"/dev/cu.usbserial-TEST","baud":"2000000","sd_dir":"ALT","run_after":true},{"id":"m2","name":"MEGA65","kind":"mega65","target":"mega65","link":"eth","eth_on":true,"eth_iface":"en0","sd_dir":"SPIELE","sd_overwrite":true,"run_after":true}],"targets":[{"system":"mega65"}]}
JSON
chmod 600 "$HB_TMP/settings.json"
hb_app "$HB_TMP/home" VC_NO_WIZARD=1 VC_CONFIG_DIR="$HB_TMP/home/cfg" VC_SETTINGS="$HB_TMP/settings.json" VC_DATA="$HB_ROOT/data"
VC_E2E_VITE=$HB_PORT VC_E2E_BRIDGE=$HB_BRIDGE node tools/e2e-m65alt.mjs
