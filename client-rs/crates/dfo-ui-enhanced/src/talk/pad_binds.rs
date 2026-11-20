//! The controller bindings window, ported from `src/ui/plus/plusPadBinds.js` (Enhanced Plus only): the rows, the
//! bind law (a taken button is swapped, a `keep` row never left bare), the legend, and the window as a sheet.
//!
//! The store is the app's: here a row's button is its code, read off it in `PLUS_BIND_ROWS` order. Departures: the
//! pad glyphs are not drawn (the button's name stands alone); the card's rows are a scroll window at `scroll`
//! (the app's, from the wheel: `Scroll`).

use crate::kit::{Look, Rect, Role};
use crate::sheet::{Align, Face, Sheet, View};
use crate::talk::common::{ink_of, modal, scroll_window};
use crate::talk::pad::{dpad_choice_word, DpadSlot, CROSSBAR_HOLD, DPAD_CODES, STICK_SENS_MAX, STICK_SENS_MIN};

/// A rebindable row: `sec` the secondary-dict action, `ui` the joystick-UI one; a `keep` row cannot be unbound.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BindRow {
    pub id: &'static str,
    pub label: &'static str,
    pub sec: Option<&'static str>,
    pub ui: Option<&'static str>,
    pub keep: bool,
}

const fn row(
    id: &'static str,
    label: &'static str,
    sec: Option<&'static str>,
    ui: Option<&'static str>,
    keep: bool,
) -> BindRow {
    BindRow { id, label, sec, ui, keep }
}

/// `PLUS_BIND_ROWS`.
pub const PLUS_BIND_ROWS: [BindRow; 22] = [
    row("activate", "Activate / Select", None, Some("LeftClick"), true),
    row("attack", "Attack", None, Some("RightClick"), true),
    row("inventory", "Inventory / Back", Some("Inventory"), Some("Back"), true),
    row("jump", "Jump", Some("Jump"), None, false),
    row("weapon", "Draw / sheathe", Some("ReadyWeapon"), None, false),
    row("spellbook", "Spellbook", Some("CastSpell"), None, false),
    row("recast", "Recast spell", Some("RecastSpell"), None, false),
    row("interact", "Interact (the use key)", Some("Interact"), None, false),
    row("pause", "Pause", Some("Escape"), None, true),
    row("run", "Run", Some("Run"), None, false),
    row("crouch", "Crouch", Some("Crouch"), None, false),
    row("transport", "Transport", Some("Transport"), None, false),
    row("charsheet", "Character sheet", Some("CharacterSheet"), None, false),
    row("mouselook", "Mouselook on / off", Some("FreeMouse"), None, false),
    row("walk", "Walk mode on / off", Some("WalkMode"), None, false),
    row("quickdial", "Quick dial", Some("QuickDial"), None, false),
    row("overworld", "Overworld", Some("TravelView"), None, false),
    row("technique", "Weapon technique (hold to aim)", Some("WeaponTechnique"), None, false),
    row("spyglass", "Spyglass (aboard)", Some("Spyglass"), None, false),
    row("shot", "Shot (aboard)", Some("ShotCycle"), None, false),
    row("hold", "Ship's hold", Some("ShipHold"), None, false),
    row("technique2", "Martial technique (hold to aim)", Some("SignatureTechnique"), None, false),
];

pub fn bind_rows() -> &'static [BindRow] {
    &PLUS_BIND_ROWS
}

fn is_axis_button(code: &str) -> bool {
    code.strip_prefix("JoystickAxis")
        .and_then(|r| r.split_once("Button"))
        .is_some_and(|(a, b)| !a.is_empty() && a.chars().all(|c| c.is_ascii_digit()) && (b == "0" || b == "1"))
}

fn is_button(code: &str) -> bool {
    code.strip_prefix("JoystickButton").is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
}

/// `bindRefusal`: None when the code can be bound, else why.
pub fn bind_refusal(code: &str, crossbar: bool) -> Option<&'static str> {
    if code == "JoystickAxis9Button0" || code == "JoystickAxis10Button0" {
        return None;
    }
    if DPAD_CODES.iter().any(|(_, c)| *c == code) {
        return Some("set the d-pad below, under D-pad");
    }
    if is_axis_button(code) {
        return Some("a stick is not a button");
    }
    if !is_button(code) {
        return Some("not a controller button");
    }
    if crossbar && CROSSBAR_HOLD.contains(&code) {
        return Some("LB and RB hold the crossbar (turn it off on the Plus card to use them)");
    }
    None
}

/// `bindPlusRow`'s answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BindOutcome {
    Refused(String),
    Bound { swapped: Option<&'static str>, cleared: bool },
}

/// `bindPlusRow` over the rows' codes (in `bind_rows` order): the row that held `code` takes this row's old button,
/// or is left bare when it had none - unless it is a `keep` row, and then the bind is refused.
pub fn bind_plus_row(codes: &mut [Option<String>], row: usize, code: &str) -> BindOutcome {
    let rows = bind_rows();
    if row >= rows.len() {
        return BindOutcome::Refused("no such row".into());
    }
    let old = codes[row].clone();
    if old.as_deref() == Some(code) {
        return BindOutcome::Bound { swapped: None, cleared: false };
    }
    let other = (0..rows.len()).find(|&i| i != row && codes[i].as_deref() == Some(code));
    if let Some(o) = other {
        if old.is_none() && rows[o].keep {
            return BindOutcome::Refused(format!("{} needs that button. Give it another first", rows[o].label));
        }
        codes[o] = old.clone();
    }
    codes[row] = Some(code.to_string());
    BindOutcome::Bound { swapped: other.map(|o| rows[o].label), cleared: other.is_some() && old.is_none() }
}

/// The note after a bind (the window's words).
pub fn bind_note(o: &BindOutcome) -> String {
    match o {
        BindOutcome::Refused(why) => format!("Not bound: {why}."),
        BindOutcome::Bound { swapped: Some(s), cleared: true } => format!("Bound. {s} is unbound now."),
        BindOutcome::Bound { swapped: Some(s), cleared: false } => format!("Bound. {s} took the old button."),
        BindOutcome::Bound { .. } => "Bound.".into(),
    }
}

/// `plusPadLegend`: what is on each button now. `codes` in `bind_rows` order, `dpad` in `DPAD_CODES` order.
pub fn plus_pad_legend(codes: &[Option<String>], crossbar: bool, dpad: &[DpadSlot; 4]) -> Vec<(Vec<String>, String)> {
    let mut out = vec![(vec!["StickL".to_string()], "Move".to_string()), (vec!["StickR".into()], "Look".into())];
    for (r, c) in bind_rows().iter().zip(codes) {
        if let Some(c) = c {
            let words = if crossbar && CROSSBAR_HOLD.contains(&c.as_str()) {
                format!("{} (off while the crossbar holds it)", r.label)
            } else {
                r.label.to_string()
            };
            out.push((vec![c.clone()], words));
        }
    }
    out.push((CROSSBAR_HOLD.iter().map(|s| s.to_string()).collect(), "Hold: crossbar".into()));
    for ((_, code), slot) in DPAD_CODES.iter().zip(dpad) {
        let words: Vec<String> = [
            slot.tap.map(|t| dpad_choice_word(Some(t))),
            slot.hold.map(|h| format!("hold: {}", dpad_choice_word(Some(h)))),
        ]
        .into_iter()
        .flatten()
        .collect();
        if !words.is_empty() {
            out.push((vec![code.to_string()], words.join(" / ")));
        }
    }
    out
}

/// The window's notes.
pub const NOTE_OPEN: &str = "Choose a row, then press the controller button for it.";
pub const NOTE_ARMED: &str = "Press a controller button now (Escape on the keyboard cancels).";
pub const NOTE_CANCELLED: &str = "Cancelled.";
pub const NOTE_TIMEOUT: &str = "No button pressed.";
pub const NOTE_RESET: &str = "The Enhanced Plus layout is back.";

/// The window's state.
#[derive(Debug, Clone, PartialEq)]
pub struct BindsData {
    /// Each row's button as its glyph name (`hdGlyphName`), in `bind_rows` order.
    pub names: Vec<Option<String>>,
    pub armed: Option<usize>,
    pub note: String,
    pub note_warn: bool,
    pub dpad: [DpadSlot; 4],
    pub sens: (f64, f64),
    /// The card's scroll, in pixels.
    pub scroll: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum BindsRequest {
    /// Arm a row (or disarm it, when it is the armed one).
    Arm(usize),
    /// Escape while a row is armed: "Cancelled."
    Disarm,
    /// A tap on the card that is no control: nothing (only the scrim closes).
    Inside,
    Unbind(usize),
    /// A direction (index in `DPAD_CODES`), tap (false) or hold (true), a step through `DPAD_CHOICES`.
    Dpad(usize, bool, i32),
    /// Left (false) or right (true) stick, by a quarter.
    Stick(bool, f64),
    Reset,
    Close,
    /// The wheel over the card, which scrolls up to this many pixels.
    Scroll(f64),
}

/// The keyboard while the window is up: Escape disarms an armed row, else closes.
pub fn key(code: &str, armed: bool) -> Option<BindsRequest> {
    match (code, armed) {
        ("Escape", true) => Some(BindsRequest::Disarm),
        ("Escape", false) => Some(BindsRequest::Close),
        _ => None,
    }
}

const ROW_H: f64 = 30.0;

pub fn sheet(v: &View, d: &BindsData) -> Sheet<BindsRequest> {
    let mut s = Sheet::new();
    let ls = v.measure.line_h(Face::Small);
    let lb = v.measure.line_h(Face::Body);
    let w = 640f64.min(v.w * 0.96).floor();
    let card = modal(v, &mut s, w, v.h * 0.92);
    s.hit(v.screen(), BindsRequest::Close);
    s.hit(card, BindsRequest::Inside);
    let body = card.inset(14.0);
    let mut y = body.y;
    s.text(body.x + body.w / 2.0, y, "Controller bindings", Face::Body, ink_of(v, "#efe8d6"), Align::Centre);
    y += lb + 6.0;
    s.text(
        body.x + body.w / 2.0,
        y,
        d.note.clone(),
        Face::Small,
        ink_of(v, if d.note_warn { "#f3cf86" } else { "#a89f88" }),
        Align::Centre,
    );
    y += ls + 8.0;
    let (foot, _) = Rect::new(body.x, body.bottom() - 34.0, body.w, 34.0).cut_top(34.0);
    let head = |s: &mut Sheet<BindsRequest>, y: &mut f64, t: &str| {
        s.text(body.x, *y, t.to_uppercase(), Face::Small, ink_of(v, "#c08a3e"), Align::Left);
        *y += ls + 6.0;
    };
    let cols = if v.w <= 560.0 { 1 } else { 2 };
    let col_w = (body.w - 10.0 * (cols - 1) as f64) / cols as f64;
    let rows = bind_rows();
    let grid_h = rows.len().div_ceil(cols) as f64 * (ROW_H + 4.0) + 4.0;
    let content_h = 3.0 * (ls + 6.0) + grid_h + ls + 4.0 + 4.0 * (ROW_H + 4.0) + 4.0 + 2.0 * (lb + ls + 8.0);
    let win = Rect::new(body.x, y, body.w, foot.y - 8.0 - y);
    y -= scroll_window(&mut s, win, content_h, d.scroll, BindsRequest::Scroll);
    // 1. buttons
    head(&mut s, &mut y, "Buttons");
    for (i, r) in rows.iter().enumerate() {
        let ry = y + (i / cols) as f64 * (ROW_H + 4.0);
        let rx = body.x + (i % cols) as f64 * (col_w + 10.0);
        let line = Rect::new(rx, ry, col_w, ROW_H);
        let x_w = if r.keep { 0.0 } else { 36.0 };
        let (x_box, rest) = line.cut_right(x_w);
        let (key, lab) = rest.cut_right(118.0);
        s.text(lab.x, lab.y + (ROW_H - ls) / 2.0, r.label, Face::Small, v.kit().body(), Align::Left);
        let armed = d.armed == Some(i);
        let word = if armed {
            "Press a button\u{2026}".to_string()
        } else {
            d.names.get(i).cloned().flatten().unwrap_or_else(|| "\u{2014} (unbound)".into())
        };
        let k = key.inset(1.0);
        s.boxed(k, Role::Button, Look { on: armed, ..v.look_at(k) });
        let ink = if armed { ink_of(v, "#f3cf86") } else { v.kit().body() };
        s.text(k.x + 8.0, k.y + (k.h - ls) / 2.0, word, Face::Small, ink, Align::Left);
        s.hit(k, BindsRequest::Arm(i));
        if !r.keep {
            let xb = x_box.inset(2.0);
            let bound = d.names.get(i).is_some_and(|c| c.is_some());
            s.button(v, xb, "\u{2715}", Role::Button, Look::disabled(!bound), BindsRequest::Unbind(i));
        }
    }
    y += grid_h;
    // 2. d-pad
    {
        head(&mut s, &mut y, "D-pad (with the crossbar on)");
        let (lab_w, pick_w) = (70.0, (body.w - 70.0 - 16.0) / 2.0);
        s.text(body.x + lab_w + 8.0 + pick_w / 2.0, y, "TAP", Face::Small, ink_of(v, "#a89f88"), Align::Centre);
        s.text(body.x + lab_w + 16.0 + pick_w * 1.5, y, "HOLD", Face::Small, ink_of(v, "#a89f88"), Align::Centre);
        y += ls + 4.0;
        let words = ["Up", "Down", "Left", "Right"];
        for (i, slot) in d.dpad.iter().enumerate() {
            s.text(body.x, y + (ROW_H - ls) / 2.0, words[i], Face::Small, v.kit().body(), Align::Left);
            for (j, now) in [slot.tap, slot.hold].into_iter().enumerate() {
                let px = body.x + lab_w + 8.0 + j as f64 * (pick_w + 8.0);
                let p = Rect::new(px, y, pick_w, ROW_H);
                let (prev, rest) = p.cut_left(30.0);
                let (next, mid) = rest.cut_right(30.0);
                s.button(v, prev, "\u{2039}", Role::Button, Look::REST, BindsRequest::Dpad(i, j == 1, -1));
                s.button(v, next, "\u{203a}", Role::Button, Look::REST, BindsRequest::Dpad(i, j == 1, 1));
                s.text(
                    mid.x + mid.w / 2.0,
                    mid.y + (ROW_H - ls) / 2.0,
                    dpad_choice_word(now),
                    Face::Small,
                    v.kit().body(),
                    Align::Centre,
                );
            }
            y += ROW_H + 4.0;
        }
        y += 4.0;
    }
    // 3. sticks
    {
        head(&mut s, &mut y, "Sticks");
        let sticks = [
            ("Left stick", "Movement lean and menu cursor speed", d.sens.0, false),
            ("Right stick", "Look speed and menu scrolling", d.sens.1, true),
        ];
        for (label, hint, val, right) in sticks {
            let line = Rect::new(body.x, y, body.w, lb + ls);
            let (ctl, lab) = line.cut_right(30.0 + 6.0 + 64.0 + 6.0 + 30.0);
            s.text(lab.x, lab.y, label, Face::Small, v.kit().body(), Align::Left);
            s.text(lab.x, lab.y + ls + 2.0, hint, Face::Small, ink_of(v, "#a89f88"), Align::Left);
            let by = ctl.y + (ctl.h - 28.0) / 2.0;
            s.button(
                v,
                Rect::new(ctl.x, by, 30.0, 28.0),
                "\u{2212}",
                Role::Button,
                Look::disabled(val <= STICK_SENS_MIN),
                BindsRequest::Stick(right, -0.25),
            );
            s.text(
                ctl.x + 36.0 + 32.0,
                ctl.y + (ctl.h - lb) / 2.0,
                format!("{val:.2}\u{00d7}"),
                Face::Body,
                ink_of(v, "#f3cf86"),
                Align::Centre,
            );
            s.button(
                v,
                Rect::new(ctl.right() - 30.0, by, 30.0, 28.0),
                "+",
                Role::Button,
                Look::disabled(val >= STICK_SENS_MAX),
                BindsRequest::Stick(right, 0.25),
            );
            y += lb + ls + 8.0;
        }
    }
    s.unclip();
    // foot
    let reset_w = v.measure.width(Face::Body, "Reset to Plus defaults") + 24.0;
    let close_w = v.measure.width(Face::Body, "Close") + 32.0;
    let x0 = foot.x + (foot.w - reset_w - 10.0 - close_w) / 2.0;
    s.button(
        v,
        Rect::new(x0, foot.y, reset_w, foot.h),
        "Reset to Plus defaults",
        Role::Button,
        Look::REST,
        BindsRequest::Reset,
    );
    s.button(
        v,
        Rect::new(x0 + reset_w + 10.0, foot.y, close_w, foot.h),
        "Close",
        Role::Primary,
        Look::REST,
        BindsRequest::Close,
    );
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::talk::common::{inside, test_view::views};
    use crate::talk::pad::PLUS_DPAD_DEFAULTS;

    #[test]
    fn bind_law() {
        assert_eq!(bind_refusal("JoystickAxis9Button0", true), None);
        assert_eq!(bind_refusal("JoystickAxis7Button0", false), Some("set the d-pad below, under D-pad"));
        assert_eq!(bind_refusal("JoystickAxis1Button1", false), Some("a stick is not a button"));
        assert_eq!(bind_refusal("KeyA", false), Some("not a controller button"));
        assert!(bind_refusal("JoystickButton4", true).is_some());
        assert_eq!(bind_refusal("JoystickButton4", false), None);
        let mut codes: Vec<Option<String>> = vec![None; bind_rows().len()];
        codes[0] = Some("JoystickButton0".into());
        codes[3] = Some("JoystickButton3".into());
        // a bare row cannot take a keep row's button
        assert!(matches!(bind_plus_row(&mut codes, 15, "JoystickButton0"), BindOutcome::Refused(_)));
        // a bare row takes a plain row's button and leaves it bare
        let o = bind_plus_row(&mut codes, 15, "JoystickButton3");
        assert_eq!(bind_note(&o), "Bound. Jump is unbound now.");
        assert_eq!(codes[3], None);
        // a bound row swaps
        let o = bind_plus_row(&mut codes, 0, "JoystickButton3");
        assert_eq!(bind_note(&o), "Bound. Quick dial took the old button.");
        assert_eq!(codes[15].as_deref(), Some("JoystickButton0"));
        let legend = plus_pad_legend(&codes, true, &PLUS_DPAD_DEFAULTS);
        assert_eq!(legend.last().unwrap().1, "Rest / hold: Recast spell");
    }

    #[test]
    fn window_fits_and_presses() {
        let mut names = vec![None; bind_rows().len()];
        names[0] = Some("A".to_string());
        let d = BindsData {
            names,
            armed: Some(3),
            note: NOTE_ARMED.into(),
            note_warn: false,
            dpad: PLUS_DPAD_DEFAULTS,
            sens: (0.25, 1.0),
            scroll: 0.0,
        };
        for v in views() {
            let s = sheet(&v, &d);
            assert!(inside(&v, &s));
            let hits: Vec<BindsRequest> = s.hits().into_iter().map(|h| h.1).collect();
            assert!(hits.contains(&BindsRequest::Close) && hits.contains(&BindsRequest::Arm(3)));
            assert!(!hits.contains(&BindsRequest::Unbind(4)), "an unbound row's clear is off");
            assert!(!hits.contains(&BindsRequest::Unbind(0)), "a keep row has no clear");
            assert!(hits.iter().any(|r| matches!(r, BindsRequest::Scroll(m) if *m > 0.0)), "the card scrolls");
            let deep = sheet(&v, &BindsData { scroll: 1e6, ..d.clone() });
            let deep: Vec<BindsRequest> = deep.hits().into_iter().map(|h| h.1).collect();
            assert!(deep.contains(&BindsRequest::Stick(true, 0.25)), "scrolled down, the sticks are in reach");
        }
    }
}
