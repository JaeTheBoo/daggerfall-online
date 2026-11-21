//! The boot's start (src/scenes/bootStartHost.js): where the boot stands a character before the world's start moves
//! it. A start named past the Bay (a province's region, or a seat's map id) is reached once the world stands; until
//! then the Bay's guard city stands in. Finding the place, the classic start cell and the random spawn read the
//! world's tables: the host keeps the boot's word and says when no way past the Bay was found.

use dfo_assets::maps::{is_province_region, REGION_NAMES};

use super::starts::NO_SITE_TEXT;
use super::WinOut;

/// The Bay's own start when nothing else answers.
pub const BAY_DEFAULT_START: (&str, &str) = ("Daggerfall", "Daggerfall");

pub const UNPORTED: &[(&str, &str)] = &[];

/// A start past the Bay: a seat's map id (`?seat=`), or its region and place by name.
#[derive(Clone, Debug, PartialEq)]
pub struct FarStart {
    pub id: Option<u32>,
    pub region: String,
    pub loc: String,
}

/// `farStartOf(params, regionName, locationName)`: the start past the Bay the boot names, or None for a Bay start.
pub fn far_start_of(seat: Option<&str>, region: &str, loc: &str) -> Option<FarStart> {
    let seat = seat.unwrap_or_default();
    let id = (!seat.is_empty() && seat.bytes().all(|b| b.is_ascii_digit()))
        .then(|| seat.parse::<u64>().map_or(u32::MAX, |n| n as u32));
    let r = REGION_NAMES.iter().position(|n| *n == region).map_or(-1, |i| i as i32);
    if id.is_none() && !is_province_region(r) {
        return None;
    }
    Some(FarStart { id, region: region.into(), loc: loc.into() })
}

/// bootStartHost.js: `farStartOf(params, regionName, locationName)` off the offline page's words (`DFO_SEAT`,
/// `DFO_REGION`, `DFO_LOC`); none on a load (`DFO_LOAD`, `DFO_CLASSICLOAD`), as `farStart` skips `?load`.
// shortcut: the page's words come from the environment; read the launcher's start choice when it has one.
pub fn far_start_from_env() -> Option<FarStart> {
    let var = |k: &str| std::env::var(k).ok();
    if var("DFO_LOAD").is_some() || var("DFO_CLASSICLOAD").is_some() {
        return None;
    }
    let (region, loc) = (var("DFO_REGION").unwrap_or_default(), var("DFO_LOC").unwrap_or_default());
    far_start_of(var("DFO_SEAT").as_deref(), &region, &loc)
}

#[derive(Default)]
pub struct BootStart {
    pub far: Option<FarStart>,
}

impl BootStart {
    /// `reach`'s end: the world found no way to the start past the Bay, so the story begins where the boot stood.
    pub fn unreached(&mut self) -> WinOut {
        self.far = None;
        WinOut { says: vec![NO_SITE_TEXT.into()], ..Default::default() }
    }
}

/// bootStartHost.js:farPixelOf (dfo-rulesj's): where a start past the Bay stands now, by its id, else by name.
pub fn far_pixel(
    far: &FarStart,
    places: Option<&[dfo_rulesj::boot_start::FarPlace]>,
    country: impl Fn(i64) -> Option<(i64, i64)>,
    isle: impl Fn(i64) -> Option<(i64, i64)>,
) -> Option<(i64, i64)> {
    dfo_rulesj::boot_start::far_pixel_of(far.id.map(i64::from), &far.region, &far.loc, places, country, isle)
}

// pkg-winrows-ether2
impl BootStart {
    /// bootStartHost.js `reach(to)`: the far start's pixel found, the move asked of the world (the JS's
    /// `_teleportToPixel(at.x, at.y)`, the world's own repositioning at its start marker); none found, `unreached`.
    /// Once: the far start is spent either way.
    pub fn reach(&mut self, at: Option<(i64, i64)>) -> WinOut {
        if self.far.is_none() {
            return WinOut::default();
        }
        let Some((x, y)) = at.and_then(|(x, y)| Some((i32::try_from(x).ok()?, i32::try_from(y).ok()?))) else {
            return self.unreached();
        };
        self.far = None;
        WinOut { intents: vec![dfo_intent::Intent::Travel { px: x, py: y }], ..Default::default() }
    }
}

/// What `createBootStart` stands the boot on.
#[allow(dead_code)]
#[derive(Clone, Debug, PartialEq)]
pub struct Booted<L> {
    pub start: L,
    /// The start past the Bay still to reach (`farStart`), or None.
    pub far: Option<FarStart>,
}

/// The boot's address and the world's tables `createBootStart` reads.
#[allow(dead_code)]
pub struct BootAsk<'a> {
    /// `?classic`: the settings' StartCellX / StartCellY.
    pub classic: Option<(i64, i64)>,
    /// `?spawn=random`: the clock's ms (Date.now()).
    pub random: Option<f64>,
    /// `?seat=`, the region and the place named.
    pub seat: Option<&'a str>,
    pub region: &'a str,
    pub loc: &'a str,
    /// `?load` or `?classicload`: the save's place is the start's, never the address's.
    pub load: bool,
}

/// bootStartHost.js `createBootStart`: the classic start cell's place (U31), else a random town of the index (EE13:
/// TownCity, TownHamlet, TownVillage, picked by the clock), else the place by name, else - a start past the Bay - the
/// Bay's guard while it waits. `index` reads the location index by `"x,y"`, `towns` its places with their type,
/// `named` MAPS.BSA by region and name, `guard` the far place's Bay guard (bay_guard_of). Err: nothing stands.
// shortcut: no boot path calls it yet (the online start is the world's); wire it when the offline boot stands here.
#[allow(dead_code)]
pub fn create_boot_start<L: Clone>(
    ask: &BootAsk,
    index: impl Fn(&str) -> Option<L>,
    towns: &[(L, u32)],
    named: impl Fn(&str, &str) -> Option<L>,
    guard: impl Fn(&FarStart) -> Option<L>,
) -> Result<Booted<L>, String> {
    let mut start = ask.classic.and_then(|(x, y)| index(&format!("{x},{y}")));
    if start.is_none() {
        if let Some(now) = ask.random {
            let t: Vec<&L> = towns.iter().filter(|(_, ty)| *ty <= 2).map(|(l, _)| l).collect();
            if !t.is_empty() {
                start = Some(t[((now / 7919.0) % t.len() as f64).floor() as usize].clone());
            }
        }
    }
    let start = start.or_else(|| named(ask.region, ask.loc));
    let far = if start.is_some() { None } else { far_start_of(ask.seat, ask.region, ask.loc) };
    let start = match (&start, &far) {
        (None, Some(f)) => guard(f).or_else(|| named(BAY_DEFAULT_START.0, BAY_DEFAULT_START.1)),
        _ => start,
    };
    let start = start.ok_or_else(|| format!("location not found: {}/{}", ask.region, ask.loc))?;
    Ok(Booted { start, far: far.filter(|_| !ask.load) })
}

// pkg-winrows-smallports
/// Where the world stands on the Bay while a start past it waits.
#[derive(Clone, Debug, PartialEq)]
pub enum BayGuard {
    /// The location index's key (`"x,y"`) of the Bay's city nearest the far place.
    Indexed(String),
    /// The boot's default (BAY_DEFAULT_START), read by name.
    Default,
}

// pkg-winrows-smallports
/// src/scenes/bootStartHost.js:bayGuardOf: the Bay's town (a `city` of world/safePlace.js nearestSafePlace, dfo-sysa's)
/// nearest the far place's pixel among `bay` (the registry's Bay theatre now), else the boot's default. `indexed`
/// answers whether the location index holds a key (the JS's `locationIndex.get(..) ?? default`).
pub fn bay_guard_of(
    at: Option<(i64, i64)>,
    bay: &[dfo_sysa::death_respawn::Place],
    indexed: impl Fn(&str) -> bool,
) -> BayGuard {
    let accept = |h: &dfo_sysa::death_respawn::SafeHit| h.kind == "city";
    let hit = at.and_then(|(x, y)| {
        dfo_sysa::death_respawn::nearest_safe_place(&[bay.to_vec()], [x as f64, y as f64], Some(&accept))
    });
    match hit.map(|(h, _, _)| format!("{},{}", h.map_pixel[0], h.map_pixel[1])) {
        Some(k) if indexed(&k) => BayGuard::Indexed(k),
        _ => BayGuard::Default,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_far_start_is_a_province_or_a_seat() {
        assert_eq!(far_start_of(None, "Daggerfall", "Daggerfall"), None);
        assert_eq!(far_start_of(Some("12"), "Daggerfall", "X").and_then(|f| f.id), Some(12));
        let far = FarStart { id: Some(12), region: "X".into(), loc: "Y".into() };
        assert_eq!(far_pixel(&far, None, |_| None, |i| Some((i, 1))), Some((12, 1)));
        let past = REGION_NAMES.iter().enumerate().find(|(i, _)| is_province_region(*i as i32)).map(|(_, n)| *n);
        if let Some(r) = past {
            assert_eq!(far_start_of(Some("x"), r, "Somewhere").map(|f| f.id), Some(None));
        }
        assert_eq!(BootStart::default().unreached().says, vec![NO_SITE_TEXT.to_string()]);
    }

    // pkg-winrows-ether2
    #[test]
    fn the_boot_stands_classic_random_named_then_far() {
        let ask = |classic, random, region: &'static str, loc: &'static str| BootAsk {
            classic,
            random,
            seat: None,
            region,
            loc,
            load: false,
        };
        let index = |k: &str| (k == "109,158").then(|| "Privateer's Hold".to_string());
        let towns = [("Dungeon".to_string(), 7), ("Wayrest".to_string(), 0), ("Sentinel".to_string(), 1)];
        let named = |r: &str, l: &str| (r == "Daggerfall").then(|| l.to_string());
        let guard = |_: &FarStart| None;
        let b = create_boot_start(&ask(Some((109, 158)), None, "X", "Y"), index, &towns, named, guard).expect("U31");
        assert_eq!(b, Booted { start: "Privateer's Hold".into(), far: None });
        // two towns: 7919 ms in picks the second
        let r = create_boot_start(&ask(None, Some(7919.0), "X", "Y"), index, &towns, named, guard).expect("EE13");
        assert_eq!(r.start, "Sentinel");
        let n = create_boot_start(&ask(Some((1, 1)), None, "Daggerfall", "Gothway"), index, &towns, named, guard);
        assert_eq!(n.map(|b| b.start), Ok("Gothway".to_string()), "a cell with no place falls back to the name");
        assert!(create_boot_start(&ask(None, None, "Nowhere", "Y"), index, &towns, named, guard).is_err());
        let past = REGION_NAMES.iter().enumerate().find(|(i, _)| is_province_region(*i as i32)).map(|(_, n)| *n);
        if let Some(r) = past {
            let f = create_boot_start(&ask(None, None, r, "Solitude"), index, &towns, named, guard).expect("far");
            assert_eq!((f.start.as_str(), f.far.map(|f| f.loc)), ("Daggerfall", Some("Solitude".to_string())));
            let mut a = ask(None, None, r, "Solitude");
            a.load = true;
            assert!(create_boot_start(&a, index, &towns, named, guard).expect("a load").far.is_none());
        }
    }

    #[test]
    fn reach_moves_once_or_says_no_way() {
        let mut b = BootStart { far: Some(FarStart { id: None, region: "Skyrim".into(), loc: "Solitude".into() }) };
        assert_eq!(b.reach(Some((3000, 2000))).intents, vec![dfo_intent::Intent::Travel { px: 3000, py: 2000 }]);
        assert!(b.reach(Some((3000, 2000))).intents.is_empty(), "spent");
        let mut b = BootStart { far: Some(FarStart { id: Some(9), region: "X".into(), loc: "Y".into() }) };
        assert_eq!(b.reach(None).says, vec![NO_SITE_TEXT.to_string()]);
    }

    // pkg-winrows-smallports
    #[test]
    fn the_bay_guard_is_the_nearest_city_else_the_default() {
        use dfo_sysa::death_respawn::Place;
        // town/city type 0, temple 5 (a temple is safe but not a city): the nearer temple is passed over
        let pl = |t: f64, x: f64, y: f64| Place { location_type: Some(t), dungeon_type: None, px: x, py: y };
        let bay = [pl(0.0, 100.0, 100.0), pl(5.0, 11.0, 11.0), pl(0.0, 20.0, 20.0)];
        assert_eq!(bay_guard_of(Some((10, 10)), &bay, |_| true), BayGuard::Indexed("20,20".into()));
        assert_eq!(bay_guard_of(Some((10, 10)), &bay, |_| false), BayGuard::Default);
        assert_eq!(bay_guard_of(None, &bay, |_| true), BayGuard::Default);
    }
}
