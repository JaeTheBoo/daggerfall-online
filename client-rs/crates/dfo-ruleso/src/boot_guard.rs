//! `src/scenes/bootStartHost.js` `farStartOf` and `bayGuardOf`: a boot start past the Bay, and the Bay town the world
//! stands on while that start's land waits. Where the start stands is dfo-rulesj `boot_start::far_pixel_of`; the
//! nearest city is dfo-sysa `death_respawn::nearest_safe_place` over the Bay theatre's places.

use dfo_assets::maps::{is_province_region, REGION_NAMES};
use dfo_sysa::death_respawn::{nearest_safe_place, Place};

/// `BAY_DEFAULT_START`: the boot's own start when no Bay town answers.
pub const BAY_DEFAULT_START: (&str, &str) = ("Daggerfall", "Daggerfall");

/// A start past the Bay: the address's kept map id (`seat`), and the names asked.
#[derive(Clone, Debug, PartialEq)]
pub struct FarStart {
    pub id: Option<i64>,
    pub region: String,
    pub loc: String,
}

/// `farStartOf(params, regionName, locationName)`: `seat` is the address's `seat` parameter (None: absent). A start
/// with no seat is past the Bay only when its region is a province's.
pub fn far_start_of(seat: Option<&str>, region: &str, loc: &str) -> Option<FarStart> {
    let seat = seat.unwrap_or("");
    let id = (!seat.is_empty() && seat.bytes().all(|b| b.is_ascii_digit()))
        .then(|| i64::from(dfo_js::to_uint32(seat.parse::<f64>().unwrap_or(f64::INFINITY))));
    let r = REGION_NAMES.iter().position(|n| *n == region).map_or(-1, |i| i as i32);
    if id.is_none() && !is_province_region(r) {
        return None;
    }
    Some(FarStart { id, region: region.into(), loc: loc.into() })
}

/// `bayGuardOf`: `at` is where the start stands (`far_pixel_of`), `bay` the Bay theatre's places, `index` the
/// location index by `"x,y"` pixel, `default` the boot's default start (`BAY_DEFAULT_START` by name).
pub fn bay_guard_of<L>(
    at: Option<(i64, i64)>,
    bay: &[Place],
    index: impl Fn(&str) -> Option<L>,
    default: impl FnOnce() -> Option<L>,
) -> Option<L> {
    let city: &dyn Fn(&dfo_sysa::death_respawn::SafeHit) -> bool = &|h| h.kind == "city";
    let hit = at.and_then(|(x, y)| nearest_safe_place(&[bay.to_vec()], [x as f64, y as f64], Some(city)));
    hit.and_then(|(h, _, _)| index(&format!("{},{}", dfo_js::num_str(h.map_pixel[0]), dfo_js::num_str(h.map_pixel[1]))))
        .or_else(default)
}
