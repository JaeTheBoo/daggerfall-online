//! The saddle panel (`src/ui/enhanced/enhancedSaddle.js`, its sheet `SADDLE_CSS`): riding a horse or driving a wagon -
//! whose saddle, the gait and the pace, what the horse needs now, the meters (breath, hunger, bond, the wagon's state,
//! the load) and the presses (feed, an apple, a repair kit, the cargo, the stable, the view, dismount). Low at the
//! right, over the vitals and the hotbar; and only what is wanted stands - the whole block, a one-line note of what
//! needs the rider, the hello that names the panel's key, or a finger's chip (`saddleShown`).
//!
//! Departures, each named:
//! - The hello's fade is the app's clock: `since` (ms in the saddle) picks the hello and `hello_alpha` its fade.
//! - The words a JS line runs through `t()` are the English fallbacks.

use crate::kit::{Look, Rect, Role};
use crate::sheet::{Align, Face, Sheet, View};
use crate::tones::c;

use super::paint::{fit, frame, ink, width};

/// The registry actions whose keys the buttons name.
pub const ACTION_MOUNT: &str = "HorseMount";
pub const ACTION_VIEW: &str = "TogglePerspective";
pub const ACTION_RUN: &str = "Run";
pub const SADDLE_PANEL_ACTION: &str = "SaddlePanel";
/// Below this pace (m/s) a horse or a wagon stands.
pub const STANDING_MPS: f64 = 0.3;
/// A breath under this share reads short.
pub const SADDLE_BREATH_LOW: f64 = 0.25;
/// How long the line naming the horse stands after mounting (ms).
pub const SADDLE_HELLO_MS: f64 = 6000.0;
pub const SADDLE_PANEL_MODES: [&str; 3] = ["auto", "always", "off"];

/// The horse's read (`src/systems/upkeep/upkeepRuntime.js`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Horse {
    pub breath: Option<f64>,
    pub winded: bool,
    /// "fed" | "hungry" | "starving".
    pub hunger_key: String,
    pub hunger: String,
    pub fed_hours: f64,
    pub team: u32,
    pub bond: f64,
    pub tier_at: f64,
    pub tier: String,
    /// The next bond word and where it stands.
    pub next: Option<(f64, String)>,
    /// Hunger costs (None: as the system stood, which costs).
    pub hunger_costs: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Wagon {
    pub name: String,
    pub state: String,
    /// "sound" | "worn" | "rickety" | "failing".
    pub state_key: String,
    pub share: f64,
    pub kit_works: bool,
    pub wear_slows: Option<bool>,
}

/// The saddle's read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Saddle {
    /// "Horse" | "Cart".
    pub mode: String,
    pub name: String,
    pub wagon_name: String,
    pub speed: Option<f64>,
    pub galloping: bool,
    pub walks: bool,
    pub near: bool,
    pub oats: u32,
    pub apples: u32,
    pub kits: u32,
    pub wagon_near: bool,
    /// The cargo's reach (None: no cargo button).
    pub cargo: Option<bool>,
    pub view: bool,
    pub hcc: bool,
    pub horse: Option<Horse>,
    pub wagon: Option<Wagon>,
    /// kg and its limit.
    pub load: Option<(f64, f64)>,
}

fn is_cart(s: &Saddle) -> bool {
    s.mode == "Cart"
}

/// src/scenes/saddleHost.js SADDLE_SPEED_TAU: the pace's smoothing, seconds (a frame's metres jitter with its length).
pub const SADDLE_SPEED_TAU: f64 = 0.35;
/// src/scenes/saddleHost.js SADDLE_MODES: the modes the panel stands in.
pub const SADDLE_MODES: [&str; 2] = ["Horse", "Cart"];

/// src/scenes/saddleHost.js `motion`: the panel's pace after a frame that rolled `metres` over `dt` seconds (the upkeep's own
/// odometer). A pause or a frame with no number holds the pace.
pub fn saddle_pace(speed: f64, dt: f64, metres: f64) -> f64 {
    if dt.is_nan() || dt <= 0.0 || !metres.is_finite() {
        return speed;
    }
    speed + (metres / dt - speed) * (dt / SADDLE_SPEED_TAU).min(1.0)
}

/// The gait's word.
pub fn saddle_gait(mode: &str, speed: Option<f64>, galloping: bool, walks: bool) -> &'static str {
    match speed {
        Some(v) if v.is_finite() && v >= STANDING_MPS => {}
        _ => return "Standing",
    }
    if mode == "Horse" && galloping {
        return "Galloping";
    }
    if mode == "Cart" {
        return "Rolling";
    }
    if walks {
        "Walking"
    } else {
        "Trotting"
    }
}

/// The pace in km/h, whole.
pub fn saddle_speed_text(speed: Option<f64>) -> String {
    match speed.filter(|s| s.is_finite()) {
        Some(s) => format!("{} km/h", dfo_js::round(s.max(0.0) * 3.6) as i64),
        None => String::new(),
    }
}

/// The bar's title.
pub fn saddle_title(s: &Saddle) -> String {
    if is_cart(s) {
        return format!("Driving the {}", if s.wagon_name.is_empty() { "wagon" } else { &s.wagon_name });
    }
    if s.name.is_empty() {
        "Riding".into()
    } else {
        format!("Riding {}", s.name)
    }
}

/// Hours as a rider reads them.
pub fn fed_text(hours: f64) -> String {
    if hours >= 2.0 {
        format!("{}h", hours.floor() as i64)
    } else {
        format!("{}m", (dfo_js::round(hours * 60.0) as i64).max(1))
    }
}

fn pct(share: f64) -> String {
    format!("{}%", dfo_js::round(share.clamp(0.0, 1.0) * 100.0) as i64)
}

/// A meter's tone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Ok,
    Warn,
    Low,
    Bond,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Meter {
    pub key: &'static str,
    pub label: String,
    pub text: String,
    pub tone: Tone,
    /// A bar's fill; none, a chip.
    pub share: Option<f64>,
    pub title: Option<String>,
}

fn hunger_tone(h: &Horse) -> Tone {
    let tone = match h.hunger_key.as_str() {
        "hungry" => Tone::Warn,
        "starving" => Tone::Low,
        _ => Tone::Ok,
    };
    if h.hunger_costs == Some(false) && tone == Tone::Low {
        Tone::Warn
    } else {
        tone
    }
}

fn wagon_tone(w: &Wagon) -> Tone {
    let tone = match w.state_key.as_str() {
        "rickety" => Tone::Warn,
        "failing" => Tone::Low,
        _ => Tone::Ok,
    };
    if w.wear_slows == Some(false) && tone == Tone::Low {
        Tone::Warn
    } else {
        tone
    }
}

fn failing_slows(w: Option<&Wagon>) -> bool {
    w.is_some_and(|w| w.state_key == "failing" && w.wear_slows != Some(false))
}

/// The meters, in order.
pub fn saddle_meters(s: &Saddle) -> Vec<Meter> {
    let mut out = Vec::new();
    if let Some(h) = &s.horse {
        if let Some(b) = h.breath {
            let low = h.winded || b < SADDLE_BREATH_LOW || h.hunger_key == "starving";
            out.push(Meter {
                key: "breath",
                label: "Breath".into(),
                share: Some(b),
                text: if h.winded { "Winded".into() } else { pct(b) },
                tone: if low { Tone::Low } else { Tone::Ok },
                title: None,
            });
        }
        out.push(Meter {
            key: "hunger",
            label: if h.team > 1 { "Team" } else { "Hunger" }.into(),
            text: if h.hunger_key == "fed" && h.fed_hours > 0.0 {
                format!("Fed {}", fed_text(h.fed_hours))
            } else {
                h.hunger.clone()
            },
            tone: hunger_tone(h),
            share: None,
            title: None,
        });
        let share = match &h.next {
            Some((at, _)) => {
                let span = at - h.tier_at;
                if span > 0.0 {
                    (h.bond - h.tier_at) / span
                } else {
                    0.0
                }
            }
            None => 1.0,
        };
        out.push(Meter {
            key: "bond",
            label: "Bond".into(),
            share: Some(share.clamp(0.0, 1.0)),
            text: h.tier.clone(),
            tone: Tone::Bond,
            title: Some(match &h.next {
                Some((at, name)) => format!("{} of {} to {name}", h.bond.floor() as i64, num(*at)),
                None => format!("{}: the bond is complete", h.tier),
            }),
        });
    }
    if let Some(w) = &s.wagon {
        out.push(Meter {
            key: "wagon",
            label: w.name.clone(),
            share: Some(w.share),
            text: format!("{} {}", w.state, pct(w.share)),
            tone: wagon_tone(w),
            title: None,
        });
    }
    if let Some((kg, limit)) = s.load.filter(|(_, l)| *l > 0.0) {
        let share = kg / limit;
        out.push(Meter {
            key: "load",
            label: "Load".into(),
            share: Some(share.min(1.0)),
            text: format!("{}/{} kg", dfo_js::round(kg) as i64, dfo_js::round(limit) as i64),
            tone: if share > 1.0 {
                Tone::Low
            } else if share > 0.85 {
                Tone::Warn
            } else {
                Tone::Ok
            },
            title: None,
        });
    }
    out
}

fn num(x: f64) -> String {
    if x.fract() == 0.0 {
        format!("{}", x as i64)
    } else {
        format!("{x}")
    }
}

/// A press the bar shows.
#[derive(Debug, Clone, PartialEq)]
pub struct Button {
    pub act: &'static str,
    pub label: String,
    pub action: Option<&'static str>,
    pub disabled: bool,
    pub why: String,
}

fn button(act: &'static str, label: impl Into<String>) -> Button {
    Button { act, label: label.into(), action: None, disabled: false, why: String::new() }
}

/// The buttons, in order: dark where its absence would hide what it needs, missing where it can never act.
pub fn saddle_buttons(s: &Saddle) -> Vec<Button> {
    let mut out = Vec::new();
    if s.horse.is_some() {
        let full = false;
        let why = if !s.near {
            "Your horse is not here"
        } else if full {
            "Full. It will not eat yet"
        } else {
            ""
        };
        out.push(Button {
            disabled: s.oats == 0 || !why.is_empty(),
            why: if !why.is_empty() {
                why.into()
            } else if s.oats > 0 {
                String::new()
            } else {
                "No oats. Stables sell them".into()
            },
            ..button("feed", format!("Feed oats ({})", s.oats))
        });
        if s.apples > 0 {
            out.push(Button {
                disabled: !why.is_empty(),
                why: why.into(),
                ..button("treat", format!("Apple ({})", s.apples))
            });
        }
    }
    if let Some(w) = &s.wagon {
        if w.kit_works {
            let why = if s.kits == 0 {
                "No repair kit. Wagon Yards sell them"
            } else if !s.wagon_near {
                "The wagon is out of reach"
            } else {
                ""
            };
            out.push(Button {
                disabled: !why.is_empty(),
                why: why.into(),
                ..button("kit", format!("Repair kit ({})", s.kits))
            });
        }
    }
    if let Some(reach) = s.cargo {
        out.push(Button {
            disabled: !reach,
            why: if reach { String::new() } else { "The wagon is out of reach".into() },
            ..button("cargo", "Cargo")
        });
    }
    out.push(button("stable", "Stable"));
    if s.view {
        out.push(Button { action: Some(ACTION_VIEW), ..button("view", "View") });
    }
    out.push(Button {
        action: s.hcc.then_some(ACTION_MOUNT),
        ..button("dismount", if is_cart(s) { "Climb down" } else { "Dismount" })
    });
    out
}

/// What the line under the title knows of the keys.
#[derive(Default)]
pub struct Keys<'a> {
    pub touch: bool,
    pub mouse_free: bool,
    pub free_key: Option<&'a str>,
    pub key_of: Option<&'a dyn Fn(&str) -> String>,
}

/// The line under the title.
pub fn saddle_hint(s: &Saddle, k: &Keys) -> String {
    let h = s.horse.as_ref();
    if h.is_some_and(|h| h.winded) {
        return "Winded. Ease off and let it breathe".into();
    }
    if h.is_some_and(|h| h.hunger_key == "starving") {
        return if s.mode == "Horse" {
            "Starving. It will not gallop until it eats"
        } else {
            "Starving. Feed your horse"
        }
        .into();
    }
    if failing_slows(s.wagon.as_ref()) {
        return format!(
            "The {} is failing. Mend it to restore its pace",
            s.wagon.as_ref().unwrap().name.to_lowercase()
        );
    }
    if k.touch {
        return String::new();
    }
    let mut parts = Vec::new();
    let run = k.key_of.map(|f| f(ACTION_RUN)).unwrap_or_default();
    if s.mode == "Horse" && h.is_some() && !run.is_empty() {
        parts.push(format!("Gallop: hold {run}"));
    }
    if !k.mouse_free {
        parts.push(format!("Free the mouse ({}) to use these", k.free_key.filter(|f| !f.is_empty()).unwrap_or("Y")));
    }
    parts.join(" \u{b7} ")
}

/// What of the saddle needs the rider now: "breath", "hunger", "wagon", "load" - the first that does.
pub fn saddle_alert(s: &Saddle) -> Option<&'static str> {
    let h = s.horse.as_ref();
    if h.is_some_and(|h| h.winded || h.breath.is_some_and(|b| b < SADDLE_BREATH_LOW)) {
        return Some("breath");
    }
    if h.is_some_and(|h| h.hunger_key == "hungry" || h.hunger_key == "starving") {
        return Some("hunger");
    }
    if s.wagon
        .as_ref()
        .is_some_and(|w| (w.state_key == "rickety" || w.state_key == "failing") && w.wear_slows != Some(false))
    {
        return Some("wagon");
    }
    if s.load.is_some_and(|(kg, limit)| limit > 0.0 && kg > limit) {
        return Some("load");
    }
    None
}

/// The one line a note says.
pub fn saddle_note(s: &Saddle) -> String {
    let wagon = || s.wagon.as_ref().map(|w| w.name.to_lowercase()).unwrap_or_default();
    match saddle_alert(s) {
        Some("breath") if s.horse.as_ref().is_some_and(|h| h.winded) => "Winded. Ease off and let it breathe".into(),
        Some("breath") => "Short of breath. Ease off".into(),
        Some("hunger") if s.horse.as_ref().is_some_and(|h| h.hunger_key == "starving") => {
            if s.mode == "Horse" { "Starving. It will not gallop until it eats" } else { "Starving. Feed your horse" }
                .into()
        }
        Some("hunger") => "Hungry. Feed it oats".into(),
        Some("wagon") if s.wagon.as_ref().is_some_and(|w| w.state_key == "failing") => {
            format!("The {} is failing. Mend it to restore its pace", wagon())
        }
        Some("wagon") => format!("The {} is rickety. A repair kit or a Wagon Yard will mend it", wagon()),
        Some("load") => "Overloaded. Your team pulls it more slowly".into(),
        _ => String::new(),
    }
}

/// What of the panel stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Show {
    Full,
    Note,
    Hello,
    Chip,
    None,
}

/// `saddleShown`: the key's word decides (up, the block); away, only what needs the rider, or nothing (Off).
pub fn saddle_shown(s: Option<&Saddle>, open: Option<bool>, touch: bool, since: Option<f64>, mode: &str) -> Show {
    let Some(s) = s else { return Show::None };
    if open.unwrap_or(mode == "always") {
        return Show::Full;
    }
    if mode == "off" {
        return if touch { Show::Chip } else { Show::None };
    }
    if saddle_alert(s).is_some() {
        return Show::Note;
    }
    if touch {
        return Show::Chip;
    }
    if since.unwrap_or(f64::INFINITY) < SADDLE_HELLO_MS {
        Show::Hello
    } else {
        Show::None
    }
}

/// The hello's line: the key that puts the panel up.
pub fn saddle_hello(key: &str) -> String {
    if key.is_empty() {
        "Saddle panel: give it a key in Controls".into()
    } else {
        format!("{key}: saddle panel")
    }
}

/// The hello's fade: whole to 80% of its time, gone at its end, in twelve steps.
pub fn hello_alpha(since_ms: f64) -> f64 {
    let t = (since_ms / SADDLE_HELLO_MS).clamp(0.0, 1.0);
    let stepped = (t * 12.0).floor() / 12.0;
    if stepped <= 0.8 {
        1.0
    } else {
        ((1.0 - stepped) / 0.2).max(0.0)
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct SaddleData {
    pub saddle: Option<Saddle>,
    /// "auto" | "always" | "off".
    pub mode: String,
    /// The key's last word under this mode (None: the mode's own).
    pub open: Option<bool>,
    pub touch: bool,
    pub since: Option<f64>,
    pub mouse_free: bool,
    pub free_key: String,
    pub keys: Vec<(String, String)>,
    /// The bar's foot over the vitals and the hotbar (placeBar's measure); a finger's top under the compass.
    pub bottom: f64,
    pub top: f64,
}

impl SaddleData {
    pub fn key_of(&self, a: &str) -> String {
        self.keys.iter().find(|(k, _)| k == a).map(|(_, v)| v.clone()).unwrap_or_default()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaddleRequest {
    Feed,
    Treat,
    Kit,
    Cargo,
    Stable,
    View,
    Dismount,
    /// The panel's key, or a finger's tap on the plate's title.
    Toggle,
}

fn request(act: &str) -> SaddleRequest {
    match act {
        "feed" => SaddleRequest::Feed,
        "treat" => SaddleRequest::Treat,
        "kit" => SaddleRequest::Kit,
        "cargo" => SaddleRequest::Cargo,
        "stable" => SaddleRequest::Stable,
        "view" => SaddleRequest::View,
        _ => SaddleRequest::Dismount,
    }
}

/// The panel's key toggles it.
pub fn key(saddle_panel: bool, riding: bool) -> Option<SaddleRequest> {
    (saddle_panel && riding).then_some(SaddleRequest::Toggle)
}

fn tone_colours(t: Tone) -> (&'static str, &'static str) {
    match t {
        Tone::Ok => ("#7fae5a", "#e6dec6"),
        Tone::Warn => ("#d9a441", "#e8b04a"),
        Tone::Low => ("#c4523e", "#e2735e"),
        Tone::Bond => ("#c08a3e", "#f3cf86"),
    }
}

pub fn sheet(v: &View, d: &SaddleData) -> Sheet<SaddleRequest> {
    let mut sh = Sheet::new();
    let Some(s) = &d.saddle else { return sh };
    let mode = if SADDLE_PANEL_MODES.contains(&d.mode.as_str()) { d.mode.as_str() } else { "auto" };
    let show = saddle_shown(Some(s), d.open, d.touch, d.since, mode);
    if show == Show::None {
        return sh;
    }
    let full = show == Show::Full;
    let narrow = v.w <= 560.0;
    let key_of = |a: &str| d.key_of(a);
    let keys = Keys { touch: d.touch, mouse_free: d.mouse_free, free_key: Some(&d.free_key), key_of: Some(&key_of) };
    let title = saddle_title(s);
    let gait = [saddle_gait(&s.mode, s.speed, s.galloping, s.walks).to_string(), saddle_speed_text(s.speed)]
        .into_iter()
        .filter(|t| !t.is_empty())
        .collect::<Vec<_>>()
        .join(" \u{b7} ");
    let said = match show {
        Show::Note => saddle_note(s),
        Show::Hello => saddle_hello(&d.key_of(SADDLE_PANEL_ACTION)),
        _ => String::new(),
    };
    let hint = if said.is_empty() { saddle_hint(s, &keys) } else { said };
    let hint_warn = show == Show::Note
        || s.horse.as_ref().is_some_and(|h| h.winded || h.hunger_key == "starving")
        || failing_slows(s.wagon.as_ref());
    let meters: Vec<Meter> = match show {
        Show::Full => saddle_meters(s),
        Show::Note => saddle_meters(s).into_iter().filter(|m| matches!(m.tone, Tone::Warn | Tone::Low)).collect(),
        _ => Vec::new(),
    };
    let list = if full { saddle_buttons(s) } else { Vec::new() };
    let (pad_x, pad_y, gap) = if full { (12.0, 10.0, 8.0) } else { (12.0, 6.0, 4.0) };
    let w = if full {
        (if narrow { 260.0 } else { 300.0f64 }).min(v.w - 32.0)
    } else {
        let tw = width(v, Face::Body, &title).max(if show == Show::Chip { 0.0 } else { width(v, Face::Small, &hint) });
        (tw + 2.0 * pad_x + 4.0).min(300.0).min(v.w - 32.0)
    };
    let inner_w = w - 2.0 * pad_x - 4.0;
    let lh = v.measure.line_h(Face::Body);
    let small_h = v.measure.line_h(Face::Small);
    let hint_lines =
        if hint.is_empty() || show == Show::Chip { Vec::new() } else { v.measure.wrap(Face::Small, &hint, inner_w) };
    let title_h = lh.max(if d.touch { 32.0 } else { 0.0 }) + hint_lines.len() as f64 * small_h;
    let meter_h = 16.0f64.max(small_h);
    let meters_h =
        if meters.is_empty() { 0.0 } else { meters.len() as f64 * meter_h + (meters.len() - 1) as f64 * 5.0 };
    let bh = if d.touch { 44.0 } else { 34.0 };
    let brows = list.len().div_ceil(2);
    let btn_h = if brows == 0 { 0.0 } else { brows as f64 * bh + (brows - 1) as f64 * 6.0 };
    let parts = [title_h, meters_h, btn_h].into_iter().filter(|h| *h > 0.0).count();
    let h = 2.0 * pad_y + 4.0 + title_h + meters_h + btn_h + gap * parts.saturating_sub(1) as f64;
    let right = v.w - if d.touch { 8.0 } else { 16.0 };
    let bar = if d.touch {
        Rect::new(right - w, d.top.max(8.0), w, h)
    } else {
        let foot = if d.bottom > 0.0 { d.bottom } else { v.h - 16.0 };
        Rect::new(right - w, foot - h, w, h)
    };
    sh_box(&mut sh, bar);
    let x = bar.x + 2.0 + pad_x;
    let mut y = bar.y + 2.0 + pad_y;
    // the title row: whose saddle at the left, the gait at the right (the block only)
    sh.text(x, y, fit(v, Face::Body, &title, inner_w), Face::Body, ink(v, "#efe8d6"), Align::Left);
    if full && !gait.is_empty() && width(v, Face::Body, &title) + 12.0 + width(v, Face::Small, &gait) <= inner_w {
        sh.text(x + inner_w, y + (lh - sh_h(v)) / 2.0, gait, Face::Small, ink(v, "#d9c48a"), Align::Right);
    }
    if d.touch {
        sh.hit(Rect::new(bar.x, bar.y, bar.w, pad_y + title_h.max(32.0)), SaddleRequest::Toggle);
    }
    y += lh.max(if d.touch { 32.0 } else { 0.0 });
    for l in hint_lines {
        sh.text(x, y, l, Face::Small, ink(v, if hint_warn { "#e8b04a" } else { "#bdb4a0" }), Align::Left);
        y += sh_h(v);
    }
    if !meters.is_empty() {
        y += gap;
        let label_w = meters.iter().map(|m| width(v, Face::Small, &m.label)).fold(0.0, f64::max);
        let text_w = meters.iter().map(|m| width(v, Face::Small, &m.text)).fold(0.0, f64::max);
        for m in &meters {
            let (fill, word) = tone_colours(m.tone);
            let ty = y + (meter_h - sh_h(v)) / 2.0;
            sh.text(x, ty, m.label.clone(), Face::Small, ink(v, "#bdb4a0"), Align::Left);
            match m.share {
                Some(share) => {
                    let tx = x + label_w + 10.0;
                    let track =
                        Rect::new(tx, y + (meter_h - 8.0) / 2.0, (inner_w - label_w - text_w - 20.0).max(20.0), 8.0);
                    sh.fill(track, c("rgba(5,6,8,0.75)"));
                    sh.fill(Rect::new(track.x, track.y, (track.w * share.clamp(0.0, 1.0)).round(), track.h), c(fill));
                    frame(&mut sh, track, 1.0, c("#5a5446"));
                    sh.text(x + inner_w, ty, m.text.clone(), Face::Small, ink(v, word), Align::Right);
                }
                None => sh.text(x + label_w + 10.0, ty, m.text.clone(), Face::Small, ink(v, word), Align::Left),
            }
            y += meter_h + 5.0;
        }
        y -= 5.0;
    }
    if !list.is_empty() {
        y += gap;
        let cols = Rect::new(x, y, inner_w, bh).columns(2, 6.0);
        for (i, b) in list.iter().enumerate() {
            let row = (i / 2) as f64;
            let last_odd = i == list.len() - 1 && list.len() % 2 == 1;
            let r = if last_odd {
                Rect::new(x, y + row * (bh + 6.0), inner_w, bh)
            } else {
                cols[i % 2].shift(0.0, row * (bh + 6.0))
            };
            let key = if d.touch { String::new() } else { b.action.map(|a| d.key_of(a)).unwrap_or_default() };
            // the kit button draws Body; the CSS is 14px, nearer the Small face, its key a dim 12px beside it
            sh.button(v, r, "", Role::Button, Look::disabled(b.disabled), request(b.act));
            let look = if b.disabled { Look::disabled(true) } else { v.look_at(r) };
            let key_w = if key.is_empty() { 0.0 } else { 6.0 + width(v, Face::Small, &key) };
            let label = fit(v, Face::Small, &b.label, r.w - 16.0 - key_w);
            let lw = width(v, Face::Small, &label) + key_w;
            let lx = (r.x + (r.w - lw) / 2.0).floor();
            let ty = (r.y + (r.h - sh_h(v)) / 2.0 + 1.0).floor();
            let lw0 = width(v, Face::Small, &label);
            sh.text(lx, ty, label, Face::Small, v.kit().ink(Role::Button, look), Align::Left);
            if !key.is_empty() {
                sh.text(lx + lw0 + 6.0, ty, key, Face::Small, ink(v, "#bdb4a0"), Align::Left);
            }
        }
    }
    sh
}

fn sh_h(v: &View) -> f64 {
    v.measure.line_h(Face::Small)
}

fn sh_box(s: &mut Sheet<SaddleRequest>, r: Rect) {
    s.boxed(r, Role::Window, Look::REST);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::play::paint::testing::{assert_inside, view};
    use crate::skin::Skin;

    #[test]
    fn pace_eases_toward_the_frame_and_holds_on_a_pause() {
        assert_eq!(saddle_pace(0.0, 0.35, 3.5), 10.0);
        assert!((saddle_pace(0.0, 0.035, 0.35) - 1.0).abs() < 1e-12);
        assert_eq!(saddle_pace(4.0, 0.0, 9.0), 4.0);
        assert_eq!(saddle_pace(4.0, 0.1, f64::NAN), 4.0);
    }

    pub fn sample() -> Saddle {
        Saddle {
            mode: "Horse".into(),
            name: "Shadowmere".into(),
            speed: Some(5.0),
            near: true,
            oats: 3,
            view: true,
            hcc: true,
            horse: Some(Horse {
                breath: Some(0.8),
                hunger_key: "fed".into(),
                hunger: "Fed".into(),
                fed_hours: 5.5,
                team: 1,
                bond: 30.0,
                tier_at: 20.0,
                tier: "Friendly".into(),
                next: Some((60.0, "Loyal".into())),
                ..Horse::default()
            }),
            ..Saddle::default()
        }
    }

    #[test]
    fn panel_stays_inside_and_presses_land() {
        for skin in [Skin::Enhanced, Skin::EnhancedPlus] {
            for (w, h) in [(960.0, 600.0), (640.0, 480.0)] {
                for touch in [false, true] {
                    let v = view(w, h, skin);
                    let d = SaddleData {
                        saddle: Some(sample()),
                        mode: "always".into(),
                        touch,
                        bottom: h - 120.0,
                        top: 60.0,
                        ..SaddleData::default()
                    };
                    let s = sheet(&v, &d);
                    assert_inside(&v, &s);
                    for want in [SaddleRequest::Feed, SaddleRequest::Stable, SaddleRequest::Dismount] {
                        let (r, _) = s.hits().into_iter().find(|(_, q)| *q == want).unwrap();
                        assert_eq!(s.hit_at(r.x + r.w / 2.0, r.y + r.h / 2.0), Some(want));
                    }
                }
            }
        }
    }

    #[test]
    fn no_oats_no_feed_and_calm_shows_nothing() {
        let v = view(960.0, 600.0, Skin::EnhancedPlus);
        let mut s = sample();
        s.oats = 0;
        let d = SaddleData { saddle: Some(s.clone()), mode: "always".into(), ..SaddleData::default() };
        assert!(!sheet(&v, &d).hits().iter().any(|(_, q)| *q == SaddleRequest::Feed));
        let calm =
            SaddleData { saddle: Some(sample()), mode: "auto".into(), since: Some(9000.0), ..SaddleData::default() };
        assert!(sheet(&v, &calm).items.is_empty());
        assert_eq!(saddle_shown(Some(&sample()), None, false, Some(100.0), "auto"), Show::Hello);
        assert_eq!(hello_alpha(1000.0), 1.0);
        assert_eq!(hello_alpha(6000.0), 0.0);
    }
}
