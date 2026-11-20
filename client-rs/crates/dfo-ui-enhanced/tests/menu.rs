//! The menu group against the JS (conformance/assets/enh_menu.mjs): the pure helpers over the same sample inputs, the
//! constants and the label lists. Skips without the fixture.
use dfo_ui_enhanced::menu::bring_online_button::{bring_online_button, CUSTOMS_OPEN};
use dfo_ui_enhanced::menu::enhanced_account::{self as account, Stage};
use dfo_ui_enhanced::menu::enhanced_chunk::{is_chunk_load_error, BROKEN_TEXT, RELOAD_TEXT};
use dfo_ui_enhanced::menu::enhanced_controls as controls;
use dfo_ui_enhanced::menu::enhanced_menu::{self as menu, Section};
use dfo_ui_enhanced::menu::enhanced_pass::{pass_cannot, pass_landing_page, Cannot, FlowFacts};
use dfo_ui_enhanced::menu::enhanced_post::{post_rarity, post_refusal_text, POST_TICK_MS};
use dfo_ui_enhanced::menu::enhanced_report::{self as report, ReportContext, ReportKind, ReportState};
use dfo_ui_enhanced::menu::enhanced_season::{season_left_text, SEASON_TICK_MS};
use dfo_ui_enhanced::skin::Skin;
use serde_json::Value;

fn fixture() -> Option<Value> {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/enh_menu.json");
    let Ok(text) = std::fs::read_to_string(&p) else {
        eprintln!("no {}, skipped", p.display());
        return None;
    };
    Some(serde_json::from_str(&text).unwrap())
}

fn strs(v: &Value) -> Vec<String> {
    v.as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect()
}

#[test]
fn the_menu_lists_and_words_match() {
    let Some(f) = fixture() else { return };
    let m = &f["menu"];
    assert_eq!(strs(&m["pauseTabIds"]), menu::pause_tab_ids());
    let panes: Vec<(String, String)> = m["systemPanes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| (p[0].as_str().unwrap().into(), p[1].as_str().unwrap().into()))
        .collect();
    let ours: Vec<(String, String)> = menu::SYSTEM_PANES.iter().map(|s| (s.id().into(), s.label().into())).collect();
    assert_eq!(panes, ours);
    assert_eq!(strs(&m["homeOffline"]), menu::HOME_OFFLINE.map(Section::label));
    assert_eq!(strs(&m["homeLinks"]), menu::HOME_LINKS.map(Section::label));
    assert_eq!(m["syncTitle"], menu::ONLINE_SYNC_TITLE);
    assert_eq!(m["syncNote"], menu::ONLINE_SYNC_NOTE);
    assert_eq!(m["syncSame"], menu::ONLINE_SYNC_SAME);
    assert_eq!(m["resetAllAsk"], menu::RESET_ALL_ASK);
    assert_eq!(m["allOffAsk"], menu::ALL_OFF_ASK);
    assert_eq!(m["featureKeysNote"], menu::FEATURE_KEYS_NOTE);
    assert_eq!(m["offLabel"], menu::OFF_LABEL);
    for b in m["bars"].as_array().unwrap() {
        let labels = strs(&b["labels"]);
        let r = menu::bar_reading(&labels, b["at"].as_u64().unwrap() as usize);
        let off = b["reading"]["off"].as_i64().unwrap();
        assert_eq!(r.off.map(|o| o as i64).unwrap_or(-1), off);
        assert_eq!(r.switch, b["reading"]["switch"].as_bool().unwrap());
        assert_eq!(r.on, b["reading"]["on"].as_bool().unwrap(), "{labels:?}");
    }
    for t in m["ticks"].as_array().unwrap() {
        let p = &t[0];
        let tick = (!p.is_null()).then(|| menu::SkillTick {
            held: match p["held"].as_str() {
                Some("cap") => Some("cap"),
                Some("master") => Some("master"),
                Some("lock") => Some("lock"),
                _ => None,
            },
            ready: p["ready"].as_bool().unwrap_or(false),
            wait: p["wait"].as_f64().unwrap_or(0.0),
            have: p["have"].as_i64().unwrap_or(0),
            need: p["need"].as_i64().unwrap_or(0),
        });
        assert_eq!(menu::skill_tick_text(tick), t[1].as_str().unwrap());
    }
    for o in m["offline"].as_array().unwrap() {
        let s = [Section::Continue, Section::New, Section::Load, Section::Test, Section::Online, Section::Settings]
            .into_iter()
            .find(|s| s.id() == o[0].as_str().unwrap())
            .unwrap();
        assert_eq!(menu::offline_section(s), o[1].as_bool().unwrap());
    }
    // the UI card: its words, and each JS look the Rust client keeps
    let ui = &m["uiPanel"];
    assert_eq!(ui["title"], menu::UI_PANEL.0);
    assert_eq!(ui["effect"], menu::UI_PANEL.1);
    assert_eq!(ui["online"], menu::UI_PANEL.2);
    let opts = ui["options"].as_array().unwrap();
    let find = |id: &str| opts.iter().find(|o| o[0] == id).unwrap();
    for (skin, by, blurb) in menu::ui_options() {
        let js = find(match skin {
            Skin::Classic => "classic",
            _ => "enhanced-plus",
        });
        if skin != Skin::Enhanced {
            assert_eq!(js[1], skin.name());
        }
        assert_eq!(js[2], by);
        assert_eq!(js[3], blurb);
    }
}

#[test]
fn controls_words_match() {
    let Some(f) = fixture() else { return };
    let c = &f["controls"];
    assert_eq!(c["multipleAssignments"], controls::MULTIPLE_ASSIGNMENTS);
    assert_eq!(c["sharedKeyPrefix"], controls::SHARED_KEY_PREFIX);
    assert_eq!(c["defaultsPrompt"], controls::DEFAULTS_PROMPT);
    assert_eq!(c["confirmLabel"], controls::CONFIRM_LABEL);
    assert_eq!(c["unsavedRow"], controls::UNSAVED_ROW);
    assert_eq!(c["fixedHead"], controls::FIXED_KEYS_HEAD);
    assert_eq!(c["fixedNote"], controls::FIXED_KEYS_NOTE);
    for u in c["unsavedCount"].as_array().unwrap() {
        assert_eq!(controls::unsaved_count(u[0].as_u64().unwrap() as u32), u[1].as_str().unwrap());
    }
}

fn state_of(id: &str) -> ReportState {
    [ReportState::Open, ReportState::Fixed, ReportState::WontFix, ReportState::Duplicate]
        .into_iter()
        .find(|s| s.id() == id)
        .unwrap()
}

#[test]
fn report_words_match() {
    let Some(f) = fixture() else { return };
    let r = &f["report"];
    for c in r["myState"].as_array().unwrap() {
        let got = report::my_report_state_text(c[0].as_bool().unwrap(), state_of(c[1].as_str().unwrap()));
        assert_eq!(got, c[2].as_str().unwrap());
    }
    for c in r["build"].as_array().unwrap() {
        let s = |k: &str| c[0][k].as_str().map(String::from);
        let ctx = ReportContext { update: s("update"), build: s("build"), app: s("app") };
        assert_eq!(report::report_build_text(&ctx), c[1].as_str().unwrap());
    }
    for c in r["kinds"].as_array().unwrap() {
        let k = ReportKind::ALL.into_iter().find(|k| k.id() == c[0].as_str().unwrap()).unwrap();
        assert_eq!(k.word(), c[1].as_str().unwrap());
    }
    for c in r["states"].as_array().unwrap() {
        assert_eq!(report::report_state_text(state_of(c[0].as_str().unwrap())), c[1].as_str().unwrap());
    }
}

#[test]
fn account_tables_match() {
    let Some(f) = fixture() else { return };
    let a = &f["account"];
    assert_eq!(strs(&a["stages"]), Stage::ALL.map(Stage::id));
    for st in Stage::ALL {
        let (tag, title, blurb) = account::stage_copy(st);
        let js = &a["copy"][st.id()];
        assert_eq!((js[0].as_str().unwrap(), js[1].as_str().unwrap(), js[2].as_str().unwrap()), (tag, title, blurb));
        match account::stage_acts(st) {
            Some((submit, back)) => {
                assert_eq!(a["acts"][st.id()][0], submit);
                assert_eq!(a["acts"][st.id()][1], back.id());
            }
            None => assert!(a["acts"][st.id()].is_null(), "{}", st.id()),
        }
        let fields: Vec<String> = account::fields(st)
            .iter()
            .map(|k| {
                match k {
                    account::FieldKey::Handle => "handle",
                    account::FieldKey::Password => "password",
                    account::FieldKey::Confirm => "confirm",
                    account::FieldKey::Code => "code",
                    account::FieldKey::OldPassword => "oldPassword",
                }
                .to_string()
            })
            .collect();
        let js: Vec<String> = a["fields"][st.id()].as_array().map(|_| strs(&a["fields"][st.id()])).unwrap_or_default();
        assert_eq!(fields, js, "{}", st.id());
    }
    let names: Vec<(String, String)> = a["nameAs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| (p[0].as_str().unwrap().into(), p[1].as_str().unwrap().into()))
        .collect();
    assert_eq!(names, account::NAME_AS_CHOICES.map(|(a, b)| (a.to_string(), b.to_string())));
    let glyphs: Vec<(String, String)> = a["glyphs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| (p[0].as_str().unwrap().into(), p[1].as_str().unwrap().into()))
        .collect();
    assert_eq!(glyphs, account::GLYPH_LABEL.map(|(a, b)| (a.to_string(), b.to_string())));
    for p in a["played"].as_array().unwrap() {
        assert_eq!(account::played_text(p[0].as_f64().unwrap()), p[1].as_str().unwrap());
    }
}

#[test]
fn season_pass_post_bring_and_chunk_match() {
    let Some(f) = fixture() else { return };
    assert_eq!(f["season"]["tickMs"], SEASON_TICK_MS);
    for p in f["season"]["left"].as_array().unwrap() {
        assert_eq!(season_left_text(p[0].as_f64().unwrap()), p[1].as_str().unwrap());
    }
    // the pass: each folio's landing page off its own first page bought
    let panels = f["pass"]["panels"].as_array().unwrap();
    for (fl, first) in panels.iter().zip(f["pass"]["firsts"].as_array().unwrap()) {
        let pages: Vec<Vec<String>> = fl[1].as_array().unwrap().iter().map(strs).collect();
        let bought = strs(&first[1]);
        assert_eq!(pass_landing_page(&pages, &bought), first[2].as_u64().unwrap() as usize);
    }
    for c in f["pass"]["flows"].as_array().unwrap() {
        let fl = &c[0];
        let facts = (!fl.is_null()).then(|| FlowFacts {
            loading: fl["stage"] == "loading",
            signed_in: fl["stage"] == "in",
            handle: fl["account"]["handle"].is_string(),
            pass_open: fl["pass"]["open"].as_bool().unwrap_or(false),
            aurum_open: fl["aurum"]["open"].as_bool().unwrap_or(false),
        });
        let want = match c[1].as_str() {
            Some("reading") => Some(Cannot::Reading),
            Some("out") => Some(Cannot::Out),
            Some("guest") => Some(Cannot::Guest),
            Some("closed") => Some(Cannot::Closed),
            _ => None,
        };
        assert_eq!(pass_cannot(facts), want, "{fl}");
    }
    assert_eq!(f["post"]["tickMs"], POST_TICK_MS);
    for p in f["post"]["refusals"].as_array().unwrap() {
        assert_eq!(post_refusal_text(p[0].as_str()), p[1].as_str().unwrap());
    }
    for p in f["post"]["rarity"].as_array().unwrap() {
        assert_eq!(post_rarity(p[0].as_str()), p[1].as_str());
    }
    assert_eq!(f["bring"]["customsOpen"], CUSTOMS_OPEN);
    for c in f["bring"]["cases"].as_array().unwrap() {
        let b = bring_online_button(c[0].as_bool().unwrap(), c[1].as_bool().unwrap(), c[2].as_bool().unwrap());
        assert_eq!(c[3]["label"], b.label);
        assert_eq!(c[3]["offlineOnly"], b.offline_only);
    }
    assert_eq!(f["chunk"]["reload"], RELOAD_TEXT);
    assert_eq!(f["chunk"]["broken"], BROKEN_TEXT);
    for c in f["chunk"]["errors"].as_array().unwrap() {
        assert_eq!(is_chunk_load_error(c[0].as_str().unwrap()), c[1].as_bool().unwrap());
    }
}
