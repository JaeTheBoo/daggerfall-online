//! The window and town hosts (src/scenes/*Host.js that back a window or a town act), stood in the client. Each keeps
//! the JS host's state and its doors: a window's press becomes an intent ([`ask`]), the world's answer becomes the
//! line the JS said, and a window the host opens is named in [`WinOut::opens`]. The windows' drawing is the dfo-ui-*
//! crates', their rules the rules crates'. A rule nobody has ported is named in the host's [`UNPORTED`] row as the
//! JS `file:function` it lives in, and never decided here: the server decides, the client shows.
//!
//! The rows a host reads beyond the [`dfo_intent::WorldSource`] come through [`feed::WindowRows`], a reader whose
//! every method answers None (or nothing) until a source fills it.

pub mod atlas;
pub mod boot_start;
pub mod captain;
pub mod corpse;
pub mod craft_writ;
pub mod csa_map;
pub mod door_token;
pub mod enchant;
pub mod ether;
pub mod event_board;
pub mod feed;
pub mod fleet;
pub mod foe_traits;
pub mod harbour;
pub mod homes_boot;
pub mod lockpick;
pub mod market_pieces;
pub mod mentor;
pub mod order_house;
pub mod portal_book;
pub mod portal_stone;
pub mod potion;
pub mod realm_hold;
pub mod realm_home;
pub mod region_chase;
pub mod roll_notice;
pub mod spawn;
pub mod standing;
pub mod starts;
pub mod station_fee;
pub mod town_econ;
pub mod town_panel;
pub mod town_walk;
pub mod travel_fare;
pub mod vendor;
pub mod warden;
pub mod zone_halls;

use dfo_intent::{Intent, Player, UiAsk, WorldView};

use crate::panels::PanelId;
use feed::WindowRows;

/// A host's press on the wire: the window (`screen`), the verb and the press's own arguments, never a price or an
/// outcome (the server looks those up).
pub fn ask(screen: &str, verb: &str, args: &[&str]) -> Intent {
    Intent::Ui(UiAsk {
        screen: screen.into(),
        verb: verb.into(),
        args: args.iter().map(|a| (*a).to_string()).collect(),
    })
}

/// A keyed box a host stands over the world (the JS's `townTalk.showOverlay(new ChoiceWindow(...))`): its lines, its
/// options as (key code, label), and the host that answers a pick (`screen`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HostBox {
    pub screen: &'static str,
    pub lines: Vec<String>,
    pub options: Vec<(String, String)>,
}

/// What the window hosts hand the client this frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WinOut {
    /// Lines for the HUD's text (the JS's `townTalk.say`, `say`, the chat's system notice).
    pub says: Vec<String>,
    /// Requests for the world.
    pub intents: Vec<Intent>,
    /// The ported windows to open.
    pub opens: Vec<PanelId>,
    /// Keyed boxes to stand (the town's talk overlay).
    pub boxes: Vec<HostBox>,
    /// The lockpick window's door, fed before [`PanelId::Lockpick`] opens.
    pub lock: Option<Box<crate::panels::desk::LockDoor>>,
}

impl WinOut {
    fn take(&mut self, mut o: WinOut) {
        self.says.append(&mut o.says);
        self.intents.append(&mut o.intents);
        self.opens.append(&mut o.opens);
        self.boxes.append(&mut o.boxes);
        self.lock = o.lock.or(self.lock.take());
    }
}

/// One frame as the window hosts read it.
pub struct WinFrame<'a> {
    /// The page clock, ms (the JS's `performance.now()`).
    pub now_ms: f64,
    /// The wall clock, ms (the JS's `Date.now()`).
    pub wall_ms: f64,
    pub view: &'a WorldView,
    pub player: Option<&'a Player>,
    /// A window or a screen is up (the JS's `covered()` / `blocked()`).
    pub covered: bool,
}

/// The window and town hosts of one page, made once.
#[derive(Default)]
pub struct WindowHosts {
    pub vendor: vendor::VendorHost,
    pub enchant: enchant::EnchantCtx,
    pub town_econ: town_econ::TownEconHost,
    pub potion: potion::PotionDoor,
    pub ether: ether::EtherHost,
    pub roll: roll_notice::RollNotices,
    pub standing: standing::StandingWatch,
    pub door_token: door_token::DoorToken,
    pub town_panel: town_panel::TownPanelHost,
    pub event_board: event_board::EventBoardHost,
    pub fleet: fleet::FleetHost,
    pub craft_writ: craft_writ::CraftWritHost,
    pub portal_book: portal_book::PortalBookHost,
    pub captain: captain::CaptainPage,
    pub travel_fare: travel_fare::TravelFare,
    pub station_fee: station_fee::StationFees,
    pub mentor: mentor::MentorHost,
    pub order_house: order_house::OrderHouseHold,
    pub market_pieces: market_pieces::MarketPieces,
    pub atlas: atlas::AtlasHost,
    pub realm_hold: realm_hold::RealmHolds,
    pub realm_home: realm_home::RealmHome,
    pub homes_boot: homes_boot::HomesBoot,
    pub town_walk: town_walk::TownWalk,
    pub portal_stone: portal_stone::PortalStoneHost,
    pub lockpick: lockpick::LockpickDoor,
    pub warden: warden::WagonWarden,
    pub starts: starts::StartsHost,
    pub boot_start: boot_start::BootStart,
    pub spawn: spawn::SpawnHosts,
    pub corpse: corpse::CorpsePrefabs,
    pub region_chase: region_chase::RegionChase,
    pub foe_traits: foe_traits::FoeTraits,
    pub zone_halls: zone_halls::ZoneHalls,
    pub harbour: harbour::HarbourHost,
    pub csa_map: csa_map::CsaMap,
    /// The last frame's rows, for the draw and the tests.
    pub last: WinOut,
}

impl WindowHosts {
    pub fn new() -> WindowHosts {
        WindowHosts::default()
    }

    /// One frame: the hosts that watch every frame (the standing's look, the door token, the town panel, the mentor,
    /// the warden, the homes' boot, the realm's holds and home line, the portal stone's answers), then the windows'
    /// presses of this frame routed to the host that answers them.
    pub fn step(&mut self, f: &WinFrame, rows: &dyn WindowRows, intents: &[Intent]) -> &WinOut {
        let mut out = WinOut::default();
        out.take(self.standing.frame(f, rows));
        out.take(self.door_token.frame(f, rows));
        out.take(self.town_panel.frame(f, rows));
        out.take(self.mentor.frame(f, rows));
        out.take(self.warden.tick(f, rows));
        out.take(self.homes_boot.frame(rows));
        out.take(self.realm_hold.frame(rows));
        out.take(self.roll.frame(rows));
        out.take(self.realm_home.line(rows.sign_in_line()));
        out.take(self.portal_stone.frame(rows));
        for i in intents {
            if let Intent::Ui(a) = i {
                out.take(self.press(a, f, rows));
            }
        }
        self.last = out;
        &self.last
    }

    /// A box's or a window's press, by its screen.
    fn press(&mut self, a: &UiAsk, f: &WinFrame, rows: &dyn WindowRows) -> WinOut {
        match a.screen.as_str() {
            portal_book::SCREEN => self.portal_book.pick(&a.verb, f, rows),
            standing::SCREEN => self.standing.pick(&a.verb),
            _ => WinOut::default(),
        }
    }

    /// Every host's rule that waits on a port, as (host, JS `file:function`).
    pub fn unported() -> Vec<(&'static str, &'static str)> {
        [
            vendor::UNPORTED,
            enchant::UNPORTED,
            town_econ::UNPORTED,
            potion::UNPORTED,
            ether::UNPORTED,
            roll_notice::UNPORTED,
            standing::UNPORTED,
            door_token::UNPORTED,
            town_panel::UNPORTED,
            event_board::UNPORTED,
            fleet::UNPORTED,
            craft_writ::UNPORTED,
            portal_book::UNPORTED,
            captain::UNPORTED,
            travel_fare::UNPORTED,
            station_fee::UNPORTED,
            mentor::UNPORTED,
            order_house::UNPORTED,
            market_pieces::UNPORTED,
            atlas::UNPORTED,
            realm_hold::UNPORTED,
            realm_home::UNPORTED,
            homes_boot::UNPORTED,
            town_walk::UNPORTED,
            portal_stone::UNPORTED,
            lockpick::UNPORTED,
            warden::UNPORTED,
            starts::UNPORTED,
            boot_start::UNPORTED,
            spawn::UNPORTED,
            corpse::UNPORTED,
            region_chase::UNPORTED,
            foe_traits::UNPORTED,
            zone_halls::UNPORTED,
            harbour::UNPORTED,
            csa_map::UNPORTED,
        ]
        .into_iter()
        .flatten()
        .copied()
        .collect()
    }
}
