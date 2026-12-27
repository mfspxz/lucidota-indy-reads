//! Real invocation proof: runs orders 01–06 end-to-end over one real Indy
//! passage + one BLINK note through the same search/pin/branch contracts.
//! Usage: cargo run --release   (fixtures resolved relative to crate root,
//! or pass a fixtures dir as argv[1])

use indy_experience::*;
use std::path::{Path, PathBuf};

fn fixture(dir: &Path, name: &str) -> String {
    std::fs::read_to_string(dir.join(name))
        .unwrap_or_else(|e| panic!("read fixture {name}: {e}"))
        .trim()
        .to_string()
}

fn main() {
    let dir = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures"));
    let indy = fixture(&dir, "indy-passage.txt");
    let blink = fixture(&dir, "blink-note.txt");
    let mut ws = seeded_workspace(&indy, &blink);

    // Shared contract: same search + pin path for Indy passage and BLINK note.
    for (q, id) in [("UNKNOWN", "indy-creed"), ("inboxes", "blink-note-1")] {
        let hits = ws.search(q, 50).expect("search");
        assert_eq!(hits[0].record_id, id);
        let pin = ws.pin(id).expect("pin");
        println!(
            "search+pin q={q:?} hit={} anchor={} pin={}@r{} hash={:016x}",
            hits[0].record_id, hits[0].anchor, pin.record_id, pin.revision, pin.excerpt_hash
        );
    }

    // 01 Ghost margin: hold a line, release to the exact cursor.
    let cursor = Cursor { line: 2, column: 7 };
    let ghost = ws.ghost_hold("UNKNOWN ≠ FALSE", cursor).expect("ghost");
    println!(
        "01 ghost-margin source={} excerpt={:?}",
        ghost.pin.anchor, ghost.source_excerpt
    );
    assert_eq!(ghost.release(), cursor);
    println!("01 ghost-margin released cursor=line2,col7 exact");

    // 02 Alternate ending: slide revisions, branch either, parent kept.
    let mut alt = Record::new("indy-creed", SourceKind::IndyPassage, &indy);
    alt.revision = 2;
    alt.text = format!("{indy}\nINTERESTING ≠ PROVEN");
    let mut slider = EndingSlider::new(vec![ws.get("indy-creed").unwrap().clone(), alt]).unwrap();
    println!("02 alternate-ending slide->r{}", slider.slide(1).revision);
    let branch = slider.open_as_branch(&mut ws).unwrap();
    println!(
        "02 alternate-ending branch={} parent={:?}",
        branch.id, branch.parent
    );
    assert_eq!(branch.parent.as_deref(), Some("indy-creed"));
    assert_eq!(ws.get(&branch.id).unwrap().parent, branch.parent); // restored keeps parent

    // 03 Colour witness: pin blue to Indy; later red flags a question, art untouched.
    let pin = pin_colour("Indy", "blue", "#2456c8");
    let later = Record::new("scene-2", SourceKind::Note, "Indy under a red lantern")
        .with_attr("character", "Indy")
        .with_attr("colour", "red");
    let before = later.clone();
    println!(
        "03 colour-witness verdict={:?}",
        colour_witness(&pin, &later)
    );
    assert_eq!(later, before, "art must never be recoloured automatically");

    // 04 Pocket stage: drag + local schedule free; booking needs separate approval.
    let event = Record::new(
        "civic-ferry",
        SourceKind::CivicEvent,
        "Ferry dock lantern walk",
    );
    let mut card = pocket_stage(&event, "Sat 19:00");
    card.drag(120, 40);
    card.play_schedule("Sun 10:00");
    println!(
        "04 pocket-stage card={} at=({}, {}) slot={} booking_unapproved={:?}",
        card.event_id,
        card.x,
        card.y,
        card.local_slot,
        card.request_booking(false).unwrap_err().to_string()
    );
    println!(
        "04 pocket-stage booking_approved={}",
        card.request_booking(true).unwrap()
    );

    // 05 Weather dial: goal drives sky/lamp/palette; quiet + text equivalent.
    for (p, quiet) in [(10, false), (80, false), (80, true)] {
        let w = weather_dial(p, quiet);
        println!("05 weather-dial {}", w.text_equivalent);
    }

    // 06 Odd couples: seeded pairing, both anchors, lock sketch + reroll note.
    let sketch = Record::new("sketch-lantern", SourceKind::Sketch, "lantern sketch");
    let notes: Vec<Record> = (1..=4)
        .map(|i| Record::new(&format!("note-{i}"), SourceKind::Note, "unrelated note"))
        .collect();
    let sketches = vec![sketch.clone()];
    let mut couple = odd_couple(42, &sketch, &notes).unwrap();
    println!(
        "06 odd-couples seed={} sketch={} note={}",
        couple.seed, couple.sketch_anchor, couple.note_anchor
    );
    couple.lock_sketch = true;
    couple.reroll(7, &sketches, &notes).unwrap();
    println!(
        "06 odd-couples reroll seed={} sketch={} (locked) note={}",
        couple.seed, couple.sketch_anchor, couple.note_anchor
    );
    assert_eq!(couple.sketch_id, "sketch-lantern");

    println!("ALL ORDERS 01-06 OK");
}
