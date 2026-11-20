//! The journey bar (`src/ui/enhanced/enhancedTravelControl.js`, its sheet `enhancedStyle.js` `.travelpanel-*` and
//! Plus's `TRAVEL_CSS`, the pace dials of `src/ui/travel/travelPaceControls.js`): where the journey goes and how far,
//! the time's rate (held, and why), the ground it runs on, the two pace dials, Map, Camp and Exit, the journey's word
//! under the bar, and the junction map's disc - which outlives the bar at a junction stop.
//!
//! Departures, each named:
//! - The junction map's picture is the app's (`travelPathsOverlay.js` drawMapSection into a texture); the sheet frames
//!   it and draws it.
//! - Times sign "x" for the JS's "×": the FNT faces have no multiplication sign.

use dfo_ui::TexId;

use crate::kit::{Look, Rect, Role};
use crate::sheet::{Align, Face, Sheet, View};
use crate::tones::c;

use super::paint::{fit, frame, ink, upper, width};

/// The mod's own two tooltips.
pub const TIP_MAP: &str = "Consult Map";
pub const TIP_CAMP: &str = "Stop to Camp";
pub const GROUND_ROAD: &str = "on the road";
pub const GROUND_OPEN: &str = "off the road";
pub const STRANGER: &str = "stranger near";
pub const PACE_SPEED: &str = "Speed";
pub const PACE_FOE: &str = "Near enemies";

/// Why the clock is held (`TRAVEL_HELD_WHY`).
pub fn held_why(why: &str) -> &'static str {
    match why {
        "ground" => "until the Overworld rises",
        "foes" => "with enemies near",
        "town" => "in town",
        _ => "while the land loads",
    }
}

/// The held line whole (`TRAVEL_HELD_TEXT`), in the JS's own sign.
pub fn held_text(n: u32, of: u32, why: &str) -> String {
    format!("Held to \u{d7}{n} of \u{d7}{of} {}", held_why(why))
}

/// The journey's time left: "2h 05m", "40m", or nothing.
pub fn eta_text(minutes_left: f64) -> String {
    if !minutes_left.is_finite() || minutes_left <= 0.0 {
        return String::new();
    }
    let h = (minutes_left / 60.0).trunc() as i64;
    let m = (minutes_left % 60.0).trunc() as i64;
    if h > 0 {
        format!("{h}h {m:02}m")
    } else {
        format!("{m}m")
    }
}

/// The straight line to the destination in map pixels.
pub fn distance_text(from: Option<(f64, f64)>, to: Option<(f64, f64)>) -> String {
    let (Some(a), Some(b)) = (from, to) else { return String::new() };
    let d = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
    let d = (d + 0.5).floor() as i64;
    if d <= 0 {
        "arriving".into()
    } else {
        format!("{d} pixel{} out", if d == 1 { "" } else { "s" })
    }
}

/// A pace dial: its rate and whether it steps down and up.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Dial {
    pub value: u32,
    pub down: bool,
    pub up: bool,
}

/// The journey.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TravelData {
    pub showing: bool,
    pub covered: bool,
    pub destination: String,
    pub following: bool,
    pub accel: u32,
    pub held: Option<u32>,
    pub held_why: String,
    pub on_road: bool,
    pub stranger: bool,
    pub minutes_left: f64,
    pub from: Option<(f64, f64)>,
    pub to: Option<(f64, f64)>,
    pub message: String,
    /// The junction map, on: its picture.
    pub junction: Option<TexId>,
    /// The speed and the near-enemies dials.
    pub pace: Option<[Dial; 2]>,
    /// A foe's bar stands under the compass (the bar steps down under it); its blade face is taller.
    pub foe_bar: Option<bool>,
    pub hud_scale: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TravelRequest {
    Map,
    Camp,
    Exit,
    /// A pace dial (0 speed, 1 near enemies) stepped down (-1) or up (+1).
    Pace(usize, i8),
}

/// The rate's socket's words: "x5 / x100" while held, "x40" else.
pub fn accel_text(d: &TravelData) -> String {
    let accel = if d.accel == 0 { 1 } else { d.accel };
    match d.held.filter(|h| *h < accel) {
        Some(h) => format!("x{h} / x{accel}"),
        None => format!("x{accel}"),
    }
}

/// Under the compass: 18 + 28 x scale + 20, and the foe's bar's 46 (its blade's 76) more while it stands.
pub fn bar_top(d: &TravelData) -> f64 {
    let k = if d.hud_scale > 0.0 { d.hud_scale } else { 1.0 };
    18.0 + 28.0 * k
        + 20.0
        + match d.foe_bar {
            Some(true) => 76.0 * k,
            Some(false) => 46.0 * k,
            None => 0.0,
        }
}

pub fn sheet(v: &View, d: &TravelData) -> Sheet<TravelRequest> {
    let mut s = Sheet::new();
    let junction_only = !d.showing && d.junction.is_some();
    if d.covered || (!d.showing && !junction_only) {
        return s;
    }
    let top = bar_top(d);
    let k = v.kit();
    let narrow = v.w <= 760.0;
    if !junction_only {
        // the four sections' widths, then the bar centred and as wide as them (at least min(720, 92vw))
        let name_face = Face::Title;
        let sub = [eta_text(d.minutes_left), distance_text(d.from, d.to)]
            .into_iter()
            .filter(|t| !t.is_empty())
            .collect::<Vec<_>>()
            .join("  -  ");
        let dest_w = 38.0 + width(v, name_face, &d.destination).max(width(v, Face::Small, &sub)).max(120.0);
        let accel = accel_text(d);
        let ground = if d.stranger {
            STRANGER
        } else if d.on_road {
            GROUND_ROAD
        } else {
            GROUND_OPEN
        };
        let speed_w = 36.0
            + (width(v, Face::Body, &accel) + 16.0).max(if d.held.is_some() { 92.0 } else { 64.0 }).max(width(
                v,
                Face::Small,
                ground,
            ));
        let pace_w = if d.pace.is_some() { 176.0 + 24.0 } else { 0.0 };
        let act_w = |w: &str| (width(v, Face::Body, &upper(w)) + 28.0).max(if narrow { 0.0 } else { 78.0 });
        let acts_w = 32.0 + act_w("Map") + act_w("Camp") + act_w("Exit") + 16.0;
        let min_w = if narrow { v.w - 24.0 } else { (720.0f64).min(v.w * 0.92) };
        let want = (dest_w + speed_w + pace_w + acts_w).max(min_w).min(v.w - 32.0);
        let lh_name = v.measure.line_h(name_face);
        let bh = (20.0 + v.measure.line_h(Face::Small) * 2.0 + lh_name).max(56.0);
        let bar = Rect::new(((v.w - want) / 2.0).floor(), top, want, bh);
        s.boxed(bar, Role::Window, Look::REST);
        let inner = bar.inset(2.0);
        let (acts, rest) = inner.cut_right(acts_w);
        let (pace, rest) = rest.cut_right(pace_w);
        let (speed, dest) = rest.cut_right(speed_w);
        for sep in [speed.x, pace.x, acts.x].into_iter().filter(|x| *x > dest.x) {
            s.fill(Rect::new(sep, inner.y, 2.0, inner.h), c("rgba(5,6,8,0.55)"));
            s.fill(Rect::new(sep + 2.0, inner.y, 1.0, inner.h), c("rgba(163,152,128,0.18)"));
        }
        // the destination
        let mut y = dest.y + 10.0;
        s.text(dest.x + 20.0, y, "TRAVELING TO", Face::Small, ink(v, "#a89f88"), Align::Left);
        y += v.measure.line_h(Face::Small) + 3.0;
        let name_col = if d.following { "#f3cf86" } else { "#efe8d6" };
        // the name is 21px, between the faces: Body where the Title face would cut it
        let face = if width(v, name_face, &d.destination) <= dest.w - 38.0 { name_face } else { Face::Body };
        s.text(dest.x + 20.0, y, fit(v, face, &d.destination, dest.w - 38.0), face, ink(v, name_col), Align::Left);
        y += lh_name + 3.0;
        s.text(dest.x + 20.0, y, fit(v, Face::Small, &sub, dest.w - 38.0), Face::Small, ink(v, "#c9bfa4"), Align::Left);
        // the time's rate
        let mut y = speed.y + 8.0;
        s.text(speed.x + speed.w / 2.0, y, "TIME", Face::Small, ink(v, "#a89f88"), Align::Centre);
        y += v.measure.line_h(Face::Small) + 6.0;
        let sock_w = (width(v, Face::Body, &accel) + 16.0).max(if d.held.is_some() { 92.0 } else { 64.0 });
        let sock = Rect::new(speed.x + (speed.w - sock_w) / 2.0, y, sock_w, 30.0);
        s.boxed(sock, Role::Well, Look::REST);
        let held = d.held.is_some_and(|h| h < d.accel.max(1));
        let accel_ink = if held { ink(v, "rgb(236,160,60)") } else { super::paint::gold(v) };
        s.label(v, sock, &accel, Face::Body, accel_ink);
        y += 36.0;
        let gcol = if d.stranger { "#ff3b2f" } else { "#c9bfa4" };
        s.text(speed.x + speed.w / 2.0, y, ground, Face::Small, ink(v, gcol), Align::Centre);
        // the pace dials
        if let Some(dials) = d.pace {
            let rows = Rect::new(pace.x + 12.0, pace.y + 6.0, pace.w - 24.0, pace.h - 12.0).rows(2, 4.0);
            for (i, (dial, row)) in dials.iter().zip(rows).enumerate() {
                let word = if i == 0 { PACE_SPEED } else { PACE_FOE };
                let (b, rest) = row.cut_right(24.0);
                let (num, a) = rest.cut_right(36.0);
                let (a, word_r) = a.cut_right(24.0);
                s.text(
                    word_r.x,
                    word_r.y + (word_r.h - v.measure.line_h(Face::Small)) / 2.0,
                    word,
                    Face::Small,
                    ink(v, "#c9bfa4"),
                    Align::Left,
                );
                s.button(
                    v,
                    a.centre(22.0, 22.0),
                    "-",
                    Role::Button,
                    Look::disabled(!dial.down),
                    TravelRequest::Pace(i, -1),
                );
                s.label(v, num, &format!("x{}", dial.value), Face::Small, super::paint::gold(v));
                s.button(
                    v,
                    b.centre(22.0, 22.0),
                    "+",
                    Role::Button,
                    Look::disabled(!dial.up),
                    TravelRequest::Pace(i, 1),
                );
            }
        }
        // Map, Camp, Exit
        let row = Rect::new(acts.x + 16.0, acts.y + 8.0, acts.w - 32.0, acts.h - 16.0);
        let mut x = row.x;
        for (w, req) in [("Map", TravelRequest::Map), ("Camp", TravelRequest::Camp), ("Exit", TravelRequest::Exit)] {
            let bw = act_w(w);
            let b = Rect::new(x, row.y + (row.h - 36.0) / 2.0, bw, 36.0);
            let role = if req == TravelRequest::Exit { Role::Warn } else { Role::Button };
            s.button(v, b, &upper(w), role, Look::REST, req);
            x += bw + 8.0;
        }
        if !d.message.is_empty() {
            let my = top + 104.0;
            let lines = v.measure.wrap(Face::Small, &d.message, v.w - 48.0);
            for (i, l) in lines.into_iter().enumerate() {
                s.text(
                    v.w / 2.0,
                    my + i as f64 * v.measure.line_h(Face::Small),
                    l,
                    Face::Small,
                    super::paint::gold(v),
                    Align::Centre,
                );
            }
        }
        let _ = k;
    }
    if let Some(tex) = d.junction {
        let size = if narrow { 108.0 } else { 160.0 };
        let jy = if junction_only { top } else { top + 112.0 };
        let r = Rect::new(v.w - if narrow { 14.0 } else { 22.0 } - size, jy, size, size);
        // the brass ring, the outline, the lit and dark stone, the outline again
        frame(&mut s, r.grow(6.0), 1.0, c("#050608"));
        frame(&mut s, r.grow(5.0), 1.0, c("#9a9079"));
        frame(&mut s, r.grow(4.0), 1.0, c("#25221b"));
        frame(&mut s, r.grow(3.0), 1.0, c("#050608"));
        frame(&mut s, r.grow(2.0), 2.0, c("#c08a3e"));
        s.fill(r, c("rgba(14,16,19,0.84)"));
        s.image(r, tex);
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::play::paint::testing::{assert_inside, view};
    use crate::skin::Skin;

    pub fn sample() -> TravelData {
        TravelData {
            showing: true,
            destination: "Daggerfall".into(),
            accel: 40,
            held: Some(5),
            held_why: "foes".into(),
            on_road: true,
            minutes_left: 125.0,
            from: Some((100.0, 50.0)),
            to: Some((130.0, 90.0)),
            message: "You are ambushed!".into(),
            junction: Some(TexId(1)),
            pace: Some([Dial { value: 40, down: true, up: true }, Dial { value: 5, down: false, up: true }]),
            hud_scale: 1.0,
            ..TravelData::default()
        }
    }

    #[test]
    fn words_and_bar() {
        assert_eq!(eta_text(125.0), "2h 05m");
        assert_eq!(distance_text(Some((10.0, 10.0)), Some((11.0, 10.0))), "1 pixel out");
        assert_eq!(held_text(5, 100, "foes"), "Held to \u{d7}5 of \u{d7}100 with enemies near");
        assert_eq!(accel_text(&sample()), "x5 / x40");
        for skin in [Skin::Enhanced, Skin::EnhancedPlus] {
            for (w, h) in [(960.0, 600.0), (640.0, 480.0)] {
                let v = view(w, h, skin);
                let s = sheet(&v, &sample());
                assert_inside(&v, &s);
                for want in [TravelRequest::Map, TravelRequest::Camp, TravelRequest::Exit, TravelRequest::Pace(1, 1)] {
                    let (r, _) = s.hits().into_iter().find(|(_, q)| *q == want).unwrap();
                    assert_eq!(s.hit_at(r.x + r.w / 2.0, r.y + r.h / 2.0), Some(want));
                }
                // a dial at its floor takes no press
                assert!(!s.hits().iter().any(|(_, q)| *q == TravelRequest::Pace(1, -1)));
            }
        }
        let v = view(960.0, 600.0, Skin::EnhancedPlus);
        let only = TravelData { showing: false, ..sample() };
        assert!(sheet(&v, &only).hits().is_empty());
        assert!(sheet(&v, &TravelData { covered: true, ..sample() }).items.is_empty());
    }
}
