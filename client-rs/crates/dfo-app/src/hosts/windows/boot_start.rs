//! The boot's start (src/scenes/bootStartHost.js): where the boot stands a character before the world's start moves
//! it. A start named past the Bay (a province's region, or a seat's map id) is reached once the world stands; until
//! then the Bay's guard city stands in. Finding the place, the classic start cell and the random spawn read the
//! world's tables: the host keeps the boot's word and says when no way past the Bay was found.

use dfo_assets::maps::{is_province_region, REGION_NAMES};

use super::starts::NO_SITE_TEXT;
use super::WinOut;

/// The Bay's own start when nothing else answers.
pub const BAY_DEFAULT_START: (&str, &str) = ("Daggerfall", "Daggerfall");

pub const UNPORTED: &[(&str, &str)] =
    &[("bootStart", "src/scenes/bootStartHost.js:createBootStart (the classic cell, the random spawn: the world's)")];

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
