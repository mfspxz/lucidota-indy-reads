#!/usr/bin/env bash
# Post-deploy smoke suite: 6 checks x 2 edges (IRX-187).
# Checks: 1 root status, 2 health function, 3 one turn probe (fetch-level),
# 4 MCP initialize, 5 receipt export sanity, 6 version string.
# Fetch-level only via curl; a check that cannot be exercised prints FAIL with reason.
set -u
EDGES=("vercel https://indy-reads-ui-maroonedpilot-8906.vercel.app" "cloudflare https://indy-reads.cutecity.workers.dev")
for pair in "${EDGES[@]}"; do
  set -- $pair; NAME=$1; BASE=$2; PASS=0
  echo "== EDGE $NAME $BASE =="
  code=$(curl -s -o /dev/null -w "%{http_code}" -m 20 "$BASE/" 2>/dev/null || echo ERR)
  [ "$code" = "200" ] && { echo "1 root status: PASS ($code)"; PASS=$((PASS+1)); } || echo "1 root status: FAIL (http=$code)"
  H=$(curl -s -m 20 "$BASE/api/health" 2>/dev/null); echo "$H" | grep -q '"indy-reads"' && { echo "2 health function: PASS ($H)"; PASS=$((PASS+1)); } || echo "2 health function: FAIL (body=${H:0:120})"
  T=$(curl -s -m 30 -X POST "$BASE/api/turn" -H 'Content-Type: application/json' -d '{"utterance":"smoke probe: is the lake monster real?"}' 2>/dev/null)
  echo "$T" | grep -qi "epistemic\|reply" && { echo "3 turn probe: PASS (${T:0:120})"; PASS=$((PASS+1)); } || echo "3 turn probe: FAIL (body=${T:0:120})"
  M=$(curl -s -m 20 -X POST "$BASE/api/mcp" -H 'Content-Type: application/json' -d '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}' 2>/dev/null)
  echo "$M" | grep -q "jsonrpc\|result\|indy" && { echo "4 MCP initialize: PASS (${M:0:120})"; PASS=$((PASS+1)); } || echo "4 MCP initialize: FAIL (body=${M:0:120})"
  R=$(curl -s -m 20 "$BASE/api/receipts" 2>/dev/null)
  echo "$R" | grep -q "receipt\|hash\|\[\]" && { echo "5 receipt export sanity: PASS (${R:0:120})"; PASS=$((PASS+1)); } || echo "5 receipt export sanity: FAIL (body=${R:0:120})"
  echo "$H" | grep -q "version\|contract_version" && { echo "6 version string: PASS (in health body)"; PASS=$((PASS+1)); } || echo "6 version string: FAIL (no version field in health body)"
  echo "EDGE $NAME RESULT: $PASS/6"
done
