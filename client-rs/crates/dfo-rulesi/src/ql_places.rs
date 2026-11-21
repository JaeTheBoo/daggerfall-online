//! The questlines' own rows of the quest tables laid (src/systems/questlines/qlActions.js `QL_PLACE_ROWS` laid through
//! src/systems/quest/tables.js `addIntoQuestTables`): each row added to Quests-Places unless the table already holds
//! its key, as a mod lays its own (`{ line, unlessKey }`).
//!
//! The rows are dfo-rulesf `systems::questlines::ql_law::QL_PLACE_ROWS`; the table is dfo-quest's `Table`, which reads a
//! source whole, so a row is laid by appending it to the source the table is read from (a laid row is a row read after
//! every other, as `addIntoTable` reads it).

use dfo_quest::table::{QuestTables, Table};
use dfo_quest::text::QResult;
use dfo_rulesf::systems::questlines::ql_law::QL_PLACE_ROWS;

/// Quests-Places read from `source` with the questlines' rows laid: each where its key is new.
pub fn with_ql_place_rows(source: &str) -> QResult<Table> {
    let mut text = source.to_string();
    let mut table = Table::parse(text.trim_start_matches('\u{feff}'))?;
    for line in QL_PLACE_ROWS {
        let key = line.split(',').next().unwrap_or("").trim();
        if table.has_value(key) {
            continue;
        }
        text.push_str("\r\n");
        text.push_str(line);
        table = Table::parse(text.trim_start_matches('\u{feff}'))?;
    }
    Ok(table)
}

/// The tables with Quests-Places read again from its `source` with the questlines' rows laid (`loadQuestTables` lays
/// the registered rows on a fresh table).
pub fn lay_ql_place_rows(tables: &mut QuestTables, source: &str) -> QResult<()> {
    tables.places = Some(with_ql_place_rows(source)?);
    Ok(())
}
