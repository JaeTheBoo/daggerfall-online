//! The rest loop (src/systems/rest/restSession.js): whether the rest window opens, where a character may sleep, and
//! the session that ticks the hours, breaks on a foe and says how the rest ended. Also the ailment warning a rest asks
//! first (src/systems/rest/restWarning.js) and whether a bed is in reach (src/systems/rest/restAct.js `bedInReach`).
//!
//! The window itself is the UI's. The settings (the loiter limit) and the world's answers come in as arguments or
//! through [`RestDeps`].

use crate::js::{num_str, JsMath};

pub const MINUTES_PER_TICK: f64 = 10.0;
pub const REST_WAIT_PER_HOUR: f64 = 0.75;
pub const LOITER_WAIT_PER_HOUR: f64 = 1.25;

/// The TEXT.RSC lines the rest speaks.
pub mod text_id {
    pub const LOITER_DONE: i64 = 349;
    pub const HEALED: i64 = 350;
    pub const WAKE_UP: i64 = 353;
    pub const ENEMIES_NEARBY: i64 = 354;
    pub const CANNOT_REST_NOW: i64 = 355;
    pub const CITY_CAMPING_ILLEGAL: i64 = 17;
    pub const CANNOT_REST_MORE_THAN_99_HOURS: i64 = 26;
}
pub const HAVE_NOT_RENTED_ROOM: &str = "You have not rented a room here.";
pub const ILLEGAL_REST_WARNING: &str = "It is illegal to camp in or near a city. Continue?";
pub const EXPIRED_RENTED_ROOM: &str = "Your time for this room has expired.";
pub const REST_PROMPT: &str = "Rest how many hours : ";
pub const LOITER_PROMPT: &str = "Loiter how many hours : ";
pub const MAX_REST_HOURS: f64 = 99.0;
pub const PROMPT_MAX_CHARS: usize = 8;
pub const PROMPT_INITIAL: &str = "0";
pub const BUILDING_TAVERN: f64 = 15.0;
pub const BUILDING_SHIP: f64 = 24.0;
pub const BUILDING_NONE: f64 = -1.0;

/// The two lines that refuse a loiter past `limit` hours (the setting, 3 to 12).
pub fn cannot_loiter_lines(limit: f64) -> [String; 2] {
    ["You cannot loiter more".into(), format!("than {} hours at a time.", num_str(limit))]
}

/// A rented room's hours left (src/systems/tavern.js `roomRemainingHours`): rounded up, -1 for no room.
pub fn room_remaining_hours(room: Option<&Room>, now_minutes: f64) -> f64 {
    room.map_or(-1.0, |r| ((r.expiry_minutes - now_minutes) / 60.0).ceil())
}

/// What the rest button gets.
#[derive(Clone, Debug, PartialEq)]
pub enum RestDecision {
    Rest,
    /// A foe near: TEXT.RSC 354.
    Enemies,
    /// Swimming, airborne, or a wordless prevention: TEXT.RSC 355.
    Cannot,
    /// A registered condition's own words.
    Prevented(String),
    /// A quest offer took the press.
    Offer,
    /// A racial override refused it, silently.
    Blocked,
}
impl RestDecision {
    /// The TEXT.RSC line the caller speaks, if any.
    pub fn text_id(&self) -> Option<i64> {
        match self {
            RestDecision::Enemies => Some(text_id::ENEMIES_NEARBY),
            RestDecision::Cannot => Some(text_id::CANNOT_REST_NOW),
            _ => None,
        }
    }
}
/// Whether the rest window opens (`restDecision`). The prevention and the offer are asked only when the arms above
/// them pass, in that order: each may have a side effect.
pub fn rest_decision(
    enemies_nearby: bool,
    swimming: bool,
    grounded: bool,
    prevented: impl FnOnce() -> Option<String>,
    give_offer: impl FnOnce() -> bool,
    racial_override_blocks: bool,
) -> RestDecision {
    if enemies_nearby {
        return RestDecision::Enemies;
    }
    if swimming || !grounded {
        return RestDecision::Cannot;
    }
    match prevented() {
        Some(m) if m.is_empty() => return RestDecision::Cannot,
        Some(m) => return RestDecision::Prevented(m),
        None => {}
    }
    if give_offer() {
        return RestDecision::Offer;
    }
    if racial_override_blocks {
        return RestDecision::Blocked;
    }
    RestDecision::Rest
}

/// A rental record: when it runs out, and the bed it was given.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Room {
    pub expiry_minutes: f64,
    pub allocated_bed_index: Option<f64>,
}

/// What `canRest` reads about where the player stands.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RestPlace {
    /// In the open inside a town's rect.
    pub in_town_outside: bool,
    /// The location is a town, whatever the rect.
    pub in_town_location: bool,
    pub inside_building: bool,
    pub building_type: Option<f64>,
    pub permanent_scene: bool,
    pub is_ship: bool,
    pub house_owned: bool,
    pub room: Option<Room>,
    pub now_minutes: f64,
    pub rest_markers: f64,
    pub guild_can_rest: bool,
    pub already_warned: bool,
}

/// `canRest`'s verdict. `crime` is set only in a town's open (Vagrancy, the watch called), where `text_id` is the
/// camping line on a first press.
#[derive(Clone, Debug, PartialEq)]
pub struct RestVerdict {
    pub allowed: bool,
    pub text_id: Option<i64>,
    pub line: Option<&'static str>,
    pub crime: Option<&'static str>,
    pub spawn_guards: bool,
    pub hours_rented: f64,
    pub bed_index: f64,
}
fn verdict(allowed: bool, hours_rented: f64, bed_index: f64) -> RestVerdict {
    RestVerdict { allowed, text_id: None, line: None, crime: None, spawn_guards: false, hours_rented, bed_index }
}

/// Where the player may sleep (`canRest`, DFU's CanRest).
pub fn can_rest(p: &RestPlace) -> RestVerdict {
    if p.in_town_outside {
        return RestVerdict {
            allowed: p.already_warned,
            text_id: (!p.already_warned).then_some(text_id::CITY_CAMPING_ILLEGAL),
            line: None,
            crime: Some("Vagrancy"),
            spawn_guards: true,
            hours_rented: -1.0,
            bed_index: -1.0,
        };
    }
    if p.in_town_location && p.inside_building {
        let mut hours_rented = -1.0;
        let mut bed_index = -1.0;
        if p.permanent_scene {
            if p.is_ship || p.house_owned {
                return verdict(true, -1.0, -1.0);
            }
            hours_rented = room_remaining_hours(p.room.as_ref(), p.now_minutes);
            let idx = match p.room.and_then(|r| r.allocated_bed_index) {
                Some(i) if i >= 0.0 && i < p.rest_markers => i,
                _ => 0.0,
            };
            bed_index = if p.rest_markers > 0.0 { idx } else { -1.0 };
            if hours_rented > 0.0 {
                return verdict(true, hours_rented, bed_index);
            }
        }
        if p.building_type != Some(BUILDING_TAVERN) && p.guild_can_rest {
            return verdict(true, hours_rented, if p.rest_markers > 0.0 { 0.0 } else { -1.0 });
        }
        return RestVerdict { line: Some(HAVE_NOT_RENTED_ROOM), ..verdict(false, hours_rented, bed_index) };
    }
    verdict(true, -1.0, -1.0)
}

/// What the interior host knows about the building (`interiorRestPlace`'s arguments).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Interior {
    pub in_town_location: bool,
    pub building_type: Option<f64>,
    pub now_minutes: f64,
    pub rest_markers: f64,
    pub permanent_scene: bool,
    pub house_owned: bool,
    pub room: Option<Room>,
    pub guild_can_rest: bool,
    /// The visit's online home is the player's to sleep in.
    pub home_bed: bool,
}
/// `canRest`'s place inside a building: never in a town's open; an online home's bed stands as a bought house's.
pub fn interior_rest_place(i: &Interior) -> RestPlace {
    let building_type = i.building_type.unwrap_or(BUILDING_NONE);
    RestPlace {
        in_town_outside: false,
        in_town_location: i.in_town_location,
        inside_building: true,
        building_type: Some(building_type),
        permanent_scene: i.permanent_scene || i.home_bed,
        is_ship: building_type == BUILDING_SHIP,
        house_owned: i.house_owned || i.home_bed,
        room: i.room,
        now_minutes: i.now_minutes,
        rest_markers: i.rest_markers,
        guild_can_rest: i.guild_can_rest,
        already_warned: false,
    }
}

/// A rest point's kind and where it lies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RestSpot {
    Bed,
    /// At a fire.
    Camp,
    Rough,
}
/// What a building's rest is (`interiorRestSpot`): a pressed bed, a house, a ship or a room is a bed; a fire in reach
/// a camp; else the floor.
pub fn interior_rest_spot(place: Option<&RestPlace>, pressed_bed: bool, fire_near: bool) -> RestSpot {
    if pressed_bed || place.is_some_and(|p| p.house_owned || p.is_ship || p.room.is_some()) {
        RestSpot::Bed
    } else if fire_near {
        RestSpot::Camp
    } else {
        RestSpot::Rough
    }
}

/// How the session runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RestMode {
    Timed,
    Full,
    Loiter,
}

/// What the session asks the world each frame. Defaults stand for a seam a host does not supply.
pub trait RestDeps {
    fn dead(&mut self) -> bool;
    fn fully_healed(&mut self) -> bool {
        false
    }
    fn canceled_by_follower(&mut self) -> bool {
        false
    }
    /// A registered prevent-rest condition's message: `Some("")` prevents without words.
    fn prevented_rest_message(&mut self) -> Option<String> {
        None
    }
    /// Whether this window is the top one; `None` for a host with no window stack.
    fn is_top_window(&mut self) -> Option<bool> {
        None
    }
    fn enemies_nearby(&mut self) -> bool;
    fn advance_minutes(&mut self, minutes: f64);
    fn tick_quests(&mut self) {}
    /// One rested hour's healing; answers whether the character is now fully healed.
    fn tick_vitals(&mut self) -> bool;
    fn on_enemy_break(&mut self) {}
}

/// How a rest ended. `text_id` and `text` are the line (one of them set, or neither on death).
#[derive(Clone, Debug, PartialEq)]
pub struct RestEnd {
    pub text_id: Option<i64>,
    pub text: Option<String>,
    pub enemy_broke: bool,
    pub died: bool,
    pub prevented: bool,
    pub rent_expired: bool,
}
impl RestEnd {
    fn id(id: i64) -> RestEnd {
        RestEnd {
            text_id: Some(id),
            text: None,
            enemy_broke: false,
            died: false,
            prevented: false,
            rent_expired: false,
        }
    }
}

/// The rest session (`RestSession`): the hours, the rented room's count, the real-time timer.
#[derive(Clone, Debug, PartialEq)]
pub struct RestSession {
    pub mode: RestMode,
    pub hours_remaining: f64,
    /// The room's hours left; -1 for no room (never counted down).
    pub remaining_hours_rented: f64,
    pub total_hours: f64,
    minutes_of_hour: f64,
    timer: f64,
    abort_enemy_spawn: bool,
    sub_tick_every: f64,
}

impl RestSession {
    pub fn new(mode: RestMode, hours: Option<f64>, remaining_hours_rented: f64) -> RestSession {
        let per_hour = if mode == RestMode::Loiter { LOITER_WAIT_PER_HOUR } else { REST_WAIT_PER_HOUR };
        RestSession {
            mode,
            hours_remaining: hours.unwrap_or(0.0),
            remaining_hours_rented,
            total_hours: 0.0,
            minutes_of_hour: 0.0,
            timer: 0.0,
            abort_enemy_spawn: false,
            sub_tick_every: per_hour / MINUTES_PER_TICK,
        }
    }

    /// Stopped early: the mode's own line, healed for a full rest that is.
    pub fn end_early(&mut self, deps: &mut dyn RestDeps) -> RestEnd {
        if self.mode == RestMode::Loiter {
            return self.finish(text_id::LOITER_DONE);
        }
        if self.mode == RestMode::Full && deps.fully_healed() {
            return self.finish(text_id::HEALED);
        }
        self.finish(text_id::WAKE_UP)
    }

    /// A foe spawned while resting: the next tick breaks the rest.
    pub fn abort_for_enemy_spawn(&mut self) {
        self.abort_enemy_spawn = true;
    }

    fn prevented(deps: &mut dyn RestDeps) -> Option<RestEnd> {
        let m = deps.prevented_rest_message()?;
        let mut end = RestEnd { prevented: true, ..RestEnd::id(text_id::CANNOT_REST_NOW) };
        if !m.is_empty() {
            end.text_id = None;
            end.text = Some(m);
        }
        Some(end)
    }

    fn covered(deps: &mut dyn RestDeps) -> bool {
        deps.is_top_window().is_some_and(|top| !top)
    }

    /// Counts the room down one rested hour; answers whether it ran out on this one.
    pub fn check_rent(&mut self) -> bool {
        if self.remaining_hours_rented == -1.0 {
            return false;
        }
        self.remaining_hours_rented -= 1.0;
        self.remaining_hours_rented == 0.0
    }

    fn finish(&self, id: i64) -> RestEnd {
        if self.remaining_hours_rented == 0.0 {
            return RestEnd {
                text_id: None,
                text: Some(EXPIRED_RENTED_ROOM.into()),
                rent_expired: true,
                ..RestEnd::id(id)
            };
        }
        RestEnd::id(id)
    }

    fn break_for_enemy(deps: &mut dyn RestDeps) -> RestEnd {
        deps.on_enemy_break();
        RestEnd { enemy_broke: true, ..RestEnd::id(text_id::ENEMIES_NEARBY) }
    }

    /// One frame of `dt` real seconds: `None` while the rest goes on.
    pub fn tick(&mut self, dt: f64, deps: &mut dyn RestDeps) -> Option<RestEnd> {
        if deps.dead() {
            return Some(RestEnd { text_id: None, died: true, ..RestEnd::id(0) });
        }
        if self.mode == RestMode::Full && deps.fully_healed() {
            return Some(self.finish(text_id::HEALED));
        }
        if self.mode != RestMode::Full && self.hours_remaining < 1.0 {
            return Some(self.finish(if self.mode == RestMode::Loiter {
                text_id::LOITER_DONE
            } else {
                text_id::WAKE_UP
            }));
        }
        if self.abort_enemy_spawn {
            self.abort_enemy_spawn = false;
            return Some(Self::break_for_enemy(deps));
        }
        if deps.canceled_by_follower() {
            return Some(self.end_early(deps));
        }
        if let Some(p) = Self::prevented(deps) {
            return Some(p);
        }
        if Self::covered(deps) {
            return None;
        }
        self.timer += dt;
        // `timer < every` refuses: a NaN timer (a NaN frame) takes a sub-tick every pass until the rest ends, as the JS.
        #[allow(clippy::neg_cmp_op_on_partial_ord)]
        while !(self.timer < self.sub_tick_every) {
            self.timer -= self.sub_tick_every;
            deps.advance_minutes(MINUTES_PER_TICK);
            deps.tick_quests();
            self.minutes_of_hour += MINUTES_PER_TICK;
            if self.minutes_of_hour < 60.0 {
                if Self::covered(deps) {
                    return None;
                }
                continue;
            }
            self.minutes_of_hour = 0.0;
            self.total_hours += 1.0;
            if Self::covered(deps) {
                return None;
            }
            if deps.enemies_nearby() {
                return Some(Self::break_for_enemy(deps));
            }
            if let Some(p) = Self::prevented(deps) {
                return Some(p);
            }
            let mut done = None;
            match self.mode {
                RestMode::Timed => {
                    deps.tick_vitals();
                    self.hours_remaining -= 1.0;
                    if self.hours_remaining < 1.0 {
                        done = Some(text_id::WAKE_UP);
                    }
                }
                RestMode::Full => {
                    if deps.tick_vitals() {
                        done = Some(text_id::HEALED);
                    }
                }
                RestMode::Loiter => {
                    self.hours_remaining -= 1.0;
                    if self.hours_remaining < 1.0 {
                        done = Some(text_id::LOITER_DONE);
                    }
                }
            }
            let rent_up = self.check_rent();
            if done.is_some() || rent_up {
                return Some(self.finish(done.unwrap_or(text_id::WAKE_UP)));
            }
        }
        None
    }
}

// ---- the warning a rest asks first (src/systems/rest/restWarning.js) ----

/// One active effect, as the warning reads it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ailment {
    pub kind: String,
    pub ended: bool,
    /// A curse in the blood (vampirism, lycanthropy): the temple's, not the warning's.
    pub infection: bool,
}
/// The warning's lines (`restAilmentLines`), or none when no poison or plain disease is working.
pub fn rest_ailment_lines(effects: &[Ailment]) -> Option<[&'static str; 3]> {
    let p = effects.iter().any(|a| a.kind == "poison" && !a.ended);
    let d = effects.iter().any(|a| a.kind == "disease" && !a.ended && !a.infection);
    if !p && !d {
        return None;
    }
    let what = if p && d {
        "You are poisoned and diseased."
    } else if p {
        "You are poisoned."
    } else {
        "You are diseased."
    };
    Some([what, "Resting will not cure it.", "Rest anyway?"])
}

// ---- a bed in reach (src/systems/rest/restAct.js) ----

/// A bed's box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    pub min: [f64; 3],
    pub max: [f64; 3],
}
/// A bed on another storey is never in reach.
pub const BED_STOREY_M: f64 = 1.5;
/// Is a bed's box within `reach` (the fire's 4 by default) of `pos`, on the bed's own floor?
pub fn bed_in_reach(beds: &[Aabb], pos: Option<[f64; 3]>, reach: f64) -> bool {
    let Some(pos) = pos else { return false };
    beds.iter().any(|b| {
        if (pos[1] - b.min[1]).abs() > BED_STOREY_M {
            return false;
        }
        let d: Vec<f64> = (0..3).map(|k| (b.min[k] - pos[k]).js_max(0.0).js_max(pos[k] - b.max[k])).collect();
        dfo_motor::jsmath::hypot(&d) <= reach
    })
}
