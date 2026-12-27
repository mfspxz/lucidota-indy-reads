use indy_experience::*;

fn ws() -> Workspace {
    seeded_workspace(
        include_str!("../fixtures/indy-passage.txt").trim(),
        include_str!("../fixtures/blink-note.txt").trim(),
    )
}

#[test]
fn shared_search_pin_indy_and_blink() {
    let mut w = ws();
    let h = w.search("unknown", 50).unwrap();
    assert_eq!(h[0].record_id, "indy-creed");
    assert_eq!(h[0].kind, SourceKind::IndyPassage);
    let h = w.search("INBOXES", 50).unwrap();
    assert_eq!(h[0].record_id, "blink-note-1");
    assert_eq!(h[0].kind, SourceKind::BlinkNote);
    assert_eq!(w.pin("indy-creed").unwrap().revision, 1);
    assert_eq!(w.pin("blink-note-1").unwrap().kind, SourceKind::BlinkNote);
    assert!(w.search(&"x".repeat(257), 50).is_err());
    assert!(w.search("the", 999).unwrap().len() <= 50);
}

#[test]
fn identical_lines_reopen_selected_occurrence() {
    // Falsifier (Threadbase): two identical lines, anchors must differ and
    // pin must bind the selected record, not its lookalike.
    let mut w = Workspace::new();
    w.add(Record::new("a", SourceKind::Note, "lantern"));
    w.add(Record::new("b", SourceKind::Note, "lantern"));
    let hits = w.search("lantern", 50).unwrap();
    assert_eq!(hits.len(), 2);
    assert_ne!(hits[0].anchor, hits[1].anchor);
    assert_eq!(w.pin("b").unwrap().record_id, "b");
}

#[test]
fn order01_ghost_margin_exact_cursor() {
    let mut w = ws();
    w.pin("indy-creed").unwrap();
    let cursor = Cursor {
        line: 3,
        column: 11,
    };
    let g = w.ghost_hold("INTERESTING ≠ TRUE", cursor).unwrap();
    assert_eq!(g.pin.record_id, "indy-creed");
    assert_eq!(g.release(), cursor);
    assert!(w.ghost_hold("not a pinned line", cursor).is_none());
}

#[test]
fn order02_alternate_ending_branch_keeps_parent() {
    let mut w = ws();
    let mut r2 = w.get("indy-creed").unwrap().clone();
    r2.revision = 2;
    r2.text.push_str("\nalt ending");
    let mut s = EndingSlider::new(vec![w.get("indy-creed").unwrap().clone(), r2]).unwrap();
    assert_eq!(s.slide(5).revision, 2); // clamped
    assert_eq!(s.slide(-5).revision, 1);
    s.slide(1);
    let branch = s.open_as_branch(&mut w).unwrap();
    assert_eq!(branch.parent.as_deref(), Some("indy-creed"));
    // Restored (re-read from store) branch keeps its parent.
    assert_eq!(w.get(&branch.id).unwrap().parent, branch.parent);
}

#[test]
fn order03_colour_witness_flags_never_recolours() {
    let pin = pin_colour("Indy", "blue", "#2456c8");
    let red = Record::new("s2", SourceKind::Note, "red lantern scene")
        .with_attr("character", "Indy")
        .with_attr("colour", "red");
    let before = red.clone();
    assert_eq!(
        colour_witness(&pin, &red),
        ColourVerdict::Question {
            pinned: "blue".into(),
            observed: "red".into()
        }
    );
    assert_eq!(red, before);
    // Nickname/hypothetical in prose, no explicit attr: UNKNOWN, no rewrite.
    let prose =
        Record::new("s3", SourceKind::Note, "maybe Indy wore red?").with_attr("character", "Indy");
    assert_eq!(colour_witness(&pin, &prose), ColourVerdict::Unknown);
    let blue = Record::new("s4", SourceKind::Note, "x")
        .with_attr("character", "Indy")
        .with_attr("colour", "Blue");
    assert_eq!(colour_witness(&pin, &blue), ColourVerdict::Consistent);
}

#[test]
fn order04_pocket_stage_booking_needs_separate_approval() {
    let event = Record::new("ev1", SourceKind::CivicEvent, "Lantern walk\nSat");
    let mut card = pocket_stage(&event, "Sat 19:00");
    card.drag(10, 20);
    card.play_schedule("Sun 10:00");
    assert_eq!(
        (card.x, card.y, card.local_slot.as_str()),
        (10, 20, "Sun 10:00")
    );
    assert!(card.request_booking(false).is_err());
    assert_eq!(
        card.request_booking(true).unwrap(),
        "booking-request:ev1@Sun 10:00"
    );
}

#[test]
fn order05_weather_dial_quiet_and_text() {
    assert_eq!(weather_dial(0, false).sky, "overcast");
    assert_eq!(weather_dial(100, false).sky, "clear");
    assert_eq!(weather_dial(999, false).sky, "clear"); // clamped
    let q = weather_dial(100, true);
    assert_eq!(q.sky, "still grey-blue");
    assert!(q.text_equivalent.contains("100%"));
    // Pure function: replay gives identical result (no doubled reward).
    assert_eq!(weather_dial(50, false), weather_dial(50, false));
}

#[test]
fn order06_odd_couples_seed_lock_reroll() {
    let sketch = Record::new("sk1", SourceKind::Sketch, "sketch");
    let notes: Vec<Record> = (1..=6)
        .map(|i| Record::new(&format!("n{i}"), SourceKind::Note, "note"))
        .collect();
    let a = odd_couple(42, &sketch, &notes).unwrap();
    let b = odd_couple(42, &sketch, &notes).unwrap();
    assert_eq!(a, b); // same seed, same pairing
    assert_eq!(a.seed, 42);
    assert!(a.sketch_anchor.starts_with("sk1@r1"));
    let mut c = a.clone();
    c.lock_note = true;
    let locked_note = c.note_id.clone();
    let sketches = vec![
        sketch.clone(),
        Record::new("sk2", SourceKind::Sketch, "s2"),
        Record::new("sk3", SourceKind::Sketch, "s3"),
    ];
    c.reroll(99, &sketches, &notes).unwrap();
    assert_eq!(c.note_id, locked_note); // locked side never moves
    assert_eq!(c.seed, 99);
    assert!(odd_couple(1, &sketch, &[]).is_err());
}
