# Vercel project configuration export — indy-reads-ui

Capture date: 2026-11-25 (waves 51-52, lane B, order IRX-032)
Live-API note: the Vercel MCP connector reports `not_connected` on this VM, so
this export is compiled from the local project record (canonical tree
~/workspace/indy-reads) rather than a live API pull. No values are printed
anywhere in this export.

## Project
- Name (deployment): indy-reads-ui — https://indy-reads-ui-maroonedpilot-8906.vercel.app/
- Framework: not set in vercel.json (null) — static site + serverless functions

## Build settings (from ~/workspace/indy-reads/vercel.json, verbatim)
```json
{"$schema":"https://openapi.vercel.sh/vercel.json","buildCommand":null,"functions":{"api/turn.js":{"includeFiles":"api/.router_key"}},"outputDirectory":"web"}
```
- buildCommand: null (platform default / none)
- outputDirectory: "web"
- functions: api/turn.js with includeFiles "api/.router_key"

## Environment variables — NAMES ONLY
Referenced by the deployed serverless surface (process.env.* in api/, web/):
1. ROUTER_KEY
2. ROUTER_KEY_2
3. ROUTER_URL
4. ROUTER_URL_2

Env var count: 4 names. Env values printed: 0.

(For the record only: the Cloudflare Pages sibling deployment references
binding names ASSETS, GOVERNOR_WASM, GOVERNOR_WASM_BYTES, INDY_D1 plus the
same four ROUTER_* names — those are Cloudflare bindings, not Vercel env vars.)
