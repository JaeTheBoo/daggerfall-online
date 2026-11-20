//! Immersive Travel's carriages and ship captains: `src/systems/immersiveTravel.js` - the factions and the words
//! (IT_FACTIONS, IT_SERVICE_LABEL, IT_TEXT), the settings (readImmersiveTravelSettings), the carriage's laws
//! (isDestinationValid, borderingRegionIndex, isCapital, carriageRefusal, carriageLocationLarge, carriageTripCost),
//! the captain's (hasDock, nearDock, isPlayerInTownForShips, seafarerRefusal, seafarerLocationLarge,
//! seafarerDiscovered, seafarerTravelTime, seafarerTripCost), the maps' (itMapRefusal, itMapPaths) and the popups'
//! (itPopUpDefaults, playerPopUpRefusal, itTogglePress, itTrip).
//!
//! The mod's tables are dfo-sysa `immersive_travel_tables`. Its Init (faction and service registration, the driver's
//! face), immersiveTravelLoaded's latch and the service door are wiring. The region a pixel answers (MapsFile
//! GetPoliticIndex) and whether a capital stands on a pixel past the Bay (src/world/tamrielCapitals.js capitalOnPixel) are the
//! host's readers. A trip's fare is reckoned on the page and paid from the page's purse (CLIENT-DECIDES).

use dfo_sysa::immersive_travel_tables::{CAPITAL_MAP_IDS, DOCK_PIXEL_IDS, LARGE_DOCK_MAP_IDS};
use serde_json::Value;

/// The mod's settings key.
pub const IMMERSIVE_TRAVEL_VENDOR: &str = "immersive-travel";
/// `CARRIAGE_DRIVERS_FACTION_ID`, `SAILORS_FACTION_ID`.
pub const CARRIAGE_DRIVERS_FACTION_ID: f64 = 8642.0;
pub const SAILORS_FACTION_ID: f64 = 8643.0;
/// `IT_SERVICE_LABEL`.
pub const IT_SERVICE_LABEL: &str = "Fast Travel";

/// A custom faction's record (`IT_FACTIONS`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ItFaction {
    pub id: f64,
    pub parent: f64,
    pub kind: f64,
    pub name: &'static str,
    pub summon: f64,
    pub region: f64,
    pub power: f64,
    pub face: f64,
    pub race: f64,
    pub sgroup: f64,
    pub ggroup: f64,
}

/// `IT_FACTIONS`: Carriage Drivers, and the Sailors under them.
pub const IT_FACTIONS: [ItFaction; 2] = [
    ItFaction {
        id: CARRIAGE_DRIVERS_FACTION_ID,
        parent: 0.0,
        kind: 15.0,
        name: "Carriage Drivers",
        summon: -1.0,
        region: -1.0,
        power: 100.0,
        face: -1.0,
        race: -1.0,
        sgroup: 1.0,
        ggroup: 16.0,
    },
    ItFaction {
        id: SAILORS_FACTION_ID,
        parent: CARRIAGE_DRIVERS_FACTION_ID,
        kind: 15.0,
        name: "Sailors",
        summon: -1.0,
        region: -1.0,
        power: 100.0,
        face: -1.0,
        race: -1.0,
        sgroup: 1.0,
        ggroup: 16.0,
    },
];

/// `IT_TEXT`: the mod's words, by key.
pub const IT_TEXT: [(&str, &str); 10] = [
    ("capitalOnly", "To reach that location, you must travel to the capital of that region and take a carriage from there."),
    ("regionLocked", "This carriage won't travel outside the region. Find a carriage in the capital or travel by sea."),
    ("wrongType", "The driver won't take you to this type of location."),
    ("smallBoat", "This small boat will only take you to locations in the same region. Travel to a major port to find a larger ship."),
    ("noDock", "That location doesn't have a suitable dock."),
    ("mustTakeCarriage", "You must take a carriage to initiate fast travel. Carriage drivers are stationed outside the gates of large cities."),
    ("cannotTravelType", "You cannot travel to this type of location."),
    ("mustFindShip", "You must find a ship to initiate ship travel. Ship captains can be found on docks along the coast."),
    ("cannotDisableShip", "Cannot disable ship travel when travelling with a ship captain."),
    ("noInnsAtSea", "There are no inns in the middle of the sea."),
];

/// The words of a refusal's key, or None.
pub fn it_text(key: &str) -> Option<&'static str> {
    IT_TEXT.iter().find(|(k, _)| *k == key).map(|(_, t)| *t)
}

/// The destinations a driver takes the player to (`settings.allowed`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Allowed {
    pub cities: bool,
    pub covens: bool,
    pub dungeons: bool,
    pub graveyards: bool,
    pub farms: bool,
    pub hamlets: bool,
    /// Read by nothing (the mod's own bug: the homes read "Dungeons").
    pub homes: bool,
    pub temples: bool,
    pub taverns: bool,
    pub villages: bool,
}

/// The mod's settings (`readImmersiveTravelSettings`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ItSettings {
    pub enabled: bool,
    pub disable_normal_travel: bool,
    pub daily_carriage_fee: f64,
    pub clearer_map_dots: bool,
    pub draw_roads: bool,
    pub draw_tracks: bool,
    pub region_locked_carriages: bool,
    pub disable_ship_travel_outside_docks: bool,
    pub daily_ship_cost: f64,
    pub daily_captain_fee: f64,
    pub limited_range_in_small_docks: bool,
    pub show_larger_docks: bool,
    pub show_only_docks: bool,
    /// Basic Roads loaded (the map's roads and tracks need it).
    pub basic_roads: bool,
    pub allowed: Allowed,
}

/// `v | 0` of a setting's value.
fn int(v: &Value) -> f64 {
    f64::from(dfo_js::to_int32(dfo_items::js::to_number(Some(v))))
}

/// `readImmersiveTravelSettings(get)`: the eighteen keys through `get(vendor, key)`; a switch is on only when it is
/// `true`, a number is `| 0` of the value.
pub fn read_settings(get: &dyn Fn(&str, &str) -> Value) -> ItSettings {
    let v = |k: &str| get(IMMERSIVE_TRAVEL_VENDOR, k);
    let on = |k: &str| v(k) == Value::Bool(true);
    ItSettings {
        enabled: on("Enabled"),
        disable_normal_travel: on("General.DisableNormalTravel"),
        daily_carriage_fee: int(&v("General.DailyCarriageFee")),
        clearer_map_dots: on("General.ClearerMapDots"),
        draw_roads: on("General.DrawRoads"),
        draw_tracks: on("General.DrawTracks"),
        region_locked_carriages: on("General.RegionLockedCarriages"),
        disable_ship_travel_outside_docks: on("ShipTravel.DisableShipTravelOutsideDocks"),
        daily_ship_cost: int(&v("ShipTravel.DailyShipCost")),
        daily_captain_fee: int(&v("ShipTravel.DailyCaptainFee")),
        limited_range_in_small_docks: on("ShipTravel.LimitedRangeInSmallDocks"),
        show_larger_docks: on("ShipTravel.ShowLargerDocks"),
        show_only_docks: on("ShipTravel.ShowOnlyDocks"),
        basic_roads: get("roads-hazelnut", "Enabled") == Value::Bool(true),
        allowed: Allowed {
            cities: on("AllowedDestinations.Cities"),
            covens: on("AllowedDestinations.Covens"),
            dungeons: on("AllowedDestinations.Dungeons"),
            graveyards: on("AllowedDestinations.Graveyards"),
            farms: on("AllowedDestinations.Farms"),
            hamlets: on("AllowedDestinations.Hamlets"),
            homes: on("AllowedDestinations.Homes"),
            temples: on("AllowedDestinations.Temples"),
            taverns: on("AllowedDestinations.Taverns"),
            villages: on("AllowedDestinations.Villages"),
        },
    }
}

/// src/formats/mapsFile.js LOCATION_TYPES, by value.
mod lt {
    pub const TOWN_CITY: f64 = 0.0;
    pub const TOWN_HAMLET: f64 = 1.0;
    pub const TOWN_VILLAGE: f64 = 2.0;
    pub const HOME_FARMS: f64 = 3.0;
    pub const DUNGEON_LABYRINTH: f64 = 4.0;
    pub const RELIGION_TEMPLE: f64 = 5.0;
    pub const TAVERN: f64 = 6.0;
    pub const DUNGEON_KEEP: f64 = 7.0;
    pub const HOME_WEALTHY: f64 = 8.0;
    pub const RELIGION_CULT: f64 = 9.0;
    pub const DUNGEON_RUIN: f64 = 10.0;
    pub const HOME_POOR: f64 = 11.0;
    pub const GRAVEYARD: f64 = 12.0;
    pub const COVEN: f64 = 13.0;
    pub const HOME_YOUR_SHIPS: f64 = 14.0;
}

/// `isDestinationValid(locationType, allowed)`, branch for branch - the homes read "Dungeons", as the mod ships.
pub fn is_destination_valid(location_type: Option<f64>, allowed: &Allowed) -> bool {
    let Some(t) = location_type else { return false };
    let a = allowed;
    (t == lt::COVEN && a.covens)
        || ((t == lt::DUNGEON_KEEP || t == lt::DUNGEON_LABYRINTH || t == lt::DUNGEON_RUIN) && a.dungeons)
        || (t == lt::GRAVEYARD && a.graveyards)
        || (t == lt::HOME_FARMS && a.farms)
        || ((t == lt::HOME_POOR || t == lt::HOME_WEALTHY || t == lt::HOME_YOUR_SHIPS) && a.dungeons)
        || ((t == lt::RELIGION_CULT || t == lt::RELIGION_TEMPLE) && a.temples)
        || (t == lt::TAVERN && a.taverns)
        || (t == lt::TOWN_CITY && a.cities)
        || (t == lt::TOWN_HAMLET && a.hamlets)
        || (t == lt::TOWN_VILLAGE && a.villages)
}

/// `borderingRegionIndex(x, y, politicAt)`: the region of the first neighbour (the mod's order, (x, y+1) asked twice)
/// that answers one above 0 and not 31; -1 for none. `politic_at` is MapsFile GetPoliticIndex.
pub fn bordering_region_index(x: f64, y: f64, politic_at: &dyn Fn(f64, f64) -> f64) -> f64 {
    for (px, py) in [(x, y + 1.0), (x, y + 1.0), (x + 1.0, y), (x, y - 1.0), (x - 1.0, y)] {
        let r = f64::from(dfo_js::to_int32(politic_at(px, py))) - 128.0;
        if r == 31.0 {
            continue;
        }
        if r > 0.0 {
            return r;
        }
    }
    -1.0
}

/// MapsFile's pixel-id mask.
const PIXEL_MASK: i64 = 0xfffff;

/// The Bay pixel id a map id masks to; -1 for a zone hall's.
fn pixel_id_of(map_id: f64) -> i64 {
    if dfo_rulesc::systems::discovery::is_hall_map_id(map_id) {
        -1
    } else {
        i64::from(dfo_js::to_int32(map_id)) & PIXEL_MASK
    }
}

/// `isCapital(mapId)`: a capital table entry whose pixel id is the map id's.
pub fn is_capital(map_id: f64) -> bool {
    let here = pixel_id_of(map_id);
    CAPITAL_MAP_IDS.iter().any(|&c| i64::from(c) & PIXEL_MASK == here)
}

/// Where the player stands (PlayerGPS): the pixel, the location's map id, type and region.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Here {
    pub x: f64,
    pub y: f64,
    pub map_id: Option<f64>,
    pub location_type: Option<f64>,
    pub region_index: Option<f64>,
}

/// A destination on the map (its location summary).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Dest {
    pub location_type: Option<f64>,
    pub map_id: f64,
    pub region_index: Option<f64>,
    /// A town past the Bay says whether it is a capital; a Bay town's answer is the capitals' table.
    pub capital: Option<bool>,
}

/// The host's world readers: the region a pixel answers and whether a capital stands on a pixel past the Bay.
pub struct World<'a> {
    pub politic_at: &'a dyn Fn(f64, f64) -> f64,
    pub capital_on_pixel: &'a dyn Fn(f64, f64) -> bool,
}

fn is_int(x: f64) -> bool {
    x.is_finite() && x.fract() == 0.0
}

/// `carriageRefusal(settings, { here, dest, politicAt })`: None for a trip, or the refusal's key.
pub fn carriage_refusal(settings: &ItSettings, here: &Here, dest: &Dest, world: &World) -> Option<&'static str> {
    if !is_destination_valid(dest.location_type, &settings.allowed) {
        return Some("wrongType");
    }
    if !settings.region_locked_carriages {
        return None;
    }
    let border = bordering_region_index(here.x, here.y, world.politic_at);
    let from_capital = is_capital(here.map_id.unwrap_or(0.0))
        || (is_int(here.x)
            && is_int(here.y)
            && !dfo_travel::world::in_bay(here.x, here.y)
            && (world.capital_on_pixel)(here.x, here.y));
    if from_capital && dest.capital.unwrap_or_else(|| is_capital(dest.map_id)) {
        return None;
    }
    if Some(border) == dest.region_index {
        return None;
    }
    Some(if from_capital { "capitalOnly" } else { "regionLocked" })
}

/// `carriageLocationLarge(locationType, settings)`: a city or a hamlet, or every place with ClearerMapDots off.
pub fn carriage_location_large(location_type: Option<f64>, settings: Option<&ItSettings>) -> bool {
    location_type == Some(lt::TOWN_CITY)
        || location_type == Some(lt::TOWN_HAMLET)
        || !settings.is_some_and(|s| s.clearer_map_dots)
}

/// A trip's price: the inn nights' pieces and the whole fare.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TripCost {
    pub pieces_cost: f64,
    pub total_cost: f64,
}

/// The popup's three toggles.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PopUp {
    pub speed_cautious: bool,
    pub travel_ship: bool,
    pub sleep_mode_inn: bool,
}

/// What a carriage trip's price reads beside the toggles.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Fare {
    pub sleep_mode_inn: bool,
    pub has_ship: bool,
    pub travel_ship: bool,
    pub free_tavern_rooms: bool,
}

fn i32f(x: f64) -> f64 {
    f64::from(dfo_js::to_int32(x))
}

/// `carriageTripCost(minutes, oceanPixels, fare, settings)`: DFU's inn nights, the daily carriage fee for every whole
/// day off the ocean plus one, and on the ship toggle the ship (unless owned) and her captain for every sea day plus
/// one. Never below zero.
pub fn carriage_trip_cost(minutes: f64, ocean_pixels: f64, fare: Fare, settings: Option<&ItSettings>) -> TripCost {
    let hours = ((i32f(minutes) + 59.0) / 60.0).trunc();
    let ocean = i32f(ocean_pixels);
    let mut pieces_cost = 0.0;
    if fare.sleep_mode_inn && !fare.free_tavern_rooms {
        pieces_cost = 5.0 * ((hours - ocean) / 24.0).trunc();
        if pieces_cost < 0.0 {
            pieces_cost = 0.0;
        }
        pieces_cost += 5.0;
    }
    let fee = i32f(settings.map_or(0.0, |s| s.daily_carriage_fee));
    let mut total_cost = pieces_cost + fee * ((hours - ocean) / 24.0).trunc() + fee;
    if fare.travel_ship {
        let sea_days = (ocean / 24.0).trunc() + 1.0;
        if !fare.has_ship {
            total_cost += i32f(settings.map_or(0.0, |s| s.daily_ship_cost)) * sea_days;
        }
        total_cost += i32f(settings.map_or(0.0, |s| s.daily_captain_fee)) * sea_days;
    }
    if total_cost < 0.0 {
        total_cost = 0.0;
    }
    TripCost { pieces_cost, total_cost }
}

/// `hasDock(mapId)`: the masked id among the dock pixels.
pub fn has_dock(map_id: f64) -> bool {
    let id = pixel_id_of(map_id);
    DOCK_PIXEL_IDS.iter().any(|&d| i64::from(d) == id)
}

/// `nearDock(mapId)`: a dock on the place's pixel or one of its four neighbours. BAY-OWN: the mod keys docks as
/// MapsFile does (y * 1000 + x), so its neighbours are -1000, +1, +1000 and -1.
pub fn near_dock(map_id: f64) -> bool {
    let id = pixel_id_of(map_id) as f64;
    has_dock(id) || has_dock(id - 1000.0) || has_dock(id + 1.0) || has_dock(id + 1000.0) || has_dock(id - 1.0)
}

/// `isPlayerInTownForShips(gps)`: in a city or a hamlet, in one of the large docks, or in region 31.
pub fn is_player_in_town_for_ships(gps: &Here) -> bool {
    if gps.location_type == Some(lt::TOWN_CITY) || gps.location_type == Some(lt::TOWN_HAMLET) {
        return true;
    }
    let here = pixel_id_of(gps.map_id.unwrap_or(f64::NAN));
    if LARGE_DOCK_MAP_IDS.iter().any(|&d| i64::from(d) & PIXEL_MASK == here) {
        return true;
    }
    gps.region_index == Some(31.0)
}

/// `seafarerRefusal(settings, { here, gps, dest, politicAt })`: None for a voyage, or the refusal's key.
pub fn seafarer_refusal(settings: &ItSettings, here: &Here, dest: &Dest, world: &World) -> Option<&'static str> {
    if !near_dock(dest.map_id) {
        return Some("noDock");
    }
    if !settings.limited_range_in_small_docks || is_player_in_town_for_ships(here) {
        return None;
    }
    let border = bordering_region_index(here.x, here.y, world.politic_at);
    if Some(border) == dest.region_index || border == -1.0 {
        return None;
    }
    Some("smallBoat")
}

/// `seafarerLocationLarge(summary, settings)`: with ShowLargerDocks a place by a dock, else the carriage map's.
pub fn seafarer_location_large(map_id: f64, location_type: Option<f64>, settings: Option<&ItSettings>) -> bool {
    if settings.is_some_and(|s| s.show_larger_docks) {
        near_dock(map_id)
    } else {
        carriage_location_large(location_type, settings)
    }
}

/// `seafarerDiscovered(summary, discovered, settings)`: the map's answer, and with ShowOnlyDocks only a place by a
/// dock (`id` the summary's pixel id, else its map id).
pub fn seafarer_discovered(id: f64, discovered: bool, settings: Option<&ItSettings>) -> bool {
    discovered && (!settings.is_some_and(|s| s.show_only_docks) || near_dock(id))
}

/// `seafarerTravelTime(start, end, { speedCautious })`: 51 minutes a pixel step, halved when reckless; no ocean
/// pixels counted. Answers (minutes, oceanPixels).
pub fn seafarer_travel_time(start: (f64, f64), end: (f64, f64), speed_cautious: bool) -> (f64, f64) {
    let dx = (i32f(end.0) - i32f(start.0)).abs();
    let dy = (i32f(end.1) - i32f(start.1)).abs();
    let mut minutes = 51.0 * dx.max(dy);
    if !speed_cautious {
        minutes = f64::from(dfo_js::to_int32(minutes) >> 1);
    }
    (minutes, 0.0)
}

/// `seafarerTripCost(minutes, { hasShip }, settings)`: the ship (unless owned) and her captain, each by the day plus
/// one.
pub fn seafarer_trip_cost(minutes: f64, has_ship: bool, settings: Option<&ItSettings>) -> TripCost {
    let days = (((i32f(minutes) + 59.0) / 60.0).trunc() / 24.0).trunc() + 1.0;
    let mut total_cost = 0.0;
    if !has_ship {
        total_cost += i32f(settings.map_or(0.0, |s| s.daily_ship_cost)) * days;
    }
    total_cost += i32f(settings.map_or(0.0, |s| s.daily_captain_fee)) * days;
    if total_cost < 0.0 {
        total_cost = 0.0;
    }
    TripCost { pieces_cost: 0.0, total_cost }
}

/// The mod's popups (`IT_POPUP`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItPopUp {
    /// A driver's map.
    Carriage,
    /// A captain's map.
    Seafarer,
    /// The player's own map, with DisableNormalTravel on.
    Player,
}

/// `itMapRefusal(kind, settings, { here, summary, politicAt })`: the one question both map skins ask.
pub fn it_map_refusal(
    kind: ItPopUp,
    settings: &ItSettings,
    here: &Here,
    dest: &Dest,
    world: &World,
) -> Option<&'static str> {
    if kind == ItPopUp::Seafarer {
        seafarer_refusal(settings, here, dest, world)
    } else {
        carriage_refusal(settings, here, dest, world)
    }
}

/// `itMapPaths(settings)`: roads, tracks, rivers, streams - the first two only with Basic Roads and their switch.
pub fn it_map_paths(settings: Option<&ItSettings>) -> [bool; 4] {
    let s = settings.copied().unwrap_or_default();
    [s.basic_roads && s.draw_roads, s.basic_roads && s.draw_tracks, false, false]
}

/// `itPopUpDefaults(kind, settings)`.
pub fn it_pop_up_defaults(kind: ItPopUp, settings: Option<&ItSettings>) -> PopUp {
    if kind == ItPopUp::Seafarer {
        return PopUp { speed_cautious: true, travel_ship: true, sleep_mode_inn: false };
    }
    PopUp {
        speed_cautious: true,
        travel_ship: !settings.is_some_and(|s| s.disable_ship_travel_outside_docks),
        sleep_mode_inn: true,
    }
}

/// `playerPopUpRefusal(settings, destLocationType)`: on DisableNormalTravel, take a carriage or no one goes; None
/// for no refusal (or no location summary).
pub fn player_pop_up_refusal(settings: Option<&ItSettings>, dest_location_type: Option<f64>) -> Option<&'static str> {
    let s = settings.filter(|s| s.enabled && s.disable_normal_travel)?;
    dest_location_type?;
    Some(if is_destination_valid(dest_location_type, &s.allowed) { "mustTakeCarriage" } else { "cannotTravelType" })
}

/// A press on the popup's toggles (`itTogglePress`'s `press` and its options).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    /// A transport button: true the ship row.
    TransportClick { ship: bool },
    /// The transport wheel or its hotkey.
    TransportToggle,
    /// A sleep button: true the inn row.
    SleepClick { inn: bool },
    /// The sleep wheel (over the camp-out button or not) or its hotkey.
    SleepToggle { camp_out_button: bool },
    /// The speed pair: the base's alone.
    Speed,
}

/// `itTogglePress(kind, st, settings, press, opts)`: the toggles under the mod's overrides; mutates `st` and answers
/// the refusal's key, or None.
pub fn it_toggle_press(
    kind: ItPopUp,
    st: &mut PopUp,
    settings: Option<&ItSettings>,
    press: Press,
) -> Option<&'static str> {
    let disable_ship = settings.is_some_and(|s| s.disable_ship_travel_outside_docks);
    let transport = matches!(press, Press::TransportClick { .. } | Press::TransportToggle);
    let sleep = matches!(press, Press::SleepClick { .. } | Press::SleepToggle { .. });
    if !transport && !sleep {
        return None;
    }
    if kind == ItPopUp::Seafarer {
        if transport && st.travel_ship {
            return Some("cannotDisableShip");
        }
        if sleep && !st.sleep_mode_inn {
            return Some("noInnsAtSea");
        }
    } else if transport {
        if !st.travel_ship && disable_ship {
            return Some("mustFindShip");
        }
    } else {
        let camp = match press {
            Press::SleepClick { inn } => !inn,
            Press::SleepToggle { camp_out_button } => camp_out_button,
            _ => false,
        };
        if camp && disable_ship {
            st.travel_ship = false;
        }
    }
    match press {
        Press::TransportClick { ship } => st.travel_ship = ship,
        Press::TransportToggle => st.travel_ship = !st.travel_ship,
        Press::SleepClick { inn } => st.sleep_mode_inn = inn,
        Press::SleepToggle { .. } => st.sleep_mode_inn = !st.sleep_mode_inn,
        Press::Speed => {}
    }
    None
}

/// A trip an IT popup bills (`itTrip`'s answer).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ItTrip {
    pub minutes: f64,
    pub ocean_pixels: f64,
    pub cost: TripCost,
}

/// `itTrip(kind, settings, ...)`: the travel time (`travel_time` is DFU's calculateTravelTime for a carriage, as the
/// host answers (minutes, oceanPixels); the captain's own for a voyage), the guild's blessing folded in by
/// `guild_fast_travel`, and the mod's fare.
#[allow(clippy::too_many_arguments)]
pub fn it_trip(
    kind: ItPopUp,
    settings: Option<&ItSettings>,
    start: (f64, f64),
    end: (f64, f64),
    opts: PopUp,
    has_ship: bool,
    free_tavern_rooms: bool,
    travel_time: &dyn Fn() -> (f64, f64),
    guild_fast_travel: &dyn Fn(f64) -> f64,
) -> ItTrip {
    let (minutes, ocean_pixels) =
        if kind == ItPopUp::Seafarer { seafarer_travel_time(start, end, opts.speed_cautious) } else { travel_time() };
    let minutes = guild_fast_travel(minutes);
    let cost = if kind == ItPopUp::Seafarer {
        seafarer_trip_cost(minutes, has_ship, settings)
    } else {
        carriage_trip_cost(
            minutes,
            ocean_pixels,
            Fare { sleep_mode_inn: opts.sleep_mode_inn, has_ship, travel_ship: opts.travel_ship, free_tavern_rooms },
            settings,
        )
    };
    ItTrip { minutes, ocean_pixels, cost }
}
