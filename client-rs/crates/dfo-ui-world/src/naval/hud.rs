//! The helm's readout, ported from `src/ui/naval/navalHud.js`: the plate (her name, waters, bars, chips, the
//! batteries' rose and the hint), the target card under the compass, the aim and the tally under the crosshair, the
//! broadside warning, the ships' tags, the crew's bars and the crew's lines.
//!
//! The pure laws are ported as they are ([`plate_place`], [`card_scale`], [`layout_crew_lines`],
//! [`layout_naval_tags`], [`naval_hud_text`] ...). The JS lays the readout out as DOM in CSS pixels; here
//! [`draw_naval_hud`] places the same parts as quads in window pixels with the classic font. Departures: no frame art
//! (flat plates in the kit's colours), no bar-loss strip or flashes, and the batteries' rose is a row of chips.

use std::collections::{HashMap, HashSet};

use dfo_ui::text::{draw_text, measure_text, Font};
use dfo_ui::{Quad, Quads};

use super::plural;

pub const NAVAL_FOE_STEP: f64 = 46.0;
pub const NAVAL_BLADE_STEP: f64 = 76.0;
pub const NAVAL_CARD_GAP: f64 = 8.0;
pub const NAVAL_CARD_W: f64 = 400.0;
pub const NAVAL_PLATE_W: f64 = 272.0;
pub const NAVAL_PLATE_TOUCH_BOTTOM: f64 = 16.0 + 48.0 + 12.0;
pub const NAVAL_BRACE_H: f64 = 48.0;
pub const NAVAL_BRACE_W: f64 = 96.0;
pub const CARD_CHUNK_MIN_LOSS: f64 = 1.0;
pub const CARD_HIT_S: f64 = 0.24;
pub const NAVAL_TAG_BAR_W: f64 = 44.0;
pub const CREW_BAR_W: f64 = 30.0;
pub const MATE_BAR_W: f64 = 52.0;
pub const MATE_FX_MAX: usize = 6;
pub const MATE_FX_BOX: f64 = 16.0;
/// src/net/social.js PARTY_GREEN_CSS, #73ff73.
pub const CREW_GREEN: [f64; 4] = [0x73 as f64 / 255.0, 1.0, 0x73 as f64 / 255.0, 1.0];
pub const CREW_BAR_RANGE: f64 = 45.0;
pub const CREW_BAR_LIFT: f64 = 0.3;
pub const CREW_BAR_UNDER_CEILING: f64 = 0.25;
pub const CREW_BAR_FROM: f64 = 0.2;
pub const CREW_FADE_FROM: f64 = 15.0;
pub const CREW_SAY_RANGE: f64 = 32.0;
pub const CREW_SAY_FADE_FROM: f64 = 12.0;
pub const CREW_SAY_MAX: usize = 6;
pub const CREW_SAY_W: f64 = 190.0;
pub const CREW_SAY_LIFT: f64 = 26.0;
pub const CREW_SAY_GAP: f64 = 3.0;
pub const CREW_SAY_CHAR_W: f64 = 6.2;
pub const CREW_SAY_LINE_H: f64 = 11.0 * 1.3;
pub const CREW_SAY_PAD_W: f64 = 14.0;
pub const CREW_SAY_PAD_H: f64 = 5.0;
pub const CREW_SAY_RING: f64 = 1.0;
const CREW_SAY_WRAP_SLACK: f64 = 0.85;
pub const CREW_SAY_EASE: f64 = 160.0;
pub const TAG_FADE_FROM: f64 = 150.0;
pub const TAG_FADE_TO: f64 = 0.55;
pub const NAVAL_PLATE_BOTTOM: f64 = 22.0;
pub const PLATE_GAP: f64 = 12.0;
pub const PLATE_SCALE_MIN: f64 = 0.5;
pub const PLATE_LAYOUT_S: f64 = 0.5;
pub const NAVAL_SHORT_H: f64 = 500.0;
pub const NAVAL_CARD_H: f64 = 95.0;
pub const CARD_SCALE_MIN: f64 = 0.75;
pub const NAVAL_WARN_UP: f64 = 62.0;
pub const NAVAL_WARN_UP_SHORT: f64 = 48.0;
pub const NAVAL_AIM_DOWN: f64 = 34.0;
pub const NAVAL_AIM_DOWN_SHORT: f64 = 20.0;
pub const NAVAL_CROSS_R: f64 = 16.0;
pub const NAVAL_CARD_ASIDE_H: f64 = 60.0;
pub const NAVAL_STACK_H: f64 = 64.0;
pub const NAVAL_STACK_HALF: f64 = 60.0;
pub const NAVAL_WARN_H: f64 = 30.0;
pub const NAVAL_WARN_HALF: f64 = 152.0;
pub const NAVAL_WARN_HALF_TOUCH: f64 = 112.0;
pub const TAG_DETAIL_M: f64 = 400.0;
pub const TAG_FOCUS_PX: f64 = 140.0;
pub const TAG_NAME_CHAR_W: f64 = 7.6;
pub const TAG_LINE_CHAR_W: f64 = 7.4;
pub const TAG_STATE_CHAR_W: f64 = 7.9;
pub const TAG_TEXT_H: f64 = 13.0;
pub const TAG_ROW_GAP: f64 = 2.0;
pub const TAG_BAR_H: f64 = 4.0;
pub const TAG_CLEAR: f64 = 3.0;
pub const TAG_HOLD: f64 = 8.0;

/// `cardTopPx`: the card's top under the compass at the HUD's `scale`, `foe` px more under a foe's bar.
pub fn card_top_px(scale: f64, foe: f64) -> f64 {
    18.0 + 28.0 * scale + 12.0 + foe * scale
}

/// A screen rect in px.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Bounds {
    pub left: f64,
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
}

/// `cardCentreUnder`: the card's centre under the helm panel's bar `helm`, held on a screen `w` wide at scale `kc`.
pub fn card_centre_under(helm: Bounds, w: f64, kc: f64) -> f64 {
    let c = helm.left + (helm.right - helm.left) / 2.0;
    if w.is_nan() || w <= 0.0 {
        return c;
    }
    let half = (NAVAL_CARD_W * kc).min(0.86 * w) / 2.0;
    half.max((w - half).min(c))
}

/// `crewBarPoint`: where a crewman's bar stands over `feet`, his body `height` tall; `up` is the place's raycast up
/// from `feet + CREW_BAR_FROM` (metres to the ceiling, `None` for open sky).
pub fn crew_bar_point(feet: [f64; 3], height: f64, up: Option<f64>) -> [f64; 3] {
    let want = feet[1] + height + CREW_BAR_LIFT;
    let from = feet[1] + CREW_BAR_FROM;
    let y = match up {
        Some(u) if u.is_finite() => from.max(want.min(from + u - CREW_BAR_UNDER_CEILING)),
        _ => want,
    };
    [feet[0], y, feet[2]]
}

/// `crewSayBox`: a bubble's `(w, h)` read off its words at the HUD's `scale`.
pub fn crew_say_box(text: &str, scale: f64) -> (f64, f64) {
    let run = text.chars().count() as f64 * CREW_SAY_CHAR_W;
    let lines = (run / (CREW_SAY_W * CREW_SAY_WRAP_SLACK)).ceil().max(1.0);
    (
        (CREW_SAY_W.min(run) + CREW_SAY_PAD_W + 2.0 * CREW_SAY_RING) * scale,
        (lines * CREW_SAY_LINE_H + CREW_SAY_PAD_H + 2.0 * CREW_SAY_RING) * scale,
    )
}

/// The kind of a crewman's line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SayKind {
    Talk,
    Sing,
    Shout,
}

/// A line over a crewman's head, at his head's screen point.
#[derive(Debug, Clone, PartialEq)]
pub struct SayPoint {
    pub x: f64,
    pub y: f64,
    pub text: String,
    pub name: Option<String>,
    pub who: Option<String>,
    pub kind: SayKind,
    pub distance: f64,
}

/// A line as laid out: `lift` px over its own place.
#[derive(Debug, Clone, PartialEq)]
pub struct SayLaid {
    pub x: f64,
    pub y: f64,
    pub text: String,
    pub kind: SayKind,
    pub distance: f64,
    pub lift: f64,
}

/// `crewSayMemory`: each bubble's first frame and its lift, across frames.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CrewSayMemory {
    pub seq: i64,
    pub bubbles: HashMap<String, (i64, f64)>,
}

struct Placed {
    x: f64,
    w: f64,
    top: f64,
    bottom: f64,
}

/// `layoutCrewLines`: the CREW_SAY_MAX nearest lines, nearest first, none over another; a chorus once.
pub fn layout_crew_lines(
    points: &[SayPoint],
    scale: f64,
    mut memory: Option<&mut CrewSayMemory>,
    dt: f64,
    top: f64,
) -> Vec<SayLaid> {
    struct Group<'a> {
        key: String,
        p: &'a SayPoint,
        n: usize,
        at: i64,
        born: i64,
    }
    let mut sorted: Vec<&SayPoint> = points.iter().collect();
    dfo_js::sort_by(&mut sorted, |a, b| a.distance - b.distance);
    let mut said: Vec<Group> = Vec::new();
    for p in sorted {
        let together = matches!(p.kind, SayKind::Sing | SayKind::Shout);
        let key = if together {
            format!("{}|{}", if p.kind == SayKind::Sing { "sing" } else { "shout" }, p.text)
        } else {
            format!("{}|{}", p.who.as_deref().or(p.name.as_deref()).unwrap_or(""), p.text)
        };
        if let Some(g) = said.iter_mut().find(|g| g.key == key) {
            g.n += 1;
        } else {
            let at = said.len() as i64;
            said.push(Group { key, p, n: 1, at, born: 0 });
        }
    }
    said.truncate(CREW_SAY_MAX);
    for g in &mut said {
        g.born = match memory.as_deref_mut() {
            Some(m) => match m.bubbles.get(&g.key) {
                Some(&(born, _)) => born,
                None => {
                    m.seq += 1;
                    m.seq
                }
            },
            None => g.at,
        };
    }
    let mut order: Vec<&Group> = said.iter().collect();
    order.sort_by_key(|g| g.born);
    let mut out: Vec<(SayLaid, String, i64)> = Vec::new();
    let mut placed: Vec<Placed> = Vec::new();
    for g in order {
        let p = g.p;
        let text = match (&p.name, g.n) {
            (Some(name), 1) => format!("{name}: {}", p.text),
            _ => p.text.clone(),
        };
        let (w, h) = crew_say_box(&text, scale);
        let foot = p.y - CREW_SAY_LIFT * scale;
        let mut bottom = foot;
        for _ in 0..=placed.len() {
            let under =
                placed.iter().find(|q| (q.x - p.x).abs() < (q.w + w) / 2.0 && bottom > q.top && bottom - h < q.bottom);
            match under {
                Some(q) => bottom = q.top - CREW_SAY_GAP * scale,
                None => break,
            }
        }
        let mut lift = (foot - bottom - 1e-9).ceil().max(0.0);
        if let Some(&(_, was)) = memory.as_deref().and_then(|m| m.bubbles.get(&g.key)) {
            if was > lift {
                let clear = |l: f64| {
                    !placed.iter().any(|q| {
                        (q.x - p.x).abs() < (q.w + w) / 2.0
                            && foot - l > q.top - CREW_SAY_GAP * scale
                            && foot - l - h < q.bottom + CREW_SAY_GAP * scale
                    })
                };
                let step = if dt > 0.0 { (CREW_SAY_EASE * scale * dt).floor().max(1.0) } else { 0.0 };
                let eased = lift.max(was - step);
                if clear(eased) {
                    lift = eased;
                } else if clear(was) {
                    lift = was;
                }
            }
        }
        if lift > 0.0 && foot - lift - h < top {
            continue;
        }
        placed.push(Placed { x: p.x, w, top: foot - lift - h, bottom: foot - lift });
        out.push((SayLaid { x: p.x, y: p.y, text, kind: p.kind, distance: p.distance, lift }, g.key.clone(), g.born));
    }
    if let Some(m) = memory {
        m.bubbles = out.iter().map(|(b, k, born)| (k.clone(), (*born, b.lift))).collect();
    }
    let mut laid: Vec<SayLaid> = out.into_iter().map(|(b, _, _)| b).collect();
    dfo_js::sort_by(&mut laid, |a, b| a.distance - b.distance);
    laid
}

/// A ship as the readout sees her: the card's target and every tag.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ShipSeen {
    pub id: Option<String>,
    pub name: String,
    /// `afloat`, `sinking`, `prize`, `struck`.
    pub state: String,
    pub boarded: bool,
    /// Her trade's colours; `unknown` until the glass makes them out.
    pub faction: String,
    pub hostile: bool,
    pub friendly: bool,
    pub bound: Option<String>,
    pub class_line: Option<String>,
    /// The tag's second line (her class, a crown's ship by her crown).
    pub line: Option<String>,
    pub captain: Option<String>,
    pub distance: Option<f64>,
    pub hull: Option<f64>,
    pub sail: Option<f64>,
    pub crew: Option<f64>,
    /// A tag's screen point over her highest spar.
    pub x: f64,
    pub y: f64,
    /// She is the card's ship.
    pub target: bool,
}

/// A ship in reach to go over the rail of: `board`, `hold` or `yard`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BoardOffer {
    pub kind: String,
    pub name: String,
}

fn card_state(t: &ShipSeen, board: Option<&BoardOffer>, key: &str) -> (String, &'static str) {
    let mine = board.filter(|b| b.name == t.name);
    if t.state == "sinking" {
        return ("Going down".into(), "sinking");
    }
    if t.state == "prize" {
        return match mine {
            Some(b) if b.kind == "hold" => (format!("Taken - {key}: open hold"), "board"),
            _ => ("Taken".into(), ""),
        };
    }
    if t.boarded {
        return ("Boarded".into(), "");
    }
    if t.state == "struck" {
        if mine.is_some_and(|b| b.kind == "board") {
            return (format!("Colors struck - {key}: board"), "board");
        }
        return ("Colors struck".into(), "");
    }
    if t.faction == "unknown" {
        return ("Colors unknown".into(), "");
    }
    let stance = if t.hostile {
        "Hostile"
    } else if t.friendly {
        "Friendly"
    } else {
        ""
    };
    let text = [stance, t.bound.as_deref().unwrap_or("")].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>();
    (
        text.join(" - "),
        if t.hostile {
            "hostile"
        } else if t.friendly {
            "friendly"
        } else {
            ""
        },
    )
}

/// `tagState`: a tag's state in words, none while she sails.
pub fn tag_state(t: &ShipSeen) -> String {
    if t.state == "afloat" && !t.boarded {
        String::new()
    } else {
        card_state(t, None, "").0
    }
}

/// `tagLine`: her second line within TAG_DETAIL_M, none past it.
pub fn tag_line(t: &ShipSeen) -> String {
    if t.distance.unwrap_or(f64::INFINITY) > TAG_DETAIL_M {
        return String::new();
    }
    [t.line.as_deref(), t.bound.as_deref()]
        .into_iter()
        .flatten()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" - ")
}

/// `tagAlpha`: whole to `from`, TAG_FADE_TO at `reach`.
pub fn tag_alpha(d: f64, reach: f64, from: f64) -> f64 {
    1.0 - (1.0 - TAG_FADE_TO) * ((d - from) / (reach - from).max(1.0)).clamp(0.0, 1.0)
}

/// `navalTagBox`: a tag's box, her point at its foot's middle.
pub fn naval_tag_box(t: &ShipSeen, detail: bool, scale: f64) -> Bounds {
    let line = if detail { tag_line(t) } else { String::new() };
    let state = tag_state(t);
    let n = |s: &str| s.chars().count() as f64;
    let w = (n(&t.name) * TAG_NAME_CHAR_W)
        .max(n(&line) * TAG_LINE_CHAR_W)
        .max(n(&state) * TAG_STATE_CHAR_W)
        .max(NAVAL_TAG_BAR_W)
        * scale;
    let rows = 1.0 + if line.is_empty() { 0.0 } else { 1.0 } + if state.is_empty() { 0.0 } else { 1.0 };
    let h = (rows * (TAG_TEXT_H + TAG_ROW_GAP) + TAG_BAR_H) * scale;
    Bounds { left: t.x - w / 2.0, right: t.x + w / 2.0, top: t.y - h, bottom: t.y }
}

/// `layoutNavalTags`: the tags clear of each other, in the order handed in, each with whether its second line shows.
/// `held` holds the ids left out last frame.
pub fn layout_naval_tags(
    points: &[ShipSeen],
    scale: f64,
    focus: Option<(f64, f64)>,
    held: &HashSet<String>,
) -> Vec<(usize, bool)> {
    let dist = |t: &ShipSeen| t.distance.unwrap_or(f64::INFINITY);
    let mut lead = points.iter().position(|t| t.target);
    if lead.is_none() {
        if let Some((fx, fy)) = focus {
            let mut best = TAG_FOCUS_PX * scale;
            for (i, t) in points.iter().enumerate() {
                let d = (t.x - fx).hypot(t.y - fy);
                if d <= best {
                    best = d;
                    lead = Some(i);
                }
            }
        } else {
            for (i, t) in points.iter().enumerate() {
                if lead.is_none_or(|l| dist(t) < dist(&points[l])) {
                    lead = Some(i);
                }
            }
        }
    }
    let rank = |i: usize| {
        if Some(i) == lead {
            0
        } else if points[i].hostile {
            1
        } else {
            2
        }
    };
    let mut order: Vec<usize> = (0..points.len()).collect();
    dfo_js::sort_by(&mut order, |&a, &b| {
        if rank(a) != rank(b) {
            f64::from(rank(a)) - f64::from(rank(b))
        } else {
            dist(&points[a]) - dist(&points[b])
        }
    });
    let mut placed: Vec<Bounds> = Vec::new();
    let mut keep: HashMap<usize, bool> = HashMap::new();
    for i in order {
        let t = &points[i];
        let detail = Some(i) == lead && !tag_line(t).is_empty();
        let b = naval_tag_box(t, detail, scale);
        let pad = (TAG_CLEAR + if t.id.as_ref().is_some_and(|id| held.contains(id)) { TAG_HOLD } else { 0.0 }) * scale;
        if placed.iter().any(|q| {
            b.left - pad < q.right && b.right + pad > q.left && b.top - pad < q.bottom && b.bottom + pad > q.top
        }) {
            continue;
        }
        placed.push(b);
        keep.insert(i, detail);
    }
    (0..points.len()).filter_map(|i| keep.get(&i).map(|&d| (i, d))).collect()
}

/// A band of the centre column the plate keeps clear of: its foot and the half-width it keeps from the centre line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Band {
    pub bottom: f64,
    pub half: f64,
}

/// What [`plate_place`] reads.
#[derive(Debug, Clone, PartialEq)]
pub struct PlateRoom {
    pub scale: f64,
    pub w: f64,
    pub h: f64,
    pub plate_w: f64,
    pub plate_h: f64,
    pub bottom: f64,
    pub right: f64,
    pub vitals: Option<Bounds>,
    pub over: Vec<Bounds>,
    pub bands: Vec<Band>,
}

impl Default for PlateRoom {
    fn default() -> Self {
        PlateRoom {
            scale: 1.0,
            w: 0.0,
            h: 0.0,
            plate_w: NAVAL_PLATE_W,
            plate_h: 0.0,
            bottom: NAVAL_PLATE_BOTTOM,
            right: 18.0,
            vitals: None,
            over: Vec::new(),
            bands: Vec::new(),
        }
    }
}

/// `platePlace`: the plate's `(scale, bottom)`.
pub fn plate_place(r: &PlateRoom) -> (f64, f64) {
    let (w, h) = (r.w, r.h);
    let mut foot = r.bottom;
    if let Some(v) = r.vitals {
        if h - foot > v.top && w - r.right - r.plate_w * r.scale < v.right + PLATE_GAP {
            foot = foot.max((h - v.top).ceil() + PLATE_GAP);
        }
    }
    let mut k = r.scale.max(0.0);
    let left = w - r.right - r.plate_w * k;
    let ceil = r.over.iter().filter(|o| o.right > left && o.left < w - r.right).map(|o| o.bottom).fold(0.0, f64::max);
    if r.plate_h > 0.0 {
        k = k.min((h - foot - ceil - PLATE_GAP) / r.plate_h);
    }
    for b in &r.bands {
        if r.plate_h > 0.0 && h - foot - r.plate_h * k < b.bottom && w - r.right - r.plate_w * k < w / 2.0 + b.half {
            k = k.min(((w / 2.0 - r.right - b.half) / r.plate_w).max((h - foot - b.bottom - PLATE_GAP) / r.plate_h));
        }
    }
    (PLATE_SCALE_MIN.max(r.scale.min(k)), foot)
}

/// `cardScale`: the card's scale in the column, or `None` where it stands aside.
pub fn card_scale(scale: f64, h: f64, top: f64, warn: bool) -> Option<f64> {
    let floor = h / 2.0 - if warn { NAVAL_WARN_UP * scale } else { NAVAL_CROSS_R } - PLATE_GAP;
    let k = scale.min((floor - top) / NAVAL_CARD_H);
    (k >= scale.min(CARD_SCALE_MIN)).then_some(k)
}

/// The Eltheric Ocean's waters as the plate says them.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct EtherWaters {
    pub veil: bool,
    pub band_name: String,
    pub depth: f64,
}

/// `etherWatersWords`: "The Reaches, 23 leagues past the Veil", or "The Veil".
pub fn ether_waters_words(e: &EtherWaters) -> String {
    if e.veil {
        return "The Veil".into();
    }
    let d = super::js_round(e.depth);
    format!(
        "{}, {} {} past the Veil",
        super::cap_first(&e.band_name),
        d.max(0.0),
        if d == 1.0 { "league" } else { "leagues" }
    )
}

/// `shotChipWord`: a battery's load in one word.
pub fn shot_chip_word(shot: &str) -> &'static str {
    match shot {
        "round" => "round",
        "grape" => "grape",
        "chain" => "chain",
        "heated" => "heated",
        _ => "",
    }
}

/// `shotLineWord`: a load as the aim's line says it.
pub fn shot_line_word(shot: &str) -> &'static str {
    match shot {
        "round" => "round shot",
        "grape" => "grapeshot",
        "chain" => "chain shot",
        "heated" => "heated shot",
        _ => "",
    }
}

fn side_word(side: &str) -> &'static str {
    match side {
        "bow" => "Bow",
        "port" => "Port",
        "starboard" => "Starboard",
        "stern" => "Stern",
        _ => "",
    }
}

fn gun_words(gun: &str) -> &'static str {
    match gun {
        "long" => "long guns",
        "swivel" => "swivels",
        "heavy" => "great guns",
        "chain" => "chasers",
        "barrel" => "fire barrels",
        _ => "guns",
    }
}

/// A number as JS prints it.
fn js_num(v: f64) -> String {
    if v == v.trunc() && v.abs() < 1e15 {
        format!("{}", v as i64)
    } else {
        format!("{v}")
    }
}

/// A share as a whole percent, bounded.
fn pct(v: f64) -> i64 {
    super::js_round(if v.is_nan() { 0.0 } else { v } * 100.0).clamp(0.0, 100.0) as i64
}

/// One battery of her guns.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Battery {
    /// `bow`, `port`, `starboard`, `stern`.
    pub side: String,
    /// `long`, `swivel`, `heavy`, `chain`, `barrel`.
    pub gun: String,
    pub guns: i64,
    pub barrels: i64,
    pub loaded: Option<bool>,
    pub ready: bool,
    pub progress: f64,
    pub fresh: bool,
    pub active: bool,
    pub shot: Option<String>,
    /// Seconds still loading.
    pub left: f64,
}

/// The guns laid.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Aim {
    pub side: String,
    pub barrel: bool,
    pub shot: Option<String>,
    pub range: f64,
    pub max: f64,
    pub hot: bool,
    /// `ready`, `reloading`, `braced`, `crippled`, `empty`; `None` reads as ready.
    pub state: Option<String>,
    pub left: f64,
}

/// The player's own ship at the helm.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct OwnShip {
    pub id: Option<String>,
    pub name: String,
    pub spirits: Option<String>,
    pub order: Option<String>,
    pub hull: f64,
    pub sail: Option<f64>,
    pub crew: Option<f64>,
    pub wrecked: bool,
    pub fire: bool,
    pub braced: bool,
    pub repairing: bool,
    pub mending: bool,
    pub repair_ordered: bool,
    pub stores: f64,
    pub blow: Option<String>,
}

/// The last volley's count.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Tally {
    pub hits: i64,
    pub balls: i64,
    pub holed: i64,
    pub rig: i64,
    pub men: i64,
}

/// A boarding under way: `kind` `board` (mine over her rail) or `repel` (hers over mine).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Boarding {
    pub kind: String,
    /// `grapple` or `fight`.
    pub phase: String,
    pub name: String,
    pub captain: Option<String>,
    pub captain_down: bool,
    pub down: i64,
    pub total: i64,
    pub yield_at: i64,
    pub raid: bool,
}

/// The host's model of the helm (src/scenes/naval/navalHost.js), as [`NavalHudState`] hands it each frame.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct NavalModel {
    pub armed: bool,
    pub aiming: bool,
    pub ship: Option<OwnShip>,
    pub batteries: Vec<Battery>,
    pub aim: Option<Aim>,
    pub target: Option<ShipSeen>,
    pub board: Option<BoardOffer>,
    pub ether: Option<EtherWaters>,
    pub crown: String,
    pub notoriety: i64,
    pub deep_waters: bool,
    pub incoming: bool,
    pub tally: Option<Tally>,
    pub boarding: Option<Boarding>,
}

/// What the readout draws from: the game's crates implement it.
pub trait NavalHudState {
    fn model(&self) -> Option<NavalModel>;
    /// The ships' tags, projected onto the screen.
    fn tags(&self) -> Vec<ShipSeen>;
}

/// The names the registry gives the attack, Activate and the brace.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Keys {
    pub aim: Option<String>,
    pub board: Option<String>,
    pub brace: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BatteryText {
    pub side: String,
    pub word: String,
    pub count: String,
    pub fill: i64,
    pub ready: bool,
    pub fresh: bool,
    pub active: bool,
    pub empty: bool,
    pub load: String,
    pub secs: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlateText {
    pub name: String,
    pub waters: String,
    pub anchors: i64,
    pub hull: i64,
    pub sail: Option<i64>,
    pub crew: Option<i64>,
    pub chips: Vec<&'static str>,
    pub batteries: Vec<BatteryText>,
    pub hint: String,
    pub brace: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AimText {
    pub text: String,
    pub range: String,
    pub hot: bool,
    pub dim: bool,
    pub target: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CardText {
    pub name: String,
    pub hostile: bool,
    pub friendly: bool,
    pub sub: String,
    pub hull: Option<i64>,
    pub sail: Option<i64>,
    pub crew: Option<i64>,
    pub state: String,
    pub state_kind: &'static str,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TallyText {
    pub hits: String,
    pub miss: bool,
    pub rest: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FightText {
    pub name: String,
    pub sub: String,
    pub state: String,
    pub kind: &'static str,
}

/// The readout's words: `navalHudText`'s.
#[derive(Debug, Clone, PartialEq)]
pub struct HudText {
    pub plate: Option<PlateText>,
    pub aim: Option<AimText>,
    pub card: Option<CardText>,
    /// The warning's words and its key.
    pub warn: Option<(String, String)>,
    pub tally: Option<TallyText>,
    pub fight: Option<FightText>,
}

/// CHIP_WORDS: a plate chip's words.
pub fn chip_words(chip: &str) -> &'static str {
    match chip {
        "wreck" => "Crippled",
        "fire" => "On fire",
        "brace" => "Braced",
        "mend" => "Mending",
        "repair" => "Repairing",
        _ => "",
    }
}

fn aim_tail(a: &Aim) -> String {
    match a.state.as_deref() {
        Some("reloading") => format!(" - reloading {:.1}\u{a0}s", a.left),
        Some("braced") => " - braced".into(),
        Some("crippled") => " - guns silent".into(),
        Some("empty") => " - no barrels".into(),
        _ if a.hot => " - on target".into(),
        _ => String::new(),
    }
}

fn fight_card(b: &Boarding) -> FightText {
    if b.kind == "board" {
        if b.phase != "fight" {
            return FightText {
                name: format!("Grappling {}", b.name),
                sub: "Hauling alongside".into(),
                state: String::new(),
                kind: "",
            };
        }
        return FightText {
            name: format!("Boarding {}", b.name),
            sub: b
                .captain
                .as_ref()
                .map(|c| format!("Captain {c} - {}", if b.captain_down { "down" } else { "standing" }))
                .unwrap_or_default(),
            state: format!(
                "{} of {} down - {}",
                b.down,
                b.total,
                if b.captain_down { format!("they yield at {}", b.yield_at) } else { "defeat their captain".into() }
            ),
            kind: "board",
        };
    }
    if b.phase != "fight" {
        return FightText {
            name: format!("{} grapples you", b.name),
            sub: "Stand by to repel boarders".into(),
            state: String::new(),
            kind: "sinking",
        };
    }
    FightText {
        name: "Repel the boarders".into(),
        sub: format!("From {}", b.name),
        state: if b.raid { "Hold your deck".into() } else { format!("{} of {} down", b.down, b.total) },
        kind: "sinking",
    }
}

/// `navalPadPrompts`: the pad's prompt rows at an armed helm, each `(code, words)`.
pub fn naval_pad_prompts(m: &NavalModel, codes: &Keys) -> Vec<(String, String)> {
    if !m.armed {
        return Vec::new();
    }
    let mut rows = Vec::new();
    if let Some(c) = &codes.aim {
        rows.push((c.clone(), if m.aiming { "Let go: fire" } else { "Hold: lay the guns" }.to_string()));
    }
    if let Some(c) = &codes.brace {
        rows.push((c.clone(), "Hold: brace".into()));
    }
    if let Some(c) = &codes.board {
        if m.aiming {
            rows.push((c.clone(), "Hold fire".into()));
        } else if let Some(b) = &m.board {
            let words = match b.kind.as_str() {
                "hold" => format!("Open {}'s hold", b.name),
                "yard" => "The shipwright".into(),
                _ => format!("Board {}", b.name),
            };
            rows.push((c.clone(), words));
        }
    }
    rows
}

/// `navalHudText`: the readout's words for a model. `touch` names no key: a tap is the activation.
pub fn naval_hud_text(m: &NavalModel, keys: &Keys, touch: bool) -> HudText {
    let aim_key = keys.aim.clone().unwrap_or_else(|| "Attack".into());
    let board_key = if touch { "Tap".to_string() } else { keys.board.clone().unwrap_or_else(|| "Activate".into()) };
    let brace_key = keys.brace.clone().unwrap_or_else(|| "Brace".into());
    let brace_press = if touch { "hold Brace".to_string() } else { format!("{brace_key}: brace") };
    let batteries = m
        .batteries
        .iter()
        .map(|b| {
            let barrel = b.gun == "barrel";
            let loaded = b.loaded.unwrap_or(b.ready);
            BatteryText {
                side: b.side.clone(),
                word: side_word(&b.side).into(),
                count: if barrel {
                    format!("{} barrel{}", b.barrels, if b.barrels == 1 { "" } else { "s" })
                } else if b.guns == 1 {
                    format!("{} {}", b.guns, gun_words(&b.gun).trim_end_matches('s'))
                } else {
                    format!("{} {}", b.guns, gun_words(&b.gun))
                },
                fill: pct(if loaded { 1.0 } else { b.progress }),
                ready: b.ready,
                fresh: b.fresh,
                active: b.active,
                empty: barrel && b.barrels <= 0,
                load: if barrel { String::new() } else { shot_chip_word(b.shot.as_deref().unwrap_or("")).into() },
                secs: if barrel || loaded || b.left <= 0.0 { String::new() } else { format!("{}s", b.left.ceil()) },
            }
        })
        .collect();
    let aim = m.aim.as_ref().map(|a| {
        let ends = a.side == "bow" || a.side == "stern";
        AimText {
            text: if a.barrel {
                format!("{} - roll a fire barrel", side_word(&a.side))
            } else {
                format!(
                    "{} {}{} - ",
                    side_word(&a.side),
                    if ends { "chasers" } else { "broadside" },
                    a.shot.as_deref().map(|s| format!(", {}", shot_line_word(s))).unwrap_or_default()
                )
            },
            range: if a.barrel {
                String::new()
            } else {
                format!("{} m{}", js_num(a.range), if a.range >= a.max - 1.0 { " (longest)" } else { "" })
            },
            hot: a.hot && a.state.as_deref().unwrap_or("ready") == "ready",
            dim: a.state.as_deref().is_some_and(|s| s != "ready"),
            target: aim_tail(a),
        }
    });
    let card = m.target.as_ref().map(|t| {
        let (state, state_kind) = card_state(t, m.board.as_ref(), &board_key);
        let distance = format!("{} m", js_num(t.distance.unwrap_or(0.0)));
        let sub = [t.class_line.clone(), t.captain.as_ref().map(|c| format!("Captain {c}")), Some(distance)]
            .into_iter()
            .flatten()
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(" - ");
        CardText {
            name: t.name.clone(),
            hostile: t.hostile,
            friendly: t.friendly && !t.hostile,
            sub,
            hull: t.hull.map(pct),
            sail: t.sail.map(pct),
            crew: t.crew.map(pct),
            state,
            state_kind,
        }
    });
    let plate = m.ship.as_ref().map(|ship| {
        let waters = [
            Some(match &m.ether {
                Some(e) => ether_waters_words(e),
                None => format!("{} waters{}", m.crown, if m.deep_waters { ", deep" } else { "" }),
            }),
            ship.spirits.as_ref().map(|s| format!("crew {}", s.to_lowercase())),
            ship.order.clone(),
        ]
        .into_iter()
        .flatten()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" - ");
        let chips = [
            ship.wrecked.then_some("wreck"),
            ship.fire.then_some("fire"),
            ship.braced.then_some("brace"),
            if ship.repairing {
                Some("repair")
            } else if ship.mending {
                Some("mend")
            } else {
                None
            },
        ]
        .into_iter()
        .flatten()
        .collect();
        let hint = if m.aiming && m.armed && !ship.wrecked {
            format!("{} to fire - {board_key}: hold fire", if touch { "Lift" } else { "Let go" })
        } else if let Some(b) = &m.board {
            let what = match b.kind.as_str() {
                "hold" => format!("open {}'s hold", b.name),
                "yard" => b.name.clone(),
                _ => format!("board {}", b.name),
            };
            format!("{board_key}: {what}")
        } else if ship.wrecked {
            if ship.repairing {
                "Crippled, crew repairing".into()
            } else if ship.repair_ordered {
                "Crippled, repairs ordered".into()
            } else if ship.stores > 0.0 {
                "Crippled. Order repairs, or make for port".into()
            } else {
                "Crippled. Make for port and a shipwright".into()
            }
        } else if !m.armed {
            "No guns aboard".into()
        } else {
            format!("{} to aim - {brace_press}", if touch { "Hold and drag".into() } else { format!("Hold {aim_key}") })
        };
        PlateText {
            name: ship.name.clone(),
            waters,
            anchors: if m.ether.is_some() { 0 } else { m.notoriety },
            hull: pct(ship.hull),
            sail: ship.sail.map(pct),
            crew: ship.crew.map(pct),
            chips,
            batteries,
            hint,
            brace: touch && m.armed,
        }
    });
    let warn =
        m.incoming.then(|| ("Broadside".to_string(), if touch { "Brace".to_string() } else { brace_press.clone() }));
    let tally = m.tally.as_ref().map(|t| {
        let rest = [
            (t.holed > 0).then(|| format!("{} below the waterline", t.holed)),
            (t.rig > 0).then(|| format!("{} in the rigging", t.rig)),
            (t.men > 0).then(|| format!("{} crew down", t.men)),
        ]
        .into_iter()
        .flatten()
        .map(|x| format!(" - {x}"))
        .collect::<String>();
        TallyText {
            hits: format!("{} of {} struck", t.hits, plural(t.balls, "ball", "balls")),
            miss: t.hits == 0,
            rest,
        }
    });
    let fight = m.boarding.as_ref().filter(|b| !b.name.is_empty()).map(fight_card);
    HudText { plate, aim, card, warn, tally, fight }
}

// ── drawing ─────────────────────────────────────────────────────────────────────────────────────────────────────────

/// The kit's colours the readout draws in.
pub const PLATE_BG: [f64; 4] = [0.05, 0.06, 0.08, 0.82];
pub const PLATE_EDGE: [f64; 4] = [0.75, 0.54, 0.24, 1.0];
pub const BONE: [f64; 4] = [0.94, 0.91, 0.84, 1.0];
pub const BRASS: [f64; 4] = [0.95, 0.81, 0.53, 1.0];
pub const DIM: [f64; 4] = [0.70, 0.65, 0.52, 1.0];
pub const HOSTILE: [f64; 4] = [0.91, 0.38, 0.29, 1.0];
pub const FRIENDLY: [f64; 4] = [0.45, 0.85, 0.55, 1.0];
pub const HULL_INK: [f64; 4] = [0.36, 0.62, 0.45, 1.0];
pub const SAIL_INK: [f64; 4] = [0.85, 0.82, 0.70, 1.0];
pub const CREW_INK: [f64; 4] = [0.55, 0.70, 0.90, 1.0];
pub const BAR_BACK: [f64; 4] = [0.0, 0.0, 0.0, 0.6];

fn rect(out: &mut Quads, x: f64, y: f64, w: f64, h: f64, color: [f64; 4]) {
    out.push(Quad { tex: None, x, y, w, h, uv: [0.0; 4], color });
}

/// A frame of 1-px lines of `px` width round `[x, y, w, h]`.
pub fn frame(out: &mut Quads, x: f64, y: f64, w: f64, h: f64, px: f64, color: [f64; 4]) {
    rect(out, x, y, w, px, color);
    rect(out, x, y + h - px, w, px, color);
    rect(out, x, y, px, h, color);
    rect(out, x + w - px, y, px, h, color);
}

/// Words with a one-step black outline, at window px; answers the width.
pub fn outlined(out: &mut Quads, font: &Font, text: &str, x: f64, y: f64, fs: f64, color: [f64; 4]) -> f64 {
    let ink = [0.02, 0.02, 0.03, color[3]];
    draw_text(out, font, text, x + fs, y + fs, fs, ink);
    draw_text(out, font, text, x, y, fs, color)
}

/// Text width in window px at font scale `fs`.
pub fn text_w(font: &Font, text: &str, fs: f64) -> f64 {
    measure_text(&font.fnt, text) * fs
}

/// A bar `fill` of 100 wide `w`.
pub fn bar(out: &mut Quads, x: f64, y: f64, w: f64, h: f64, fill: i64, ink: [f64; 4]) {
    rect(out, x, y, w, h, BAR_BACK);
    rect(out, x, y, w * fill.clamp(0, 100) as f64 / 100.0, h, ink);
}

/// The screen and the HUD's scale the readout is laid on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HudView {
    pub w: f64,
    pub h: f64,
    pub scale: f64,
}

fn font_scale(scale: f64) -> f64 {
    (2.0 * scale).round().max(1.0)
}

/// Draws the readout: the plate at the foot's right, the card (or the fight's card) under the compass, the warning
/// over the crosshair and the aim and the tally under it. Answers the plate's rect for hit tests.
pub fn draw_naval_hud(out: &mut Quads, font: &Font, t: &HudText, v: HudView) -> Option<[f64; 4]> {
    let fs = font_scale(v.scale);
    let lh = font.fnt.fixed_height as f64 * fs + 3.0 * v.scale;
    let short = v.h / v.scale.max(0.01) <= NAVAL_SHORT_H;
    let card_top = card_top_px(v.scale, 0.0);
    // the card or the fight's card, in the column under the compass
    let card_k = card_scale(v.scale, v.h, card_top, true).filter(|_| !short);
    let cw = NAVAL_CARD_W * card_k.unwrap_or(v.scale);
    let cx = v.w / 2.0 - cw / 2.0;
    if let Some(f) = &t.fight {
        let rows = [(&f.name, BONE), (&f.sub, DIM), (&f.state, if f.kind == "board" { BRASS } else { HOSTILE })];
        let h = lh * 3.0 + 8.0;
        rect(out, cx, card_top, cw, h, PLATE_BG);
        frame(out, cx, card_top, cw, h, 1.0, PLATE_EDGE);
        for (i, (s, c)) in rows.iter().enumerate() {
            let tw = text_w(font, s, fs);
            outlined(out, font, s, v.w / 2.0 - tw / 2.0, card_top + 4.0 + i as f64 * lh, fs, *c);
        }
    } else if let Some(c) = &t.card {
        let ink = if c.hostile {
            HOSTILE
        } else if c.friendly {
            FRIENDLY
        } else {
            BONE
        };
        let bars: Vec<(i64, [f64; 4])> = [(c.hull, HULL_INK), (c.sail, SAIL_INK), (c.crew, CREW_INK)]
            .into_iter()
            .filter_map(|(p, k)| p.map(|p| (p, k)))
            .collect();
        let h = lh * 3.0 + bars.len() as f64 * 6.0 * v.scale + 10.0;
        rect(out, cx, card_top, cw, h, PLATE_BG);
        frame(out, cx, card_top, cw, h, 1.0, if c.hostile { HOSTILE } else { PLATE_EDGE });
        let mut y = card_top + 4.0;
        for (s, col) in [(&c.name, ink), (&c.sub, DIM)] {
            let s = &crate::kit::fit_scaled(font, s, cw - 12.0, fs);
            let tw = text_w(font, s, fs);
            outlined(out, font, s, v.w / 2.0 - tw / 2.0, y, fs, col);
            y += lh;
        }
        for (p, k) in bars {
            bar(out, cx + 10.0, y, cw - 20.0, 4.0 * v.scale, p, k);
            y += 6.0 * v.scale;
        }
        let tw = text_w(font, &c.state, fs);
        let sc = match c.state_kind {
            "hostile" | "sinking" => HOSTILE,
            "friendly" => FRIENDLY,
            "board" => BRASS,
            _ => DIM,
        };
        outlined(out, font, &c.state, v.w / 2.0 - tw / 2.0, y + 2.0, fs, sc);
    }
    // the warning over the crosshair, the aim and the tally under it
    if let Some((words, key)) = &t.warn {
        let s = format!("{words} - {key}");
        let tw = text_w(font, &s, fs);
        let up = if short { NAVAL_WARN_UP_SHORT } else { NAVAL_WARN_UP } * v.scale;
        rect(out, v.w / 2.0 - tw / 2.0 - 6.0, v.h / 2.0 - up - 4.0, tw + 12.0, lh + 6.0, [0.35, 0.05, 0.03, 0.85]);
        outlined(out, font, &s, v.w / 2.0 - tw / 2.0, v.h / 2.0 - up, fs, BONE);
    }
    let mut y = v.h / 2.0 + if short { NAVAL_AIM_DOWN_SHORT } else { NAVAL_AIM_DOWN } * v.scale;
    if let Some(a) = &t.aim {
        let s = format!("{}{}{}", a.text, a.range, a.target);
        let tw = text_w(font, &s, fs);
        let col = if a.hot {
            BRASS
        } else if a.dim {
            DIM
        } else {
            BONE
        };
        outlined(out, font, &s, v.w / 2.0 - tw / 2.0, y, fs, col);
        y += lh;
    }
    if let Some(tl) = &t.tally {
        let s = format!("{}{}", tl.hits, tl.rest);
        let tw = text_w(font, &s, fs);
        outlined(out, font, &s, v.w / 2.0 - tw / 2.0, y, fs, if tl.miss { DIM } else { BONE });
    }
    // the plate
    let p = t.plate.as_ref()?;
    let rows = 4.0 + if p.chips.is_empty() { 0.0 } else { 1.0 };
    let bars = 1 + p.sail.is_some() as usize + p.crew.is_some() as usize;
    let plate_h = rows * 14.0 + bars as f64 * 7.0 + 16.0;
    let (k, bottom) = plate_place(&PlateRoom {
        scale: v.scale,
        w: v.w,
        h: v.h,
        plate_h,
        bottom: if p.brace { NAVAL_PLATE_TOUCH_BOTTOM } else { NAVAL_PLATE_BOTTOM },
        ..PlateRoom::default()
    });
    let fs = font_scale(k);
    let lh = font.fnt.fixed_height as f64 * fs + 3.0 * k;
    let (pw, ph) = (NAVAL_PLATE_W * k, plate_h * k);
    let (px, py) = (v.w - 18.0 - pw, v.h - bottom - ph);
    rect(out, px, py, pw, ph, PLATE_BG);
    frame(out, px, py, pw, ph, 1.0, PLATE_EDGE);
    let x = px + 8.0 * k;
    let mut y = py + 6.0 * k;
    let anchors =
        if p.anchors > 0 { format!("  {}", "+".repeat(p.anchors.clamp(0, 5) as usize)) } else { String::new() };
    outlined(out, font, &format!("{}{anchors}", p.name), x, y, fs, BRASS);
    y += lh;
    outlined(out, font, &p.waters, x, y, fs, DIM);
    y += lh;
    for (fill, ink) in
        [Some((p.hull, HULL_INK)), p.sail.map(|s| (s, SAIL_INK)), p.crew.map(|c| (c, CREW_INK))].into_iter().flatten()
    {
        bar(out, x, y, pw - 16.0 * k, 4.0 * k, fill, ink);
        y += 7.0 * k;
    }
    y += 3.0 * k;
    if !p.chips.is_empty() {
        let words = p.chips.iter().map(|c| chip_words(c)).collect::<Vec<_>>().join(" - ");
        outlined(out, font, &words, x, y, fs, HOSTILE);
        y += lh;
    }
    // the rose as a row of chips: a battery's side, its fill and its load
    let n = p.batteries.len().max(1) as f64;
    let bw = (pw - 16.0 * k - (n - 1.0) * 4.0 * k) / n;
    for (i, b) in p.batteries.iter().enumerate() {
        let bx = x + i as f64 * (bw + 4.0 * k);
        rect(out, bx, y, bw, lh, [0.0, 0.0, 0.0, 0.5]);
        rect(
            out,
            bx,
            y,
            bw * b.fill as f64 / 100.0,
            lh,
            if b.empty { [0.3, 0.3, 0.3, 0.6] } else { [0.62, 0.45, 0.18, 0.75] },
        );
        if b.active {
            frame(out, bx, y, bw, lh, 1.0, BRASS);
        }
        let label = if b.secs.is_empty() { b.word.clone() } else { format!("{} {}", b.word, b.secs) };
        // four chips share the plate's width: the label at the small face, cut to its chip
        let cs = (fs * 0.75).round().max(1.0);
        let label = crate::kit::fit_scaled(font, &label, bw - 4.0, cs);
        let tw = text_w(font, &label, cs);
        let ty = y + (lh - font.fnt.fixed_height as f64 * cs) / 2.0;
        outlined(out, font, &label, bx + (bw - tw) / 2.0, ty, cs, if b.ready { BONE } else { DIM });
    }
    y += lh + 4.0 * k;
    outlined(out, font, &p.hint, x, y, fs, BONE);
    Some([px, py, pw, ph])
}

/// Draws the tags over the sea's ships: her name in her trade's colour, her line when laid with one, her hull, her
/// state, fading with her distance to `reach`.
pub fn draw_naval_tags(
    out: &mut Quads,
    font: &Font,
    tags: &[ShipSeen],
    laid: &[(usize, bool)],
    scale: f64,
    reach: f64,
) {
    let fs = font_scale(scale * 0.75);
    for &(i, detail) in laid {
        let t = &tags[i];
        let a = tag_alpha(t.distance.unwrap_or(0.0), reach, TAG_FADE_FROM);
        let b = naval_tag_box(t, detail, scale);
        let mut y = b.top;
        let line = |out: &mut Quads, s: &str, c: [f64; 4], y: &mut f64| {
            if s.is_empty() {
                return;
            }
            let tw = text_w(font, s, fs);
            outlined(out, font, s, t.x - tw / 2.0, *y, fs, [c[0], c[1], c[2], a]);
            *y += (TAG_TEXT_H + TAG_ROW_GAP) * scale;
        };
        let ink = if t.hostile {
            HOSTILE
        } else if t.friendly {
            FRIENDLY
        } else {
            BONE
        };
        line(out, &t.name.to_uppercase(), ink, &mut y);
        if detail {
            line(out, &tag_line(t), DIM, &mut y);
        }
        let bw = NAVAL_TAG_BAR_W * scale;
        bar(out, t.x - bw / 2.0, y, bw, TAG_BAR_H * scale, pct(t.hull.unwrap_or(1.0)), [ink[0], ink[1], ink[2], a]);
        if t.target {
            frame(out, t.x - bw / 2.0 - 2.0, y - 2.0, bw + 4.0, TAG_BAR_H * scale + 4.0, 1.0, BRASS);
        }
        y += TAG_BAR_H * scale + TAG_ROW_GAP * scale;
        line(out, &tag_state(t), DIM, &mut y);
    }
}

/// A crewman's bar over his head's screen point.
#[derive(Debug, Clone, PartialEq)]
pub struct CrewBar {
    pub x: f64,
    pub y: f64,
    pub name: Option<String>,
    pub health: f64,
    pub distance: f64,
    /// A companion's wider bar.
    pub mate: bool,
}

/// Draws the crew's green bars, fading from CREW_FADE_FROM to CREW_BAR_RANGE.
pub fn draw_crew_bars(out: &mut Quads, font: &Font, bars: &[CrewBar], scale: f64) {
    let fs = font_scale(scale * 0.75);
    for b in bars.iter().filter(|b| b.distance <= CREW_BAR_RANGE) {
        let a = tag_alpha(b.distance, CREW_BAR_RANGE, CREW_FADE_FROM);
        let w = if b.mate { MATE_BAR_W } else { CREW_BAR_W } * scale;
        bar(out, b.x - w / 2.0, b.y, w, 4.0 * scale, pct(b.health), [CREW_GREEN[0], CREW_GREEN[1], CREW_GREEN[2], a]);
        if let Some(n) = &b.name {
            let tw = text_w(font, n, fs);
            outlined(
                out,
                font,
                n,
                b.x - tw / 2.0,
                b.y - 2.0 * scale - font.fnt.fixed_height as f64 * fs,
                fs,
                [BONE[0], BONE[1], BONE[2], a],
            );
        }
    }
}

/// Draws the crew's lines as [`layout_crew_lines`] laid them: a dark bubble each, its words wrapped to CREW_SAY_W.
pub fn draw_crew_lines(out: &mut Quads, font: &Font, lines: &[SayLaid], scale: f64) {
    let fs = font_scale(scale * 0.75);
    for l in lines.iter().rev() {
        let a = tag_alpha(l.distance, CREW_SAY_RANGE, CREW_SAY_FADE_FROM);
        let rows = dfo_ui::text::wrap_text(&font.fnt, &l.text, CREW_SAY_W * scale / fs);
        let lh = font.fnt.fixed_height as f64 * fs + 2.0 * scale;
        let w = rows.iter().map(|r| text_w(font, r, fs)).fold(0.0, f64::max) + CREW_SAY_PAD_W * scale;
        let h = rows.len() as f64 * lh + CREW_SAY_PAD_H * scale;
        let foot = l.y - CREW_SAY_LIFT * scale - l.lift;
        rect(out, l.x - w / 2.0, foot - h, w, h, [0.03, 0.04, 0.05, 0.62 * a]);
        let ink = match l.kind {
            SayKind::Sing => BRASS,
            SayKind::Shout => [1.0, 0.78, 0.72, 1.0],
            SayKind::Talk => BONE,
        };
        for (i, r) in rows.iter().enumerate() {
            let tw = text_w(font, r, fs);
            outlined(
                out,
                font,
                r,
                l.x - tw / 2.0,
                foot - h + 2.0 * scale + i as f64 * lh,
                fs,
                [ink[0], ink[1], ink[2], a],
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chorus_is_laid_once_and_two_talks_stack() {
        let p = |text: &str, who: &str, kind, d: f64, x: f64| SayPoint {
            x,
            y: 300.0,
            text: text.into(),
            name: Some(who.into()),
            who: Some(who.into()),
            kind,
            distance: d,
        };
        let pts = vec![
            p("Heave", "a", SayKind::Sing, 3.0, 100.0),
            p("Heave", "b", SayKind::Sing, 4.0, 110.0),
            p("Aye", "c", SayKind::Talk, 5.0, 104.0),
        ];
        let laid = layout_crew_lines(&pts, 1.0, None, 0.0, f64::NEG_INFINITY);
        assert_eq!(laid.len(), 2);
        assert_eq!(laid[0].text, "Heave");
        assert_eq!(laid[1].text, "c: Aye");
        assert!(laid[1].lift > 0.0);
    }

    #[test]
    fn hud_words_name_the_keys() {
        let m = NavalModel {
            armed: true,
            ship: Some(OwnShip { name: "Wren".into(), hull: 0.5, ..OwnShip::default() }),
            crown: "Wayrest".into(),
            ..NavalModel::default()
        };
        let t = naval_hud_text(&m, &Keys::default(), false);
        let p = t.plate.unwrap();
        assert_eq!(p.hint, "Hold Attack to aim - Brace: brace");
        assert_eq!(p.waters, "Wayrest waters");
        assert_eq!(p.hull, 50);
    }
}
