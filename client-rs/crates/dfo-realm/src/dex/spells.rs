//! Daggerfall Enemy Expansion's spellbooks (`src/systems/enemyExpansion/dexSpells.js`): the fixed tables, a row's raw
//! one, and the book a foe of a level casts.

use super::tables::Props;

/// `MONSTER_SPELL_LISTS` (the careers the tables name).
// shortcut: private copy of src/systems/enemySpells.js:MONSTER_SPELL_LISTS (the careers the tables name), dedupe at merge.
pub const MONSTER_SPELL_LISTS: &[(i64, &[i64])] = &[
    (1, &[7, 10, 29, 44]),
    (18, &[34]),
    (21, &[6, 7, 22, 25, 31]),
    (23, &[28, 31]),
    (25, &[16, 20]),
    (26, &[14, 25]),
    (27, &[22, 23, 31]),
    (28, &[51]),
    (29, &[52, 67]),
    (30, &[8, 50]),
    (31, &[8, 10, 14, 60, 67]),
    (32, &[8, 10, 14, 34, 60]),
    (33, &[8, 10, 14, 29, 31, 34, 60]),
];

fn list(career: i64) -> Vec<f64> {
    MONSTER_SPELL_LISTS
        .iter()
        .find(|(c, _)| *c == career)
        .map_or_else(Vec::new, |(_, l)| l.iter().map(|x| *x as f64).collect())
}

/// One book: its spells and the level it starts at.
#[derive(Clone, Debug, PartialEq)]
pub struct Book {
    /// The JS record's `spellIds`.
    pub spell_ids: Vec<f64>,
    /// The JS record's `minLevel`.
    pub min_level: f64,
}

fn book(career: i64, min_level: f64) -> Book {
    Book { spell_ids: list(career), min_level }
}

/// src/systems/enemyExpansion/dexSpells.js `DEX_SPELLBOOK_TABLES`, in the C#'s order.
pub fn dex_spellbook_tables() -> Vec<(&'static str, Vec<Book>)> {
    let one = |c| vec![book(c, 0.0)];
    vec![
        ("Imp", one(1)),
        ("Ghost", one(18)),
        ("OrcShaman", one(21)),
        ("Wraith", one(23)),
        ("FrostDaedra", one(25)),
        ("FireDaedra", one(26)),
        ("Daedroth", one(27)),
        ("Vampire", one(28)),
        ("Seducer", one(29)),
        ("VampireAncient", one(30)),
        ("DaedraLord", one(31)),
        ("Lich", one(32)),
        ("AncientLich", one(33)),
        (
            "Class",
            vec![
                book(25, 0.0),
                book(27, 3.0),
                book(21, 6.0),
                book(30, 9.0),
                book(31, 12.0),
                book(32, 15.0),
                book(33, 18.0),
            ],
        ),
    ]
}

/// src/systems/enemyExpansion/dexSpells.js `spellbookOf`: the last book whose minLevel `level` reaches.
pub fn spellbook_of(table: &[Book], level: f64) -> Option<&Book> {
    table.iter().rfind(|b| level >= b.min_level)
}

/// src/systems/enemyExpansion/dexSpells.js `createDexSpellbooks`: the tables by lower-cased name.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DexSpellbooks {
    /// The JS record's `tables`.
    pub tables: Vec<(String, Vec<Book>)>,
}

impl DexSpellbooks {
    /// The fixed tables and each raw one (`raw`: name, spell ids); each id in `ids` naming a table no one made is
    /// said to `log`, once.
    pub fn new(
        raw: &[(String, Vec<f64>)],
        props_of: &dyn Fn(f64) -> Option<Props>,
        ids: &[f64],
        log: &mut dyn FnMut(&str, &str),
    ) -> Self {
        let mut s = DexSpellbooks::default();
        for (n, t) in dex_spellbook_tables() {
            s.set(n.to_lowercase(), t);
        }
        for (n, spells) in raw {
            s.set(n.to_lowercase(), vec![Book { spell_ids: spells.clone(), min_level: 0.0 }]);
        }
        for id in ids {
            if let Some(name) = props_of(*id).and_then(|p| p.spellbook_table).filter(|n| !n.is_empty()) {
                if s.get(&name).is_none() {
                    log("error", &format!("[DEX] Unknown enemy spell table '{name}'"));
                }
            }
        }
        s
    }

    fn set(&mut self, name: String, t: Vec<Book>) {
        match self.tables.iter_mut().find(|(n, _)| *n == name) {
            Some(e) => e.1 = t,
            None => self.tables.push((name, t)),
        }
    }

    fn get(&self, name: &str) -> Option<&Vec<Book>> {
        let l = name.to_lowercase();
        self.tables.iter().find(|(n, _)| *n == l).map(|(_, t)| t)
    }

    /// The door's answer: the book's spells for a foe of `props` at `level`, or `None` for DFU's own list.
    pub fn spellbook(&self, props: Option<&Props>, level: f64) -> Option<Vec<f64>> {
        let name = props?.spellbook_table.as_deref().filter(|n| !n.is_empty())?;
        let t = self.get(name)?;
        spellbook_of(t, level).map(|b| b.spell_ids.clone())
    }
}
