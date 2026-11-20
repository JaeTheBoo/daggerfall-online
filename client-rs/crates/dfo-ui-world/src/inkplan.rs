//! The held map's dungeon and interior sheet, ported from `src/ui/ink/inkAutomap.js` and the flat parts of
//! `src/ui/ink/inkDungeonSolid.js`: the plan's pens, its static paint (the walked floor's wash, the revealed walls,
//! the dashed edges onto floor not yet seen, the doors and the way in), the floor strip down the paper's right edge,
//! the orbit (the sheet turned and tilted, eased toward its goal) and the orbit buttons along the paper's foot.
//!
//! The plan itself (wall chains, the walked cells) is built by the automap from the dungeon's geometry; it comes in
//! as a [`Plan`]. Departure: the 3D solid sheet (inkDungeonSolid's raised slabs) is not drawn; the flat plan is.

use crate::canvas::{Canvas, Pt, Rgba};
use crate::ink::{paint_caret, pen, rgba, to_paper, View, HALO_PEN, PARCHMENT, PARCHMENT_RGB};
use crate::mapui::{grab_hit, strip_scale, PaperBox};

/// PLAN_PEN.
pub mod plan_pen {
    use super::{pen, Rgba};
    pub const WALL: Rgba = pen::LINE;
    pub const WASH: Rgba = pen::WASH;
    pub const CARET: Rgba = pen::PLAYER;
    pub const BEACON: Rgba = pen::SELECT;
    pub const MARK: Rgba = pen::SOFT;
    pub const OPEN: Rgba = pen::SOFT;
    pub const NOTE: Rgba = pen::NAME;
    pub const STAIR: Rgba = pen::LINE;
}

pub const WALL_PEN: f64 = 1.5;
pub const WALL_PEN_MIN: f64 = 0.9;
pub const BEACON_R: f64 = 7.0;
pub const MARK_R: f64 = 3.2;

/// The walked floor's cells: `w x h` cells of `cell` plan units from `(x0, z0)`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Occupancy {
    pub x0: f64,
    pub z0: f64,
    pub cell: f64,
    pub w: usize,
    pub h: usize,
    pub walked: Vec<bool>,
}

/// One storey's plan in plan units (x east, y south).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Plan {
    pub chains: Vec<Vec<Pt>>,
    /// Edges onto floor not yet seen.
    pub open_chains: Vec<Vec<Pt>>,
    /// Doors and teleporters.
    pub marks: Vec<Pt>,
    /// The way in.
    pub entrance: Option<Pt>,
    pub walked: Option<Occupancy>,
}

/// `paintPlanStatic` (and the player's caret over it): the walked wash in row runs, the walls at a pen that thickens
/// with the zoom, the open edges dashed, the marks, the way in, the player. `clear` lays fresh parchment first;
/// without it the ink lands on what the canvas holds.
pub fn paint_plan(c: &mut Canvas, plan: &Plan, v: View, player: Option<(f64, f64, f64)>, clear: bool) {
    if clear {
        c.clear(PARCHMENT);
    }
    if let Some(o) = &plan.walked {
        for gz in 0..o.h {
            let mut gx = 0;
            while gx < o.w {
                if !o.walked[gz * o.w + gx] {
                    gx += 1;
                    continue;
                }
                let mut run = 1;
                while gx + run < o.w && o.walked[gz * o.w + gx + run] {
                    run += 1;
                }
                let (x0, y0) = to_paper(v, o.x0 + gx as f64 * o.cell, o.z0 + gz as f64 * o.cell);
                let (x1, y1) = to_paper(v, o.x0 + (gx + run) as f64 * o.cell, o.z0 + (gz + 1) as f64 * o.cell);
                c.fill_rect(x0, y0, x1 - x0, y1 - y0, plan_pen::WASH);
                gx += run;
            }
        }
    }
    let wall = (v.scale * 0.22).clamp(WALL_PEN_MIN, WALL_PEN * 1.6);
    let paper = |ch: &[Pt]| ch.iter().map(|p| to_paper(v, p.0, p.1)).collect::<Vec<_>>();
    for ch in plan.chains.iter().filter(|c| c.len() >= 2) {
        c.stroke(&paper(ch), wall, plan_pen::WALL);
    }
    for ch in plan.open_chains.iter().filter(|c| c.len() >= 2) {
        c.stroke_dashed(&paper(ch), (wall * 0.6).max(1.0), 3.0, 4.0, plan_pen::OPEN);
    }
    for m in &plan.marks {
        let (x, y) = to_paper(v, m.0, m.1);
        c.stroke_circle((x, y), MARK_R, 1.2, plan_pen::MARK);
    }
    if let Some(e) = plan.entrance {
        let (x, y) = to_paper(v, e.0, e.1);
        c.stroke_circle((x, y), BEACON_R, 2.0 * HALO_PEN + 1.5, pen::HALO);
        c.stroke_circle((x, y), BEACON_R, 1.5, plan_pen::BEACON);
    }
    if let Some((x, y, yaw)) = player {
        let (px, py) = to_paper(v, x, y);
        paint_caret(c, px, py, yaw, plan_pen::CARET);
    }
}

/// FLOOR_STRIP, paper pixels at the strip's reference width.
pub const FLOOR_PAD_X: f64 = 26.0;
pub const FLOOR_PAD_Y: f64 = 10.0;
pub const FLOOR_GAP: f64 = 7.0;
pub const FLOOR_FONT: f64 = 13.0;
pub const FLOOR_GRAB: f64 = 6.0;
pub const FLOOR_RULE: f64 = 1.3;
pub const FLOOR_STRIP_MAX: usize = 12;
pub const FLOOR_STRIP_MIN: usize = 3;
/// FLOOR_MARK: a row's you / way-out / quest marks.
pub const FLOOR_MARK_R: f64 = 3.0;
pub const FLOOR_MARK_GAP: f64 = 4.0;
pub const FLOOR_UNSEEN_ALPHA: f64 = 0.45;

/// A storey: its index and its label.
#[derive(Debug, Clone, PartialEq)]
pub struct Floor {
    pub index: i32,
    pub label: String,
}

/// What the strip marks.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FloorMarks {
    pub you: Option<i32>,
    pub exit: Option<i32>,
    pub quest: Vec<i32>,
    /// The storeys seen this run; `None` marks none unseen.
    pub seen: Option<Vec<i32>>,
    /// Room taken at the paper's top (the tab strip).
    pub reserve_top: f64,
    /// The hands' boxes over the paper (`x0, y0, x1, y1`).
    pub hands: Vec<[f64; 4]>,
}

/// A row of the strip; `more` is +1 or -1 for a chevron to more storeys above or below.
#[derive(Debug, Clone, PartialEq)]
pub struct FloorRow {
    pub index: i32,
    pub label: String,
    pub at: PaperBox,
    pub more: i32,
    pub live: bool,
    pub you: bool,
    pub exit: bool,
    pub quest: bool,
    pub faint: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FloorStrip {
    pub scale: f64,
    pub font_px: f64,
    pub rows: Vec<FloorRow>,
}

/// `visibleFloors`: the window of `max` storeys round the live one.
pub fn visible_floors(floors: &[Floor], live: i32, max: usize) -> &[Floor] {
    if floors.len() <= max {
        return floors;
    }
    let at = floors.iter().position(|f| f.index == live).unwrap_or(0) as i64;
    let lo = (at - (max as i64 >> 1)).clamp(0, (floors.len() - max) as i64) as usize;
    &floors[lo..lo + max]
}

/// `floorStripLayout`: the storeys down the paper's right edge, the top storey first, a chevron where more do not
/// fit; the hands over the paper shorten the strip to what stands clear of them.
pub fn floor_strip_layout(
    floors: &[Floor],
    live: i32,
    paper_w: f64,
    measure: Option<crate::mapui::Measure>,
    o: &FloorMarks,
) -> FloorStrip {
    let scale = strip_scale(paper_w);
    let font_px = FLOOR_FONT * scale;
    let row_h = font_px * 1.25;
    let (gap, pad_x, pad_y) = (FLOOR_GAP * scale, FLOOR_PAD_X * scale, FLOOR_PAD_Y * scale);
    let width = |t: &str| measure.map_or(t.chars().count() as f64 * font_px * 0.52, |m| m(t, font_px));
    let top = o.reserve_top + pad_y;
    let widest = floors.iter().map(|f| width(&f.label)).fold(0.0, f64::max);
    let marks_w = |i: i32| {
        let (r, g) = (FLOOR_MARK_R * scale, FLOOR_MARK_GAP * scale);
        g + if o.you == Some(i) { r * 1.6 + g } else { 0.0 }
            + if o.exit == Some(i) { r * 2.0 + g } else { 0.0 }
            + if o.quest.contains(&i) { r * 2.4 } else { 0.0 }
    };
    let room = floors.iter().map(|f| marks_w(f.index) + FLOOR_MARK_GAP * scale).fold(pad_x, f64::max);
    let left = paper_w - room - widest;
    let mut max = FLOOR_STRIP_MAX as i64;
    for h in &o.hands {
        if h[2] <= left || h[0] >= paper_w || h[1] <= top {
            continue;
        }
        max = max.min(((h[1] - pad_y - top + gap) / (row_h + gap)).floor() as i64);
    }
    let max = max.max(FLOOR_STRIP_MIN as i64) as usize;
    let (shown, above, below) = if floors.len() <= max {
        (floors, None, None)
    } else {
        let shown = visible_floors(floors, live, (max - 2).max(1));
        let lo = floors.iter().position(|f| f == &shown[0]).unwrap_or(0);
        let hi = lo + shown.len() - 1;
        (shown, (hi + 1 < floors.len()).then(|| floors[hi + 1].index), (lo > 0).then(|| floors[lo - 1].index))
    };
    let mut rows: Vec<FloorRow> = Vec::new();
    let chevron = font_px * 1.1;
    let mut push = |index: i32, label: String, w: f64, x: f64, more: i32, live_row: bool| {
        let y = top + rows.len() as f64 * (row_h + gap);
        let faint = o.seen.as_ref().is_some_and(|s| !s.contains(&index)) && index != live && more == 0;
        rows.push(FloorRow {
            index,
            at: PaperBox { x, y, w, h: row_h },
            more,
            live: live_row,
            you: more == 0 && o.you == Some(index),
            exit: more == 0 && o.exit == Some(index),
            quest: more == 0 && o.quest.contains(&index),
            faint,
            label,
        });
    };
    if let Some(a) = above {
        push(a, String::new(), chevron, paper_w - pad_x - chevron, 1, false);
    }
    for f in shown.iter().rev() {
        let w = width(&f.label);
        push(f.index, f.label.clone(), w, paper_w - room - w, 0, f.index == live);
    }
    if let Some(b) = below {
        push(b, String::new(), chevron, paper_w - pad_x - chevron, -1, false);
    }
    FloorStrip { scale, font_px, rows }
}

/// `floorStripHit`: the storey under a paper point, by the grab law.
pub fn floor_strip_hit(layout: &FloorStrip, px: f64, py: f64) -> Option<i32> {
    let boxes: Vec<PaperBox> = layout.rows.iter().map(|r| r.at).collect();
    grab_hit(&boxes, px, py, FLOOR_GRAB * layout.scale).map(|i| layout.rows[i].index)
}

/// ORBIT: the turned sheet's rest, its limits, its steps and its ease.
pub const YAW_REST: f64 = -0.62;
pub const PITCH_REST: f64 = 1.12;
pub const PITCH_MIN: f64 = 0.2;
pub const PITCH_MAX: f64 = std::f64::consts::FRAC_PI_2;
pub const YAW_STEP: f64 = std::f64::consts::FRAC_PI_4;
pub const PITCH_STEP: f64 = 0.16;
pub const DRAG_YAW: f64 = 0.008;
pub const DRAG_PITCH: f64 = 0.006;
pub const ORBIT_EASE: f64 = 10.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Orbit {
    pub yaw: f64,
    pub pitch: f64,
    pub goal_yaw: f64,
    pub goal_pitch: f64,
}

impl Default for Orbit {
    fn default() -> Self {
        Orbit { yaw: YAW_REST, pitch: PITCH_REST, goal_yaw: YAW_REST, goal_pitch: PITCH_REST }
    }
}

/// `easeOrbit`: toward the goal over `dt`, the yaw the short way round.
pub fn ease_orbit(mut o: Orbit, dt: f64) -> Orbit {
    let k = (dt * ORBIT_EASE).min(1.0);
    let d = o.goal_yaw - o.yaw;
    let dy = d.sin().atan2(d.cos());
    o.yaw = if dy.abs() < 1e-4 { o.goal_yaw } else { o.yaw + dy * k };
    let dp = o.goal_pitch - o.pitch;
    o.pitch = if dp.abs() < 1e-4 { o.goal_pitch } else { o.pitch + dp * k };
    o
}

/// `headingOnPaper`: a plan heading (0 north) as a heading on a turned sheet, through `project`.
pub fn heading_on_paper(project: &dyn Fn(f64, f64) -> Pt, px: f64, py: f64, yaw: f64) -> f64 {
    let (x, y) = project(px, py);
    let (ax, ay) = project(px + yaw.sin(), py - yaw.cos());
    (ax - x).atan2(-(ay - y))
}

/// ORBIT_BUTTONS: each button's id and tip, in order along the foot.
pub const ORBIT_BUTTONS: [(&str, &str); 8] = [
    ("turnLeft", "Turn left (Q)"),
    ("turnRight", "Turn right (E)"),
    ("tiltUp", "Tilt toward top-down (R)"),
    ("tiltDown", "Tilt toward side view (F)"),
    ("floorUp", "Up a floor (PgUp)"),
    ("floorDown", "Down a floor (PgDn)"),
    ("flat", "Flat plan or 3D (P)"),
    ("home", "Back to you (Home)"),
];
pub const BUTTON_R: f64 = 13.0;

/// A placed orbit button: its id, tip and centre.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OrbitButton {
    pub id: &'static str,
    pub tip: &'static str,
    pub x: f64,
    pub y: f64,
    pub r: f64,
}

/// `orbitButtonsLayout`: a row along the paper's foot, centred in the parchment clear of the hands.
pub fn orbit_buttons_layout(paper_w: f64, paper_h: f64, hands: &[[f64; 4]]) -> Vec<OrbitButton> {
    let (r, gap) = (BUTTON_R, 2.0 * BUTTON_R + 7.0);
    let (mut x0, mut x1) = (0.0f64, paper_w);
    for h in hands {
        if h[2] < paper_w / 2.0 {
            x0 = x0.max(h[2]);
        } else {
            x1 = x1.min(h[0]);
        }
    }
    let (mid, y) = ((x0 + x1) / 2.0, paper_h - r - 10.0);
    let first = mid - (ORBIT_BUTTONS.len() - 1) as f64 * gap / 2.0;
    ORBIT_BUTTONS
        .iter()
        .enumerate()
        .map(|(i, (id, tip))| OrbitButton { id, tip, x: first + i as f64 * gap, y, r })
        .collect()
}

/// `orbitButtonHit`: the button within its radius and three pixels.
pub fn orbit_button_hit(layout: &[OrbitButton], px: f64, py: f64) -> Option<&'static str> {
    layout.iter().find(|b| (px - b.x).powi(2) + (py - b.y).powi(2) <= (b.r + 3.0).powi(2)).map(|b| b.id)
}

/// `paintOrbitButtons`: each a parchment disc in a halo ring and the pen's ring; the hovered one a little larger.
/// The glyphs inside are the caller's (TOOL_ICONS are line drawings).
pub fn paint_orbit_buttons(c: &mut Canvas, layout: &[OrbitButton], hover: Option<&str>) {
    let disc: Rgba = rgba(PARCHMENT_RGB, 0.55);
    for b in layout {
        let r = b.r * if hover == Some(b.id) { 1.08 } else { 1.0 };
        c.stroke_circle((b.x, b.y), r, 2.0 * HALO_PEN + 1.2, pen::HALO);
        c.fill_circle((b.x, b.y), r, disc);
        c.stroke_circle((b.x, b.y), r, 1.2, pen::LINE);
    }
}

/// TOOL_ICONS as strokes in their 24-unit box (src/ui/heldMap.js's SVG paths, arcs as polylines); a closed path repeats its
/// first point, and `home` is filled.
fn tool_icon(id: &str) -> Vec<Vec<Pt>> {
    let arc = |cx: f64, cy: f64, r: f64, a0: f64, a1: f64| -> Vec<Pt> {
        (0..=16).map(|i| a0 + (a1 - a0) * i as f64 / 16.0).map(|a: f64| (cx + r * a.cos(), cy + r * a.sin())).collect()
    };
    let pi = std::f64::consts::PI;
    match id {
        "turnLeft" => vec![
            arc(12.0, 13.0, 7.0, pi, -0.35 * pi + 2.0 * pi).into_iter().rev().collect(),
            vec![(8.0, 1.0), (8.0, 5.2), (12.2, 5.2)],
        ],
        "turnRight" => vec![arc(12.0, 13.0, 7.0, -0.65 * pi, pi), vec![(16.0, 1.0), (16.0, 5.2), (11.8, 5.2)]],
        "tiltUp" => vec![
            vec![(3.0, 17.0), (12.0, 13.0), (21.0, 17.0)],
            vec![(12.0, 13.0), (12.0, 3.0)],
            vec![(8.0, 7.0), (12.0, 3.0), (16.0, 7.0)],
        ],
        "tiltDown" => vec![
            vec![(3.0, 8.0), (12.0, 12.0), (21.0, 8.0)],
            vec![(12.0, 12.0), (12.0, 21.0)],
            vec![(8.0, 17.0), (12.0, 21.0), (16.0, 17.0)],
        ],
        "floorUp" => vec![
            vec![(2.0, 21.0), (7.0, 21.0), (7.0, 16.0), (12.0, 16.0), (12.0, 11.0), (17.0, 11.0), (17.0, 6.0)],
            vec![(14.0, 9.0), (17.0, 6.0), (20.0, 9.0)],
        ],
        "floorDown" => vec![
            vec![(2.0, 6.0), (7.0, 6.0), (7.0, 11.0), (12.0, 11.0), (12.0, 16.0), (17.0, 16.0), (17.0, 21.0)],
            vec![(14.0, 18.0), (17.0, 21.0), (20.0, 18.0)],
        ],
        "flat" => vec![
            vec![(4.0, 4.0), (20.0, 4.0), (20.0, 20.0), (4.0, 20.0), (4.0, 4.0)],
            vec![(4.0, 12.0), (20.0, 12.0)],
            vec![(12.0, 4.0), (12.0, 20.0)],
        ],
        "home" => vec![vec![(12.0, 3.0), (18.0, 20.0), (12.0, 16.0), (6.0, 20.0), (12.0, 3.0)]],
        _ => vec![],
    }
}

/// The glyph of each orbit button inside its disc, in the pen.
pub fn paint_orbit_glyphs(c: &mut Canvas, layout: &[OrbitButton]) {
    for b in layout {
        let k = b.r * 1.1 / 24.0;
        let at = |p: &Pt| (b.x + (p.0 - 12.0) * k, b.y + (p.1 - 12.0) * k);
        for path in tool_icon(b.id) {
            let pts: Vec<Pt> = path.iter().map(at).collect();
            if b.id == "home" {
                c.fill_poly(&pts, pen::LINE);
            } else {
                c.stroke(&pts, 2.2 * k, pen::LINE);
            }
        }
    }
}

/// `paintFloorStrip`: each storey's label at paper-to-window `m` (live in the name's pen and ruled under, the rest
/// soft, an unseen one fainter), a chevron for more storeys that way.
pub fn draw_floor_strip(
    out: &mut dfo_ui::Quads,
    font: &dfo_ui::text::Font,
    strip: &FloorStrip,
    m: dfo_ui::native::Metrics,
) {
    use dfo_ui::text::{shadow_text, Label};
    let scale = crate::mapui::font_scale(font, strip.font_px);
    for r in &strip.rows {
        if r.more != 0 {
            let up = if r.more > 0 { "^" } else { "v" };
            shadow_text(
                out,
                font,
                up,
                m,
                r.at.x,
                r.at.y,
                Label { color: pen::SOFT, shadow_offset: 0.0, scale, ..Label::default() },
            );
            continue;
        }
        let mut color = if r.live { pen::NAME } else { pen::SOFT };
        if r.faint {
            color[3] *= FLOOR_UNSEEN_ALPHA;
        }
        shadow_text(
            out,
            font,
            &r.label,
            m,
            r.at.x,
            r.at.y,
            Label { color, shadow_offset: 0.0, scale, ..Label::default() },
        );
        if r.live {
            dfo_ui::native::draw_rect(out, m, r.at.x, r.at.y + r.at.h, r.at.w, FLOOR_RULE * strip.scale, pen::LINE);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn floors(n: i32) -> Vec<Floor> {
        (0..n).map(|i| Floor { index: i, label: format!("Floor {}", i + 1) }).collect()
    }

    #[test]
    fn the_window_centres_on_the_live_floor() {
        let f = floors(20);
        let v = visible_floors(&f, 10, 5);
        assert_eq!(v.iter().map(|f| f.index).collect::<Vec<_>>(), vec![8, 9, 10, 11, 12]);
        assert_eq!(visible_floors(&f, 0, 5)[0].index, 0);
    }

    #[test]
    fn a_tall_tower_gets_chevrons_and_the_top_floor_first() {
        let s = floor_strip_layout(&floors(20), 10, 520.0, None, &FloorMarks::default());
        assert_eq!(s.rows[0].more, 1);
        assert_eq!(s.rows.last().unwrap().more, -1);
        assert!(s.rows[1].index > s.rows[2].index);
        let live = s.rows.iter().find(|r| r.live).unwrap();
        assert_eq!(floor_strip_hit(&s, live.at.x + 1.0, live.at.y + 1.0), Some(10));
    }

    #[test]
    fn the_buttons_sit_between_the_hands() {
        let l = orbit_buttons_layout(500.0, 300.0, &[[0.0, 0.0, 100.0, 300.0]]);
        assert!(((l[0].x + l[7].x) / 2.0 - 300.0).abs() < 1e-9);
        assert_eq!(orbit_button_hit(&l, l[3].x + 15.0, l[3].y), Some("tiltDown"));
    }

    #[test]
    fn the_orbit_eases_the_short_way() {
        let o = ease_orbit(Orbit { yaw: 3.0, goal_yaw: -3.0, ..Orbit::default() }, 0.05);
        assert!(o.yaw > 3.0);
    }
}
