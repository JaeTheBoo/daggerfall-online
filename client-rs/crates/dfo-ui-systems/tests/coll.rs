//! The collections lane matches the JS (conformance/assets/sysui_coll.mjs): the wardrobe catalogue's words and its
//! filter law, the Wardrobe window's words, the Reforge's words and press labels, and the decorator's words. Skips when
//! the git-ignored fixture is missing.
use dfo_ui_systems::collections::*;
use dfo_ui_systems::decor::*;
use dfo_ui_systems::reforge::*;
use dfo_ui_systems::wardrobe::{wardrobe_refusal, words};
use serde_json::Value;

fn fixture() -> Option<Value> {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/sysui_coll.json");
    Some(serde_json::from_str(&std::fs::read_to_string(p).ok()?).expect("fixture is JSON"))
}

fn s(v: &Value) -> &str {
    v.as_str().unwrap()
}

fn pairs(v: &Value) -> Vec<(String, String)> {
    v.as_array().unwrap().iter().map(|p| (s(&p[0]).to_string(), s(&p[1]).to_string())).collect()
}

#[test]
fn wardrobe_catalogue_words_and_filters() {
    let Some(f) = fixture() else { return };
    let src: Vec<_> = WARDROBE_SOURCES.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
    assert_eq!(pairs(&f["sources"]), src);
    let now: Vec<&str> = f["availNow"].as_array().unwrap().iter().map(s).collect();
    assert_eq!(now, AVAIL_NOW);
    for (a, tag) in pairs(&f["availTag"]) {
        assert_eq!(avail_tag(&a), tag, "{a}");
    }
    for (a, line) in pairs(&f["availLine"]) {
        assert_eq!(avail_sentence(&a, "31 October"), line, "{a}");
    }
    let wf: Vec<_> = WARDROBE_FILTERS.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
    assert_eq!(pairs(&f["wardrobeFilters"]), wf);
    let lf: Vec<_> = LOOK_FILTERS.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
    assert_eq!(pairs(&f["lookFilters"]), lf);
    for ((id, word), k) in pairs(&f["kindWord"]).into_iter().zip(WardrobeKind::ALL) {
        assert_eq!((id.as_str(), word.as_str()), (k.id(), k.word()));
    }
    let gathered: Vec<String> = pairs(&f["gatheredParts"]).into_iter().map(|p| p.1).collect();
    let ours: Vec<String> = COLLECTION_PARTS[6..].iter().map(|p| p.1.to_string()).collect();
    assert_eq!(gathered, ours);
    for c in f["filterCases"].as_array().unwrap() {
        let e = WardrobeEntry {
            avail: s(&c["avail"]).into(),
            known: c["known"].as_bool().unwrap(),
            held: c["held"].as_bool().unwrap(),
            ..WardrobeEntry::default()
        };
        assert_eq!(wardrobe_filter_passes(s(&c["filter"]), &e), c["pass"].as_bool().unwrap(), "{c}");
    }
}

#[test]
fn wardrobe_window_words() {
    let Some(f) = fixture() else { return };
    let w = &f["wardrobe"];
    assert_eq!(s(&w["title"]), words::TITLE);
    assert_eq!(s(&w["sub"]), words::SUB);
    assert_eq!(s(&w["none"]), words::NONE);
    assert_eq!(s(&w["noLooks"]), words::NO_LOOKS);
    assert_eq!(s(&w["purse"]), words::purse(12345));
    assert_eq!(s(&w["need"]), words::need(1500));
    assert_eq!(s(&w["kindCount"]), words::kind_count("Helms", 3, 1200));
    assert_eq!(s(&w["done"]), words::done("Iron Helm", "Steel Helm"));
    assert_eq!(s(&w["cleared"]), words::cleared("Iron Helm"));
    for (why, said) in pairs(&w["refusals"]) {
        assert_eq!(wardrobe_refusal(&why), said);
    }
}

#[test]
fn reforge_words_and_labels() {
    let Some(f) = fixture() else { return };
    let r = &f["reforge"];
    let pages = [
        ReforgePage::Reforge,
        ReforgePage::Imbue,
        ReforgePage::Salvage,
        ReforgePage::Imprint,
        ReforgePage::Codex,
        ReforgePage::Scry,
        ReforgePage::Sockets,
        ReforgePage::Lift,
    ];
    for ((_, name), p) in pairs(&r["pages"]).into_iter().zip(pages) {
        assert_eq!(name, p.name());
    }
    for ((_, icon), p) in pairs(&r["icons"]).into_iter().zip(pages) {
        assert_eq!(icon, p.icon());
    }
    assert_eq!(r["guildPages"].as_array().unwrap().len(), REFORGE_GUILD_PAGES.len());
    let consts = [
        REFORGE_TITLE,
        REFORGE_SUB,
        SOCKETS_NONE,
        GEMS_NONE,
        SOCKETS_NOTE,
        SCRY_FOR_KIN,
        LIFT_TITLE,
        LIFT_SUB,
        LIFT_NONE,
        CODEX_TITLE,
        CODEX_SUB,
        IMPRINT_NONE,
        IMPRINT_ONCE,
        IMBUE_SUB,
        IMBUE_NONE,
    ];
    let js: Vec<&str> = r["consts"].as_array().unwrap().iter().map(s).collect();
    assert_eq!(js, consts);
    for (why, said) in pairs(&r["refusals"]) {
        assert_eq!(reforge_refusal(&why), said, "{why}");
    }
    for (why, said) in pairs(&r["liftRefusals"]) {
        assert_eq!(lift_refusal(&why), said, "{why}");
    }
    let (have, price) = (Price { shards: 3, gold: 100 }, Price { shards: 5, gold: 160 });
    for l in r["labels"].as_array().unwrap() {
        assert_eq!(reforge_label(l[0].as_str(), Some(price), have, "Imprint"), s(&l[1]));
    }
    assert_eq!(s(&r["purse"]), reforge_purse_text(1, 2500));
    assert_eq!(s(&r["price"]), reforge_price_text(Some(price)));
    assert_eq!(s(&r["note"]), reforge_note(price));
    assert_eq!(s(&r["hone"]), hone_note(price));
    assert_eq!(s(&r["salvaged"]), done::salvaged("Ring", 1));
    assert_eq!(s(&r["salvagedEvery"]), done::salvaged_every(1, 3));
    assert_eq!(s(&r["breakAsk"]), ask::break_it("Ring", 2));
    assert_eq!(s(&r["everyAsk"]), ask::every_magic(4, 6));
    assert_eq!(s(&r["imbueAsk"]), ask::imbue("Ring", "Rare"));
    assert_eq!(s(&r["reforged"]), done::reforged("Ring", "+5 Luck"));
}

#[test]
fn decor_words() {
    let Some(f) = fixture() else { return };
    let d = &f["decor"];
    let sorts: Vec<_> = DECOR_SORTS.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
    assert_eq!(pairs(&d["sorts"]), sorts);
    assert_eq!(s(&d["price"][0]), decor_price_text(None));
    assert_eq!(s(&d["price"][1]), decor_price_text(Some(40)));
    assert_eq!(s(&d["filters"][0]), decor_filters_text(0));
    assert_eq!(s(&d["filters"][1]), decor_filters_text(4));
    let why = [
        decor_why_not(None, false, 0, 0, 1, false, false),
        decor_why_not(None, true, 0, 0, 1, false, false),
        decor_why_not(Some(1), true, 0, 50, 50, true, true),
        decor_why_not(Some(1), true, 0, 50, 50, true, false),
        decor_why_not(Some(1), true, 0, 50, 50, false, false),
        decor_why_not(Some(40), true, 10, 0, 50, false, false),
        decor_why_not(Some(4), true, 10, 0, 50, false, false),
    ];
    for (js, ours) in d["whyNot"].as_array().unwrap().iter().zip(&why) {
        assert_eq!(js.as_str(), ours.as_deref());
    }
    assert_eq!(s(&d["baseSub"][0]), decor_base_sub(true, Some(3.6)));
    assert_eq!(s(&d["baseSub"][1]), decor_base_sub(false, Some(f64::NAN)));
    for (i, n) in [None, Some(0), Some(3)].into_iter().enumerate() {
        assert_eq!(s(&d["door"][i]), decor_door_line(n));
    }
    assert_eq!(s(&d["rent"][0]), decor_rent_due_text(0));
    assert_eq!(s(&d["rent"][1]), decor_rent_due_text(12));
    let consts = [
        DECOR_HOLDS_LINE,
        DECOR_BASE_EMPTY,
        DECOR_OWN_LINE,
        DECOR_MOUNT_LINE,
        DECOR_LOOK_BUTTON,
        DECOR_LOOK_LINE,
        DECOR_RENT_ONE_ROOM,
        DECOR_RENT_FINDING,
    ];
    let js: Vec<&str> = d["consts"].as_array().unwrap().iter().map(s).collect();
    assert_eq!(js, consts);
    for (i, (touch, sized)) in [(false, true), (false, false), (true, true)].into_iter().enumerate() {
        let ours: Vec<(String, String)> =
            decor_bar_keys(touch, sized).into_iter().map(|(a, b)| (a.into(), b.into())).collect();
        assert_eq!(pairs(&d["keys"][i]), ours);
    }
}
