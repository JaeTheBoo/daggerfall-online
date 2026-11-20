//! Mentor Mode's words (`src/systems/mentorText.js`): the status lines, the HUD tile, the tip card and the party note
//! a mentor and a pupil read.

use serde_json::Value;

use crate::js::{round, t, truthy, Arg};
use dfo_sheet::mentor::MENTOR_PUPIL_TALLY;

/// A share as the percent the words print (1 where it is no finite number).
fn pct(k: Option<f64>) -> f64 {
    round(k.filter(|k| k.is_finite()).unwrap_or(1.0) * 100.0)
}

/// A JSON value as a message argument (a number stays one).
fn arg(v: Option<&Value>) -> Arg {
    match v {
        Some(Value::Number(n)) => Arg::Num(n.as_f64().unwrap_or(f64::NAN)),
        Some(Value::String(s)) => Arg::Str(s.clone()),
        Some(Value::Null) => Arg::Str("null".into()),
        Some(Value::Bool(b)) => Arg::Str(b.to_string()),
        Some(other) => Arg::Str(crate::js::js_string(other)),
        None => Arg::Str("undefined".into()),
    }
}

/// `pupilBonusPct()`.
pub fn pupil_bonus_pct() -> f64 {
    round((MENTOR_PUPIL_TALLY - 1.0) * 100.0)
}

/// `levelShort(level)`.
pub fn level_short(level: Option<&Value>) -> String {
    t("Lv {level}", &[("level", arg(level))])
}

fn mentor(e: Option<&Value>) -> Option<&Value> {
    e.and_then(|e| e.get("_mentor")).filter(|m| truthy(m))
}
fn pupil(e: Option<&Value>) -> bool {
    e.and_then(|e| e.get("_pupil")).is_some_and(truthy)
}

/// `mentorStatusText(entity)`.
pub fn mentor_status_text(e: Option<&Value>) -> String {
    let Some(m) = mentor(e) else {
        return t("Not mentoring. Beside a party member far below your level, you fight closer to their level.", &[]);
    };
    t(
        "Mentoring: you fight as level {level} (really {real}). Your gear and powers act at {pct}%. Your real progress is kept.",
        &[
            ("level", arg(m.get("level"))),
            ("real", arg(m.get("realLevel"))),
            ("pct", Arg::Num(pct(m.get("powerScale").and_then(Value::as_f64)))),
        ],
    )
}

/// `pupilStatusText(entity)`.
pub fn pupil_status_text(e: Option<&Value>) -> Option<String> {
    pupil(e)
        .then(|| t("A mentor is beside you: your skills train {pct}% faster.", &[("pct", Arg::Num(pupil_bonus_pct()))]))
}

/// `mentorEndedText()`.
pub fn mentor_ended_text() -> String {
    t("Mentoring ended. Your real level, skills, attributes, gear and powers are back.", &[])
}

/// The HUD tile: `{ name, foot, pupil }`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tile {
    pub name: String,
    pub foot: String,
    pub pupil: bool,
}

/// `mentorHudTile(entity)`.
pub fn mentor_hud_tile(e: Option<&Value>) -> Option<Tile> {
    if let Some(m) = mentor(e) {
        return Some(Tile { name: t("Mentoring", &[]), foot: level_short(m.get("level")), pupil: false });
    }
    pupil(e).then(|| Tile {
        name: t("Mentored", &[]),
        foot: format!("+{}%", crate::js::num_str(pupil_bonus_pct())),
        pupil: true,
    })
}

/// `mentorTipCard(entity)`: `{ meta, lines }`.
pub fn mentor_tip_card(e: Option<&Value>) -> (String, Vec<String>) {
    let mut lines = Vec::new();
    if mentor(e).is_some() {
        lines.push(mentor_status_text(e));
    }
    if let Some(p) = pupil_status_text(e) {
        lines.push(p);
    }
    (t("Mentor Mode", &[]), lines)
}

/// `mentorPartyNote(entity)`.
pub fn mentor_party_note(e: Option<&Value>) -> Option<String> {
    if mentor(e).is_some() {
        return Some(mentor_status_text(e));
    }
    pupil_status_text(e)
}

/// `firmamentMentoringText(scale)`.
pub fn firmament_mentoring_text(scale: Option<f64>) -> String {
    t(
        "While you mentor a lower-level party, your combat stars act at {pct}%. Your crafting and trade stars act in full.",
        &[("pct", Arg::Num(pct(scale)))],
    )
}

/// `pathMentoringText(scale)`.
pub fn path_mentoring_text(scale: Option<f64>) -> String {
    t(
        "Your specialization. Its powers act at {pct}% while you mentor a lower-level party.",
        &[("pct", Arg::Num(pct(scale)))],
    )
}
