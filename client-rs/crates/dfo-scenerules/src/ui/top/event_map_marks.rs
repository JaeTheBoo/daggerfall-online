//! The map's raid marks (`src/ui/eventMapMarks.js`) and the fissures' (`src/ui/fissureMapMark.js`): a raid feed read
//! into marks, a relay's mark list read with every field bounded, and the key a redraw compares. Where a tip box lands
//! on screen (`placeTip`) is layout, the drawing thread's.

use std::collections::HashSet;

use dfo_events::raid::kinds::raid_kills_x;
use dfo_events::raid::parties::{raid_active, raid_type_name};
use serde_json::{json, Value};

use crate::js::{
    int_v, num_v, number, number_to_string, slice_units, str_or_empty, template_string, to_number, truthy,
};

pub const RAID_TIP_TITLE: &str = "Raiding Party";
pub const TIP_LINES_MAX: usize = 5;
pub const TIP_TEXT_MAX: usize = 80;

/// The box of map pixels a reader keeps marks inside: `x0 <= px < x0 + w`, likewise y.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MarkBox {
    pub x0: f64,
    pub y0: f64,
    pub w: f64,
    pub h: f64,
}

/// `clockText(minute)`: a day's minute as `HH:MM`.
pub fn clock_text(minute: f64) -> String {
    let m = ((minute.floor() % 1440.0) + 1440.0) % 1440.0;
    let pad = |x: f64| {
        let s = number_to_string(x);
        if s.len() < 2 {
            format!("0{s}")
        } else {
            s
        }
    };
    format!("{}:{}", pad((m / 60.0).floor()), pad(m % 60.0))
}

/// `raidPartyWord(type)`: the party's kind, capitalised ("Bandits").
pub fn raid_party_word(ty: f64) -> String {
    let w = raid_type_name(ty);
    let mut c = w.chars();
    c.next().map_or_else(String::new, |f| f.to_uppercase().collect::<String>() + c.as_str())
}

/// `raidKey(raid)`: its own key as the record holds it (a number stays a number), else `region:location:day` as the
/// JS template writes them.
fn raid_key_of(r: &Value) -> Value {
    match r.get("key") {
        None | Some(Value::Null) => Value::String(format!(
            "{}:{}:{}",
            template_string(r.get("regionIndex")),
            template_string(r.get("locationIndex")),
            template_string(r.get("startDay"))
        )),
        Some(k) => k.clone(),
    }
}

/// The relay's live count for a raid key (the key as `String(key)` writes it).
pub type RelayCount<'a> = &'a dyn Fn(&str) -> Option<Value>;

/// What `raidMapMarks` asks its host: a region's name, a minute in the player's own clock (None to say the game's),
/// and the relay's live count for a raid key (`{ n, tg }`).
pub struct RaidMarkHost<'a> {
    pub region_name: &'a dyn Fn(&Value) -> String,
    pub local_time: Option<&'a dyn Fn(f64) -> Option<String>>,
    pub relay: Option<RelayCount<'a>>,
}

/// `raidMapMarks(raids, nowMinutes, host)`: every active raid with a whole map pixel as a mark with its tip.
pub fn raid_map_marks(raids: &Value, now: f64, host: &RaidMarkHost) -> Vec<Value> {
    let mut out = Vec::new();
    for r in raids.as_array().into_iter().flatten() {
        if !truthy(Some(r)) {
            continue;
        }
        let at = |k: &str| to_number(r.get(k));
        if !raid_active(truthy(r.get("cleansed")), at("startMinute"), at("endMinute"), now) {
            continue;
        }
        let (Some(px), Some(py)) = (int_v(r.get("px")), int_v(r.get("py"))) else { continue };
        let town = match str_or_empty(r.get("locationName")) {
            s if s.is_empty() => "A town".to_string(),
            s => s,
        };
        let region = (host.region_name)(r.get("regionIndex").unwrap_or(&Value::Null));
        let ty = num_v(r.get("type")).unwrap_or(f64::NAN);
        let mut lines = vec![
            if region.is_empty() { town.clone() } else { format!("{town}, {region}") },
            format!("{} attacking", raid_party_word(ty)),
        ];
        let key = raid_key_of(r);
        let led = host.relay.and_then(|f| f(&crate::js::value_to_string(&key)));
        let led_int = |k: &str| led.as_ref().and_then(|l| int_v(l.get(k)));
        let x = raid_kills_x(r.get("kind").and_then(Value::as_str));
        let killed = led_int("n").unwrap_or_else(|| to_number(r.get("killed"))) * x;
        let target = led_int("tg").filter(|&g| g > 0.0).unwrap_or_else(|| to_number(r.get("attackAmount"))) * x;
        if killed > 0.0 && target > 0.0 {
            lines.push(format!(
                "{} of {} driven off",
                number_to_string(crate::js::min(killed, target)),
                number_to_string(target)
            ));
        }
        let local = host.local_time.and_then(|f| f(at("endMinute")));
        lines.push(match local {
            Some(l) if !l.is_empty() => format!("Withdraws at {l} your time"),
            _ => format!("Withdraws at {}", clock_text(at("endMinute"))),
        });
        out.push(json!({
            "key": key,
            "px": number(px),
            "py": number(py),
            "label": format!("{town} - under attack"),
            "tip": { "title": RAID_TIP_TITLE, "lines": lines },
        }));
    }
    out
}

/// `readTip(tip, { textMax, linesMax })`: a tip off the wire, its title and lines cut to size; None without a title.
pub fn read_tip(tip: Option<&Value>, text_max: usize, lines_max: usize) -> Option<Value> {
    let tip = tip.filter(|t| t.is_object())?;
    let title = slice_units(&str_or_empty(tip.get("title")), TIP_TEXT_MAX);
    if title.is_empty() {
        return None;
    }
    let lines: Vec<String> = tip
        .get("lines")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .take(lines_max)
        .map(|l| slice_units(&str_or_empty(Some(l)), text_max))
        .filter(|l| !l.is_empty())
        .collect();
    Some(json!({ "title": title, "lines": lines }))
}

/// `tipKey(tip)`: a tip as one comparable string.
pub fn tip_key(tip: Option<&Value>) -> String {
    match tip {
        Some(t) if !t.is_null() => {
            let lines: Vec<String> =
                t["lines"].as_array().into_iter().flatten().map(|l| l.as_str().unwrap_or("").to_string()).collect();
            format!("{}\n{}", t["title"].as_str().unwrap_or(""), lines.join("\n"))
        }
        _ => String::new(),
    }
}

/// `readRaidMarksIn(fn, box)`: a host's mark list read inside `box`, each bounded; anything not a list reads as none.
pub fn read_raid_marks_in(list: &Value, b: MarkBox) -> Vec<Value> {
    let mut out = Vec::new();
    for m in list.as_array().into_iter().flatten() {
        if !m.is_object() {
            continue;
        }
        let (Some(px), Some(py)) = (int_v(m.get("px")), int_v(m.get("py"))) else { continue };
        if px < b.x0 || py < b.y0 || px >= b.x0 + b.w || py >= b.y0 + b.h {
            continue;
        }
        let key = match m.get("key") {
            None | Some(Value::Null) => format!("{},{}", number_to_string(px), number_to_string(py)),
            Some(k) => crate::js::value_to_string(k),
        };
        out.push(json!({
            "key": key,
            "px": number(px),
            "py": number(py),
            "x": number(px + 0.5),
            "y": number(py + 0.5),
            "label": slice_units(&str_or_empty(m.get("label")), TIP_TEXT_MAX),
            "tip": read_tip(m.get("tip"), TIP_TEXT_MAX, TIP_LINES_MAX),
        }));
    }
    out
}

/// `raidMarksKey(marks)`: the read marks as one string, so a redraw happens only when one changed.
pub fn raid_marks_key(marks: &[Value]) -> String {
    marks
        .iter()
        .map(|m| {
            format!(
                "{}@{},{}|{}|{}",
                m["key"].as_str().unwrap_or(""),
                number_to_string(m["px"].as_f64().unwrap_or(f64::NAN)),
                number_to_string(m["py"].as_f64().unwrap_or(f64::NAN)),
                m["label"].as_str().unwrap_or(""),
                tip_key(m.get("tip"))
            )
        })
        .collect::<Vec<_>>()
        .join(";")
}

/// `readFissureMarksIn(fn, box)` (src/ui/fissureMapMark.js): the raid reader's marks, a fissure's heart flagged.
pub fn read_fissure_marks_in(list: &Value, b: MarkBox) -> Vec<Value> {
    let hearts: HashSet<String> = list
        .as_array()
        .into_iter()
        .flatten()
        .filter(|m| m.get("heart") == Some(&Value::Bool(true)))
        .map(|m| template_string(m.get("key")))
        .collect();
    read_raid_marks_in(list, b)
        .into_iter()
        .map(|mut m| {
            if hearts.contains(m["key"].as_str().unwrap_or("")) {
                if let Some(o) = m.as_object_mut() {
                    o.insert("heart".into(), Value::Bool(true));
                }
            }
            m
        })
        .collect()
}
