//! The account, save, credits and character-creation screens match the JS (conformance/assets/social_d.mjs): the
//! credits table row for row, the account card's fields, boxes and refusals, the save window's rects and words, and
//! the chargen rects and layout laws. Skips when the fixture has not been generated.
use dfo_ui_social::account::{
    agreements, fields, local_refusal, recovery_codes_file_name, recovery_codes_text, Agreement, Field, Stage,
};
use dfo_ui_social::chargen_art as c;
use dfo_ui_social::credits::{BUILT_ON, MODS};
use dfo_ui_social::save;
use serde_json::Value;

fn fixture() -> Option<Value> {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/social_d.json");
    Some(serde_json::from_str(&std::fs::read_to_string(p).ok()?).expect("fixture is JSON"))
}

fn rect(v: &Value) -> [f64; 4] {
    let a = v.as_array().unwrap();
    [0, 1, 2, 3].map(|i| a[i].as_f64().unwrap())
}

fn opt(v: &Value) -> Option<&str> {
    v.as_str()
}

#[test]
fn credits_table_matches() {
    let Some(f) = fixture() else { return };
    for (table, rows) in [(BUILT_ON, &f["credits"]["builtOn"]), (MODS, &f["credits"]["mods"])] {
        let rows = rows.as_array().unwrap();
        assert_eq!(table.len(), rows.len());
        for (c, r) in table.iter().zip(rows) {
            let got = (c.title, c.version, c.author, c.what, c.terms, c.contact, c.link);
            let want = (
                r[0].as_str().unwrap(),
                opt(&r[1]),
                r[2].as_str().unwrap(),
                r[3].as_str().unwrap(),
                opt(&r[4]),
                opt(&r[5]),
                opt(&r[6]),
            );
            assert_eq!(got, want);
        }
    }
}

#[test]
fn account_card_matches() {
    let Some(f) = fixture() else { return };
    let a = &f["account"];
    let key = |k: Field| match k {
        Field::Handle => "handle",
        Field::Password => "password",
        Field::Confirm => "confirm",
        Field::OldPassword => "oldPassword",
        Field::Code => "code",
    };
    for (stage, name) in [
        (Stage::Register, "register"),
        (Stage::Login, "login"),
        (Stage::Recover, "recover"),
        (Stage::Password, "password"),
        (Stage::Codes, "codes"),
    ] {
        let got: Vec<&str> = fields(stage).iter().map(|&k| key(k)).collect();
        let want: Vec<&str> = a["fields"][name].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
        assert_eq!(got, want, "{name}");
        for &k in fields(stage) {
            let s = &a["spec"][key(k)];
            assert_eq!(k.label(), s[0].as_str().unwrap());
            assert_eq!(k.secret(), s[1].as_bool().unwrap());
            assert_eq!(k.max() as u64, s[2].as_u64().unwrap());
            assert_eq!(k.hint(), s[3].as_str().unwrap());
        }
    }
    for (stage, name) in [(Stage::Register, "register"), (Stage::DiscordNew, "discordNew")] {
        let got: Vec<&str> =
            agreements(stage).iter().map(|a| if *a == Agreement::Terms { "terms" } else { "privacy" }).collect();
        let want: Vec<&str> = a["agreements"][name].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
        assert_eq!(got, want);
    }
    // every refusal the card can say, reached through its own checks
    let r = &a["refusals"];
    let refuse = |stage, vals: [&'static str; 5], ticked: bool| {
        let v = move |k: Field| vals[k as usize].to_string();
        local_refusal(stage, &v, &|_| ticked).unwrap_or_default()
    };
    let ok_pw = "longenough";
    assert_eq!(refuse(Stage::Login, ["", "", "", "", ""], true), r["handle-empty"]);
    assert_eq!(refuse(Stage::Login, ["9x", "", "", "", ""], true), r["handle-shape"]);
    assert_eq!(refuse(Stage::Recover, ["Abc", "", "", "", ""], true), r["code-empty"]);
    assert_eq!(refuse(Stage::Login, ["Abc", "", "", "", ""], true), r["password-empty"]);
    assert_eq!(refuse(Stage::Login, ["Abc", "short", "", "", ""], true), r["password-short"]);
    assert_eq!(refuse(Stage::Register, ["Abc", ok_pw, "other", "", ""], true), r["confirm-mismatch"]);
    assert_eq!(refuse(Stage::Register, ["Abc", ok_pw, ok_pw, "", ""], false), r["terms-unticked"]);
    assert_eq!(recovery_codes_file_name("Sir Mc.Mob"), a["file"].as_str().unwrap());
    assert_eq!(recovery_codes_text("x", &["a".into(), "b".into()]), a["text"].as_str().unwrap());
}

#[test]
fn save_window_matches() {
    let Some(f) = fixture() else { return };
    let s = &f["save"];
    assert_eq!(save::MAIN_PANEL, rect(&s["main"]));
    let r = &s["rects"];
    for (name, got) in [
        ("namePanel", save::NAME_PANEL),
        ("savesPanel", save::SAVES_PANEL),
        ("savesList", save::SAVES_LIST),
        ("scroller", save::SCROLLER),
        ("go", save::GO),
        ("switchClassic", save::SWITCH_CLASSIC),
        ("cancel", save::CANCEL),
        ("screenshot", save::SCREENSHOT),
        ("infoPanel", save::INFO_PANEL),
        ("rename", save::RENAME),
        ("del", save::DELETE),
        ("switchChar", save::SWITCH_CHAR),
    ] {
        assert_eq!(got, rect(&r[name]), "{name}");
    }
    assert_eq!(save::LIST_ROWS as u64, s["rows"].as_u64().unwrap());
    let t = &s["text"];
    use save::text::*;
    for (name, got) in [
        ("savePrompt", SAVE_PROMPT),
        ("loadPrompt", LOAD_PROMPT),
        ("noSavesFound", NO_SAVES_FOUND),
        ("enterSaveName", ENTER_SAVE_NAME),
        ("selectSaveName", SELECT_SAVE_NAME),
        ("saveButton", SAVE_BUTTON),
        ("loadButton", LOAD_BUTTON),
        ("classicSave", CLASSIC_SAVE),
        ("cancel", CANCEL),
        ("renameSave", RENAME_SAVE),
        ("deleteSave", DELETE_SAVE),
        ("switchChar", SWITCH_CHAR),
        ("loading", LOADING),
        ("confirmOverwriteSave", CONFIRM_OVERWRITE),
        ("confirmDeleteSave", CONFIRM_DELETE),
        ("youMustEnterASaveName", MUST_ENTER_NAME),
        ("youMustSelectASaveName", MUST_SELECT_NAME),
    ] {
        assert_eq!(got, t[name].as_str().unwrap(), "{name}");
    }
}

#[test]
fn chargen_geometry_matches() {
    let Some(f) = fixture() else { return };
    let g = &f["chargen"];
    let r = &g["rects"];
    for (name, got) in [
        ("nameBox", c::NAME_BOX),
        ("randomName", c::RANDOM_NAME),
        ("ok", c::OK),
        ("reroll", c::REROLL),
        ("saveRoll", c::SAVE_ROLL),
        ("loadRoll", c::LOAD_ROLL),
        ("faceDisplay", c::FACE_DISPLAY),
        ("facePrev", c::FACE_PREV),
        ("faceNext", c::FACE_NEXT),
        ("pickList", c::PICK_LIST),
        ("pickPrev", c::PICK_PREV),
        ("pickNext", c::PICK_NEXT),
        ("pickScroll", c::PICK_SCROLL),
        ("summaryName", c::SUMMARY_NAME),
        ("restart", c::RESTART),
    ] {
        assert_eq!(got, rect(&r[name]), "{name}");
    }
    let list = |k: &str| g[k].as_array().unwrap().iter().map(rect).collect::<Vec<_>>();
    assert_eq!(list("method"), vec![c::METHOD_PANEL, c::METHOD_CHOOSE_CLASS, c::METHOD_CHOOSE_QUESTIONS]);
    assert_eq!(list("bio"), vec![c::BIO_METHOD_PANEL, c::BIO_CHOOSE_GENERATE, c::BIO_CHOOSE_QUESTIONS]);
    assert_eq!(list("pick"), vec![c::PICK_PANEL, c::PICK_SCROLL_RECT]);
    let custom = [
        c::CUSTOM_HP_UP,
        c::CUSTOM_HP_DOWN,
        c::CUSTOM_HELP,
        c::CUSTOM_ADVANTAGE,
        c::CUSTOM_DISADVANTAGE,
        c::CUSTOM_REP,
    ];
    assert_eq!(list("custom"), [custom.to_vec(), vec![c::CUSTOM_EXIT]].concat());
    assert_eq!(list("skills"), c::CUSTOM_SKILL_RECTS.to_vec());
    assert_eq!(list("biog"), (0..c::BIOG_BUTTONS).map(c::biog_button_rect).collect::<Vec<_>>());
    let reflex: Vec<_> = (0..c::REFLEX_COUNT).map(|i| c::reflex_row_rect(i, c::SUMMARY_REFLEX_ORIGIN)).collect();
    assert_eq!(list("reflex"), reflex);
}
