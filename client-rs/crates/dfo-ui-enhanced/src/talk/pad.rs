//! The Enhanced Plus gamepad layer's pure law, ported from `src/ui/plus/plusPad.js`: the Plus layout, the crossbar's
//! slots, the d-pad's tap and hold, the sticks' scale, the tab cycle, the spatial step and the prompt rows.
//!
//! Departures: the DOM walks (`activeTabStrip`, `interactiveAt`, `controlRectNear`, `scrollAt`) are the app's; here
//! the tab cycle takes the strip as indices and the spatial step takes the visible, uncovered controls as rects.
//! Prompt words are the JS's defaults (its `t()` fallbacks).

use crate::kit::Rect;

/// `PLUS_PAD_LAYOUT_VERSION`.
pub const PLUS_PAD_LAYOUT_VERSION: u32 = 2;

/// `PLUS_PAD_LAYOUT`: the secondary dict's Plus rows (code, action).
pub const PLUS_PAD_LAYOUT: [(&str, &str); 12] = [
    ("JoystickButton3", "Jump"),
    ("JoystickButton2", "ReadyWeapon"),
    ("JoystickButton1", "Inventory"),
    ("JoystickButton6", "CastSpell"),
    ("JoystickButton7", "Escape"),
    ("JoystickButton8", "Run"),
    ("JoystickButton9", "Crouch"),
    ("JoystickAxis9Button0", "Interact"),
    ("JoystickAxis7Button0", "QuickUse1"),
    ("JoystickAxis7Button1", "QuickUse2"),
    ("JoystickAxis6Button1", "QuickSpell"),
    ("JoystickAxis6Button0", "QuickOffHand"),
];

/// `PLUS_PAD_UI`: the joystick-UI dict under Plus.
pub const PLUS_PAD_UI: [(&str, &str); 4] = [
    ("JoystickButton0", "LeftClick"),
    ("JoystickAxis10Button0", "RightClick"),
    ("JoystickButton19", "MiddleClick"),
    ("JoystickButton1", "Back"),
];

/// `PLUS_PAD_RETIRED`.
pub const PLUS_PAD_RETIRED: [(&str, &str); 1] = [("JoystickAxis9Button0", "RecastSpell")];

pub const CROSSBAR_SIZE: usize = 16;
pub const CROSSBAR_SET: usize = 8;
/// `CROSSBAR_POS`, in its key order (`CROSSBAR_CODES`).
pub const CROSSBAR_POS: [(&str, usize); 8] = [
    ("JoystickAxis7Button0", 0),
    ("JoystickAxis7Button1", 1),
    ("JoystickAxis6Button1", 2),
    ("JoystickAxis6Button0", 3),
    ("JoystickButton3", 4),
    ("JoystickButton1", 5),
    ("JoystickButton0", 6),
    ("JoystickButton2", 7),
];
/// LB, RB.
pub const CROSSBAR_HOLD: [&str; 2] = ["JoystickButton4", "JoystickButton5"];

/// `crossbarCodeOf`: the code that presses slot `i` (without its bumper).
pub fn crossbar_code_of(i: usize) -> Option<&'static str> {
    CROSSBAR_POS.iter().find(|(_, p)| *p == i % CROSSBAR_SET).map(|(c, _)| *c)
}

/// `crossbarSlot`: the slot a set's button presses, or -1.
pub fn crossbar_slot(set: usize, code: &str) -> i32 {
    CROSSBAR_POS.iter().find(|(c, _)| *c == code).map_or(-1, |(_, p)| (set * CROSSBAR_SET + p) as i32)
}

/// `PLUS_DPAD_ACTIONS`: the bare d-pad while the crossbar is in force.
pub const PLUS_DPAD_ACTIONS: [(&str, &str); 4] = [
    ("JoystickAxis7Button0", "SwitchHand"),
    ("JoystickAxis7Button1", "AutoMap"),
    ("JoystickAxis6Button1", "LogBook"),
    ("JoystickAxis6Button0", "Rest"),
];

/// `DPAD_CODES`, in the windows' order.
pub const DPAD_CODES: [(&str, &str); 4] = [
    ("up", "JoystickAxis7Button0"),
    ("down", "JoystickAxis7Button1"),
    ("left", "JoystickAxis6Button1"),
    ("right", "JoystickAxis6Button0"),
];

pub const NEXT_MODE: &str = "NextMode";

/// One direction's tap and hold; None is nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DpadSlot {
    pub tap: Option<&'static str>,
    pub hold: Option<&'static str>,
}

/// `PLUS_DPAD_DEFAULTS`, in `DPAD_CODES` order.
pub const PLUS_DPAD_DEFAULTS: [DpadSlot; 4] = [
    DpadSlot { tap: Some("SwitchHand"), hold: Some(NEXT_MODE) },
    DpadSlot { tap: Some("AutoMap"), hold: Some("TravelMap") },
    DpadSlot { tap: Some("LogBook"), hold: Some("Transport") },
    DpadSlot { tap: Some("Rest"), hold: Some("RecastSpell") },
];

/// `DPAD_CHOICES`: what a d-pad slot may hold, and its words.
pub const DPAD_CHOICES: [(Option<&str>, &str); 25] = [
    (None, "\u{2014}"),
    (Some("SwitchHand"), "Swap hands"),
    (Some(NEXT_MODE), "Next mode (Steal/Grab/Info/Talk)"),
    (Some("AutoMap"), "Map"),
    (Some("TravelMap"), "Travel map"),
    (Some("LogBook"), "Chronicle: Quests"),
    (Some("Transport"), "Transport"),
    (Some("Rest"), "Rest"),
    (Some("CharacterSheet"), "Character sheet"),
    (Some("CastSpell"), "Spellbook"),
    (Some("RecastSpell"), "Recast spell"),
    (Some("Inventory"), "Inventory"),
    (Some("StealMode"), "Steal mode"),
    (Some("GrabMode"), "Grab mode"),
    (Some("InfoMode"), "Info mode"),
    (Some("TalkMode"), "Talk mode"),
    (Some("Jump"), "Jump"),
    (Some("Crouch"), "Crouch"),
    (Some("ReadyWeapon"), "Draw / sheathe"),
    (Some("FreeMouse"), "Mouselook on / off"),
    (Some("WalkMode"), "Walk mode on / off"),
    (Some("QuickDial"), "Quick dial"),
    (Some("TravelView"), "Overworld"),
    (Some("WeaponTechnique"), "Weapon technique"),
    (Some("Spyglass"), "Spyglass (aboard)"),
];

/// `dpadChoiceWord`.
pub fn dpad_choice_word(a: Option<&str>) -> String {
    DPAD_CHOICES.iter().find(|(v, _)| *v == a).map_or_else(|| a.unwrap_or("null").to_string(), |(_, w)| w.to_string())
}

/// `setPlusDpad`'s step in the binds window: the choice `d` away from `now`, wrapping.
pub fn dpad_step(now: Option<&str>, d: i32) -> Option<&'static str> {
    let all = DPAD_CHOICES;
    let at = all.iter().position(|(v, _)| *v == now).unwrap_or(0) as i32;
    let n = all.len() as i32;
    all[((at + d) % n + n) as usize % all.len()].0
}

pub const STICK_SENS_MIN: f64 = 0.25;
pub const STICK_SENS_MAX: f64 = 2.5;

/// `clampSens`: a finite value held to the limits, else 1.
pub fn clamp_sens(v: f64) -> f64 {
    if v.is_finite() {
        v.clamp(STICK_SENS_MIN, STICK_SENS_MAX)
    } else {
        1.0
    }
}

/// `scaleStick`: the lean scaled by k, its length held to 1.
pub fn scale_stick(x: f64, y: f64, k: f64) -> (f64, f64) {
    if k == 1.0 {
        return (x, y);
    }
    let (mut sx, mut sy) = (x * k, y * k);
    let m = sx.hypot(sy);
    if m > 1.0 {
        sx /= m;
        sy /= m;
    }
    (sx, sy)
}

/// `LOOT_DPAD`.
pub const LOOT_DPAD: [(&str, &str); 4] = [
    ("JoystickAxis7Button0", "up"),
    ("JoystickAxis7Button1", "down"),
    ("JoystickAxis6Button0", "QuickLootAll"),
    ("JoystickAxis6Button1", "QuickLootOpen"),
];

/// `HELM_DPAD`.
pub const HELM_DPAD: [(&str, &str); 4] = [
    ("JoystickAxis7Button0", "up"),
    ("JoystickAxis7Button1", "down"),
    ("JoystickAxis6Button1", "left"),
    ("JoystickAxis6Button0", "right"),
];

/// A prompt row: the pad codes and the words.
pub type Prompt = (Vec<&'static str>, &'static str);

/// `lockPrompts`.
pub fn lock_prompts(gentle: bool, click: &'static str, back: &'static str) -> Vec<Prompt> {
    let mut rows = if gentle {
        vec![]
    } else {
        vec![(vec!["JoystickAxis6Button1", "JoystickAxis6Button0"], "Choose a pin"), (vec![click], "Lift / set")]
    };
    rows.push((vec!["JoystickButton2"], "Auto attempt"));
    rows.push((vec![back], "Leave"));
    if !gentle {
        rows.push((vec!["StickL"], "Move the cursor"));
    }
    rows
}

/// `lootPrompts`.
pub fn loot_prompts(take: &'static str) -> Vec<Prompt> {
    vec![
        (vec!["JoystickAxis7Button0", "JoystickAxis7Button1"], "Choose"),
        (vec![take], "Take"),
        (vec!["JoystickAxis6Button0"], "Take all"),
        (vec!["JoystickAxis6Button1"], "Open"),
    ]
}

/// `HOTBAR_ARRANGE_CODE`.
pub const HOTBAR_ARRANGE_CODE: &str = "JoystickAxis9Button0";

/// The hotbar's state under a window (`windowPrompts`' `hotbar`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hotbar {
    Off,
    On,
    Hand,
    HandCrossbar,
}

/// `windowPrompts`' options.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowPrompts {
    pub tabs: bool,
    pub quick: bool,
    pub ui_back: &'static str,
    pub ui_click: &'static str,
    pub hotbar: Option<Hotbar>,
    pub back: bool,
}

impl Default for WindowPrompts {
    fn default() -> Self {
        WindowPrompts {
            tabs: false,
            quick: false,
            ui_back: "JoystickButton1",
            ui_click: "JoystickButton0",
            hotbar: None,
            back: true,
        }
    }
}

/// `windowPrompts`.
pub fn window_prompts(o: WindowPrompts) -> Vec<Prompt> {
    let mut rows = vec![(vec![o.ui_click], "Select")];
    if o.quick {
        rows.push((vec!["JoystickButton2"], "Equip / Use"));
    }
    rows.push((vec!["JoystickButton3"], "Options"));
    if o.back {
        rows.push((vec![o.ui_back], "Back"));
    }
    if o.hotbar == Some(Hotbar::HandCrossbar) {
        rows.push((CROSSBAR_HOLD.to_vec(), "Hold + a slot's button: put it there"));
    } else if o.tabs {
        rows.push((CROSSBAR_HOLD.to_vec(), "Tabs"));
    }
    if let Some(h) = o.hotbar {
        rows.push((vec![HOTBAR_ARRANGE_CODE], if h == Hotbar::Off { "Arrange hotbar" } else { "Hotbar done" }));
    }
    rows.push((vec!["Dpad"], "Jump to"));
    rows.push((vec!["StickR"], "Scroll"));
    rows
}

/// `TAB_GROUPS`: the strips a bumper turns, first match wins (the app's query).
pub const TAB_GROUPS: [(&str, &str); 4] = [
    (".packtabs", ".packtab"),
    (".px-tabs", "button"),
    ("[role=\"tablist\"]", "[role=\"tab\"]"),
    ("nav.rail", ".railbtn"),
];

/// `cycleTab` over a strip of `len` tabs (more than one), the lit one at `on`: the tab to click.
pub fn cycle_tab(on: Option<usize>, len: usize, dir: i32) -> Option<usize> {
    if len < 2 {
        return None;
    }
    let at = on.unwrap_or(0) as i32;
    let n = len as i32;
    Some(((at + dir + n) % n) as usize)
}

/// `spatialStep`: from a point, the centre of the best control in a direction - along it plus twice the drift
/// across. `controls` are the visible, uncovered, enabled ones; the one under `from` and slivers under 4px are out.
pub fn spatial_step(from: (f64, f64), dir: &str, controls: &[Rect], view: (f64, f64)) -> Option<(f64, f64)> {
    let (vx, vy) = match dir {
        "up" => (0.0, -1.0),
        "down" => (0.0, 1.0),
        "left" => (-1.0, 0.0),
        "right" => (1.0, 0.0),
        _ => return None,
    };
    let mut best = None;
    let mut best_score = f64::INFINITY;
    for r in controls {
        if r.contains(from.0, from.1) || r.w < 4.0 || r.h < 4.0 {
            continue;
        }
        let (cx, cy) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
        if cx < 0.0 || cy < 0.0 || cx > view.0 || cy > view.1 {
            continue;
        }
        let (dx, dy) = (cx - from.0, cy - from.1);
        let along = dx * vx + dy * vy;
        if along <= 4.0 {
            continue;
        }
        let score = along + (dx * vy - dy * vx).abs() * 2.0;
        if score < best_score {
            best_score = score;
            best = Some((cx, cy));
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pad_law() {
        assert_eq!(crossbar_code_of(9), Some("JoystickAxis7Button1"));
        assert_eq!(crossbar_slot(1, "JoystickButton0"), 14);
        assert_eq!(crossbar_slot(0, "JoystickButton4"), -1);
        assert_eq!(dpad_choice_word(None), "\u{2014}");
        assert_eq!(dpad_choice_word(Some("Spyglass")), "Spyglass (aboard)");
        assert_eq!(dpad_choice_word(Some("Nope")), "Nope");
        assert_eq!(dpad_step(None, -1), Some("Spyglass"));
        assert_eq!(dpad_step(Some("Spyglass"), 1), None);
        assert_eq!(scale_stick(0.5, 0.0, 3.0), (1.0, 0.0));
        assert_eq!(scale_stick(0.2, 0.0, 2.0), (0.4, 0.0));
        assert_eq!(clamp_sens(9.0), 2.5);
        assert_eq!(clamp_sens(f64::NAN), 1.0);
        assert_eq!(cycle_tab(Some(0), 3, -1), Some(2));
        assert_eq!(cycle_tab(None, 1, 1), None);
        let rows = window_prompts(WindowPrompts { tabs: true, hotbar: Some(Hotbar::Off), ..Default::default() });
        assert_eq!(
            rows.iter().map(|r| r.1).collect::<Vec<_>>(),
            ["Select", "Options", "Back", "Tabs", "Arrange hotbar", "Jump to", "Scroll"]
        );
        assert_eq!(lock_prompts(true, "JoystickButton0", "JoystickButton1").len(), 2);
        // straight below beats nearer but off to the side
        let ctl =
            [Rect::new(0.0, 0.0, 20.0, 20.0), Rect::new(0.0, 100.0, 20.0, 20.0), Rect::new(60.0, 40.0, 20.0, 20.0)];
        assert_eq!(spatial_step((10.0, 10.0), "down", &ctl, (960.0, 600.0)), Some((10.0, 110.0)));
        assert_eq!(spatial_step((10.0, 10.0), "up", &ctl, (960.0, 600.0)), None);
    }
}
