//! Where a hunt stands, the rule parts of the world hosts: a farm bounty's farm and its spot (`src/scenes/bountyFarms.js`
//! `farmKeyHash`, `pickFarm`, `farmSpotLocal`), an underground pack's lair (`bountyDungeonPack.js`), the pixel of the
//! dungeon the hunter is in (`bountyHost.js bountyDungeonPixel`) and the sea board's read retry (`seaBountyHost.js`).
//! The farm's models, the pack's placement on the floor and the sea board's window are the drawing side's.

use dfo_motor::jsmath;

use super::board::bounty_hash;

pub const FARM_LINGER_M: f64 = 200.0;
pub const FARM_PIXEL_SIDE: f64 = 819.2;
const FARM_BAND: [f64; 2] = [0.25, 0.75];
pub const FARM_SPOT_TRIES: usize = 16;
pub const FARM_PICK_NEAREST: usize = 8;

/// `farmKeyHash(key)`: FNV-1a over the key's UTF-16 units.
pub fn farm_key_hash(key: &str) -> u32 {
    key.encode_utf16().fold(0x811c_9dc5u32, |h, c| (h ^ u32::from(c)).wrapping_mul(0x0100_0193))
}

/// `pickFarm(farms, px, py, key)`: of the nearest eight farms (distance, then position), the notice's; the index into
/// `farms`, or `None` for none.
pub fn pick_farm(farms: &[(f64, f64)], px: f64, py: f64, key: &str) -> Option<usize> {
    if farms.is_empty() {
        return None;
    }
    let mut near: Vec<(f64, usize)> =
        farms.iter().enumerate().map(|(i, f)| (jsmath::hypot2(f.0 - px, f.1 - py), i)).collect();
    let by = |d: f64| d.partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal);
    near.sort_by(|a, b| {
        let d = a.0 - b.0;
        if d != 0.0 && !d.is_nan() {
            return by(d);
        }
        let d = farms[a.1].0 - farms[b.1].0;
        if d != 0.0 && !d.is_nan() {
            return by(d);
        }
        by(farms[a.1].1 - farms[b.1].1)
    });
    near.truncate(FARM_PICK_NEAREST);
    let k = bounty_hash(&[f64::from(farm_key_hash(key)), f64::from(0xfa7)]) as usize % near.len();
    Some(near[k].1)
}

/// `farmSpotLocal(id, k)`: the farm's spot in its pixel, pixel-local metres, for try `k`.
pub fn farm_spot_local(id: &str, k: f64) -> [f64; 2] {
    let h = id.encode_utf16().fold(0u32, |h, c| (h ^ u32::from(c)).wrapping_mul(0x0100_0193));
    let a = bounty_hash(&[f64::from(h), k, f64::from(0xfa)]);
    let b = bounty_hash(&[f64::from(h), k, f64::from(0xfb)]);
    let span = FARM_BAND[1] - FARM_BAND[0];
    [
        FARM_PIXEL_SIDE * (FARM_BAND[0] + span * (f64::from(a % 1000) / 1000.0)),
        FARM_PIXEL_SIDE * (FARM_BAND[0] + span * (f64::from(b % 1000) / 1000.0)),
    ]
}

/// `standBountyDungeonPack`'s lair: a place 25 to 90 metres from the hunter's feet (the roll `random` picks one), else
/// the farthest; `None` with no place. Places are the dungeon's quest spawn spots, else its own foes' feet.
pub fn dungeon_pack_anchor(places: &[[f64; 3]], feet: [f64; 3], random: f64) -> Option<[f64; 3]> {
    let dist = |p: &[f64; 3]| jsmath::hypot2(p[0] - feet[0], p[2] - feet[2]);
    let first = places.first()?;
    let band: Vec<&[f64; 3]> = places.iter().filter(|p| (25.0..=90.0).contains(&dist(p))).collect();
    if band.is_empty() {
        return Some(*places.iter().fold(first, |a, b| if dist(b) > dist(a) { b } else { a }));
    }
    band.get((random * band.len() as f64).floor() as usize).map(|p| **p)
}

/// `bountyDungeonPixel(modes, travelPixel)`: in a dungeon, its own map-table pixel (`longitude`, `latitude`), else the
/// streamer's; out of one, `None`.
pub fn bounty_dungeon_pixel(
    in_dungeon: bool,
    lon_lat: Option<(f64, f64)>,
    travel: Option<(f64, f64)>,
) -> Option<(f64, f64)> {
    if !in_dungeon {
        return None;
    }
    match lon_lat {
        Some((lon, lat)) if lon.is_finite() && lat.is_finite() => {
            Some(((lon / 128.0).trunc(), 499.0 - (lat / 128.0).trunc()))
        }
        _ => travel,
    }
}

pub const SEA_BOARD_FRESH_MS: f64 = 30_000.0;
pub const SEA_BOARD_READ_RETRY_MS: f64 = 5_000.0;

/// `boardRetryMs(fails)`: the wait after `fails` refused reads of the sea's bounty board in a row (ms).
pub fn board_retry_ms(fails: f64) -> f64 {
    SEA_BOARD_FRESH_MS.min(SEA_BOARD_READ_RETRY_MS * 2f64.powf((fails - 1.0).max(0.0)))
}
