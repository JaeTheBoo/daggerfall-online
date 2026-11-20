//! The data tables the quest engine reads (`src/systems/quest/table.js`, `tables.js`): DFU's Table.cs text format.
//!
//! `-` starts a comment line, `//` an inline comment, `schema:` names the columns (`*` marks the key, `$` a quoted
//! string column), and every other non-empty line is a row. A duplicate key keeps its first row.

use std::collections::HashMap;
use std::path::Path;

use crate::text::{err, int_try_parse, js_trim, QResult};

#[derive(Clone, Debug, Default)]
struct Column {
    name: String,
    values: Vec<String>,
    key_index: HashMap<String, usize>,
    literal: bool,
}

/// One table, every value a string.
#[derive(Clone, Debug, Default)]
pub struct Table {
    columns: Vec<Column>,
    primary: usize,
    by_name: HashMap<String, usize>,
    has_literal: bool,
}

impl Table {
    /// Reads a table from its text; a table without a schema line is an error.
    pub fn parse(source: &str) -> QResult<Table> {
        let mut table = Table::default();
        let mut have_schema = false;
        let lines: Vec<&str> = source
            .split("\r\n")
            .flat_map(|l| l.split(['\r', '\n']))
            .collect();
        for (i, line) in lines.iter().enumerate() {
            let text = js_trim(line);
            if text.starts_with('-') || text.is_empty() {
                continue;
            }
            let text = text.split("//").next().unwrap_or("");
            if text
                .get(..7)
                .is_some_and(|h| h.eq_ignore_ascii_case("schema:"))
            {
                table.load_schema(text)?;
                have_schema = true;
                continue;
            }
            if !have_schema {
                continue;
            }
            table.load_row(text, i)?;
        }
        if !have_schema {
            return err("Schema not found in source table.");
        }
        Ok(table)
    }

    fn load_schema(&mut self, text: &str) -> QResult<()> {
        let names = text.split(':').nth(1).unwrap_or("");
        let mut primary = None;
        self.columns.clear();
        self.by_name.clear();
        for (i, raw) in names.split(',').enumerate() {
            let mut name = js_trim(raw);
            if let Some(rest) = name.strip_prefix('*') {
                if primary.is_some() {
                    return err("Only one column can be key.");
                }
                primary = Some(i);
                name = rest;
            }
            let literal = name.starts_with('$');
            if literal {
                name = &name[1..];
                self.has_literal = true;
            }
            if self.by_name.insert(name.to_string(), i).is_some() {
                return err(format!("Duplicate schema column: {name}"));
            }
            self.columns.push(Column {
                name: name.to_string(),
                literal,
                ..Column::default()
            });
        }
        match primary {
            Some(p) => self.primary = p,
            None => return err("Table must tag at least one column as primary using *."),
        }
        Ok(())
    }

    fn load_row(&mut self, text: &str, line: usize) -> QResult<()> {
        let parts: Vec<String> = if self.has_literal {
            self.split_literal_line(text)
        } else {
            let parts: Vec<String> = text.split(',').map(str::to_string).collect();
            if parts.len() != self.columns.len() {
                return err(format!(
                    "Row on line {line} does not match schema. \"{text}\""
                ));
            }
            parts
        };
        for (i, part) in parts.iter().enumerate() {
            let value = js_trim(part).to_string();
            let column = &mut self.columns[i];
            column.values.push(value.clone());
            if i == self.primary {
                let at = column.values.len() - 1;
                column.key_index.entry(value).or_insert(at);
            }
        }
        Ok(())
    }

    /// Table.cs SplitLine: the quoted-literal-aware splitter, position for position.
    fn split_literal_line(&self, text: &str) -> Vec<String> {
        let chars: Vec<char> = text.chars().collect();
        let slice = |a: usize, b: usize| chars[a..b].iter().collect::<String>();
        let mut position = 0;
        let mut out = Vec::new();
        for column in &self.columns {
            let mut result = String::new();
            if column.literal {
                let mut opened = false;
                while position < chars.len() {
                    position += 1;
                    if chars[position - 1] == '"' {
                        opened = true;
                        break;
                    }
                }
                if opened {
                    let start = position;
                    let mut closed = false;
                    while position < chars.len() {
                        if chars[position] == '"' {
                            result = slice(start, position);
                            closed = true;
                            position += 1;
                            break;
                        }
                        position += 1;
                    }
                    if closed {
                        while position < chars.len() {
                            position += 1;
                            if chars[position - 1] == ',' {
                                break;
                            }
                        }
                    }
                }
            } else {
                let start = position;
                while position < chars.len() {
                    position += 1;
                    if chars[position - 1] == ',' {
                        break;
                    }
                }
                let length = position - start;
                if start + length < chars.len() {
                    result = slice(start, start + length - 1);
                } else if start + length == chars.len() {
                    result = slice(start, start + length);
                }
                if result.ends_with(',') {
                    result.pop();
                }
                result = js_trim(&result).to_string();
            }
            out.push(result);
        }
        out
    }

    /// Whether a row has this key.
    pub fn has_value(&self, key: &str) -> bool {
        self.columns
            .get(self.primary)
            .is_some_and(|c| c.key_index.contains_key(key))
    }

    /// The value in `column` of the row keyed `key`.
    pub fn value(&self, column: &str, key: &str) -> QResult<&str> {
        let Some(&c) = self.by_name.get(column) else {
            return err(format!("GetValue() columnName '{column}' does not exist."));
        };
        let Some(&row) = self.columns[self.primary].key_index.get(key) else {
            return err(format!("GetValue() key '{key}' does not exist."));
        };
        Ok(&self.columns[c].values[row])
    }

    /// `GetKeyForValue`: the key of the first row whose `column` holds `value`, `None` for no row.
    pub fn key_for_value(&self, column: &str, value: &str) -> QResult<Option<&str>> {
        let Some(&c) = self.by_name.get(column) else {
            return err(format!(
                "GetKeyForValue() columnName '{column}' does not exist."
            ));
        };
        let row = self.columns[c].values.iter().position(|v| v == value);
        Ok(row
            .and_then(|i| self.columns.get(self.primary)?.values.get(i))
            .map(String::as_str))
    }

    /// `GetInt`: the value as an int, -1 where it is not one.
    pub fn int(&self, column: &str, key: &str) -> QResult<i32> {
        Ok(int_try_parse(self.value(column, key)?).unwrap_or(-1))
    }

    /// The number of rows.
    pub fn row_count(&self) -> usize {
        self.columns.get(self.primary).map_or(0, |c| c.values.len())
    }

    /// The column names, in schema order.
    pub fn column_names(&self) -> impl Iterator<Item = &str> {
        self.columns.iter().map(|c| c.name.as_str())
    }
}

/// The tables the quest engine reads, from `vendor/dfu-quests/Tables` (`loadQuestTables`).
#[derive(Clone, Debug, Default)]
pub struct QuestTables {
    /// Quests-StaticMessages: the fixed message names (QuestorOffer = 1000 ...).
    pub static_messages: Option<Table>,
    /// Quests-GlobalVars: the shared global variables a task header can name.
    pub global_vars: Option<Table>,
    /// Quests-Places: place names and types.
    pub places: Option<Table>,
    /// Quests-Items: item names.
    pub items: Option<Table>,
    /// Quests-Foes: foe names and their monster ids.
    pub foes: Option<Table>,
    /// Quests-Diseases: disease names.
    pub diseases: Option<Table>,
    /// Quests-Factions: named NPCs and factions.
    pub factions: Option<Table>,
    /// Quests-Sounds: sound names.
    pub sounds: Option<Table>,
    /// Quests-Spells: classic spell names.
    pub spells: Option<Table>,
}

impl QuestTables {
    /// Reads the tables from `(file stem, text)` pairs, e.g. `("Quests-Places", text)`; unknown stems are ignored.
    pub fn from_sources<'a>(
        sources: impl IntoIterator<Item = (&'a str, &'a str)>,
    ) -> QResult<QuestTables> {
        let mut t = QuestTables::default();
        for (stem, text) in sources {
            let slot = match stem {
                "Quests-StaticMessages" => &mut t.static_messages,
                "Quests-GlobalVars" => &mut t.global_vars,
                "Quests-Places" => &mut t.places,
                "Quests-Items" => &mut t.items,
                "Quests-Foes" => &mut t.foes,
                "Quests-Diseases" => &mut t.diseases,
                "Quests-Factions" => &mut t.factions,
                "Quests-Sounds" => &mut t.sounds,
                "Quests-Spells" => &mut t.spells,
                _ => continue,
            };
            *slot = Some(Table::parse(text.trim_start_matches('\u{feff}'))?);
        }
        Ok(t)
    }

    /// Reads every `*.txt` table in a directory.
    pub fn from_dir(dir: &Path) -> QResult<QuestTables> {
        let mut texts = Vec::new();
        let entries = std::fs::read_dir(dir).map_err(|e| crate::text::QuestError(e.to_string()))?;
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("txt") {
                continue;
            }
            let stem = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_string();
            let text = std::fs::read_to_string(&path)
                .map_err(|e| crate::text::QuestError(e.to_string()))?;
            texts.push((stem, text));
        }
        QuestTables::from_sources(texts.iter().map(|(s, t)| (s.as_str(), t.as_str())))
    }

    fn need<'a>(table: &'a Option<Table>, name: &str) -> QResult<&'a Table> {
        table.as_ref().map_or_else(
            || {
                err(format!(
                    "quest tables not loaded: {name} (call loadQuestTables first)"
                ))
            },
            Ok,
        )
    }

    /// Quests-StaticMessages, or an error naming it.
    pub fn static_messages(&self) -> QResult<&Table> {
        Self::need(&self.static_messages, "Quests-StaticMessages")
    }
    /// Quests-GlobalVars, or an error naming it.
    pub fn global_vars(&self) -> QResult<&Table> {
        Self::need(&self.global_vars, "Quests-GlobalVars")
    }
    /// Quests-Places, or an error naming it.
    pub fn places(&self) -> QResult<&Table> {
        Self::need(&self.places, "Quests-Places")
    }
    /// Quests-Items, or an error naming it.
    pub fn items(&self) -> QResult<&Table> {
        Self::need(&self.items, "Quests-Items")
    }
    /// Quests-Foes, or an error naming it.
    pub fn foes(&self) -> QResult<&Table> {
        Self::need(&self.foes, "Quests-Foes")
    }
    /// Quests-Diseases, or an error naming it.
    pub fn diseases(&self) -> QResult<&Table> {
        Self::need(&self.diseases, "Quests-Diseases")
    }
    /// Quests-Factions, or an error naming it.
    pub fn factions(&self) -> QResult<&Table> {
        Self::need(&self.factions, "Quests-Factions")
    }
    /// Quests-Sounds, or an error naming it.
    pub fn sounds(&self) -> QResult<&Table> {
        Self::need(&self.sounds, "Quests-Sounds")
    }
    /// Quests-Spells, or an error naming it.
    pub fn spells(&self) -> QResult<&Table> {
        Self::need(&self.spells, "Quests-Spells")
    }

    /// The static message id named `name` (`QuestorOffer` = 1000), through the quest's int parse.
    pub fn static_message_id(&self, name: &str) -> QResult<i32> {
        crate::text::parse_int(Some(self.static_messages()?.value("id", name)?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_row_keeps_a_duplicate_key() {
        let t = Table::parse("schema: id,*name\n1006, A\n1007, A\n- c\n2, B // note").unwrap();
        assert_eq!(t.value("id", "A").unwrap(), "1006");
        assert_eq!(t.int("id", "B").unwrap(), 2);
        assert!(!t.has_value("C"));
    }

    #[test]
    fn literal_columns_keep_their_commas() {
        let t = Table::parse("schema: *key,$text\nk1, \"a, b\"\n").unwrap();
        assert_eq!(t.value("text", "k1").unwrap(), "a, b");
    }
}
