//! The boot's start (src/scenes/bootStartHost.js): where the boot stands a character before the world's start moves
//! it. A start named past the Bay (a province's region, or a seat's map id) is reached once the world stands; until
//! then the Bay's guard city stands in. Finding the place, the classic start cell and the random spawn read the
//! world's tables: the host keeps the boot's word and says when no way past the Bay was found.

use dfo_assets::maps::{is_province_region, REGION_NAMES};

use super::starts::NO_SITE_TEXT;
use super::WinOut;

/// The Bay's own start when nothing else answers.
pub const BAY_DEFAULT_START: (&str, &str) = ("Daggerfall", "Daggerfall");

pub const UNPORTED: &[(&str, &str)] = &[
    ("bootStart", "src/scenes/bootStartHost.js:bayGuardOf (the Bay's nearest city: world/safePlace.js nearestSafePlace, the world's places)"),
    ("bootStart", "src/scenes/bootStartHost.js:createBootStart (the classic cell, the random spawn: the world's)"),
];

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
}
