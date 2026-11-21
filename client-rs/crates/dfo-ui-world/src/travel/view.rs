//! The Overworld view's HUD, ported from `src/ui/travel/travelViewHud.js`: the bar's words (where, the hint, the
//! journey, the sky), the player's chevron, the route cut to the screen, the marks held to the screen's edge, and the
//! crowding of far travellers into one mark. Points come in already projected (window pixels, `front` when before
//! the eye); a press on a pickable mark comes back as its key.
//!
//! Departure: the JS paints the marks' labels in the Cormorant and Barlow faces with badges and heraldry; this
//! draws a dot in the mark's colour and its label in the classic font, and the route as a dotted line.

use dfo_ui::native::{draw_rect, Metrics};
use dfo_ui::text::{measure_text, shadow_text, Font, Label};
use dfo_ui::Quads;

use crate::canvas::hex;
use dfo_js::round as js_round;

pub const TRAVEL_VIEW_TITLE: &str = "Overworld";
/// How far inside the screen's edge an off-screen mark is held, window pixels.
pub const TV_EDGE_MARGIN: f64 = 28.0;
/// The route is cut this far outside the screen.
pub const ROUTE_CLIP_PX: f64 = 16.0;
pub const TV_CROWD_PX: f64 = 36.0;
pub const TV_CROWD_EDGE_PX: f64 = 56.0;
pub const TV_BADGES_MAX: usize = 6;
pub const TOUCH_HINT: &str = "Tap to travel · Drag to turn · Pinch to zoom";

/// The marks' colours (`TRAVEL_VIEW_MARK_COLORS`), `#rrggbb`.
pub const MARK_COLORS: [(&str, u32); 13] = [
    ("traveller", 0x4e7f72),
    ("party", 0x6fb86a),
    ("bone", 0xe9e4d9),
    ("brass", 0xc08a3e),
    ("raider", 0xbf2a1f),
    ("lair", 0xb0443a),
    ("band", 0xe0503c),
    ("camp", 0xd9622b),
    ("wayfarer", 0xc9a96e),
    ("stranger", 0xff3b2f),
    ("bounty", 0x0b0b0b),
    ("bountyRim", 0xe6dccb),
    ("journey", 0xc08a3e),
];

/// "Click to travel · Drag to turn · Wheel to zoom · WASD to walk · Esc to return", with the player's own keys.
pub fn travel_view_mouse_hint(walk: &str, out: &str) -> String {
    format!("Click to travel · Drag to turn · Wheel to zoom · {walk} to walk · {out} to return")
}

/// The compass's turn for a camera yaw (radians), degrees.
pub fn compass_degrees(yaw: f64) -> f64 {
    -(yaw * 180.0) / std::f64::consts::PI
}

/// A projected point, window pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Projected {
    pub x: f64,
    pub y: f64,
    pub front: bool,
}

/// `chevronDegrees`: the chevron's turn from the feet toward a point ahead, or `None` when either is behind or they
/// stand on one spot.
pub fn chevron_degrees(feet: Projected, ahead: Projected) -> Option<f64> {
    if !feet.front || !ahead.front {
        return None;
    }
    let (dx, dy) = (ahead.x - feet.x, ahead.y - feet.y);
    if dx.hypot(dy) < 1e-3 {
        return None;
    }
    Some(dx.atan2(-dy).to_degrees())
}

/// `edgeHold`: where an off-screen (or behind) mark stands on the screen's edge, and its arrow's turn; `None` when
/// the mark is on the screen inside the margins.
pub fn edge_hold(p: Projected, w: f64, h: f64, margin: f64, top: f64, foot: f64) -> Option<(f64, f64, f64)> {
    if p.front && p.x >= margin && p.x <= w - margin && p.y >= top && p.y <= h - foot {
        return None;
    }
    let (cx, cy) = (w / 2.0, h / 2.0);
    let (mut dx, mut dy) = (p.x - cx, p.y - cy);
    if !p.front {
        dx = -dx;
        dy = -dy;
    }
    if dx.abs() < 1e-6 && dy.abs() < 1e-6 {
        dy = 1.0;
    }
    let sx = (cx - margin) / dx.abs().max(1e-6);
    let sy = (if dy < 0.0 { cy - top } else { cy - foot }) / dy.abs().max(1e-6);
    let k = sx.min(sy);
    Some((cx + dx * k, cy + dy * k, dx.atan2(-dy).to_degrees()))
}

/// Liang-Barsky: the part of a..b inside the square [lo, hx] x [lo, hy], as `(t0, t1)`.
fn span_in(a: (f64, f64), b: (f64, f64), lo: f64, hx: f64, hy: f64) -> Option<(f64, f64)> {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let (mut t0, mut t1) = (0.0f64, 1.0f64);
    for (p, q) in [(-dx, a.0 - lo), (dx, hx - a.0), (-dy, a.1 - lo), (dy, hy - a.1)] {
        if p == 0.0 {
            if q < 0.0 {
                return None;
            }
            continue;
        }
        let r = q / p;
        if p < 0.0 {
            if r > t1 {
                return None;
            }
            t0 = t0.max(r);
        } else {
            if r < t0 {
                return None;
            }
            t1 = t1.min(r);
        }
    }
    Some((t0, t1))
}

/// `routePath`: the route's runs on a `w x h` screen grown by [`ROUTE_CLIP_PX`], rounded to whole pixels, each run a
/// polyline. A point behind the eye breaks the line; a stretch off the screen is cut.
pub fn route_runs(points: &[Option<Projected>], w: f64, h: f64) -> Vec<Vec<(f64, f64)>> {
    let finite = w.is_finite() && h.is_finite();
    let lo = if finite { -ROUTE_CLIP_PX } else { f64::NEG_INFINITY };
    let (hx, hy) = (w + ROUTE_CLIP_PX, h + ROUTE_CLIP_PX);
    let mut runs: Vec<Vec<(f64, f64)>> = Vec::new();
    let (mut pen, mut on) = (false, false);
    let mut a = (0.0, 0.0);
    let r = |x: f64, y: f64| (js_round(x), js_round(y));
    for p in points {
        let Some(p) = p.filter(|p| p.front && p.x.is_finite() && p.y.is_finite()) else {
            pen = false;
            continue;
        };
        if !pen {
            on = p.x >= lo && p.x <= hx && p.y >= lo && p.y <= hy;
            if on {
                runs.push(vec![r(p.x, p.y)]);
            }
        } else if let Some((t0, t1)) = span_in(a, (p.x, p.y), lo, hx, hy) {
            if !on {
                runs.push(vec![r(a.0 + (p.x - a.0) * t0, a.1 + (p.y - a.1) * t0)]);
            }
            let end = if t1 == 1.0 { r(p.x, p.y) } else { r(a.0 + (p.x - a.0) * t1, a.1 + (p.y - a.1) * t1) };
            if let Some(run) = runs.last_mut() {
                run.push(end);
            }
            on = t1 == 1.0;
        }
        a = (p.x, p.y);
        pen = true;
    }
    runs
}

/// The runs as the JS's SVG path (`M x y L x y ...`), for comparing with it.
pub fn route_svg(runs: &[Vec<(f64, f64)>]) -> String {
    let mut d = String::new();
    for run in runs {
        for (i, (x, y)) in run.iter().enumerate() {
            d += &format!("{}{x} {y} ", if i == 0 { 'M' } else { 'L' });
        }
    }
    d.trim().to_string()
}

/// A mark the view places this frame.
#[derive(Debug, Clone, PartialEq)]
pub struct Mark {
    pub key: String,
    pub label: String,
    /// Words, the first the look: `traveller`, `party`, `traveller ship`, `yard stable` ...
    pub kind: String,
    pub x: f64,
    pub y: f64,
    pub front: bool,
    /// A click on it is taken.
    pub pick: bool,
    /// It carries a renown badge.
    pub badge: bool,
}

/// A mark where it was drawn: `held` when it is held to the screen's edge.
#[derive(Debug, Clone, PartialEq)]
pub struct Placed {
    pub mark: Mark,
    pub x: f64,
    pub y: f64,
    pub held: bool,
}

/// `isShipKind`.
pub fn is_ship_kind(kind: &str) -> bool {
    kind.split(|c: char| !c.is_alphanumeric()).any(|w| w == "ship")
}

/// `yardMarkKind`: a yard mark's own kind, the stable's when it names none the glyphs know.
pub fn yard_mark_kind(kind: &str) -> &'static str {
    match kind.split(' ').nth(1).unwrap_or("") {
        "transport" => "transport",
        "carpenter" => "carpenter",
        "shipyard" => "shipyard",
        "lighthouse" => "lighthouse",
        "docks" => "docks",
        _ => "stable",
    }
}

/// "{n} travellers".
pub fn crowd_label(n: usize) -> String {
    format!("{n} travellers")
}

/// `declutterTravellers`: travellers near each other (by [`TV_CROWD_PX`], [`TV_CROWD_EDGE_PX`] on the edge) become
/// one crowd mark; at most [`TV_BADGES_MAX`] lone travellers keep their badges, nearest the feet first. The marks
/// keep their drawing order, a crowd where its first member was.
pub fn declutter_travellers(placed: Vec<Placed>, feet: (f64, f64)) -> Vec<Placed> {
    let is_trav = |q: &Placed| q.mark.kind.split(' ').next() == Some("traveller");
    let near = |q: &Placed| (q.x - feet.0).hypot(q.y - feet.1);
    let mut out: Vec<(usize, Placed)> = Vec::new();
    let mut trav: Vec<(usize, Placed)> = Vec::new();
    for (i, q) in placed.into_iter().enumerate() {
        if is_trav(&q) {
            trav.push((i, q));
        } else {
            out.push((i, q));
        }
    }
    dfo_js::sort_by(&mut trav, |a, b| {
        let d = near(&a.1) - near(&b.1);
        if d != 0.0 && !d.is_nan() {
            d
        } else {
            f64::from(dfo_js::utf16_cmp(&a.1.mark.key, &b.1.mark.key) as i8)
        }
    });
    struct Group {
        held: bool,
        x: f64,
        y: f64,
        members: Vec<(usize, Placed)>,
    }
    let mut groups: Vec<Group> = Vec::new();
    for (i, q) in trav {
        let r = if q.held { TV_CROWD_EDGE_PX } else { TV_CROWD_PX };
        match groups.iter_mut().find(|g| g.held == q.held && (g.x - q.x).hypot(g.y - q.y) <= r) {
            Some(g) => g.members.push((i, q)),
            None => groups.push(Group { held: q.held, x: q.x, y: q.y, members: vec![(i, q)] }),
        }
    }
    let mut badges = 0;
    for g in groups {
        let n = g.members.len();
        let first = g.members.iter().map(|m| m.0).min().unwrap_or(0);
        if n == 1 {
            let (i, mut lead) = g.members.into_iter().next().expect("a group has a member");
            if lead.mark.badge {
                if !lead.held && badges < TV_BADGES_MAX {
                    badges += 1;
                } else {
                    lead.mark.badge = false;
                }
            }
            out.push((i, lead));
            continue;
        }
        let lead = &g.members[0].1;
        let (x, y) = if g.held {
            (lead.x, lead.y)
        } else {
            let sx: f64 = dfo_js::sum(g.members.iter().map(|m| m.1.x));
            let sy: f64 = dfo_js::sum(g.members.iter().map(|m| m.1.y));
            (js_round(sx / n as f64), js_round(sy / n as f64))
        };
        let ship = g.members.iter().all(|m| is_ship_kind(&m.1.mark.kind));
        let mark = Mark {
            key: format!("crowd:{}", lead.mark.key),
            label: crowd_label(n),
            kind: format!("traveller crowd{}", if ship { " ship" } else { "" }),
            x: lead.mark.x,
            y: lead.mark.y,
            front: true,
            pick: false,
            badge: false,
        };
        out.push((first, Placed { mark, x, y, held: lead.held }));
    }
    out.sort_by_key(|(i, _)| *i);
    out.into_iter().map(|(_, q)| q).collect()
}

/// One frame of the view, from the caller.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ViewFrame {
    pub feet: Option<Projected>,
    /// The chevron's degrees.
    pub heading: Option<f64>,
    pub where_: String,
    /// The bar's hint: [`travel_view_mouse_hint`] or [`TOUCH_HINT`].
    pub hint: String,
    pub trip: String,
    pub sky: String,
    pub route: Vec<Option<Projected>>,
    pub marks: Vec<Mark>,
}

/// The HUD: draws a frame and keeps the boxes a click may take.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TravelViewHud {
    hits: Vec<([f64; 4], String)>,
}

fn mark_color(kind: &str) -> [f64; 4] {
    let look = kind.split(' ').next().unwrap_or("");
    let rgb = MARK_COLORS.iter().find(|(k, _)| *k == look).map_or(0xe9e4d9, |c| c.1);
    hex(rgb, 1.0)
}

impl TravelViewHud {
    /// `travelViewHudPickAt`: the key of the topmost pickable mark at window `(x, y)`.
    pub fn pick_at(&self, x: f64, y: f64) -> Option<&str> {
        self.hits.iter().rev().find(|(b, _)| x >= b[0] && x <= b[2] && y >= b[1] && y <= b[3]).map(|h| h.1.as_str())
    }

    /// Draws in window pixels (`w x h`); `m` places the classic font's scale.
    pub fn draw(&mut self, out: &mut Quads, f: &ViewFrame, w: f64, h: f64, m: Metrics, font: &Font) {
        self.hits.clear();
        let px = Metrics { s: m.s, ox: 0.0, oy: 0.0 };
        let s = m.s;
        // the route, a dotted line
        for run in route_runs(&f.route, w, h) {
            for pair in run.windows(2) {
                let (a, b) = (pair[0], pair[1]);
                let n = ((b.0 - a.0).hypot(b.1 - a.1) / (3.0 * s)).ceil().max(1.0) as usize;
                for k in 0..=n {
                    let t = k as f64 / n as f64;
                    let (x, y) = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
                    out.push(dfo_ui::Quad {
                        tex: None,
                        x: x - s,
                        y: y - s,
                        w: 2.0 * s,
                        h: 2.0 * s,
                        uv: dfo_ui::FULL_UV,
                        color: hex(0xc08a3e, 0.9),
                    });
                }
            }
        }
        let lines: Vec<&str> = [f.where_.as_str(), f.trip.as_str(), f.sky.as_str(), f.hint.as_str()]
            .into_iter()
            .filter(|l| !l.is_empty())
            .collect();
        let bar_h = 3.0 + lines.len() as f64 * 9.0;
        draw_rect(out, px, 0.0, 0.0, w / s, bar_h, [14.0 / 255.0, 16.0 / 255.0, 19.0 / 255.0, 0.72]);
        // the marks: on the screen, or held to its edge (below the bar)
        let feet = f.feet.filter(|p| p.front).map_or((w / 2.0, h / 2.0), |p| (p.x, p.y));
        let placed: Vec<Placed> = f
            .marks
            .iter()
            .map(|mk| {
                let p = Projected { x: mk.x, y: mk.y, front: mk.front };
                match edge_hold(p, w, h, TV_EDGE_MARGIN, TV_EDGE_MARGIN + bar_h * s, TV_EDGE_MARGIN) {
                    None => Placed { mark: mk.clone(), x: mk.x, y: mk.y, held: false },
                    Some((x, y, _)) => Placed { mark: mk.clone(), x, y, held: true },
                }
            })
            .collect();
        for q in declutter_travellers(placed, feet) {
            let c = mark_color(&q.mark.kind);
            let r = if q.held { 2.0 } else { 3.0 } * s;
            out.push(dfo_ui::Quad {
                tex: None,
                x: q.x - r,
                y: q.y - r,
                w: 2.0 * r,
                h: 2.0 * r,
                uv: dfo_ui::FULL_UV,
                color: c,
            });
            if !q.mark.label.is_empty() {
                let tw = measure_text(&font.fnt, &q.mark.label) * s;
                // a held mark's name stays whole on the screen
                let (lx, ly) = ((q.x - tw / 2.0).clamp(s, (w - tw - s).max(s)), q.y + r + s);
                shadow_text(out, font, &q.mark.label, px, lx / s, ly / s, Label::default());
                if q.mark.pick {
                    self.hits.push((
                        [q.x - r.max(tw / 2.0), q.y - r, q.x + r.max(tw / 2.0), ly + 8.0 * s],
                        q.mark.key.clone(),
                    ));
                }
            } else if q.mark.pick {
                self.hits.push(([q.x - r, q.y - r, q.x + r, q.y + r], q.mark.key.clone()));
            }
        }
        // the player's chevron: a small bright square with a pip toward the heading
        if let Some(p) = f.feet.filter(|p| p.front) {
            draw_rect(out, px, p.x / s - 2.0, p.y / s - 2.0, 4.0, 4.0, hex(0xe9e4d9, 1.0));
            if let Some(deg) = f.heading {
                let (dx, dy) = (deg.to_radians().sin(), -deg.to_radians().cos());
                draw_rect(out, px, p.x / s + dx * 4.0 - 1.0, p.y / s + dy * 4.0 - 1.0, 2.0, 2.0, hex(0xc08a3e, 1.0));
            }
        }
        // the bar
        for (i, l) in lines.iter().enumerate() {
            let label = Label { center_in: Some(w / s), ..Label::default() };
            shadow_text(out, font, &dfo_ui::page::fit(font, l, w / s - 4.0), px, 0.0, 2.0 + i as f64 * 9.0, label);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(x: f64, y: f64) -> Option<Projected> {
        Some(Projected { x, y, front: true })
    }

    #[test]
    fn the_route_is_cut_to_the_grown_screen_and_broken_behind_the_eye() {
        let runs = route_runs(&[p(10.0, 10.0), p(500.0, 10.0), None, p(20.0, 20.0), p(30.0, 30.4)], 100.0, 100.0);
        assert_eq!(route_svg(&runs), "M10 10 L116 10 M20 20 L30 30");
    }

    #[test]
    fn a_mark_behind_is_held_below() {
        let (x, y, _) =
            edge_hold(Projected { x: 50.0, y: 50.0, front: false }, 100.0, 100.0, 10.0, 10.0, 10.0).unwrap();
        assert_eq!((x, y), (50.0, 90.0));
    }

    #[test]
    fn near_travellers_crowd_into_one() {
        let t = |k: &str, x: f64| Placed {
            mark: Mark {
                key: k.into(),
                label: k.into(),
                kind: "traveller ship".into(),
                x,
                y: 0.0,
                front: true,
                pick: true,
                badge: false,
            },
            x,
            y: 0.0,
            held: false,
        };
        let out = declutter_travellers(vec![t("a", 0.0), t("b", 10.0), t("c", 300.0)], (0.0, 0.0));
        assert_eq!(out.len(), 2);
        assert_eq!(out[0].mark.label, "2 travellers");
        assert_eq!(out[0].mark.kind, "traveller crowd ship");
        assert_eq!(out[0].x, 5.0);
    }
}
