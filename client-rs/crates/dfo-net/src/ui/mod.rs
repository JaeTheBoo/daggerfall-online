//! The DFO windows' requests on the wire: an [`Intent::Ui`](dfo_intent::Intent::Ui) press ([`UiAsk`]) becomes the
//! relay frame, game server frame or account request the JS sends for the same button ([`route`]).
//!
//! A route carries only what the player chose (ids, rows, keys, counts). Prices, amounts and outcomes are the
//! server's: no route names one. A press the JS keeps on its own page (a tab, a scroll, a close) routes to
//! [`UiRoute::Window`]; one the JS hands to another of its own windows or game steps routes to [`UiRoute::Local`].
//! Each window family has its own file: `social` (dfo-ui-social), `systems` (dfo-ui-systems), `world`
//! (dfo-ui-world), `enh` (dfo-ui-enhanced, the hotbar and the Spire's HUD), `panes` (dfo-ui-panes' and dfo-ui-cards'
//! new panes), `screens` (the classic screens and the windows at a door), `verbs` (the classic screens' journal,
//! spellbook and pack), `hosts` (the app's scene hosts' requests) and `win_screens` (dfo-app's window hosts' own
//! screens). `args` holds the helpers every family reads its arguments with.

pub mod arena_gate; // pkg-dungeon-windows
pub mod args;
pub mod duel_open; // pkg-panels-open
pub mod enh;
pub mod hosts;
pub mod inbound_acct;
pub mod inbound_acct_stable;
pub mod inbound_open;
pub mod inbound_trade; // pkg-panels-trade
pub mod lend_trade; // pkg-panels-trade
pub mod panes;
pub mod rids;
pub mod screens;
pub mod social;
pub mod systems;
pub mod trade_open; // pkg-panels-open
pub mod verbs;
pub mod win_screens;
pub mod world;
// pkg-winrows-reach
pub mod win_hosts;
// pkg-winrows-reach end
// pkg-winrows-chase2
pub mod sea_asks;
// pkg-winrows-chase2 end

pub use crate::account_routes::Ask;
use dfo_intent::UiAsk;
use serde_json::Value;

/// Where a press goes.
#[derive(Clone, Debug, PartialEq)]
pub enum UiRoute {
    /// A whole frame for the relay (`OnlineSession.send`, [`crate::relay::RelaySession::send_frame`]).
    Relay(Value),
    /// One of the relay session's own sends, by its Rust name (`send_social`, `send_guild_order` ...), with the one
    /// argument the JS passes it (the act, the order): the session shapes and gates it as `src/net/online.js` does.
    RelaySend { send: &'static str, arg: Value },
    /// A chat line through the relay's chat path (`OnlineSession.sendChat`, [`crate::relay::RelaySession::send_chat`]).
    Chat { text: String, ch: Option<String>, me: bool },
    /// A frame for the game server ([`crate::gs::GsSession::send_frame`]).
    Gs(Value),
    /// An account request ([`Ask`], built by the generated [`crate::account_routes`]).
    Account(Ask),
    /// Several, in the order the JS sends them.
    Many(Vec<UiRoute>),
    /// The press stays on the window (a tab, a scroll, a close): nothing leaves the client.
    Window,
    /// The JS hands the press to another of its own windows or game steps on this client (the named step), and that
    /// step sends whatever it sends.
    Local(&'static str),
    /// A realm act (src/systems/realmActs.js `doAct(entity, k, a)`): the realm home judges act `k` with arguments `a`
    /// and writes the save it changes.
    Act { k: &'static str, a: Value },
    /// The JS sends a request here that this port does not build yet: what it is.
    Unported(&'static str),
    /// Not a press this window makes (an unknown verb or arguments that do not read).
    Refused,
    /// A realm act down the realm home's socket (realmHome.js act: `{ t: 'do', k, a }`). // pkg-panels-open
    HomeAct { k: &'static str, a: Value }, // pkg-panels-open
}

/// What the routes read beyond the press: the rows the window was shown when it was pressed (a row's id, a peer's
/// action list). Each family keeps its own books.
#[derive(Debug, Default)]
pub struct UiBooks {
    pub social: social::SocialBooks,
    pub systems: systems::SystemsBooks,
    pub world: world::WorldBooks,
    pub enh: enh::EnhBooks,
    pub panes: panes::PaneBooks,
    pub verbs: verbs::VerbBooks,
    pub hosts: hosts::HostBooks,
}

/// The request `ask` makes, as the JS sends it for the same press.
pub fn route(ask: &UiAsk, books: &mut UiBooks) -> UiRoute {
    let a = args::Args::new(&ask.args);
    social::route(&ask.screen, &ask.verb, &a, &mut books.social)
        .or_else(|| systems::route(&ask.screen, &ask.verb, &a, &books.systems))
        .or_else(|| world::route(&ask.screen, &ask.verb, &a, &books.world))
        .or_else(|| inbound_trade::route(&ask.screen, &ask.verb, &a, &mut books.social)) // pkg-panels-trade
        .or_else(|| enh::route(&ask.screen, &ask.verb, &a, &books.enh))
        .or_else(|| panes::route(&ask.screen, &ask.verb, &a, &books.panes, books.social.character.as_deref()))
        .or_else(|| screens::route(&ask.screen, &ask.verb, &a))
        .or_else(|| verbs::route(&ask.screen, &ask.verb, &a, &books.verbs))
        .or_else(|| hosts::route(&ask.screen, &ask.verb, &a, &books.hosts))
        .or_else(|| win_screens::route(&ask.screen, &ask.verb, &a))
        // pkg-winrows-reach
        .or_else(|| win_hosts::route(&ask.screen, &ask.verb, &a, books.social.character.as_deref()))
        // pkg-winrows-reach end
        // pkg-winrows-chase2
        .or_else(|| sea_asks::route(&ask.screen, &ask.verb, &a))
        // pkg-winrows-chase2 end
        .unwrap_or(UiRoute::Refused)
}
