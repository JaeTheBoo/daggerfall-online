//! The dfo-ui-systems windows' presses on the wire (see [`super`]).
//!
//! Most of these windows hand their presses to the JS's own hosts (the station's act, the bounty ledger, the decorator,
//! the rest rules, the realm's acts): those route to [`UiRoute::Local`] by the step's name. The Collections page's Wear
//! and Try again are the account flow's own requests and are built here.

use std::collections::HashMap;

use serde_json::{json, Value};

use super::args::{s, Args};
use super::UiRoute;
use crate::account_routes as ar;

/// What the dfo-ui-systems routes read beyond the press.
#[derive(Debug, Default)]
pub struct SystemsBooks {
    /// The title the account wears (src/ui/accountFlow.js `wardrobe.title`); pressing it again takes it off.
    pub title: Option<String>,
    /// The aura worn (`wardrobe.aura`).
    pub aura: Option<String>,
    /// The icon worn (`wardrobe.icon`).
    pub icon: Option<String>,
    /// The glyphs hidden (`wardrobe.glyphsOff`): pressing one shows it again.
    pub glyphs_off: Vec<String>,
    /// Each armory piece's slot, by piece key (src/net/armoryLaw.js `armoryPieceOf(key).slot`).
    pub armory_slot: HashMap<String, String>,
    /// The piece worn in each slot, by slot (src/net/armoryLaw.js `armoryKitPieces(wardrobe.armory)`).
    pub armory_worn: HashMap<String, String>,
}

const STATION: &str = "the station's act (profPages.js); profBook asks its craft when it ends";
const DECOR: &str = "decorTool.js: the decorator's own step for the press";
const REST: &str = "the rest rules (restWindow.js's host)";
const SPEC_ACT: &str = "realmActs.js doAct: a realm act through the home, or the rules here offline";

/// The route for `screen`'s `verb`, or None when `screen` is not one of dfo-ui-systems's windows.
pub fn route(screen: &str, verb: &str, a: &Args, books: &SystemsBooks) -> Option<UiRoute> {
    use UiRoute::{Local, Window};
    let r = match (screen, verb) {
        // the shop's Folios (enhancedPass.js): flow.passBuy(season, grant), flow.passUnlock(season), wearPress
        ("folios", "buy") => account(ar::pass_buy(&s(a.at(0).unwrap_or_default()), &s(a.at(1).unwrap_or_default()))),
        ("folios", "unlock") => account(ar::pass_unlock(&s(a.at(0).unwrap_or_default()))),
        ("folios", "wear") => wear(a, books),
        ("folios", _) => UiRoute::Refused,
        ("professions", "None" | "Close" | "EditSearch" | "Toggle") => Window,
        ("professions", "SetGentle") => Local("the gentleActs setting (profPages.js)"),
        ("professions", "Choose") => Local("profBook.js choose: /v1/prof/spec under the book's own request id"),
        ("professions", "Withdraw") => Local("profBook.js withdraw: /v1/stores/withdraw, kept until answered"),
        ("professions", "Work" | "Craft" | "Quick" | "CraftTimes" | "ActPress" | "SetDown" | "MasterGo") => {
            Local(STATION)
        }

        ("collections", "None" | "Part" | "Close") => Window,
        ("collections", "Wear") => wear(a, books),
        ("collections", "Retry") => account(ar::read_account()),

        ("wardrobe", "None" | "Try" | "Close") => Window,
        ("wardrobe", "Wear" | "Clear") => Local("wardrobeDoor.js: the door's wear or clear"),

        ("reforge" | "lift", "None" | "Page" | "Pick" | "Close") => Window,
        ("reforge" | "lift", "Press") => Local("reforgeWindow.js's deps: the reforge, salvage or lift"),

        ("decor", "None" | "Mode" | "Select" | "Sort" | "Size") => Window,
        ("decor", "Start" | "Act" | "Bar" | "Slot" | "Close") => Local(DECOR),

        ("rest", "None") => Window,
        ("rest", "RestWhile" | "RestHealed" | "Start" | "LoiterInstead" | "Stop" | "StopChannel") => Local(REST),
        ("rest", "Close" | "Finished") => Local("restWindow.js onClose and onRestFinished"),

        ("bounty", "None" | "Pick" | "Close") => Window,
        ("bounty", "Take" | "Drop" | "Share") => Local("bountyHost.js: the bounty ledger in the save"),
        ("bounty", "TakeMark" | "DropMark") => Local("huntersMark.js: the named mark"),
        ("payday" | "revenants", "Close") => Window,

        ("questlines", "None" | "Select" | "Close") => Window,
        ("questlines", "Take") => Local("the questline layer's take (qlJournal.js)"),

        ("fate", "None" | "Pick") => Window,
        ("fate", "Choose" | "Leave" | "Close") => Local("the kneeling window's chooseOne (enhancedInventory.js)"),

        ("growth", "None" | "Section" | "AskPvp30" | "Close") => Window,
        ("growth", "OpenLevel" | "OpenFirmament" | "OpenCaptain" | "OpenMaster") => {
            Local("growthTab.js: the window the page opens")
        }
        ("growth", "Choose" | "Reset" | "Swap") => Local(SPEC_ACT),

        ("legacy", "None" | "Close") | ("succession", "None") => Window,
        ("legacy" | "succession", "Model") => Local("chargenSession.js: the founding model"),
        ("legacy" | "succession", "Choose" | "Act" | "End") | ("succession", "Close") => {
            Local("legacyDoor.js: the legacy rules")
        }

        (
            "professions" | "collections" | "wardrobe" | "reforge" | "lift" | "decor" | "rest" | "bounty" | "payday"
            | "questlines" | "revenants" | "fate" | "growth" | "legacy" | "succession",
            _,
        ) => UiRoute::Refused,
        _ => return None,
    };
    Some(r)
}

/// A built account request, or Refused where the JS would throw building it.
pub(super) fn account<E>(r: Result<super::Ask, E>) -> UiRoute {
    r.map_or(UiRoute::Refused, UiRoute::Account)
}

/// src/ui/collections/wardrobePart.js wearPress over src/ui/accountFlow.js: pressing what is worn takes it off (a glyph hidden is shown), the
/// armory's piece in its own slot.
fn wear(a: &Args, b: &SystemsBooks) -> UiRoute {
    let (Some(kind), Some(key)) = (a.named("kind"), a.named("key")) else { return UiRoute::Refused };
    let toggle = |worn: Option<&String>| if worn.map(String::as_str) == Some(key) { Value::Null } else { s(key) };
    account(match kind {
        "Title" => ar::equip_title(&toggle(b.title.as_ref())),
        "Aura" => ar::equip_aura(&toggle(b.aura.as_ref())),
        "Icon" => ar::equip_icon(&toggle(b.icon.as_ref())),
        "Glyph" => ar::equip_glyph(&s(key), &json!(b.glyphs_off.iter().any(|g| g == key))),
        "Armory" => {
            let Some(slot) = b.armory_slot.get(key) else { return UiRoute::Refused };
            ar::equip_armory(&s(slot), &toggle(b.armory_worn.get(slot)))
        }
        _ => return UiRoute::Refused,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_folios_spends_are_the_pass_calls() {
        let b = SystemsBooks::default();
        let args = |l: &[&str]| l.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        let buy = args(&["s1", "glyph:cog"]);
        let Some(UiRoute::Account(a)) = route("folios", "buy", &Args::new(&buy), &b) else { panic!("a buy") };
        assert_eq!((a.method, a.path.as_str()), ("POST", "/v1/pass/buy"));
        let un = args(&["s1"]);
        let Some(UiRoute::Account(a)) = route("folios", "unlock", &Args::new(&un), &b) else { panic!("an unlock") };
        assert_eq!(a.path, "/v1/pass/unlock");
        let wear = args(&["kind=Title", "key=tremorborn"]);
        assert!(matches!(route("folios", "wear", &Args::new(&wear), &b), Some(UiRoute::Account(_))));
    }
}
