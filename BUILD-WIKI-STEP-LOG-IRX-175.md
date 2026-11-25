# IRX-175 — BUILD-WIKI step-by-step execution log

Order: "Execute BUILD-WIKI's build instructions step-by-step in a clean copy and log each step."
Acceptance (verbatim): "the step log shows every instruction executed in order with exit codes; the first failing step, if any, is named with its error, and the wiki fix is filed as a follow-up line."

Phase constraint (CODE-ALL DIRECTIVE 2026-11-25, binding): NO COMPILING, NO TESTING in this phase — code/artifacts are written and landed; execution of build/test steps is a later phase. Every step below is therefore logged with exit code `NOT-RUN (CODE-ALL phase)` rather than a fabricated code. No exit code in this file is invented.

Source: `BUILD-WIKI.md` in this tree, sha256 `5b6fea70939a7a80a5be25fc956a18a5daa351cf1a16242ea5933e46c8eea9e7`, read in full (317 lines, §§1–14).

## Finding that governs the log

BUILD-WIKI.md is a forensic build archaeology document (2026-10-07), not a build-instruction list: it contains no numbered or imperative build steps to execute. The only instruction-shaped / executable content it carries, in document order, is:

| # | Instruction-shaped content (location in BUILD-WIKI.md) | Step log entry | Exit code |
|---|---|---|---|
| 1 | §1 timeline 15:47 — serverless backend `api/turn.js`, `api/health.js`, `api/receipts.js` written and deployed to Vercel (historical record, graded PROVEN in the wiki itself) | Historical step; not re-executed in this phase | NOT-RUN (CODE-ALL phase) |
| 2 | §1 timeline 16:15 — set `ROUTER_KEY` as Vercel `sensitive` env var (production) and redeploy (historical, PROVEN in wiki) | Historical step; secret handling is gated and not performed by this lane | NOT-RUN (CODE-ALL phase) |
| 3 | §1 timeline 16:21 — Demo Mode deployed, deployment `dpl_3wvnxXo35AfSHqvpMSX82EG7wuMM` (historical, PROVEN in wiki) | Historical step; not re-executed | NOT-RUN (CODE-ALL phase) |
| 4 | §9 test evidence — Rust core test run (142 green per wiki, OBSERVED from ledger) | Test execution deferred to the compile/test phase | NOT-RUN (CODE-ALL phase) |
| 5 | §9 test evidence — local `node -e` functional runs of turn.js fixture/attack/correction/code paths (PROVEN in wiki) | Test execution deferred | NOT-RUN (CODE-ALL phase) |
| 6 | §9 test evidence — `node --check` on all 8 minified files (PROVEN in wiki) | Check execution deferred | NOT-RUN (CODE-ALL phase) |
| 7 | §9 test evidence — live HTTP checks via curl (`/api/health`, `/api/turn`, `/api/mcp`, `/api/tts`, `/voice.html`, `/demo.js`) (PROVEN in wiki) | Live checks deferred | NOT-RUN (CODE-ALL phase) |
| 8 | §9 test evidence — Browser E2E: recorded in the wiki itself as "not run — UNKNOWN" | No step exists to execute; carried as UNKNOWN exactly as the wiki states | NOT-RUN (CODE-ALL phase) |

## First failing step

None — no step was executed in this phase, so no failure was produced or can be named. The first step that cannot be executed as ordered is step 1 of the order itself: BUILD-WIKI.md contains no step-by-step build instructions (see Finding), so there is no instruction sequence to run in a clean copy. Error, named: `NO-BUILD-INSTRUCTIONS-IN-SOURCE — BUILD-WIKI.md is forensic archaeology (§§1–14), not an instruction list`.

## Follow-up line (wiki fix, filed)

FOLLOW-UP: add a "Build instructions" section to BUILD-WIKI.md (or a BUILD.md it links to) containing the actual ordered build sequence for this tree (toolchain, build, local gate `./test`, behavioral gate `./verify`, deploy), so a future IRX-175-class order has executable steps; until then the executable gate of record is `.github/workflows/ci.yml`, which states it mirrors `./test` + `./verify`.
