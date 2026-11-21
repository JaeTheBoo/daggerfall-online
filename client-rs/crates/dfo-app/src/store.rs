//! The client's own settings, kept on this computer: the settings screen's store (DFU's `[Section] Key` values, the
//! Features rows' prefs) and the pause window's volumes, written as `key=value` lines to `settings.txt` in the
//! config folder. The law that words and steps each row is the JS's (src/ui/settings/settingsLaw.js `widgetFor`, `formatValue`,
//! `stepValue`, `blockedReason`; src/ui/settings/settingsCopy.js's labels and help), generated into settings_law.json by
//! tools/settings-law.mjs. These are the player's own choices: no game outcome reads them.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use dfo_ui::settings::{SettingsState, Widget};
use serde::Deserialize;

/// A number row's range and steps (NUMBER_LAW).
#[derive(Debug, Deserialize)]
pub struct NumberLaw {
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub coarse: f64,
    /// pct, mult, raw or a unit word.
    pub format: String,
    #[serde(default)]
    pub stops: Vec<f64>,
    pub off_below: Option<f64>,
}

/// One row of the settings screen.
#[derive(Debug, Deserialize)]
pub struct LawItem {
    pub item: String,
    /// The store's key: a DFU `Section/Key`, `pref:<key>`, or the item itself.
    pub key: String,
    pub label: String,
    pub help: String,
    /// switch, enum, number, colour, text, blocked or open (widgetFor's words, and the screen's own pieces).
    pub kind: String,
    pub default: String,
    #[serde(default)]
    pub values: Vec<String>,
    #[serde(default)]
    pub encode: String,
    #[serde(default)]
    pub words: Vec<String>,
    pub number: Option<NumberLaw>,
    #[serde(default)]
    pub blocked: String,
    /// A blocked row's readout (formatValue's READOUT, else "not here").
    #[serde(default)]
    pub readout: String,
}

static LAW: LazyLock<HashMap<String, LawItem>> = LazyLock::new(|| {
    let items: Vec<LawItem> = serde_json::from_str(include_str!("settings_law.json")).expect("settings_law.json");
    items.into_iter().map(|i| (i.item.clone(), i)).collect()
});

pub fn law(item: &str) -> Option<&'static LawItem> {
    LAW.get(item)
}

fn is_on(raw: &str) -> bool {
    raw.eq_ignore_ascii_case("true")
}

/// `fmtNumber`.
fn format_number(n: f64, law: &NumberLaw) -> String {
    if law.off_below.is_some_and(|b| n < b) {
        return "Off".into();
    }
    let trim = |s: String| {
        if s.contains('.') {
            s.trim_end_matches('0').trim_end_matches('.').to_string()
        } else {
            s
        }
    };
    match law.format.as_str() {
        "raw" => trim(format!("{n:.4}")),
        "pct" => format!("{}%", (n * 100.0).round()),
        "mult" => format!("x{n:.1}"),
        unit => {
            let shown = if n.fract() == 0.0 { format!("{n}") } else { trim(format!("{n:.2}")) };
            if unit.is_empty() {
                shown
            } else {
                format!("{shown} {unit}")
            }
        }
    }
}

/// `formatValue`: the word a player reads, never the raw ini string.
pub fn format_value(l: &LawItem, raw: &str) -> String {
    match l.kind.as_str() {
        "switch" => (if is_on(raw) { "On" } else { "Off" }).into(),
        "enum" if l.encode == "index" => match raw.parse::<usize>() {
            Ok(i) if i < l.values.len() => l.words.get(i).unwrap_or(&l.values[i]).clone(),
            _ => raw.into(),
        },
        "enum" => match l.values.iter().position(|v| v == raw) {
            Some(i) => l.words.get(i).unwrap_or(&l.values[i]).clone(),
            None => raw.into(),
        },
        "number" => {
            let law = l.number.as_ref().expect("a number row has its law");
            match raw.parse::<f64>() {
                Ok(n) if n.is_finite() => format_number(n.clamp(law.min, law.max), law),
                _ => raw.into(),
            }
        }
        "colour" => raw.to_uppercase(),
        _ if raw.is_empty() => "default".into(),
        _ => raw.into(),
    }
}

/// `stepStops`: the first stop past the value in that direction, then (coarse) more.
fn step_stops(law: &NumberLaw, raw: &str, dir: i32, coarse: bool) -> String {
    let s = &law.stops;
    let cur = raw.parse::<f64>().ok().filter(|v| v.is_finite()).unwrap_or(law.min);
    let extra = (if coarse { law.coarse } else { law.step }) as i64 - 1;
    let found = if dir > 0 { s.iter().position(|v| *v > cur) } else { s.iter().rposition(|v| *v < cur) };
    let i = match found {
        None if dir > 0 => s.len() as i64 - 1,
        None => 0,
        Some(i) if dir > 0 => i as i64 + extra,
        Some(i) => i as i64 - extra,
    };
    format_number_raw(s[i.clamp(0, s.len() as i64 - 1) as usize])
}

fn format_number_raw(n: f64) -> String {
    format!("{n}")
}

/// `stepValue`: the next stored string in a direction, or None when the row cannot move.
pub fn step_value(l: &LawItem, raw: &str, dir: i32, coarse: bool) -> Option<String> {
    match l.kind.as_str() {
        "switch" => {
            // DFU's keys hold True/False; a Features pref holds true/false.
            let (on, off) = if l.default.starts_with(['T', 'F']) { ("True", "False") } else { ("true", "false") };
            Some((if is_on(raw) { off } else { on }).into())
        }
        "enum" if !l.values.is_empty() => {
            let n = l.values.len() as i32;
            let cur = if l.encode == "index" {
                raw.parse::<i32>().ok().filter(|i| (0..n).contains(i)).unwrap_or(0)
            } else {
                l.values.iter().position(|v| v == raw).unwrap_or(0) as i32
            };
            let next = ((cur + dir) % n + n) % n;
            Some(if l.encode == "index" { next.to_string() } else { l.values[next as usize].clone() })
        }
        "number" => {
            let law = l.number.as_ref()?;
            if !law.stops.is_empty() {
                return Some(step_stops(law, raw, dir, coarse));
            }
            let by = if coarse { law.coarse } else { law.step };
            let cur = raw.parse::<f64>().ok().filter(|v| v.is_finite()).unwrap_or(law.min);
            let next = (cur + dir as f64 * by).clamp(law.min, law.max);
            // keep the stored string clean: 0.05 steps must not print 0.15000000000000002
            let dp = format!("{}", law.step).split('.').nth(1).map_or(0, str::len);
            Some(if dp > 0 {
                format_number_raw(format!("{next:.dp$}").parse().unwrap_or(next))
            } else {
                format!("{}", next.round())
            })
        }
        _ => None,
    }
}

/// The folder the client keeps its own files in: `DFO_CONFIG_DIR`, else `$XDG_CONFIG_HOME/dfo-online`, else
/// `~/.config/dfo-online` (`%APPDATA%\dfo-online` on Windows).
pub fn config_dir() -> Option<PathBuf> {
    // The tests keep nothing on this computer.
    if cfg!(test) {
        return None;
    }
    let env = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    env("DFO_CONFIG_DIR")
        .or_else(|| env("XDG_CONFIG_HOME").map(|d| d.join("dfo-online")))
        .or_else(|| env("APPDATA").map(|d| d.join("dfo-online")))
        .or_else(|| env("HOME").map(|d| d.join(".config").join("dfo-online")))
}

/// `key=value` lines, one a key, in key order.
pub fn read_lines(path: &Path) -> BTreeMap<String, String> {
    let text = std::fs::read_to_string(path).unwrap_or_default();
    text.lines().filter_map(|l| l.split_once('=')).map(|(k, v)| (k.trim().to_string(), v.to_string())).collect()
}

pub fn write_lines(path: &Path, values: &BTreeMap<String, String>) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let text: String = values.iter().map(|(k, v)| format!("{k}={v}\n")).collect();
    std::fs::write(path, text).map_err(|e| e.to_string())
}

/// The stored values: every value the player has set, kept as the law words it.
#[derive(Debug, Default)]
pub struct Store {
    values: BTreeMap<String, String>,
    path: Option<PathBuf>,
}

impl Store {
    /// The store in `dir`'s settings.txt; with no folder, a store that keeps nothing past this run.
    pub fn open(dir: Option<&Path>) -> Store {
        let path = dir.map(|d| d.join("settings.txt"));
        Store { values: path.as_deref().map(read_lines).unwrap_or_default(), path }
    }

    /// A key's stored value, or `default`.
    pub fn get<'a>(&'a self, key: &str, default: &'a str) -> &'a str {
        self.values.get(key).map_or(default, String::as_str)
    }

    pub fn set(&mut self, key: &str, value: String) {
        self.values.insert(key.to_string(), value);
    }

    pub fn save(&self) {
        if let Some(p) = &self.path {
            if let Err(e) = write_lines(p, &self.values) {
                eprintln!("dfo-app: the settings were not saved ({e})");
            }
        }
    }

    /// A row's stored value (its default when never set).
    pub fn raw<'a>(&'a self, l: &'a LawItem) -> &'a str {
        self.get(&l.key, &l.default)
    }

    /// Toggle or step `item` (`stepValue`) and save; false when the row cannot move.
    pub fn step(&mut self, item: &str, dir: i32, coarse: bool) -> bool {
        let Some(l) = law(item) else { return false };
        let Some(next) = step_value(l, self.raw(l), dir, coarse) else { return false };
        self.set(&l.key, next);
        self.save();
        crate::land_view::follow_step(self, item);
        true
    }
}

impl SettingsState for Store {
    fn label(&self, item: &str) -> String {
        law(item).map_or_else(|| item.to_string(), |l| l.label.clone())
    }

    fn widget(&self, item: &str) -> Widget {
        let Some(l) = law(item) else { return Widget::Blocked("not available here".into()) };
        let raw = self.raw(l);
        match l.kind.as_str() {
            "switch" => Widget::Switch(is_on(raw)),
            "enum" | "number" => Widget::Step(format_value(l, raw)),
            "colour" | "text" => Widget::Edit(format_value(l, raw)),
            "open" => Widget::Open("Open".into()),
            // enhancedMenu.js: a blocked row reads formatValue's readout; the reason is the help's
            _ if l.readout.is_empty() => Widget::Blocked("not here".into()),
            _ => Widget::Blocked(l.readout.clone()),
        }
    }

    fn help(&self, item: &str) -> String {
        let Some(l) = law(item) else { return String::new() };
        match (l.kind.as_str(), l.help.is_empty()) {
            ("blocked", true) => l.blocked.clone(),
            ("blocked", false) => format!("{} {}", l.help, l.blocked),
            _ => l.help.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_ui::settingsmap::CATEGORIES;

    #[test]
    fn every_row_of_the_map_has_its_law() {
        for tab in CATEGORIES {
            for s in tab.sections {
                for item in s.items {
                    assert!(law(item).is_some(), "{item} has no law");
                }
            }
        }
    }

    #[test]
    fn values_are_worded_and_stepped_as_the_js_does() {
        let fov = law("Video/FieldOfView").unwrap();
        assert_eq!(format_value(fov, "65"), "65 deg");
        assert_eq!(step_value(fov, "65", 1, false).as_deref(), Some("70"));
        assert_eq!(step_value(fov, "118", 1, false).as_deref(), Some("120"), "clamped to the law's max");
        assert_eq!(step_value(fov, "65", -1, true).as_deref(), Some("60"));
        let q = law("Video/QualityLevel").unwrap();
        assert_eq!(format_value(q, "4"), "Beautiful");
        assert_eq!(step_value(q, "5", 1, false).as_deref(), Some("0"), "an enum wraps");
        let light = law("Spells/EnableSpellLighting").unwrap();
        assert_eq!(format_value(light, "True"), "On");
        assert_eq!(step_value(light, "True", 1, false).as_deref(), Some("False"));
        assert_eq!(law("Video/VSync").unwrap().kind, "blocked", "the JS's law: not operable here");
        let store = Store::default();
        assert_eq!(
            store.widget("Video/VSync"),
            Widget::Blocked("always".into()),
            "formatValue's readout, not the reason"
        );
        assert!(store.help("Video/VSync").ends_with("the browser always waits for the screen refresh"));
        assert_eq!(store.label("port:showFps"), "FPS counter", "enhancedMenu.js's own copy");
        assert!(!Store::default().step("feat:blood", 1, false), "a choice pref is never stepped as a switch");
    }

    #[test]
    fn a_step_is_saved_and_read_back() {
        let dir = std::env::temp_dir().join(format!("dfo-store-{}", std::process::id()));
        let mut s = Store::open(Some(&dir));
        assert!(s.step("Video/FieldOfView", 1, false));
        assert!(!s.step("port:graphicsBackend", 1, false), "an open row does not step");
        let back = Store::open(Some(&dir));
        assert_eq!(back.widget("Video/FieldOfView"), Widget::Step("70 deg".into()));
        std::fs::remove_dir_all(&dir).ok();
    }
}
