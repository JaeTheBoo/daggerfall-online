//! The waypoint flags on the maps, ported from `src/ui/waypointFlags.js`: a pole with a swallow-tailed pennant in the
//! waypoint's colour, a ring at the foot when followed, a party dot or a guild bar on the cloth.

use dfo_ui::Quads;

use crate::kit::{disc, fill, line, rgb};

/// The pole's height and the pennant's length, px.
pub const FLAG_POLE_PX: f64 = 19.0;
pub const FLAG_CLOTH_PX: f64 = 13.0;
/// How far from the flag's foot a click still takes it, px.
pub const FLAG_HIT_PX: f64 = 12.0;

/// `WAYPOINT_COLORS`: a colour id's ink (the first, red, for an unknown id).
pub fn waypoint_color(id: &str) -> [f64; 4] {
    let hex = match id {
        "orange" => 0xf08a2c,
        "gold" => 0xf2cf4a,
        "green" => 0x5cc464,
        "teal" => 0x3fc1b4,
        "blue" => 0x4f8ff0,
        "purple" => 0xb072e8,
        "white" => 0xf1ece0,
        _ => 0xe0473a,
    };
    rgb(hex, 1.0)
}

/// A waypoint's kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FlagKind {
    #[default]
    Personal,
    Party,
    Guild,
}

/// `paintWaypointFlag`: one flag with its foot at `(x, y)`.
pub fn draw_waypoint_flag(
    out: &mut Quads,
    (x, y): (f64, f64),
    color: [f64; 4],
    kind: FlagKind,
    followed: bool,
    hover: bool,
    scale: f64,
) {
    let (p, c) = (FLAG_POLE_PX * scale, FLAG_CLOTH_PX * scale);
    if followed {
        // an ellipse 7 x 3.5 at the foot
        for i in 0..40 {
            let a = i as f64 / 40.0 * std::f64::consts::TAU;
            let (ex, ey) = (x + 7.0 * scale * a.cos(), y + 3.5 * scale * a.sin());
            fill(out, [ex - 1.5, ey - 1.5, 3.0, 3.0], [0.0, 0.0, 0.0, 0.7]);
            fill(out, [ex - 0.75, ey - 0.75, 1.5, 1.5], color);
        }
    }
    line(out, (x, y), (x, y - p), 3.2, [0.0, 0.0, 0.0, 0.8]);
    line(out, (x, y), (x, y - p), 1.6, rgb(0xe9e4d9, 1.0));
    let (top, h) = (y - p, 9.0 * scale);
    // the pennant, one row a pixel: full length at its edges, notched to 0.68 at its middle
    let edge = if hover { rgb(0xf3ef2c, 1.0) } else { [0.0, 0.0, 0.0, 0.85] };
    let mut r = 0.0;
    while r < h {
        let mid = (r + 0.5 - h / 2.0).abs() / (h / 2.0);
        let len = c * (0.68 + 0.32 * mid) - 0.5;
        fill(out, [x + 0.5, top + r, len, 1.0], color);
        fill(out, [x + 0.5 + len - 1.0, top + r, if hover { 2.0 } else { 1.2 }, 1.0], edge);
        r += 1.0;
    }
    fill(out, [x + 0.5, top, c - 0.5, 1.0], edge);
    fill(out, [x + 0.5, top + h - 1.0, c - 0.5, 1.0], edge);
    let mark = [0.0, 0.0, 0.0, 0.75];
    match kind {
        FlagKind::Party => disc(out, (x + c * 0.38, top + h / 2.0), 1.6 * scale, mark),
        FlagKind::Guild => fill(out, [x + c * 0.18, top + h / 2.0 - scale, c * 0.42, 2.0 * scale], mark),
        FlagKind::Personal => {}
    }
    disc(out, (x, y), 1.8 * scale, [0.0, 0.0, 0.0, 1.0]);
}

/// `flagBox`: a flag's click box around its foot, `[x0, y0, x1, y1]`.
pub fn flag_box(x: f64, y: f64, scale: f64) -> [f64; 4] {
    [x - FLAG_HIT_PX * 0.6, y - FLAG_POLE_PX * scale - 4.0, x + FLAG_CLOTH_PX * scale + 4.0, y + 6.0]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_box_stands_up_from_the_foot() {
        assert_eq!(flag_box(100.0, 50.0, 1.0), [92.8, 27.0, 117.0, 56.0]);
        assert_eq!(waypoint_color("nope"), waypoint_color("red"));
    }
}
