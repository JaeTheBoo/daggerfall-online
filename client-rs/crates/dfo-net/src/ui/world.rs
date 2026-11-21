//! The dfo-ui-world windows' presses on the wire (see [`super`]).
//!
//! The journeys, the sea's windows and the fleet are the JS's own hosts' (src/scenes/world.js, navalHost, seaBountyHost, the
//! fleet): those route to [`UiRoute::Local`]. The Elite Breach's start window and panel and the POI panels' store reads
//! and words are built here, as src/scenes/eliteGates/egClient.js and src/poi/poiService.js send them.

use std::collections::HashMap;

use serde_json::{json, Value};

use super::args::{s, Args};
use super::systems::account;
use super::UiRoute;
use crate::account_routes as ar;

/// What the dfo-ui-world routes read beyond the press.
#[derive(Debug, Default)]
pub struct WorldBooks {
    /// The request id the next breach open goes under (src/scenes/eliteGates/egClient.js `requestId()`, kept in its opens before it is asked).
    pub eg_rq: Option<String>,
    /// The decrees in the start window's Wager (src/ui/eliteGates/egStartWindow.js `wager`), as an open sends them.
    pub eg_wager: Vec<i64>,
    /// The POIs the editor holds open (src/ui/poi/poiEditorPanel.js `edit.has(id)`): opening one again only selects it.
    pub poi_open: Vec<String>,
    /// The shelf entry whose Take off the shelf is armed (src/ui/poi/poiLibraryPanel.js `dropping`).
    pub poi_dropping: Option<String>,
    /// The approver's note on each submission, by `"id:rev"` (src/ui/poi/poiReviewPanel.js `notes`).
    pub poi_notes: HashMap<String, String>,
    /// The document hash the queue gave each submission, by `"id:rev"` (the queue's `docSha`).
    pub poi_doc_sha: HashMap<String, String>,
    /// The POI whose history is open (src/ui/poi/poiReviewPanel.js `history.id`).
    pub poi_history_id: Option<String>,
    /// The revision whose Put back is armed (src/ui/poi/poiReviewPanel.js `puttingBack`).
    pub poi_putting_back: Option<u32>,
}

const JOURNEY: &str = "world.js: the journey's own step";
const NAVAL: &str = "navalHost.js: the ship's window's model";
const POI_DOC: &str = "poiEditorPanel.js: the open POI document";
const POI_STORE: &str = "poiEditorPanel.js: the store act on the POI selected (saved first where it changed)";

/// The route for `screen`'s `verb`, or None when `screen` is not one of dfo-ui-world's windows.
/// Where a pile's stock ask goes: the character home's link (realm_session.rs HomeSession::roll), which the online
/// driver holds, not the relay or the account door.
pub const STOCK_ROLL: &str = "realmHome.js roll: { t: 'roll', q, s: [source] } on the character home's link";
/// The line when no home holds the character (accountClient.js the realm's `offline` word).
pub const STOCK_OFFLINE: &str = "The realm is not answering. Try again.";

/// A stock ask's source (`[key, source JSON]`): a treasure pile's `{ k: 'treasure', i, bt, lt?, f? }`
/// (stockBook.js stockSourceOk's treasure arm: only those fields, whole `i` 0..31, `bt` 0..255, `lt` 0..18, `f`
/// 0..1000000).
pub fn stock_source(a: &Args) -> Option<serde_json::Value> {
    let key = a.at(0)?;
    let s: serde_json::Value = serde_json::from_str(a.at(1)?).ok()?;
    let whole = |v: &serde_json::Value, lo: i64, hi: i64| v.as_i64().is_some_and(|n| (lo..=hi).contains(&n));
    let only = s.as_object()?.keys().all(|k| ["k", "i", "bt", "lt", "f"].contains(&k.as_str()));
    let ok = only
        && s["k"] == "treasure"
        && key.starts_with("treasure:")
        && whole(&s["i"], 0, 31)
        && whole(&s["bt"], 0, 255)
        && (s.get("lt").is_none() || whole(&s["lt"], 0, 18))
        && (s.get("f").is_none() || whole(&s["f"], 0, 1_000_000));
    ok.then_some(s)
}

pub fn route(screen: &str, verb: &str, a: &Args, books: &WorldBooks) -> Option<UiRoute> {
    use UiRoute::{Local, Window};
    let r = match (screen, verb) {
        // a treasure pile's stock (net/realm/stockBook.js): the page asks its character home `{ t: 'roll', q, s }`
        // (systems/realmHome.js roll), and the home asks the judge's /v1/stock; a source that does not read is no ask
        ("stock", "open") => match stock_source(a) {
            Some(_) => UiRoute::Local(STOCK_ROLL),
            None => UiRoute::Refused,
        },
        ("heldmap" | "heldtown" | "helddungeon", "Closed" | "Help" | "Close") => Window,
        ("heldmap" | "heldtown" | "helddungeon", "Travel" | "Teleport" | "LocationInfo") => match press_pixel(a) {
            None => UiRoute::Refused,
            Some(_) if verb == "LocationInfo" => Window,
            Some(_) if verb == "Travel" => Local("world.js: the journey to the pick (fastTravelTo)"),
            Some(_) => Local("world.js: the teleport to the pick (activateTeleportationTravel)"),
        },
        ("travelpopup", "Exit" | "LocationInfo" | "Close") => Window,
        ("travelpopup", "Travel") => Local("world.js fastTravelTo: the journey the popup priced"),
        ("journey", "Swallowed") => Window,
        ("journey", "OpenMap" | "Close" | "Cancel" | "PaceRequest") => Local(JOURNEY),
        ("etherchart", "Close") => Window,
        ("etherchart", "Overworld") => Local("etherHost.js: the Overworld door"),
        ("wildzone", "Back" | "ToggleNames" | "Close") => Window,
        ("wildzone", "Begin") => Local(JOURNEY),

        ("plunder", "TakeAll" | "OpenHold" | "Choose" | "Fate") => Local(NAVAL),
        ("plunder" | "yard", "Exit") => Local("navalPlunderDoor.js: the window's door shut"),
        ("plunder" | "yard" | "fleet", "Close") | ("yard", "Tab") => Window,
        ("yard", "Buy" | "BuyAll" | "BuyProvision" | "ExBuy" | "ExSell") => Local(NAVAL),
        ("yard", "TakeContract" | "GiveUp" | "BuyMarque" | "BuyChart" | "BuyCarrack") => {
            Local("harbourOffice.js: the harbourmaster's act")
        }
        // dfo-app's sea host (hosts/combat/sea.rs yard_press) asks the account for each
        ("yard", "Collect" | "CollectPrizes" | "Reclaim" | "Post") => Window,
        ("fleet", "Act" | "Refit" | "Rename" | "Plaque" | "Role" | "Colours" | "Paint" | "Figurehead") => {
            Local("fleetPage.js: the fleet's act on the ship")
        }

        ("egboard", "Tab" | "Close") | ("egstart", "ToggleDecree" | "Cancel" | "Close") => Window,
        ("egstart", "Open") => match a.i64("ew", 0) {
            Some(ew) => eg_open(books, false, ew, &books.eg_wager),
            None => UiRoute::Refused,
        },
        ("egstart", "Rehearse") => eg_open(books, true, 0, &[]),
        ("egstart", "Boards") => account(ar::account_eg_board()), // pkg-panels-trade: egBoardWindow.js openEgBoard asks accountEg.board
        ("egpanel", "Take") => match a.i64("", 0) {
            Some(v) => eg("pick", json!({ "v": v })),
            None => UiRoute::Refused,
        },
        ("egpanel", "Vote") => match (a.named("q"), a.i64("opt", 99)) {
            (Some(q), Some(y)) => eg("vote", json!({ "q": q, "y": y })),
            _ => UiRoute::Refused,
        },
        ("egpanel", "SurplusCard") => eg("surplus", json!({ "use": 0 })),
        ("egpanel", "SurplusReroll") => eg("surplus", json!({ "use": 1 })),
        ("egpanel" | "egrecap", "Close") => Window,

        ("firmament", "Learn" | "Remove" | "Discard" | "Share" | "Close") => Window,
        ("firmament", "Accept") => Local("firmamentBook.js commit: the tree under the book's own request id"),
        ("firmament", "Respec") => Local("firmamentBook.js respec: a realm gold act"),

        ("poieditor", "Close") => Window,
        ("poieditor", "Refresh") => account(ar::poi_list()),
        ("poieditor", "Open") => match a.at(0) {
            Some(id) if books.poi_open.iter().any(|o| o == id) => Window,
            Some(id) => account(ar::poi_history(&s(id))),
            None => UiRoute::Refused,
        },
        ("poieditor", "Library" | "Approvals" | "History" | "EditUvs") => Local("poiEditorPanel.js: its own panel"),
        ("poieditor", "SaveDraft" | "Submit" | "Withdraw" | "Retire") => Local(POI_STORE),
        ("poieditor", "KeepInLibrary") => Local("poiLibraryPanel.js: the keep dialog"),
        ("poieditor", "ImportModel" | "ExportPack" | "ImportPack" | "ExportGlb") => {
            Local("poiEditorPanel.js: a file to or from the builder's disk")
        }
        ("poieditor", "Map" | "ExitBack" | "ExitHere") => Local("poiEditorMount.js: the editor's map and exits"),
        (
            "poieditor",
            "Tool" | "ToggleSpace" | "ToggleSnap" | "Undo" | "Redo" | "NewPoi" | "Select" | "Edit" | "Toggle" | "Cycle"
            | "AddLight" | "RemovePart" | "RemoveLight" | "Revert",
        ) => Local(POI_DOC),

        (
            "poilibrary",
            "EditQuery" | "Query" | "ToggleMine" | "ShowMore" | "Close" | "EditName" | "EditTags" | "EditAbout"
            | "Cancel",
        ) => Window,
        ("poilibrary", "Refresh") => account(ar::poi_shelf()),
        ("poilibrary", "Place" | "SaveGlb" | "Change") => match a.at(0) {
            Some(id) => account(ar::poi_shelf_entry(&s(id))),
            None => UiRoute::Refused,
        },
        // The first press arms it on the page; the second takes it off.
        ("poilibrary", "Drop") => match a.at(0) {
            Some(id) if books.poi_dropping.as_deref() == Some(id) => account(ar::poi_unshelve(&s(id))),
            Some(_) => Window,
            None => UiRoute::Refused,
        },
        ("poilibrary", "Keep") => Local("poiLibraryPanel.js putOnShelf: the model's assets, then the shelf"),

        ("poireview", "Close" | "Flip" | "EditNote" | "Query") => Window,
        ("poireview", "Refresh") => account(ar::poi_queue()),
        ("poireview", "Look") => Local("poiReviewPanel.js: the editor shows the submission"),
        ("poireview", "Approve" | "SendBack") => match (a.at(0), a.u32("", 1)) {
            (Some(id), Some(rev)) => review(books, id, rev, verb == "Approve"),
            _ => UiRoute::Refused,
        },
        ("poihistory", "Close" | "Query") => Window,
        ("poihistory", "Open") => Local("poiReviewPanel.js: the editor opens the revision"),
        ("poihistory", "PutBack") => match (a.u32("", 0), books.poi_history_id.as_deref()) {
            (Some(rev), Some(id)) if books.poi_putting_back == Some(rev) => {
                account(ar::poi_rollback(&s(id), &json!(rev)))
            }
            (Some(_), _) => Window,
            _ => UiRoute::Refused,
        },
        ("poiuv", "Cancel" | "EditMargin" | "EditDensity" | "Close" | "Query") => Window,
        (
            "poiuv",
            "Mode" | "Tool" | "Material" | "Turn" | "FlipU" | "FlipV" | "Fit" | "MarkSeam" | "ClearSeam" | "Unwrap"
            | "Undo" | "Redo" | "Project" | "Pack" | "ToggleTurnIslands" | "SetDensity" | "Apply",
        ) => Local("poiUvPanel.js: the open mesh's UVs"),

        (
            "heldmap" | "heldtown" | "helddungeon" | "travelpopup" | "journey" | "etherchart" | "wildzone" | "plunder"
            | "yard" | "fleet" | "egboard" | "egstart" | "egpanel" | "egrecap" | "firmament" | "poieditor"
            | "poilibrary" | "poireview" | "poihistory" | "poiuv",
            _,
        ) => UiRoute::Refused,
        _ => return None,
    };
    Some(r)
}

/// A press's world map pixel (`pixel=(px, py)`), on the world's grid past the Bay too (src/net/wire.js worldPixelOk).
pub fn press_pixel(a: &Args) -> Option<(i32, i32)> {
    let inner = a.named("pixel")?.strip_prefix('(')?.strip_suffix(')')?;
    let (x, y) = inner.split_once(',')?;
    let (px, py) = (x.trim().parse().ok()?, y.trim().parse().ok()?);
    (dfo_intent::world_pixel_ok(px) && dfo_intent::world_pixel_ok(py)).then_some((px, py))
}

/// src/scenes/eliteGates/egClient.js open(rh, { ew, wg }): the accountEg door's open under the kept request id.
fn eg_open(b: &WorldBooks, rh: bool, ew: i64, wg: &[i64]) -> UiRoute {
    match &b.eg_rq {
        Some(rq) => account(ar::account_eg_open(&s(rq), &json!(rh), &json!({ "ew": ew, "wg": wg }))),
        None => UiRoute::Refused,
    }
}

/// src/net/online.js sendEg(k, fields), as src/scenes/eliteGates/egClient.js's panel calls it.
fn eg(k: &str, fields: Value) -> UiRoute {
    UiRoute::RelaySend { send: "send_eg", arg: json!([k, fields]) }
}

/// src/ui/poi/poiReviewPanel.js decideOn: the note trimmed (none is null); a send back with none is refused on the page.
fn review(b: &WorldBooks, id: &str, rev: u32, approve: bool) -> UiRoute {
    let key = format!("{id}:{rev}");
    let note = b.poi_notes.get(&key).map(|n| n.trim()).unwrap_or("");
    if !approve && note.is_empty() {
        return UiRoute::Window;
    }
    let note = if note.is_empty() { Value::Null } else { s(note) };
    let sha = b.poi_doc_sha.get(&key).map_or(Value::Null, |v| s(v));
    let verdict = if approve { "approve" } else { "reject" };
    account(ar::poi_review(&s(id), &json!(rev), &s(verdict), &note, &sha))
}
