//! The raise through the character's home (src/systems/raiseAct.js): the page asks the `raise` act, the judge runs
//! DFU's pass on the server's uses, and the page shows what the answer moved in the pass's order. The act itself goes
//! through [`super::realm_acts`]; marking a skill raised and the level-up check are the sheet's.

use dfo_sheet::softcap::{milestone_at, Milestone, SKILL_SOFT_CAP};
use serde_json::Value;

/// One skill the told pass shows.
#[derive(Clone, Debug, PartialEq)]
pub struct Raised {
    pub id: usize,
    /// The milestone past 100 it reached, if any.
    pub milestone: Option<&'static Milestone>,
    /// A primary on exactly 100: its mastery.
    pub mastery: bool,
}

fn num(v: Option<&Value>) -> f64 {
    match v {
        None | Some(Value::Null) => 0.0,
        v => crate::js::to_number(v),
    }
}

/// `toldPass(before)(entity, ...)`: each skill that rose since `before`, in skill order, with its milestone past 100
/// or a primary's mastery on 100. The caller marks each raised, then asks the level-up.
pub fn told_pass(before: &[Value], now: &[Value], primary: &[f64]) -> Vec<Raised> {
    let mut out = Vec::new();
    for (i, v) in now.iter().enumerate() {
        let was = num(before.get(i));
        let now = num(Some(v));
        if !(now > was) {
            continue;
        }
        let milestone = if was >= SKILL_SOFT_CAP { milestone_at(now) } else { None };
        let mastery = milestone.is_none() && now == 100.0 && primary.contains(&(i as f64));
        out.push(Raised { id: i, milestone, mastery });
    }
    out
}

/// `notKept(why)`: the realm did not keep the ask (`offline`, or one of src/net/realm/actKinds.js `ACT_NOT_KEPT`).
pub fn not_kept(why: Option<&str>) -> bool {
    why.is_some_and(|w| w == "offline" || super::realm_acts::ACT_NOT_KEPT.contains(&w))
}

/// `raiseWaitLine(ms)`: the line for a raise the home's wait holds.
pub fn raise_wait_line(ms: f64) -> String {
    let m = (crate::js::max(0.0, ms) / 60_000.0).ceil();
    if m > 0.0 {
        format!(
            "Your skills can rise again in about {} {}. What you earned is kept.",
            crate::js::number_to_string(m),
            if m == 1.0 { "minute" } else { "minutes" }
        )
    } else {
        "Your skills can rise at your next rest. What you earned is kept.".into()
    }
}

/// What the page does with the raise's answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RaiseNext {
    /// A timeout, or an answer already taken: nothing yet.
    Wait,
    /// Kept: show the told pass.
    Present,
    /// The home's raise wait holds it: say [`raise_wait_line`].
    SayWait,
    /// Not kept: ask once more.
    AskAgain,
    /// Refused: silent.
    Silent,
}

/// `raiseThroughHome`'s `took(out)`: `ok` and `why` the act's answer; `again` whether one more ask is left.
pub fn raise_took(ok: bool, why: Option<&str>, again: bool) -> RaiseNext {
    if why == Some("timeout") {
        RaiseNext::Wait
    } else if ok {
        RaiseNext::Present
    } else if why == Some("soon") {
        RaiseNext::SayWait
    } else if again && not_kept(why) {
        RaiseNext::AskAgain
    } else {
        RaiseNext::Silent
    }
}
