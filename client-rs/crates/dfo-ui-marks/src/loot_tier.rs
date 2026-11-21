//! A rolled item's tier on a list row, ported from `src/ui/lootTierMarks.js`: a gem of the tier's colour before the
//! name and a wash of it under the row, stronger on the lit row (which keeps its own band under the wash).

use crate::draw::{fill, hex, hgradient, Rgba};
use dfo_ui::Quads;

/// `TIER_MARKS`: each rolled tier's colour (common has none).
pub const TIER_MARKS: [(&str, &str); 6] = [
    ("magic", "#6f9ee8"),
    ("rare", "#e4c34f"),
    ("legendary", "#e07a2e"),
    ("aetheric", "#bfe8ff"),
    ("artifact", "#b57bee"),
    ("gilded", "#ff3b4a"),
];
/// The gem's side, and the gap after it (CSS pixels).
pub const TIER_GEM_PX: f64 = 9.0;
pub const TIER_GEM_GAP_PX: f64 = 7.0;

/// A tier's colour, `None` for common or an unknown tier.
pub fn tier_colour(tier: &str) -> Option<Rgba> {
    TIER_MARKS.iter().find(|(k, _)| *k == tier).map(|(_, c)| hex(c, 1.0))
}

/// The wash under a row of `tier` (`tierMarkCss`'s gradients) over `r`; `lit` the stronger one over `sel_ground`.
pub fn draw_wash(out: &mut Quads, r: [f64; 4], tier: &str, wash_alpha: f64, lit: bool, sel_ground: Option<Rgba>) {
    let Some(c) = tier_colour(tier) else { return };
    let a = |k: f64| [c[0], c[1], c[2], k];
    if lit {
        if let Some(g) = sel_ground {
            fill(out, r[0], r[1], r[2], r[3], g);
        }
        hgradient(out, r, &[(0.0, a((wash_alpha * 1.5).min(1.0))), (0.6, a(wash_alpha * 0.5)), (1.0, a(0.04))]);
    } else {
        hgradient(out, r, &[(0.0, a(wash_alpha)), (0.55, a(wash_alpha * 0.35)), (0.92, a(0.0))]);
    }
}

/// The gem at `(x, y)` (its top-left), its `edge` outline and drop shadow; the gilded one wears a gold inset ring.
/// Returns the pen's advance (gem and gap).
pub fn draw_gem(out: &mut Quads, x: f64, y: f64, tier: &str, edge: Rgba) -> f64 {
    let Some(c) = tier_colour(tier) else { return 0.0 };
    let s = TIER_GEM_PX;
    fill(out, x + 1.0, y + 2.0, s, s, [0.0, 0.0, 0.0, 0.45]);
    fill(out, x - 1.0, y - 1.0, s + 2.0, s + 2.0, edge);
    fill(out, x, y, s, s, c);
    if tier == "gilded" {
        let g = hex("#f6c945", 1.0);
        fill(out, x, y, s, 2.0, g);
        fill(out, x, y + s - 2.0, s, 2.0, g);
        fill(out, x, y + 2.0, 2.0, s - 4.0, g);
        fill(out, x + s - 2.0, y + 2.0, 2.0, s - 4.0, g);
    }
    s + TIER_GEM_GAP_PX
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiers_have_colours_and_common_none() {
        assert_eq!(tier_colour("rare"), Some(hex("#e4c34f", 1.0)));
        assert_eq!(tier_colour("common"), None);
        let mut q = Quads::new();
        assert_eq!(draw_gem(&mut q, 0.0, 0.0, "common", [0.0; 4]), 0.0);
        assert!(q.is_empty());
        assert_eq!(draw_gem(&mut q, 0.0, 0.0, "gilded", [0.0, 0.0, 0.0, 1.0]), 16.0);
        assert_eq!(q.len(), 7);
    }
}
