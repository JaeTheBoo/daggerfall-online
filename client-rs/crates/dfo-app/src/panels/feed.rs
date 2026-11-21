//! What the DFO windows read: one state per window and the HUD layers' models, None until the world has said.
//!
//! Each state is the window crate's own trait, so the net thread fills a field with its book (the JS's ChatLog,
//! noticeBook, marketBook ...) and the offline viewer with its samples ([`super::samples`]). The window types live in
//! the window crates, which dfo-intent cannot name (dfo-ui-world reads dfo-intent), so the feed sits here beside the
//! [`dfo_intent::WorldSource`] rather than in its [`dfo_intent::WorldView`]. Every field's offline default is None or
//! empty: the window does not open, the layer does not draw.

use dfo_ui_desk::itemmaker::ItemMakerState;
use dfo_ui_desk::profile::ProfileView;
use dfo_ui_desk::pvpmenu::PvpMenuView;
use dfo_ui_desk::shipyard::ShipyardState;
use dfo_ui_desk::sky::SkyState;
use dfo_ui_desk::social::PeerActions;
use dfo_ui_desk::spyglass::{GlassKeys, GlassModel};
use dfo_ui_desk::stats::StatsView;
use dfo_ui_desk::wyrd::WyrdState;
use dfo_ui_social::account::AccountState;
use dfo_ui_social::broker::BrokerState;
use dfo_ui_social::chargen::ChargenView;
use dfo_ui_social::chat::ChatState;
use dfo_ui_social::companions::CompanionState;
use dfo_ui_social::credits::CreditsState;
use dfo_ui_social::family::FamilyState;
use dfo_ui_social::holdings::HoldingsState;
use dfo_ui_social::market::MarketState;
use dfo_ui_social::names::NamePoint;
use dfo_ui_social::notices::NoticeState;
use dfo_ui_social::party::PartyHudState;
use dfo_ui_social::save::SaveState;
use dfo_ui_social::seat::SeatState;
use dfo_ui_social::social::{MailState, SocialState};
use dfo_ui_systems::bounty::{BountyState, PaydayNotice};
use dfo_ui_systems::collections::CollectionsState;
use dfo_ui_systems::decor::DecorState;
use dfo_ui_systems::growth::GrowthState;
use dfo_ui_systems::ketch::{KetchView, WardenFight};
use dfo_ui_systems::legacy::{ModelOption, Succession};
use dfo_ui_systems::professions::reticle::ActView;
use dfo_ui_systems::professions::ProfState;
use dfo_ui_systems::questlines::QlJournalState;
use dfo_ui_systems::reforge::ReforgeState;
use dfo_ui_systems::rest::RestState;
use dfo_ui_systems::revenant::{Fate, RevenantsState, VoiceEvent};
use dfo_ui_systems::starfall::{StarMaster, StarTracker};
use dfo_ui_systems::superdungeon::{RemnantFight, SdMark, TitleCard as SdTitleCard};
use dfo_ui_systems::wardrobe::WardrobeState;
use dfo_ui_world::elitegates::{BoardState, EgHud, Fall, PanelModel, Recap, SpireHud, StartState};
use dfo_ui_world::etherchart::EtherChartState;
use dfo_ui_world::firmament::FirmamentState;
use dfo_ui_world::fleet::FleetState;
use dfo_ui_world::gate::{BossBar as GateBar, GroundIn, MarksCard, TitleCard as GateTitle};
use dfo_ui_world::heldmap::HeldMapState;
use dfo_ui_world::ink::InkModel;
use dfo_ui_world::inkplan::{Floor, Plan};
use dfo_ui_world::naval::hud::NavalHudState;
use dfo_ui_world::naval::plunder::PlunderState;
use dfo_ui_world::naval::yard::YardState;
use dfo_ui_world::poi::editor::PoiEditorState;
use dfo_ui_world::poi::library::LibraryState;
use dfo_ui_world::poi::review::{HistoryState, ReviewState};
use dfo_ui_world::poi::uv::UvState;
use dfo_ui_world::town::sheet::TownState;
use dfo_ui_world::travel::pace::PaceState;
use dfo_ui_world::travel::paths::{JunctionSettings, SectionSource};
use dfo_ui_world::travel::popup::PopupState;
use dfo_ui_world::travel::view::ViewFrame;
use dfo_ui_world::wild::marks::AlertPoint;
use dfo_ui_world::wild::zone::{Legend, WildMask, ZoneInk, ZonePlace, ZoneWords};

/// One window's state.
pub type S<T> = Option<Box<T>>;

/// The dungeon sheet's plan, its floors, the floor the player is on and the player (plan x, y, yaw).
pub type DungeonSheet = (Plan, Vec<Floor>, i32, Option<(f64, f64, f64)>);

#[derive(Default)]
pub struct Feed {
    /// The icon picker's last pick for the spell maker: (pick count, icon). // pkg-panels-open
    pub maker_icon: Option<(u32, i32)>, // pkg-panels-open
    // dfo-ui-social
    pub chat: S<dyn ChatState>,
    pub social: S<dyn SocialState>,
    pub mail: S<dyn MailState>,
    pub party: S<dyn PartyHudState>,
    pub companions: S<dyn CompanionState>,
    pub notice: S<dyn NoticeState>,
    pub market: S<dyn MarketState>,
    pub seat: S<dyn SeatState>,
    pub broker: S<dyn BrokerState>,
    pub vendors: S<super::vendor_tab::VendorsFeed>, // pkg-panels-trade
    /// The post box's last answer (`/v1/post/box`) and the pieces read (`/v1/post/read`'s `data.post`).
    pub post_box: Option<serde_json::Value>,
    pub post_read: Vec<serde_json::Value>,
    /// What the season window reads past the clock (seasonBookModel's `boards`, `signedIn`); None offline.
    pub season: Option<serde_json::Value>,
    pub work: S<super::work_tab::WorkFeed>, // pkg-panels-trade
    pub stable: S<dyn HoldingsState>,
    pub family: S<dyn FamilyState>,
    pub account: S<dyn AccountState>,
    pub save: S<dyn SaveState>,
    pub credits: S<dyn CreditsState>,
    /// The character creation's step as the chargen session words it.
    pub chargen: Option<ChargenView>,
    /// The peers' name points this frame: projected heads, culled for walls and range (`namePoints`).
    pub names: Vec<NamePoint>,
    // dfo-ui-systems
    pub professions: S<dyn ProfState>,
    /// The gather act under the crosshair (the reticle), each frame.
    pub act: Option<ActView>,
    /// Toasts (text, keep) and a banner for the professions' HUD, taken once.
    pub prof_toasts: Vec<(String, bool)>,
    pub prof_banner: Option<String>,
    pub collections: S<dyn CollectionsState>,
    pub wardrobe: S<dyn WardrobeState>,
    pub reforge: S<dyn ReforgeState>,
    pub decor: S<dyn DecorState>,
    pub rest: S<dyn RestState>,
    pub bounty: S<dyn BountyState>,
    pub payday: Option<PaydayNotice>,
    pub questlines: S<dyn QlJournalState>,
    pub revenants: S<dyn RevenantsState>,
    /// The revenants' voice cards, taken once.
    pub voices: Vec<VoiceEvent>,
    pub fate: Option<Fate>,
    pub growth: S<dyn GrowthState>,
    /// The founding choice's options (chargen's `legacyModelScreen`) and whether the account is online.
    pub legacy: Option<(Vec<ModelOption>, bool)>,
    pub succession: Option<Succession>,
    // pkg-winrows-reach2
    /// The start's question's rows, while the starts host asks it (panels::start_choice).
    pub start_choice: Option<Vec<dfo_ui_frame::start_choice::StartOption>>,
    pub ketch: Option<(KetchView, bool)>,
    pub warden: Option<(WardenFight, f64)>,
    pub star_tracker: Option<StarTracker>,
    /// The combat feel's readout lines (`?perf=combat`, the gs host's), drawn in the top-left corner.
    pub combat_feel: Option<String>,
    pub star_master: Option<StarMaster>,
    pub remnant: Option<RemnantFight>,
    pub sd_title: Option<SdTitleCard>,
    /// The Super dungeon's marks card: the stone, its aspect and the trials.
    pub sd_marks: Option<(String, SdMark, Vec<SdMark>)>,
    // dfo-ui-world
    pub held: S<dyn HeldMapState>,
    /// The world sheet's ink (`InkModel` from MAPS, CLIMATE, POLITIC and WOODS) and the regions' names by index.
    pub ink: Option<InkModel>,
    pub region_names: Vec<String>,
    pub town: S<dyn TownState>,
    /// The town the player stands in (the app sets it from the place it loaded).
    pub town_map: Option<crate::places::TownMap>,
    /// pkg-screens: the Screenshots pane's gallery (shotsPane.js renderShotsPane's reads), None until read.
    pub shots: Option<dfo_ui_panes::shots::ShotsData>,
    /// pkg-screens: each kept shot's id and its thumbnail and full picture (PNG), read with `shots`.
    pub shot_pictures: crate::host::shots::ShotPictures,
    /// pkg-screens: the card table panel's model while seated (cardTableHud.js cardHudModel).
    pub card_hud: Option<dfo_arena::card::hud::HudModel>,
    /// The town panel under the compass (townPanelHost.js), None outside a settlement.
    pub town_panel: Option<dfo_ui_hud::town_panel::TownView>,
    /// The journal's quests as the map marks them (questLens's views) and the followed quest's id.
    pub quests: Vec<dfo_ui_marks::quest::QuestView>,
    pub tracked_quest: Option<String>,
    /// Each quest place's world pixel as the world resolves it (src/scenes/world.js `questPixel`, the held map's goto law): the
    /// rows `quest_map_marks`' `pixel_of` reads. A place the world cannot show has no row.
    pub find_pixels: Vec<(dfo_ui_marks::quest::Find, (i64, i64))>,
    /// The dungeon sheet: the revealed plan, the floors, the floor the player is on and the player (plan x, y, yaw).
    pub plan: Option<DungeonSheet>,
    /// The dungeon's automap sheet: the loaded level's rows and the world it reads each frame (the app's own).
    pub automap: Option<super::automap::AutomapFeed>,
    /// The player turned the solid dungeon map off (mapSkin.js dungeonMap3dOn: pref `dungeonMap3d`, on by default).
    pub dungeon_map_flat: bool,
    pub popup: S<dyn PopupState>,
    pub pace: S<dyn PaceState>,
    pub travel_view: Option<ViewFrame>,
    /// The fork a followed path stands at: the junction mini-map's frame.
    pub junction: Option<Junction>,
    pub chart: S<dyn EtherChartState>,
    pub wild: Option<WildFeed>,
    pub wild_marks: Vec<AlertPoint>,
    pub naval: S<dyn NavalHudState>,
    pub plunder: S<dyn PlunderState>,
    pub yard: S<dyn YardState>,
    pub fleet: S<dyn FleetState>,
    /// The carving each of my ships wears and the paint it takes, by her number (the Fleet ledger's `figurehead`, none 0;
    /// her livery's accent).
    pub fleet_carvings: std::collections::BTreeMap<String, (usize, i64)>,
    /// The plan of a ship's deck, while the Fleet page's Deck has it open (panels::deckplan).
    pub deck_plan: Option<super::deckplan::DeckPlanFeed>,
    pub gate_bar: Option<GateBar>,
    pub gate_ground: Option<GroundIn>,
    pub gate_title: Option<GateTitle>,
    pub gate_marks: Option<MarksCard>,
    /// The gate banner's words within GATE_BANNER_M of a gate (brass when the gate is the Elite's).
    pub gate_banner: Option<(String, bool)>,
    /// The veil's label and its fade.
    pub veil: Option<(String, f64)>,
    pub eg_board: S<dyn BoardState>,
    pub eg_start: S<dyn StartState>,
    pub eg_panel: Option<PanelModel>,
    pub eg_recap: Option<Recap>,
    pub eg_hud: Option<EgHud>,
    pub spire: Option<SpireHud>,
    pub eg_fall: Option<Fall>,
    pub firmament: S<dyn FirmamentState>,
    pub poi: S<dyn PoiEditorState>,
    pub library: S<dyn LibraryState>,
    pub review: S<dyn ReviewState>,
    pub history: S<dyn HistoryState>,
    pub uv: S<dyn UvState>,
    // dfo-ui-desk
    /// The bank's purchase window: ships (else houses) and its rows (`price_row`'s words, the model shown).
    pub bank: Option<(bool, Vec<dfo_ui_desk::bank::PurchaseRow>)>,
    pub item_maker: S<dyn ItemMakerState>,
    /// A peer's social menu: their name, socket id and what may be done with them.
    pub peer_menu: Option<(String, String, PeerActions)>,
    /// The spyglass held up: the card on the ship in the glass and the keys' names.
    pub glass: Option<(GlassModel, GlassKeys)>,
    pub lock: Option<super::desk::LockDoor>,
    pub wyrd: S<dyn WyrdState>,
    pub shipyard: S<dyn ShipyardState>,
    /// A peer's profile card: their socket id and what the world answered.
    pub profile_card: Option<(String, ProfileView)>,
    pub stats_card: Option<StatsView>,
    pub sky: S<dyn SkyState>,
    /// arenaGate.js atGate: outdoors near the Arena's Herald.
    pub at_arena_gate: bool,
    /// Each sworn revenant's sky by its id, and the id a companion's Stars chose (firmamentOver.js:revenantStarsOver).
    pub rvn_skies: Vec<(String, Box<dyn SkyState>)>,
    pub sky_pick: std::cell::RefCell<Option<String>>,
    /// The captain's stars: the sky, the captain's level and points, and the ledger's tree.
    pub captain: Option<dfo_ui_desk::captain::CaptainSkyData>,
    /// The Holdings tab's Captain page (captainPageHost.js `model`): crowns, marque, contracts, charts and the log.
    pub captain_page: Option<dfo_ui_panes::captain::CaptainModel>,
    pub pvp_kit: Option<PvpMenuView>,
    /// A witch's door is open: the coven's popup shows.
    pub coven: bool,
    /// pkg-dungeon-windows: the Arena window's board and the page its door names (arenaWindow.js).
    pub arena: Option<Box<super::arena::ArenaDoor>>,
    // dfo-ui-panes (the classic doors)
    /// The bank's ledger: the account, the purse and the loan as the window prints them.
    pub bank_ledger: Option<dfo_ui_panes::classic::bank::BankView>,
    /// The potion maker: the pack's ingredients and the cauldron, and the recipes the player knows.
    pub potion: Option<(dfo_ui_panes::classic::potion::PotionView, Vec<String>)>,
    /// The teleport popup's destination.
    pub teleport: Option<String>,
    /// The guild's ranks and powers as the reader's rank sees them.
    pub ranks: Option<dfo_ui_panes::cards::guild_ranks::RanksView>,
    /// The Skins card: the sets on offer and what is worn.
    pub skin_card: Option<(dfo_ui_panes::cards::skin::SkinSets, dfo_ui_panes::cards::skin::SkinWorn)>,
    /// The tutorials book: its pages, groups, the pages read and the popups switch.
    pub tutorials: Option<dfo_ui_panes::cards::tutorials::TutorialsView>,
    /// A house door's hand-over.
    pub home_door: Option<super::cards::HomeDoor>,
    /// The account read's answer (src/ui/accountFlow.js `readAccount`'s data): the shop's and the Aurum's cards.
    pub account_read: Option<serde_json::Value>,
    /// The relay keeps the gate lanes past the Bay (src/scenes/world.js `gateOmen.lanesOk()`).
    pub gate_lanes_ok: bool,
    // pkg-winrows-relayfeeds
    /// The relay's clock less the wall's, ms, once it is heard (world.js `_sharedOffsetMs`): the Timers window's clock.
    pub relay_offset_ms: Option<f64>,
    /// The Bay gate's kills heard about the relay's day (gateLink.js `fellAt`): `(day, at)`.
    pub gate_falls: Vec<(f64, f64)>,
    // pkg-winrows-chase2
    /// The Elite boards' door is handed (world.js timersSource `doors`: `egClient ? { board } : null`).
    pub board_door: bool,
    /// The Sky-Ketch station of the province stood in, while the relay keeps the stations past the Bay
    /// (ketchStanding.js `ketchStationsStanding() && ketchStationHere(pixel)`).
    pub ketch_here: Option<f64>,
    // pkg-winrows-chase2 end
    // dfo-ui-cards
    /// The transport window: what the player owns (and whether a ship is near).
    pub transport: Option<dfo_ui_cards::transport::Owned>,
    /// The saddle panel's data while the rider sits a horse or a cart (hosts/scenes3 `ride_frame`).
    pub saddle: Option<dfo_ui_enhanced::play::saddle::SaddleData>,
    /// A Yes/No (or OK) box the world asks.
    pub ask_box: Option<super::uicards::AskBox>,
    /// A timed act's wait window: its word and its seconds.
    pub wait: Option<(String, f64)>,
    // dfo-ui-hud
    /// The event board's plate this frame (the event board host's), None while it stands down.
    pub events: Option<crate::hosts::windows::event_board::Board>,
}

/// The wild zone map: the mask, its ink, the places named on it, the legend's switches and its words.
/// `TravelJunctionMap`'s inputs: the world pixel, the heading (DFU's eight direction bits), the marked place's map id,
/// the Travel Options' look, and the roads and places it reads.
pub struct Junction {
    pub at: (i64, i64),
    pub direction: u8,
    pub marked: i64,
    pub settings: JunctionSettings,
    pub roads: Box<dyn SectionSource>,
}

pub struct WildFeed {
    pub mask: WildMask,
    pub ink: ZoneInk,
    pub places: Vec<ZonePlace>,
    pub legend: Legend,
    pub words: Box<dyn ZoneWords>,
}

impl Feed {
    /// The sky the Stars window shows: the chosen revenant's, else the first sworn one's, else `sky`.
    // CLIENT-DECIDES: with no companion chosen yet (a sky opened from elsewhere) the first sworn one listed shows.
    pub fn sky_now(&self) -> Option<&dyn SkyState> {
        let pick = self.sky_pick.borrow();
        let chosen = self.rvn_skies.iter().find(|(id, _)| Some(id) == pick.as_ref()).or(self.rvn_skies.first());
        chosen.map(|(_, s)| s.as_ref()).or(self.sky.as_deref())
    }
}
