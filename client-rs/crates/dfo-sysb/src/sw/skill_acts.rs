//! The hall's training as the window asks it: src/systems/skillActs.js (`hallKey`, `hallKeyOf`, `trainWhy`), and the
//! pure halves of src/systems/serviceAsk.js (`lineBox`, `paidOf`) and src/systems/trainAct.js (the session a yes applies, the boxes it says).
//!
//! The judge's rules in these files (`trainRule`, `raiseRule`, `lessonRule`, `trainPrice` under Refined Training,
//! `hallSeatRefusal`, the asks' async wiring) are the realm's: not ported here (see the crate's report).
//!
//! Full paths of the JS this module ports (in part): `src/systems/serviceAsk.js`.

use dfo_society::guild_service_actions::{
    too_skilled_to_train, training_too_soon, TRAINING_FATIGUE_LOSS, TRAINING_HOURS, TRAINING_TOO_SKILLED_ID,
    TRAINING_TOO_SOON_ID, TRAIN_SKILL_ID,
};
use dfo_society::guild_services::{TEMPLE_TRAINING_SKILLS, TRAINING_SKILLS};
use serde_json::{json, Value};

/// src/systems/roleplayRealism/rrRealism.js RR_INTENSIVE_DAYS: an intensive session's days.
pub const RR_INTENSIVE_DAYS: f64 = 4.0;

fn temple_list(g: &str) -> Option<&'static [i64]> {
    TEMPLE_TRAINING_SKILLS.iter().find(|(k, _)| *k == g).map(|(_, l)| *l)
}

fn guild_list(g: &str) -> Option<&'static [i64]> {
    TRAINING_SKILLS.iter().find(|(k, _)| *k == g).map(|(_, l)| *l)
}

/// `hallKey`: a divine's name for a temple, a guild's for a guild.
pub fn hall_key(v: &Value) -> bool {
    v.as_str().is_some_and(|g| temple_list(g).is_some() || guild_list(g).is_some())
}

/// `hallKeyOf`: the hall's key of a guild record: its divine's name for a temple, else its name.
pub fn hall_key_of(guild: &Value) -> String {
    let divine = &guild["divine"];
    if crate::js::truthy(Some(divine)) {
        return crate::js::value_to_string(divine);
    }
    match &guild["name"] {
        Value::Null => String::new(),
        n => crate::js::value_to_string(n),
    }
}

/// Why a hall will not train now (`trainWhy`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrainWhy {
    /// A skill the hall does not train (or no hall).
    Skill,
    /// A guild's hall, and the player not in the guild.
    Member,
    /// Past training's cap.
    Skilled,
    /// Inside the twelve hours.
    Soon,
}

impl TrainWhy {
    /// The JS's word.
    pub fn word(self) -> &'static str {
        match self {
            TrainWhy::Skill => "skill",
            TrainWhy::Member => "member",
            TrainWhy::Skilled => "skilled",
            TrainWhy::Soon => "soon",
        }
    }
}

/// `trainWhy`: why hall `g` would not train skill `k` now, or None. `member` is the host's read of the guild's
/// membership (guilds.js `isMember(membershipOf(...))`), `permanent` the skill's permanent value, `last` the
/// character's `timeOfLastSkillTraining`, `minutes` its clock.
pub fn train_why(g: &Value, k: f64, member: bool, permanent: f64, last: Option<f64>, minutes: f64) -> Option<TrainWhy> {
    let Some(key) = g.as_str().filter(|_| hall_key(g)) else { return Some(TrainWhy::Skill) };
    let temple = temple_list(key);
    let list = temple.or_else(|| guild_list(key)).unwrap_or(&[]);
    if !list.iter().any(|&s| s as f64 == k) {
        return Some(TrainWhy::Skill);
    }
    if temple.is_none() && !member {
        return Some(TrainWhy::Member);
    }
    if too_skilled_to_train(permanent) {
        return Some(TrainWhy::Skilled);
    }
    if training_too_soon(last, minutes) {
        return Some(TrainWhy::Soon);
    }
    None
}

/// `lineBox`: a box of one centred line.
pub fn line_box(text: &str) -> Value {
    json!({ "rows": [{ "text": text, "center": true }] })
}

/// `paidOf`: the gold an answer paid, as the home moved it (its half's change, coin and paper).
pub fn paid_of(out: &Value) -> f64 {
    let g = &out["half"]["gold"];
    let zero = json!(0);
    let part = |k: &str| g.get(k).filter(|v| !v.is_null()).unwrap_or(&zero);
    let (c, p) = (part("c"), part("p"));
    // JS `+`: a string on either side joins the two as text
    if c.is_string() || p.is_string() {
        let joined = crate::js::value_to_string(c) + &crate::js::value_to_string(p);
        return -crate::js::string_to_number(&joined);
    }
    -(crate::js::to_number(Some(c)) + crate::js::to_number(Some(p)))
}

/// The session a yes applies (src/systems/trainAct.js): the skill, no tally, the hours (and an intensive session's days), the
/// fatigue, and the text's record.
pub fn train_session(k: f64, intensive: bool) -> Value {
    let days = if intensive { RR_INTENSIVE_DAYS * 24.0 * 60.0 } else { 0.0 };
    json!({
        "skill": crate::js::number(k), "tally": 0, "advanceMinutes": crate::js::number(TRAINING_HOURS * 60.0 + days),
        "fatigueLoss": crate::js::number(TRAINING_FATIGUE_LOSS), "textId": TRAIN_SKILL_ID,
    })
}

/// The record ids src/systems/trainAct.js's answer shows: on a yes the trainer's (after an intensive session's own lines, which
/// the host adds); a no inside the held wait the too-soon record; else the realm's own words (None here).
pub fn train_answer_record(ok: bool, held_wait: bool) -> Option<i64> {
    if ok {
        Some(TRAIN_SKILL_ID)
    } else if held_wait {
        Some(TRAINING_TOO_SOON_ID)
    } else {
        None
    }
}

/// The record a window shows before asking (src/systems/trainAct.js `trainThroughHome`): too soon, too skilled, or none.
pub fn train_refusal_record(why: Option<TrainWhy>) -> Option<i64> {
    match why {
        Some(TrainWhy::Soon) => Some(TRAINING_TOO_SOON_ID),
        Some(TrainWhy::Skilled) => Some(TRAINING_TOO_SKILLED_ID),
        _ => None,
    }
}
