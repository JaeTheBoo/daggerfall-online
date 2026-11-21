//! The mod's read and its doors (`src/systems/enemyExpansion/dexInstall.js` dexRead, dexProperties, dexEnemyIds,
//! dexClassicRow). The install's registrations on other modules (rows, sprites, doors) are the game's seams, not
//! ported: the client asks this read directly. The game's own tables (ENEMY_BASICS, ENCOUNTER_TABLES) come in through
//! [`GameTables`].
//!
//! Full paths of the JS this module ports (in part): `src/systems/enemyExpansion/dexTableText.js`,
//! `src/systems/enemyExpansion/mudexTableText.js`.

use super::enums::is_classic_enemy_id;
use super::tables::*;
use serde_json::Value;
use std::sync::OnceLock;

fn tables_json() -> &'static Value {
    static T: OnceLock<Value> = OnceLock::new();
    T.get_or_init(|| serde_json::from_str(include_str!("../../data/dex_tables.json")).unwrap_or(Value::Null))
}

fn entries(which: &str) -> Vec<(String, String)> {
    tables_json()[which]
        .as_object()
        .map_or_else(Vec::new, |m| m.iter().map(|(k, v)| (k.clone(), v.as_str().unwrap_or("").to_string())).collect())
}

/// `DEX_TABLE_TEXT` then `MUDEX_TABLE_TEXT`, each (file name, text) in the manifest's order.
pub fn all_table_text() -> Vec<(String, String)> {
    let mut v = entries("dex");
    v.extend(entries("mudex"));
    v
}

/// One of DEX's own files (`DEX_TABLE_TEXT[name]`).
pub fn table_text(name: &str) -> Option<String> {
    tables_json()["dex"].get(name).and_then(Value::as_str).map(String::from)
}

/// src/systems/enemyExpansion/dexInstall.js `dbAssets`: the files of one kind - DEX's, then MUDEX's when it is loaded - named without `.csv`.
pub fn db_assets(extension: &str, mudex: bool) -> Vec<(String, String)> {
    let mut v = entries("dex");
    if mudex {
        v.extend(entries("mudex"));
    }
    v.into_iter()
        .filter(|(n, _)| n.ends_with(extension))
        .map(|(n, t)| (n.strip_suffix(".csv").map_or(n.clone(), String::from), t))
        .collect()
}

/// The game's tables the read reads.
pub struct GameTables<'a> {
    /// `ENEMY_BASICS[id]`, as the installs before this one left it.
    pub live_row: &'a dyn Fn(f64) -> Option<Row>,
    /// `ENCOUNTER_TABLES[index]`.
    pub vanilla: &'a dyn Fn(usize) -> Vec<f64>,
    /// `enemyDisplayName(id)` (for the messages).
    pub classic_name: &'a dyn Fn(f64) -> Option<String>,
}

/// The mod's read (src/systems/enemyExpansion/dexInstall.js `dexRead`): careers, enemies, classic edits, raw spellbooks, quest foes, encounters.
#[derive(Clone, Debug, PartialEq)]
pub struct DexRead {
    /// The JS record's `careers`.
    pub careers: Careers,
    /// The JS record's `enemies`.
    pub enemies: EnemyRead,
    /// The JS record's `encounters`.
    pub encounters: EncounterRead,
}

impl DexRead {
    /// `dexRead({ mudex })`: MUDEX's tables after DEX's own when `mudex`.
    pub fn read(mudex: bool, game: &GameTables, log: Log) -> DexRead {
        let mut careers = classic_careers();
        for (name, text) in db_assets(".cdb.csv", mudex) {
            read_career_table(&text, &mut careers, &name, log);
        }
        let ctx = EnemyCtx { live_row: game.live_row, has_foe: &|_| false, classic_name: game.classic_name };
        let enemies = read_enemy_tables(&db_assets(".mdb.csv", mudex), &careers, &ctx, log);
        let mut encounters = read_encounter_tables(&db_assets(".tdb.csv", mudex), log);
        add_default_encounter_tables(&mut encounters, game.vanilla, log);
        DexRead { careers, enemies, encounters }
    }

    /// src/systems/enemyExpansion/dexInstall.js `dexProperties`: a classic id's props (only while the mod is `loaded`), a mod id's; else `None`.
    pub fn properties(&self, mobile_id: f64, loaded: bool) -> Option<&Props> {
        if is_classic_enemy_id(mobile_id) {
            return if loaded { self.enemies.classic_of(mobile_id).map(|c| &c.props) } else { None };
        }
        self.enemies.enemy(mobile_id).map(|e| &e.props)
    }

    /// src/systems/enemyExpansion/dexInstall.js `dexEnemyIds`: the fifty's ids, ascending.
    pub fn enemy_ids(&self) -> Vec<f64> {
        let mut v: Vec<f64> = self.enemies.enemies.iter().map(|(k, _)| *k).collect();
        dfo_js::sort_by(&mut v, |a, b| a - b);
        v
    }

    /// src/systems/enemyExpansion/dexInstall.js `editedClassicRow` / `dexClassicRow`: a classic row as the mod's lines leave it, over `row` as it
    /// stands; `row` unchanged where the mod names no line for `id`.
    pub fn classic_row(&self, id: f64, row: &Row) -> Row {
        let Some(c) = self.enemies.classic_of(id) else { return row.clone() };
        if c.row.is_none() {
            return row.clone();
        }
        let mut out = row.clone();
        for line in &c.lines {
            let mut copy = out.clone();
            copy.insert("id".into(), jv(id));
            let mut props = c.props.clone();
            let ctx = LineCtx {
                mobile_id: id,
                enemy_replacement: true,
                classic_replacement: true,
                careers: &self.careers,
                line_number: line.line_number,
                classic_name: &|_| None,
            };
            match write_enemy_line(&mut copy, &mut props, &line.tokens, &line.col, &ctx, &mut |_, _| {}) {
                Ok(Some(_)) => {
                    copy.remove("id");
                    out = copy;
                }
                _ => continue,
            }
        }
        out
    }

    /// A mod enemy's career spec (`read.careers.get(careerName) ?? find ignoring case`).
    pub fn career_of(&self, id: f64) -> Option<&CareerSpec> {
        let e = self.enemies.enemy(id)?;
        self.careers.find(&e.career_name).map(|i| &self.careers.0[i])
    }
}
