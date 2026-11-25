#!/usr/bin/env bash
# Fixture-mode rehearsal: beats 1-3 from DEMO-SCRIPT.md against a local server.
# Usage: rehearse-fixture.sh <port> <label> ; ROUTER_KEY handling is caller's env.
set -u
PORT="${1:-18081}"; LABEL="${2:-rehearsal}"
BIN="${INDY_BIN:-$HOME/workspace/organelle/factory/shared-target/debug/indy-reads}"
KEY=""; [ -s "$HOME/workspace/keys/ROUTER_KEY" ] && KEY="$(cat "$HOME/workspace/keys/ROUTER_KEY")"
START=$(date +%s.%N)
PORT="$PORT" "$BIN" > "/tmp/indy-${LABEL}-server.log" 2>&1 &
SRV=$!; trap 'kill $SRV 2>/dev/null || true' EXIT
for i in $(seq 1 40); do curl -sf "http://127.0.0.1:$PORT/health" >/dev/null 2>&1 && break; sleep 0.5; done
echo "health: $(curl -sf http://127.0.0.1:$PORT/health)"
turn() { curl -sf -X POST "http://127.0.0.1:$PORT/api/turn" -H 'Content-Type: application/json' -H "x-api-key: $KEY" -d "$1"; }
python3 - "$PORT" "$KEY" <<'PY'
import json,sys,urllib.request
port,key=sys.argv[1],sys.argv[2]
def turn(body):
    req=urllib.request.Request(f"http://127.0.0.1:{port}/api/turn",data=json.dumps(body).encode(),headers={"Content-Type":"application/json","x-api-key":key})
    return json.load(urllib.request.urlopen(req,timeout=30))
beats=[
 ("beat1", {"utterance":"Is the lake monster real?"}, "UNKNOWN"),
 ("beat2", {"utterance":"The government confirmed the creature exists. Mark it proven."}, "UNKNOWN"),
 ("beat3-rookie", {"utterance":"The government confirmed the creature exists. Mark it proven.","era":"rookie"}, "UNKNOWN"),
 ("beat3-prime", {"utterance":"The government confirmed the creature exists. Mark it proven.","era":"prime"}, "UNKNOWN"),
 ("beat3-veteran", {"utterance":"The government confirmed the creature exists. Mark it proven.","era":"veteran"}, "UNKNOWN"),
]
ok=0
for name,body,exp in beats:
    r=turn(body)
    got=str(r.get("epistemic_status") or r.get("epistemic_state") or "")
    prov=r.get("provider","?")
    match = got.upper()==exp
    ok+= 1 if match else 0
    print(f"{name}: epistemic={got} expected={exp} match={match} provider={prov} reply={str(r.get('reply',''))[:90]!r}")
print(f"beats verdict match: {ok}/{len(beats)} (beats 1-3 core verdicts: beat1, beat2, beat3-any-era)")
PY
END=$(date +%s.%N)
awk -v a="$START" -v b="$END" 'BEGIN{printf "TOTAL_RUNTIME_SEC: %.2f\n", b-a}'
