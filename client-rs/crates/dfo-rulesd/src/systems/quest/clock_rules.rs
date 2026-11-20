//! What `src/systems/quest/clock.js` holds beyond the clock dfo-quest already runs (its parse, offline tick, start and
//! `isDeadline`): the trip a travel clock lasts (`travelTimeSeconds`, the TRIP-HOME seats), whether a clock's end can
//! change anything (`clockCounts`), a wave the quest waits on (`waveIsAwaited`), and the online clock: the played step a
//! tick charges, the short wait a delay takes, the remainder as of now and the days its macro says.
//!
//! The online tick itself stays dfo-quest's to run; these are the numbers it charges, for a host that runs online.

use dfo_quest::action::Kind;
use dfo_quest::quest::Quest;
use dfo_quest::text::Symbol;
use dfo_travel::travel::{calculate_travel_time, Pixel, TravelTime, TripOptions};

use crate::js::{max as js_max, min as js_min, number_to_string};

/// `PLAYED_STEP_MAX_SECONDS`: the most world seconds one played frame charges a clock online.
pub const PLAYED_STEP_MAX_SECONDS: f64 = 30.0 * 60.0;
/// `ONLINE_DELAY_SECONDS`: a delay's remainder online is cut once to this.
pub const ONLINE_DELAY_SECONDS: f64 = 24.0 * 60.0;

fn negated(op: &str) -> bool {
    matches!(op, "whenNot" | "andNot" | "orNot")
}

/// `clockCounts`: whether the clock `name`'s end can change anything - its task runs an action (or a line the
/// registry could not read), or a task waits on it (`until _x_ performed`) or reads it in a `when`.
pub fn clock_counts(q: &Quest, name: &str) -> bool {
    if name.is_empty() {
        return false;
    }
    let Some(task) = q.task(name) else {
        return false;
    };
    if task.actions.iter().any(|a| !a.is_trigger_condition()) || !task.pending_lines.is_empty() {
        return true;
    }
    q.tasks.iter().any(|t| {
        t.target.as_ref().is_some_and(|s| s.name == name)
            || t.actions.iter().any(|a| match &a.kind {
                Kind::WhenTask(w) => w.evaluations.iter().any(|e| Symbol::new(&e.task).name == name),
                _ => false,
            })
    })
}

/// `reached(quest, name)` with its defaults (conditional, not alone): the action types the task leads to, and whether
/// any of them settles the quest well.
fn reached(q: &Quest, name: &str) -> (Vec<&'static str>, bool) {
    let mut seen = vec![name.to_string()];
    let mut queue = std::collections::VecDeque::from([name.to_string()]);
    let (mut types, mut settles) = (Vec::new(), false);
    while let Some(n) = queue.pop_front() {
        for a in q.task(&n).map_or(&[][..], |t| &t.actions[..]) {
            if a.is_trigger_condition() {
                continue;
            }
            if !types.contains(&a.type_name()) {
                types.push(a.type_name());
            }
            match &a.kind {
                Kind::GivePc(g) if g.is_nothing || (g.text_id == 0 && !g.silently) => settles = true,
                Kind::TrainPc(_) | Kind::StartQuest(_) => settles = true,
                Kind::StartTask(s) if !s.task_symbol.name.is_empty() && !seen.contains(&s.task_symbol.name) => {
                    seen.push(s.task_symbol.name.clone());
                    queue.push_back(s.task_symbol.name.clone());
                }
                _ => {}
            }
        }
        for t in &q.tasks {
            let tn = &t.symbol.name;
            if seen.contains(tn) {
                continue;
            }
            let reads = t.actions.iter().any(|a| match &a.kind {
                Kind::WhenTask(w) => w.evaluations.iter().any(|e| !negated(e.op) && Symbol::new(&e.task).name == n),
                _ => false,
            });
            if reads {
                seen.push(tn.clone());
                queue.push_back(tn.clone());
            }
        }
    }
    (types, settles)
}

/// `waveIsAwaited`: a wave whose foe's kill the quest waits on - a `killed` task of it leads to a prompt or settles
/// the quest.
pub fn wave_is_awaited(q: &Quest, foe_name: &str) -> bool {
    if foe_name.is_empty() {
        return false;
    }
    q.tasks.iter().any(|t| {
        t.actions.iter().any(|a| matches!(&a.kind, Kind::KilledFoe(k) if k.foe_symbol.name == foe_name)) && {
            let (types, settles) = reached(q, &t.symbol.name);
            settles || types.contains(&"Prompt")
        }
    })
}

/// `raisedSince`: the raised seconds since a sample; 0 when either is unknown (NaN) or the count went back.
pub fn raised_since(now: f64, sample: f64) -> f64 {
    if now.is_finite() && sample.is_finite() && now >= sample {
        now - sample
    } else {
        0.0
    }
}

/// `chargeSeconds`: the seconds the next tick charges. `now` the quest clock (whole seconds taken here), `step_max`
/// the host's played step (infinite offline), `raised`/`raised_sample` the session's raised count now and at the
/// sample (NaN where unknown). Offline the raw gap; online the lived part, never negative, never past one step.
pub fn charge_seconds(now: f64, last_sample: f64, step_max: f64, raised: f64, raised_sample: f64) -> f64 {
    let raw = now.floor() - last_sample;
    if !step_max.is_finite() {
        return raw.trunc();
    }
    let lived = raw - raised_since(raised, raised_sample);
    js_min(js_max(lived, 0.0), step_max).trunc()
}

/// `waitsShort`: the clock takes the short wait - the quest runs on the shared clock and the clock is no deadline
/// (`dfo_quest::deadline::is_deadline`).
pub fn waits_short(shared_clock: bool, is_deadline: bool) -> bool {
    shared_clock && !is_deadline
}

/// `liveRemainingSeconds`: the remainder as of now, the next tick's answer without taking it.
pub fn live_remaining_seconds(enabled: bool, finished: bool, remaining: f64, short: bool, charge: f64) -> f64 {
    if !enabled || finished {
        return remaining;
    }
    let left = if short { js_min(remaining, ONLINE_DELAY_SECONDS) } else { remaining };
    js_max(0.0, left - charge)
}

/// What one online tick does to a running clock (`tick`'s arithmetic): the remainder after the short wait's cut and
/// the charge, and whether it ran out (then its task starts and it stands finished at 0).
pub fn tick_remaining(remaining: f64, short: bool, charge: f64) -> (f64, bool) {
    let left = if short { js_min(remaining, ONLINE_DELAY_SECONDS) } else { remaining } - charge;
    if left <= 0.0 {
        (0.0, true)
    } else {
        (left, false)
    }
}

/// `expandMacro(5)`: the days a clock's `=x_` says - "a few" for a short wait, else the starting (or, with the
/// countdown setting, remaining) seconds in whole days, rounded up.
pub fn days_macro(short: bool, show_countdown: bool, remaining: f64, starting: f64) -> String {
    if short {
        return "a few".to_string();
    }
    let secs = if show_countdown { remaining } else { starting };
    number_to_string((secs / 86400.0).ceil())
}

/// The world a trip is measured over (`world.maps`, `playerPixel`): every member is the host's.
pub trait TripWorld {
    /// The player's map pixel.
    fn player_pixel(&self) -> (i64, i64);
    /// A location's exterior world coords (`recordElement.header.x/y`), by region and location name.
    fn location_coords(&self, region: &str, location: &str) -> Option<(f64, f64)>;
    /// A region's name by index (`maps.getRegion(i).name`).
    fn region_name(&self, region: i32) -> Option<String>;
    /// A faction's region (`factionData.region`), for an individual's court.
    fn faction_region(&self, faction_id: i32) -> Option<i32>;
    /// The climate at a pixel (`maps.getClimateIndex`).
    fn climate_index(&self, x: i64, y: i64) -> i64;
    /// The sea's tide at the trip's end (`seaTideAt`); 1 out of a storm season.
    fn sea_mult(&self, end: Pixel) -> f64 {
        let _ = end;
        1.0
    }
}

fn pixel_of(x: f64, y: f64) -> Pixel {
    Pixel { x: (x / 32768.0).floor() as i64, y: 499 - (y / 32768.0).floor() as i64 }
}

/// The one trip: cautious by cart from the player's pixel, 2.5 times for a return, never under a day.
fn trip_seconds(world: &dyn TripWorld, end: Pixel, return_trip: bool) -> i64 {
    let (px, py) = world.player_pixel();
    let o = TripOptions { speed_cautious: true, has_cart: true, ..TripOptions::default() };
    let TravelTime { minutes, .. } =
        calculate_travel_time(Pixel { x: px, y: py }, end, &o, world.sea_mult(end), |x, y| world.climate_index(x, y));
    let mut m = minutes as f64;
    if return_trip {
        m = (m * 2.5).trunc();
    }
    if m < 1440.0 {
        m = 1440.0;
    }
    (m * 60.0) as i64
}

/// The seats of the at-home individuals a quest makes its questors, each the town named for its court's region,
/// that the player is not standing in (TRIP-HOME), in first-seen order.
fn questor_seats(q: &Quest, world: &dyn TripWorld) -> Vec<Pixel> {
    let here = world.player_pixel();
    let mut seats: Vec<Pixel> = Vec::new();
    for t in &q.tasks {
        for a in &t.actions {
            let Kind::AddAsQuestor(x) = &a.kind else {
                continue;
            };
            let Some(p) = q.resource(&x.target.name).and_then(|r| r.person()) else {
                continue;
            };
            if !p.is_individual || !p.individual_at_home {
                continue;
            }
            let region = p.faction_id.and_then(|f| world.faction_region(f)).unwrap_or(-1);
            let Some(name) = world.region_name(region) else {
                continue;
            };
            let Some((x, y)) = world.location_coords(&name, &name) else {
                continue;
            };
            let at = pixel_of(x, y);
            if here != (at.x, at.y) && !seats.contains(&at) {
                seats.push(at);
            }
        }
    }
    seats
}

/// `travelTimeSeconds`: a travel clock's seconds. `place` one Place's symbol name (one way, or 2.5 times with
/// `return_trip`), or `None` for every Place summed (and, with `home`, the way back to each questor's seat), then
/// 2.5 times. A place whose location cannot be found counts 0; a quest with no Place answers 0.
pub fn travel_time_seconds(
    q: &Quest,
    place: Option<&str>,
    return_trip: bool,
    home: bool,
    world: &dyn TripWorld,
) -> i64 {
    let Some(name) = place else {
        let places: Vec<&str> =
            q.resources.iter().filter(|r| r.place().is_some()).map(|r| r.symbol.name.as_str()).collect();
        if places.is_empty() {
            return 0;
        }
        let mut total: i64 = places.iter().map(|p| travel_time_seconds(q, Some(p), false, false, world)).sum();
        if home {
            total += questor_seats(q, world).into_iter().map(|s| trip_seconds(world, s, false)).sum::<i64>();
        }
        if return_trip {
            total = (total as f64 * 2.5).trunc() as i64;
        }
        return total;
    };
    let site = q.resource(name).and_then(|r| r.place()).and_then(|p| p.site.as_ref());
    let Some(site) = site else {
        return 0;
    };
    let coords = world.location_coords(&site.region_name, &site.location_name);
    let end = match (site.world_pixel, coords) {
        (Some((x, y)), _) => Pixel { x: x as i64, y: y as i64 },
        (None, Some((x, y))) => pixel_of(x, y),
        (None, None) => return 0,
    };
    trip_seconds(world, end, return_trip)
}
