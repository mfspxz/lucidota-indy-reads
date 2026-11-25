# Indy_Reads — Manual

Manual version: 1.0.0 · Date: 2026-11-24 · Product: indy-reads 0.1.0 (Cargo.toml)
Format: Manual Forge universal format (Law of Root, numbered sections; scaffold
set per manualforge MANUAL.md → 3: §1 overview, §2–3 install/usage, §4 source
layout, §5 dependencies, §6 config, §7 troubleshooting, §8 changelog).

# 1 Overview

Indy_Reads is a voice research agent where the AI generates hypotheses and
language, but a deterministic Rust governor controls authority, evidence,
epistemic state, and every consequential action — with a live hash-chained
receipt trail. Thesis: AI ≠ authority; the LLM is a proposal engine, the
deterministic core decides what the system is entitled to claim. See → 6
for the governor policy and → 2 for running it.

## 1.1 Status

Active R&D lab build. Two demo edges exist (Vercel UI edge, Cloudflare Worker
edge); the canonical tree is ~/workspace/indy-reads. Changelog: → 8.

# 2 Install and run

## 2.1 Voice UI + HTTP API (indy-reads binary)

`PORT=8081 cargo run --bin indy-reads` → http://localhost:8081. Typed input
works without a mic. With ROUTER_KEY set (ai-router, OpenAI-compatible) the
AI slot uses a live model; without it a deterministic fixture fills the slot
and the governor behaves identically (→ 6.2).

## 2.2 MCP server (indy-mcp binary)

`cargo run --bin indy-mcp` — JSON-RPC 2.0 over stdio, newline-delimited.
Tools: claim.create/get/evaluate, evidence.add/get/list/adjudicate,
epistemic.get, receipt.get/list, governor.evaluate, system.health,
gmail.search/read. Caller-asserted epistemic_state/authority/verified/execute
fields are stripped from every call and reported.

## 2.3 Receipt verifier (indy-verify binary)

`indy-verify [receipts.json]` verifies a receipt stream's hash-chain linkage
with the library's own verifier. Exit 0 = VERIFIED, 1 = FAILED. Also driven
end-to-end by `./verify` (contract tests → local instance → live turn →
chain verification).

## 2.4 The UI

Open the root page: transcript → AI interpretation → governor decision →
epistemic state → receipt stream. Persona/era/tone controls change delivery
only; the verdict logic does not move (DEMO-SCRIPT.md beats 1–5).

# 3 Operating the governor

## 3.1 Epistemic law

State belongs to a claim, never a conversation. PROVEN = sufficient verified
evidence under the active policy; DISPROVEN = sufficient contradictory
evidence; absence of evidence is never disproof → UNKNOWN. User assertions
are statements, not evidence. Hypotheses stay HYPOTHESIS until evaluated.

## 3.2 Honest path to PROVEN

claim.create → evidence.add ×N → evidence.adjudicate ×N → claim.evaluate.
There is no tool that sets claim state; evaluate derives it (→ 6.1).

# 4 Source layout

src/lib.rs is the reusable substrate: domain (claim/evidence/policy),
governor (authority, intent, sanitization, decisions), receipts
(hash-chained, genesis-anchored). Transports own no truth: src/main.rs +
src/api.rs + web/ (voice UI + HTTP + WebSocket) and src/bin/indy-mcp.rs
(MCP). src/bin/indy-verify.rs is the chain verifier. Voice, HTTP, and MCP
all call the same classify_intent / assess_claim / EvidencePolicy /
ReceiptBuilder.

# 5 Dependencies

Rust crate indy-reads 0.1.0 (edition 2021): axum 0.7 (ws), tokio 1, serde /
serde_json, rusqlite 0.32 (bundled), reqwest 0.12, sha2, tower-http 0.5,
rmcp 3.5.1 (stdio transport), clap 4.6.7, plus organelle-host /
organelle-manifest path crates. Full pins: Cargo.toml / Cargo.lock.

# 6 Config

## 6.1 Governor policy

Evidence policy `research.standard.v1`: PROVEN threshold 2 supporting
verified evidence items (configurable; the policy ID is printed on every
receipt — what counts as sufficient evidence is a versioned policy, not an
opinion).

## 6.2 Provider and fixture mode

ROUTER_KEY (file ~/workspace/keys/ROUTER_KEY or env) enables the live
ai-router provider and authenticates /api/* (x-api-key / Bearer / ?key=;
 /health stays open). INDY_ALLOW_FIXTURE (default on, `0` forbids) controls
the deterministic fixture fallback; INDY_FORBIDDEN_PROVIDERS excludes named
providers; INDY_MAX_PROBES caps provider probes (default 8). PORT selects
the HTTP port (default 8080).

# 7 Troubleshooting, deploy, rollback

## 7.1 Troubleshooting

Server does not become ready: check the port is free and the binary matches
the source commit — /health prints commit + contract_version + version +
dirty_worktree; a commit mismatch means runtime truth ≠ source truth
(./verify fails closed on exactly this). Turn returns refusal: all providers
down and fixture forbidden (→ 6.2). Receipt chain FAILED under indy-verify:
do not re-anchor by hand; preserve the export and treat the chain as the
evidence.

## 7.2 Deploy and rollback pointers

Cloudflare edge: cf-pages/deploy.py (Worker indy-reads, D1 binding).
Vercel UI edge: vercel.json + deploy scripts in-tree. Rollback procedure:
ROLLBACK.md in this tree. Provenance record: PROVENANCE.md. Receipt format:
RECEIPT-CHAINS.md.

# 8 Changelog

## 8.1 1.0.0 — 2026-11-24

- 2026-11-24: Manual authored in the Manual Forge universal format (IRX-170), closing the Nov 21 audit gaps: version named (1.0.0), date named (2026-11-24), changelog lines present (this section).
- 2026-11-24: Coverage per IRX-170 order: both server binaries + indy-verify (→ 2), the UI (→ 2.4), governor policy operation (→ 3, → 6.1), receipt verification with indy-verify (→ 2.3), deploy/rollback pointers (→ 7.2).
