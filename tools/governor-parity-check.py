#!/usr/bin/env python3
"""Governor parity gate (IRX-079): the Rust governor is the source of truth.
Fails (exit 1) if any JS surface's caller-asserted FORBIDDEN_KEYS set diverges
from src/mcp.rs, or if src/governor.rs AiProposal.sanitize stops stripping
any of its four authority fields. Wasm-shell surfaces (api/mcp.js) carry no
own list and inherit the Rust set by construction — noted, not checked."""
import re, sys
from pathlib import Path
root = Path(__file__).resolve().parent.parent

def rust_keys():
    src = (root / "src/mcp.rs").read_text()
    m = re.search(r"const FORBIDDEN_KEYS: &\[&str\] = &\[(.*?)\];", src, re.S)
    return set(re.findall(r'"([^"]+)"', m.group(1)))

def js_keys(path):
    src = (root / path).read_text()
    m = re.search(r"FORBIDDEN_KEYS\s*=\s*\[(.*?)\]", src, re.S)
    return set(re.findall(r"'([^']+)'", m.group(1))) if m else None

fail = 0
rk = rust_keys()
print(f"rust FORBIDDEN_KEYS ({len(rk)}): {sorted(rk)}")
for p in ["cf-pages/functions/api/mcp.js"]:
    jk = js_keys(p)
    if jk is None:
        print(f"DIVERGENCE {p}: no FORBIDDEN_KEYS list found"); fail = 1; continue
    if jk != rk:
        print(f"DIVERGENCE {p}: missing={sorted(rk-jk)} extra={sorted(jk-rk)}"); fail = 1
    else:
        print(f"PARITY {p}: {len(jk)}/{len(rk)} keys identical")
gov = (root / "src/governor.rs").read_text()
for f in ["authority", "verified", "execute", "claim_status"]:
    if f"self.{f} = None" not in gov:
        print(f"DIVERGENCE src/governor.rs: sanitize no longer strips {f}"); fail = 1
print("PARITY src/governor.rs sanitize: 4/4 authority fields stripped" if not fail else "PARITY GATE FAILED")
sys.exit(fail)
