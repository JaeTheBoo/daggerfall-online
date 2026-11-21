//! The dfo-ui-social windows' presses on the wire (see [`super`]): the chat, the friends and party panel, the Notice
//! Board with its Market and Seat tabs, the Broker, the companions, the stable, the family, the account card, the
//! saves, the credits and character creation.
//!
//! Each route is the request the JS sends for the same button, built by the generated account builders or shaped for
//! the relay session's own sends. A press whose JS reads a value the press does not carry and the books cannot give
//! (a draft's words, a typed amount, a realm record's act) is [`UiRoute::Unported`], naming it. A press whose books
//! are missing (no character, a row past the list) is [`UiRoute::Refused`]: the JS asks nothing then either.

use super::args::Args;
use super::rids::RidKeep;
use super::UiRoute;
use crate::account::jsops::Thrown;
use crate::account_routes as ar;
use crate::js::{num, stringify};
use dfo_wire::relay::law::core::{mask_text_str, visible_text_str};
use serde_json::{json, Map, Value};
use std::collections::HashMap;

/// What the dfo-ui-social routes read beyond the press: the rows each window showed when it was pressed, and who
/// is playing. The net thread fills them from the same answers the windows draw.
#[derive(Debug, Default)]
pub struct SocialBooks {
    /// The character playing (`characterIdOf(playerEntity)`): every account route that names one.
    pub character: Option<String>,
    /// The realm session's id (`realmSession.id`): a chapter card's acts go under it as their character.
    pub realm: Option<String>,
    /// The region the board stands in, any of Tamriel's 0..70: the Work tab's writs, the market, a chapter's acts.
    pub region: Option<i64>,
    /// The request ids the books mint and keep (a buy, a cancel, a delivery, a Tribute, a pin, a Broker sale). The
    /// net thread hands each answer back ([`RidKeep::answered`]) so the id is spent as the JS's book spends it.
    pub rids: RidKeep,
    /// What a window holds typed when its button is pressed (the press does not carry it): the note's `subject`,
    /// `body`, `days` and `button`; the developer notice's `notice_subject`, `notice_body`, `notice_days`; the
    /// guild note's `guild_subject`, `guild_body`, `guild_days`; the bid typed on an auction (`bid:<id>`); the
    /// Sellsword's `hire_handle` and `hire_fee`; the politics `tag`; the `tithe`; the `edict` and its `set_aside`; the
    /// battle window's `day` and `hour`; a gift's `gift_material` and `gift_units`. The app copies them in.
    pub draft: Map<String, Value>,
    /// The Tithe's cap the seat's law gives the holder (`seatTitheCap`): the window holds the Tithe under it.
    pub seat_tithe_cap: Option<i64>,
    /// The Tribute room the guild has left this week (`mine.tributeRoom`); None reads as none left.
    pub seat_tribute_room: Option<i64>,
    /// The net thread's wall clock at the press, ms (`Date.now()`): a market id's age (`MARKET_ID_MS`).
    pub now_ms: f64,
    /// Whether the player is in a party (`social.party`) and wears a guild (`myGuildTag()`): the Party and Guild
    /// tabs' lines go out only then.
    pub in_party: bool,
    pub in_guild: bool,
    /// The chat roster's row acts each peer was offered refused (`social.actionsFor(peer)`): the reason Add friend
    /// and Invite to party carry (`whyNotFriend`, `whyNotInvite`), None where the act is open.
    pub peer_why: HashMap<String, [Option<String>; 2]>,

    /// The board's town (`noticeBook` `map`): the Notices tab's read.
    pub board_map: Option<i64>,
    /// The Notice Board tab Retry reads again: `"work"` (the writs) or `"guilds"` (the guild board).
    pub notice_tab: String,
    /// A note's or a notice's id on the board, by its card key (a town note, a guild note, a developer's notice).
    pub notes: HashMap<String, String>,
    /// The Work tab's writs' ids, in the rows' order.
    pub writs: Vec<String>,
    /// The chapter cards on the Work tab, in order.
    pub chapters: Vec<ChapterCard>,

    /// The market's hubs (`marketHubs()`), as the JS hands them.
    pub market_hubs: Value,
    /// The board's town pixel (`[town.px, town.py]`, a world map pixel anywhere in Tamriel); None off a town's board.
    pub market_board: Option<[i64; 2]>,
    /// The family keys the view's filter offers, in the window's order (the press's `family` indexes them).
    pub market_families: Vec<String>,
    /// The crafted pieces' provenance ids the save holds (`heldIds`): My listings reads them.
    pub market_held: Vec<String>,
    /// The rows the view shows, in order (a listing's or an auction's).
    pub market_rows: Vec<MarketRow>,
    /// Each section's lines, in order, by what the line's button does.
    pub market_lines: Vec<Vec<MarketLine>>,
    /// The body of the last market read routed (Retry asks it again).
    pub market_last: Option<Value>,

    /// The seat the Seat tab shows (`seat.key`).
    pub seat_key: Option<i64>,
    /// That seat's region.
    pub seat_region: Option<i64>,
    /// Whether the Chapters are this account's (`rollTracker.held`): the Hall of Records reads the region's too.
    pub chapters_held: bool,
    /// The battle panel's lines, in order.
    pub seat_battle: Vec<SeatLine>,
    /// The Your guild lines (the politics), in order.
    pub seat_mine: Vec<SeatLine>,
    /// The holder's orders, the Works and the gifts, in order.
    pub seat_orders: Vec<SeatLine>,

    /// The Broker's insignia rows, in order.
    pub insignia: Vec<InsigniaRow>,
    /// The Broker's Panoply rows' piece ids, in order.
    pub panoply: Vec<String>,
}

/// A chapter card on the Work tab: its faction and its act buttons in the window's order.
#[derive(Debug, Clone, PartialEq)]
pub struct ChapterCard {
    pub faction: Value,
    pub acts: Vec<ChapterAct>,
}

/// A chapter card's button.
#[derive(Debug, Clone, PartialEq)]
pub enum ChapterAct {
    /// The Master names this Focus.
    Focus(Value),
    /// A member backs this side.
    Back(Value),
    /// A patronage bid: one rung of the client's ladder (`chapterPatronBidsOf`), its silver.
    Patron(i64),
}

/// A market row.
#[derive(Debug, Clone, PartialEq)]
pub struct MarketRow {
    /// The listing's or the auction's id.
    pub id: String,
    /// Sold for gold (a realm character's buy).
    pub gold: bool,
    /// An auction's next bid, as the service gave it (`a.next`); None on a listing.
    pub next: Option<i64>,
    /// The unit price the row showed, its region (0..70) and its road from the board's hub in map pixels (None: no
    /// road): the buy's `max` is what the buyer agreed to, the price and the courier the board showed.
    pub price: i64,
    pub region: i64,
    pub road: Option<f64>,
    /// The player's own listing (`row.mine`): its Buy is off.
    pub mine: bool,
}

/// An order the Orders view showed: its id, price a unit, units asked and left, region and road, and how many of its
/// material the player holds (`held`: the Stores and what is carried).
#[derive(Debug, Clone, PartialEq)]
pub struct OrderRow {
    pub id: String,
    pub price: i64,
    pub units: i64,
    pub left: i64,
    pub region: i64,
    pub road: Option<f64>,
    pub have: i64,
}

/// A market section line's button.
#[derive(Debug, Clone, PartialEq)]
pub enum MarketLine {
    /// Cancel this listing or auction.
    Cancel(String),
    /// Withdraw this order.
    Withdraw(String),
    /// Fill an order.
    Fill(OrderRow),
    /// Collect the gold the sales hold.
    CollectGold,
}

/// A Seat tab line's button.
#[derive(Debug, Clone, PartialEq)]
pub enum SeatLine {
    Sign,
    Unsign,
    Hire,
    WithdrawHire {
        handle: String,
    },
    /// Enter or watch the battle, or a Royal Tourney's ring.
    Enter,
    /// A politics row's act (`fealty-accept`, `pact-break` ...) on the row's guild tag.
    Politics {
        act: String,
        tag: String,
    },
    /// Swear fealty (`Some("vassal")`), take a vassal (`Some("liege")`) or offer a Pact (None), to the typed `tag`.
    Offer(Option<String>),
    Tithe,
    Edict,
    EdictBack,
    Window,
    Works {
        work: String,
        port: bool,
    },
    Gift,
}

/// A Broker insignia row.
#[derive(Debug, Clone, PartialEq)]
pub struct InsigniaRow {
    pub id: String,
    pub key: String,
    /// `title`, `armory` or `aura`.
    pub kind: String,
    /// An armory piece's slot.
    pub slot: Option<String>,
    pub worn: bool,
}

const SCREENS: [&str; 13] = [
    "chat",
    "social",
    "companions",
    "notice",
    "market",
    "seat",
    "broker",
    "stable",
    "family",
    "account",
    "save",
    "credits",
    "chargen",
];

/// The route for `screen`'s `verb`, or None when `screen` is not one of dfo-ui-social's windows.
pub fn route(screen: &str, verb: &str, a: &Args, books: &mut SocialBooks) -> Option<UiRoute> {
    if !SCREENS.contains(&screen) {
        return None;
    }
    let b = books;
    Some(match screen {
        _ if verb == "Close" => UiRoute::Window,
        "chat" => chat(verb, a, b),
        "social" => social(verb, a, b),
        "companions" => companions(verb),
        "notice" => notice(verb, a, b),
        "market" => market(verb, a, b),
        "seat" => seat(verb, a, b),
        "broker" => broker(verb, a, b),
        "stable" => stable(verb),
        "family" => family(verb),
        "account" => account(verb, a),
        "save" => save(verb),
        "credits" if verb == "OpenLink" => UiRoute::Local("a link opened outside the game"),
        "chargen" => UiRoute::Local("the character creation flow (ui/chargen.js)"),
        _ => UiRoute::Refused,
    })
}

/// An account builder's ask; one the JS throws building is no request.
fn acct(r: Result<ar::Ask, Thrown>) -> UiRoute {
    r.map_or(UiRoute::Refused, UiRoute::Account)
}

fn social_act(act: Value) -> UiRoute {
    UiRoute::RelaySend { send: "send_social", arg: act }
}

fn st(v: &str) -> Value {
    Value::String(v.to_string())
}

fn opt_s(v: &Option<String>) -> Option<Value> {
    v.as_deref().map(st)
}

use dfo_js::is_space as js_space;

/// A string field as the window printed it, Debug's escapes (`\n`, `\t`, `\\`, `\u{..}`) undone.
fn text(a: &Args, name: &str, i: usize) -> Option<String> {
    let raw = a.field(name, i)?;
    let mut out = String::with_capacity(raw.len());
    let mut it = raw.chars().peekable();
    while let Some(c) = it.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match it.next() {
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            Some('t') => out.push('\t'),
            Some('0') => out.push('\0'),
            Some('u') if it.peek() == Some(&'{') => {
                it.next();
                let hex: String = it.by_ref().take_while(|c| *c != '}').collect();
                out.extend(u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32));
            }
            Some(o) => out.push(o),
            None => out.push('\\'),
        }
    }
    Some(out)
}

// ── CHAT ──

/// `src/net/chatCommands.js` SHORTCODES.
const SHORTCODES: &[(&str, &str)] = &[
    ("100", "\u{1f4af}"),
    ("smile", "\u{1f604}"),
    ("grin", "\u{1f601}"),
    ("joy", "\u{1f602}"),
    ("wink", "\u{1f609}"),
    ("blush", "\u{1f60a}"),
    ("heart_eyes", "\u{1f60d}"),
    ("sweat_smile", "\u{1f605}"),
    ("thinking", "\u{1f914}"),
    ("cry", "\u{1f622}"),
    ("sob", "\u{1f62d}"),
    ("angry", "\u{1f620}"),
    ("rage", "\u{1f621}"),
    ("sleep", "\u{1f634}"),
    ("scream", "\u{1f631}"),
    ("eyes", "\u{1f440}"),
    ("skull", "\u{1f480}"),
    ("ghost", "\u{1f47b}"),
    ("heart", "\u{2764}\u{fe0f}"),
    ("thumbsup", "\u{1f44d}"),
    ("+1", "\u{1f44d}"),
    ("thumbsdown", "\u{1f44e}"),
    ("-1", "\u{1f44e}"),
    ("clap", "\u{1f44f}"),
    ("wave", "\u{1f44b}"),
    ("pray", "\u{1f64f}"),
    ("muscle", "\u{1f4aa}"),
    ("ok", "\u{1f44c}"),
    ("shrug", "\u{1f937}"),
    ("fire", "\u{1f525}"),
    ("sparkles", "\u{2728}"),
    ("star", "\u{2b50}"),
    ("sun", "\u{2600}\u{fe0f}"),
    ("moon", "\u{1f319}"),
    ("tada", "\u{1f389}"),
    ("crown", "\u{1f451}"),
    ("sword", "\u{1f5e1}\u{fe0f}"),
    ("crossed_swords", "\u{2694}\u{fe0f}"),
    ("shield", "\u{1f6e1}\u{fe0f}"),
    ("bow_and_arrow", "\u{1f3f9}"),
    ("moneybag", "\u{1f4b0}"),
    ("coin", "\u{1fa99}"),
    ("gem", "\u{1f48e}"),
    ("scroll", "\u{1f4dc}"),
    ("potion", "\u{1f9ea}"),
    ("key", "\u{1f511}"),
    ("dragon", "\u{1f409}"),
    ("wolf", "\u{1f43a}"),
    ("horse", "\u{1f40e}"),
    ("spider", "\u{1f577}\u{fe0f}"),
    ("rat", "\u{1f400}"),
    ("zombie", "\u{1f9df}"),
    ("vampire", "\u{1f9db}"),
    ("mage", "\u{1f9d9}"),
    ("elf", "\u{1f9dd}"),
    ("beer", "\u{1f37a}"),
    ("wine", "\u{1f377}"),
    ("bread", "\u{1f35e}"),
    ("castle", "\u{1f3f0}"),
    ("boat", "\u{26f5}"),
    ("map", "\u{1f5fa}\u{fe0f}"),
    ("compass", "\u{1f9ed}"),
];

/// `expandShortcodes`: each `:code:` (1 to 20 of `[a-z0-9_+-]`, any case) the table knows, as its emoji.
fn expand_shortcodes(t: &str) -> String {
    let code_ok = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '+' | '-');
    let mut out = String::new();
    let mut rest = t;
    while let Some(i) = rest.find(':') {
        out.push_str(&rest[..i]);
        let after = &rest[i + 1..];
        let n = after.chars().take_while(|c| code_ok(*c)).count();
        if (1..=20).contains(&n) && after[n..].starts_with(':') {
            let full = &after[..n + 1];
            match SHORTCODES.iter().find(|(k, _)| k.eq_ignore_ascii_case(&after[..n])) {
                Some((_, e)) => out.push_str(e),
                // an unknown code is kept as typed, and the search goes on past it
                None => out.push_str(&format!(":{full}")),
            }
            rest = &after[n + 1..];
            continue;
        }
        out.push(':');
        rest = after;
    }
    out.push_str(rest);
    out
}

/// src/ui/socialPanel.js `NO_PARTY_TEXT`, src/net/chat.js `NO_GUILD_TEXT`: chatSend's own refusals, said on the tab.
pub const NO_PARTY_TEXT: &str = "You are not in a party.";
pub const NO_GUILD_TEXT: &str = "You are not in a guild.";

/// src/net/social.js `actionsFor`'s reasons a roster act is refused.
const ROW_WHY: [&str; 5] = ["that is you", "already friends", "request sent", "in your party", "the party is full"];

/// A line typed on `tab` (`src/scenes/world.js` onSend, then chatSend): a plain line or a `/me` down the tab's own door.
fn chat_send(tab: &str, typed: &str, b: &SocialBooks) -> UiRoute {
    if tab == "staff" {
        return UiRoute::Unported("the Staff tab's line (staffHost.send, the service's staff chat)");
    }
    let t = expand_shortcodes(typed);
    let trimmed = t.trim_matches(js_space);
    let (said, me) = if !trimmed.starts_with('/') {
        (t.clone(), false)
    } else if trimmed.starts_with("//") {
        (trimmed[1..].to_string(), false)
    } else {
        let word: String = trimmed[1..].chars().take_while(|c| !js_space(*c)).collect();
        let rest = trimmed[1 + word.len()..].trim_matches(js_space);
        if word.eq_ignore_ascii_case("me") && !rest.is_empty() {
            (rest.to_string(), true)
        } else {
            return UiRoute::Local("a chat command (world.js onSend, chatCommands.js parseChatLine)");
        }
    };
    let ch = match tab {
        "local" => None,
        "party" if !b.in_party => return UiRoute::Local(NO_PARTY_TEXT),
        "guild" if !b.in_guild => return UiRoute::Local(NO_GUILD_TEXT),
        "party" | "guild" => Some(tab.to_string()),
        _ => return UiRoute::Unported("a channel tab's line, down that tab's own link (chatLinks)"),
    };
    UiRoute::Chat { text: said, ch, me }
}

fn chat(verb: &str, a: &Args, b: &SocialBooks) -> UiRoute {
    match verb {
        "Open" | "Tab" => UiRoute::Window,
        "Send" => match (text(a, "tab", 0), text(a, "text", 1)) {
            (Some(tab), Some(t)) => chat_send(&tab, &t, b),
            _ => UiRoute::Refused,
        },
        "Hide" | "Show" => UiRoute::Local("the chatHidden preference (uiPrefs)"),
        "Social" => UiRoute::Local("the friends panel (socialPanel.toggle)"),
        "PlayHere" => {
            UiRoute::Unported("the seat taken here (world.js takeSeat: online.resume, each chat link's resume)")
        }
        "Channel" => UiRoute::Unported("a channel joined or left (world.js optSet: a chat link's join or leave)"),
        // `rowActions`: socialRowActions' two, then a staff member's
        "RowAction" => match (text(a, "peer", 0), a.usize("index", 1)) {
            // src/scenes/world.js socialRowActions: an act actionsFor refuses is off, its reason said
            (Some(peer), Some(i @ (0 | 1))) if b.peer_why.get(&peer).is_some_and(|w| w[i].is_some()) => {
                let why = b.peer_why[&peer][i].as_deref().unwrap_or_default();
                UiRoute::Local(
                    ROW_WHY.iter().find(|w| **w == why).copied().unwrap_or("a roster act refused (actionsFor)"),
                )
            }
            (Some(peer), Some(0)) => social_act(json!({"k": "friend.request", "peer": peer})),
            (Some(peer), Some(1)) => social_act(json!({"k": "party.invite", "peer": peer})),
            (Some(_), Some(_)) => UiRoute::Unported("a staff member's roster act (chatSafetyHost.js rosterActions)"),
            _ => UiRoute::Refused,
        },
        _ => UiRoute::Refused,
    }
}

// ── SOCIAL ──

/// `src/net/identityToken.js` ID_RE: 4 to 40 of `[A-Za-z0-9_-]`.
fn id_ok(s: &str) -> bool {
    (4..=40).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// `src/net/wire.js` wordsLine.
fn words_line(line: &str) -> String {
    let seen = visible_text_str(&line.replace('\t', " "));
    mask_text_str(&seen.split(js_space).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" "))
}

/// `src/net/letterLaw.js` LINE_BREAK's lines.
fn letter_lines(t: &str) -> Vec<&str> {
    t.split("\r\n").flat_map(|l| l.split(['\r', '\n', '\u{2028}', '\u{2029}'])).collect()
}

/// `src/net/letterLaw.js` letterWords: the subject and body as the service keeps them, or None where the JS refuses them.
fn letter_words(subject: &str, body: &str) -> Option<(String, String)> {
    let s = words_line(&letter_lines(subject).join(" "));
    let mut lines: Vec<String> = Vec::new();
    for l in letter_lines(body).into_iter().map(words_line) {
        if l.is_empty() && lines.last().is_none_or(String::is_empty) {
            continue;
        }
        lines.push(l);
    }
    while lines.last().is_some_and(String::is_empty) {
        lines.pop();
    }
    let b = lines.join("\n");
    let ok = !s.is_empty()
        && s.encode_utf16().count() <= 60
        && !b.is_empty()
        && b.encode_utf16().count() <= 800
        && lines.len() <= 40;
    ok.then_some((s, b))
}

/// `MailBox.send`: to a friend's account where `account` is an id, else to a handle. The page refuses it (no
/// request) where the handle or the words do not pass.
fn send_letter(to: &str, account: Option<&str>, subject: &str, body: &str) -> UiRoute {
    let to_account = account.filter(|a| id_ok(a));
    let handle = to.trim_matches(js_space);
    if to_account.is_none() && !dfo_wire::account::handle_shape_ok(handle) {
        return UiRoute::Window;
    }
    let Some((s, b)) = letter_words(subject, body) else {
        return UiRoute::Window;
    };
    acct(ar::send_call(&json!({"to": handle, "toAccount": to_account, "subject": s, "body": b})))
}

fn social(verb: &str, a: &Args, b: &SocialBooks) -> UiRoute {
    let id = || text(a, "", 0);
    let on_acct = |k: &str| id().map_or(UiRoute::Refused, |v| social_act(json!({"k": k, "acct": v})));
    let on_party = |k: &str| id().map_or(UiRoute::Refused, |v| social_act(json!({"k": k, "party": v})));
    match verb {
        "LookAtLetters" => acct(ar::inbox_call()),
        "OpenGuild" => match &b.character {
            Some(c) => UiRoute::Many(vec![
                acct(ar::account_guilds_mine(&st(c))),
                acct(ar::account_guilds_invites()),
                UiRoute::Local("the Marks book's refresh (guildBook _refresh)"),
            ]),
            None => UiRoute::Refused,
        },
        "FriendAccept" => on_acct("friend.accept"),
        "FriendDecline" => on_acct("friend.decline"),
        "FriendCancel" => on_acct("friend.cancel"),
        "FriendRemove" => on_acct("friend.remove"),
        "Invite" => on_acct("party.invite"),
        "PartyAccept" => on_party("party.accept"),
        "PartyDecline" => on_party("party.decline"),
        "PartyLead" => on_acct("party.lead"),
        "PartyKick" => on_acct("party.kick"),
        "PartyLeave" => social_act(json!({"k": "party.leave"})),
        // the vote and the call-off ride the party pose partyTravel builds; the rest are its own steps
        "Journey" => match a.at(0) {
            Some("CallOff" | "Ready" | "StayBehind" | "TravelToLeader") => {
                UiRoute::Local("the party's journey (partyTravel: its pose, or the leader's fast travel)")
            }
            Some("OpenMap") => UiRoute::Local("the travel map (world.js toggleTravelMap)"),
            _ => UiRoute::Refused,
        },
        "OpenLetter" => id().map_or(UiRoute::Refused, |v| acct(ar::read_call(&st(&v)))),
        "DeleteLetter" => id().map_or(UiRoute::Refused, |v| acct(ar::delete_call(&st(&v)))),
        "KeepLetter" => UiRoute::Local("the letter kept as a journal note (keepLetterInJournal)"),
        "SendLetter" => match (text(a, "to", 0), a.opt("account", 1), text(a, "subject", 2), text(a, "body", 3)) {
            (Some(to), Some(account), Some(subject), Some(body)) => send_letter(&to, account, &subject, &body),
            _ => UiRoute::Refused,
        },
        _ => UiRoute::Refused,
    }
}

// ── COMPANIONS, STABLE, FAMILY, SAVES ──

fn companions(verb: &str) -> UiRoute {
    match verb {
        "SendAway" | "Call" | "Release" | "TakeBack" | "Give" => {
            UiRoute::Local("the sworn companion's own step (revenantCompanions.js)")
        }
        "Recall" | "Errand" => UiRoute::Local("the errand book's frame to the realm home (errandServed.js)"),
        "Stars" => UiRoute::Local("the companion's sky window (revenantStarsOver)"),
        _ => UiRoute::Refused,
    }
}

fn stable(verb: &str) -> UiRoute {
    match verb {
        "Rename" | "KeepName" => UiRoute::Window,
        "Summon" | "SendAway" | "SaveName" => UiRoute::Local("the horse and cart runtime (horseCart.js)"),
        "HorseCare" | "WagonCare" => UiRoute::Local("the upkeep runtime (upkeepRuntime.js act)"),
        _ => UiRoute::Refused,
    }
}

fn family(verb: &str) -> UiRoute {
    match verb {
        "PlayAs" | "PassMantle" | "MoveSeat" | "MakeHome" => UiRoute::Local("the legacy host (legacyHost.js)"),
        _ => UiRoute::Refused,
    }
}

fn save(verb: &str) -> UiRoute {
    match verb {
        "Save" | "Load" | "Delete" | "Rename" | "SwitchClassic" => {
            UiRoute::Local("the save slots (worldQuickSave, saveSlots.js)")
        }
        _ => UiRoute::Refused,
    }
}

// ── ACCOUNT ──

fn account(verb: &str, a: &Args) -> UiRoute {
    match verb {
        "Go" => UiRoute::Window,
        "Submit" => UiRoute::Local("the account flow's submit: the app hands it the form's handle and secrets itself"),
        "DiscordSignIn" => UiRoute::Local("the account flow's Discord sign-in (it mints the PKCE challenge)"),
        "OpenLink" => UiRoute::Local("a link opened outside the game"),
        "SignOut" => match a.bool("everywhere", 0) {
            Some(all) => UiRoute::Many(vec![
                acct(ar::logout(&Value::Bool(all))),
                UiRoute::Local("the kept session forgotten (forgetSession)"),
            ]),
            None => UiRoute::Refused,
        },
        "Acknowledge" => acct(ar::read_account()),
        "CopyCodes" | "SaveCodes" => UiRoute::Local("the recovery codes to the clipboard or a file"),
        _ => UiRoute::Refused,
    }
}

// ── NOTICE BOARD ──

/// A draft's string field.
fn draft_s(b: &SocialBooks, k: &str) -> Option<String> {
    b.draft.get(k).and_then(Value::as_str).map(str::to_string)
}

/// A draft's whole number.
fn draft_i(b: &SocialBooks, k: &str) -> Option<i64> {
    b.draft.get(k).and_then(Value::as_f64).filter(|n| n.is_finite()).map(|n| n.floor() as i64)
}

/// The note the window holds as the JS builds it: `subject`, `body` and `days` under `pre`, in that order.
fn draft_note(b: &SocialBooks, pre: &str) -> Option<Map<String, Value>> {
    let mut m = Map::new();
    m.insert("subject".into(), st(&draft_s(b, &format!("{pre}subject"))?));
    m.insert("body".into(), st(&draft_s(b, &format!("{pre}body"))?));
    m.insert("days".into(), b.draft.get(&format!("{pre}days")).filter(|v| v.is_number())?.clone());
    Some(m)
}

/// `once(key, words, send)`: the act's id, kept for the same words; None when no id can be drawn.
fn once(b: &mut SocialBooks, kind: char, key: &str, words: &Value) -> Option<Value> {
    b.rids.once(kind, key, &stringify(words)).map(|id| st(&id))
}

fn notice(verb: &str, a: &Args, b: &mut SocialBooks) -> UiRoute {
    let ch = opt_s(&b.character);
    let note = text(a, "", 0).and_then(|k| b.notes.get(&k)).map(|id| st(id));
    let on_note = |f: fn(&Value) -> Result<ar::Ask, Thrown>| note.clone().map_or(UiRoute::Refused, |id| acct(f(&id)));
    let writs = match (&ch, b.region) {
        (Some(c), Some(r)) => acct(ar::account_prof_writs(c, &json!(r))),
        _ => UiRoute::Refused,
    };
    let guild_read = ch.as_ref().map_or(UiRoute::Refused, |c| acct(ar::account_board_guild_read(c)));
    match verb {
        "View" | "Edit" => UiRoute::Window,
        "Tab" => match a.at(0) {
            Some("Notices") => b.board_map.map_or(UiRoute::Refused, |m| acct(ar::account_board_read(&json!(m)))),
            Some("Work") => writs,
            Some("Guilds") => guild_read,
            Some("Market" | "Vendors" | "Seat") => UiRoute::Local("that tab's own window (its open read)"),
            _ => UiRoute::Refused,
        },
        "Retry" => match b.notice_tab.as_str() {
            "work" => writs,
            "guilds" => guild_read,
            _ => UiRoute::Refused,
        },
        // src/ui/noticeWindow.js's Pin it: `book.pin(map, { subject, body, days, button, character })`
        "Pin" => {
            let (Some(map), Some(mut n)) = (b.board_map, draft_note(b, "")) else {
                return UiRoute::Refused;
            };
            let button = draft_s(b, "button").filter(|s| !s.is_empty()).map_or(Value::Null, |s| st(&s));
            n.insert("button".into(), button);
            n.insert("character".into(), ch.unwrap_or(Value::Null));
            let Some(rid) = once(b, 'n', &format!("pin:{map}"), &Value::Object(n.clone())) else {
                return UiRoute::Refused;
            };
            let mut opts = Map::new();
            opts.insert("map".into(), json!(map));
            opts.extend(n);
            acct(ar::account_board_pin(&Value::Object(opts), &rid))
        }
        "PinGuild" => {
            let (Some(c), Some(n)) = (ch, draft_note(b, "guild_")) else {
                return UiRoute::Refused;
            };
            let c = c.as_str().unwrap_or_default().to_string();
            let Some(rid) = once(b, 'n', &format!("gpin:{c}"), &Value::Object(n.clone())) else {
                return UiRoute::Refused;
            };
            let mut opts = Map::new();
            opts.insert("character".into(), st(&c));
            opts.extend(n);
            acct(ar::account_board_guild_pin(&Value::Object(opts), &rid))
        }
        "PostNotice" => match draft_note(b, "notice_").map(Value::Object) {
            Some(n) => match once(b, 'n', "notice", &n) {
                Some(rid) => acct(ar::account_board_notice(&n, &rid)),
                None => UiRoute::Refused,
            },
            None => UiRoute::Refused,
        },
        "Answer" => UiRoute::Local("the note's answer (world.js answerNote: a duel's ask, a letter, a commission)"),
        "TakeLine" => UiRoute::Local("the questline begun (questlineOffers take)"),
        "TakeDown" => on_note(ar::account_board_take_down),
        "Report" => on_note(ar::account_board_report),
        "Restore" => on_note(ar::account_board_mod_restore),
        "Remove" => on_note(ar::account_board_mod_remove),
        "RemoveNotice" => on_note(ar::account_board_notice_remove),
        "TakeDownGuild" => match (&ch, &note) {
            (Some(c), Some(id)) => acct(ar::account_board_guild_take_down(c, id)),
            _ => UiRoute::Refused,
        },
        // profBook deliver: the id is the writ's own (`deliver|<owner>|<writ>`) until an answer comes
        "TakeWrit" => match (ch, a.usize("", 0).and_then(|i| b.writs.get(i)).cloned()) {
            (Some(c), Some(w)) => {
                let key = format!("deliver|{}|{w}", c.as_str().unwrap_or_default());
                let Some(rid) = b.rids.once('p', &key, "").map(|id| st(&id)) else {
                    return UiRoute::Refused;
                };
                UiRoute::Many(vec![
                    UiRoute::Local("the writ's units the Stores lack put in first (profBook ensureInStores)"),
                    acct(ar::account_prof_deliver(&c, &st(&w), &rid)),
                ])
            }
            _ => UiRoute::Refused,
        },
        "ChapterAct" => {
            let card = a.usize("chapter", 0).and_then(|i| b.chapters.get(i));
            let act = card.zip(a.usize("act", 1)).and_then(|(c, i)| c.acts.get(i));
            let (Some(card), Some(act), Some(realm), Some(region)) = (card, act, opt_s(&b.realm), b.region) else {
                return UiRoute::Refused;
            };
            let region = json!(region);
            match act {
                ChapterAct::Focus(f) => acct(ar::account_roll_focus(&realm, &card.faction, &region, f)),
                ChapterAct::Back(s) => acct(ar::account_roll_back(&realm, &card.faction, &region, s)),
                ChapterAct::Patron(marks) => {
                    let (faction, marks) = (card.faction.clone(), json!(marks));
                    // src/scenes/world.js: a fresh `mintMarksRid()` each bid
                    match b.rids.fresh('m') {
                        Some(rid) => acct(ar::account_roll_patron(&realm, &faction, &region, &marks, &st(&rid))),
                        None => UiRoute::Refused,
                    }
                }
            }
        }
        _ => UiRoute::Refused,
    }
}

// ── MARKET ──

/// `MarketQuery { view: Materials, family: Some(2), ... }` as its fields.
fn market_query(s: &str) -> Option<HashMap<&str, &str>> {
    let inner = s.trim().strip_prefix("MarketQuery")?.trim().strip_prefix('{')?.strip_suffix('}')?;
    Some(inner.split(',').filter_map(|f| f.split_once(':')).map(|(k, v)| (k.trim(), v.trim())).collect())
}

const VIEWS: [&str; 7] = ["materials", "crafted", "auctions", "goods", "mine", "orders", "history"];

/// `src/ui/marketTab.js` q() for the query pressed, after the market book's character and view (`marketBook` read).
fn market_read(q: &HashMap<&str, &str>, b: &SocialBooks) -> Option<Value> {
    let view = q.get("view")?.to_ascii_lowercase();
    let view = *VIEWS.iter().find(|v| **v == view)?;
    let num = |k: &str| q.get(k).and_then(|v| v.parse::<u64>().ok());
    let family = match *q.get("family")? {
        "None" => Value::Null,
        f => st(b.market_families.get(f.strip_prefix("Some(")?.strip_suffix(')')?.parse::<usize>().ok()?)?),
    };
    let (tier, sort, quality, page) = (num("tier")?, num("sort")?, num("quality")?, num("page")?);
    let gold = *q.get("gold")? == "true";
    let mut m = Map::new();
    m.insert("character".into(), opt_s(&b.character)?);
    m.insert("view".into(), st(view));
    m.insert("region".into(), json!(b.region?));
    m.insert("hubs".into(), b.market_hubs.clone());
    if ["materials", "orders", "crafted", "auctions", "goods"].contains(&view) {
        m.insert("family".into(), family);
    }
    if let Some(at) = b.market_board {
        m.insert("board".into(), json!(at));
    }
    if view == "mine" {
        let mut held = b.market_held.clone();
        held.sort();
        held.dedup();
        held.truncate(64);
        m.insert("pieces".into(), json!(held));
    }
    if view == "materials" && tier > 0 {
        m.insert("tier".into(), json!(tier));
    }
    if gold && ["materials", "crafted", "history"].contains(&view) {
        m.insert("currency".into(), st("gold"));
    }
    if ["crafted", "goods", "auctions", "orders"].contains(&view) && page > 0 {
        m.insert("page".into(), json!(page));
    }
    let sorts: &[&str] = match view {
        "crafted" => &["cheap", "dear", "new", "quality"],
        "goods" => &["cheap", "dear", "new"],
        "auctions" => &["ending", "cheap", "dear", "new"],
        _ => &[],
    };
    if let Some(s) = sorts.get(sort as usize).filter(|_| sort > 0) {
        m.insert("sort".into(), st(s));
    }
    if view == "crafted" && quality > 0 {
        m.insert("quality".into(), json!(quality));
    }
    Some(Value::Object(m))
}

/// src/net/marketBook.js `idFor(key)`: an order's, a fill's, a bid's or a withdrawal's id, its slot's (the character's; AUDIT
/// 31 B4: another character's press is never answered as this one's), kept `MARKET_ID_MS`.
fn market_id(b: &mut SocialBooks, key: &str) -> Option<Value> {
    let k = format!("{}|{key}", b.character.as_deref().unwrap_or_default());
    b.rids.once_within('k', &k, b.now_ms, dfo_economy::market_book::MARKET_ID_MS).map(|id| st(&id))
}

/// `src/net/marketLaw.js` AUCTION_BID_MAX (MARKS_MAX).
const AUCTION_BID_MAX: i64 = dfo_economy::market::AUCTION_BID_MAX as i64;

/// src/ui/marketTab.js `courierOf(row, units)`: nothing in the board's own region, else the road's fee (a gold row's in
/// gold), None with no road.
fn courier_of(region: i64, road: Option<f64>, gold: bool, here: i64, units: f64) -> Option<f64> {
    if region == here {
        return Some(0.0);
    }
    let fee = dfo_economy::market::courier_fee(units, road?);
    Some(if gold { fee * dfo_economy::market_screen::MARK_WORTH_GOLD } else { fee })
}

/// The market's request body as marketBook builds it: `{ character, ...req, rid }`.
fn with_character(c: &str, req: &Map<String, Value>, rid: Value) -> Value {
    let mut m = Map::new();
    m.insert("character".into(), st(c));
    m.extend(req.clone());
    m.insert("rid".into(), rid);
    Value::Object(m)
}

fn market(verb: &str, a: &Args, b: &mut SocialBooks) -> UiRoute {
    let row = |name: &str| a.usize(name, 0).and_then(|i| b.market_rows.get(i)).cloned();
    let at = |m: &mut Map<String, Value>| {
        if let Some(at) = b.market_board {
            m.insert("board".into(), json!(at));
        }
    };
    match verb {
        "EditQuery" | "BidStep" | "OpenSuppliers" => UiRoute::Window,
        // marketTab.js listForm: the pack picker opened over the market (dfo-app open_doors) // pkg-panels-trade
        "List" => UiRoute::Window, // pkg-panels-trade
        // marketTab.js listForm's List (the `material` kind, silver): marketBook `list(req)`, its id kept for
        // `list|<req>`. The bag's shortfall goes into the Stores first (fromCarried) as its own act, by the world.
        "ListMaterial" => {
            let (Some(material), Some(units), Some(price), Some(c), Some(region)) =
                (a.named("material"), a.u32("units", 1), a.u32("price", 2), b.character.clone(), b.region)
            else {
                return UiRoute::Refused;
            };
            let mut m = Map::new();
            m.insert("region".into(), json!(region));
            m.insert("kind".into(), st("material"));
            m.insert("material".into(), st(material));
            m.insert("units".into(), json!(units));
            m.insert("price".into(), json!(price));
            m.insert("hubs".into(), b.market_hubs.clone());
            at(&mut m);
            match market_id(b, &format!("list|{}", stringify(&Value::Object(m.clone())))) {
                Some(rid) => acct(ar::account_market_list(&with_character(&c, &m, rid))),
                None => UiRoute::Refused,
            }
        }
        // marketTab.js orderForm's Post: marketBook `order(req)`, its id kept for `order|<req>` (a press asked again)
        "PostOrder" => {
            let (Some(material), Some(units), Some(price), Some(c), Some(region)) =
                (a.named("material"), a.u32("units", 1), a.u32("price", 2), b.character.clone(), b.region)
            else {
                return UiRoute::Refused;
            };
            let mut m = Map::new();
            m.insert("region".into(), json!(region));
            m.insert("material".into(), st(material));
            m.insert("units".into(), json!(units));
            m.insert("price".into(), json!(price));
            m.insert("hubs".into(), b.market_hubs.clone());
            match market_id(b, &format!("order|{}", stringify(&Value::Object(m.clone())))) {
                Some(rid) => acct(ar::account_market_order(&with_character(&c, &m, rid))),
                None => UiRoute::Refused,
            }
        }
        "Read" => match a.at(0).and_then(market_query).and_then(|q| market_read(&q, b)) {
            Some(req) => acct(ar::account_market_read(&req)),
            None => UiRoute::Refused,
        },
        "Retry" => b.market_last.as_ref().map_or(UiRoute::Refused, |req| acct(ar::account_market_read(req))),
        "Search" => UiRoute::Unported("a search's catalogue and recipe matches (marketTab searched, recipesNamed)"),
        "SellFromPack" => UiRoute::Unported("the My listings read with the List form on the pack (marketTab go)"),
        "Buy" => {
            let (Some(r), Some(units), Some(c), Some(region)) =
                (row("row"), a.u32("units", 1), b.character.clone(), b.region)
            else {
                return UiRoute::Refused;
            };
            // marketTab: Buy is off on the player's own listing and where the couriers know no road
            let courier = courier_of(r.region, r.road, r.gold, region, f64::from(units));
            let Some(courier) = courier.filter(|_| !r.mine) else {
                return UiRoute::Window;
            };
            if r.gold {
                return UiRoute::Unported("a gold buy, under the realm record's act (marketBook goldBuy)");
            }
            // `max`: the most the buyer agreed to pay, the price and courier the board showed; the service prices it
            let mut m = Map::new();
            m.insert("region".into(), json!(region));
            m.insert("listing".into(), st(&r.id));
            m.insert("units".into(), json!(units));
            m.insert("max".into(), num(f64::from(units) * r.price as f64 + courier));
            m.insert("hubs".into(), b.market_hubs.clone());
            at(&mut m);
            // a buy kept unanswered is that buy asked again, its own body and id (marketBook `keptOf(slot).buys`)
            let key = format!("{c}|buy|{}", r.id);
            match b.rids.kept_body('k', &key, |rid| with_character(&c, &m, st(rid))) {
                Some(body) => acct(ar::account_market_buy(&body)),
                None => UiRoute::Refused,
            }
        }
        // marketTab `amountNow`: the bid typed, never under the row's next, never past AUCTION_BID_MAX
        "Bid" => {
            let (Some(r), Some(c), Some(region)) = (row(""), b.character.clone(), b.region) else {
                return UiRoute::Refused;
            };
            let Some(next) = r.next.filter(|n| *n <= AUCTION_BID_MAX) else {
                return UiRoute::Window;
            };
            let typed = draft_i(b, &format!("bid:{}", r.id)).unwrap_or(next);
            let amount = next.max(typed.clamp(next, AUCTION_BID_MAX));
            let mut m = Map::new();
            m.insert("region".into(), json!(region));
            m.insert("auction".into(), st(&r.id));
            m.insert("amount".into(), json!(amount));
            m.insert("hubs".into(), b.market_hubs.clone());
            match market_id(b, &format!("bid|{}", stringify(&Value::Object(m.clone())))) {
                Some(rid) => acct(ar::account_market_bid(&with_character(&c, &m, rid))),
                None => UiRoute::Refused,
            }
        }
        "Report" => row("").map_or(UiRoute::Refused, |r| acct(ar::account_market_report(&st(&r.id)))),
        "Remove" => row("").map_or(UiRoute::Refused, |r| acct(ar::account_market_remove(&st(&r.id)))),
        "Line" => {
            let at_line = a.usize("section", 0).zip(a.usize("line", 1));
            match at_line.and_then(|(s, l)| b.market_lines.get(s)?.get(l)).cloned() {
                // marketBook cancel: a fresh id each press (its kept list settles a lost one)
                Some(MarketLine::Cancel(id)) => match (b.character.clone(), b.rids.fresh('k')) {
                    (Some(c), Some(rid)) => acct(ar::account_market_cancel(&st(&c), &st(&id), &st(&rid))),
                    _ => UiRoute::Refused,
                },
                Some(MarketLine::Withdraw(id)) => match market_id(b, &format!("unorder|{id}")) {
                    Some(rid) => acct(ar::account_market_unorder(&st(&id), &rid)),
                    None => UiRoute::Refused,
                },
                Some(MarketLine::Fill(o)) => market_fill(&o, b),
                Some(MarketLine::CollectGold) => {
                    UiRoute::Unported("a gold collect, under the realm record's act (marketBook realm.act)")
                }
                None => UiRoute::Refused,
            }
        }
        _ => UiRoute::Refused,
    }
}

/// marketTab's Fill: the units typed (`fill:<id>`, else as many as held up to what is left), what the Stores lack
/// put in from the bag first, then `book.fill({ region, order, units, hubs, least, board })` with `least` the pay the
/// board showed (`fillPay`). The button is off with none held, no road, or a fill that pays under 1.
fn market_fill(o: &OrderRow, b: &mut SocialBooks) -> UiRoute {
    let (Some(c), Some(region)) = (b.character.clone(), b.region) else {
        return UiRoute::Refused;
    };
    // `intOf(st.fills[o.id] ?? Math.min(have, o.left), 1, most)`
    let most = o.have.min(o.left).max(1);
    let n = draft_i(b, &format!("fill:{}", o.id)).unwrap_or(o.have.min(o.left)).clamp(1, most);
    let nf = n as f64;
    let pay = courier_of(o.region, o.road, false, region, nf).map(|c| {
        let before = (o.units - o.left) as f64 * o.price as f64;
        let total = nf * o.price as f64;
        total - dfo_economy::market::fill_tax_on(before, total, c == 0.0 && n == o.left) - c
    });
    let Some(least) = pay.filter(|p| *p >= 1.0 && o.have >= 1) else {
        return UiRoute::Window;
    };
    let mut m = Map::new();
    m.insert("region".into(), json!(region));
    m.insert("order".into(), st(&o.id));
    m.insert("units".into(), json!(n));
    m.insert("hubs".into(), b.market_hubs.clone());
    m.insert("least".into(), num(least));
    if let Some(at) = b.market_board {
        m.insert("board".into(), json!(at));
    }
    let Some(rid) = market_id(b, &format!("fill|{}", stringify(&Value::Object(m.clone())))) else {
        return UiRoute::Refused;
    };
    UiRoute::Many(vec![
        UiRoute::Local("the order's units the Stores lack put in from the bag and the pack (marketTab fromCarried)"),
        acct(ar::account_market_fill(&with_character(&c, &m, rid))),
    ])
}

// ── SEAT ──

fn seat(verb: &str, a: &Args, b: &mut SocialBooks) -> UiRoute {
    let (Some(c), Some(key)) = (opt_s(&b.character), b.seat_key) else {
        return UiRoute::Refused;
    };
    let region = b.seat_region.map(|r| json!(r));
    let line = |list: &[SeatLine]| a.usize("", 0).and_then(|i| list.get(i).cloned());
    match verb {
        "Retry" => match region {
            Some(r) => UiRoute::Many(vec![
                acct(ar::account_seats_standings(&json!(key), &c)),
                acct(ar::account_seats_forts(&json!(key))),
                acct(ar::account_seats_gifts(&c, &r)),
            ]),
            None => UiRoute::Refused,
        },
        "Pledge" => acct(ar::account_seats_pledge(&c, &json!(key), &Value::Null)),
        "Unpledge" => region.map_or(UiRoute::Refused, |r| acct(ar::account_seats_pledge(&c, &Value::Null, &r))),
        // the window's floor to whole Influence, refused (`bad-tribute`) under one or past the guild's room
        "PayTribute" => match a.i64("", 0).map(|s| s.div_euclid(10) * 10) {
            Some(marks) if marks >= 10 && marks <= b.seat_tribute_room.unwrap_or(0) => {
                match b.rids.once('m', "tribute", &format!("{key}:{marks}")) {
                    Some(rid) => acct(ar::account_seats_tribute(&c, &json!(key), &json!(marks), &st(&rid))),
                    None => UiRoute::Refused,
                }
            }
            Some(_) => UiRoute::Window,
            None => UiRoute::Refused,
        },
        "Relinquish" => acct(ar::account_seats_relinquish(&c, &json!(key))),
        "ReadRecords" => {
            let records = acct(ar::account_seats_records(&json!(key)));
            match region.filter(|_| b.chapters_held) {
                Some(r) => UiRoute::Many(vec![records, acct(ar::account_roll_history(&r))]),
                None => records,
            }
        }
        "Battle" => line(&b.seat_battle).map_or(UiRoute::Refused, |l| seat_line(&l, &c, key, b)),
        "Mine" => line(&b.seat_mine).map_or(UiRoute::Refused, |l| seat_line(&l, &c, key, b)),
        "Order" => line(&b.seat_orders).map_or(UiRoute::Refused, |l| seat_line(&l, &c, key, b)),
        _ => UiRoute::Refused,
    }
}

/// `SELLSWORD_FEE_MAX` (src/net/townSeatLaw.js).
const SELLSWORD_FEE_MAX: i64 = dfo_seats::seat_law::SELLSWORD_FEE_MAX as i64;

fn seat_line(l: &SeatLine, c: &Value, key: i64, b: &mut SocialBooks) -> UiRoute {
    let k = json!(key);
    let tag = draft_s(b, "tag").map(|t| t.trim_matches(js_space).to_string()).filter(|t| !t.is_empty());
    match l {
        SeatLine::Sign => acct(ar::account_seats_sign(c, &k)),
        SeatLine::Unsign => acct(ar::account_seats_unsign(&k)),
        SeatLine::WithdrawHire { handle } => acct(ar::account_seats_withdraw_hire(c, &k, &st(handle))),
        // seatTab: the handle trimmed, none is the window's own refusal (`bad-handle`); the fee held under
        // SELLSWORD_FEE_MAX
        SeatLine::Hire => {
            match draft_s(b, "hire_handle").map(|h| h.trim_matches(js_space).to_string()).filter(|h| !h.is_empty()) {
                Some(h) => {
                    let fee = draft_i(b, "hire_fee").unwrap_or(0).clamp(0, SELLSWORD_FEE_MAX);
                    acct(ar::account_seats_hire(c, &k, &st(&h), &json!(fee)))
                }
                None => UiRoute::Window,
            }
        }
        SeatLine::Enter => UiRoute::Local("the battle's or the tourney's way in (siegeEnter, royalEnter)"),
        SeatLine::Politics { act, tag } => {
            let tag = st(tag);
            match act.as_str() {
                "fealty-accept" => acct(ar::account_seats_fealty_accept(c, &tag)),
                "fealty-withdraw" | "fealty-break" | "fealty-decline" => acct(ar::account_seats_fealty_break(c, &tag)),
                "pact-accept" => acct(ar::account_seats_pact(c, &tag)),
                "pact-withdraw" | "pact-break" | "pact-decline" => acct(ar::account_seats_pact_break(c, &tag)),
                _ => UiRoute::Refused,
            }
        }
        // a press with no tag typed does nothing (seatTab's offers)
        SeatLine::Offer(as_) => match (tag, as_) {
            (Some(t), Some(as_)) => acct(ar::account_seats_fealty(c, &st(&t), &st(as_))),
            (Some(t), None) => acct(ar::account_seats_pact(c, &st(&t))),
            (None, _) => UiRoute::Window,
        },
        // `Math.max(0, Math.min(cap, titheAsk ?? h.tithe))`
        SeatLine::Tithe => match (draft_i(b, "tithe"), b.seat_tithe_cap) {
            (Some(t), Some(cap)) => acct(ar::account_seats_tithe(c, &k, &json!(t.min(cap).max(0)))),
            _ => UiRoute::Refused,
        },
        SeatLine::Edict => match draft_s(b, "edict") {
            Some(e) => {
                // seatTab's `bountyAside` starts at 200
                let aside = if e == "bounty" { draft_i(b, "set_aside").unwrap_or(200) } else { 0 };
                acct(ar::account_seats_edict(c, &k, &st(&e), &json!(aside)))
            }
            None => UiRoute::Window,
        },
        SeatLine::EdictBack => acct(ar::account_seats_edict(c, &k, &Value::Null, &json!(0))),
        SeatLine::Window => match (b.draft.get("day").cloned(), draft_i(b, "hour")) {
            (Some(day), Some(hour)) => acct(ar::account_seats_window(c, &k, &day, &json!(hour))),
            _ => UiRoute::Refused,
        },
        SeatLine::Works { work, port } => match b.rids.once('m', "fort", &format!("{key}:{work}")) {
            Some(rid) => acct(ar::account_seats_fort_fund(c, &k, &st(work), &st(&rid), &Value::Bool(*port))),
            None => UiRoute::Refused,
        },
        SeatLine::Gift => match (b.seat_region, draft_s(b, "gift_material"), draft_i(b, "gift_units")) {
            (Some(region), Some(m), Some(n)) if n > 0 => match b.rids.once('m', "gift", &format!("{region}:{m}:{n}")) {
                Some(rid) => UiRoute::Many(vec![
                    UiRoute::Local("the gift's units the Stores lack put in from the bag (seatTab giving.putIn)"),
                    acct(ar::account_seats_give(c, &json!(region), &st(&m), &json!(n), &st(&rid))),
                ]),
                None => UiRoute::Refused,
            },
            _ => UiRoute::Refused,
        },
    }
}

// ── BROKER ──

fn broker(verb: &str, a: &Args, b: &mut SocialBooks) -> UiRoute {
    let ins = a.usize("", 0).and_then(|i| b.insignia.get(i)).cloned();
    match verb {
        "BuyOffer" => {
            UiRoute::Local("the Broker's sale on the save's pack (sigilBroker.js makeBrokerSale; online/steps.rs)")
        }
        // src/systems/sigil/sigilBroker.js insigniaSale, both halves on this client: refused while OWED_MAX sales are owed, the embers
        // taken from the pack first, then the service's sale under a fresh `mintBrokerRid()`, settled if unheard
        "BuyInsignia" => ins.map_or(UiRoute::Refused, |_| {
            UiRoute::Local("the Broker's insignia sale, embers first (sigilBroker.js insigniaSale)")
        }),
        // `insigniaEquip`: a worn one comes off (null)
        "WearInsignia" => ins.map_or(UiRoute::Refused, |r| {
            let want = if r.worn { Value::Null } else { st(&r.key) };
            match r.kind.as_str() {
                "title" => acct(ar::equip_title(&want)),
                "armory" => acct(ar::equip_armory(&r.slot.as_deref().map_or(Value::Null, st), &want)),
                _ => acct(ar::equip_aura(&want)),
            }
        }),
        // src/systems/sigil/sigilBroker.js panoplySale: the piece minted and the embers taken here first, as the insignia's
        "BuyPanoply" => match a.usize("", 0).and_then(|i| b.panoply.get(i)) {
            Some(_) => UiRoute::Local("the Broker's Panoply sale, piece and embers first (sigilBroker.js panoplySale)"),
            None => UiRoute::Refused,
        },
        _ => UiRoute::Refused,
    }
}
