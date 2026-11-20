//! The scene doors' words and keyed choices (dfo_ui_systems::scene_doors) against the JS
//! (conformance/assets/scb_foes.mjs): INSTANCE_TEXT, takeWords and letterText. The hold door's words are
//! hand-checked against src/scenes/holdDoor.js (it does not load in Node without the generated firstVisitPins.js).
//! Skips the JS half when the fixture is missing.

use dfo_ui::talk::ChoiceIntent;
use dfo_ui_systems::scene_doors::{self as sd, instance_text as tx, InstanceRow};
use serde_json::Value;

fn fixture() -> Option<Value> {
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/assets/scb_foes.json");
    match std::fs::read_to_string(p) {
        Ok(s) => Some(serde_json::from_str(&s).unwrap()),
        Err(_) => {
            eprintln!("skip: no {p} (node conformance/run-part.mjs scb_foes)");
            None
        }
    }
}

#[test]
fn words_match_js() {
    let Some(fx) = fixture() else { return };
    let w = &fx["words"];
    let i = &w["instance"];
    for (got, k) in [
        (tx::LINE, "line"),
        (tx::HOLD_LINE, "holdLine"),
        (tx::PUBLIC, "public"),
        (tx::MINE, "mine"),
        (tx::CASTLE, "castle"),
        (tx::CASTLE_LINE, "castleLine"),
        (tx::LEAVE, "leave"),
        (tx::QUEST_HERE, "questHere"),
        (tx::QUEST_PUBLIC, "questPublic"),
        (tx::UNAVAILABLE, "unavailable"),
        (tx::REFUSED, "refused"),
    ] {
        assert_eq!(got, i[k], "{k}");
    }
    assert_eq!(tx::join("Ann"), i["join"]);
    for c in w["take"].as_array().unwrap() {
        let out = sd::take_words(c["ok"].as_bool().unwrap(), c["reason"].as_str(), c["title"].as_str().unwrap());
        assert_eq!(out, c["out"], "{c}");
    }
    for c in w["letters"].as_array().unwrap() {
        let rows: Vec<&str> = c["rows"].as_array().unwrap().iter().map(|r| r.as_str().unwrap()).collect();
        assert_eq!(sd::letter_text(&rows), c["out"], "{c}");
    }
}

/// src/scenes/instanceDoor.js `choose`: the lines, Digit1.. per row, Escape to leave; a castle-only door says what a castle is.
#[test]
fn instance_choice_rows() {
    let rows = [InstanceRow::Public, InstanceRow::Mine, InstanceRow::Join("Ann".into())];
    let win = sd::instance_choice("Castle Llugwych", false, true, &rows);
    assert_eq!(win.lines, ["Castle Llugwych", tx::LINE, tx::QUEST_PUBLIC]);
    let labels: Vec<_> = win.options.iter().map(|o| (o.code.as_str(), o.label.as_str())).collect();
    assert_eq!(
        labels,
        [
            ("Digit1", "1 - Public"),
            ("Digit2", "2 - Your instance"),
            ("Digit3", "3 - Ann's instance"),
            ("Escape", "Esc - Leave")
        ]
    );
    assert_eq!(win.key("Digit3"), ChoiceIntent::Pick("Digit3".into()));
    assert_eq!(sd::instance_pick(&rows, "Digit3"), Some(&InstanceRow::Join("Ann".into())));
    assert_eq!(sd::instance_pick(&rows, "Escape"), None);
    assert_eq!(sd::instance_pick(&rows, "Digit0"), None);
    let castle = sd::instance_choice("", false, false, &[InstanceRow::Public, InstanceRow::Castle]);
    assert_eq!(castle.lines, [tx::CASTLE_LINE]);
    let hold = sd::instance_choice("Privateer's Hold", true, false, &[InstanceRow::Mine]);
    assert_eq!(hold.lines[1], tx::HOLD_LINE);
}

/// src/scenes/holdDoor.js: every hull but the Rowboat carries a hold; the title is the ship's name's or the plain one.
#[test]
fn hold_door_words() {
    assert!(!sd::holds_cargo(0) && sd::holds_cargo(1) && sd::holds_cargo(4) && !sd::holds_cargo(5));
    assert_eq!(sd::hold_title(""), "Ship's hold");
    assert_eq!(sd::hold_title("Sea Wolf"), "Sea Wolf's hold");
}
