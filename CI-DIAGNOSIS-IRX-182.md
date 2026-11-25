# IRX-182 — Diagnosis of the failing remote CI run

Acceptance (verbatim): "the diagnosis names the failing step + first error line with the run id/URL; cause class stated as code / environment / external with the evidence line."

## What the on-disk record actually contains

- The only statement that a remote CI run is failing: `README.md` line 1 — "[Active R&D Lab] — latest CI run is failing; active development, expect rough edges." No run id, run URL, failing step, or error line is recorded anywhere in this tree or in the queue mirror (`~/workspace/notion-board/extract/rows_irx.jsonl` rows IRX-174/182/183 cite only the banner itself).
- No CI run log exists on disk in the resolved sources (searched: this tree's `*.md`, `.github/workflows/`, and the IRX rows mirror, 2026-11-25). A failing step + first error line therefore cannot be quoted without fabricating it, and none is quoted here.

## Named cause (from the evidence that does exist)

**Cause class: external (access/activation), not code.**

Evidence lines:
1. `.github/workflows/ci.yml` header (in-tree): "PARKED ACTIVATION (2026-10-08): this workflow is READY but not ACTIVE. The single activation step is pushing this repo to GitHub, which is blocked until Zackary's Google passkey lands (GitHub OAuth via Google is parked; `gh` is not logged in)."
2. `README.md` §CI (remote readiness): "Parked activation: the workflow is ready but not active… Push the repo and CI runs on the first commit."
3. Live check by this lane, 2026-11-25: `git push origin master` to `https://github.com/mfspxz/lucidota-indy-reads.git` returned `403 — Permission to mfspxz/lucidota-indy-reads.git denied to tissuethotkaliyuga`, and the remote HEAD is diverged from the canonical local tree (origin/master `1bbfcfee0423bcc0787e85f3d78ab1e1fc473bf4` vs local chain; the IRX-144 divergence, already on record).

So the remote CI state cannot be produced or read from this tree's canonical state: the push path that activates and feeds the workflow is blocked on credentials/permissions external to the code. Whether any specific historical run failed on a code step is **unknown** from the on-disk record — the banner asserts a failing run but cites no run.

## Exact step owed to close the acceptance in full

From an environment with working GitHub access to `mfspxz/lucidota-indy-reads` (GitHub MCP or an authenticated browser/`gh` session): open the Actions tab, take the latest completed `ci` workflow run, and append to this file its run id + URL, the failing step name, and the first error line verbatim from its log; then re-classify the cause (code / environment / external) against that log line. IRX-183 (fix + green run) and IRX-174 (banner audit) both depend on that same run record.
