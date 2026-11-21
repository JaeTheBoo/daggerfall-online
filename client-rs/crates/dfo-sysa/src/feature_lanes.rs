//! `src/systems/featureLanes.js`: three condensed Features rows over the prefs their consumers already read - the
//! wind (sway and wisps), the quick slots (the diamond and the hotbar) and the blood (marks, overkill, lens and gore).
//! The prefs store is the caller's (`Prefs`, src/systems/uiPrefs.js getPref / setPref).

use serde_json::Value;

/// The prefs store: `getPref(k)` (its value, or the shelf's default) and `setPref(k, v)`.
pub trait Prefs {
    fn get(&self, key: &str) -> Value;
    fn set(&mut self, key: &str, v: Value);
}

/// How each switch is read by its consumer: on unless it says false.
fn on(p: &dyn Prefs, k: &str) -> bool {
    p.get(k) != Value::Bool(false)
}

pub const WIND_PARTS: [&str; 2] = ["floraSway", "windWisps"];
pub const WIND_TIERS: [(bool, &str); 2] = [(false, "Off"), (true, "On")];
/// `windRead()`: on while either part is.
pub fn wind_read(p: &dyn Prefs) -> bool {
    WIND_PARTS.iter().any(|k| on(p, k))
}
/// `windWrite(v)`: both parts to `v === true || v === 'true'`.
pub fn wind_write(p: &mut dyn Prefs, v: &Value) {
    let x = *v == Value::Bool(true) || v.as_str() == Some("true");
    for k in WIND_PARTS {
        p.set(k, Value::Bool(x));
    }
}

pub const QUICKBAR_STYLE_PREF: &str = "quickbarStyle";
pub const QUICKSLOTS_PREF: &str = "quickslots";
pub const QUICKBAR_SHAPE_PREF: &str = "hotbarShape";
pub const QUICK_SLOTS_TIERS: [(&str, &str); 4] =
    [("off", "Off"), ("diamond", "Diamond"), ("hotbar", "Hotbar"), ("gems", "Diamonds")];
pub const QUICK_SLOTS_DEFAULT: &str = "hotbar";
/// `quickSlotsRead()`: the hotbar wins while it is up.
pub fn quick_slots_read(p: &dyn Prefs) -> &'static str {
    match p.get(QUICKBAR_STYLE_PREF).as_str() {
        Some("hotbar") if p.get(QUICKBAR_SHAPE_PREF).as_str() == Some("diamond") => "gems",
        Some("hotbar") => "hotbar",
        Some("diamond") => "diamond",
        _ if p.get(QUICKSLOTS_PREF) == Value::Bool(false) => "off",
        _ => "diamond",
    }
}
/// `quickSlotsWrite(v)`.
pub fn quick_slots_write(p: &mut dyn Prefs, v: &Value) {
    match v.as_str() {
        Some(s @ ("hotbar" | "gems")) => {
            p.set(QUICKBAR_STYLE_PREF, "hotbar".into());
            p.set(QUICKBAR_SHAPE_PREF, (if s == "gems" { "diamond" } else { "square" }).into());
        }
        Some("diamond") => {
            p.set(QUICKBAR_STYLE_PREF, "diamond".into());
            p.set(QUICKSLOTS_PREF, Value::Bool(true));
        }
        _ => {
            p.set(QUICKBAR_STYLE_PREF, "quickbar".into());
            p.set(QUICKSLOTS_PREF, Value::Bool(false));
        }
    }
}

/// src/combat/blood/bloodSwitch.js's prefs: the marks, the overkill, the lens, and the gore dial.
pub const BLOOD_PREF: &str = "blood-marks";
pub const BLOOD_OVERKILL_PREF: &str = "blood-overkill";
pub const BLOOD_SCREEN_PREF: &str = "blood-screen";
pub const BLOOD_GORE_PREF: &str = "blood-gore";
/// `GORE_TIERS`' names and `GORE_DEFAULT`.
pub const GORE_TIERS: [&str; 4] = ["light", "normal", "heavy", "abattoir"];
pub const GORE_DEFAULT: &str = "normal";
pub const BLOOD_PARTS: [&str; 3] = [BLOOD_PREF, BLOOD_OVERKILL_PREF, BLOOD_SCREEN_PREF];
pub const BLOOD_TIERS: [(&str, &str); 5] =
    [("off", "Off"), ("light", "Light"), ("normal", "Normal"), ("heavy", "Heavy"), ("abattoir", "Abattoir")];
/// `bloodRead()`: off only when all three parts are; else the gore tier.
pub fn blood_read(p: &dyn Prefs) -> String {
    if !BLOOD_PARTS.iter().any(|k| on(p, k)) {
        return "off".into();
    }
    match p.get(BLOOD_GORE_PREF).as_str() {
        Some(g) if GORE_TIERS.contains(&g) => g.into(),
        _ => GORE_DEFAULT.into(),
    }
}
/// `bloodWrite(v)`: Off turns the three off and keeps the amount; an amount from Off brings all three back.
pub fn blood_write(p: &mut dyn Prefs, v: &Value) {
    let s = v.as_str();
    if s == Some("off") {
        for k in BLOOD_PARTS {
            p.set(k, Value::Bool(false));
        }
        return;
    }
    let Some(g) = s.filter(|g| GORE_TIERS.contains(g)) else { return };
    if !BLOOD_PARTS.iter().any(|k| on(p, k)) {
        for k in BLOOD_PARTS {
            p.set(k, Value::Bool(true));
        }
    }
    p.set(BLOOD_GORE_PREF, g.into());
}
