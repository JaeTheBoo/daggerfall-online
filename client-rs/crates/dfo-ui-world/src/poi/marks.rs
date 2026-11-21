//! A POI's mark on both world maps, ported from `src/ui/poi/poiMapMark.js`: every approved POI that asks for a mark
//! is a ring on its world pixel with its label, in the POI purple.

use dfo_intent::{world_pixel_key, world_pixel_ok};

use crate::canvas::Rgba;

/// `POI_RING_CSS` and `POI_FILL_CSS`.
pub const POI_RING: Rgba = [0x5a as f64 / 255.0, 0x2d as f64 / 255.0, 0x8c as f64 / 255.0, 1.0];
pub const POI_FILL: Rgba = [90.0 / 255.0, 45.0 / 255.0, 140.0 / 255.0, 0.16];
/// The classic map's dot.
pub const POI_DOT_RGB: [u8; 3] = [186, 120, 255];
pub const POI_MARKS_MAX: usize = 256;
/// src/ui/bounty/bountyMapMark.js BOUNTY_RING_R: the ring's radius, map pixels.
pub const POI_RING_R: f64 = 1.5;
pub const POI_LEGEND_TEXT: &str = "Point of interest";

/// A POI the store marks: its world pixel and label.
#[derive(Debug, Clone, PartialEq)]
pub struct PoiMarkIn {
    pub px: i32,
    pub py: i32,
    pub label: String,
}

/// A ring to draw: centre (map pixels), radius, label, and the pixel's world key.
#[derive(Debug, Clone, PartialEq)]
pub struct PoiRing {
    pub cx: f64,
    pub cy: f64,
    pub r: f64,
    pub label: String,
    pub key: u32,
}

/// `poiMapMarks`: each mark as a ring on its pixel's centre; an empty label reads "Point of interest". A pixel off
/// the world's grid is left out.
pub fn poi_map_marks(marks: &[PoiMarkIn]) -> Vec<PoiRing> {
    marks
        .iter()
        .filter(|m| world_pixel_ok(m.px) && world_pixel_ok(m.py))
        .take(POI_MARKS_MAX)
        .map(|m| PoiRing {
            cx: m.px as f64 + 0.5,
            cy: m.py as f64 + 0.5,
            r: POI_RING_R,
            label: if m.label.is_empty() { POI_LEGEND_TEXT.into() } else { m.label.clone() },
            key: world_pixel_key(m.px, m.py),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_poi_past_the_bay_keeps_its_own_key() {
        let r = poi_map_marks(&[
            PoiMarkIn { px: -2400, py: 310, label: String::new() },
            PoiMarkIn { px: 2400, py: 310, label: "Old tower".into() },
        ]);
        assert_eq!(r[0].label, "Point of interest");
        assert_eq!((r[0].cx, r[0].cy), (-2399.5, 310.5));
        assert_ne!(r[0].key, r[1].key);
    }
}
