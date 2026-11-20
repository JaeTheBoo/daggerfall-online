//! The day (`src/systems/livingWorld/dayPlan.js`): what a resident does from one 04:00 to the next, drawn from their
//! seed and the day's number, so it is the same day for every reader and a new one tomorrow.
//!
//! A day is a run of entries covering every minute once: a stay at a place (a building, through its door; a spot in
//! the street) or a walk between two. The job sets the day, and the temper, drink, piety and liking for company set
//! the rest. The watch keeps the town round the clock in four companies and three shifts. A window the roads hold the
//! resident (`away`, from src/systems/livingWorld/trips.js, another group's) is handed in and the day bends round it.

use crate::lw_census::{has_shop_job, Resident, WATCH_COMPANIES};
use crate::lw_places::{exit_nearest, Places, Spot, SpotId};
use crate::lw_seed::{lw_rng, lw_seed, pick_of, roll_int, SeededRng};
use crate::town_js::{atan2, order, text_order};
use crate::town_tables::{building as bt, is_order_faction, mobile as m, FIGHTERS_GUILD, MAGES_GUILD, NAV_CELL};
use dfo_sheet::js::{max, min, number_to_string, round};
use std::collections::HashMap;
use std::rc::Rc;

/// The living day turns at 04:00; a day's minutes.
pub const DAY_START_MIN: f64 = 240.0;
pub const DAY_MIN: f64 = 1440.0;
/// A stay shorter than this is not made.
pub const MIN_STAY: f64 = 8.0;
/// A walk's grid distance is its Manhattan cells times this, and this many metres more.
pub const WALK_DETOUR: f64 = 1.2;
pub const WALK_EXTRA_M: f64 = 2.0;
/// How long an armed traveller gears up at home before the walk out.
pub const GEAR_MIN: f64 = 30.0;
/// A gap this much longer than the walk home and back is spent at home.
pub const HOME_GAP: f64 = 30.0;
/// The kinds seen in the street.
pub const OUTDOOR: [&str; 9] = ["walk", "market", "social", "stall", "beg", "dock", "watch", "post", "gate"];
/// The watch's three shifts, in the day's hours (hour 30 is 06:00 the next morning).
pub const WATCH_SHIFTS: [[f64; 2]; 3] = [[6.0, 14.0], [14.0, 22.0], [22.0, 30.0]];
pub const WATCH_ROTATION: f64 = WATCH_COMPANIES;
/// A patrol's stop, its least and most minutes.
pub const PATROL_STOP_MIN: f64 = MIN_STAY + 4.0;
pub const PATROL_STOP_MAX: f64 = MIN_STAY + 14.0;
/// The share who keep to the square from anywhere, how many nearest social spots a favourite is drawn from, and how
/// late after its hour one goes out for the evening.
pub const SQUARE_LIKE: f64 = 0.2;
pub const SOCIAL_NEAR: f64 = 3.0;
pub const EVENING_SPREAD_MIN: f64 = 75.0;
/// One who drinks over this goes to the tavern of an evening (three times in four).
pub const TAVERN_DRINK: f64 = 0.55;
/// The hours a homemaker goes to the morning's market between.
pub const MARKET_HOURS: [f64; 2] = [7.5, 10.5];
/// A member's guild evenings a week: no chapter known, by offset from their own day, by band, and a shut hall's.
pub const GUILD_DAYS: f64 = 2.0;
pub const GUILD_DAY_OFFSETS: [f64; 3] = [0.0, 3.0, 5.0];
pub const GUILD_DAYS_BY_BAND: [(&str, f64); 4] =
    [("failing", 1.0), ("steady", 2.0), ("thriving", 3.0), ("ascendant", 3.0)];
pub const GUILD_DAYS_SHUT: f64 = 0.0;
/// The share of errands into a shop of the trade's need, and of errands into a shop at all.
pub const ERRAND_NEED_SHARE: f64 = 0.6;
pub const ERRAND_SHOP_SHARE: f64 = 2.0 / 3.0;
/// A lodger's breakfast (minutes after waking) and how long before bed they go up.
pub const LODGE_BREAKFAST_MIN: [f64; 2] = [15.0, 45.0];
pub const LODGE_UP_MIN: [f64; 2] = [20.0, 60.0];
/// A carter's stall hours; a patron's browse share and lateness; a pilgrim's temple and a minstrel's playing hours.
pub const MARKET_STALL_H: [f64; 2] = [8.0, 13.5];
pub const PATRON_BROWSE_SHARE: f64 = 0.1;
pub const PATRON_LATE_MIN: f64 = 45.0;
pub const PILGRIM_TEMPLE_H: [f64; 2] = [8.5, 15.5];
pub const MINSTREL_PLAY_H: [f64; 2] = [18.5, 23.0];

/// What each trade's errands are for: the shop types it needs, by weight (`ERRAND_NEEDS`).
pub fn errand_needs(job: &str) -> &'static [(f64, f64)] {
    match job {
        "homemaker" => &[
            (bt::GENERAL_STORE, 4.0),
            (bt::CLOTHING_STORE, 2.0),
            (bt::ALCHEMIST, 1.0),
            (bt::FURNITURE_STORE, 1.0),
            (bt::PAWN_SHOP, 1.0),
        ],
        "crafter" => &[(bt::GENERAL_STORE, 3.0), (bt::PAWN_SHOP, 2.0), (bt::FURNITURE_STORE, 1.0), (bt::BANK, 1.0)],
        "keeper" => &[(bt::BANK, 3.0), (bt::GENERAL_STORE, 2.0)],
        "helper" => &[(bt::GENERAL_STORE, 3.0), (bt::BANK, 1.0)],
        "smith" => &[(bt::BANK, 2.0), (bt::GENERAL_STORE, 2.0), (bt::ALCHEMIST, 1.0)],
        "clerk" => &[(bt::GENERAL_STORE, 2.0), (bt::CLOTHING_STORE, 1.0), (bt::BOOKSELLER, 1.0)],
        "scholar" => &[(bt::LIBRARY, 3.0), (bt::BOOKSELLER, 2.0), (bt::ALCHEMIST, 1.0)],
        "guildsman" => &[(bt::ALCHEMIST, 2.0), (bt::BOOKSELLER, 1.0), (bt::ARMORER, 1.0), (bt::WEAPON_SMITH, 1.0)],
        "guard" => &[(bt::GENERAL_STORE, 2.0), (bt::ARMORER, 1.0), (bt::WEAPON_SMITH, 1.0), (bt::ALCHEMIST, 1.0)],
        "courtier" => &[(bt::GEM_STORE, 3.0), (bt::CLOTHING_STORE, 2.0), (bt::BANK, 2.0), (bt::BOOKSELLER, 1.0)],
        "merchant" => &[(bt::BANK, 3.0), (bt::GENERAL_STORE, 2.0), (bt::PAWN_SHOP, 2.0), (bt::GEM_STORE, 1.0)],
        "visitor" => &[
            (bt::GENERAL_STORE, 2.0),
            (bt::CLOTHING_STORE, 1.0),
            (bt::GEM_STORE, 1.0),
            (bt::PAWN_SHOP, 1.0),
            (bt::ALCHEMIST, 1.0),
            (bt::BOOKSELLER, 1.0),
        ],
        _ => &[],
    }
}

/// The minute an hour of `day` begins.
fn hour_of(day: f64, h: f64) -> f64 {
    day * DAY_MIN + round(h * 60.0)
}

/// `walkMinutes(a, b, mpm)`: a walk's minutes between two spots, none for the same cell, at least one.
pub fn walk_minutes(a: Option<&Spot>, b: Option<&Spot>, mpm: f64) -> f64 {
    let (Some(a), Some(b)) = (a, b) else { return 0.0 };
    let cells = ((a.cell[0] - b.cell[0]).abs() + (a.cell[1] - b.cell[1]).abs()) as f64;
    if cells == 0.0 {
        return 0.0;
    }
    max(1.0, ((cells * NAV_CELL * WALK_DETOUR + WALK_EXTRA_M) / max(0.1, mpm)).ceil())
}

fn wm(places: &Places, a: Option<SpotId>, b: Option<SpotId>, mpm: f64) -> f64 {
    walk_minutes(a.and_then(|i| places.spots.get(i)), b.and_then(|i| places.spots.get(i)), mpm)
}

fn code(roll: char) -> f64 {
    f64::from(roll as u32)
}

/// One of the watch's duty on a day: `shift` 0 day, 1 evening, 2 night, 3 off; `patrol` which of the company's
/// patrols, `pair` his place in it (none alone).
#[derive(Clone, Debug, PartialEq)]
pub struct WatchDuty {
    pub shift: f64,
    pub company: f64,
    pub rank: f64,
    pub kind: &'static str,
    pub post: Option<SpotId>,
    pub patrol: f64,
    pub pair: Option<u8>,
}

fn by_key(places: &Places, list: &mut [SpotId]) {
    list.sort_by(|a, b| text_order(&places.spot(*a).key, &places.spot(*b).key));
}

/// `watchDuty(res, places, day, size)`.
pub fn watch_duty(res: &Resident, places: &Places, day: f64, size: f64) -> WatchDuty {
    let company = res.slot % WATCH_ROTATION;
    let rank = (res.slot / WATCH_ROTATION).floor();
    let shift = (company + day) % WATCH_ROTATION;
    let mut exits = places.exits.clone();
    by_key(places, &mut exits);
    let posts = if size >= 3.0 { min(exits.len() as f64, size - 2.0) } else { 0.0 };
    if rank >= size && size >= 1.0 {
        let i = rank - size;
        let patrol = (max(1.0, size - posts) / 2.0).ceil() + (i / 2.0).floor();
        return WatchDuty { shift, company, rank, kind: "patrol", post: None, patrol, pair: Some((i % 2.0) as u8) };
    }
    if rank >= 2.0 && rank - 2.0 < posts {
        let turn = lw_seed(&[f64::from(res.town), f64::from(0x706f7374), company, day]) as usize % exits.len().max(1);
        let post = exits.get((rank as usize - 2 + turn) % exits.len().max(1)).copied();
        return WatchDuty { shift, company, rank, kind: "post", post, patrol: -1.0, pair: None };
    }
    let i = if rank < 2.0 { rank } else { rank - posts };
    let patrols = max(1.0, size - posts);
    let alone = patrols % 2.0 == 1.0 && i == patrols - 1.0;
    let pair = if alone { None } else { Some((i % 2.0) as u8) };
    WatchDuty { shift, company, rank, kind: "patrol", post: None, patrol: (i / 2.0).floor(), pair }
}

/// `patrolBeat(places, town, company, patrol, day, shift)`: a patrol's beat, a district of four to six spots walked as
/// a ring about their middle, apart from the spots of the shift's earlier patrols where the town has enough.
pub fn patrol_beat(places: &Places, town: u32, company: f64, patrol: f64, day: f64, shift: f64) -> Vec<SpotId> {
    let mut taken: Vec<SpotId> = Vec::new();
    let mut q = 0.0;
    loop {
        let beat = one_beat(places, town, company, q, day, shift, &taken);
        if q >= patrol {
            return beat;
        }
        for sp in beat {
            if !taken.contains(&sp) {
                taken.push(sp);
            }
        }
        q += 1.0;
    }
}

fn one_beat(
    places: &Places,
    town: u32,
    company: f64,
    patrol: f64,
    day: f64,
    shift: f64,
    taken: &[SpotId],
) -> Vec<SpotId> {
    let mut rng = lw_rng(&[f64::from(town), f64::from(0x62656174), company, patrol, day, shift]);
    let all: Vec<SpotId> = places.exits.iter().chain(&places.social).chain(&places.market).copied().collect();
    if all.is_empty() {
        return Vec::new();
    }
    let free: Vec<SpotId> =
        if taken.is_empty() { all.clone() } else { all.iter().copied().filter(|s| !taken.contains(s)).collect() };
    let pool = if free.len() >= 4 { free } else { all };
    let anchor = pool[((rng.next_f64() * pool.len() as f64).floor() as usize).min(pool.len() - 1)];
    let n = min(pool.len() as f64, roll_int(&mut rng, 4.0, 6.0)) as usize;
    let sp = |i: SpotId| places.spot(i);
    let ac = sp(anchor).cell;
    let gap = |i: SpotId| (sp(i).cell[0] - ac[0]).abs() + (sp(i).cell[1] - ac[1]).abs();
    let mut near = pool.clone();
    near.sort_by(|a, b| gap(*a).cmp(&gap(*b)).then_with(|| text_order(&sp(*a).key, &sp(*b).key)));
    near.truncate(n);
    let len = near.len() as f64;
    let cx = near.iter().fold(0.0, |a, i| a + sp(*i).x) / len;
    let cz = near.iter().fold(0.0, |a, i| a + sp(*i).z) / len;
    let bearing = |i: SpotId| atan2(sp(i).x - cx, sp(i).z - cz);
    dfo_js::sort_by(&mut near, |a, b| {
        (order(bearing(*a) - bearing(*b)).then_with(|| text_order(&sp(*a).key, &sp(*b).key))) as i8 as f64
    });
    near
}

/// A patrol's stop on the clock: where (none for a stop before the beat's first, as a tail begun off the beat has),
/// its place in the beat, from when, and for how long.
#[derive(Clone, Debug, PartialEq)]
pub struct Stop {
    pub at: Option<SpotId>,
    pub i: i64,
    pub from: f64,
    pub dur: f64,
}

/// `patrolStops(beat, rng, first, from, until, mpm, hold)`: a patrol's stops laid on the clock; `hold` keeps the last
/// to `until`, a stop too late to be made dropped first.
#[allow(clippy::too_many_arguments)]
pub fn patrol_stops(
    places: &Places,
    beat: &[SpotId],
    rng: &mut SeededRng,
    first: i64,
    from: f64,
    until: f64,
    mpm: f64,
    hold: bool,
) -> Vec<Stop> {
    let mut out: Vec<Stop> = Vec::new();
    let (mut t, mut i) = (from, first);
    let len = beat.len() as i64;
    // a JS `%` keeps the sign: index -1 reads no stop
    let at_of = |i: i64| usize::try_from(i % len.max(1)).ok().and_then(|k| beat.get(k).copied());
    while !beat.is_empty() && t < until {
        let at = at_of(i);
        let next = at_of(i + 1);
        let dur = roll_int(rng, PATROL_STOP_MIN, PATROL_STOP_MAX);
        out.push(Stop { at, i: i % len, from: t, dur });
        t += dur + wm(places, at, next, mpm);
        i += 1;
    }
    if hold {
        while out.len() > 1 && out.last().is_some_and(|l| l.from > until - MIN_STAY * 2.0) {
            out.pop();
        }
        if let Some(last) = out.last_mut() {
            last.dur = until - last.from;
        }
    }
    out
}

/// A watchman's mark: on duty (in uniform), and his place in a patrol's pair.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark {
    pub pair: Option<u8>,
}

/// Where one of the watch stands at the day's turn after a night shift, and what he keeps to 06:00.
#[derive(Clone, Debug, PartialEq)]
pub struct NightTail {
    pub at: SpotId,
    pub kind: &'static str,
    pub pair: Option<u8>,
    pub stops: Vec<Stop>,
}

/// `nightTail(res, places, day, size, mpm)`: read off the night's own plan.
pub fn night_tail(res: &Resident, places: &Places, day: f64, size: f64, mpm: f64) -> Option<NightTail> {
    let d = watch_duty(res, places, day, size);
    if d.shift != 2.0 {
        return None;
    }
    let night = day_plan(res, places, day, &PlanOptions { mpm, watch: size, ..PlanOptions::default() });
    let last = night.last()?;
    if last.duty != Some(true) {
        return None;
    }
    let at = last.at?;
    let d1 = (day + 1.0) * DAY_MIN + DAY_START_MIN;
    let morning = hour_of(day, WATCH_SHIFTS[2][1]);
    if last.kind == "post" {
        let stops = vec![Stop { at: Some(at), i: 0, from: d1, dur: morning - d1 }];
        return Some(NightTail { at, kind: "post", pair: None, stops });
    }
    let beat = patrol_beat(places, res.town, d.company, d.patrol, day, 2.0);
    let mut rng = lw_rng(&[f64::from(res.town), f64::from(0x7461696c), d.company, d.patrol, day]);
    // `beat.indexOf(last.at)`: -1 where the night ended on its walk home (a slow pace), its first stop none
    let first = beat.iter().position(|s| *s == at).map_or(-1, |i| i as i64);
    let stops = patrol_stops(places, &beat, &mut rng, first, d1, morning, mpm, true);
    Some(NightTail { at, kind: "watch", pair: d.pair, stops })
}

/// A walk out to the day's watch across the day's turn.
#[derive(Clone, Debug, PartialEq)]
pub struct MorningWalk {
    pub from: SpotId,
    pub to: SpotId,
    pub t0: f64,
    pub t1: f64,
    pub kind: &'static str,
    pub mark: Mark,
}

/// `morningWalk(res, places, day, size, mpm)`: one of the day's watch whose walk out is longer than the morning
/// leaves before the turn; none where the walk fits.
pub fn morning_walk(res: &Resident, places: &Places, day: f64, size: f64, mpm: f64) -> Option<MorningWalk> {
    let d = watch_duty(res, places, day, size);
    if d.shift != 0.0 {
        return None;
    }
    let home = res.home.and_then(|h| places.door(h))?;
    let to = if d.kind == "post" {
        d.post
    } else {
        patrol_beat(places, res.town, d.company, d.patrol, day, 0.0).first().copied()
    }?;
    let t1 = hour_of(day, WATCH_SHIFTS[0][0]);
    let t0 = t1 - wm(places, Some(home), Some(to), mpm);
    let kind = if d.kind == "post" { "post" } else { "watch" };
    (t0 < day * DAY_MIN + DAY_START_MIN).then_some(MorningWalk {
        from: home,
        to,
        t0,
        t1,
        kind,
        mark: Mark { pair: d.pair },
    })
}

/// A town's doors by the kind a favourite asks, and each spot's rank in the keys' order (`doorKinds`).
#[derive(Debug)]
pub struct DoorKinds {
    pub tavern: Vec<SpotId>,
    pub temple: Vec<SpotId>,
    pub halls: Vec<(f64, Vec<SpotId>)>,
    pub orders: Vec<SpotId>,
    pub shops: Vec<SpotId>,
    pub houses: Vec<SpotId>,
    pub outfitters: Vec<SpotId>,
    rank: HashMap<SpotId, usize>,
    pub social: Vec<SpotId>,
    pub market: Vec<SpotId>,
}

fn door_kinds(places: &Places) -> Rc<DoorKinds> {
    places.kinds.get_or_init(|| Rc::new(door_kinds_now(places))).clone()
}

fn door_kinds_now(places: &Places) -> DoorKinds {
    let (mut tavern, mut temple, mut shops, mut houses, mut outfitters) = (vec![], vec![], vec![], vec![], vec![]);
    let mut halls: Vec<(f64, Vec<SpotId>)> = Vec::new();
    for &(key, spot) in &places.doors {
        let t = places.types.get(key).unwrap_or(-1.0);
        if t == bt::TAVERN {
            tavern.push(spot);
        }
        if t == bt::TEMPLE {
            temple.push(spot);
        }
        if t == bt::GUILD_HALL {
            let f = places.factions.get(key).unwrap_or(0.0);
            match halls.iter_mut().find(|(g, _)| *g == f) {
                Some((_, list)) => list.push(spot),
                None => halls.push((f, vec![spot])),
            }
        }
        if has_shop_job(t) {
            shops.push(spot);
        }
        if t >= bt::HOUSE1 && t <= bt::HOUSE6 {
            houses.push(spot);
        }
        if t == bt::ARMORER || t == bt::WEAPON_SMITH || t == bt::ALCHEMIST {
            outfitters.push(spot);
        }
    }
    let mut spots: Vec<SpotId> = Vec::new();
    let all = places.doors.iter().map(|(_, s)| s).chain(&places.social).chain(&places.corners).chain(&places.squares);
    for s in all.chain(&places.market) {
        if !spots.contains(s) {
            spots.push(*s);
        }
    }
    by_key(places, &mut spots);
    let orders = halls.iter().filter(|(f, _)| is_order_faction(*f)).flat_map(|(_, l)| l.iter().copied()).collect();
    DoorKinds {
        tavern,
        temple,
        halls,
        orders,
        shops,
        houses,
        outfitters,
        rank: spots.iter().enumerate().map(|(i, s)| (*s, i)).collect(),
        social: places.social.iter().chain(&places.corners).copied().collect(),
        market: places.market.iter().chain(&places.squares).copied().collect(),
    }
}

/// `nearestOf(places, list, from)`: the spots by Manhattan nearness to `from`, the keys' order breaking a tie.
fn nearest_of(places: &Places, list: &[SpotId], from: Option<SpotId>) -> Vec<SpotId> {
    let mut out = list.to_vec();
    let Some(from) = from else { return out };
    let f = places.spot(from).cell;
    let kinds = door_kinds(places);
    let d = |i: &SpotId| {
        let c = places.spot(*i).cell;
        (c[0] - f[0]).abs() + (c[1] - f[1]).abs()
    };
    let rank = |i: &SpotId| kinds.rank.get(i).copied().unwrap_or(0) as i64;
    out.sort_by(|a, b| (d(a) - d(b)).cmp(&0).then_with(|| (rank(a) - rank(b)).cmp(&0)));
    out
}

/// `squareOf(res, places)`: the square's point a resident keeps to, their seed's alone.
pub fn square_of(res: &Resident, places: &Places) -> Option<SpotId> {
    let pts: Vec<SpotId> =
        if !places.squares.is_empty() { places.squares.clone() } else { places.square.into_iter().collect() };
    if pts.is_empty() {
        return None;
    }
    let s = lw_seed(&[f64::from(res.town), code(res.roll), res.slot, f64::from(0x73717561)]) as usize;
    Some(pts[s % pts.len()])
}

/// `isMageClass(cls)`, `isWarriorClass(cls)`: Daggerfall's classes in three runs of six.
pub fn is_mage_class(cls: Option<i32>) -> bool {
    cls.is_some_and(|c| c >= m::MAGE && c <= m::NIGHTBLADE)
}
pub fn is_warrior_class(cls: Option<i32>) -> bool {
    cls.is_some_and(|c| c >= m::MONK && c <= m::KNIGHT)
}

/// `GUILD_OF_TRADE`: the guild a trade's workplace keeps them in.
pub fn guild_of_trade(kind: f64) -> Option<f64> {
    if kind == bt::BOOKSELLER || kind == bt::LIBRARY || kind == bt::ALCHEMIST {
        Some(MAGES_GUILD)
    } else if kind == bt::ARMORER || kind == bt::WEAPON_SMITH {
        Some(FIGHTERS_GUILD)
    } else {
        None
    }
}

/// `guildHallOf(res, places, home)`: the hall of the guild their trade or class keeps them in, nearest home.
pub fn guild_hall_of(res: &Resident, places: &Places, home: Option<SpotId>) -> Option<SpotId> {
    if res.job == "guildsman" {
        return res.work.and_then(|w| places.door(w));
    }
    let kinds = door_kinds(places);
    let nearest = |list: Option<&Vec<SpotId>>| {
        list.filter(|l| !l.is_empty()).and_then(|l| nearest_of(places, l, home).first().copied())
    };
    let order = nearest(Some(&kinds.orders));
    if res.job == "courtier" {
        return order;
    }
    if res.cls == Some(m::KNIGHT) && order.is_some() {
        return order;
    }
    let by_trade = res.work.and_then(|w| guild_of_trade(places.types.get(w).unwrap_or(-1.0)));
    let guild = by_trade.or(if is_mage_class(res.cls) {
        Some(MAGES_GUILD)
    } else if is_warrior_class(res.cls) {
        Some(FIGHTERS_GUILD)
    } else {
        None
    })?;
    nearest(kinds.halls.iter().find(|(f, _)| *f == guild).map(|(_, l)| l))
}

/// `guildDay(res, day, days)`: whether a member keeps `day` at their hall - the first `days` of their guild days.
pub fn guild_day(res: &Resident, day: f64, days: f64) -> bool {
    let w = f64::from(lw_seed(&[f64::from(res.town), code(res.roll), res.slot, f64::from(0x67696c64)]) % 7);
    let d = ((day % 7.0) + 7.0) % 7.0;
    // `slice(0, days)`: a negative count drops from the end
    let n = if days >= 0.0 { days.min(3.0) } else { (3.0 + days).max(0.0) } as usize;
    GUILD_DAY_OFFSETS[..n].iter().any(|o| d == (w + o) % 7.0)
}

/// A hall's chapter's band, by its faction (the host's, off the chapter sheet).
pub type BandOf<'a> = &'a dyn Fn(f64) -> Option<String>;

/// `hallGuildDays(places, hall, bandOf)`: a hall's guild days by its chapter's band.
pub fn hall_guild_days(places: &Places, hall: Option<SpotId>, band_of: Option<BandOf>) -> f64 {
    let building = hall.and_then(|h| places.spot(h).building);
    let (Some(band_of), Some(b)) = (band_of, building) else { return GUILD_DAYS };
    let band = band_of(places.factions.get(b).unwrap_or(0.0));
    if band.as_deref() == Some("shut") {
        return GUILD_DAYS_SHUT;
    }
    let band = band.unwrap_or_default();
    GUILD_DAYS_BY_BAND.iter().find(|(k, _)| *k == band).map_or(GUILD_DAYS, |(_, d)| *d)
}

/// `errandShop(job, places, shops, rng)`: the shop an errand of `job` takes one into, of `shops` (the nearest first).
pub fn errand_shop(job: &str, places: &Places, shops: &[SpotId], rng: &mut SeededRng) -> Option<SpotId> {
    let type_of = |s: &SpotId| places.types.get(places.spot(*s).building.unwrap_or(-1.0));
    let needs: Vec<(Vec<SpotId>, f64)> = errand_needs(job)
        .iter()
        .map(|(t, w)| (shops.iter().copied().filter(|s| type_of(s) == Some(*t)).collect::<Vec<_>>(), *w))
        .filter(|(l, _)| !l.is_empty())
        .collect();
    if needs.is_empty() || rng.next_f64() >= ERRAND_NEED_SHARE {
        if shops.is_empty() {
            return None;
        }
        let i = (rng.next_f64() * min(4.0, shops.len() as f64)).floor() as usize;
        return shops.get(i).copied();
    }
    let mut r = rng.next_f64() * needs.iter().fold(0.0, |n, (_, w)| n + w);
    let mut list = &needs[needs.len() - 1].0;
    for (l, w) in &needs {
        if r < *w {
            list = l;
            break;
        }
        r -= w;
    }
    list.get((rng.next_f64() * min(2.0, list.len() as f64)).floor() as usize).copied()
}

/// `isLodger(res, places, home)`: one who lodges at a tavern and is not its own staff.
pub fn is_lodger(res: &Resident, places: &Places, home: Option<SpotId>) -> bool {
    let Some(b) = home.and_then(|h| places.spot(h).building) else { return false };
    places.types.get(b) == Some(bt::TAVERN) && res.work != Some(b)
}

/// A resident's favourite places, the same every day.
#[derive(Clone, Debug, PartialEq)]
pub struct Favourites {
    pub social: Vec<SpotId>,
    pub tavern: Option<SpotId>,
    pub temple: Option<SpotId>,
    pub guild: Option<SpotId>,
    pub market: Option<SpotId>,
    pub shops: Vec<SpotId>,
    pub square: Option<SpotId>,
}

/// `favourites(res, places, home)`: kept by the places under the resident's town, roll, slot and home, as the JS
/// keeps them (a newcomer holding a place reads the first holder's).
pub fn favourites(res: &Resident, places: &Places, home: Option<SpotId>) -> Rc<Favourites> {
    let home_key = home.map(|h| places.spot(h).key.clone()).unwrap_or_default();
    let key = format!("{}|{}|{}|{home_key}", res.town, res.roll, number_to_string(res.slot));
    if let Some(f) = places.favourites.borrow().get(&key) {
        return f.clone();
    }
    let f = Rc::new(favourites_now(res, places, home));
    places.favourites.borrow_mut().insert(key, f.clone());
    f
}

fn favourites_now(res: &Resident, places: &Places, home: Option<SpotId>) -> Favourites {
    let mut rng = lw_rng(&[f64::from(res.town), code(res.roll), res.slot, f64::from(0x666176)]);
    let near = |rng: &mut SeededRng, list: &[SpotId], n: f64| -> Option<SpotId> {
        if list.is_empty() {
            return None;
        }
        list.get((rng.next_f64() * min(list.len() as f64, n)).floor() as usize).copied()
    };
    let kinds = door_kinds(places);
    let by_near = |list: &[SpotId]| nearest_of(places, list, home);
    let sq = square_of(res, places);
    let own = |s: Option<SpotId>| match s {
        Some(i) if places.spot(i).kind == "square" => sq,
        s => s,
    };
    let social = by_near(&kinds.social);
    let s1 = if places.square.is_some() && rng.next_f64() < SQUARE_LIKE {
        sq
    } else {
        own(near(&mut rng, &social, SOCIAL_NEAR))
    };
    let rest: Vec<SpotId> = social.iter().copied().filter(|s| own(Some(*s)) != s1).collect();
    let s2 = own(near(&mut rng, &rest, SOCIAL_NEAR)).or(s1);
    let market = by_near(&kinds.market);
    let tavern = near(&mut rng, &by_near(&kinds.tavern), 2.0);
    let temple = near(&mut rng, &by_near(&kinds.temple), 2.0);
    let guild = guild_hall_of(res, places, home);
    let market = own(near(&mut rng, &market, SOCIAL_NEAR));
    Favourites {
        social: [s1, s2].into_iter().flatten().collect(),
        tavern,
        temple,
        guild,
        market,
        shops: by_near(&kinds.shops),
        square: sq,
    }
}

/// A window the roads hold the resident: `exit` the exit facing the road, `armed` geared at home first, `halt` a
/// stranger's minutes halted at a gate the watch keeps on the way in.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Away {
    pub t0: f64,
    pub t1: f64,
    pub exit: Option<SpotId>,
    pub armed: bool,
    pub halt: f64,
}

/// A patron's visit to a trader's house (src/systems/livingWorld/patrons.js).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Errand {
    pub at: Option<SpotId>,
    pub from: f64,
    pub dur: f64,
}

/// `dayPlan`'s options: the walking pace (metres a minute), the road's windows, a visitor lodging at `home`, the
/// watch's strength a shift, a hall's chapter band, a patron's errands, and the public traders' doors to browse.
#[derive(Clone, Copy)]
pub struct PlanOptions<'a> {
    pub mpm: f64,
    pub away: &'a [Away],
    pub visitor: bool,
    pub home: Option<SpotId>,
    pub watch: f64,
    pub band_of: Option<BandOf<'a>>,
    pub errands: &'a [Errand],
    pub browse: &'a [SpotId],
}

impl Default for PlanOptions<'_> {
    fn default() -> Self {
        PlanOptions {
            mpm: 0.0,
            away: &[],
            visitor: false,
            home: None,
            watch: 1.0,
            band_of: None,
            errands: &[],
            browse: &[],
        }
    }
}

/// One entry of a day: minutes on the clock; a walk carries `from` and `to`, `at` its end; `duty` one of the watch on
/// duty, `pair` his place in a patrol's pair (`Some(None)` alone); `armed` a walk to or from the road armed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Entry {
    pub kind: &'static str,
    pub at: Option<SpotId>,
    pub t0: f64,
    pub t1: f64,
    pub from: Option<SpotId>,
    pub to: Option<SpotId>,
    pub armed: Option<bool>,
    pub duty: Option<bool>,
    pub pair: Option<Option<u8>>,
}

/// An entry's spread-in fields (the JS's `{ ...a, ...b }`: a later one wins where it is set).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Extra {
    from: Option<SpotId>,
    to: Option<SpotId>,
    armed: Option<bool>,
    duty: Option<bool>,
    pair: Option<Option<u8>>,
}

impl Extra {
    fn mark(m: Option<Mark>) -> Extra {
        m.map_or(Extra::default(), |m| Extra { duty: Some(true), pair: Some(m.pair), ..Extra::default() })
    }
    fn then(self, b: Extra) -> Extra {
        Extra {
            from: b.from.or(self.from),
            to: b.to.or(self.to),
            armed: b.armed.or(self.armed),
            duty: b.duty.or(self.duty),
            pair: b.pair.or(self.pair),
        }
    }
}

/// What the day means to do, before the clock lays it.
#[derive(Clone, Debug, PartialEq)]
pub struct Intent {
    pub kind: &'static str,
    pub at: Option<SpotId>,
    pub from: f64,
    pub dur: f64,
    pub until: Option<f64>,
    pub slack: Option<f64>,
    pub mark: Option<Mark>,
}

struct Planner<'a> {
    res: &'a Resident,
    places: &'a Places,
    fav: Rc<Favourites>,
    rng: SeededRng,
    brng: Option<SeededRng>,
    browse: &'a [SpotId],
    home: SpotId,
    job: &'static str,
    intents: Vec<Intent>,
}

impl Planner<'_> {
    fn draw(&mut self) -> f64 {
        self.rng.next_f64()
    }
    fn roll(&mut self, lo: f64, hi: f64) -> f64 {
        roll_int(&mut self.rng, lo, hi)
    }
    #[allow(clippy::too_many_arguments)]
    fn i(
        &mut self,
        kind: &'static str,
        at: Option<SpotId>,
        from: f64,
        dur: f64,
        until: Option<f64>,
        slack: Option<f64>,
        mark: Option<Mark>,
    ) {
        let Some(at) = at else { return };
        let at = if self.places.spot(at).kind == "square" && mark.is_none() { self.fav.square } else { Some(at) };
        self.intents.push(Intent { kind, at, from, dur, until, slack, mark });
    }
    fn go(&mut self, kind: &'static str, at: Option<SpotId>, from: f64, dur: f64) {
        self.i(kind, at, from, dur, None, None, None);
    }
    fn pick_social(&mut self) -> Option<SpotId> {
        let list: Vec<Option<SpotId>> =
            if self.fav.social.is_empty() { vec![None] } else { self.fav.social.iter().map(|s| Some(*s)).collect() };
        pick_of(&mut self.rng, &list).copied().flatten()
    }
    fn stroll(&mut self, from: f64) {
        let p = self.places;
        let spots: Vec<SpotId> = p.social.iter().chain(&p.corners).chain(&p.market).copied().collect();
        if spots.len() < 2 {
            return;
        }
        let n = spots.len() as f64;
        let a = spots[(self.draw() * n).floor() as usize];
        let mut b = spots[(self.draw() * n).floor() as usize];
        if b == a {
            let i = spots.iter().position(|s| *s == a).unwrap_or(0);
            b = spots[(i + 1) % spots.len()];
        }
        let d = self.roll(6.0, 15.0);
        self.go("social", Some(a), from, d);
        let d = self.roll(6.0, 15.0);
        self.go("market", Some(b), from + 20.0, d);
    }
    fn evening(&mut self, at: f64) {
        let from = at + self.roll(0.0, EVENING_SPREAD_MIN);
        let res = self.res;
        if res.social > 0.3 {
            let s = self.pick_social();
            let d = self.roll(30.0, 90.0);
            self.go("social", s, from, d);
        }
        if res.drink > TAVERN_DRINK && self.draw() < 0.75 {
            let d = self.roll(90.0, 180.0);
            self.go("tavern", self.fav.tavern, from + 60.0, d);
        } else if res.pious > 0.7 && self.draw() < 0.6 {
            let d = self.roll(30.0, 60.0);
            self.go("temple", self.fav.temple, from + 30.0, d);
        } else if res.social > 0.75 && self.draw() < 0.3 {
            let houses: Vec<SpotId> =
                door_kinds(self.places).houses.iter().copied().filter(|s| *s != self.home).collect();
            if !houses.is_empty() {
                let h = houses[(self.draw() * houses.len() as f64).floor() as usize];
                let d = self.roll(60.0, 120.0);
                self.go("visit", Some(h), from + 45.0, d);
            }
        }
    }
    fn errand(&mut self, from: f64) {
        if let Some(b) = self.brng.as_mut() {
            if b.next_f64() < PATRON_BROWSE_SHARE {
                let n = self.browse.len();
                let at = self.browse.get((b.next_f64() * n as f64).floor() as usize % n.max(1)).copied();
                let dur = 10.0 + (b.next_f64() * 15.0).floor();
                self.go("shop", at, from, dur);
                return;
            }
        }
        if self.draw() < ERRAND_SHOP_SHARE && !self.fav.shops.is_empty() {
            let shops = self.fav.shops.clone();
            let at = errand_shop(self.job, self.places, &shops, &mut self.rng);
            let d = self.roll(15.0, 35.0);
            self.go("shop", at, from, d);
        } else {
            let d = self.roll(20.0, 40.0);
            self.go("market", self.fav.market, from, d);
        }
    }
}

/// `dayPlan(res, places, day, opts)`: `res`'s entries for `day` (the living day begins at `day * 1440 + 240`).
pub fn day_plan(res: &Resident, places: &Places, day: f64, o: &PlanOptions) -> Vec<Entry> {
    let d0 = day * DAY_MIN + DAY_START_MIN;
    let d1 = d0 + DAY_MIN;
    let mpm = o.mpm;
    let Some(home) = o.home.or_else(|| res.home.and_then(|h| places.door(h))) else {
        return vec![Entry { kind: "home", t0: d0, t1: d1, ..Entry::default() }];
    };
    let rng = lw_rng(&[f64::from(res.town), code(res.roll), res.slot, day]);
    let fav = favourites(res, places, Some(home));
    let work = res.work.and_then(|w| places.door(w));
    let h = |hh: f64| hour_of(day, hh);
    let job: &'static str = if o.visitor {
        match res.job.as_str() {
            "carter" => "carter-visit",
            "minstrel" => "minstrel-visit",
            "pilgrim" => "pilgrim-visit",
            _ => "visitor",
        }
    } else {
        static_job(&res.job)
    };
    let brng = (!o.browse.is_empty())
        .then(|| lw_rng(&[f64::from(res.town), code(res.roll), res.slot, day, f64::from(0x62726f77)]));
    let mut p = Planner { res, places, fav, rng, brng, browse: o.browse, home, job, intents: Vec::new() };
    let shift = if res.job == "guard" && !o.visitor { watch_duty(res, places, day, o.watch).shift } else { -1.0 };
    let mut wake = match res.temper {
        0 => h(5.0 + p.draw()),
        2 => h(8.0 + p.draw() * 2.0),
        _ => h(6.0 + p.draw() * 1.5),
    };
    let mut bed = match res.temper {
        0 => h(20.0 + p.draw()),
        2 => h(24.5 + p.draw() * 1.5),
        _ => h(21.5 + p.draw() * 1.5),
    };
    if shift == 0.0 {
        wake = h(5.0 + p.draw() * 0.5);
        bed = h(21.0 + p.draw());
    } else if shift == 1.0 {
        wake = h(9.0 + p.draw());
        bed = h(23.0 + p.draw());
    } else if shift == 2.0 {
        wake = h(10.5 + p.draw());
        bed = h(WATCH_SHIFTS[2][1]);
    } else if shift == 3.0 {
        wake = h(13.0 + p.draw());
        bed = h(21.5 + p.draw());
    }
    let start_out = if shift == 3.0 { night_tail(res, places, day - 1.0, o.watch, mpm) } else { None };
    let walk_in = if shift == 0.0 { morning_walk(res, places, day, o.watch, mpm) } else { None };
    let walk_out = if shift == 3.0 { morning_walk(res, places, day + 1.0, o.watch, mpm) } else { None };
    let lodger = is_lodger(res, places, Some(home));
    let fav = p.fav.clone();
    let square = places.square;
    let lodge_up = |p: &mut Planner| -> Option<f64> {
        if lodger {
            Some(bed - p.roll(LODGE_UP_MIN[0], LODGE_UP_MIN[1]))
        } else {
            None
        }
    };
    match job {
        "keeper" | "smith" | "clerk" | "scholar" | "helper" | "guildsman" => {
            if p.draw() < 0.25 {
                p.errand(wake + 30.0);
            }
            let shut =
                job == "guildsman" && work.is_some() && hall_guild_days(places, work, o.band_of) == GUILD_DAYS_SHUT;
            let at = if shut { Some(home) } else { work.or(Some(home)) };
            p.go("work", at, h(if job == "smith" { 7.0 } else { 8.0 }), 240.0);
            let lunch = p.draw();
            if lunch < 0.3 {
                p.go("tavern", fav.tavern, h(12.0), 45.0);
            } else if lunch < 0.5 {
                p.go("market", fav.market, h(12.0), 30.0);
            }
            p.i("work", at, h(12.5), 330.0, Some(h(18.0)), None, None);
            if fav.guild.is_some()
                && job != "guildsman"
                && guild_day(res, day, hall_guild_days(places, fav.guild, o.band_of))
            {
                let d = p.roll(60.0, 120.0);
                p.go("guild", fav.guild, h(18.0), d);
            }
            p.evening(h(18.0));
        }
        "crafter" => {
            if p.draw() < 0.7 {
                p.errand(h(9.0));
            }
            if p.draw() < 0.5 {
                let at = if p.draw() < 0.5 { square.or(fav.market) } else { fav.market };
                let d = p.roll(60.0, 150.0);
                p.go("stall", at, h(13.0), d);
            } else if p.draw() < 0.5 {
                p.errand(h(14.0));
            }
            p.evening(h(18.0));
        }
        "homemaker" => {
            let t = h(MARKET_HOURS[0] + p.draw() * (MARKET_HOURS[1] - MARKET_HOURS[0]));
            let d = p.roll(45.0, 90.0);
            p.go("market", fav.market, t, d);
            p.errand(h(11.0));
            if res.social > 0.5 {
                p.stroll(h(13.0));
            }
            if res.pious > 0.6 {
                let d = p.roll(30.0, 60.0);
                p.go("temple", fav.temple, h(15.0), d);
            }
            if res.social > 0.3 {
                let s = p.pick_social();
                let d = p.roll(45.0, 120.0);
                p.go("social", s, h(16.0), d);
            }
            p.evening(h(18.5));
        }
        "labourer" | "courier" => {
            let mut t = h(7.0);
            let mut lunch = false;
            let n = p.roll(3.0, 5.0);
            let mut i = 0.0;
            while i < n {
                let shop = !fav.shops.is_empty() && p.draw() < 0.3;
                let spots: Vec<SpotId> = places.market.iter().chain(&places.social).copied().collect();
                let at = if shop {
                    Some(fav.shops[(p.draw() * fav.shops.len() as f64).floor() as usize])
                } else if !spots.is_empty() {
                    Some(spots[(p.draw() * spots.len() as f64).floor() as usize])
                } else {
                    None
                };
                let dur = p.roll(25.0, 60.0);
                p.go(if shop { "work" } else { "stall" }, at, t, dur);
                t += 120.0;
                if i == 1.0 {
                    lunch = p.draw() < 0.3;
                }
                if i == 2.0 && lunch {
                    p.go("tavern", fav.tavern, t - 120.0 + dur, 30.0);
                }
                i += 1.0;
            }
            p.evening(h(18.0));
        }
        "carter" | "hunter" | "farmer" => {
            let exit = exit_nearest(places, places.spot(home).cell);
            p.i("fields", exit, h(6.0), 660.0, Some(h(17.0)), None, None);
            p.evening(h(18.0));
        }
        "fisher" | "sailor" => {
            let dock = if places.dock.is_empty() {
                None
            } else {
                let s = lw_seed(&[f64::from(res.town), res.slot]) as usize;
                Some(places.dock[s % places.dock.len()])
            };
            let sailor = job == "sailor";
            let at = dock.or_else(|| exit_nearest(places, places.spot(home).cell));
            let kind = if dock.is_some() { "dock" } else { "fields" };
            p.i(
                kind,
                at,
                h(if sailor { 6.0 } else { 5.5 }),
                450.0,
                Some(h(if sailor { 15.0 } else { 13.0 })),
                None,
                None,
            );
            if !sailor {
                let at = if p.draw() < 0.5 { square.or(fav.market) } else { fav.market };
                let d = p.roll(60.0, 90.0);
                p.go("stall", at, h(14.0), d);
            }
            if sailor && res.drink > 0.3 {
                let d = p.roll(120.0, 240.0);
                p.go("tavern", fav.tavern, h(16.0), d);
            }
            p.evening(h(18.5));
        }
        "beggar" => {
            p.go("beg", fav.social.first().copied(), h(8.0), 240.0);
            p.go("market", fav.market, h(12.0), 30.0);
            let second = fav.social.get(1).or(fav.social.first()).copied();
            p.i("beg", second, h(13.0), 300.0, Some(h(18.0)), None, None);
        }
        "innkeeper" | "server" => {
            if p.draw() < 0.6 {
                let d = p.roll(30.0, 45.0);
                p.go("market", fav.market, h(10.5), d);
            }
            p.i("work", work.or(Some(home)), h(11.0), 900.0, Some(bed), None, None);
        }
        "priest" => {
            if p.draw() < 0.4 {
                let temple_b = fav.temple.and_then(|t| places.spot(t).building);
                let at = fav
                    .temple
                    .and_then(|_| places.social.iter().copied().find(|s| places.spot(*s).building == temple_b));
                let d = p.roll(30.0, 60.0);
                p.go("social", at, h(8.0), d);
            }
            if p.draw() < 0.3 {
                let d = p.roll(20.0, 30.0);
                p.go("market", fav.market, h(10.0), d);
            }
            p.i("work", work.or(Some(home)), h(11.0), 600.0, Some(bed), None, None);
        }
        "noble" | "courtier" => {
            if p.draw() < 0.35 {
                let d = p.roll(30.0, 60.0);
                p.go("social", square, h(15.0), d);
            }
            if fav.guild.is_some() && guild_day(res, day, hall_guild_days(places, fav.guild, o.band_of)) {
                let d = p.roll(60.0, 120.0);
                p.go("guild", fav.guild, h(16.5), d);
            }
        }
        "guard" => {
            let duty = watch_duty(res, places, day, o.watch);
            let mark = Some(Mark { pair: duty.pair });
            if duty.shift == 3.0 {
                if let Some(s) = &start_out {
                    let m = Some(Mark { pair: s.pair });
                    for st in &s.stops {
                        p.i(s.kind, st.at, st.from, st.dur, None, Some(f64::INFINITY), m);
                    }
                }
                p.evening(h(18.0));
            } else if let Some([s0, s1]) = WATCH_SHIFTS.get(duty.shift as usize).copied().filter(|_| duty.shift >= 0.0)
            {
                let (from, until) = (h(s0), min(h(s1), d1));
                if duty.shift == 2.0 {
                    p.errand(h(15.0));
                    if res.social > 0.4 {
                        let s = p.pick_social();
                        let d = p.roll(30.0, 75.0);
                        p.go("social", s, h(17.5), d);
                    }
                }
                if duty.kind == "post" {
                    p.i("post", duty.post, from, until - from, Some(until), Some(f64::INFINITY), mark);
                } else {
                    let beat = patrol_beat(places, res.town, duty.company, duty.patrol, day, duty.shift);
                    let parts =
                        [f64::from(res.town), f64::from(0x73746f70), duty.company, duty.patrol, day, duty.shift];
                    let stops = patrol_stops(places, &beat, &mut lw_rng(&parts), 0, from, until, mpm, true);
                    for s in stops {
                        p.i("watch", s.at, s.from, s.dur, Some(until), Some(f64::INFINITY), mark);
                    }
                }
                if duty.shift == 0.0 {
                    p.evening(h(17.5));
                }
            }
        }
        "merchant" => {
            p.i("stall", square.or(fav.market), h(8.0), 300.0, Some(h(13.0)), None, None);
            p.go("tavern", fav.tavern, h(13.0), 45.0);
            let mut i = 0.0;
            while i < 2.0 && !fav.shops.is_empty() {
                let at = errand_shop(job, places, &fav.shops, &mut p.rng);
                let d = p.roll(30.0, 50.0);
                p.go("shop", at, h(14.5 + i), d);
                i += 1.0;
            }
            let d = p.roll(120.0, 200.0);
            p.go("tavern", fav.tavern, h(19.0), d);
        }
        "patrol" | "retainer" | "mercenary" => {
            let d = p.roll(60.0, 120.0);
            p.go("social", square.or(fav.social.first().copied()), h(10.0), d);
            p.go("tavern", fav.tavern, h(13.0), 60.0);
            let stay = p.roll(60.0, 120.0);
            if hall_guild_days(places, fav.guild, o.band_of) != GUILD_DAYS_SHUT {
                p.go("guild", fav.guild, h(15.0), stay);
            }
            let d = p.roll(120.0, 240.0);
            p.go("tavern", fav.tavern, h(19.0), d);
        }
        "adventurer" => {
            if p.draw() < 0.3 {
                let d = p.roll(20.0, 40.0);
                p.go("temple", fav.temple, h(9.0), d);
            }
            let outfitters = nearest_of(places, &door_kinds(places).outfitters, Some(home));
            if !outfitters.is_empty() && p.draw() < 0.6 {
                let at = outfitters[(p.draw() * min(3.0, outfitters.len() as f64)).floor() as usize];
                let d = p.roll(30.0, 60.0);
                p.go("shop", Some(at), h(10.0), d);
            }
            if hall_guild_days(places, fav.guild, o.band_of) != GUILD_DAYS_SHUT {
                p.go("guild", fav.guild, h(11.5), 60.0);
            }
            let d = p.roll(60.0, 120.0);
            p.go("social", square.or(fav.social.first().copied()), h(14.0), d);
            let d = p.roll(180.0, 300.0);
            let until = lodge_up(&mut p);
            p.i("tavern", if lodger { Some(home) } else { fav.tavern }, h(18.5), d, until, None, None);
        }
        "pilgrim" => {
            p.go("temple", fav.temple, h(7.0), 60.0);
            let d = p.roll(30.0, 60.0);
            p.go("market", fav.market, h(10.0), d);
            if res.social > 0.5 {
                p.stroll(h(12.5));
            }
            if res.social > 0.4 {
                let d = p.roll(30.0, 60.0);
                p.go("social", fav.social.first().copied(), h(15.0), d);
            }
            p.go("temple", fav.temple, h(17.0), 45.0);
        }
        "pilgrim-visit" => {
            let d = p.roll(150.0, 210.0);
            p.go("temple", fav.temple, h(PILGRIM_TEMPLE_H[0]), d);
            let d = p.roll(30.0, 60.0);
            p.go("market", fav.market, h(13.0), d);
            let d = p.roll(90.0, 120.0);
            p.go("temple", fav.temple, h(PILGRIM_TEMPLE_H[1]), d);
            let d = p.roll(90.0, 150.0);
            let until = lodge_up(&mut p);
            p.i("tavern", if lodger { Some(home) } else { fav.tavern }, h(19.5), d, until, None, None);
        }
        "carter-visit" => {
            let dur = (MARKET_STALL_H[1] - MARKET_STALL_H[0]) * 60.0;
            let at = square.or(fav.market);
            p.i("stall", at, h(MARKET_STALL_H[0]), dur, Some(h(MARKET_STALL_H[1])), Some(f64::INFINITY), None);
        }
        "minstrel" | "minstrel-visit" => {
            let d = p.roll(30.0, 60.0);
            p.go("market", fav.market, h(11.0), d);
            let visiting = job == "minstrel-visit" && lodger;
            let room = if visiting { Some(home) } else { fav.tavern };
            let dur = (MINSTREL_PLAY_H[1] - MINSTREL_PLAY_H[0]) * 60.0;
            let until = if visiting { Some(bed - p.roll(LODGE_UP_MIN[0], LODGE_UP_MIN[1])) } else { None };
            p.i("tavern", room, h(MINSTREL_PLAY_H[0]), dur, until, None, None);
        }
        "visitor" => {
            let d = p.roll(30.0, 60.0);
            p.go("market", fav.market, h(9.0), d);
            if !fav.shops.is_empty() {
                let at = errand_shop(job, places, &fav.shops, &mut p.rng);
                let d = p.roll(30.0, 60.0);
                p.go("shop", at, h(10.5), d);
            }
            if res.pious > 0.5 {
                let d = p.roll(30.0, 45.0);
                p.go("temple", fav.temple, h(13.0), d);
            }
            let d = p.roll(45.0, 90.0);
            p.go("social", square.or(fav.social.first().copied()), h(15.0), d);
            let d = p.roll(180.0, 300.0);
            let until = lodge_up(&mut p);
            p.i("tavern", if lodger { Some(home) } else { fav.tavern }, h(18.0), d, until, None, None);
        }
        _ => p.evening(h(18.0)),
    }
    for e in o.errands {
        if e.at.is_some() {
            patron_errand(places, &mut p.intents, e, mpm);
        }
    }
    if res.temper == 0 && res.social > 0.6 && job != "guard" && job != "farmer" && job != "fisher" {
        let at = p.intents.len();
        p.stroll(wake + 20.0);
        let moved = p.intents.len() - at;
        p.intents.rotate_right(moved);
    }
    if lodger {
        let at = p.intents.len();
        let t = wake + p.roll(LODGE_BREAKFAST_MIN[0], LODGE_BREAKFAST_MIN[1]);
        let d = p.roll(20.0, 40.0);
        p.go("tavern", Some(home), t, d);
        let moved = p.intents.len() - at;
        p.intents.rotate_right(moved);
    }
    let start = match (&start_out, &walk_in) {
        (Some(s), _) => Some(Start { at: s.at, kind: s.kind, mark: Some(Mark { pair: s.pair }), walk: None }),
        (None, Some(w)) => Some(Start { at: w.to, kind: w.kind, mark: Some(w.mark), walk: Some(w.clone()) }),
        _ => None,
    };
    let s = Schedule { d0, d1, wake, bed, home, mpm, away: o.away, start, end: walk_out };
    schedule(places, &p.intents, &s)
}

/// The jobs as the plan names them (a job it does not know plans the evening alone).
fn static_job(job: &str) -> &'static str {
    const KNOWN: [&str; 31] = [
        "keeper",
        "smith",
        "clerk",
        "scholar",
        "helper",
        "guildsman",
        "crafter",
        "homemaker",
        "labourer",
        "courier",
        "carter",
        "hunter",
        "farmer",
        "fisher",
        "sailor",
        "beggar",
        "innkeeper",
        "server",
        "priest",
        "noble",
        "courtier",
        "guard",
        "merchant",
        "patrol",
        "retainer",
        "mercenary",
        "adventurer",
        "pilgrim",
        "minstrel",
        "pedlar",
        "resident",
    ];
    KNOWN.iter().find(|k| **k == job).copied().unwrap_or("other")
}

/// `patronErrand(intents, e, mpm)`: a patron's errand laid among the intents in its minute's place, the stay before it
/// cut to leave in time and taken up again after.
fn patron_errand(places: &Places, intents: &mut Vec<Intent>, e: &Errand, mpm: f64) {
    let k = intents.iter().position(|it| it.from >= e.from).unwrap_or(intents.len());
    let mut add = vec![Intent {
        kind: "shop",
        at: e.at,
        from: e.from,
        dur: e.dur,
        until: Some(e.from + e.dur + PATRON_LATE_MIN),
        slack: None,
        mark: None,
    }];
    if k > 0 {
        let prev = &mut intents[k - 1];
        if prev.at.is_some() && prev.mark.is_none() {
            let end = min(prev.from + prev.dur, prev.until.unwrap_or(f64::INFINITY));
            let leave = e.from - wm(places, prev.at, e.at, mpm);
            if end > leave {
                let back = e.from + e.dur + wm(places, e.at, prev.at, mpm);
                if end - back >= MIN_STAY {
                    add.push(Intent { from: back, dur: end - back, ..prev.clone() });
                }
                prev.until = Some(min(prev.until.unwrap_or(f64::INFINITY), leave));
            }
        }
    }
    let tail = intents.split_off(k);
    intents.extend(add);
    intents.extend(tail);
}

/// Where a day begins when it is not at home: the morning after the night's watch (his post or patrol's stop), or on
/// the walk out begun the night before.
#[derive(Clone, Debug, PartialEq)]
pub struct Start {
    pub at: SpotId,
    pub kind: &'static str,
    pub mark: Option<Mark>,
    pub walk: Option<MorningWalk>,
}

/// `schedule`'s frame: the day's bounds, waking and bedtime, home, pace, the road's windows, where it starts and the
/// walk out it ends with.
pub struct Schedule<'a> {
    pub d0: f64,
    pub d1: f64,
    pub wake: f64,
    pub bed: f64,
    pub home: SpotId,
    pub mpm: f64,
    pub away: &'a [Away],
    pub start: Option<Start>,
    pub end: Option<MorningWalk>,
}

struct Clock<'a> {
    places: &'a Places,
    s: &'a Schedule<'a>,
    out: Vec<Entry>,
    at: Option<SpotId>,
    at_kind: &'static str,
    at_mark: Option<Mark>,
    cursor: f64,
}

impl Clock<'_> {
    fn walk(&self, a: Option<SpotId>, b: Option<SpotId>) -> f64 {
        wm(self.places, a, b, self.s.mpm)
    }
    fn push(&mut self, kind: &'static str, at: Option<SpotId>, t0: f64, t1: f64, x: Extra) {
        if !(t1 > t0) {
            return;
        }
        if let Some(last) = self.out.last_mut() {
            if kind != "walk"
                && last.kind == kind
                && last.at == at
                && last.t1 == t0
                && last.armed.unwrap_or(false) == x.armed.unwrap_or(false)
            {
                last.t1 = t1;
                return;
            }
        }
        self.out.push(Entry { kind, at, t0, t1, from: x.from, to: x.to, armed: x.armed, duty: x.duty, pair: x.pair });
    }
    fn fill(&mut self, t: f64) {
        let t = min(t, self.s.d1);
        if !(t > self.cursor) {
            return;
        }
        let home = Some(self.s.home);
        if self.at == home {
            let (c, wake, bed) = (self.cursor, self.s.wake, self.s.bed);
            for (a, b, k) in
                [(c, min(t, wake), "sleep"), (max(c, wake), min(t, bed), "home"), (max(c, bed), t, "sleep")]
            {
                if b > a {
                    self.push(k, home, a, b, Extra::default());
                }
            }
        } else {
            self.push(self.at_kind, self.at, self.cursor, t, Extra::mark(self.at_mark));
        }
        self.cursor = t;
    }
    fn go(&mut self, to: Option<SpotId>, by: f64, extra: Extra, arrive_kind: &'static str, arrive_mark: Option<Mark>) {
        if to == self.at {
            return;
        }
        let m = self.walk(self.at, to);
        if m > 0.0 {
            self.fill(max(self.cursor, by - m));
            let x = Extra { from: self.at, to, ..Extra::default() }
                .then(Extra::mark(self.at_mark))
                .then(Extra::mark(arrive_mark))
                .then(extra);
            self.push("walk", to, self.cursor, self.cursor + m, x);
            self.cursor += m;
        }
        self.at = to;
        self.at_kind = arrive_kind;
        self.at_mark = arrive_mark;
    }
    fn run_away(&mut self, w: &Away) {
        let home = Some(self.s.home);
        let d1 = self.s.d1;
        let exit = w.exit;
        let armed = Extra { armed: Some(w.armed), ..Extra::default() };
        if w.t0 > self.cursor && exit.is_some() {
            let out = self.walk(home, exit);
            let leave_home = w.t0 - out;
            if self.at != home {
                self.go(home, leave_home - if w.armed { GEAR_MIN } else { 0.0 }, Extra::default(), "home", None);
            }
            if w.armed {
                self.fill(leave_home - GEAR_MIN);
                if leave_home > self.cursor {
                    self.push("gear", home, self.cursor, leave_home, Extra::default());
                    self.cursor = leave_home;
                }
            }
            self.go(exit, w.t0, armed, "away", None);
        }
        let apart = exit.is_some() && exit != home;
        let back = if apart { self.walk(exit, home) } else { 0.0 };
        let halt = if apart && w.halt > 0.0 { w.halt } else { 0.0 };
        let mut t1 = min(d1, w.t1);
        if back > 0.0 && max(self.cursor, t1) + halt + back > d1 {
            t1 = d1;
        }
        if t1 > self.cursor {
            self.push("away", exit.or(home), self.cursor, t1, armed);
        }
        self.cursor = max(self.cursor, t1);
        self.at = exit.or(home);
        self.at_kind = "away";
        if self.cursor < d1 && halt > 0.0 {
            self.push("gate", exit, self.cursor, self.cursor + halt, Extra::default());
            self.cursor += halt;
            self.at_kind = "gate";
        }
        if self.cursor < d1 && back > 0.0 {
            let x = Extra { from: exit, to: home, armed: Some(w.armed), ..Extra::default() };
            self.push("walk", home, self.cursor, self.cursor + back, x);
            self.cursor += back;
            self.at = home;
            self.at_kind = "home";
        }
    }
}

/// `schedule(intents, o)`: the intents laid on the clock, every minute of the day covered once.
pub fn schedule(places: &Places, intents: &[Intent], s: &Schedule) -> Vec<Entry> {
    let home = Some(s.home);
    let mut c = Clock {
        places,
        s,
        out: Vec::new(),
        at: s.start.as_ref().map_or(home, |st| Some(st.at)),
        at_kind: s.start.as_ref().map_or("home", |st| st.kind),
        at_mark: s.start.as_ref().and_then(|st| st.mark),
        cursor: s.d0,
    };
    if let Some(w) = s.start.as_ref().and_then(|st| st.walk.as_ref()) {
        let x = Extra { from: Some(w.from), to: Some(w.to), ..Extra::default() }.then(Extra::mark(Some(w.mark)));
        c.push("walk", Some(w.to), w.t0, w.t1, x);
        c.cursor = w.t1;
    }
    let mut windows: Vec<Away> = s.away.iter().copied().filter(|w| w.t1 > s.d0 && w.t0 < s.d1).collect();
    dfo_js::sort_by(&mut windows, |a, b| (order(a.t0 - b.t0)) as i8 as f64);
    let mut wi = 0;
    while wi < windows.len() && windows[wi].t0 <= s.d0 {
        c.run_away(&windows[wi]);
        wi += 1;
    }
    let mut next_watch: Vec<Option<usize>> = vec![None; intents.len()];
    for k in (0..intents.len().saturating_sub(1)).rev() {
        next_watch[k] = if intents[k + 1].mark.is_some() { Some(k + 1) } else { next_watch[k + 1] };
    }
    for (k, it) in intents.iter().enumerate() {
        if c.cursor >= s.d1 {
            break;
        }
        if c.at_mark.is_some() != it.mark.is_some() && c.at != home {
            c.go(home, c.cursor, Extra::default(), "home", None);
        }
        let m = c.walk(c.at, it.at);
        while wi < windows.len() && windows[wi].t0 < max(c.cursor + m, it.from) + MIN_STAY {
            c.run_away(&windows[wi]);
            wi += 1;
        }
        let m2 = c.walk(c.at, it.at);
        let start = max(c.cursor + m2, it.from);
        if start - it.from > it.slack.unwrap_or(120.0) {
            continue;
        }
        let home_by = if it.mark.is_some() { f64::INFINITY } else { s.bed - c.walk(it.at, home) };
        let away_by = windows.get(wi).map_or(f64::INFINITY, |w| {
            w.t0 - if w.armed { GEAR_MIN } else { 0.0 } - c.walk(home, w.exit.or(home)) - c.walk(it.at, home)
        });
        let nw = if it.mark.is_some() { None } else { next_watch[k].map(|j| &intents[j]) };
        let watch_by = nw.map_or(f64::INFINITY, |nw| nw.from - c.walk(it.at, home) - c.walk(home, nw.at));
        let end =
            [it.until.unwrap_or(f64::INFINITY), home_by, away_by, watch_by, s.d1].into_iter().fold(start + it.dur, min);
        if end - start < MIN_STAY {
            continue;
        }
        if c.at != home && (c.at != it.at || !OUTDOOR.contains(&it.kind)) {
            if start - c.cursor > c.walk(c.at, home) + c.walk(home, it.at) + HOME_GAP {
                c.go(home, c.cursor, Extra::default(), "home", None);
            } else {
                let by = c.cursor + c.walk(c.at, it.at);
                c.go(it.at, by, Extra::default(), it.kind, it.mark);
            }
        }
        c.go(it.at, start, Extra::default(), it.kind, it.mark);
        c.fill(start);
        c.push(it.kind, it.at, start, end, Extra::mark(it.mark));
        c.cursor = end;
        c.at_kind = it.kind;
        c.at_mark = it.mark;
    }
    while wi < windows.len() {
        c.run_away(&windows[wi]);
        wi += 1;
    }
    if c.cursor < s.d1 && c.at != home {
        c.go(home, c.cursor, Extra::default(), "home", None);
    }
    if let Some(w) = &s.end {
        c.fill(w.t0);
        let x = Extra { from: Some(w.from), to: Some(w.to), ..Extra::default() }.then(Extra::mark(Some(w.mark)));
        c.push("walk", Some(w.to), w.t0, w.t1, x);
    } else {
        c.fill(s.d1);
    }
    c.out
}

/// `entryAt(plan, t)`: the entry covering minute `t`, or none.
pub fn entry_at(plan: &[Entry], t: f64) -> Option<usize> {
    let i = plan.partition_point(|e| e.t0 <= t);
    let i = i.checked_sub(1)?;
    (t < plan[i].t1).then_some(i)
}

/// `isOutdoor(e)`: whether an entry is seen in the street.
pub fn is_outdoor(e: Option<&Entry>) -> bool {
    e.is_some_and(|e| OUTDOOR.contains(&e.kind))
}
