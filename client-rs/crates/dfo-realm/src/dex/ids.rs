//! The mod's enemies by their ids (`src/systems/enemyExpansion/dexIds.js`), read off its tables without its install.

use super::csv::{parse_cs_int, CsvTable};
use super::enums::is_classic_enemy_id;
use std::sync::OnceLock;

/// `DEX_ENEMY_IDS`: every mobile id the tables (DEX's, then MUDEX's) give an enemy of its own, ascending.
pub fn dex_enemy_ids() -> &'static [f64] {
    static IDS: OnceLock<Vec<f64>> = OnceLock::new();
    IDS.get_or_init(|| {
        let mut ids: Vec<f64> = Vec::new();
        for (name, text) in super::install::all_table_text() {
            if !name.ends_with(".mdb.csv") {
                continue;
            }
            let t = CsvTable::read(&text);
            let Some(col) = t.column("ID") else { continue };
            for r in &t.rows {
                let Ok(id) = parse_cs_int(r.tokens.get(col).map_or("undefined", String::as_str), "") else { continue };
                if !is_classic_enemy_id(id) && !ids.contains(&id) {
                    ids.push(id);
                }
            }
        }
        dfo_js::sort_by(&mut ids, |a, b| a - b);
        ids
    })
}
