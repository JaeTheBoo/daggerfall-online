//! The online talk screens match the JS (conformance/assets/social_a.mjs): the chat's size laws, tags, search and
//! /help, the friends and party words, the party HUD's words and bars, and the companions' rest words.
use dfo_ui_social::{chat, companions, party, social};
use serde_json::Value;

fn fixture() -> Option<Value> {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/social_a.json");
    let text = std::fs::read_to_string(p).ok()?;
    Some(serde_json::from_str(&text).expect("fixture is JSON"))
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}

fn s(v: &Value) -> &str {
    v.as_str().unwrap()
}

fn rows(v: &Value) -> &Vec<Value> {
    v.as_array().unwrap()
}

#[test]
fn chat_matches_the_js() {
    let Some(fx) = fixture() else { return };
    let c = &fx["chat"];
    assert_eq!(f(&c["base"]), chat::CHAT_WIDTH_BASE);
    assert_eq!(f(&c["scaleMin"]), chat::CHAT_SCALE_MIN);
    assert_eq!(f(&c["scaleMax"]), chat::CHAT_SCALE_MAX);
    assert_eq!(f(&c["listMin"]), chat::CHAT_LIST_MIN);
    assert_eq!(f(&c["listMaxVh"]), chat::CHAT_LIST_MAX_VH);
    assert_eq!(f(&c["socialW"]), chat::SOCIAL_PANEL_WIDTH);
    for r in rows(&c["scaleFor"]) {
        assert_eq!(chat::chat_scale_for(f(&r[0])), f(&r[1]), "{r}");
    }
    for r in rows(&c["fit"]) {
        assert_eq!(chat::chat_fit(f(&r[0]), r[1].as_f64()), s(&r[2]), "{r}");
    }
    for r in rows(&c["tags"]) {
        assert_eq!(chat::tag_of(s(&r[0])), s(&r[1]), "{r}");
    }
    for r in rows(&c["findQuery"]) {
        assert_eq!(chat::find_query(s(&r[0])), s(&r[1]), "{r}");
    }
    for r in rows(&c["found"]) {
        assert_eq!(chat::player_found(s(&r[0]), s(&r[1]), s(&r[2])), r[3].as_bool().unwrap(), "{r}");
    }
    for r in rows(&c["lines"]) {
        let line = chat::ChatLine {
            name: s(&r[0]).into(),
            id: s(&r[1]).into(),
            text: s(&r[2]).into(),
            system: r[3].as_bool().unwrap(),
            ..chat::ChatLine::default()
        };
        assert_eq!(chat::line_found(&line, s(&r[4])), r[5].as_bool().unwrap(), "{r}");
    }
    for r in rows(&c["rosterTitle"]) {
        assert_eq!(chat::roster_title(r[0].as_u64().unwrap() as usize, s(&r[1])), s(&r[2]));
    }
    let tabs: Vec<(String, String, String)> =
        rows(&c["tabs"]).iter().map(|t| (s(&t[0]).into(), s(&t[1]).into(), s(&t[2]).into())).collect();
    let ours: Vec<(String, String, String)> =
        chat::CHAT_TABS.iter().map(|(a, b, c)| (a.to_string(), b.to_string(), c.to_string())).collect();
    assert_eq!(tabs, ours);
    let help: Vec<&str> = rows(&c["help"]).iter().map(s).collect();
    assert_eq!(help, chat::help_lines());
    assert_eq!(s(&c["greeting"]), chat::CHAT_GREETING_TEXT);
}

#[test]
fn social_words_match_the_js() {
    let Some(fx) = fixture() else { return };
    let c = &fx["social"];
    for r in rows(&c["inviteLeft"]) {
        assert_eq!(social::invite_left_text(f(&r[0])), s(&r[1]), "{r}");
    }
    for r in rows(&c["lastOnline"]) {
        assert_eq!(social::last_online_text(r[0].as_bool().unwrap(), r[1].as_f64(), f(&r[2])), s(&r[3]), "{r}");
    }
    for r in rows(&c["pose"]) {
        let p = r[0].as_object().map(|p| social::MemberPose {
            h: p.get("h").and_then(Value::as_f64).unwrap_or(0.0),
            hm: p.get("hm").and_then(Value::as_f64).unwrap_or(0.0),
            loc: p.get("loc").and_then(Value::as_str).unwrap_or("").into(),
            level: p.get("cl").and_then(Value::as_i64).map(|l| l as i32),
        });
        assert_eq!(social::party_pose_text(p.as_ref()), s(&r[1]), "{r}");
    }
    let want: Vec<(String, String, bool)> =
        rows(&c["order"]).iter().map(|r| (s(&r[0]).into(), s(&r[1]).into(), r[2].as_bool().unwrap())).collect();
    let input: Vec<social::Friend> = want
        .iter()
        .rev()
        .map(|(n, a, o)| social::Friend { name: n.clone(), acct: a.clone(), online: *o, seen: None })
        .collect();
    let got: Vec<(String, String, bool)> =
        social::friend_order(input).into_iter().map(|f| (f.name, f.acct, f.online)).collect();
    assert_eq!(got, want);
    for r in rows(&c["reply"]) {
        assert_eq!(social::reply_subject(s(&r[0])), s(&r[1]), "{r}");
    }
    let t = &c["texts"];
    assert_eq!(s(&t["noFriends"]), social::NO_FRIENDS_TEXT);
    assert_eq!(s(&t["noParty"]), social::NO_PARTY_TEXT);
    assert_eq!(s(&t["tryAgain"]), social::TRY_AGAIN_TEXT);
    assert_eq!(s(&t["noLetters"]), social::NO_LETTERS_TEXT);
    assert_eq!(s(&t["signedOut"]), social::LETTERS_SIGNED_OUT_TEXT);
    assert_eq!(s(&t["looking"]), social::LETTERS_LOOKING_TEXT);
    assert_eq!(s(&t["kept"]), social::LETTER_KEPT_NOTE);
    assert_eq!(s(&t["makeLeader"]), social::MAKE_LEADER_TEXT);
}

#[test]
fn party_hud_matches_the_js() {
    let Some(fx) = fixture() else { return };
    let c = &fx["party"];
    assert_eq!(f(&c["faceW"]), party::FACE_BOX_W);
    assert_eq!(f(&c["faceH"]), party::FACE_BOX_H);
    assert_eq!(f(&c["hpBelow"]), party::HP_DIGITS_BELOW);
    assert_eq!(s(&c["blank"]), party::VITALS_BLANK);
    for r in rows(&c["place"]) {
        let p = r[0].as_object().map(|p| party::Pose {
            loc: p.get("loc").and_then(Value::as_str).unwrap_or("").into(),
            kind: p.get("in").and_then(Value::as_u64).unwrap_or(0) as u8,
            ..party::Pose::default()
        });
        assert_eq!(party::place_text(p.as_ref()), s(&r[1]), "{r}");
    }
    for r in rows(&c["bars"]) {
        assert_eq!(party::bar_percent(f(&r[0]), f(&r[1])), f(&r[2]), "{r}");
    }
    for r in rows(&c["vitals"]) {
        assert_eq!(party::vitals_text(f(&r[0]), f(&r[1])), s(&r[2]), "{r}");
    }
}

#[test]
fn companion_words_match_the_js() {
    let Some(fx) = fixture() else { return };
    for r in rows(&fx["companions"]["rest"]) {
        assert_eq!(companions::rest_words(f(&r[0]), f(&r[1])), s(&r[2]), "{r}");
    }
}
