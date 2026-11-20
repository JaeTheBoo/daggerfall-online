//! The questlines' law (`qlLaw.js`): the stamp, the bindings a sheet names read over the machine's own state, the
//! latch, the outcome settled, and the tier.

use serde_json::Value;

use super::sheets::{Outcome, Sheet};
use super::state::{safe_int, QlState};
use crate::quest::{Globals, Quest};
use crate::World;

/// What a binding reads beyond the quest: the player's pack (`probe.carries`), the global variables, and whether the
/// quest's end is being told now (`ending`).
pub struct Probe<'a> {
    /// The world (`carriesQuestItem`).
    pub world: &'a dyn World,
    /// The machine's global variables.
    pub globals: &'a Globals,
    /// The quest's end is being told now.
    pub ending: bool,
}

/// `symName`: a symbol as the script spells it or by its inner name, read as the inner one.
pub fn sym_name(s: &str) -> String {
    s.trim_matches('_').to_string()
}

/// `isEnding`: ended, or in its `end quest` grace.
pub fn is_ending(q: &Quest) -> bool {
    q.complete || q.ticks_to_end > 0
}

fn task_value(q: &Quest, name: &str, globals: &Globals) -> bool {
    q.task(&sym_name(name)).is_some_and(|t| {
        if t.global_var_link != -1 {
            globals.get(&t.global_var_link).copied().unwrap_or(false)
        } else {
            t.triggered
        }
    })
}

/// `holds`: whether binding `b` holds for the quest now. An unknown binding is false.
pub fn holds(q: &Quest, b: &Value, p: &Probe) -> bool {
    let Some(o) = b.as_object() else {
        return false;
    };
    if let Some(all) = o.get("all").and_then(Value::as_array) {
        return !all.is_empty() && all.iter().all(|x| holds(q, x, p));
    }
    if let Some(any) = o.get("any").and_then(Value::as_array) {
        return any.iter().any(|x| holds(q, x, p));
    }
    if let Some(not) = o.get("not").filter(|v| truthy(v)) {
        return !holds(q, not, p);
    }
    let is_true = |k: &str| o.get(k) == Some(&Value::Bool(true));
    if is_true("started") {
        return true;
    }
    if is_true("ended") {
        return is_ending(q) || p.ending;
    }
    if is_true("success") {
        return q.success;
    }
    let name = |k: &str| o.get(k).filter(|v| !v.is_null()).map(js_string);
    if let Some(t) = name("task") {
        return task_value(q, &t, p.globals);
    }
    if let Some(i) = name("item") {
        return q.resource(&sym_name(&i)).is_some_and(|r| {
            r.item().is_some() && p.world.carries_quest_item(q.uid, &r.symbol.name)
        });
    }
    if let Some(c) = name("clock") {
        return q
            .resource(&sym_name(&c))
            .and_then(|r| r.clock())
            .is_some_and(|c| c.enabled && !c.finished);
    }
    if let Some(c) = name("clockDone") {
        return q
            .resource(&sym_name(&c))
            .and_then(|r| r.clock())
            .is_some_and(|c| c.finished);
    }
    if let Some(s) = o.get("step").filter(|v| !v.is_null()) {
        return q.log.iter().any(|e| Some(i64::from(e.step)) == s.as_i64());
    }
    if let Some(g) = o.get("global").filter(|v| !v.is_null()) {
        return g
            .as_i64()
            .and_then(|id| p.globals.get(&(id as i32)).copied())
            .unwrap_or(false);
    }
    if let Some(f) = name("foeDead") {
        return q
            .resource(&sym_name(&f))
            .and_then(|r| r.foe())
            .is_some_and(|f| f.kill_count >= f.spawn_count.max(1));
    }
    if let Some(a) = name("act") {
        let n = safe_int(o.get("n")).unwrap_or(0).max(1);
        return q
            .ql
            .as_ref()
            .and_then(|s| s.acts.get(&a))
            .copied()
            .unwrap_or(0)
            >= n;
    }
    if let Some(c) = o.get("choice").and_then(Value::as_object) {
        let (Some(branch), Some(is)) = (c.get("branch"), c.get("is")) else {
            return false;
        };
        return q
            .ql
            .as_ref()
            .and_then(|s| s.choices.get(&js_string(branch)))
            .is_some_and(|v| Some(v.as_str()) == is.as_str());
    }
    false
}

fn truthy(v: &Value) -> bool {
    !matches!(v, Value::Null | Value::Bool(false))
        && v.as_f64() != Some(0.0)
        && v.as_str() != Some("")
}

fn js_string(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

const ALWAYS: &str = r#"{"started":true}"#;
fn always() -> Value {
    serde_json::from_str(ALWAYS).unwrap_or(Value::Null)
}

fn unmended(st: Option<&QlState>, reread: Option<&String>) -> bool {
    reread.is_some_and(|m| !st.is_some_and(|s| s.reread.contains(m)))
}

/// An objective as the player sees it now (`readObjectives`' row).
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct ObjectiveRow {
    /// Its id.
    pub id: String,
    /// The sheet's words.
    pub text: String,
    /// `hidden`, `open`, `done` or `failed`.
    pub state: &'static str,
    /// Optional.
    pub optional: bool,
    /// Its group.
    pub group: Value,
    /// Its `any`.
    pub any: Value,
    /// Its mark's inner symbol name.
    pub mark: Option<String>,
}

/// `readObjectives`: the objectives in the sheet's order, each read from the latch and the state now.
pub fn read_objectives(q: &Quest, sheet: &Sheet, p: &Probe) -> Vec<ObjectiveRow> {
    let st = q.ql.as_ref();
    let latched = |list: Option<&Vec<String>>, o: &super::sheets::Objective| {
        list.is_some_and(|l| l.contains(&o.id)) && !unmended(st, o.reread.as_ref())
    };
    sheet
        .objectives
        .iter()
        .map(|o| {
            let done = latched(st.map(|s| &s.done), o) || holds(q, &o.done, p);
            let failed = !done
                && (latched(st.map(|s| &s.failed), o)
                    || o.fail.as_ref().is_some_and(|f| holds(q, f, p)));
            let open = done
                || failed
                || latched(st.map(|s| &s.opened), o)
                || holds(q, o.open.as_ref().unwrap_or(&always()), p);
            ObjectiveRow {
                id: o.id.clone(),
                text: o.text.clone(),
                state: if done {
                    "done"
                } else if failed {
                    "failed"
                } else if open {
                    "open"
                } else {
                    "hidden"
                },
                optional: o.optional,
                group: o.group.clone().unwrap_or(Value::Null),
                any: o.any.clone().unwrap_or(Value::Null),
                mark: o.mark.as_deref().map(sym_name),
            }
        })
        .collect()
}

/// `outcomeNow`: the first outcome whose binding holds now.
pub fn outcome_now<'s>(q: &Quest, sheet: &'s Sheet, p: &Probe) -> Option<&'s Outcome> {
    sheet.outcomes.iter().find(|o| holds(q, &o.on, p))
}

/// `fallbackOutcome`: a success's own fallback (`success`, else `done`), a failure's `failed` or first failure.
pub fn fallback_outcome(success: bool, sheet: &Sheet) -> Option<&Outcome> {
    if success {
        let id = sheet.success.as_deref().unwrap_or("done");
        return sheet.outcomes.iter().find(|o| o.id == id && !o.failure);
    }
    sheet
        .outcomes
        .iter()
        .find(|o| o.id == "failed")
        .or_else(|| sheet.outcomes.iter().find(|o| o.failure))
}

fn is_catch_all(o: &Outcome) -> bool {
    o.on.as_object()
        .is_some_and(|m| m.len() == 1 && m.get("ended") == Some(&Value::Bool(true)))
}

/// What moved at one look (`observe`'s answer).
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize)]
pub struct Moved {
    /// Objectives done now.
    pub done: Vec<String>,
    /// Objectives failed now.
    pub failed: Vec<String>,
    /// Branches chosen now: (branch, choice).
    pub chose: Vec<(String, String)>,
    /// The outcome settled now.
    pub outcome: Option<String>,
}

impl Moved {
    /// Nothing moved.
    pub fn is_empty(&self) -> bool {
        self.done.is_empty()
            && self.failed.is_empty()
            && self.chose.is_empty()
            && self.outcome.is_none()
    }
}

/// `observe`: the latch - objectives opened, done and failed, each branch's first choice, and (`settle`) the outcome
/// written into the quest's state. An unstamped quest is never written.
pub fn observe(q: &mut Quest, sheet: &Sheet, p: &Probe, settle: bool, ending: bool) -> Moved {
    let p = Probe {
        world: p.world,
        globals: p.globals,
        ending: p.ending || ending,
    };
    let mut moved = Moved::default();
    let Some(mut st) = q.ql.take() else {
        return moved;
    };
    let mut mends: Vec<String> = Vec::new();
    for o in &sheet.objectives {
        if !unmended(Some(&st), o.reread.as_ref()) {
            continue;
        }
        if let Some(m) = &o.reread {
            if !mends.contains(m) {
                mends.push(m.clone());
            }
        }
        st.done.retain(|x| *x != o.id);
        st.opened.retain(|x| *x != o.id);
        st.failed.retain(|x| *x != o.id);
    }
    st.reread.extend(mends);
    q.ql = Some(st);
    let pick: Vec<(String, String)> = sheet
        .branches
        .iter()
        .filter(|b| !q.ql.as_ref().is_some_and(|s| s.choices.contains_key(&b.id)))
        .filter_map(|b| {
            let c = b
                .choices
                .iter()
                .find(|c| task_value(q, &c.sets, p.globals))?;
            Some((b.id.clone(), c.id.clone()))
        })
        .collect();
    let Some(mut st) = q.ql.take() else {
        return moved;
    };
    for (b, c) in pick {
        st.choices.insert(b.clone(), c.clone());
        moved.chose.push((b, c));
    }
    q.ql = Some(st);
    // the choices are latched before the objectives are read: a `choice` binding reads them
    let mut opens2 = Vec::new();
    let mut verdicts2 = Vec::new();
    for o in &sheet.objectives {
        opens2.push(holds(q, o.open.as_ref().unwrap_or(&always()), &p));
        let done = holds(q, &o.done, &p);
        let fail = !done && o.fail.as_ref().is_some_and(|f| holds(q, f, &p));
        verdicts2.push((done, fail));
    }
    let Some(mut st) = q.ql.take() else {
        return moved;
    };
    for (i, o) in sheet.objectives.iter().enumerate() {
        if !st.opened.contains(&o.id) && opens2[i] {
            st.opened.push(o.id.clone());
        }
        if st.done.contains(&o.id) {
            continue;
        }
        let (done, fail) = verdicts2[i];
        if done {
            st.done.push(o.id.clone());
            st.failed.retain(|x| *x != o.id);
            moved.done.push(o.id.clone());
        } else if fail && !st.failed.contains(&o.id) {
            st.failed.push(o.id.clone());
            moved.failed.push(o.id.clone());
        }
    }
    let unsettled = st.outcome.is_none();
    q.ql = Some(st);
    if settle && unsettled {
        let mut o = outcome_now(q, sheet, &p);
        if o.is_some_and(|o| o.failure && q.success && is_catch_all(o)) {
            o = fallback_outcome(true, sheet).or(o);
        }
        if o.is_none() && (ending || is_ending(q)) {
            o = fallback_outcome(q.success, sheet);
        }
        if let (Some(o), Some(st)) = (o, q.ql.as_mut()) {
            st.outcome = Some(o.id.clone());
            moved.outcome = Some(o.id.clone());
        }
    }
    moved
}

/// `outcomeOf`: the latched outcome's row in the sheet.
pub fn outcome_of<'s>(q: &Quest, sheet: &'s Sheet) -> Option<&'s Outcome> {
    let id = q.ql.as_ref()?.outcome.as_ref()?;
    sheet.outcomes.iter().find(|o| &o.id == id)
}

/// `rankTier`.
pub fn rank_tier(rank: i64) -> i64 {
    match rank {
        r if r >= 6 => 4,
        r if r >= 4 => 3,
        r if r >= 2 => 2,
        _ => 1,
    }
}

/// `reputationTier`.
pub fn reputation_tier(rep: i64) -> i64 {
    match rep {
        r if r >= 60 => 4,
        r if r >= 40 => 3,
        r if r >= 20 => 2,
        _ => 1,
    }
}

/// `levelTier`.
pub fn level_tier(level: i64) -> i64 {
    match level {
        l if l >= 21 => 4,
        l if l >= 14 => 3,
        l if l >= 7 => 2,
        _ => 1,
    }
}

/// `questTierOf`: the sheet's own tier, else the list row's minReq (a reputation from 10, a rank under it - a social
/// row's is the level), else the level band.
pub fn quest_tier_of(
    min_req: Option<i64>,
    level: i64,
    social: bool,
    sheet_tier: Option<i64>,
) -> i64 {
    if let Some(t) = sheet_tier.filter(|t| (1..=4).contains(t)) {
        return t;
    }
    match min_req {
        Some(m) if m >= 10 => reputation_tier(m),
        Some(m) if m >= 0 && !social => rank_tier(m),
        _ => level_tier(level.max(1)),
    }
}
