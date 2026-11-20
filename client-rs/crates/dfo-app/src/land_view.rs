//! Port of src/world/landView.js: how far the land is streamed (the grid's Chebyshev radius in map pixels) and the
//! settings screen's one row for it. DFU's own Experimental/TerrainDistance (StreamingWorld.cs, [Range(1,4)], default
//! 3) is the classic lane's radius; the enhanced outdoors take the `landViewDistance` pref, 1..6 with 5 the default.
//! The row writes both stores, the pref whole and DFU's key capped at 4, so the two lanes agree after every press.
//! A player's own choice: no game outcome reads it.

use crate::store::Store;

/// The settings row (settings_law.json `feat:land-view-distance`, its tiers registered by landView.js).
pub const ITEM: &str = "feat:land-view-distance";
pub const PREF_KEY: &str = "pref:landViewDistance";
pub const DFU_KEY: &str = "Experimental/TerrainDistance";
pub const LAND_VIEW_MIN: i32 = 1;
/// The enhanced lane's ceiling.
pub const LAND_VIEW_MAX: i32 = 6;
/// StreamingWorld.cs [Range(1,4)].
pub const LAND_VIEW_DFU_MAX: i32 = 4;
/// The Enhanced pane's default.
pub const LAND_VIEW_DEFAULT: i32 = 5;
/// The row's tiers: value and label.
pub const LAND_VIEW_TIERS: [(i32, &str); 6] =
    [(1, "1"), (2, "2"), (3, "Classic (3)"), (4, "4"), (5, "5"), (6, "Furthest (6)")];

/// JS `Number(v)` of a stored string: blank is 0, anything unparsable NaN.
fn js_number(v: Option<&str>) -> f64 {
    match v.map(str::trim) {
        None => f64::NAN,
        Some("") => 0.0,
        Some(s) => s.parse().unwrap_or(f64::NAN),
    }
}

/// `clampInt`: an integer clamped to lo..hi, else the fallback.
fn clamp_int(v: f64, lo: i32, hi: i32, fallback: i32) -> i32 {
    if v.is_finite() && v.fract() == 0.0 {
        v.clamp(f64::from(lo), f64::from(hi)) as i32
    } else {
        fallback
    }
}

/// `landViewDistance`: the streamed grid's radius. The classic lane is DFU's number untouched.
pub fn land_view_distance(enhanced: bool, pref: Option<&str>, setting: Option<&str>) -> i32 {
    if !enhanced {
        return clamp_int(js_number(setting), LAND_VIEW_MIN, LAND_VIEW_DFU_MAX, 3);
    }
    clamp_int(js_number(pref), LAND_VIEW_MIN, LAND_VIEW_MAX, LAND_VIEW_DEFAULT)
}

/// `landViewRead`: the radius the current lane uses, off the store (what the world host reads at mount).
pub fn land_view_read(store: &Store, enhanced: bool) -> i32 {
    // settings.js getInt(.., 1, 4): DFU's key as the settings store answers it, already clamped.
    let setting = clamp_int(js_number(Some(store.get(DFU_KEY, "3"))), 1, LAND_VIEW_DFU_MAX, 3).to_string();
    land_view_distance(enhanced, Some(store.get(PREF_KEY, "5")), Some(&setting))
}

/// `landViewWrite`: one control writes both stores; answers the value written.
pub fn land_view_write(store: &mut Store, v: &str) -> i32 {
    let n = clamp_int(js_number(Some(v)), LAND_VIEW_MIN, LAND_VIEW_MAX, LAND_VIEW_DEFAULT);
    store.set(PREF_KEY, n.to_string());
    store.set(DFU_KEY, n.min(LAND_VIEW_DFU_MAX).to_string());
    store.save();
    n
}

/// `landViewAsRead`: what the current lane reads once `v` is written.
pub fn land_view_as_read(v: &str, enhanced: bool) -> i32 {
    let n = clamp_int(js_number(Some(v)), LAND_VIEW_MIN, LAND_VIEW_MAX, LAND_VIEW_DEFAULT);
    land_view_distance(enhanced, Some(&n.to_string()), Some(&n.min(LAND_VIEW_DFU_MAX).to_string()))
}

/// After the settings screen stepped `item`: the land view row's step written to both stores (the screen's generic
/// step set the pref alone).
pub fn follow_step(store: &mut Store, item: &str) {
    if item == ITEM {
        let v = store.get(PREF_KEY, "5").to_string();
        land_view_write(store, &v);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_row_writes_both_stores() {
        let mut s = Store::default();
        assert!(s.step(ITEM, 1, false), "the row is an enum over the lane's tiers");
        assert_eq!(s.get(PREF_KEY, ""), "6");
        assert_eq!(s.get(DFU_KEY, ""), "4", "DFU's key capped at its own 4");
        assert_eq!(land_view_read(&s, true), 6);
        assert_eq!(land_view_read(&s, false), 4);
        assert_eq!(land_view_write(&mut s, "2"), 2);
        assert_eq!(s.get(DFU_KEY, ""), "2");
    }

    #[test]
    fn matches_the_js() {
        let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/portd-hosts/landview.json");
        let Ok(text) = std::fs::read_to_string(p) else { return };
        let fx: serde_json::Value = serde_json::from_str(&text).unwrap();
        for c in fx["cases"].as_array().unwrap() {
            let got = land_view_distance(c[0].as_bool().unwrap(), c[1].as_str(), c[2].as_str());
            assert_eq!(f64::from(got), c[3].as_f64().unwrap(), "{c}");
        }
        for c in fx["asRead"].as_array().unwrap() {
            assert_eq!(
                f64::from(land_view_as_read(c[1].as_str().unwrap(), c[0].as_bool().unwrap())),
                c[2].as_f64().unwrap()
            );
        }
        for (t, (v, w)) in fx["tiers"].as_array().unwrap().iter().zip(LAND_VIEW_TIERS) {
            assert_eq!((t[0].as_i64().unwrap() as i32, t[1].as_str().unwrap()), (v, w));
        }
    }
}
