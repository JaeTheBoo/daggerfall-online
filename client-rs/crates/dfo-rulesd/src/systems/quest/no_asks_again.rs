//! `src/systems/quest/noAsksAgain.js`: a No that leads nowhere asks again on the next click (a departure from DFU,
//! whose Prompt asks once). Three kinds of No qualify, read off the parsed quest's own structures: an inert variable,
//! a No whose every action clears the asking task, and a No that only hands back what the asking took. The asking task
//! must start on a click alone and be named by nothing else.
//!
//! The verdicts are read here; the re-arm is the machine's (`Task::clear` is dfo-quest's own), so [`ask_again`]
//! answers the plan the machine applies.

use std::collections::HashSet;

use dfo_quest::action::{Action, Kind};
use dfo_quest::questlines::sheets::sheet_for;
use dfo_quest::questlines::state::QL_STAMP;
use dfo_quest::quest::{Quest, Task, TaskType};
use dfo_quest::text::Symbol;
use serde_json::Value;

/// The triggers that read a player's click.
pub const CLICK_TRIGGERS: [&str; 4] = ["ClickedNpc", "ClickedItem", "ClickedFoe", "TotingItemAndClickedNpc"];

fn inner(s: &str) -> String {
    Symbol::new(s).name
}

/// `namesOf`: every symbol name an action keeps (its saved symbols), and a `when`'s tasks.
pub fn names_of(action: &Action) -> Vec<String> {
    fn walk(v: &Value, out: &mut Vec<String>) {
        match v {
            // A symbol saves as `{ "original": ... }` alone.
            Value::Object(o) if o.len() == 1 && o.get("original").is_some_and(Value::is_string) => {
                let name = inner(o["original"].as_str().unwrap_or(""));
                if !name.is_empty() {
                    out.push(name);
                }
            }
            Value::Object(o) => o.values().for_each(|x| walk(x, out)),
            Value::Array(a) => a.iter().for_each(|x| walk(x, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    if let Kind::WhenTask(w) = &action.kind {
        out.extend(w.evaluations.iter().map(|e| inner(&e.task)));
    } else {
        walk(&action.save_data(), &mut out);
    }
    out
}

/// How many times the quest names a task: a resource of that name, an `until _x_ performed:`, every action's names.
fn times_named(q: &Quest, name: &str) -> usize {
    let mut n = q.resources.iter().filter(|r| r.symbol.name == name).count();
    for t in &q.tasks {
        if t.kind == TaskType::PersistUntil && t.target.as_ref().is_some_and(|s| s.name == name) {
            n += 1;
        }
        n += t.actions.iter().flat_map(names_of).filter(|x| x == name).count();
    }
    n
}

fn no_task<'a>(q: &'a Quest, prompt: &Action) -> Option<&'a Task> {
    match &prompt.kind {
        Kind::Prompt(p) => q.task(&p.no_task_symbol.name),
        _ => None,
    }
}

/// `inertNo`: the prompt's No when it is a plain variable with no actions that nothing but this prompt names.
pub fn inert_no<'a>(q: &'a Quest, prompt: &Action) -> Option<&'a Task> {
    let no = no_task(q, prompt)?;
    (no.kind == TaskType::Variable && no.actions.is_empty() && times_named(q, &no.symbol.name) == 1).then_some(no)
}

fn is_standard_no<'a>(q: &'a Quest, task: &Task, prompt: &Action) -> Option<&'a Task> {
    let no = no_task(q, prompt)?;
    (no.symbol.name != task.symbol.name && no.kind == TaskType::Standard && no.pending_lines.is_empty()).then_some(no)
}

/// `clearingNo`: the prompt's No when its every action (one at least) clears the asking task alone, and nothing but
/// the prompt names it.
pub fn clearing_no<'a>(q: &'a Quest, task: &Task, prompt: &Action) -> Option<&'a Task> {
    let no = is_standard_no(q, task, prompt)?;
    let clears_asking = |a: &Action| match &a.kind {
        Kind::ClearTask(c) => {
            !c.task_symbols.is_empty() && c.task_symbols.iter().all(|s| s.name == task.symbol.name)
        }
        _ => false,
    };
    (!no.actions.is_empty() && no.actions.iter().all(clears_asking) && times_named(q, &no.symbol.name) == 1)
        .then_some(no)
}

/// `sheetReadTasks`: the tasks a stamped quest's questlines sheet reads (choices' `sets`, the objectives' and
/// outcomes' bound tasks), by inner name.
pub fn sheet_read_tasks(q: &Quest) -> HashSet<String> {
    let mut out = HashSet::new();
    if q.ql.as_ref().is_none_or(|s| s.stamp != QL_STAMP) {
        return out;
    }
    let Some(sheet) = sheet_for(&q.name) else { return out };
    fn walk(b: &Value, out: &mut HashSet<String>) {
        let Value::Object(o) = b else { return };
        for k in ["all", "any"] {
            if let Some(Value::Array(a)) = o.get(k) {
                a.iter().for_each(|x| walk(x, out));
            }
        }
        if let Some(n) = o.get("not") {
            walk(n, out);
        }
        match o.get("task") {
            None | Some(Value::Null) => {}
            Some(Value::String(s)) => {
                out.insert(inner(s));
            }
            Some(other) => {
                out.insert(inner(&crate::js::number_to_string(other.as_f64().unwrap_or(f64::NAN))));
            }
        }
    }
    for o in &sheet.objectives {
        o.open.iter().for_each(|b| walk(b, &mut out));
        walk(&o.done, &mut out);
        o.fail.iter().for_each(|b| walk(b, &mut out));
    }
    for o in &sheet.outcomes {
        walk(&o.on, &mut out);
    }
    for b in &sheet.branches {
        for c in &b.choices {
            if !c.sets.is_empty() {
                out.insert(inner(&c.sets));
            }
        }
    }
    out
}

/// `givesBackNo`: the prompt's No when its every action is a `get item` of an item the asking task totes, nothing the
/// sheet reads, and nothing but the prompt names it.
pub fn gives_back_no<'a>(q: &'a Quest, task: &Task, prompt: &Action) -> Option<&'a Task> {
    let no = is_standard_no(q, task, prompt)?;
    if no.actions.is_empty() {
        return None;
    }
    let toted: Vec<&str> = task
        .actions
        .iter()
        .filter_map(|a| match &a.kind {
            Kind::TotingItemAndClickedNpc(t) => Some(t.item_symbol.name.as_str()),
            _ => None,
        })
        .collect();
    let gives = |a: &Action| matches!(&a.kind, Kind::GetItem(g) if toted.contains(&g.item_symbol.name.as_str()));
    if !no.actions.iter().all(gives) || sheet_read_tasks(q).contains(&no.symbol.name) {
        return None;
    }
    (times_named(q, &no.symbol.name) == 1).then_some(no)
}

/// `asksOnAClick`: a plain `_x_ task:` whose every trigger (one at least) is a click, named `named` times elsewhere.
pub fn asks_on_a_click(q: &Quest, task: &Task, named: usize) -> bool {
    if task.kind != TaskType::Standard {
        return false;
    }
    let mut triggers = task.actions.iter().filter(|a| a.is_trigger_condition()).peekable();
    if triggers.peek().is_none() || !triggers.all(|a| CLICK_TRIGGERS.contains(&a.type_name())) {
        return false;
    }
    times_named(q, &task.symbol.name) == named
}

/// The law's verdict on one prompt: its No task's name, and which kind of No it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Verdict {
    pub no: String,
    pub clears: bool,
    pub gives: bool,
}

/// `lawFor`: the verdict on a prompt of a task, or `None`.
pub fn law_for(q: &Quest, task: &Task, prompt: &Action) -> Option<Verdict> {
    let on_click = asks_on_a_click(q, task, 0);
    let inert = if on_click { inert_no(q, prompt) } else { None };
    if let Some(no) = inert {
        return Some(Verdict { no: no.symbol.name.clone(), clears: false, gives: false });
    }
    if let Some(no) = clearing_no(q, task, prompt) {
        let named: usize = no
            .actions
            .iter()
            .map(|a| match &a.kind {
                Kind::ClearTask(c) => c.task_symbols.len(),
                _ => 0,
            })
            .sum();
        if asks_on_a_click(q, task, named) {
            return Some(Verdict { no: no.symbol.name.clone(), clears: true, gives: false });
        }
    }
    if on_click {
        if let Some(no) = gives_back_no(q, task, prompt) {
            return Some(Verdict { no: no.symbol.name.clone(), clears: false, gives: true });
        }
    }
    None
}

/// `promptsThatAskAgain`: (task name, the prompt's action index, its verdict) for every prompt the law re-arms.
pub fn prompts_that_ask_again(q: &Quest) -> Vec<(String, usize, Verdict)> {
    let mut out = Vec::new();
    for t in &q.tasks {
        for (i, a) in t.actions.iter().enumerate() {
            if matches!(a.kind, Kind::Prompt(_)) {
                if let Some(v) = law_for(q, t, a) {
                    out.push((t.symbol.name.clone(), i, v));
                }
            }
        }
    }
    out
}

/// One re-arm the machine applies, in order: clear the asking task (unless its No cleared it), make the prompt
/// incomplete, clear the No.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rearm {
    pub task: String,
    pub prompt: usize,
    pub no: String,
    pub clear_task: bool,
}

/// `askAgain`'s plan: every completed prompt answered No that leads nowhere. The pass reads the clears it has
/// planned so far, as the JS reads the ones it has made.
pub fn ask_again(q: &Quest) -> Vec<Rearm> {
    let mut cleared: HashSet<String> = HashSet::new();
    let mut out = Vec::new();
    for t in &q.tasks {
        for (i, prompt) in t.actions.iter().enumerate() {
            if !matches!(prompt.kind, Kind::Prompt(_)) || !prompt.is_complete {
                continue;
            }
            let Some(law) = law_for(q, t, prompt) else { continue };
            let set = |name: &str| !cleared.contains(name) && q.task(name).is_some_and(|t| t.triggered);
            let task_set = set(&t.symbol.name);
            let clear_task = !law.clears;
            if law.clears {
                if !set(&law.no) || task_set {
                    continue;
                }
            } else {
                if !task_set || !set(&law.no) {
                    continue;
                }
                if law.gives && !q.task(&law.no).is_some_and(|n| n.actions.iter().all(|a| a.is_complete)) {
                    continue;
                }
                cleared.insert(t.symbol.name.clone());
            }
            cleared.insert(law.no.clone());
            out.push(Rearm { task: t.symbol.name.clone(), prompt: i, no: law.no, clear_task });
        }
    }
    out
}
