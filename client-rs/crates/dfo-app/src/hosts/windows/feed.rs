//! The rows the window hosts read that no [`dfo_intent::WorldSource`] method carries yet: a reader of the same shape,
//! every method None or empty by default, so a host stands with nothing fed and shows nothing. A source that hears
//! the relay and the account fills what it can (the online driver's seam: each method names the JS it stands for).

use serde_json::Value;

/// The world's answer to a host's press ([`super::ask`]): the press as it was sent and the reply the JS's promise
/// resolved to (`{ ok, error, data }`, the account's or the realm's shape).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Answer {
    pub screen: String,
    pub verb: String,
    pub args: Vec<String>,
    pub reply: Value,
}

/// The town the player stands in, as the MAPS location names it (src/scenes/townPanelHost.js `panelTownOf`'s `loc`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TownHere {
    pub map_id: f64,
    pub location_type: i64,
    pub name: String,
    pub px: i32,
    pub py: i32,
    /// The capital it is a district of (`loc.capital.k`), with the capital's name and centre pixel
    /// (`capitalCentrePixel(k)`), if any.
    pub capital: Option<(usize, String, i32, i32)>,
}

/// A party mate as the social book holds them (src/scenes/mentorHost.js `social.others()`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mate {
    pub acct: String,
    pub online: bool,
    /// The character's level (`p.cl`), if the relay said it.
    pub level: Option<i64>,
}

/// A peer standing near (`deps.near()`): its account and its feet, if it stands in this scene.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Near {
    pub acct: String,
    pub feet: Option<[f64; 3]>,
}

/// The realm session the door token watches (src/scenes/doorTokenHost.js `session()`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RoomSession {
    pub url: String,
    pub room: String,
    pub terminal: bool,
    pub superseded: bool,
}

/// What the window hosts read beside the world source.
pub trait WindowRows {
    /// The answers to this page's presses since the last frame, oldest first.
    fn answers(&self) -> Vec<Answer> {
        Vec::new()
    }
    /// The town the player stands in (MAPS's location at the player's pixel), or None.
    fn town_here(&self) -> Option<TownHere> {
        None
    }
    /// A town's shown name by its map id (`_townOfMapId.get(map).name`, the town book's renames over MAPS's).
    fn town_name(&self, _map_id: f64) -> Option<String> {
        None
    }
    /// The town panel's lines for a town (`host.panelLines(mapId)`: its seat, its prosperity, its chapters).
    fn panel_lines(&self, _map_id: f64) -> Vec<String> {
        Vec::new()
    }
    /// The notices not yet read on a town's board (`host.unseen(mapId)`).
    fn unseen(&self, _map_id: f64) -> u32 {
        0
    }
    /// The party (`social.party`) and its other members, None out of a party.
    fn party(&self) -> Option<Vec<Mate>> {
        None
    }
    /// The peers near (`deps.near()`).
    fn near(&self) -> Vec<Near> {
        Vec::new()
    }
    // shortcut: read by hosts still waiting on their items (allowed in mod.rs); drop it when they are routed.
    /// The player is in a fight (`deps.fighting()`).
    #[allow(dead_code)]
    fn fighting(&self) -> bool {
        false
    }
    /// The realm session as it stands, None with none.
    fn session(&self) -> Option<RoomSession> {
        None
    }
    /// The nearest exit door's distance, metres (`exitDistance()`), None with no door in this place.
    fn exit_distance(&self) -> Option<f64> {
        None
    }
    /// The professions book is open and the marks book not shut (`vendorMarketOpen`'s two books).
    #[allow(dead_code)]
    fn market_open(&self) -> bool {
        false
    }
    /// A market good's name (`marketGoods.goodName(it)`).
    #[allow(dead_code)]
    fn good_name(&self, _item: &Value) -> Option<String> {
        None
    }
    /// The realm's locked pieces just heard (`session.onPiecesLocked`): each found piece's long name and the count of
    /// keys no carried piece answers.
    fn pieces_locked(&self) -> Option<(Vec<String>, usize)> {
        None
    }
    /// The trade hold heard (`session.onTradeHeld`): the notice the hold's change says, if it says one.
    fn trade_held(&self) -> Option<String> {
        None
    }
    /// The Roll tracker's words since the last frame (src/net/npcRollTracker.js's hooks).
    fn roll_words(&self) -> Vec<RollWord> {
        Vec::new()
    }
    /// The twenty-two of the Roll the character belongs to by its active book (`rollMembershipsOf(entity)`).
    fn roll_memberships(&self) -> Vec<i64> {
        Vec::new()
    }
    /// The character is loaded and stands in the world (src/scenes/homesBootHost.js `loaded() && stands()`).
    fn character_stands(&self) -> bool {
        false
    }
    /// The parked wagon's anchor (wire x, z), None with no wagon parked (`anchorOf()`).
    fn wagon_anchor(&self) -> Option<[f64; 2]> {
        None
    }
    /// The relay's word that a park was thrown (`onParkYeet`): `{ k, at, from, to }`.
    fn park_yeets(&self) -> Vec<Value> {
        Vec::new()
    }
    /// A watch's stop the law says is due here and seen (src/scenes/standingHost.js `frame`'s checks).
    fn challenge(&self) -> Option<super::standing::Challenge> {
        None
    }
    /// The page is online (`online()`).
    fn online(&self) -> bool {
        false
    }
    /// The potion maker's door at the profession's station (`potionMakerDoor`), None offline.
    fn potion_door(&self) -> Option<super::potion::Door> {
        None
    }
    /// The recipe the classic law found in the cauldron (`result`), None with none.
    fn potion_mix(&self) -> Option<String> {
        None
    }
    /// The cauldron's units, as the maker holds them.
    fn cauldron(&self) -> Vec<super::potion::Unit> {
        Vec::new()
    }
    /// A crafting writ the Work tab holds by its id, with the craft book and the pack's items it is read against.
    fn writ(&self, _id: &str) -> Option<(dfo_economy::craft_writ::CraftBook, Vec<Value>, super::craft_writ::Writ)> {
        None
    }
    /// The port towns near map pixel (x, y) (`navalHarbourNear`).
    fn port_towns(&self, _x: i32, _y: i32) -> Vec<super::harbour::PortTown> {
        Vec::new()
    }
    /// The boot's place in the sign-in line (src/scenes/realmHomeHost.js `onLine`): None out of it, 0 in it with no
    /// place told.
    fn sign_in_line(&self) -> Option<i64> {
        None
    }
    /// The event board's source (src/scenes/world.js `timersSource`): `{ now, pixel, gate, serpent, sd, stars, elite,
    /// raids, region, ... }` as the JS hands it, None offline or before the relay's clock is heard.
    fn event_source(&self) -> Option<Value> {
        None
    }
    /// The events' lines waiting for the board this frame (src/systems/eventNotices.js `takeEventNotices`), taken.
    fn event_lines(&self) -> Vec<dfo_events::board::notices::Notice> {
        Vec::new()
    }
    // pkg-winrows-step
    /// The hosts' events heard since the last frame, oldest first ([`HostWord`]), taken.
    fn host_words(&self) -> Vec<HostWord> {
        Vec::new()
    }
    /// The town the player stands in for the town economy's witness (src/scenes/townEconHost.js `witness`):
    /// (map id, location type, pixel x, pixel y), None out of a town.
    fn econ_town(&self) -> Option<(f64, f64, i32, i32)> {
        self.town_here().map(|t| (t.map_id, t.location_type as f64, t.px, t.py))
    }
    // pkg-winrows-naval
    /// world.js `_insideSpawn`'s pixel: the dungeon I stand in, None elsewhere.
    fn dungeon_pixel(&self) -> Option<(i32, i32)> {
        None
    }
    // pkg-winrows-econroute
    /// townEconHost.js witness `locAt(px, py)`: the town's (region, location index), None when the map is not read.
    fn econ_place(&self, _map_id: f64) -> Option<(f64, f64)> {
        None
    }
    /// townEconHost.js `towns.me`: the signed-in account (`storedSession().id`), None before sign-in.
    fn econ_me(&self) -> Option<String> {
        None
    }
    /// townEconHost.js `relayNowS`: the relay's clock, whole seconds, None before it is heard.
    fn econ_relay_now_s(&self) -> Option<f64> {
        None
    }
    /// world.js legacyDeps `here()` (legacyHere): `{ pixel, region, mode, loc, mapId }`, None unread.
    fn legacy_here(&self) -> Option<Value> {
        None
    }
    /// world.js legacyDeps `gold()` (legacyGold): the one played's purse.
    fn legacy_gold(&self) -> Option<f64> {
        None
    }
    /// world.js legacyDeps `killer()`: who struck the one played down.
    fn legacy_killer(&self) -> Option<String> {
        None
    }
    // pkg-winrows-econroute end
    // pkg-winrows-legacy
    /// src/scenes/legacyHost.js `deps.on()`: Project Legacy runs for the one played (chargen done).
    fn legacy_on(&self) -> bool {
        false
    }
    /// src/scenes/legacyHost.js `adopt`: the line read at a load (the store's copy, the save's, the character), taken.
    fn legacy_line(&self) -> Option<LegacyLine> {
        None
    }
    /// src/scenes/legacyHost.js `legacySettings()`: the player's legacy settings.
    fn legacy_settings(&self) -> Option<Value> {
        None
    }
    /// src/scenes/legacyRemainsStand.js `feetOf(place)`: a remains row's place stood in the pool now.
    fn legacy_feet(&self, _place: &Value) -> Option<[f64; 3]> {
        None
    }
    // pkg-winrows-drive
    /// The moments a JS host calls one of its rules, heard since the last frame ([`DriveWord`]), taken.
    fn drive_words(&self) -> Vec<DriveWord> {
        Vec::new()
    }
    // pkg-winrows-legacy2
    /// src/scenes/legacyHost.js `deps.town(deps.here())`: the town stood in as a seat row (`{ loc, region, mapId }`).
    fn legacy_town(&self) -> Option<Value> {
        None
    }
    /// src/scenes/legacyHost.js `deps.own()`, `deps.now()`, `deps.sky?.() ?? deps.now()`: the one played's own minutes,
    /// the world's, the town's.
    fn legacy_clock(&self) -> Option<LegacyClock> {
        None
    }
    /// src/scenes/legacyHost.js `deps.entity`: the one played as the save holds them (`chargenDone`, `characterId`,
    /// `items`, `legacyChoice`, `legacyBlessings`).
    fn legacy_entity(&self) -> Option<Value> {
        None
    }
    /// src/scenes/legacyHost.js `carriedNow()`: every item in the one played's keeping (pack, wagon, bag).
    fn legacy_carried(&self) -> Vec<Value> {
        Vec::new()
    }
    /// src/scenes/legacyHost.js `deps.atPlace(place)`: the one played stands where a remains row lies.
    fn legacy_at_place(&self, _place: &Value) -> bool {
        false
    }
    /// src/scenes/legacyHost.js `deps.atRest()`: the one played stands in a temple or a graveyard.
    fn legacy_at_rest(&self) -> bool {
        false
    }
    /// src/scenes/legacyHost.js `deps.templeOf()`: the map id of the temple stood in, None out of one.
    fn legacy_temple(&self) -> Option<f64> {
        None
    }
    /// src/scenes/legacyHost.js `deps.residentNow(rid)`: the census's resident today (`{ race, face }`).
    fn legacy_resident_now(&self, _rid: &str) -> Option<Value> {
        None
    }
}

// pkg-winrows-legacy2
/// The legacy host's three clocks (src/scenes/legacyHost.js `deps.own`, `deps.now`, `deps.sky`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LegacyClock {
    pub own: f64,
    pub now: f64,
    pub sky: f64,
}

// shortcut: the Roll's words are read by the waiting roll notice host; drop it when that host is fed.
/// A Roll tracker word (src/scenes/rollNoticeHost.js rollNoticeDoors' four hooks).
#[allow(dead_code)]
#[derive(Clone, Debug, PartialEq)]
pub enum RollWord {
    Capped(Vec<i64>),
    Standing {
        changes: Vec<dfo_ui_social::roll_notice::StandingMove>,
        first: bool,
    },
    /// The factions whose day's room a gain hit, each with what is now owed it (`standingOwedOf(f)`).
    Ceiling(Vec<(i64, i64)>),
    Full(Vec<i64>),
}

/// The reader that has heard nothing: every host stands and shows nothing.
pub struct NoRows;

impl WindowRows for NoRows {}

// pkg-winrows-step
/// A host's event heard since the last frame, for a host the JS wires to an event rather than the frame
/// (src/scenes/*Host.js: each variant names the hook it stands for).
#[derive(Clone, Debug)]
pub enum HostWord {
    /// src/scenes/bootStartHost.js `reach`: no way past the Bay was found.
    BootUnreached,
    /// src/scenes/lockpickHost.js `begin`: a lock met in Steal mode, with the pack and the picker's live stats.
    LockMet {
        items: Vec<dfo_items::Item>,
        level: f64,
        skill: f64,
        agility: f64,
        ask: dfo_trades::lockpick::host::LockAsk,
        gentle: bool,
    },
    /// src/scenes/lockpickHost.js `onAnswer`: the window's `break` or `open`.
    LockAnswer { items: Vec<dfo_items::Item>, answer: String },
    /// src/scenes/marketPiecesHost.js: a piece arrived (its name, at home or in the pack).
    PieceArrived { name: String, home: bool },
    /// src/scenes/orderHouseHost.js: a hold's answer, and whether the deed is the record's.
    OrderHeld { reply: Value, lent: bool },
    /// src/scenes/vendorHost.js `openHomeVendorWindow`: a trader pressed in its home.
    VendorHome { vendor: String, own: bool, owner: String },
    /// src/scenes/vendorHost.js: a stall's stock read.
    VendorStocked(Value),
    /// src/scenes/potionMakerHost.js: the maker opened at a station.
    PotionOpen,
    /// src/scenes/stationFeeHost.js `createStationFees` press: a station's work begun.
    StationWork { through_home: bool, station: String, fee: f64, free_room: Option<(f64, f64)> },
    /// src/scenes/foeTraitsHost.js `readTraitWire`: a foe's trait wire.
    FoeWire { key: String, name: String, wire: Value },
    /// src/scenes/foeTraitsHost.js `hostLordTraits`: a raid lord met.
    LordMet { name: String, words: Vec<String> },
    /// A foe gone from the room.
    FoeGone(String),
    /// src/scenes/zoneHallsHost.js: the day's halls the world said.
    HallsHeard { day: f64, halls: Vec<dfo_arena::wild::halls::WildHall> },
    /// src/scenes/regionChaseHost.js `hear`: a traveller's region frame, at the player's map pixel.
    ChaseFrame { from: String, frame: Value, me: Option<(f64, f64)>, hidden: bool },
    /// src/scenes/regionChaseHost.js `room`: a room's travellers read whole.
    ChaseRoom { list: Vec<(String, Value, f64)>, me: Option<(f64, f64)> },
    /// src/scenes/townEconHost.js `command`: a `/town` line typed, with the region stood in.
    TownCommand { text: String, region: Option<i64> },
}

// pkg-winrows-legacy
/// The line as a load reads it (src/scenes/legacyHost.js `mergeFamily(stored, saved, cid)`'s three).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LegacyLine {
    pub stored: Option<Value>,
    pub saved: Option<Value>,
    pub cid: Option<String>,
}

// pkg-winrows-drive
/// A moment the JS host calls one of its rules, with what the rule reads (src/scenes/*Host.js: each variant names the
/// call it stands for). The world hands these in as the JS host's caller would call it.
#[derive(Clone, Debug)]
pub enum DriveWord {
    /// src/scenes/atlasHost.js `check`: the registry's places checked against the blocks this client serves
    /// (`locations` the location each place stands, by map id).
    AtlasCheck { places: Vec<Value>, served: Vec<String>, locations: Vec<(f64, Value)> },
    /// src/scenes/orderHouseHost.js -> knightlyGifts.js `claimHouse`: the order's house gift claimed off a membership.
    ClaimHouse(dfo_sysa::knightly_gifts::Membership),
    /// src/scenes/zoneHallsHost.js `picks`: the day's halls picked over the zone's mask (`taken` the pixels not free).
    HallsPick { mask: dfo_arena::wild::mask::WildMask, taken: Vec<(f64, f64)>, day: f64, pool_max: usize },
    /// src/scenes/zoneHallsHost.js `stand`: a hall's dungeon stood off its template.
    HallStand { template: Value, salt: f64, px: f64, py: f64, place: Value, map_id: Option<f64> },
    /// src/scenes/spawnGroundHost.js `_spawnCloneAt`: a pixel's spawn cloned off the location index.
    SpawnAt { locations: Vec<Value>, main: Vec<f64>, salt: f64, px: f64, py: f64, place: Value },
    /// src/scenes/startsHost.js `begin`: the chosen start begun, with what the world reported on the way.
    StartBegin { chosen: Option<String>, param: Option<String>, world: dfo_rulesk::starts_begin::BeginWorld },
    /// src/scenes/startsHost.js `writ`, `resumesAt`, `lairOpen`, `restored`: asked of the quest machine's rows at a
    /// town (name, region), a pixel and a map id.
    StartQuests {
        town: (String, String),
        px: (f64, f64),
        map_id: u32,
        quests: Vec<super::starts::QuestView>,
        story: (bool, usize),
        game_start: Vec<String>,
    },
    /// src/scenes/homesBootHost.js -> onlineHomes.js `holdRealmDeeds`: the realm's houses held (`stood` the
    /// buildings standing, `layouts` the map's layout keys).
    HoldDeeds { houses: Value, stood: Vec<Value>, layouts: Vec<(f64, String)> },
    /// src/scenes/foeTraitsHost.js: a lord met by its trait mask.
    FoeMask { name: String, mask: f64, leader: bool, colossus: bool },
    /// src/scenes/bootStartHost.js `farPixelOf`: the far start's pixel off the registry, the countries and the isles.
    FarPixel {
        places: Option<Vec<dfo_rulesj::boot_start::FarPlace>>,
        countries: Vec<(i64, (i64, i64))>,
        isles: Vec<(i64, (i64, i64))>,
    },
    /// src/scenes/wagon/wagonWardenHost.js `wardenTownIn`: the town under a scene point (`origins` each built
    /// pixel's scene origin).
    WardenAt {
        built: Vec<dfo_rulesj::warden_town::BuiltPixel>,
        origins: Vec<((i64, i64), [f64; 3])>,
        size: f64,
        x: f64,
        z: f64,
    },
    /// src/scenes/mentorHost.js `frame` -> mentorMode.js `refreshMentor`: my mentor profile now (`{ level,
    /// worldLevel, realLevel, powerScale }`, None for none).
    MentorProfile(Option<Value>),
    // pkg-winrows-reach2
    /// src/ui/startChoice.js: the start's question asked of a new character of `race` (the starts host's page).
    StartAsk { race: String },
}
