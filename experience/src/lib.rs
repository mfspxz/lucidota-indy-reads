//! Indy_READs experience orders 01–06 (spec: war-chest/plan-kit/Muse-REA.md,
//! "Kai's first tray"). Deterministic, std-only, no inference, no network.
//!
//! Shared contracts every order traverses:
//! - `Workspace::search` — bounded (query ≤256 UTF-8 bytes, limit ≤50),
//!   deterministic tie-break (score desc, then id asc), stable anchors.
//!   Identical lines in different records reopen the *selected* occurrence.
//! - `Workspace::pin` — pins an exact revision; excerpt hash binds content.
//! - `Workspace::branch` — new record whose parent is the source revision;
//!   a restored branch keeps its parent.
//!
//! Orders: 01 Ghost margin, 02 Alternate ending, 03 Colour witness,
//! 04 Pocket stage, 05 Weather dial, 06 Odd couples.

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    QueryTooLong,
    NotFound(String),
    Denied(&'static str),
    Empty(&'static str),
}
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::QueryTooLong => write!(f, "query exceeds 256 UTF-8 bytes"),
            Error::NotFound(id) => write!(f, "not found: {id}"),
            Error::Denied(why) => write!(f, "denied: {why}"),
            Error::Empty(what) => write!(f, "empty: {what}"),
        }
    }
}
impl std::error::Error for Error {}
pub type Result<T> = std::result::Result<T, Error>;

/// FNV-1a 64 — deterministic content binding for pins (not a security hash).
pub fn content_hash(text: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in text.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceKind {
    IndyPassage,
    BlinkNote,
    Sketch,
    CivicEvent,
    Note,
}
impl SourceKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            SourceKind::IndyPassage => "indy-passage",
            SourceKind::BlinkNote => "blink-note",
            SourceKind::Sketch => "sketch",
            SourceKind::CivicEvent => "civic-event",
            SourceKind::Note => "note",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub id: String,
    pub kind: SourceKind,
    pub revision: u32,
    /// Parent record id when this record is a branch (order 02).
    pub parent: Option<String>,
    pub text: String,
    /// Explicit attributes only (e.g. ("colour", "blue"), ("character", "Indy")).
    /// Nicknames/hypotheticals in prose never land here, so they can never
    /// silently rewrite canon (order 03 falsifier).
    pub attrs: BTreeMap<String, String>,
}
impl Record {
    pub fn new(id: &str, kind: SourceKind, text: &str) -> Self {
        Record {
            id: id.into(),
            kind,
            revision: 1,
            parent: None,
            text: text.into(),
            attrs: BTreeMap::new(),
        }
    }
    pub fn with_attr(mut self, k: &str, v: &str) -> Self {
        self.attrs.insert(k.into(), v.into());
        self
    }
    /// Stable anchor: reopens this exact occurrence, not a lookalike line.
    pub fn anchor(&self, byte_offset: usize) -> String {
        format!("{}@r{}#{}", self.id, self.revision, byte_offset)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchHit {
    pub record_id: String,
    pub kind: SourceKind,
    pub revision: u32,
    pub anchor: String,
    pub excerpt: String,
    pub score: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pin {
    pub record_id: String,
    pub kind: SourceKind,
    pub revision: u32,
    pub anchor: String,
    pub excerpt_hash: u64,
}

#[derive(Debug, Default)]
pub struct Workspace {
    records: BTreeMap<String, Record>,
    pins: Vec<Pin>,
    branch_seq: u32,
}

impl Workspace {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn add(&mut self, rec: Record) {
        self.records.insert(rec.id.clone(), rec);
    }
    pub fn get(&self, id: &str) -> Result<&Record> {
        self.records
            .get(id)
            .ok_or_else(|| Error::NotFound(id.into()))
    }
    pub fn pins(&self) -> &[Pin] {
        &self.pins
    }

    /// Shared search contract. Case-insensitive substring, occurrence count
    /// as score, tie-break id asc. Access scoping is the host's job; this
    /// core only ever sees records the host already admitted.
    pub fn search(&self, query: &str, limit: usize) -> Result<Vec<SearchHit>> {
        if query.len() > 256 {
            return Err(Error::QueryTooLong);
        }
        let limit = limit.min(50);
        if query.is_empty() || limit == 0 {
            return Ok(vec![]);
        }
        let q = query.to_lowercase();
        let mut hits: Vec<SearchHit> = Vec::new();
        for rec in self.records.values() {
            let lower = rec.text.to_lowercase();
            let score = lower.matches(&q).count();
            if score == 0 {
                continue;
            }
            let offset = lower.find(&q).unwrap_or(0);
            let start = rec.text[..offset.min(rec.text.len())]
                .rfind('\n')
                .map(|i| i + 1)
                .unwrap_or(0);
            let end = rec.text[offset..]
                .find('\n')
                .map(|i| offset + i)
                .unwrap_or(rec.text.len());
            hits.push(SearchHit {
                record_id: rec.id.clone(),
                kind: rec.kind,
                revision: rec.revision,
                anchor: rec.anchor(offset),
                excerpt: rec.text[start..end].trim().to_string(),
                score,
            });
        }
        hits.sort_by(|a, b| b.score.cmp(&a.score).then(a.record_id.cmp(&b.record_id)));
        hits.truncate(limit);
        Ok(hits)
    }

    /// Shared pin contract: pins the exact current revision of a record.
    pub fn pin(&mut self, record_id: &str) -> Result<Pin> {
        let rec = self.get(record_id)?.clone();
        let pin = Pin {
            record_id: rec.id.clone(),
            kind: rec.kind,
            revision: rec.revision,
            anchor: rec.anchor(0),
            excerpt_hash: content_hash(&rec.text),
        };
        if !self.pins.contains(&pin) {
            self.pins.push(pin.clone());
        }
        Ok(pin)
    }

    /// Shared branch contract (order 02): either revision may be opened as a
    /// new branch; the branch keeps its parent, including after restore
    /// (restore = re-reading the stored record; parent is stored, not derived).
    pub fn branch(&mut self, record_id: &str, new_text: Option<&str>) -> Result<Record> {
        let src = self.get(record_id)?.clone();
        self.branch_seq += 1;
        let mut rec = Record::new(
            &format!("{}-branch-{}", src.id, self.branch_seq),
            src.kind,
            new_text.unwrap_or(&src.text),
        );
        rec.parent = Some(src.id.clone());
        rec.attrs = src.attrs.clone();
        self.records.insert(rec.id.clone(), rec.clone());
        Ok(rec)
    }

    // ---- Order 01: Ghost margin -------------------------------------------
    /// Hold a line: reveal which pinned passage it came from. The cursor is
    /// carried through untouched; `release` returns it exactly.
    pub fn ghost_hold(&self, line: &str, cursor: Cursor) -> Option<GhostView> {
        let needle = line.trim();
        if needle.is_empty() {
            return None;
        }
        for pin in &self.pins {
            if let Ok(rec) = self.get(&pin.record_id) {
                if rec.revision == pin.revision && rec.text.lines().any(|l| l.trim() == needle) {
                    return Some(GhostView {
                        pin: pin.clone(),
                        source_excerpt: needle.to_string(),
                        cursor,
                    });
                }
            }
        }
        None
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cursor {
    pub line: usize,
    pub column: usize,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GhostView {
    pub pin: Pin,
    pub source_excerpt: String,
    cursor: Cursor,
}
impl GhostView {
    /// Release: return to exactly the same cursor position.
    pub fn release(self) -> Cursor {
        self.cursor
    }
}

// ---- Order 02: Alternate ending -------------------------------------------
/// Slide between revisions of one ending, then open either as a branch.
#[derive(Debug, Clone)]
pub struct EndingSlider {
    pub revisions: Vec<Record>,
    pub index: usize,
}
impl EndingSlider {
    pub fn new(revisions: Vec<Record>) -> Result<Self> {
        if revisions.is_empty() {
            return Err(Error::Empty("revisions"));
        }
        Ok(EndingSlider {
            revisions,
            index: 0,
        })
    }
    pub fn current(&self) -> &Record {
        &self.revisions[self.index]
    }
    /// Slide, clamped at both ends (no wrap, no panic).
    pub fn slide(&mut self, delta: i32) -> &Record {
        let max = self.revisions.len() as i32 - 1;
        self.index = (self.index as i32 + delta).clamp(0, max) as usize;
        self.current()
    }
    /// Open the currently shown revision as a new branch in the workspace.
    pub fn open_as_branch(&self, ws: &mut Workspace) -> Result<Record> {
        let cur = self.current().clone();
        if ws.get(&cur.id).is_err() {
            ws.add(cur.clone());
        }
        ws.branch(&cur.id, None)
    }
}

// ---- Order 03: Colour witness ---------------------------------------------
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColourPin {
    pub character: String,
    pub colour_name: String,
    pub swatch_hex: String,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ColourVerdict {
    Consistent,
    /// A later explicit colour differs: flag as a question, never recolour.
    Question {
        pinned: String,
        observed: String,
    },
    /// No explicit colour attribute: UNKNOWN, not a mismatch.
    Unknown,
}
pub fn pin_colour(character: &str, colour_name: &str, swatch_hex: &str) -> ColourPin {
    ColourPin {
        character: character.into(),
        colour_name: colour_name.into(),
        swatch_hex: swatch_hex.into(),
    }
}
/// Check a later record against the pin. Reads only the explicit `colour`
/// attribute for the same character; mutates nothing — the art record is
/// borrowed immutably, so automatic recolouring is unrepresentable here.
pub fn colour_witness(pin: &ColourPin, later: &Record) -> ColourVerdict {
    if later.attrs.get("character").map(|s| s.as_str()) != Some(pin.character.as_str()) {
        return ColourVerdict::Unknown;
    }
    match later.attrs.get("colour") {
        None => ColourVerdict::Unknown,
        Some(c) if c.eq_ignore_ascii_case(&pin.colour_name) => ColourVerdict::Consistent,
        Some(c) => ColourVerdict::Question {
            pinned: pin.colour_name.clone(),
            observed: c.clone(),
        },
    }
}

// ---- Order 04: Pocket stage ------------------------------------------------
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SceneCard {
    pub event_id: String,
    pub title: String,
    pub x: i32,
    pub y: i32,
    /// Local schedule slot the user is playing with; not a booking.
    pub local_slot: String,
}
pub fn pocket_stage(event: &Record, slot: &str) -> SceneCard {
    SceneCard {
        event_id: event.id.clone(),
        title: event.text.lines().next().unwrap_or("").trim().to_string(),
        x: 0,
        y: 0,
        local_slot: slot.into(),
    }
}
impl SceneCard {
    /// Dragging / rescheduling locally is always free and side-effect-free.
    pub fn drag(&mut self, x: i32, y: i32) {
        self.x = x;
        self.y = y;
    }
    pub fn play_schedule(&mut self, slot: &str) {
        self.local_slot = slot.into();
    }
    /// A real booking is a separate, explicitly approved act. Without the
    /// approval flag this is denied — local play can never become a booking.
    pub fn request_booking(&self, separately_approved: bool) -> Result<String> {
        if !separately_approved {
            return Err(Error::Denied("real booking requires separate approval"));
        }
        Ok(format!(
            "booking-request:{}@{}",
            self.event_id, self.local_slot
        ))
    }
}

// ---- Order 05: Weather dial -------------------------------------------------
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Weather {
    pub sky: &'static str,
    pub lamp: &'static str,
    pub palette: &'static str,
    /// Always present, including in quiet mode.
    pub text_equivalent: String,
    pub quiet: bool,
}
/// A chosen goal's progress (0..=100, clamped) drives an original sky/lamp/
/// palette. Quiet mode freezes the visuals at the calm state; the text
/// equivalent still reports progress. No reward, no punishment, no meter
/// loss: this is a pure function of (progress, quiet).
pub fn weather_dial(progress_pct: u32, quiet: bool) -> Weather {
    let p = progress_pct.min(100);
    let (sky, lamp, palette) = if quiet {
        ("still grey-blue", "steady", "muted")
    } else {
        match p {
            0..=24 => ("overcast", "dim", "slate"),
            25..=49 => ("brightening", "warm", "amber-slate"),
            50..=74 => ("clearing", "bright", "gold-blue"),
            _ => ("clear", "lantern-lit", "gold"),
        }
    };
    Weather {
        sky,
        lamp,
        palette,
        text_equivalent: format!("goal {p}% — sky {sky}, lamp {lamp}, palette {palette}"),
        quiet,
    }
}

// ---- Order 06: Odd couples ---------------------------------------------------
/// Deterministic xorshift64* — same seed, same pairing, on every machine.
pub fn next_rand(state: &mut u64) -> u64 {
    let mut x = if *state == 0 {
        0x9e37_79b9_7f4a_7c15
    } else {
        *state
    };
    x ^= x >> 12;
    x ^= x << 25;
    x ^= x >> 27;
    *state = x;
    x.wrapping_mul(0x2545_f491_4f6c_dd1d)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OddCouple {
    pub seed: u64,
    pub sketch_id: String,
    pub note_id: String,
    /// Source links (stable anchors) for both sides.
    pub sketch_anchor: String,
    pub note_anchor: String,
    pub lock_sketch: bool,
    pub lock_note: bool,
}

/// Pair a selected sketch with an unrelated note from the same approved
/// workspace (the caller supplies the admitted pool). Seed is shown.
pub fn odd_couple(seed: u64, sketch: &Record, notes: &[Record]) -> Result<OddCouple> {
    if notes.is_empty() {
        return Err(Error::Empty("note pool"));
    }
    let mut state = seed;
    let note = &notes[(next_rand(&mut state) % notes.len() as u64) as usize];
    Ok(OddCouple {
        seed,
        sketch_id: sketch.id.clone(),
        note_id: note.id.clone(),
        sketch_anchor: sketch.anchor(0),
        note_anchor: note.anchor(0),
        lock_sketch: false,
        lock_note: false,
    })
}

impl OddCouple {
    /// Reroll the unlocked side(s) only. A locked side never moves; the new
    /// seed is recorded so the result stays reproducible.
    pub fn reroll(&mut self, new_seed: u64, sketches: &[Record], notes: &[Record]) -> Result<()> {
        if sketches.is_empty() || notes.is_empty() {
            return Err(Error::Empty("reroll pool"));
        }
        let mut state = new_seed;
        if !self.lock_sketch {
            let s = &sketches[(next_rand(&mut state) % sketches.len() as u64) as usize];
            self.sketch_id = s.id.clone();
            self.sketch_anchor = s.anchor(0);
        }
        if !self.lock_note {
            let n = &notes[(next_rand(&mut state) % notes.len() as u64) as usize];
            self.note_id = n.id.clone();
            self.note_anchor = n.anchor(0);
        }
        self.seed = new_seed;
        Ok(())
    }
}

/// The two real records that traverse the same search/pin contracts:
/// an Indy passage (personas/indy.md creed) and a BLINK note
/// (war-chest blink-framework REA capability inventory). Text is loaded
/// from fixture files by the CLI; this constructor is the shared shape.
pub fn seeded_workspace(indy_text: &str, blink_text: &str) -> Workspace {
    let mut ws = Workspace::new();
    ws.add(
        Record::new("indy-creed", SourceKind::IndyPassage, indy_text)
            .with_attr("character", "Indy")
            .with_attr("colour", "blue"),
    );
    ws.add(Record::new(
        "blink-note-1",
        SourceKind::BlinkNote,
        blink_text,
    ));
    ws
}
