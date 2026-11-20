//! The talk group's pure law against the JS (conformance/assets/enh_talk.mjs): the dialog, talk panel, level-up,
//! leveling choice, death, chargen, book, chronicle, port and Plus pad tables and helpers. Skips without the fixture.
use std::collections::BTreeSet;

use dfo_ui_enhanced::talk::{
    book, chargen, chargen_custom, chronicle, cursor, death, dialog, level_up, leveling_choice, pad, pad_binds, port,
    ports, talk_panel,
};
use serde_json::{json, Value};

fn fixture() -> Option<Value> {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/enh_talk.json");
    let Ok(text) = std::fs::read_to_string(&p) else {
        eprintln!("no {}, skipped", p.display());
        return None;
    };
    Some(serde_json::from_str(&text).unwrap())
}

fn f64s(v: &Value) -> Vec<f64> {
    v.as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect()
}

#[test]
fn dialog_and_talk_match() {
    let Some(f) = fixture() else { return };
    let d = &f["dialog"];
    for (i, l) in dialog::BUTTON_LABELS.iter().enumerate() {
        assert_eq!(d["labels"][i.to_string()], *l);
    }
    assert_eq!(d["labels"].as_object().unwrap().len(), dialog::BUTTON_LABELS.len());
    for n in 0..22u8 {
        assert_eq!(d["keys"].get(n.to_string()).and_then(Value::as_str), dialog::button_key(n), "{n}");
        assert_eq!(d["primary"].as_array().unwrap().contains(&json!(n)), dialog::is_primary(n));
    }
    assert_eq!(d["watchdogMs"], dialog::DIALOG_WATCHDOG_MS);
    for c in d["choice"].as_array().unwrap() {
        let (key, label) = dialog::choice_label(c[0].as_str().unwrap());
        assert_eq!(
            (key.as_deref(), label.as_str()),
            (c[1]["key"].as_str(), c[1]["label"].as_str().unwrap()),
            "{}",
            c[0]
        );
    }
    for c in d["fits"].as_array().unwrap() {
        let b = dialog::MessageBox {
            buttons: c[0].as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as u8).collect(),
            image: c[1].as_bool().unwrap(),
            ..Default::default()
        };
        assert_eq!(dialog::dialog_fits(&b), c[2].as_bool().unwrap(), "{c}");
    }
    assert_eq!(f["talk"]["categories"], json!(talk_panel::CATEGORY_BUTTONS));
    assert_eq!(f["talk"]["tones"], json!(talk_panel::TONE_LABELS));
}

#[test]
fn level_up_and_leveling_match() {
    let Some(f) = fixture() else { return };
    let l = &f["levelUp"];
    for c in l["crowns"].as_array().unwrap() {
        let crown = level_up::Crown {
            lane: c[0]["lane"].as_str().unwrap().into(),
            from: c[0]["from"].as_u64().unwrap() as u32,
            to: c[0]["to"].as_u64().unwrap() as u32,
            health: c[0]["health"].as_i64().map(|h| h as i32),
            ..Default::default()
        };
        assert_eq!(level_up::crown_title(&crown), c[1].as_str().unwrap());
    }
    assert_eq!(l["ask"], json!([level_up::ASK_ONE, level_up::STAR_HOWTO, level_up::ASK_DONE, level_up::ASK_VIEW]));
    assert_eq!(l["statKeys"], json!(level_up::STAT_KEYS));
    assert_eq!(l["maxStat"].as_f64().unwrap(), level_up::MAX_STAT_VALUE);
    assert_eq!(l["laneOghma"], level_up::LANE_OGHMA);
    let fig = &l["figure"];
    assert_eq!((fig["box"]["w"].as_f64().unwrap(), fig["box"]["h"].as_f64().unwrap()), level_up::FIGURE_BOX);
    for (i, k) in level_up::STAT_KEYS.iter().enumerate() {
        assert_eq!(
            (fig["stars"][k]["x"].as_f64().unwrap(), fig["stars"][k]["y"].as_f64().unwrap()),
            level_up::STARS[i],
            "{k}"
        );
    }
    let edges: Vec<(usize, usize)> = fig["edges"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| {
            let at = |n: &Value| level_up::STAT_KEYS.iter().position(|k| *k == n.as_str().unwrap()).unwrap();
            (at(&e[0]), at(&e[1]))
        })
        .collect();
    assert_eq!(edges, level_up::EDGES);
    let t = &f["leveling"]["text"];
    let ft = leveling_choice::FaceText::default();
    assert_eq!(
        [&t["eyebrow"], &t["title"], &t["lead"], &t["pick"], &t["hint"]],
        [&json!(ft.eyebrow), &json!(ft.title), &json!(ft.lead), &json!(ft.pick), &json!(ft.hint)]
    );
    for (id, tag) in f["leveling"]["tags"].as_object().unwrap() {
        assert_eq!(leveling_choice::face_tag(id), tag.as_str().unwrap());
    }
    assert_eq!(f["leveling"]["watchdogMs"], leveling_choice::LEVELING_FACE_WATCHDOG_MS);
}

#[test]
fn death_and_chargen_match() {
    let Some(f) = fixture() else { return };
    assert_eq!(f["death"]["id"], death::ENHANCED_DEATH_ID);
    for c in f["death"]["keys"].as_array().unwrap() {
        let a = &c[0];
        let keys = death::death_keys(a[0].as_str().unwrap(), a[1].as_bool().unwrap(), a[2].as_bool().unwrap());
        let js: Vec<(String, String, bool)> = c[1]
            .as_array()
            .unwrap()
            .iter()
            .map(|k| {
                (
                    k["key"].as_str().unwrap().into(),
                    k["word"].as_str().unwrap().into(),
                    k["confirm"].as_bool().unwrap_or(false),
                )
            })
            .collect();
        let rs: Vec<(String, String, bool)> = keys.iter().map(|k| (k.key.into(), k.word.into(), k.confirm)).collect();
        assert_eq!(rs, js, "{a}");
    }
    let g = &f["chargen"];
    let rail: Vec<Value> =
        chargen::STAGE_RAIL.iter().map(|s| json!({"id": s.id, "label": s.label, "states": s.states})).collect();
    assert_eq!(g["rail"], json!(rail));
    assert_eq!(g["ways"], json!(chargen::CLASS_WAYS));
    assert_eq!(g["fileExt"], chargen::CLASS_FILE_EXT);
    let groups: Vec<&str> = chargen_custom::REP_GROUPS.iter().map(|g| g.0).collect();
    assert_eq!(g["repGroups"], json!(groups));
    assert_eq!(g["repMax"], chargen_custom::REP_MAX);
    for c in g["fileNames"].as_array().unwrap() {
        assert_eq!(chargen::class_file_name(c[0].as_str().unwrap_or("")), c[1].as_str().unwrap(), "{}", c[0]);
    }
    for c in g["leading"].as_array().unwrap() {
        let v: Vec<i32> = c[0].as_array().unwrap().iter().map(|x| x.as_i64().unwrap() as i32).collect();
        let career: [i32; 8] = v.try_into().unwrap();
        assert_eq!(json!(chargen::leading_attributes(&career, 3)), c[1]);
    }
    for c in g["untangle"].as_array().unwrap() {
        let plates: Vec<chargen::Plate> = c[0]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| chargen::Plate {
                x: p["x"].as_f64().unwrap(),
                y: p["y"].as_f64().unwrap(),
                w: p["w"].as_f64().unwrap(),
                h: p["h"].as_f64().unwrap(),
                inert: p["inert"].as_bool().unwrap(),
            })
            .collect();
        let js: Vec<(f64, f64)> =
            c[1].as_array().unwrap().iter().map(|q| (q[0].as_f64().unwrap(), q[1].as_f64().unwrap())).collect();
        assert_eq!(chargen::untangle_labels(&plates, 100.0, 60.0, 4.0), js);
    }
}

#[test]
fn book_matches() {
    let Some(f) = fixture() else { return };
    let b = &f["book"];
    let li = &b["leafInset"];
    assert_eq!(
        f64s(&json!([li["x"], li["y"], li["w"], li["h"]])),
        [book::LEAF_INSET.0, book::LEAF_INSET.1, book::LEAF_INSET.2, book::LEAF_INSET.3]
    );
    assert_eq!(b["faceOfPrefix"].as_object().unwrap().len(), book::FACE_OF_PREFIX.len());
    for (i, (scale, weight)) in book::FACE_OF_PREFIX.iter().enumerate() {
        let js = &b["faceOfPrefix"][i.to_string()];
        assert_eq!((js["scale"].as_f64().unwrap(), js["weight"].as_u64().unwrap()), (*scale, *weight as u64), "{i}");
    }
    for c in b["pages"].as_array().unwrap() {
        let placed: Vec<book::Placed> = c[0]
            .as_array()
            .unwrap()
            .iter()
            .map(|l| book::Placed {
                rows: l["rows"].as_array().unwrap().iter().map(|r| r.as_str().unwrap().into()).collect(),
                center: l["center"].as_bool().unwrap(),
                face: l["face"].as_u64().unwrap() as u8,
                row_h: l["rowH"].as_f64().unwrap(),
                color: None,
            })
            .collect();
        let rs: Vec<Vec<Value>> = book::paginate_book(&placed, c[1].as_f64().unwrap())
            .iter()
            .map(|p| p.iter().map(|r| json!([r.text, r.center, r.row_h, r.y])).collect())
            .collect();
        let js: Vec<Vec<Value>> = c[2]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| p.as_array().unwrap().iter().map(|r| json!([r[0], r[1], r[2].as_f64(), r[3].as_f64()])).collect())
            .collect();
        assert_eq!(rs, js);
    }
    for c in b["bodySize"].as_array().unwrap() {
        assert_eq!(book::body_size(c[0].as_f64().unwrap(), c[1].as_f64().unwrap()), c[2].as_f64().unwrap(), "{c}");
    }
    for c in b["uiScale"].as_array().unwrap() {
        assert_eq!(
            book::ui_scale(c[0].as_f64().unwrap(), c[1].as_f64().unwrap(), c[2].as_f64().unwrap()),
            c[3].as_f64().unwrap(),
            "{c}"
        );
    }
    for c in b["leafSize"].as_array().unwrap() {
        let js = (c[2]["pw"].as_f64().unwrap(), c[2]["ph"].as_f64().unwrap());
        assert_eq!(book::leaf_size(c[0].as_f64().unwrap(), c[1].as_f64().unwrap()), js, "{c}");
    }
    // the JS answers only whether it took the key
    for c in b["keys"].as_array().unwrap() {
        assert_eq!(book::book_key(c[0].as_str().unwrap()).is_some(), c[1].as_bool().unwrap(), "{}", c[0]);
    }
}

#[test]
fn chronicle_and_port_match() {
    let Some(f) = fixture() else { return };
    let c = &f["chronicle"];
    assert_eq!(c["sections"], json!(chronicle::CHRONICLE_SECTIONS));
    assert_eq!(c["people"], json!(chronicle::PEOPLE_SECTION));
    for e in c["entries"].as_array().unwrap() {
        let tokens: Vec<chronicle::Token> = e[0]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| chronicle::Token {
                formatting: t["formatting"].as_str().unwrap().into(),
                text: t["text"].as_str().unwrap().into(),
            })
            .collect();
        let (head, body) = chronicle::chronicle_entry(&tokens);
        assert_eq!(json!({"head": head, "body": body}), e[1]);
        assert_eq!(json!(chronicle::chronicle_lines(&tokens)), e[2]);
    }
    assert_eq!(c["foldKey"], chronicle::fold_key("quests", 2));
    let mut store = BTreeSet::new();
    chronicle::toggle_fold(&mut store, "notes", 1);
    assert_eq!(json!(store), c["afterToggle"]);
    chronicle::set_section_fold(&mut store, "notes", 3, true);
    assert_eq!(chronicle::all_folded(&store, "notes", 3), c["allShut"].as_bool().unwrap());
    chronicle::set_section_fold(&mut store, "notes", 3, false);
    assert_eq!(json!(store), c["afterOpen"]);

    let p = &f["port"];
    assert_eq!(p["watchdogMs"], port::PORT_WATCHDOG_MS);
    let h = &p["holdRepeat"];
    assert_eq!((h["delay"].clone(), h["every"].clone(), h["fast"].clone(), h["fastAfter"].clone()), {
        let (a, b, c, d) = port::HOLD_REPEAT;
        (json!(a), json!(b), json!(c), json!(d))
    });
    for d in p["delays"].as_array().unwrap() {
        assert_eq!(json!(port::hold_repeat_delay(d[0].as_u64().unwrap() as u32)), d[1]);
    }
    for s in p["spins"].as_array().unwrap() {
        assert_eq!(json!(port::typed_spin_value(s[0].as_str().unwrap())), s[1], "{}", s[0]);
    }
    let (x, y) = port::centre_of([10.0, 20.0, 30.0, 10.0], 100.0, 50.0);
    assert_eq!(f64s(&p["centre"]), [x, y]);
    assert_eq!(p["kinds"], json!(ports::PORT_KINDS));
}

#[test]
fn pad_and_binds_match() {
    let Some(f) = fixture() else { return };
    let p = &f["pad"];
    assert_eq!(p["layoutVersion"], pad::PLUS_PAD_LAYOUT_VERSION);
    assert_eq!(p["layout"], json!(pad::PLUS_PAD_LAYOUT));
    assert_eq!(p["ui"], json!(pad::PLUS_PAD_UI));
    assert_eq!(p["retired"], json!(pad::PLUS_PAD_RETIRED));
    assert_eq!(p["crossbarSize"], pad::CROSSBAR_SIZE);
    assert_eq!(p["crossbarSet"], pad::CROSSBAR_SET);
    assert_eq!(p["crossbarPos"], json!(pad::CROSSBAR_POS));
    assert_eq!(p["crossbarHold"], json!(pad::CROSSBAR_HOLD));
    for c in p["codeOf"].as_array().unwrap() {
        assert_eq!(json!(pad::crossbar_code_of(c[0].as_u64().unwrap() as usize)), c[1]);
    }
    for c in p["slots"].as_array().unwrap() {
        assert_eq!(json!(pad::crossbar_slot(c[0].as_u64().unwrap() as usize, c[1].as_str().unwrap())), c[2]);
    }
    assert_eq!(p["dpadActions"], json!(pad::PLUS_DPAD_ACTIONS));
    assert_eq!(p["dpadCodes"], json!(pad::DPAD_CODES));
    let defaults: Vec<Value> = pad::PLUS_DPAD_DEFAULTS.iter().map(|d| json!({"tap": d.tap, "hold": d.hold})).collect();
    assert_eq!(p["dpadDefaults"], json!(defaults));
    assert_eq!(p["dpadChoices"], json!(pad::DPAD_CHOICES));
    for c in p["choiceWords"].as_array().unwrap() {
        assert_eq!(pad::dpad_choice_word(c[0].as_str()), c[1].as_str().unwrap());
    }
    assert_eq!(f64s(&p["sens"]), [pad::STICK_SENS_MIN, pad::STICK_SENS_MAX]);
    for c in p["sticks"].as_array().unwrap() {
        let (x, y) = pad::scale_stick(c[0].as_f64().unwrap(), c[1].as_f64().unwrap(), c[2].as_f64().unwrap());
        assert_eq!([x, y].to_vec(), f64s(&c[3]), "{c}");
    }
    assert_eq!(p["loot"], json!(pad::LOOT_DPAD));
    assert_eq!(p["helm"], json!(pad::HELM_DPAD));
    assert_eq!(p["tabGroups"], json!(pad::TAB_GROUPS));
    let prompts = |rows: Vec<pad::Prompt>| json!(rows.iter().map(|(c, w)| json!([c, w])).collect::<Vec<_>>());
    assert_eq!(p["lockPrompts"][0], prompts(pad::lock_prompts(false, "JoystickButton0", "JoystickButton1")));
    assert_eq!(p["lockPrompts"][1], prompts(pad::lock_prompts(true, "JoystickButton0", "JoystickButton1")));
    assert_eq!(p["lootPrompts"], prompts(pad::loot_prompts("JoystickButton0")));
    for c in p["windowPrompts"].as_array().unwrap() {
        let o = &c[0];
        let hotbar = match o["hotbar"].as_str() {
            Some("off") => Some(pad::Hotbar::Off),
            Some("on") => Some(pad::Hotbar::On),
            Some("hand") => Some(pad::Hotbar::Hand),
            Some("handxb") => Some(pad::Hotbar::HandCrossbar),
            _ => None,
        };
        let w = pad::WindowPrompts {
            tabs: o["tabs"].as_bool().unwrap_or(false),
            quick: o["quick"].as_bool().unwrap_or(false),
            back: o["back"].as_bool().unwrap_or(true),
            hotbar,
            ..Default::default()
        };
        assert_eq!(prompts(pad::window_prompts(w)), c[1], "{o}");
    }

    let b = &f["binds"];
    let rows: Vec<Value> = pad_binds::bind_rows()
        .iter()
        .map(|r| json!({"id": r.id, "label": r.label, "sec": r.sec, "ui": r.ui, "keep": r.keep}))
        .collect();
    assert_eq!(b["rows"], json!(rows));
    for c in b["refusals"].as_array().unwrap() {
        let rs = match c[0].as_str() {
            Some(code) => pad_binds::bind_refusal(code, c[1].as_bool().unwrap()),
            None => Some("not a controller button"),
        };
        assert_eq!(json!(rs), c[2], "{c}");
    }
    let none = vec![None; pad_binds::bind_rows().len()];
    let legend: Vec<Value> = pad_binds::plus_pad_legend(&none, false, &pad::PLUS_DPAD_DEFAULTS)
        .into_iter()
        .map(|(c, w)| json!([c, w]))
        .collect();
    assert_eq!(b["legendEmpty"], json!(legend));

    assert_eq!(f["cursor"]["point"], cursor::GAUNTLET_POINT);
    assert_eq!(f["cursor"]["press"], cursor::GAUNTLET_PRESS);
    assert_eq!(f64s(&f["cursor"]["hotspot"]), [cursor::CURSOR_HOTSPOT.0, cursor::CURSOR_HOTSPOT.1]);
}
