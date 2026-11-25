# IRX-001 — Canonical tree HEAD + working-tree cleanliness record

- Recorded: 2026-11-25T22:54:53Z (CODE-ALL Lane C)
- Acceptance (verbatim): "git rev-parse HEAD prints 62acec3 (or the drift is named with the new hash) and git status --porcelain line count is recorded."

## Result

- Expected HEAD per order: `62acec3`
- HEAD on lane arrival (2026-11-25 ~22:47Z): `545702eb355eabbc83fa2629cce011edde5a78da` — **drift named**: 62acec3 is an ancestor, 4 commits behind arrival HEAD (62acec3 → ff64b0c → 3d7a2c6 → 127c7ea → 545702e).
- Working tree on arrival: 8 porcelain lines (M README.md, M src/mcp.rs, plus 6 untracked: MANUAL.md, MANUAL.md.sig, VERCEL-CONFIG-EXPORT-2026-11-25.md, fixtures/indy-mcp-tools-list.json, tools/rehearse-fixture.sh, tools/smoke-edges.sh) — residue of prior lanes, preserved as-found in commit `9f309d43d75cd7c5999665f8f0e7a6d7abdc0d80`.
- HEAD after as-found preservation: `9f309d43d75cd7c5999665f8f0e7a6d7abdc0d80`
- `git status --porcelain` line count after preservation: **0** (clean).
- Branch: `master` (the repo's main branch; there is no `main` branch). Remote: `origin https://github.com/mfspxz/lucidota-indy-reads.git`.
