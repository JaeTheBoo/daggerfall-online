//! The dfo-ui-systems windows' presses held to the JS: `conformance/net5/systems.mjs` drove the account flow's own
//! presses (the Collections page's Wear and Try again) over a fake fetch and kept each request
//! (fixtures/net5/systems/cases.json); the same press routes here to the same method, path and body. Every other
//! variant of every dfo-ui-systems request enum is in the table below with the route kind it takes.

use dfo_intent::UiAsk;
use dfo_net::ui::{route, UiBooks, UiRoute};
use serde_json::{json, Value};
use std::path::PathBuf;

fn fixture() -> Value {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/net5/systems/cases.json");
    let text = std::fs::read_to_string(&p)
        .unwrap_or_else(|e| panic!("{}: {e} (run node conformance/run-all.mjs net5)", p.display()));
    serde_json::from_str(&text).expect("fixture is JSON")
}

fn ask(screen: &str, verb: &str, args: &[&str]) -> UiAsk {
    UiAsk { screen: screen.into(), verb: verb.into(), args: args.iter().map(|s| s.to_string()).collect() }
}

fn strings(v: &Value) -> Vec<String> {
    v.as_array().into_iter().flatten().map(|s| s.as_str().expect("a string").to_string()).collect()
}

fn map(v: &Value) -> std::collections::HashMap<String, String> {
    v.as_object().into_iter().flatten().map(|(k, x)| (k.clone(), x.as_str().expect("a string").to_string())).collect()
}

fn opt(v: &Value) -> Option<String> {
    v.as_str().map(str::to_string)
}

/// The route as the fixture writes it.
fn shape(r: &UiRoute) -> Value {
    match r {
        UiRoute::Account(a) => json!({"kind": "Account", "method": a.method, "path": a.path, "body": a.body}),
        UiRoute::RelaySend { send, arg } => json!({"kind": "RelaySend", "send": send, "arg": arg}),
        other => json!({"kind": format!("{other:?}")}),
    }
}

#[test]
fn the_account_flows_presses_are_the_js_requests() {
    let f = fixture();
    let b = &f["books"];
    let mut books = UiBooks::default();
    books.systems.title = opt(&b["title"]);
    books.systems.aura = opt(&b["aura"]);
    books.systems.icon = opt(&b["icon"]);
    books.systems.glyphs_off = strings(&b["glyphs_off"]);
    books.systems.armory_slot = map(&b["armory_slot"]);
    books.systems.armory_worn = map(&b["armory_worn"]);
    let cases = f["cases"].as_array().expect("cases");
    assert!(cases.len() >= 10);
    for c in cases {
        let args = strings(&c["args"]);
        let a = UiAsk { screen: c["screen"].as_str().unwrap().into(), verb: c["verb"].as_str().unwrap().into(), args };
        assert_eq!(shape(&route(&a, &mut books)), c["route"], "{a:?}");
    }
}

#[derive(Debug, PartialEq)]
enum K {
    W,
    L,
    A,
    R,
}

fn kind(r: &UiRoute) -> Option<K> {
    match r {
        UiRoute::Window => Some(K::W),
        UiRoute::Local(_) => Some(K::L),
        UiRoute::Account(_) => Some(K::A),
        UiRoute::Refused => Some(K::R),
        _ => None,
    }
}

/// Every variant of every dfo-ui-systems request enum, as `panels::req` prints it, with the kind it routes to.
#[test]
fn every_systems_press_has_its_route() {
    use K::*;
    let table: &[(&str, &str, &[&str], K)] = &[
        // ProfRequest (src/ui/professions/profPages.js)
        ("professions", "None", &[], W),
        ("professions", "Close", &[], W),
        ("professions", "Choose", &["profession=smithing", "rank=2", "spec=edge", "trial=false"], L),
        ("professions", "SetGentle", &["true"], L),
        ("professions", "EditSearch", &[], W),
        ("professions", "Withdraw", &["material=iron", "qty=5"], L),
        ("professions", "Work", &["station=forge", "work=saw", "n=2"], L),
        ("professions", "Craft", &["station=forge", "recipe=dagger"], L),
        ("professions", "Quick", &["station=forge", "recipe=dagger"], L),
        ("professions", "CraftTimes", &["station=forge", "recipe=dagger", "n=3"], L),
        ("professions", "Toggle", &["station=bench", "recipe=plank", "toggle=heartwood"], W),
        ("professions", "ActPress", &["station=forge"], L),
        ("professions", "SetDown", &["station=forge"], L),
        ("professions", "MasterGo", &["station=forge", "recipe=dagger", "lines=[\"a\", \"b\"]"], L),
        // CollRequest (src/ui/collections/wardrobePart.js)
        ("collections", "None", &[], W),
        ("collections", "Part", &["2"], W),
        ("collections", "Wear", &["kind=Title", "key=sprout"], A),
        ("collections", "Wear", &["kind=Armory", "key=nowhere"], R),
        ("collections", "Retry", &[], A),
        ("collections", "Close", &[], W),
        // WardrobeRequest (src/ui/wardrobe/wardrobeWindow.js)
        ("wardrobe", "None", &[], W),
        ("wardrobe", "Try", &["piece=0", "look=Some(2)"], W),
        ("wardrobe", "Wear", &["piece=0", "look=2"], L),
        ("wardrobe", "Clear", &["piece=0"], L),
        ("wardrobe", "Close", &[], W),
        // ReforgeRequest (src/ui/reforgeWindow.js), the guild's and the temple's
        ("reforge", "None", &[], W),
        ("reforge", "Page", &["Imbue"], W),
        ("reforge", "Pick", &["page=Reforge", "row=1"], W),
        ("reforge", "Press", &["page=Reforge", "at=Line(1)"], L),
        ("reforge", "Close", &[], W),
        ("lift", "Press", &["page=Lift", "at=Row"], L),
        ("lift", "Page", &["Lift"], W),
        // DecorRequest (src/ui/decorPanel.js over src/scenes/decor/decorTool.js)
        ("decor", "None", &[], W),
        ("decor", "Start", &[], L),
        ("decor", "Mode", &["Room"], W),
        ("decor", "Select", &["3"], W),
        ("decor", "Sort", &["1"], W),
        ("decor", "Size", &["-1"], W),
        ("decor", "Act", &["mode=Room", "row=0", "act=Remove"], L),
        ("decor", "Bar", &["Place"], L),
        ("decor", "Slot", &["4"], L),
        ("decor", "Close", &[], L),
        // RestRequest (src/ui/restWindow.js)
        ("rest", "None", &[], W),
        ("rest", "RestWhile", &["warned=false"], L),
        ("rest", "RestHealed", &["warned=true"], L),
        ("rest", "Start", &["mode=While", "hours=4"], L),
        ("rest", "LoiterInstead", &[], L),
        ("rest", "Stop", &[], L),
        ("rest", "StopChannel", &["snuff=true"], L),
        ("rest", "Close", &[], L),
        ("rest", "Finished", &[], L),
        // BountyRequest (src/ui/bounty/bountyWindow.js), and the payday notice
        ("bounty", "None", &[], W),
        ("bounty", "Pick", &[], W),
        ("bounty", "Take", &["b:1:2:3"], L),
        ("bounty", "Drop", &["b:1:2:3"], L),
        ("bounty", "Share", &["b:1:2:3"], L),
        ("bounty", "TakeMark", &["m:1"], L),
        ("bounty", "DropMark", &["m:1"], L),
        ("bounty", "Close", &[], W),
        ("payday", "Close", &[], W),
        // QlRequest (src/ui/questlines/qlJournal.js)
        ("questlines", "None", &[], W),
        ("questlines", "Select", &["1"], W),
        ("questlines", "Take", &["offer=o-1", "index=2"], L),
        ("questlines", "Close", &[], W),
        // the Revenants page and FateRequest (src/ui/revenant/revenantFateView.js)
        ("revenants", "Close", &[], W),
        ("fate", "None", &[], W),
        ("fate", "Pick", &["Some(\"spare\")"], W),
        ("fate", "Choose", &["spare"], L),
        ("fate", "Leave", &[], L),
        // GrowthRequest (src/ui/growth/growthTab.js, src/ui/growth/specGuide.js)
        ("growth", "None", &[], W),
        ("growth", "Section", &["Level"], W),
        ("growth", "OpenLevel", &[], L),
        ("growth", "AskPvp30", &[], W),
        ("growth", "OpenFirmament", &[], L),
        ("growth", "OpenCaptain", &[], L),
        ("growth", "OpenMaster", &[], L),
        ("growth", "Choose", &["family=Combat", "path=duelist"], L),
        ("growth", "Reset", &["Combat"], L),
        ("growth", "Swap", &["out=3", "inn=9"], L),
        ("growth", "Close", &[], W),
        // LegacyRequest (src/ui/legacy/legacyModelChoice.js, src/ui/legacy/legacySuccession.js, src/ui/legacy/legacyDoor.js)
        ("legacy", "None", &[], W),
        ("legacy", "Model", &["bloodline"], L),
        ("legacy", "End", &[], L),
        ("legacy", "Close", &[], W),
        ("succession", "None", &[], W),
        ("succession", "Choose", &["heir-1"], L),
        ("succession", "Act", &["talk"], L),
        ("succession", "End", &[], L),
        ("succession", "Close", &[], L),
        // not a press these windows make
        ("rest", "Dance", &[], R),
        ("payday", "Take", &[], R),
    ];
    let mut books = UiBooks::default();
    for (screen, verb, args, want) in table {
        let r = route(&ask(screen, verb, args), &mut books);
        assert_eq!(kind(&r).as_ref(), Some(want), "{screen} {verb} {args:?}: {r:?}");
    }
}

#[test]
fn another_familys_screen_is_not_these_windows() {
    let r = dfo_net::ui::systems::route("heldmap", "Help", &dfo_net::ui::args::Args::new(&[]), &Default::default());
    assert_eq!(r, None);
}
