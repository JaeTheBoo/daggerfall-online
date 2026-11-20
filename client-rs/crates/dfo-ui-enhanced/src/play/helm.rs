//! The helm panel (`src/ui/enhanced/enhancedHelm.js`, its sheet `HELM_CSS`): at a Come Sail Away helm, under the
//! compass - her name and her way in knots, the line that says the helm's whole hand (or how she comes out of irons,
//! or that she is too heavy), and the buttons for her sails, square sails, trim, lanterns, the time dial, her orders,
//! her hold, her guns' load, her position and leaving the helm; aboard another's boat, whose; a passenger's card. And
//! the pad's d-pad at the helm (`helmPadGesture`) and the prompt bar's rows (`helmPadPrompts`).
//!
//! Departures, each named:
//! - The trim buttons' arrows are drawn as "<" and ">" (the FNT faces have no triangles), and "x" for the time dial's
//!   "×".
//! - A hold button's press and release are the app's pointer: the sheet's hit is the press (`Hold`), the release the
//!   app sends when the pointer lets go.

use crate::kit::{Look, Rect, Role};
use crate::sheet::{Align, Face, Sheet, View};

use super::paint::{fit, ink, width};

/// The registry actions the panel presses.
pub mod action {
    pub const SAIL: &str = "BoatToggleSail";
    pub const LIGHT: &str = "BoatToggleLight";
    pub const DISEMBARK: &str = "BoatDisembark";
    pub const TRIM_LEFT: &str = "BoatTrimLeft";
    pub const TRIM_RIGHT: &str = "BoatTrimRight";
    pub const TRIM_MODIFIER: &str = "BoatTrimModifier";
    pub const SLOWER: &str = "BoatTimeScaleDown";
    pub const FASTER: &str = "BoatTimeScaleUp";
    pub const NORMAL: &str = "BoatTimeScaleReset";
    pub const MORE: &str = "BoatSailUp";
    pub const LESS: &str = "BoatSailDown";
}
use action as A;

/// The pad's d-pad codes, by direction (`HELM_DPAD`).
pub fn pad_code(dir: Dir) -> &'static str {
    match dir {
        Dir::Up => "JoystickAxis7Button0",
        Dir::Down => "JoystickAxis7Button1",
        Dir::Left => "JoystickAxis6Button1",
        Dir::Right => "JoystickAxis6Button0",
    }
}

pub const HULL_NAMES: [&str; 5] = ["Rowboat", "Large Boat", "Small Ship", "Large Galley", "Carrack"];
/// Knots in a metre a second.
pub const KNOTS_PER_MPS: f64 = 3600.0 / 1852.0;
pub const HELM_HEAVY: &str = "Too heavy. Lighten your pack, your wagon or the hold";

/// `helmPanelState()`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Helm {
    pub hull: Option<usize>,
    pub has_sails: bool,
    pub sails_up: bool,
    pub square_toggle: bool,
    pub square_up: bool,
    pub has_square: bool,
    pub square_only: bool,
    pub manual_trim: bool,
    pub light: bool,
    /// The time dial turns (false online).
    pub time_dial: bool,
    pub time_scale: f64,
    pub time_scale_index: f64,
    pub time_scale_max: f64,
    pub orders: bool,
    pub cargo: bool,
    pub shot: Option<String>,
    pub in_irons: bool,
    /// Her way, m/s.
    pub way: Option<f64>,
    pub heavy: bool,
}

/// A passenger's card: the ship, the port, the dial where it turns, her load.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Passage {
    pub ship: Option<String>,
    pub port: String,
    pub dial: Option<Helm>,
    pub heavy: bool,
}

/// Aboard a boat not at her helm.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Aboard {
    pub hull: Option<usize>,
    pub owner: Option<String>,
    pub passage: Option<Passage>,
}

/// What a button does: a tap presses the action once (the modifier held with it), a hold holds it while down, a hook
/// asks the host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    Tap,
    Hold,
    Hook,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Button {
    pub act: &'static str,
    pub label: String,
    pub kind: Kind,
    pub action: Option<&'static str>,
    pub with_held: Option<&'static str>,
    pub disabled: bool,
}

fn tap(act: &'static str, label: impl Into<String>, action: &'static str) -> Button {
    Button { act, label: label.into(), kind: Kind::Tap, action: Some(action), with_held: None, disabled: false }
}
fn hold(act: &'static str, label: &str, action: &'static str, with_held: Option<&'static str>) -> Button {
    Button { act, label: label.into(), kind: Kind::Hold, action: Some(action), with_held, disabled: false }
}
fn hook(act: &'static str, label: impl Into<String>) -> Button {
    Button { act, label: label.into(), kind: Kind::Hook, action: None, with_held: None, disabled: false }
}

/// The JS number of a time scale (`1`, `2.5`).
fn num(x: f64) -> String {
    if x.fract() == 0.0 {
        format!("{}", x as i64)
    } else {
        format!("{x}")
    }
}

fn dial_buttons(h: &Helm) -> Vec<Button> {
    if !h.time_dial {
        return Vec::new();
    }
    let up = h.time_scale_index > 0.0;
    vec![
        Button { disabled: !up, ..tap("slower", "\u{2212}", A::SLOWER) },
        Button { disabled: !up, ..tap("normal", format!("\u{d7}{}", num(h.time_scale)), A::NORMAL) },
        Button { disabled: h.time_scale_index >= h.time_scale_max, ..tap("faster", "+", A::FASTER) },
    ]
}

fn leave_button() -> Button {
    tap("leave", "Leave the helm", A::DISEMBARK)
}

/// The buttons the helm shows for its state.
pub fn helm_buttons(h: &Helm) -> Vec<Button> {
    let mut out = Vec::new();
    if h.has_sails {
        out.push(tap("sails", if h.sails_up { "Stow sails" } else { "Raise sails" }, A::SAIL));
    }
    if h.square_toggle {
        out.push(Button {
            with_held: Some(A::TRIM_MODIFIER),
            ..tap("square", if h.square_up { "Stow square sails" } else { "Raise square sails" }, A::SAIL)
        });
    }
    if h.manual_trim && h.has_sails {
        out.push(hold("trimLeft", "\u{25c0} Trim", A::TRIM_LEFT, None));
        out.push(hold("trimRight", "Trim \u{25b6}", A::TRIM_RIGHT, None));
        if h.has_square && !h.square_only {
            out.push(hold("squareLeft", "\u{25c0} Square", A::TRIM_LEFT, Some(A::TRIM_MODIFIER)));
            out.push(hold("squareRight", "Square \u{25b6}", A::TRIM_RIGHT, Some(A::TRIM_MODIFIER)));
        }
    }
    out.push(tap("light", if h.light { "Douse lanterns" } else { "Light lanterns" }, A::LIGHT));
    out.extend(dial_buttons(h));
    if h.orders {
        out.push(hook("orders", "Orders"));
    }
    if h.cargo {
        out.push(hook("cargo", "Hold"));
    }
    if let Some(shot) = &h.shot {
        out.push(hook("shot", shot.clone()));
    }
    out.push(hook("position", "Position"));
    out.push(leave_button());
    out
}

/// A passenger keeps the dial (where it turns) and leaving the helm.
pub fn passenger_buttons(dial: Option<&Helm>) -> Vec<Button> {
    let mut out = dial.map(dial_buttons).unwrap_or_default();
    out.push(leave_button());
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gesture {
    Tap,
    Hold,
    Release,
}

/// What the d-pad asks of the boat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PadIo {
    Press(&'static str, Option<&'static str>),
    Hold(&'static str, bool),
}

/// The d-pad at the helm: up the sails (held, the square sails), down the lanterns (held, leave), left and right the
/// time (held, the trim where it is the player's, else left puts the time back). Answers the boat's presses and
/// whether a let-go must end a hold.
pub fn helm_pad_gesture(dir: Dir, kind: Gesture, h: &Helm) -> (Vec<PadIo>, bool) {
    let trim = if dir == Dir::Left { A::TRIM_LEFT } else { A::TRIM_RIGHT };
    let side = matches!(dir, Dir::Left | Dir::Right);
    match kind {
        Gesture::Release => (if side { vec![PadIo::Hold(trim, false)] } else { vec![] }, false),
        Gesture::Tap => {
            let io = match dir {
                Dir::Up if h.has_sails => vec![PadIo::Press(A::SAIL, None)],
                Dir::Up => vec![],
                Dir::Down => vec![PadIo::Press(A::LIGHT, None)],
                _ if !h.time_dial => vec![],
                Dir::Left => vec![PadIo::Press(A::SLOWER, None)],
                Dir::Right => vec![PadIo::Press(A::FASTER, None)],
            };
            (io, false)
        }
        Gesture::Hold => match dir {
            Dir::Up if h.square_toggle => (vec![PadIo::Press(A::SAIL, Some(A::TRIM_MODIFIER))], false),
            Dir::Up if h.has_sails => (vec![PadIo::Press(A::SAIL, None)], false),
            Dir::Up => (vec![], false),
            Dir::Down => (vec![PadIo::Press(A::DISEMBARK, None)], false),
            _ if h.manual_trim && h.has_sails => (vec![PadIo::Hold(trim, true)], true),
            _ if !h.time_dial => (vec![], false),
            Dir::Left => (vec![PadIo::Press(A::NORMAL, None)], false),
            Dir::Right => (vec![PadIo::Press(A::FASTER, None)], false),
        },
    }
}

/// The prompt bar's rows at the helm: the pad codes and their words. `glass` the presses the player gave the spyglass.
pub fn helm_pad_prompts(h: &Helm, glass: &[(Dir, Gesture)], passenger: bool) -> Vec<(Vec<&'static str>, String)> {
    let trims = h.manual_trim && h.has_sails;
    if !glass.is_empty() || passenger {
        return glass_prompts(h, glass, trims, passenger);
    }
    let mut rows = vec![
        (vec![pad_code(Dir::Up)], if h.square_toggle { "Sails (hold: square sails)" } else { "Sails" }.to_string()),
        (vec![pad_code(Dir::Down)], "Lanterns (hold: leave the helm)".to_string()),
    ];
    let lr = vec![pad_code(Dir::Left), pad_code(Dir::Right)];
    if !h.time_dial {
        if trims {
            rows.push((lr, "Trim (hold)".into()));
        }
    } else {
        let word = if trims { "Slower / faster (hold: trim)" } else { "Slower / faster (hold left: normal time)" };
        rows.push((lr, word.into()));
    }
    rows
}

fn glass_prompts(h: &Helm, glass: &[(Dir, Gesture)], trims: bool, passenger: bool) -> Vec<(Vec<&'static str>, String)> {
    let dial = h.time_dial;
    let mut own: [(Option<&str>, Option<&str>); 4] = [
        (Some("Sails"), h.square_toggle.then_some("square sails")),
        (Some("Lanterns"), Some("leave the helm")),
        (
            dial.then_some("Slower"),
            if trims {
                Some("trim")
            } else if dial {
                Some("normal time")
            } else {
                None
            },
        ),
        (dial.then_some("Faster"), trims.then_some("trim")),
    ];
    if passenger {
        own[0] = (None, None);
        own[1].0 = None;
        if trims {
            own[2].1 = None;
            own[3].1 = None;
        }
    }
    let at = |d: Dir| match d {
        Dir::Up => 0,
        Dir::Down => 1,
        Dir::Left => 2,
        Dir::Right => 3,
    };
    for (d, g) in glass {
        match g {
            Gesture::Tap => own[at(*d)].0 = Some("spyglass"),
            Gesture::Hold => own[at(*d)].1 = Some("spyglass"),
            Gesture::Release => {}
        }
    }
    let mut rows = Vec::new();
    for (i, dir) in [Dir::Up, Dir::Down, Dir::Left, Dir::Right].into_iter().enumerate() {
        let (tap, hold) = own[i];
        let t = tap.map(|t| if t == "spyglass" { "Spyglass" } else { t });
        if let Some(t) = t {
            rows.push((
                vec![pad_code(dir)],
                match hold {
                    Some(hd) => format!("{t} (hold: {hd})"),
                    None => t.to_string(),
                },
            ));
        } else if let Some(hd) = hold {
            let mut cs = hd.chars();
            let cap = cs.next().map(|c| c.to_uppercase().collect::<String>() + cs.as_str()).unwrap_or_default();
            rows.push((vec![pad_code(dir)], format!("{cap} (hold)")));
        }
    }
    rows
}

/// What the helm line knows of the keys: a finger, whether the mouse is free, the free key, the bound keys.
#[derive(Default)]
pub struct Keys<'a> {
    pub touch: bool,
    pub mouse_free: bool,
    pub free_key: Option<&'a str>,
    pub key_of: Option<&'a dyn Fn(&str) -> String>,
}

impl Keys<'_> {
    fn key(&self, a: &str) -> String {
        if self.touch {
            return String::new();
        }
        self.key_of.map(|f| f(a)).unwrap_or_default()
    }
}

/// The bar's line under its name.
pub fn helm_hint(h: &Helm, k: &Keys) -> String {
    if h.in_irons {
        let strike: Vec<String> =
            [k.key("MoveBackwards"), k.key(A::LESS)].into_iter().filter(|s| !s.is_empty()).collect();
        let strike = if strike.is_empty() { String::new() } else { format!(" ({})", strike.join(" ")) };
        return format!("In irons. Strike sail{strike} and row to turn");
    }
    if h.heavy {
        return HELM_HEAVY.into();
    }
    if k.touch {
        return String::new();
    }
    let keys = |label: &str, acts: &[&str]| {
        let mut ks: Vec<String> = Vec::new();
        for a in acts {
            let key = k.key(a);
            if !key.is_empty() && !ks.contains(&key) {
                ks.push(key);
            }
        }
        if ks.is_empty() {
            String::new()
        } else {
            format!("{label} {}", ks.join(" "))
        }
    };
    let mut parts = vec![
        keys(if h.has_sails { "Oars & sails" } else { "Oars" }, &["MoveForwards", "MoveBackwards", A::MORE, A::LESS]),
        keys("Steer", &["MoveLeft", "MoveRight", "TurnLeft", "TurnRight"]),
    ];
    if !k.mouse_free {
        parts.push(format!("Free the mouse ({}) to use these", k.free_key.filter(|f| !f.is_empty()).unwrap_or("Y")));
    }
    parts.into_iter().filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" \u{b7} ")
}

/// Her way in knots, to a tenth; nothing with none known.
pub fn helm_speed_text(way: Option<f64>) -> String {
    match way.filter(|w| w.is_finite()) {
        Some(w) => format!("{:.1} knots", w.max(0.0) * KNOTS_PER_MPS),
        None => String::new(),
    }
}

/// The bar's title.
pub fn helm_title(helm: Option<&Helm>, aboard: Option<&Aboard>) -> String {
    let hull = |i: Option<usize>, or: &str| i.and_then(|i| HULL_NAMES.get(i)).copied().unwrap_or(or).to_string();
    match (helm, aboard) {
        (Some(h), _) => format!("At the helm - {}", hull(h.hull, "Boat")),
        (None, Some(a)) => match &a.passage {
            Some(p) => format!("{}, bound for {} - her master steers", p.ship.as_deref().unwrap_or("The ship"), p.port),
            None => format!(
                "Aboard {} {}",
                a.owner.as_ref().map(|o| format!("{o}'s")).unwrap_or_else(|| "another player's".into()),
                hull(a.hull, "boat")
            ),
        },
        _ => String::new(),
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct HelmData {
    pub helm: Option<Helm>,
    pub aboard: Option<Aboard>,
    pub covered: bool,
    pub touch: bool,
    pub mouse_free: bool,
    /// Each button's bound key (by its action), and the free-mouse key.
    pub keys: Vec<(String, String)>,
    pub free_key: String,
    /// The hold buttons down now (by act): drawn held.
    pub held: Vec<String>,
    /// A foe's bar under the compass (its blade taller).
    pub foe_bar: Option<bool>,
    pub hud_scale: f64,
}

impl HelmData {
    pub fn key_of(&self, a: &str) -> String {
        self.keys.iter().find(|(k, _)| k == a).map(|(_, v)| v.clone()).unwrap_or_default()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HelmRequest {
    /// A tap: the action once, its modifier held with it.
    Press(&'static str, Option<&'static str>),
    /// A hold button pressed: the action (and its modifier) held until the app sees the pointer let go.
    Hold(&'static str, Option<&'static str>),
    /// The host's: orders, cargo, shot, position.
    Hook(&'static str),
}

/// The buttons the panel shows for its data.
pub fn buttons(d: &HelmData) -> Vec<Button> {
    match (&d.helm, &d.aboard) {
        (Some(h), _) => helm_buttons(h),
        (None, Some(Aboard { passage: Some(p), .. })) => passenger_buttons(p.dial.as_ref()),
        _ => Vec::new(),
    }
}

/// A label the FNT faces can draw.
fn drawn(label: &str) -> String {
    label.replace('\u{25c0}', "<").replace('\u{25b6}', ">").replace('\u{d7}', "x").replace(['\u{2212}', '\u{b7}'], "-")
}

pub fn sheet(v: &View, d: &HelmData) -> Sheet<HelmRequest> {
    let mut s = Sheet::new();
    if d.covered || (d.helm.is_none() && d.aboard.is_none()) {
        return s;
    }
    let k = if d.hud_scale > 0.0 { d.hud_scale } else { 1.0 };
    let top = if d.touch {
        8.0
    } else {
        18.0 + 28.0 * k
            + 20.0
            + match d.foe_bar {
                Some(_) => 46.0 * k,
                None => 0.0,
            }
    };
    let title = helm_title(d.helm.as_ref(), if d.helm.is_some() { None } else { d.aboard.as_ref() });
    let speed = d.helm.as_ref().map(|h| helm_speed_text(h.way)).unwrap_or_default();
    let key_of = |a: &str| d.key_of(a);
    let keys = Keys { touch: d.touch, mouse_free: d.mouse_free, free_key: Some(&d.free_key), key_of: Some(&key_of) };
    let hint = match (&d.helm, &d.aboard) {
        (Some(h), _) => helm_hint(h, &keys),
        (None, Some(Aboard { passage: Some(p), .. })) if p.heavy => HELM_HEAVY.into(),
        _ => String::new(),
    };
    let hint = drawn(&hint);
    let list = buttons(d);
    let max_w = if d.touch { v.w - 144.0 } else { v.w - 24.0 };
    // the buttons' widths, wrapped into rows centred in the bar
    let bh = if d.touch { 44.0 } else { 32.0 };
    let bw: Vec<f64> = list
        .iter()
        .map(|b| {
            let key = if d.touch { String::new() } else { b.action.map(|a| d.key_of(a)).unwrap_or_default() };
            let w = width(v, Face::Small, &drawn(&b.label))
                + 20.0
                + if key.is_empty() { 0.0 } else { 6.0 + width(v, Face::Small, &key) };
            if d.touch {
                w.max(44.0)
            } else if b.act == "normal" {
                w.max(52.0)
            } else {
                w
            }
        })
        .collect();
    let inner_max = max_w - 24.0;
    let mut rows: Vec<Vec<usize>> = vec![Vec::new()];
    let mut row_w = 0.0;
    for (i, w) in bw.iter().enumerate() {
        let next = if row_w > 0.0 { row_w + 6.0 + w } else { *w };
        if next > inner_max && row_w > 0.0 {
            rows.push(vec![i]);
            row_w = *w;
        } else {
            rows.last_mut().unwrap().push(i);
            row_w = next;
        }
    }
    let rows_w = rows
        .iter()
        .map(|r| r.iter().map(|i| bw[*i]).sum::<f64>() + 6.0 * r.len().saturating_sub(1) as f64)
        .fold(0.0, f64::max);
    let title_w =
        width(v, Face::Body, &title) + if speed.is_empty() { 0.0 } else { 12.0 + width(v, Face::Small, &speed) };
    let hint_lines = if hint.is_empty() { Vec::new() } else { v.measure.wrap(Face::Small, &hint, inner_max) };
    let hint_w = hint_lines.iter().map(|l| width(v, Face::Small, l)).fold(0.0, f64::max);
    let w = (rows_w.max(title_w).max(hint_w) + 24.0).min(max_w).ceil();
    let lh = v.measure.line_h(Face::Body);
    let sh = v.measure.line_h(Face::Small);
    let nrows = if list.is_empty() { 0 } else { rows.len() };
    let h = 8.0
        + lh
        + hint_lines.len() as f64 * sh
        + if nrows > 0 { 6.0 + nrows as f64 * bh + (nrows - 1) as f64 * 6.0 } else { 0.0 }
        + 8.0;
    let cx = if d.touch { v.w / 2.0 + 56.0 } else { v.w / 2.0 };
    let bar = Rect::new((cx - w / 2.0).floor().max(4.0), top, w, h.ceil());
    s.boxed(bar, Role::Window, Look::REST);
    let mut y = bar.y + 8.0;
    // the title row: her name and her way side by side, centred
    let name_w = width(v, Face::Body, &title);
    let tx = bar.x + (bar.w - title_w.min(bar.w - 24.0)) / 2.0;
    s.text(tx, y, fit(v, Face::Body, &title, bar.w - 24.0), Face::Body, ink(v, "#efe8d6"), Align::Left);
    if !speed.is_empty() {
        s.text(tx + name_w + 12.0, y + (lh - sh) / 2.0, speed, Face::Small, ink(v, "#d9c48a"), Align::Left);
    }
    y += lh;
    for l in hint_lines {
        s.text(bar.x + bar.w / 2.0, y, l, Face::Small, ink(v, "#a89f88"), Align::Centre);
        y += sh;
    }
    if nrows > 0 {
        y += 6.0;
    }
    for row in rows.iter().filter(|r| !r.is_empty()) {
        let rw = row.iter().map(|i| bw[*i]).sum::<f64>() + 6.0 * (row.len() - 1) as f64;
        let mut x = (bar.x + (bar.w - rw) / 2.0).floor();
        for i in row {
            let b = &list[*i];
            let r = Rect::new(x, y, bw[*i], bh);
            let held = d.held.iter().any(|a| a == b.act);
            let look = Look { on: held, ..Look::disabled(b.disabled) };
            let req = match b.kind {
                Kind::Tap => HelmRequest::Press(b.action.unwrap_or(""), b.with_held),
                Kind::Hold => HelmRequest::Hold(b.action.unwrap_or(""), b.with_held),
                Kind::Hook => HelmRequest::Hook(b.act),
            };
            let key = if d.touch { String::new() } else { b.action.map(|a| d.key_of(a)).unwrap_or_default() };
            // the kit button draws Body; the CSS is 13px, the Small face
            s.button(v, r, "", Role::Button, look, req);
            let look = if b.disabled { look } else { v.look_at(r) };
            let lw = width(v, Face::Small, &drawn(&b.label))
                + if key.is_empty() { 0.0 } else { 6.0 + width(v, Face::Small, &key) };
            let lx = r.x + (r.w - lw) / 2.0;
            let ty = (r.y + (r.h - sh) / 2.0 + 1.0).floor();
            let word = if held { super::paint::gold(v) } else { v.kit().ink(Role::Button, look) };
            s.text(lx, ty, drawn(&b.label), Face::Small, word, Align::Left);
            s.text(lx + lw, ty, key, Face::Small, ink(v, "#a89f88"), Align::Right);
            x += bw[*i] + 6.0;
        }
        y += bh + 6.0;
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::play::paint::testing::{assert_inside, view};
    use crate::skin::Skin;

    pub fn sample() -> HelmData {
        HelmData {
            helm: Some(Helm {
                hull: Some(2),
                has_sails: true,
                sails_up: true,
                manual_trim: true,
                has_square: true,
                time_dial: true,
                time_scale: 2.0,
                time_scale_index: 1.0,
                time_scale_max: 3.0,
                cargo: true,
                way: Some(3.2),
                ..Helm::default()
            }),
            keys: vec![("BoatToggleSail".into(), "Space".into()), ("MoveForwards".into(), "W".into())],
            free_key: "Y".into(),
            ..HelmData::default()
        }
    }

    #[test]
    fn panel_stays_inside_and_presses_land() {
        for skin in [Skin::Enhanced, Skin::EnhancedPlus] {
            for (w, h) in [(960.0, 600.0), (640.0, 480.0)] {
                for touch in [false, true] {
                    let v = view(w, h, skin);
                    let d = HelmData { touch, ..sample() };
                    let s = sheet(&v, &d);
                    assert_inside(&v, &s);
                    let hits = s.hits();
                    assert_eq!(hits.len(), buttons(&d).len());
                    for (r, req) in hits {
                        assert_eq!(s.hit_at(r.x + r.w / 2.0, r.y + r.h / 2.0), Some(req));
                    }
                }
            }
        }
    }

    #[test]
    fn a_dial_at_one_takes_no_slower() {
        let mut d = sample();
        d.helm.as_mut().unwrap().time_scale_index = 0.0;
        let v = view(960.0, 600.0, Skin::EnhancedPlus);
        let s = sheet(&v, &d);
        assert!(!s.hits().iter().any(|(_, q)| *q == HelmRequest::Press(A::SLOWER, None)));
        assert!(s.hits().iter().any(|(_, q)| *q == HelmRequest::Hold(A::TRIM_LEFT, Some(A::TRIM_MODIFIER))));
        assert_eq!(helm_speed_text(Some(1.0)), "1.9 knots");
        assert_eq!(helm_title(d.helm.as_ref(), None), "At the helm - Small Ship");
    }
}
