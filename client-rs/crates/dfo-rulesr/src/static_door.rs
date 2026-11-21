//! A front door pressed or bashed in the street (src/scenes/worldModes.js createWorldModes' activateStaticDoor, after
//! PlayerActivate.ActivateStaticDoor): the bash's sound, the duel's ring, a dungeon's door, then a building's ladder -
//! its discovery, a player's home first (the rent, the transfer, the votes, the mute, the owner's and the hall's verbs,
//! the offer, the owner's lock), then Daggerfall's: the hours (`unlocked`), the Open spell, the refusal and the look at
//! the lock, the Steal mode's pick, the bash's roll, and the greeting (a house's line, a shop's quality) before the
//! door is entered.
//!
//! The ladder is the rule: [`static_door`] walks it over a press and what the world answers ([`DoorWorld`]) and
//! answers the steps it takes, in order, and how it ends. Its answers come from ported laws: the home's door and
//! prompt, votes and hall rows (dfo-realm's online homes), the lock's value and the greeting (dfo-sysa), the look at a
//! lock (dfo-trades). The dice it does not roll itself come in answered: the Open spell's
//! (dfo-sysa's mysticism triggerExteriorOpen) and the bash's ([`door_bash`]).
//!
//! The door's bash (src/scenes/doorBash.js doorBash) is ported here too: the page's own roll where the server does not
//! roll it.

use dfo_realm::online::homes::{
    self as homes, hall_entry_turnable, hall_managed, hall_sellable, home_candidate, home_door_answer,
    home_door_prompt, home_vote_of_verb, home_vote_pressable, home_vote_rows, Door, Press,
};
use dfo_society::guild_words::English;
use dfo_sysa::building_greeting::{building_greeting, Building, Greeting, QualityShown};
use dfo_sysa::building_locks::{building_lock_value, is_shop, LOCKED_EXTERIOR_DOOR_TEXT};
use dfo_trades::lockpick::host::look_at_lock_text;
use serde_json::Value;

/// meshReader.js DOOR_TYPE.
pub const DOOR_BUILDING: u32 = 1;
pub const DOOR_DUNGEON_ENTRANCE: u32 = 2;
pub const DOOR_DUNGEON_EXIT: u32 = 3;
/// buildingNames.js BUILDING_TYPES.Palace.
pub const PALACE: f64 = 16.0;
/// worldModes.js DUEL_DOOR_TEXT.
pub const DUEL_DOOR_TEXT: &str = "You cannot leave the ring while you duel.";
/// homeVoteLaw.js HOME_VOTE_GONE_LINE.
pub const HOME_VOTE_GONE_LINE: &str = "Nobody owns that home any more.";
/// crimes.js CRIMES: Attempted_Breaking_And_Entering and Breaking_And_Entering.
pub const ATTEMPTED_BREAKING_AND_ENTERING: u32 = 1;
pub const BREAKING_AND_ENTERING: u32 = 3;

/// mysticism.js DOOR_SPELL_TEXT: the Open spell's alert lines.
pub fn door_spell_text(alert: &str) -> Option<&'static str> {
    Some(match alert {
        "readyToOpen" => "Ready to open.",
        "openFailed" => "Lock is too powerful.",
        "readyToLock" => "Ready to lock.",
        "doorLocked" => "Door is now locked.",
        "doorAlreadyLocked" => "Door already locked.",
        "spellEffectFailed" => "Spell effect failed.",
        _ => return None,
    })
}

/// onlineHomes.js homeLockedLine: what a player reads at a home's door they may not open.
pub fn home_locked_line(home: &Value) -> String {
    match home.get("hall").filter(|h| truthy(h)) {
        Some(h) => format!("This is the hall of {}. Its doors open to its members.", js_str(h.get("name"))),
        None => format!("This is {}'s home. The door is locked.", js_str(home.get("owner"))),
    }
}

fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Value::String(s) => !s.is_empty(),
        _ => true,
    }
}
fn js_str(v: Option<&Value>) -> String {
    match v {
        None => "undefined".into(),
        Some(Value::Null) => "null".into(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => n.as_f64().map_or_else(String::new, dfo_js::num_str),
        Some(Value::Bool(b)) => b.to_string(),
        Some(_) => "[object Object]".into(),
    }
}
fn num(bd: &Value, k: &str) -> Option<f64> {
    bd.get(k).and_then(Value::as_f64)
}
fn to_u32(v: f64) -> u32 {
    dfo_js::to_uint32(v)
}

/// The press: the door's type, whether its building names a record, whether it is a bash, and the press's options
/// (`homeAsked`, the plaque's `verb`, whether the plaque `listed` its rows, whether the lock was `picked`).
#[derive(Clone, Debug, PartialEq)]
pub struct DoorPress {
    pub door_type: u32,
    pub has_record: bool,
    pub is_bash: bool,
    pub home_asked: bool,
    pub verb: Option<String>,
    pub listed: bool,
    pub picked: bool,
}

/// What the Open spell's roll answered (mysticism.js triggerExteriorOpen): opened, and the alert said.
#[derive(Clone, Debug, PartialEq)]
pub struct OpenRoll {
    pub opened: bool,
    pub alert: Option<String>,
}

/// What the world answers the ladder. Every answer is the host's (worldModes.js's closures over the session).
pub trait DoorWorld {
    /// host.duelHolds.
    fn duel_holds(&self) -> bool;
    /// buildingDataForDoor: the building's record (JSON as the JS holds it), None for none.
    fn building(&self) -> Option<Value>;
    /// discoveryLocationId: the location under the player.
    fn discovery_location(&self) -> Option<f64>;
    /// The location a building record is keyed by when it names none (questSceneCtx's map id).
    fn scene_map_id(&self) -> f64;
    /// host.onlineHomes is up.
    fn online_homes(&self) -> bool;
    /// homeOf: the online home a building is, as last heard (after its town was waited for).
    fn home(&self, bd: &Value) -> Option<Value>;
    /// homeMayEnter's answer for me (my party's handles) and the quest rung (questSiteHere).
    fn may_enter(&self, bd: &Value, home: &Value) -> bool;
    fn quest_site(&self, bd: &Value) -> bool;
    /// getInteractionMode.
    fn mode(&self) -> String;
    /// Whether the player said No to this house's offer this session.
    fn declined(&self, home_id: &str) -> bool;
    /// homeOfferPrice: what a house I could buy costs online, 0 for none.
    fn offer_price(&self, bd: &Value) -> f64;
    /// pressHomeMute: whether a mute row was pressed and taken.
    fn press_mute(&mut self, verb: Option<&str>, town: f64, home: Option<&Value>) -> bool;
    /// resolveBuildingUnlocked: the hours' ladder's answer.
    fn unlocked(&self, bd: &Value) -> bool;
    /// exteriorOpenSpellFor: the armed Open spell's holder's level, None for none.
    fn open_spell(&self) -> Option<f64>;
    /// triggerExteriorOpen's roll. CLIENT-DECIDES: src/scenes/worldModes.js:"const r = triggerExteriorOpen(lockValue".
    fn roll_open(&mut self, lock: f64, holder_level: f64) -> OpenRoll;
    /// The Lockpicking skill and the player's level.
    fn lockpick(&self) -> f64;
    fn level(&self) -> f64;
    /// doorBash's answer: whether the door gave ([`door_bash`]).
    fn bash(&mut self, lock: f64, opened: bool, shop: bool, mark: &str) -> bool;
    /// houseOwnedAt(bd, bd.buildingKey).
    fn house_owned_at(&self, bd: &Value) -> bool;
    /// host.seatHall.here(town) (a seat's hall stands in the palace) and whether host.homeDecor is up.
    fn seat_hall_here(&self, town: f64) -> bool;
    fn home_decor(&self) -> bool;
    /// shopQualityPresentation (the GUI setting).
    fn presentation(&self) -> QualityShown;
    /// townTalk.randomText(id) and townTalk.lines(id)'s texts.
    fn random_text(&self, id: f64) -> Option<String>;
    fn text_lines(&self, id: f64) -> Vec<String>;
    /// getInt('GUI', 'ShopQualityHUDDelay', 1, 10).
    fn hud_delay(&self) -> f64;
}

/// A step the ladder takes, in its order.
#[derive(Clone, Debug, PartialEq)]
pub enum DoorStep {
    /// The bash's sound (SOUND.PlayerDoorBash), on every door but a dungeon's exit.
    BashSound,
    /// A line in the middle of the screen.
    MidText(String),
    /// discoverBuilding at the location.
    Discover(f64),
    /// The online homes of a town waited for.
    WaitHomes(f64),
    OpenHomeRent,
    /// answerHomeTransfer: the offered house taken or refused.
    AnswerTransfer(bool),
    PressVote(i64),
    /// A line said (townTalk.say), with its HUD delay where one is given.
    Say(String, Option<f64>),
    /// openHomeVoteMenu: with the door's onward entry where the door lets me in.
    OpenVoteMenu(bool),
    PressHomeBuy(f64),
    TurnHomeEntry,
    OpenHomeSale,
    OpenHomeTransfer,
    PressHallBuy(f64),
    TurnHallEntry,
    OpenHallSale,
    OpenOwnerMenu,
    OpenHallMenu,
    OpenOffer(f64),
    /// The Open spell spent.
    SpellSpent,
    /// primeDecorList: the decor list asked ahead (decorListKey), None for none.
    PrimeDecor(Option<String>),
    /// The greeting's box, the door entered when it closes.
    Overlay(Vec<String>),
}

/// How the press ends.
#[derive(Clone, Debug, PartialEq)]
pub enum DoorEnd {
    /// The press is spent (true) or not a door's (false).
    Handled(bool),
    /// enterDungeonDoor.
    Dungeon,
    /// enterBuildingDoor.
    Building,
    /// lockHost.frontDoor: the pick's tumblers, keyed; the door is pressed again, picked, when they give.
    Lockpick { lock: f64, skill: f64, key: String },
}

/// activateStaticDoor.
pub fn static_door(p: &DoorPress, w: &mut dyn DoorWorld) -> (Vec<DoorStep>, DoorEnd) {
    let mut steps = Vec::new();
    let end = ladder(p, w, &mut steps);
    (steps, end)
}

fn ladder(p: &DoorPress, w: &mut dyn DoorWorld, steps: &mut Vec<DoorStep>) -> DoorEnd {
    use DoorStep as S;
    if p.is_bash && p.door_type != DOOR_DUNGEON_EXIT {
        steps.push(S::BashSound);
    }
    if !p.is_bash && (p.door_type == DOOR_DUNGEON_ENTRANCE || p.door_type == DOOR_BUILDING) && w.duel_holds() {
        steps.push(S::MidText(DUEL_DOOR_TEXT.into()));
        return DoorEnd::Handled(true);
    }
    if p.door_type == DOOR_DUNGEON_ENTRANCE {
        return DoorEnd::Dungeon;
    }
    if p.door_type != DOOR_BUILDING || !p.has_record {
        return DoorEnd::Handled(false);
    }
    let Some(bd) = w.building() else { return DoorEnd::Building };
    let Some(btype) = num(&bd, "buildingType") else { return DoorEnd::Building };
    let loc_id = match bd.get("townBook") {
        Some(v) if !v.is_null() => v.as_f64(),
        _ => w.discovery_location(),
    }
    .filter(|&l| l != 0.0 && !l.is_nan());
    if let Some(l) = loc_id {
        steps.push(S::Discover(l));
    }
    let town = num(&bd, "townMapId").filter(|&t| t != 0.0 && !t.is_nan()).unwrap_or_else(|| w.scene_map_id());
    let key = num(&bd, "buildingKey").unwrap_or(f64::NAN);
    let verb = p.verb.as_deref();
    let mut home: Option<Value> = None;
    let mut home_open = false;
    if w.online_homes() && home_candidate(&bd) {
        steps.push(S::WaitHomes(town));
        home = w.home(&bd);
        let h = home.as_ref();
        let door = match h {
            Some(hv) => {
                let may = w.may_enter(&bd, hv);
                home_door_answer(h, may, w.quest_site(&bd))
            }
            None => Door::None,
        };
        let steal = w.mode() == "steal";
        let own = h.is_some_and(|hv| hv.get("own").is_some_and(truthy));
        if let Some(hv) = h {
            if !own
                && !p.is_bash
                && !p.home_asked
                && !steal
                && (verb == Some(homes::RENT)
                    || (verb.is_none() && door == Door::Locked && hv.get("rent").is_some_and(truthy)))
            {
                steps.push(S::OpenHomeRent);
                return DoorEnd::Handled(true);
            }
        }
        if h.is_some_and(|hv| hv.get("offer").is_some_and(truthy))
            && !p.is_bash
            && !p.home_asked
            && (verb == Some(homes::TAKE) || verb == Some(homes::REFUSE))
        {
            steps.push(S::AnswerTransfer(verb == Some(homes::TAKE)));
            return DoorEnd::Handled(true);
        }
        if !p.is_bash && !p.home_asked && !steal {
            if let Some(vote) = verb.and_then(home_vote_of_verb) {
                if home_vote_pressable(h, vote as f64) {
                    steps.push(S::PressVote(vote));
                } else if h.is_none() {
                    steps.push(S::Say(HOME_VOTE_GONE_LINE.into(), None));
                }
                return DoorEnd::Handled(true);
            }
            if w.press_mute(verb, town, h) {
                return DoorEnd::Handled(true);
            }
            if verb.is_none() && w.mode() == "info" && !home_vote_rows(h).is_empty() && !p.listed {
                steps.push(S::OpenVoteMenu(door == Door::Enter));
                return DoorEnd::Handled(true);
            }
        }
        if door == Door::Locked {
            steps.push(S::Say(h.map(home_locked_line).unwrap_or_default(), None));
            return DoorEnd::Handled(true);
        }
        let mode = w.mode();
        let price = if door == Door::None { w.offer_price(&bd) } else { 0.0 };
        let priced = price != 0.0 && !price.is_nan();
        if !p.is_bash && !p.home_asked && mode != "steal" {
            let own_door = door == Door::Own;
            match verb {
                Some(homes::BUY) if priced => {
                    steps.push(S::PressHomeBuy(price));
                    return DoorEnd::Handled(true);
                }
                Some(homes::ENTRY) if own_door => {
                    steps.push(S::TurnHomeEntry);
                    return DoorEnd::Handled(true);
                }
                Some(homes::SELL) if own_door => {
                    steps.push(S::OpenHomeSale);
                    return DoorEnd::Handled(true);
                }
                Some(homes::GIVE) if own_door => {
                    steps.push(S::OpenHomeTransfer);
                    return DoorEnd::Handled(true);
                }
                Some(homes::HALL_BUY) if priced => {
                    steps.push(S::PressHallBuy(price));
                    return DoorEnd::Handled(true);
                }
                Some(homes::HALL_ENTRY) if hall_entry_turnable(h) => {
                    steps.push(S::TurnHallEntry);
                    return DoorEnd::Handled(true);
                }
                Some(homes::HALL_SELL) if hall_sellable(h) => {
                    steps.push(S::OpenHallSale);
                    return DoorEnd::Handled(true);
                }
                _ => {}
            }
        }
        if verb.is_none() {
            let id = format!("{}:{}", js_str(Some(&Value::from(town))), js_str(bd.get("buildingKey")));
            let prompt = home_door_prompt(Press {
                door,
                mode: &mode,
                price,
                declined: w.declined(&id),
                asked: p.home_asked,
                is_bash: p.is_bash,
                hall_menu: hall_managed(h),
            });
            match prompt {
                Some("menu") => {
                    steps.push(S::OpenOwnerMenu);
                    return DoorEnd::Handled(true);
                }
                Some("hall-menu") => {
                    steps.push(S::OpenHallMenu);
                    return DoorEnd::Handled(true);
                }
                Some("offer") => {
                    steps.push(S::OpenOffer(price));
                    return DoorEnd::Handled(true);
                }
                _ => {}
            }
        }
        home_open = door != Door::None;
    }
    let unlocked = home_open || w.unlocked(&bd);
    let mut opened = unlocked;
    let mut broken_in = p.is_bash;
    let quality = num(&bd, "quality").unwrap_or(0.0);
    let lock = building_lock_value(quality);
    if !opened && !p.is_bash {
        if let Some(level) = w.open_spell() {
            let r = w.roll_open(lock, level);
            steps.push(S::SpellSpent);
            if let Some(text) = r.alert.as_deref().and_then(door_spell_text) {
                steps.push(S::Say(text.into(), None));
            }
            opened = r.opened;
            if r.opened {
                broken_in = true;
            }
        }
    }
    if !opened && !p.is_bash {
        let skill = w.lockpick();
        if w.mode() != "steal" {
            steps.push(S::Say(LOCKED_EXTERIOR_DOOR_TEXT.into(), None));
            steps.push(S::MidText(look_at_lock_text(&English, lock, w.level(), skill)));
            return DoorEnd::Handled(true);
        }
        if !p.picked {
            let key = format!(
                "front:{}:{}",
                loc_id.map_or("0".into(), |l| js_str(Some(&Value::from(l)))),
                js_str(bd.get("buildingKey"))
            );
            return DoorEnd::Lockpick { lock, skill, key };
        }
        broken_in = true;
    }
    if p.is_bash {
        let mark = format!(
            "{}:{}",
            loc_id.map_or("0".into(), |l| js_str(Some(&Value::from(l)))),
            js_str(bd.get("buildingKey"))
        );
        if !w.bash(lock, opened, is_shop(btype), &mark) {
            return DoorEnd::Handled(true);
        }
    }
    let palace = btype == PALACE;
    let decor = (home.is_some() || (palace && w.seat_hall_here(town))) && w.home_decor();
    steps.push(S::PrimeDecor(
        decor.then(|| format!("{}:{}:{}", to_u32(town), to_u32(key), u8::from(home.is_none() && palace))),
    ));
    let greet = building_greeting(&Building {
        building_type: btype,
        quality,
        faction_id: num(&bd, "factionId").unwrap_or(0.0),
        unlocked: opened,
        broken_in,
        house_owned: home.is_some() || w.house_owned_at(&bd),
        is_shop: is_shop(btype),
    });
    if let Some(g) = greet {
        let (lines, how) = match g {
            Greeting::House(id) => (
                w.random_text(id).into_iter().filter(|l| !l.trim().is_empty()).collect::<Vec<_>>(),
                QualityShown::Popup,
            ),
            Greeting::ShopQuality(id) => {
                (w.text_lines(id).into_iter().filter(|l| !l.trim().is_empty()).collect(), w.presentation())
            }
        };
        if !lines.is_empty() && how == QualityShown::Popup {
            steps.push(S::Overlay(lines));
            return DoorEnd::Handled(true);
        }
        if !lines.is_empty() && how == QualityShown::Hud {
            let delay = w.hud_delay();
            for l in lines {
                steps.push(S::Say(l, Some(delay)));
            }
        }
    }
    DoorEnd::Building
}

/// doorBash's page arm (the server does not roll it): `FailedRoll(25 - lock)` on a door not standing open, a failure
/// noticed 10 times in 100 (the attempt); a door that gave or stood open noticed 10 in 100 too, but a shop whose quality
/// shows in a box defers that roll. Answers whether the door gave and the crime noticed (0 none).
/// CLIENT-DECIDES: src/scenes/doorBash.js:"const r = bashRolled(lock, opened, deferred, rand);".
pub fn door_bash(
    lock: f64,
    opened: bool,
    shop: bool,
    shown: QualityShown,
    rand: &mut dyn FnMut() -> f64,
) -> (bool, u32) {
    let deferred = shop && shown == QualityShown::Popup;
    dfo_rulesf::net::gs_bash_law::bash_rolled(lock, opened, deferred, rand)
}

/// doorBash's served arm: the lock as the server is asked it (0..DEED_LOCK_MOST, truncated), and the crime its answer
/// tells (`open`, `noticed`).
pub fn bash_served_lock(lock: f64, most: f64) -> f64 {
    // `Math.trunc(lock) || 0`: NaN and -0 read as 0
    let t = lock.trunc();
    let t = if t.is_nan() || t == 0.0 { 0.0 } else { t };
    if t < 0.0 {
        0.0
    } else {
        most.min(t)
    }
}
pub fn bash_served_crime(open: bool, noticed: bool) -> u32 {
    if !noticed {
        0
    } else if open {
        BREAKING_AND_ENTERING
    } else {
        ATTEMPTED_BREAKING_AND_ENTERING
    }
}
