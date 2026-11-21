//! `src/systems/buildingLocks.js`: when a building's door is open (RMBLayout's hours, DaggerfallInterior.cs). Online,
//! the shops, guild halls, bank, library and palace stand open past their classic hours on a night shift.

/// `BUILDING_TYPES` the hours read.
pub mod types {
    pub const NONE: f64 = -1.0;
    pub const ALCHEMIST: f64 = 0.0;
    pub const ARMORER: f64 = 2.0;
    pub const BANK: f64 = 3.0;
    pub const BOOKSELLER: f64 = 5.0;
    pub const CLOTHING_STORE: f64 = 6.0;
    pub const FURNITURE_STORE: f64 = 7.0;
    pub const GEM_STORE: f64 = 8.0;
    pub const GENERAL_STORE: f64 = 9.0;
    pub const LIBRARY: f64 = 10.0;
    pub const GUILD_HALL: f64 = 11.0;
    pub const PAWN_SHOP: f64 = 12.0;
    pub const WEAPON_SMITH: f64 = 13.0;
    pub const PALACE: f64 = 16.0;
    pub const HOUSE1: f64 = 17.0;
    pub const HOUSE2: f64 = 18.0;
    pub const HOUSE4: f64 = 20.0;
    pub const SHIP: f64 = 24.0;
}
use types::*;

/// `src/systems/holidays.js` HOLIDAYS.Suns_Rest: the shops shut.
pub const SUNS_REST: f64 = 31.0;

/// `OPEN_HOURS` and `CLOSE_HOURS`, by building type.
pub const OPEN_HOURS: [f64; 25] =
    [7., 8., 9., 8., 0., 9., 10., 10., 9., 6., 9., 11., 9., 9., 0., 0., 10., 0., 6., 6., 6., 6., 6., 6., 0.];
pub const CLOSE_HOURS: [f64; 25] = [
    22., 16., 19., 15., 25., 21., 19., 20., 18., 23., 23., 23., 20., 20., 25., 25., 16., 0., 18., 18., 18., 18., 18.,
    18., 25.,
];

fn hours_of(table: &[f64; 25], t: f64) -> Option<f64> {
    (crate::js::is_integer(t) && (0.0..25.0).contains(&t)).then(|| table[t as usize])
}

/// `src/systems/shopStock.js` isShop.
pub fn is_shop(t: f64) -> bool {
    [ALCHEMIST, ARMORER, BOOKSELLER, CLOTHING_STORE, FURNITURE_STORE, GEM_STORE, GENERAL_STORE, PAWN_SHOP, WEAPON_SMITH]
        .contains(&t)
}

/// `buildingLockValue(quality)`.
pub fn building_lock_value(quality: f64) -> f64 {
    (quality / 2.0).trunc()
}

/// `onlineReliefBuilding(type)`.
pub fn online_relief_building(t: f64) -> bool {
    is_shop(t) || t == GUILD_HALL || t == BANK || t == LIBRARY || t == PALACE
}

/// `classicBuildingOpen(type, hour)`.
pub fn classic_building_open(t: f64, hour: f64) -> bool {
    hours_of(&OPEN_HOURS, t).unwrap_or(0.0) <= hour && hours_of(&CLOSE_HOURS, t).unwrap_or(25.0) > hour
}

/// Who keeps a relieved building's counter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Staffing {
    Closed,
    Classic,
    OnlineShift,
}

/// What `buildingHoursState` answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HoursState {
    pub open: bool,
    pub classic_open: bool,
    /// None for a building no shift keeps.
    pub staffing: Option<Staffing>,
}

/// `buildingHoursState(type, { hour, holidayId, online })`.
pub fn building_hours_state(t: f64, hour: f64, holiday_id: f64, online: bool) -> HoursState {
    let shop = is_shop(t);
    let relieved = online_relief_building(t);
    let holiday_closed = shop && holiday_id == SUNS_REST;
    let classic_open = classic_building_open(t, hour) && !holiday_closed;
    if relieved && online && !classic_open {
        return HoursState { open: true, classic_open: false, staffing: Some(Staffing::OnlineShift) };
    }
    HoursState {
        open: classic_open,
        classic_open,
        staffing: relieved.then_some(if classic_open { Staffing::Classic } else { Staffing::Closed }),
    }
}

/// `isBuildingOpen(type, hour, { online })` (no holiday).
pub fn is_building_open(t: f64, hour: f64, online: bool) -> bool {
    building_hours_state(t, hour, -1.0, online).open
}

/// The building and what the door asks of the world.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DoorAsk {
    pub building_type: Option<f64>,
    pub hour: f64,
    pub holiday_id: f64,
    pub online: bool,
    /// `isHouseOwned(buildingKey)`.
    pub house_owned: bool,
    /// `isActiveQuestBuilding(building)`.
    pub quest_building: bool,
    /// The building's faction id (`factionId ?? 0`).
    pub faction_id: f64,
    /// `guildForBuilding(factionId)`: the guild's `hallAccessAnytime` and `isMember`, None for no guild.
    pub guild: Option<(bool, bool)>,
    pub owns_ship: bool,
}

/// `buildingIsUnlocked(building, opts)`.
pub fn building_is_unlocked(d: &DoorAsk) -> bool {
    let t = d.building_type.unwrap_or(NONE);
    if d.house_owned || d.quest_building {
        return true;
    }
    if t == GUILD_HALL {
        return d.guild.is_some_and(|g| g.0) || is_building_open(t, d.hour, d.online);
    }
    if t == HOUSE2 && d.faction_id != 0.0 {
        return d.guild.is_some_and(|g| g.1);
    }
    if (HOUSE1..=HOUSE4).contains(&t) {
        // the JS asks with the clock's own online word here; a house is never relieved, so it cannot matter
        return is_building_open(t, d.hour, false);
    }
    if is_shop(t) {
        return building_hours_state(t, d.hour, d.holiday_id, d.online).open;
    }
    if (0.0..=PALACE).contains(&t) {
        return is_building_open(t, d.hour, d.online);
    }
    t == SHIP && d.owns_ship
}

/// `buildingClosedText(type, { subject })`.
pub fn building_closed_text(t: f64, subject: Option<&str>) -> String {
    let text = match subject {
        Some(s) => format!("{s} is closed. Open from %d1:00 to %d2:00."),
        None if t == GUILD_HALL => "Guild is closed. Open from %d1:00 to %d2:00.".into(),
        None => "Store is closed. Open from %d1:00 to %d2:00.".into(),
    };
    let word = |h: Option<f64>| h.map_or_else(|| "undefined".to_string(), crate::js::num_str);
    text.replace("%d1", &word(hours_of(&OPEN_HOURS, t))).replace("%d2", &word(hours_of(&CLOSE_HOURS, t)))
}

/// `LOCKED_EXTERIOR_DOOR_TEXT`.
pub const LOCKED_EXTERIOR_DOOR_TEXT: &str = "Locked.";
