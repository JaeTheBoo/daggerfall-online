//! Whether a clock is a deadline (`Clock.isDeadline`, clock.js): the script's reading of what the clock's end does,
//! a hand table for the clocks that reading cannot see, and the run-time half (a quest already a success).
//!
//! A deadline's end loses the quest, costs a standing or shuts a reward that waits on it not having run out.
//! Everything else is a delay. A clock a task started stops being a deadline once the quest is a success: its end is
//! the script closing the quest. Online the host gives a deadline its way home too (`quest_travel_seconds`'s `home`).

use std::collections::{BTreeSet, VecDeque};

use crate::action::{eval_terms, Action, Evaluation, Kind};
use crate::quest::{Globals, Quest, Task};
use crate::resource::Resource;
use crate::text::Symbol;

/// The clocks the reading calls delays but whose end is a penalty or a stated time limit, by quest.
pub const ONLINE_DEADLINES: &[(&str, &[&str])] = &[
    ("$CUREWER", &["huntstart"]),
    ("$CUREVAM", &["huntstart"]),
    ("U0C00Y00", &["escapetime"]),
    ("M0B11Y18", &["S.05"]),
    ("_BRISIEN", &["remindpc"]),
    ("N0B00Y17", &["time2"]),
    ("K0C30Y03", &["S.13"]),
    ("B0B81Y02", &["S.30"]),
    ("S0000011", &["S.01"]),
    ("O0B00Y12", &["S.01"]),
    ("K0C00Y07", &["2ransom"]),
    ("B0B71Y03", &["finddaughter"]),
    ("N0B20Y02", &["S.12"]),
];

/// What counts as the quest moving on: an end that leads to one of these is no loss.
const PROGRESS: [&str; 4] = ["GivePc", "TrainPc", "StartQuest", "GetItem"];

/// A quiet close: the quest ended, a kept item made the player's, the questor let go.
const QUIET_CLOSE: [&str; 3] = ["EndQuest", "MakePermanent", "DropAsQuestor"];

fn negated(op: &str) -> bool {
    matches!(op, "whenNot" | "andNot" | "orNot")
}

fn in_table(quest: &str, clock: &str) -> bool {
    ONLINE_DEADLINES
        .iter()
        .any(|(q, names)| *q == quest && names.contains(&clock))
}

/// A headless task's symbol is a number; it is the quest's start-up block.
fn is_start_up(name: &str) -> bool {
    !name.is_empty() && name.bytes().all(|b| b.is_ascii_digit())
}

fn evaluations(a: &Action) -> Option<&[Evaluation]> {
    match &a.kind {
        Kind::WhenTask(w) => Some(&w.evaluations),
        _ => None,
    }
}

/// `getTriggerValue` without its write-back: a task linked to a global variable reads the variable.
fn task_set(t: &Task, globals: &Globals) -> bool {
    if t.global_var_link != -1 {
        globals.get(&t.global_var_link).copied().unwrap_or(false)
    } else {
        t.triggered
    }
}

fn starts_clock(t: &Task, name: &str) -> bool {
    t.actions.iter().any(|a| {
        matches!(&a.kind, Kind::StartStopTimer(s) if s.is_start_timer && s.target_symbol.name == name)
    })
}

#[derive(Default)]
struct Reach {
    types: BTreeSet<&'static str>,
    lowers: bool,
    settles: bool,
}

/// What the task `name` leads to: its own actions, the tasks it starts, and (with `conditional`) the tasks a positive
/// `when` on a task reached so far sets off. `alone` follows a `when` only if what has been reached sets it off with
/// every other task clear; `live` counts what is set now as set too. A clock it starts is asked on its own.
fn reached(q: &Quest, name: &str, conditional: bool, alone: bool, live: Option<&Globals>) -> Reach {
    let mut seen: Vec<String> = vec![name.to_string()];
    let mut queue = VecDeque::from([name.to_string()]);
    let mut out = Reach::default();
    while let Some(n) = queue.pop_front() {
        for a in q.task(&n).map_or(&[][..], |t| &t.actions[..]) {
            if a.is_trigger_condition() {
                continue;
            }
            out.types.insert(a.type_name());
            match &a.kind {
                Kind::ChangeReputeWith(c) if c.amount < 0 => out.lowers = true,
                Kind::LegalRepute(c) if c.amount < 0 => out.lowers = true,
                Kind::GivePc(g) if g.is_nothing || (g.text_id == 0 && !g.silently) => {
                    out.settles = true
                }
                Kind::TrainPc(_) | Kind::StartQuest(_) => out.settles = true,
                Kind::StartTask(s) => {
                    let next = &s.task_symbol.name;
                    if !next.is_empty() && !seen.contains(next) {
                        seen.push(next.clone());
                        queue.push_back(next.clone());
                    }
                }
                _ => {}
            }
        }
        if !conditional {
            continue;
        }
        for t in &q.tasks {
            let tn = &t.symbol.name;
            if seen.contains(tn) {
                continue;
            }
            let reader = t.actions.iter().find_map(|a| {
                let es = evaluations(a).filter(|_| a.is_trigger_condition())?;
                es.iter()
                    .any(|e| !negated(e.op) && Symbol::new(&e.task).name == n)
                    .then_some(es)
            });
            let Some(es) = reader else {
                continue;
            };
            if alone {
                let is_set = |s: &str| {
                    seen.iter().any(|x| x == s)
                        || live.is_some_and(|g| q.task(s).is_some_and(|t| task_set(t, g)))
                };
                if !eval_terms(es, is_set).unwrap_or(false) {
                    continue;
                }
            }
            if !tn.is_empty() {
                seen.push(tn.clone());
                queue.push_back(tn.clone());
            }
        }
    }
    out
}

/// The script's reading alone: the end of the clock `name` loses the quest, costs a standing, or shuts a reward.
fn reads_as_deadline(q: &Quest, name: &str) -> bool {
    if reached(q, name, false, false, None).lowers {
        return true;
    }
    let alone = reached(q, name, true, true, None).types;
    if alone.contains("EndQuest") && !PROGRESS.iter().any(|t| alone.contains(t)) {
        return true;
    }
    q.tasks.iter().any(|t| {
        t.actions.iter().any(|a| {
            a.is_trigger_condition()
                && evaluations(a).is_some_and(|es| {
                    es.iter()
                        .any(|e| negated(e.op) && Symbol::new(&e.task).name == name)
                })
        }) && reached(q, &t.symbol.name, false, false, None).settles
    })
}

/// The tasks, but the start-up block, that start the clock `name`.
fn starters_of<'q>(q: &'q Quest, name: &str) -> Vec<&'q str> {
    q.tasks
        .iter()
        .filter(|t| !is_start_up(&t.symbol.name) && starts_clock(t, name))
        .map(|t| t.symbol.name.as_str())
        .collect()
}

/// A closing clock: a task that starts it has settled the quest, or is itself a deadline running out.
fn closes(q: &Quest, name: &str) -> bool {
    starters_of(q, name).into_iter().any(|tn| {
        reached(q, tn, false, false, None).settles
            || (tn != name
                && q.resource(tn).and_then(Resource::clock).is_some()
                && reads_as_deadline(q, tn))
    })
}

/// A start-up closing: the start-up block starts it and settles nothing, and its end, as the quest stands now, only
/// closes the quest quietly.
fn closes_start_up(q: &Quest, name: &str, globals: &Globals) -> bool {
    let start_up: Vec<&str> = q
        .tasks
        .iter()
        .map(|t| t.symbol.name.as_str())
        .filter(|n| is_start_up(n))
        .collect();
    if !start_up
        .iter()
        .any(|tn| q.task(tn).is_some_and(|t| starts_clock(t, name)))
    {
        return false;
    }
    if start_up
        .iter()
        .any(|tn| reached(q, tn, false, false, None).settles)
    {
        return false;
    }
    let end = reached(q, name, true, true, Some(globals));
    end.types.contains("EndQuest")
        && !end.lowers
        && end.types.iter().all(|t| QUIET_CLOSE.contains(t))
}

/// `clockIsDeadline`: the script's reading, the run-time half aside.
pub fn clock_is_deadline(q: &Quest, name: &str) -> bool {
    !name.is_empty() && reads_as_deadline(q, name) && !closes(q, name)
}

/// `Clock.isDeadline` for the resource at `ri`; false for a resource that is no clock.
pub fn is_deadline(q: &Quest, ri: usize, globals: &Globals) -> bool {
    let Some(r) = q.resources.get(ri) else {
        return false;
    };
    let Some(c) = r.clock() else {
        return false;
    };
    let (name, original) = (r.symbol.name.as_str(), r.symbol.original.as_str());
    let table = in_table(&q.name, name);
    // a `_2place_` clock's zero is its trip, not "at once"
    let two_place = original.len() >= 3 && original.starts_with("_2") && original.ends_with('_');
    let at_once = c.declared_at_once && !two_place;
    let deadline = table || (!at_once && clock_is_deadline(q, name));
    let closes_on_success = deadline && !table && !starters_of(q, name).is_empty();
    if deadline && !closes_on_success && q.success && !table && closes_start_up(q, name, globals) {
        return false;
    }
    deadline && !(closes_on_success && q.success && !c.started_after_success)
}
