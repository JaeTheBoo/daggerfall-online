//! The harbour board's other contracts' readers (src/systems/naval/seaTasks.js): the record's task rows. The act
//! rules (`taskTake`, `taskStudy`, `taskHaul`, `taskDrop`, `seaTaskEnded`) and the offer's check (`taskOffer`) are
//! the judge's (src/systems/realmActRules.js, src/systems/naval/harbourBoard.js); the client sends the act and shows the answer.

use serde_json::Value;

pub use super::sea_contracts::{TASK_KINDS, TERM_SLACK_MIN};

/// A task's state (`TASK_STATE`): open, paid.
pub const TASK_OPEN: f64 = 0.0;
pub const TASK_PAID: f64 = 2.0;

/// The record's tasks (`seaTasksOf`): `seaFights.c`'s rows, fresh.
pub fn sea_tasks_of(entity: &Value) -> Vec<Vec<Value>> {
    entity
        .get("seaFights")
        .and_then(|v| v.get("c"))
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(|r| r.as_array().cloned()).collect())
        .unwrap_or_default()
}

/// The record's task of offer `id` (`seaTaskOf`).
pub fn sea_task_of(entity: &Value, id: &str) -> Option<Vec<Value>> {
    sea_tasks_of(entity).into_iter().find(|r| r.first().and_then(Value::as_str) == Some(id))
}
