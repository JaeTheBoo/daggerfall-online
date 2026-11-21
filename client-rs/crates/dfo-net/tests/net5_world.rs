//! The dfo-ui-world windows' presses held to the JS: `conformance/net5/world.mjs` built each request the JS's handlers
//! send (the Elite Breach's open and panel words, the POI panels' store reads and words) and kept it, with the relay's
//! verdict on each breach word, and the held map's picks past the Bay with their worldPixelKey
//! (fixtures/net5/world/cases.json). The same press routes here to the same request. Every other variant of every
//! dfo-ui-world request enum is in the table below with the route kind it takes.

use dfo_intent::UiAsk;
use dfo_net::ui::args::Args;
use dfo_net::ui::world::press_pixel;
use dfo_net::ui::{route, UiBooks, UiRoute};
use serde_json::{json, Value};
use std::path::PathBuf;

fn fixture() -> Value {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/net5/world/cases.json");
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

fn shape(r: &UiRoute) -> Value {
    match r {
        UiRoute::Account(a) => json!({"kind": "Account", "method": a.method, "path": a.path, "body": a.body}),
        UiRoute::RelaySend { send, arg } => json!({"kind": "RelaySend", "send": send, "arg": arg}),
        other => json!({"kind": format!("{other:?}")}),
    }
}

fn books_of(b: &Value) -> UiBooks {
    let mut books = UiBooks::default();
    let w = &mut books.world;
    w.eg_rq = b["eg_rq"].as_str().map(str::to_string);
    w.eg_wager = b["eg_wager"].as_array().unwrap().iter().map(|v| v.as_i64().unwrap()).collect();
    w.poi_open = strings(&b["poi_open"]);
    w.poi_dropping = b["poi_dropping"].as_str().map(str::to_string);
    w.poi_notes = map(&b["poi_notes"]);
    w.poi_doc_sha = map(&b["poi_doc_sha"]);
    w.poi_history_id = b["poi_history_id"].as_str().map(str::to_string);
    w.poi_putting_back = b["poi_putting_back"].as_u64().map(|v| v as u32);
    books
}

#[test]
fn the_breach_and_poi_presses_are_the_js_requests() {
    let f = fixture();
    let mut books = books_of(&f["books"]);
    let cases = f["cases"].as_array().expect("cases");
    assert!(cases.len() >= 19);
    for c in cases {
        let a = UiAsk {
            screen: c["screen"].as_str().unwrap().into(),
            verb: c["verb"].as_str().unwrap().into(),
            args: strings(&c["args"]),
        };
        assert_eq!(shape(&route(&a, &mut books)), c["route"], "{a:?}");
        if c["route"]["kind"] == "RelaySend" {
            assert_eq!(c["accepted"], true, "the relay takes {a:?}'s word");
        }
    }
}

#[test]
fn a_pick_past_the_bay_keeps_its_world_pixel() {
    let f = fixture();
    let mut books = UiBooks::default();
    let picks = f["picks"].as_array().expect("picks");
    assert!(picks.iter().any(|p| p["pixel"][0].as_i64().unwrap() < 0 || p["pixel"][1].as_i64().unwrap() > 999));
    for p in picks {
        let (px, py) = (p["pixel"][0].as_i64().unwrap() as i32, p["pixel"][1].as_i64().unwrap() as i32);
        let arg = format!("pixel=({px}, {py})");
        let raw = vec![arg.clone()];
        assert_eq!(press_pixel(&Args::new(&raw)).is_some(), p["ok"] == true, "{arg}");
        assert_eq!(dfo_intent::world_pixel_key(px, py) as u64, p["key"].as_u64().unwrap(), "{arg}");
        let travel = route(&ask("heldmap", "Travel", &[&arg, "opts=TravelOpts { speed: Cautious }"]), &mut books);
        assert!(matches!(travel, UiRoute::Local(_)), "{arg}: {travel:?}");
    }
    let off = route(&ask("heldmap", "Teleport", &["pixel=(9000, 12)"]), &mut books);
    assert_eq!(off, UiRoute::Refused, "off the world's grid");
}

#[derive(Debug, PartialEq)]
enum K {
    W,
    L,
    A,
    S,
    R,
}

fn kind(r: &UiRoute) -> Option<K> {
    match r {
        UiRoute::Window => Some(K::W),
        UiRoute::Local(_) => Some(K::L),
        UiRoute::Account(_) => Some(K::A),
        UiRoute::RelaySend { .. } => Some(K::S),
        UiRoute::Refused => Some(K::R),
        _ => None,
    }
}

/// Every variant of every dfo-ui-world request enum a window press makes, as `panels::req` prints it, with the kind
/// it routes to under books with nothing kept.
#[test]
fn every_world_press_has_its_route() {
    use K::*;
    let px = "pixel=(-37, 1412)";
    let table: &[(&str, &str, &[&str], K)] = &[
        // HeldRequest (src/ui/heldMap.js), on each of its three sheets
        ("heldmap", "Closed", &[], W),
        ("heldmap", "Travel", &[px, "opts=TravelOpts { speed: Reckless }"], L),
        ("heldmap", "Teleport", &[px], L),
        ("heldmap", "LocationInfo", &[px], W),
        ("heldmap", "Help", &[], W),
        ("heldtown", "Travel", &["pixel=(212, 340)", "opts=TravelOpts { speed: Cautious }"], L),
        ("helddungeon", "Help", &[], W),
        ("heldmap", "Travel", &["pixel=(1, two)"], R),
        // PopupRequest (src/ui/travel/travelPopUp.js); the app sends its Travel as the choice alone
        ("travelpopup", "Travel", &["Choice { speed: Cautious, ship: false, inn: true }"], L),
        ("travelpopup", "Exit", &[], W),
        ("travelpopup", "LocationInfo", &[], W),
        // ControlRequest (src/ui/travel/travelControlUI.js) and the pace dials (PaceRequest)
        ("journey", "OpenMap", &[], L),
        ("journey", "Close", &[], L),
        ("journey", "Cancel", &[], L),
        ("journey", "Swallowed", &[], W),
        ("journey", "PaceRequest", &["dial=Foe", "dir=1"], L),
        // ChartRequest (src/ui/etherChartWindow.js)
        ("etherchart", "Close", &[], W),
        ("etherchart", "Overworld", &[], L),
        // LegendRequest (src/ui/wild/wildZoneMap.js)
        ("wildzone", "Back", &[], W),
        ("wildzone", "ToggleNames", &[], W),
        ("wildzone", "Begin", &[], L),
        // PlunderRequest (src/ui/naval/navalPlunderWindow.js)
        ("plunder", "TakeAll", &[], L),
        ("plunder", "OpenHold", &[], L),
        ("plunder", "Choose", &["cannon"], L),
        ("plunder", "Fate", &["Scuttle"], L),
        ("plunder", "Exit", &["leave"], L),
        // YardRequest (src/ui/naval/navalYardWindow.js)
        ("yard", "Buy", &["hull"], L),
        ("yard", "BuyAll", &[], L),
        ("yard", "BuyProvision", &["rum"], L),
        ("yard", "Tab", &["Office"], W),
        ("yard", "TakeContract", &["c-1"], L),
        ("yard", "GiveUp", &["c-1"], L),
        ("yard", "BuyMarque", &[], L),
        ("yard", "BuyChart", &[], L),
        ("yard", "BuyCarrack", &[], L),
        ("yard", "Collect", &[], L),
        ("yard", "CollectPrizes", &[], L),
        ("yard", "Reclaim", &[], L),
        ("yard", "Post", &["id=ch-1", "name=Red Ann", "gold=500.0"], L),
        ("yard", "ExBuy", &["silk", "10"], L),
        ("yard", "ExSell", &["silk", "None"], L),
        ("yard", "Exit", &["close"], L),
        // FleetRequest (src/ui/fleetPage.js)
        ("fleet", "Act", &["uid=s-1", "verb=summon"], L),
        ("fleet", "Refit", &["uid=s-1", "line=copper"], L),
        ("fleet", "Rename", &["uid=s-1", "name=Gull"], L),
        ("fleet", "Plaque", &["uid=s-1", "show=true"], L),
        ("fleet", "Role", &["uid=s-1", "hand=Ann", "role=gunner"], L),
        ("fleet", "Colours", &["uid=s-1", "design=None"], L),
        ("fleet", "Paint", &["uid=s-1", "livery=Some([(\"hull\", 2)])"], L),
        ("fleet", "Figurehead", &["uid=s-1"], L),
        // the Elite Breach (eliteGates/): BoardRequest, StartRequest, PanelRequest, RecapRequest
        ("egboard", "Tab", &["runs"], W),
        ("egboard", "Close", &[], W),
        ("egstart", "Open", &["ew=2"], R),
        ("egstart", "ToggleDecree", &["4"], W),
        ("egstart", "Rehearse", &[], R),
        ("egstart", "Boards", &[], A), // pkg-panels-trade
        ("egstart", "Cancel", &[], W),
        ("egpanel", "Take", &["5"], S),
        ("egpanel", "Vote", &["q=respite", "opt=0"], S),
        ("egpanel", "SurplusCard", &[], S),
        ("egpanel", "SurplusReroll", &[], S),
        ("egpanel", "Take", &["five"], R),
        ("egrecap", "Close", &[], W),
        // FirmamentRequest (src/ui/firmamentWindow.js)
        ("firmament", "Learn", &["sw_1"], W),
        ("firmament", "Remove", &["sw_1"], W),
        ("firmament", "Accept", &[], L),
        ("firmament", "Discard", &[], W),
        ("firmament", "Respec", &[], L),
        ("firmament", "Share", &[], W),
        ("firmament", "Close", &[], W),
        // PoiRequest (src/ui/poi/poiEditorPanel.js)
        ("poieditor", "Tool", &["Move"], L),
        ("poieditor", "ToggleSpace", &[], L),
        ("poieditor", "ToggleSnap", &[], L),
        ("poieditor", "Undo", &[], L),
        ("poieditor", "Redo", &[], L),
        ("poieditor", "NewPoi", &[], L),
        ("poieditor", "ImportModel", &[], L),
        ("poieditor", "Library", &[], L),
        ("poieditor", "Approvals", &[], L),
        ("poieditor", "ExportPack", &[], L),
        ("poieditor", "ImportPack", &[], L),
        ("poieditor", "Map", &[], L),
        ("poieditor", "ExitBack", &[], L),
        ("poieditor", "ExitHere", &[], L),
        ("poieditor", "Refresh", &[], A),
        ("poieditor", "Open", &["poi-3"], A),
        ("poieditor", "Select", &["Part(\"poi-3\", 1)"], L),
        ("poieditor", "Edit", &["Name"], L),
        ("poieditor", "Toggle", &["solid"], L),
        ("poieditor", "Cycle", &["0", "wrap"], L),
        ("poieditor", "AddLight", &[], L),
        ("poieditor", "RemovePart", &[], L),
        ("poieditor", "RemoveLight", &[], L),
        ("poieditor", "KeepInLibrary", &[], L),
        ("poieditor", "History", &[], L),
        ("poieditor", "ExportGlb", &[], L),
        ("poieditor", "EditUvs", &["1"], L),
        ("poieditor", "SaveDraft", &[], L),
        ("poieditor", "Submit", &[], L),
        ("poieditor", "Withdraw", &[], L),
        ("poieditor", "Retire", &[], L),
        ("poieditor", "Revert", &[], L),
        ("poieditor", "Close", &[], W),
        // LibraryRequest and KeepRequest (src/ui/poi/poiLibraryPanel.js); Query is the search field's answer
        ("poilibrary", "EditQuery", &[], W),
        ("poilibrary", "Query", &["tower"], W),
        ("poilibrary", "ToggleMine", &[], W),
        ("poilibrary", "Refresh", &[], A),
        ("poilibrary", "Close", &[], W),
        ("poilibrary", "ShowMore", &[], W),
        ("poilibrary", "Place", &["shelf-1"], A),
        ("poilibrary", "SaveGlb", &["shelf-1"], A),
        ("poilibrary", "Change", &["shelf-1"], A),
        ("poilibrary", "Drop", &["shelf-1"], W),
        ("poilibrary", "EditName", &[], W),
        ("poilibrary", "EditTags", &[], W),
        ("poilibrary", "EditAbout", &[], W),
        ("poilibrary", "Keep", &[], L),
        ("poilibrary", "Cancel", &[], W),
        // ReviewRequest and HistoryRequest (src/ui/poi/poiReviewPanel.js)
        ("poireview", "Refresh", &[], A),
        ("poireview", "Close", &[], W),
        ("poireview", "Look", &["poi-7", "3"], L),
        ("poireview", "Flip", &[], W),
        ("poireview", "EditNote", &["poi-7", "3"], W),
        ("poireview", "Approve", &["poi-7", "3"], A),
        ("poireview", "SendBack", &["poi-7", "3"], W),
        ("poihistory", "Close", &[], W),
        ("poihistory", "Open", &["2"], L),
        ("poihistory", "PutBack", &["2"], W),
        // UvRequest (src/ui/poi/poiUvPanel.js)
        ("poiuv", "Mode", &["Faces"], L),
        ("poiuv", "Tool", &["Move"], L),
        ("poiuv", "Material", &["1"], L),
        ("poiuv", "Turn", &["90.0"], L),
        ("poiuv", "FlipU", &[], L),
        ("poiuv", "FlipV", &[], L),
        ("poiuv", "Fit", &[], L),
        ("poiuv", "MarkSeam", &[], L),
        ("poiuv", "ClearSeam", &[], L),
        ("poiuv", "Unwrap", &[], L),
        ("poiuv", "Undo", &[], L),
        ("poiuv", "Redo", &[], L),
        ("poiuv", "Project", &["Box"], L),
        ("poiuv", "Pack", &[], L),
        ("poiuv", "EditMargin", &[], W),
        ("poiuv", "ToggleTurnIslands", &[], L),
        ("poiuv", "EditDensity", &[], W),
        ("poiuv", "SetDensity", &[], L),
        ("poiuv", "Apply", &[], L),
        ("poiuv", "Cancel", &[], W),
        // not a press these windows make
        ("yard", "Sink", &[], R),
    ];
    let mut books = UiBooks::default();
    for (screen, verb, args, want) in table {
        let r = route(&ask(screen, verb, args), &mut books);
        assert_eq!(kind(&r).as_ref(), Some(want), "{screen} {verb} {args:?}: {r:?}");
    }
}

#[test]
fn an_armed_press_waits_for_its_second() {
    let mut books = UiBooks::default();
    books.world.poi_dropping = Some("shelf-1".into());
    books.world.poi_history_id = Some("poi-9".into());
    books.world.poi_putting_back = Some(2);
    assert!(matches!(route(&ask("poilibrary", "Drop", &["shelf-1"]), &mut books), UiRoute::Account(_)));
    assert_eq!(route(&ask("poilibrary", "Drop", &["shelf-2"]), &mut books), UiRoute::Window);
    assert!(matches!(route(&ask("poihistory", "PutBack", &["2"]), &mut books), UiRoute::Account(_)));
    assert_eq!(route(&ask("poihistory", "PutBack", &["3"]), &mut books), UiRoute::Window);
    books.world.poi_open = vec!["poi-3".into()];
    assert_eq!(route(&ask("poieditor", "Open", &["poi-3"]), &mut books), UiRoute::Window, "already open: selected");
}

#[test]
fn a_treasure_piles_stock_ask_reads_its_source() {
    let mut books = UiBooks::default();
    let mut r = |args: &[&str]| route(&ask("stock", "open", args), &mut books);
    let ok = r(&["treasure:0", r#"{"k":"treasure","i":0,"bt":15,"lt":6,"f":42}"#]);
    assert_eq!(ok, UiRoute::Unported(dfo_net::ui::world::STOCK_ROLL));
    for bad in [
        r#"{"k":"shelf","i":0,"bt":15}"#,
        r#"{"k":"treasure","i":32,"bt":15}"#,
        r#"{"k":"treasure","i":0,"bt":15,"lt":19}"#,
        r#"{"k":"treasure","i":0,"bt":15,"ql":3}"#,
        "not json",
    ] {
        assert_eq!(r(&["treasure:0", bad]), UiRoute::Refused, "{bad}");
    }
    assert_eq!(r(&["shelf:0", r#"{"k":"treasure","i":0,"bt":15}"#]), UiRoute::Refused);
}
