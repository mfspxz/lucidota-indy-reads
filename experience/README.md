# Indy_READs experience orders 01–06

Spec: `~/workspace/war-chest/plan-kit/Muse-REA.md` ("Kai's first tray").
Deterministic, std-only Rust. No inference, no network, no new dependencies.

Shared contracts (`src/lib.rs`): `Workspace::search` (query ≤256 bytes,
limit ≤50, deterministic tie-break, stable anchors — identical lines reopen
the selected occurrence), `Workspace::pin` (exact revision, content hash),
`Workspace::branch` (parent kept, including after restore).

| Order | Behaviour | Acceptance |
|---|---|---|
| 01 Ghost margin | Hold a line → pinned source shown; release → exact cursor | `order01_ghost_margin_exact_cursor` |
| 02 Alternate ending | Slide revisions (clamped), open either as branch, parent kept | `order02_alternate_ending_branch_keeps_parent` |
| 03 Colour witness | Pin named colour+swatch to character; later explicit change = Question; art never recoloured; prose-only = UNKNOWN | `order03_colour_witness_flags_never_recolours` |
| 04 Pocket stage | Civic event → draggable scene card, local schedule play; real booking denied without separate approval | `order04_pocket_stage_booking_needs_separate_approval` |
| 05 Weather dial | Goal % → original sky/lamp/palette; quiet mode freezes visuals; text equivalent always; pure function (no doubled reward) | `order05_weather_dial_quiet_and_text` |
| 06 Odd couples | Seeded sketch+note pairing, seed + both anchors shown, lock either side and reroll the other | `order06_odd_couples_seed_lock_reroll` |

Real records through the same search/pin path: `fixtures/indy-passage.txt`
(Indy creed, from `personas/indy.md`) and `fixtures/blink-note.txt`
(BLINK capability note, from war-chest blink-framework REA inventory).

Run (offline):
```
export PATH=$HOME/.cargo/bin:$PATH
cargo test --offline
cargo run --offline --release   # prints proof lines for 01-06, exits 0
```
Or open `demo.html` offline in a browser (same fixtures, same seed math).

Still simulated / not claimed: host auth/grants, MCP/REST transports,
durable journal, real booking/payment, live BLINK/Indy account sync.
Production status UNKNOWN until those receipts exist.
