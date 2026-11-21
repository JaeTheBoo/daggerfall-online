//! The enhanced screens' presses that reach the world: the pause menu's (`pause`), the pack's (`inventory`), the
//! character sheet's (`charsheet`), the spellbook's (`spellbook`), the talk, trade and merchant twins, the hotbar's
//! crossbar (`hotbar`) and the Spire's HUD (`spire`). The panel keeps its own tabs and picks (dfo-app `panels/enh.rs`),
//! so only what it hands on arrives here. Most are this client's own steps; the post window's look, open and throw
//! and the account card's sign-out are the account requests the JS makes.

use super::args::{nested, Args};
use super::systems::account;
use super::UiRoute;
use crate::account_routes as ar;
use serde_json::json;

/// One piece in the post window's list (src/net/serverPost.js `post`'s head): whether it carries an item, and whether that
/// item was claimed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PostHead {
    pub id: String,
    pub item: bool,
    pub claimed: bool,
}

/// What the enhanced screens' routes read.
#[derive(Debug, Default)]
pub struct EnhBooks {
    /// The post box's list as it was shown.
    pub post: Vec<PostHead>,
    /// The pieces already read this sitting (src/net/serverPost.js `opened`): opening one again asks nothing.
    pub post_opened: Vec<String>,
    /// A look at the box is out (src/net/serverPost.js `_looking`): Retry joins it.
    pub post_looking: bool,
    /// The account flow is busy (src/ui/accountFlow.js `busy`): a second sign-out asks nothing.
    pub account_busy: bool,
}

const PACK: &str = "enhancedInventory.js: the pack's own step on this client";
const SPELLS: &str = "enhancedSpellbook.js: the spellbook in the save";
const TALK: &str = "talk.js: the conversation's own step";
const DOOR: &str = "the door's own window opened";
const STORE: &str = "the player's own settings store";
const SPIRE_PING: &str = "egClient.js pingSay: sendEg ping (a witness) or lping at the place, past its cooldown";
const SPIRE_FORSAKE: &str =
    "egClient.js command forsake: a witness's second press inside the confirm sends sendEg forsake";
const SPIRE_HOME: &str = "egClient.js wayHome: at a Redoubt, a second press inside the confirm sends sendEg home";
const SPIRE_BRIDGE: &str = "egClient.js bridgeAsk: sendEg mast, when the Spirebridge is held and a gap is ahead";

/// The route for `screen`'s `verb`, or None when `screen` is not one of the enhanced screens.
pub fn route(screen: &str, verb: &str, a: &Args, b: &EnhBooks) -> Option<UiRoute> {
    use UiRoute::{Local, Window};
    let r = match (screen, verb) {
        ("hotbar", "Crossbar") => match a.usize("", 0) {
            Some(_) => Local("hotbar.js: the crossbar slot's use, on this client"),
            None => UiRoute::Refused,
        },

        ("spire", "ToggleDecrees") => Window,
        ("spire", "Touch") => match a.at(0) {
            Some("prev" | "next") => Window,
            Some("ping") => Local(SPIRE_PING),
            Some("forsake") => Local(SPIRE_FORSAKE),
            Some("home") => Local(SPIRE_HOME),
            Some("bridge") => Local(SPIRE_BRIDGE),
            _ => UiRoute::Refused,
        },

        ("pause", "JournalPage" | "ConfirmNo" | "Inside") => Window,
        ("pause", "GetApp") => Local("enhancedMenu.js: the app's page, opened in a new tab"),
        ("pause", "CardAct") => Local("enhancedMenu.js: the pause card's act, by its id"),
        ("pause", "ConfirmYes") => Local("enhancedMenu.js: the act the confirm stood for"),
        ("pause", "JournalAct") => Local("the quest journal's act on this client"),
        ("pause", "OpenAccount" | "OpenTimers" | "OpenShop") => Local(DOOR),
        ("pause", "StickToggle" | "PadBindings" | "PadReset" | "Controls") => Local(STORE),
        ("pause", "Account") => account_card(a, b),
        ("pause", "Post") => post(a, b),
        ("pause", "Season") => match a.at(0).map(nested).as_ref().map(|(v, _)| *v) {
            Some("Close" | "Open") => Window,
            Some("Door") => Local(DOOR),
            _ => UiRoute::Refused,
        },

        ("inventory", "BatchToggle" | "PileTab" | "GoldButton" | "No") => Window,
        (
            "inventory",
            "Sort" | "SortStore" | "Codex" | "Worn" | "Act" | "Cape" | "Wagon" | "Bag" | "TakeAll" | "StashAll"
            | "FromVault" | "GoldGo" | "GoldAll" | "Sweep" | "SalvageClear" | "SalvageGo" | "SalvageCancel" | "Yes",
        ) => Local(PACK),

        ("charsheet", "Door") => Local(DOOR),

        ("spellbook", "No") => Window,
        (
            "spellbook",
            "Quickslot" | "Hotbar" | "SecondSet" | "Rename" | "RenameSave" | "Icon" | "NoIcon" | "IconPick" | "Delete"
            | "Yes",
        ) => Local(SPELLS),

        ("talk", "Press" | "LogbookAll" | "SelectConversation" | "Input") => Local(TALK),

        ("trade", "View") => Window,
        ("trade", "SellJunk") => Local("the trade window's sale of the junk, on this client"),
        ("merchant", "Inside") => Window,
        _ => return None,
    };
    Some(r)
}

/// src/ui/enhanced/enhancedAccount.js over src/ui/accountFlow.js: a sign-out tells the service (`logout(all)`) whatever it answers; the
/// form's own steps stay on the card.
fn account_card(a: &Args, b: &EnhBooks) -> UiRoute {
    let Some((verb, fields)) = a.at(0).map(nested) else { return UiRoute::Refused };
    let f = Args::new(&fields);
    match verb {
        "Go" | "Focus" | "Agree" | "Copy" | "NameAs" | "Close" => UiRoute::Window,
        "Submit" | "Save" | "Acknowledge" => UiRoute::Local("accountFlow.js: the account form's own request"),
        "Discord" | "OpenDiscord" => UiRoute::Local("accountFlow.js: the Discord link"),
        "SignOut" if b.account_busy => UiRoute::Window,
        "SignOut" => match f.bool("everywhere", 0) {
            Some(all) => account(ar::logout(&json!(all))),
            None => UiRoute::Refused,
        },
        _ => UiRoute::Refused,
    }
}

/// src/ui/enhanced/enhancedPost.js over src/net/serverPost.js: open reads a piece once a sitting, throw never takes a gift still waiting,
/// Retry looks at the box again; a claim is the realm record's act.
fn post(a: &Args, b: &EnhBooks) -> UiRoute {
    let Some((verb, fields)) = a.at(0).map(nested) else { return UiRoute::Refused };
    let id = fields.first().map(String::as_str);
    let head = |id: &str| b.post.iter().find(|p| p.id == id);
    match (verb, id) {
        // the envelope looks at the box (serverPost.js look), unless a look is out
        ("OpenWindow", _) if b.post_looking => UiRoute::Window,
        ("OpenWindow", _) => account(ar::post_box_call()),
        ("Close" | "Back" | "ReportDoor" | "InboxDoor", _) => UiRoute::Window,
        ("Open", Some(id)) if b.post_opened.iter().any(|o| o == id) => UiRoute::Window,
        ("Open", Some(id)) => account(ar::post_read_call(&json!(id))),
        ("Throw", Some(id)) if head(id).is_some_and(|p| p.item && !p.claimed) => UiRoute::Window,
        ("Throw", Some(id)) => account(ar::post_delete_call(&json!(id))),
        ("Claim", Some(_)) | ("ClaimAll", _) => {
            UiRoute::Local("serverPost.js claim: postClaimCall under the realm record's act, one piece at a time")
        }
        ("Retry", _) if b.post_looking => UiRoute::Window,
        ("Retry", _) => account(ar::post_box_call()),
        ("Report", _) => UiRoute::Local("enhancedReport.js: the report desk's own step"),
        _ => UiRoute::Refused,
    }
}
