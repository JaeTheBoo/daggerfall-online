//! The game server's wire against the JS: conformance/fixtures/gs, written by conformance/gs.fixture.mjs.

use dfo_wire::gs::{self, down, js::js_eq, pure, up};
use serde_json::{json, Value};
use std::collections::BTreeSet;

fn fixture(name: &str) -> Value {
    let path = format!(
        "{}/../../conformance/fixtures/gs/{name}",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{path}: {e} (run node conformance/run-all.mjs)"));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// A case's direction: `down`, or `up` where the fixture leaves it out.
fn dir(c: &Value) -> &str {
    c["dir"].as_str().unwrap_or("up")
}

/// The JS item law's verdicts on the pieces the claims carry (`items.json`), by each piece's JSON text.
struct JsItemLaw(serde_json::Map<String, Value>);

impl gs::room::ItemLaw for JsItemLaw {
    fn judge(&self, record: &Value) -> gs::room::ItemVerdict {
        let text = serde_json::to_string(record).unwrap_or_default();
        match self.0.get(&text).and_then(Value::as_str) {
            Some("item") => gs::room::ItemVerdict::Item,
            Some("refused") => gs::room::ItemVerdict::Refused,
            Some("none") => gs::room::ItemVerdict::NotAnItem,
            _ => panic!("items.json holds no verdict on {text}"),
        }
    }
}

fn cases() -> Vec<Value> {
    fixture("cases.json")
        .as_array()
        .cloned()
        .unwrap_or_default()
}

#[test]
fn every_verdict_is_the_js_verdict() {
    let mut wrong = Vec::new();
    let all = cases();
    let law = JsItemLaw(
        fixture("items.json")
            .as_object()
            .cloned()
            .unwrap_or_default(),
    );
    for c in &all {
        let frame = &c["frame"];
        let got = match dir(c) {
            "up" => Some(up::read_up_with(frame, &law).is_ok()),
            _ => down::read_down(frame),
        };
        if got != c["ok"].as_bool() {
            wrong.push(format!("{} {} js {} rust {got:?}", dir(c), frame, c["ok"]));
        }
        // a stand's grant, read or ignored; each record of an act or a state, taken or passed over
        if frame["t"] == "stand"
            && dir(c) == "up"
            && gs::grant::stand_grant(frame) != (c["grant"] == true)
        {
            wrong.push(format!("grant {frame} js {}", c["grant"] == true));
        }
        if let Some(js) = c["records"].as_array() {
            let rust: Vec<Value> = frame["a"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|r| Value::Bool(up::act_record(r)))
                .collect();
            if &rust != js {
                wrong.push(format!("records {frame} js {js:?} rust {rust:?}"));
            }
        }
    }
    assert!(all.len() > 1000, "too few cases: {}", all.len());
    assert!(
        wrong.is_empty(),
        "{} of {} verdicts differ:\n{}",
        wrong.len(),
        all.len(),
        wrong[..wrong.len().min(40)].join("\n")
    );
}

#[test]
fn every_sample_round_trips_through_its_type() {
    let mut wrong = Vec::new();
    for c in cases().iter().filter(|c| c["sample"] == true) {
        let frame = &c["frame"];
        let back = if dir(c) == "up" {
            up::Up::from_value(frame).and_then(|f| serde_json::to_value(&f))
        } else {
            down::Down::from_value(frame).and_then(|f| serde_json::to_value(&f))
        };
        match back {
            Ok(v) if js_eq(&v, frame) => {}
            Ok(v) => wrong.push(format!("{frame}\n  came back {v}")),
            Err(e) => wrong.push(format!("{frame}\n  {e}")),
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn every_kind_has_a_sample_and_a_variant() {
    let kinds = fixture("kinds.json");
    let listed: BTreeSet<String> = kinds["kinds"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|k| {
            format!(
                "{}:{}",
                k["dir"].as_str().unwrap_or(""),
                k["t"].as_str().unwrap_or("")
            )
        })
        .collect();
    let sampled: BTreeSet<String> = cases()
        .iter()
        .filter(|c| c["sample"] == true)
        .map(|c| format!("{}:{}", dir(c), c["frame"]["t"].as_str().unwrap_or("")))
        .collect();
    assert_eq!(listed, sampled);
    assert!(kinds["kinds"]
        .as_array()
        .into_iter()
        .flatten()
        .all(|k| k["game_reached"] == true));
}

#[test]
fn a_frame_encodes_with_its_kind_first() {
    let renown = up::Up::Renown(up::Renown {
        order: "o.s".into(),
    })
    .encode()
    .unwrap_or_default();
    assert!(renown.starts_with(gs::door::RENOWN_HEAD), "{renown}");
    assert_eq!(
        up::Up::Rt(up::Rt { n: 17 }).encode().unwrap_or_default(),
        r#"{"t":"rt","n":17}"#
    );
    assert_eq!(
        up::Up::Sneak(up::Sneak {}).encode().unwrap_or_default(),
        r#"{"t":"sneak"}"#
    );
}

#[test]
fn the_server_closes_as_seats_js_closes() {
    let refused = |v: Value| up::read_up(&v).err().map(|r| (r.code, r.reason));
    assert_eq!(
        refused(json!({"t": "hit", "i": -1})),
        Some((4002, "bad hit".into()))
    );
    assert_eq!(
        refused(json!({"t": "in", "f": []})),
        Some((4002, "bad input".into()))
    );
    assert_eq!(
        refused(json!({"t": "hello", "room": "x"})),
        Some((4001, "hello first".into()))
    );
    assert_eq!(refused(json!("text")), Some((4001, "not a frame".into())));
    assert_eq!(refused(json!({"t": "nobody"})), None);
}

#[test]
fn the_batch_the_server_replays_is_the_js_batch() {
    let batches = fixture("batches.json");
    let list = batches.as_array().cloned().unwrap_or_default();
    assert!(!list.is_empty());
    for b in &list {
        let read =
            up::read_input_batch(&b["frame"]).map(|r| serde_json::to_value(r).unwrap_or_default());
        assert!(
            read.as_ref().is_some_and(|r| js_eq(r, &b["read"])),
            "{}\n rust {read:?}\n js {}",
            b["frame"],
            b["read"]
        );
    }
}

#[test]
fn the_constants_are_the_js_constants() {
    let c = fixture("constants.json");
    let n = |k: &str| c[k].as_f64().unwrap_or(f64::NAN);
    let strs = |k: &str| {
        c[k].as_array()
            .into_iter()
            .flatten()
            .map(|v| v.as_str().unwrap_or("").to_string())
            .collect::<Vec<_>>()
    };
    let nums = |k: &str| {
        c[k].as_array()
            .into_iter()
            .flatten()
            .map(|v| v.as_f64().unwrap_or(f64::NAN))
            .collect::<Vec<_>>()
    };
    let vals = |k: &str, names: &[&str]| {
        names
            .iter()
            .map(|n| c[k][n].as_f64().unwrap_or(f64::NAN))
            .collect::<Vec<_>>()
    };
    use gs::*;
    let pairs: &[(&str, f64)] = &[
        ("IN_FRAMES_MAX", IN_FRAMES_MAX as f64),
        ("IN_DT_MAX", IN_DT_MAX),
        ("COORD_MAX", COORD_MAX),
        ("ACT_RECORDS_MAX", ACT_RECORDS_MAX as f64),
        ("GS_PICK_SNAPS_MAX", GS_PICK_SNAPS_MAX),
        ("CLOSE_NO_WALLS", f64::from(door::CLOSE_NO_WALLS)),
        ("JUMP_BOOST_MAX", JUMP_BOOST_MAX),
        ("GS_FOES_MS", f64::from(GS_FOES_MS)),
        ("GS_FOES_MAX", GS_FOES_MAX),
        ("GS_HIT_DMG_MAX", GS_HIT_DMG_MAX),
        ("GS_HARM_HITS_MAX", GS_HARM_HITS_MAX as f64),
        ("GS_CAST_ON_MAX", GS_CAST_ON_MAX as f64),
        ("GS_CAST_N_MAX", GS_CAST_N_MAX),
        ("GS_BOOK_MAX", GS_BOOK_MAX),
        ("GS_GIFT_MATES_MAX", GS_GIFT_MATES_MAX as f64),
        ("GS_SPELL_INDEX_MAX", GS_SPELL_INDEX_MAX),
        ("GS_SHOT_ID_MAX", GS_SHOT_ID_MAX),
        ("GS_SHOT_DRAW_MS_MAX", GS_SHOT_DRAW_MS_MAX),
        ("GS_SHOT_SHAFTS_MAX", GS_SHOT_SHAFTS_MAX),
        ("GS_VIT_REPORT_MS", f64::from(GS_VIT_REPORT_MS)),
        ("GS_RISE_SAY_MS", f64::from(GS_RISE_SAY_MS)),
        ("GS_VIT_MOST", GS_VIT_MOST),
        ("GS_VIT_CLAIMS_MAX", GS_VIT_CLAIMS_MAX as f64),
        ("GS_PRESS_MAX", GS_PRESS_MAX),
        ("GS_STAND_NUMBER_MAX", GS_STAND_NUMBER_MAX),
        ("GS_STAND_SPECIES_MAX", GS_STAND_SPECIES_MAX),
        ("GS_STAND_MARK_MAX", GS_STAND_MARK_MAX),
        ("GS_STAND_SIDES", GS_STAND_SIDES),
        ("GS_STAND_SIDE_ALLY", GS_STAND_SIDE_ALLY),
        ("GS_STAND_BOSS_HP_MAX", GS_STAND_BOSS_HP_MAX),
        ("GS_REV_ID_MAX", GS_REV_ID_MAX as f64),
        ("GS_REV_RANK_MAX", GS_REV_RANK_MAX),
        ("GS_REV_WRATH_MAX", GS_REV_WRATH_MAX),
        ("GS_REV_WOUNDS_MASK", GS_REV_WOUNDS_MASK),
        ("GS_REV_LESSONS_MASK", GS_REV_LESSONS_MASK),
        ("GS_REV_KEPT_MAX", f64::from(GS_REV_KEPT_MAX)),
        ("GS_REV_WEAK_MAX", GS_REV_WEAK_MAX),
        ("GS_LED_MAX", GS_LED_MAX as f64),
        ("GS_PULL_NAME_MAX", GS_PULL_NAME_MAX as f64),
        ("GS_FOLLOW_UP_WORD_MAX", GS_FOLLOW_UP_WORD_MAX as f64),
        ("GS_SKILL_IDS", GS_SKILL_IDS),
        ("GS_FOE_CAST_ON_MAX", GS_FOE_CAST_ON_MAX as f64),
        ("GS_CARRIED_EFFECTS_MAX", GS_CARRIED_EFFECTS_MAX as f64),
        ("GS_GAIN_MAX", GS_GAIN_MAX),
        ("GS_FX_ROUNDS_MAX", GS_FX_ROUNDS_MAX),
        ("GS_FX_POOL_MAX", GS_FX_POOL_MAX),
        ("GS_PACK_MAX", GS_PACK_MAX),
        ("GS_LOOT_NUMBER_MAX", GS_LOOT_NUMBER_MAX),
        ("GS_LOOT_WORDS_MAX", GS_LOOT_WORDS_MAX as f64),
        ("GS_LOOT_BASES_A_FRAME", GS_LOOT_BASES_A_FRAME as f64),
        ("FOE_SEQ_MAX", other::FOE_SEQ_MAX),
        ("FOE_LEVEL_MAX", other::FOE_LEVEL_MAX),
        ("FOE_TYPE_MAX", other::FOE_TYPE_MAX),
        ("HIT_POISON_MIN", other::HIT_POISON_MIN),
        ("HIT_POISON_MAX", other::HIT_POISON_MAX),
        ("DUEL_TEMPLATE_MAX", other::DUEL_TEMPLATE_MAX),
        ("MAX_LOOK_ITEMS", other::MAX_LOOK_ITEMS as f64),
        ("DECLARES_PER_REPORT", other::DECLARES_PER_REPORT as f64),
        ("NUMBER_BODY_PARTS", other::NUMBER_BODY_PARTS),
        ("ROOM_CLAIMS_MAX", other::ROOM_CLAIMS_MAX as f64),
        ("LOOT_LIST_MAX", other::LOOT_LIST_MAX),
        ("LOOT_STACK_MAX", other::LOOT_STACK_MAX),
        ("CREATE_ITEM_ROWS_LEN", other::CREATE_ITEM_ROWS_LEN),
        ("JOURNEY_FOE_PACE", other::JOURNEY_FOE_PACE),
        ("REST_ASK_BAND_MAX", other::REST_ASK_BAND_MAX),
        ("REST_ASK_POS_MAX", other::REST_ASK_POS_MAX),
        ("SHEET_WORN_MAX", other::SHEET_WORN_MAX as f64),
        ("SLOT_MAX", other::SLOT_MAX),
        ("SKILL_HARD_CAP", other::SKILL_HARD_CAP),
        ("MAX_STAT_VALUE", other::MAX_STAT_VALUE),
        ("DEED_IDENTIFY_MOST", laws::DEED_IDENTIFY_MOST as f64),
        ("DEED_SNAPS_MAX", laws::DEED_SNAPS_MAX),
        ("DEED_SKILL_SLOTS", laws::DEED_SKILL_SLOTS),
        ("DEED_LOCK_MOST", laws::DEED_LOCK_MOST),
        ("TRIP_POINTS_MAX", laws::TRIP_POINTS_MAX as f64),
        ("GS_WEAR_N_MAX", laws::GS_WEAR_N_MAX),
        ("GS_KITS_MAX", laws::GS_KITS_MAX as f64),
        ("GS_SHEET_SKILLS", laws::GS_SHEET_SKILLS as f64),
        ("GS_SHEET_MATERIAL_MAX", laws::GS_SHEET_MATERIAL_MAX),
        ("GS_ADDRESS_MAX", laws::GS_ADDRESS_MAX as f64),
        ("GS_PASS_MAX", laws::GS_PASS_MAX as f64),
        ("GS_PASS_TTL_S", f64::from(laws::GS_PASS_TTL_S)),
        ("GS_PASS_RENEW_S", f64::from(laws::GS_PASS_RENEW_S)),
        ("GS_PASS_ASK_MS", f64::from(laws::GS_PASS_ASK_MS)),
        ("FRAME_BYTES_MAX", door::FRAME_BYTES_MAX as f64),
        ("HELLO_DEADLINE_MS", f64::from(door::HELLO_DEADLINE_MS)),
        ("RENOWN_FRAME_MAX", door::RENOWN_FRAME_MAX as f64),
        ("ROOM_LEVEL_MAX", gs::room::ROOM_LEVEL_MAX),
        ("ROOM_BASE_MAX", gs::room::ROOM_BASE_MAX),
        ("ROOM_ANSWERS_KEPT", gs::room::ROOM_ANSWERS_KEPT as f64),
        ("GRANT_CHAMPION_TRAITS", gs::grant::GRANT_CHAMPION_TRAITS),
        ("WORLD_PIXEL_BOUND", gs::grant::WORLD_PIXEL_BOUND),
        ("CHARACTER_LEVEL_MIN", gs::grant::CHARACTER_LEVEL_MIN),
        ("CHARACTER_LEVEL_MAX", gs::grant::CHARACTER_LEVEL_MAX),
        ("RENOWN_MAX", gs::grant::RENOWN_MAX),
        ("ACTION_LOCK_MAX", up::ACTION_LOCK_MAX),
    ];
    for (k, v) in pairs {
        assert_eq!(n(k), *v, "{k}");
    }
    assert_eq!(strs("GS_HIT_KINDS"), GS_HIT_KINDS);
    assert_eq!(strs("GS_GUARD_REGISTRIES"), GS_GUARD_REGISTRIES);
    assert_eq!(strs("GS_SWING_WAYS"), GS_SWING_WAYS);
    assert_eq!(strs("GS_TOLD_WHY"), GS_TOLD_WHY);
    assert_eq!(strs("GS_MARKED_FILES"), GS_MARKED_FILES);
    assert_eq!(strs("SPELL_EFFECT_KEYS"), SPELL_EFFECT_KEYS);
    assert_eq!(strs("GS_RIDERS"), GS_RIDERS);
    assert_eq!(strs("GS_WEAR_WHY"), laws::GS_WEAR_WHY);
    assert_eq!(strs("GS_REACHES"), laws::GS_REACHES);
    assert_eq!(strs("ACTION_STATES"), up::ACTION_STATES);
    let kinds: Vec<&str> = gs::grant::GRANT_KINDS.iter().map(|(k, _)| *k).collect();
    let js_kinds: Vec<&str> = c["GRANT_KINDS"]
        .as_object()
        .map(|o| o.keys().map(String::as_str).collect())
        .unwrap_or_default();
    assert_eq!(js_kinds, kinds, "GRANT_KINDS in the JS order");
    for (k, max) in gs::grant::GRANT_KINDS {
        assert_eq!(c["GRANT_KINDS"][k].as_f64(), Some(max), "GRANT_KINDS {k}");
    }
    assert_eq!(nums("PACE_STEPS"), other::PACE_STEPS);
    assert_eq!(nums("GS_VIT_ITEMS"), other::GS_VIT_ITEMS);
    assert_eq!(nums("DEED_TONES"), laws::DEED_TONES);
    assert_eq!(
        vals(
            "GS_LINGER",
            &["paralyze", "silenced", "continuousDamageFatigue"]
        ),
        GS_LINGER
    );
    assert_eq!(
        vals("GS_VIT_PLACES", &["heal", "drink", "recharge"]),
        other::GS_VIT_PLACES
    );
    assert_eq!(
        vals(
            "GS_SPELL_WORD",
            &[
                "saved",
                "resisted",
                "absorbed",
                "reflected",
                "failed",
                "held"
            ]
        ),
        GS_SPELL_WORD.map(f64::from)
    );
    assert_eq!(
        vals("GS_DOOR_STEP", &["shield", "evade", "save", "mercy"]),
        [
            door_step::SHIELD,
            door_step::EVADE,
            door_step::SAVE,
            door_step::MERCY
        ]
    );
    assert_eq!(
        vals("DECLARE", &["hpPotion", "mpPotion", "otherPotion"]),
        other::DECLARE_POTIONS
    );
    assert_eq!(c["GS_FOE_OWNER"], GS_FOE_OWNER);
    assert_eq!(c["GS_PASS_FIELD"], laws::GS_PASS_FIELD);
    assert_eq!(c["RENOWN_HEAD"], door::RENOWN_HEAD);
    let kinds = fixture("kinds.json");
    let closes = [
        ("CLOSE_BAD_HELLO", door::CLOSE_BAD_HELLO),
        ("CLOSE_BAD_FRAME", door::CLOSE_BAD_FRAME),
        ("CLOSE_BAD_ROOM", door::CLOSE_BAD_ROOM),
        ("CLOSE_NO_WALLS", door::CLOSE_NO_WALLS),
        ("CLOSE_OLD_PAGE", door::CLOSE_OLD_PAGE),
        ("CLOSE_REPLACED", door::CLOSE_REPLACED),
        ("CLOSE_FAULT", door::CLOSE_FAULT),
        ("CLOSE_ROOM_FAILED", door::CLOSE_ROOM_FAILED),
        ("CLOSE_LEAVING", door::CLOSE_LEAVING),
    ];
    for (k, v) in closes {
        assert_eq!(kinds["close"][k], v, "{k}");
    }
    assert_eq!(kinds["close_reasons"]["OLD_PAGE_WORD"], door::OLD_PAGE_WORD);
}

#[test]
fn the_pure_functions_are_the_js_functions() {
    let v = fixture("vectors.json");
    let each = |k: &str| v[k].as_array().cloned().unwrap_or_default();
    let u32_of = |x: &Value| x.as_f64().unwrap_or(0.0) as u32;
    for r in each("door_roll") {
        assert_eq!(
            pure::door_roll(u32_of(&r["seed"]), u32_of(&r["code"])),
            r["roll"].as_f64().unwrap_or(-1.0),
            "{r}"
        );
    }
    for r in each("roll_code") {
        assert_eq!(
            f64::from(pure::roll_code(r["name"].as_str().unwrap_or(""))),
            r["code"].as_f64().unwrap_or(-1.0),
            "{r}"
        );
    }
    for r in each("spell_key") {
        assert_eq!(
            f64::from(pure::spell_key(&r["spell"])),
            r["key"].as_f64().unwrap_or(-1.0),
            "{r}"
        );
    }
    let truthy = |x: &Value| dfo_wire::gs::js::truthy(Some(x));
    for r in each("encode_frame") {
        let i = &r["input"];
        let input = pure::MotorInput {
            forward: i["forward"].as_f64().unwrap_or(0.0),
            strafe: i["strafe"].as_f64().unwrap_or(0.0),
            run: truthy(&i["run"]),
            auto_run: truthy(&i["autoRun"]),
            back: truthy(&i["back"]),
            sneak: truthy(&i["sneak"]),
            jump: truthy(&i["jump"]),
            up: truthy(&i["up"]),
            down: truthy(&i["down"]),
            crouch: truthy(&i["crouch"]),
        };
        let f = pure::encode_frame(
            r["dt"].as_f64().unwrap_or(0.0),
            &input,
            r["yaw"].as_f64().unwrap_or(0.0),
            r["pitch"].as_f64().unwrap_or(0.0),
        );
        assert!(js_eq(&json!(f), &r["frame"]), "{r}");
        assert_eq!(pure::input_of(f[3], f[4], f[5] as u32), input);
    }
    for r in each("pick_frame") {
        let snaps = r["snaps"].as_f64().unwrap_or(f64::NAN);
        let got = pure::pick_frame_of(r["key"].as_str().unwrap_or(""), snaps).map(up::Up::Pick);
        let got = got
            .map(|f| serde_json::to_value(f).unwrap_or_default())
            .unwrap_or(Value::Null);
        assert!(js_eq(&got, &r["frame"]), "{r} rust {got}");
    }
    for r in each("told_why") {
        let how = pure::How {
            round: truthy(&r["how"]["round"]),
            peer: truthy(&r["how"]["peer"]),
            from_player: truthy(&r["how"]["fromPlayer"]),
        };
        let got = pure::told_why(r["kind"].as_str().unwrap_or(""), how, truthy(&r["striker"]));
        assert_eq!(got, r["why"].as_str(), "{r}");
    }
    for r in each("deed_mark") {
        assert_eq!(
            pure::deed_mark_of(r["s"].as_str().unwrap_or("")).as_deref(),
            r["mark"].as_str(),
            "{r}"
        );
    }
    for r in each("address") {
        assert_eq!(
            pure::address_of(r["v"].as_str().unwrap_or("")).as_deref(),
            r["address"].as_str(),
            "{r}"
        );
    }
    for r in each("reach") {
        assert_eq!(
            Some(pure::reach_of(r["v"].as_str().unwrap_or(""))),
            r["reach"].as_str(),
            "{r}"
        );
    }
    for r in each("read_stats") {
        assert!(
            js_eq(&json!(pure::read_stats(&r["stats"])), &r["read"]),
            "{r}"
        );
    }
    for r in each("read_sheet") {
        let got = pure::read_sheet(&r["sheet"])
            .map(|s| json!(s))
            .unwrap_or(Value::Null);
        assert!(js_eq(&got, &r["read"]), "{r} rust {got}");
    }
    for r in each("pass_expiry") {
        assert_eq!(
            pure::pass_expiry(r["pass"].as_str().unwrap_or("")),
            r["e"].as_f64(),
            "{r}"
        );
    }
}

/// Edges the mutants do not reach, each answer taken from node on the JS function.
#[test]
fn the_edges_read_as_js_reads_them() {
    // JS `e.type >= 0` coerces: a string type counts.
    let carried = json!({"rangeType": 0, "element": 0, "effects": [{"type": "1"}]});
    assert_eq!(pure::spell_key(&carried), 1_822_300_681);
    // Number::toString's exponent forms, and a number inside an array.
    let odd = json!({"rangeType": 1e-7, "element": 1e21, "effects": [{"type": null, "chanceBase": [1.5, 2.0]}]});
    assert_eq!(pure::spell_key(&odd), 3_406_518_880);
    // TextDecoder drops a byte-order mark: base64url of EF BB BF "[0,0,0,0,5]".
    assert_eq!(pure::pass_expiry("77u_WzAsMCwwLDAsNV0.sig"), Some(5.0));
    // U+0085 is no whitespace to JS's trim.
    assert!(up::read_up(&json!({"t": "pull", "id": "\u{85}"})).is_ok());
    assert_ne!(pure::reach_of("\u{85}all"), "all");
    // V8's Math.hypot reads this aim as exactly 1.5, past the cast's bound.
    let aim = json!([0.6429636701745228, 0.9611474871526476, -0.9554021283082104]);
    assert!(up::read_up(&json!({"t": "cast", "n": 1, "h": 1, "k": 0, "d": aim})).is_err());
}
