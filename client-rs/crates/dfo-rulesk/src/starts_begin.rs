//! Where a new character's story begins (`src/scenes/startsHost.js` `createStartsHost`: the rule inside `begin`, `open`
//! and `start`): which start the character takes, whether the world can stand it, and the quest the story begins with.
//! The waits, the move into the start dungeon and the quest machine stay the host's; this answers what they decide.
//! The starts' table is dfo-realm's (`src/systems/starts/starts.js`).

use dfo_realm::starts::{start_by_key, Start, BAY_START, BAY_START_QUEST, HAND_START_QUEST};
// cyrodiilZone.js CYRODIIL_THEATRE is the Imperial Province's id
use dfo_terrain::tamriel_land::{IMPERIAL_ID, PROVINCE_OF_ID};

/// `STARTS_TEXT.noSite`: said when a province's start found no dungeon to stand in.
pub const START_NO_SITE: &str = "No way to that province could be found. Your story begins in the Iliac Bay.";

/// `startNow()`: the page's answer (`chosen`, a start's key), else the boot's `?start=`, else the Bay's.
pub fn start_now(chosen: Option<&str>, param_start: Option<&str>) -> &'static Start {
    chosen.and_then(start_by_key).or_else(|| param_start.and_then(start_by_key)).unwrap_or(BAY_START)
}

/// `zoneShut(start)`: online, the Imperial Province is the open zone, and no start wakes inside it.
pub fn zone_shut(start: &Start, online: bool) -> bool {
    online && start.province == Some(PROVINCE_OF_ID[IMPERIAL_ID as usize])
}

/// `open(start)`: the Bay's always; a province's where the land past the Bay stands its lairs, never in the open zone.
pub fn start_open(start: Option<&Start>, online: bool, past_bay: bool) -> bool {
    match start {
        Some(s) if s.key == BAY_START.key => true,
        Some(s) => past_bay && s.province.is_some() && !zone_shut(s, online),
        None => false,
    }
}

/// `bayQuest()`: the Bay's start is Privateer's Hold's (`?classic`); anyone the boot stood elsewhere is handed the
/// commission.
pub fn bay_quest(classic: bool) -> &'static str {
    if classic {
        BAY_START_QUEST
    } else {
        HAND_START_QUEST
    }
}

/// What the world reported while the start was on its way.
#[derive(Clone, Copy, Debug)]
pub struct BeginWorld {
    /// The boot's `?online` and `?classic`, and whether the land past the Bay stands its lairs.
    pub online: bool,
    pub classic: bool,
    pub past_bay: bool,
    /// The quest layer found the start's site (`startSiteOfId`) once the land's trace landed in time.
    pub site_found: bool,
    /// The move into the site landed (it did not throw).
    pub moved: bool,
}

/// How `begin` ends: the quest `then` is handed, whether the no-site line is said, and whether the world tried the move
/// into the start's site (after which `hand_after` asks whether the commission is started too).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Begun {
    pub quest: &'static str,
    pub no_site_said: bool,
    pub moved_into: bool,
}

/// `beginNow(then)` for `start`: a province's start the world can stand is moved into and begun (the commission in its
/// place when the move failed); one with no site says so and takes the Bay's; anything else takes the Bay's.
pub fn begin_outcome(start: &Start, w: BeginWorld) -> Begun {
    let bay = Begun { quest: bay_quest(w.classic), no_site_said: false, moved_into: false };
    if start.province.is_none() || !start_open(Some(start), w.online, w.past_bay) {
        return bay;
    }
    if !w.site_found {
        return Begun { no_site_said: true, ..bay };
    }
    Begun { quest: if w.moved { start.quest } else { HAND_START_QUEST }, no_site_said: false, moved_into: true }
}

/// The check after a move: a start its Place refused is no start, so the commission is started in its
/// place (`running` the machine's word on the quest handed over).
pub fn hand_after(b: Begun, running: bool) -> bool {
    b.moved_into && !running
}
