//! The Hall of Records' Roll of Arms (src/ui/hallOfRecords.js `hallOfRecordsRoll`): each guild a Chronicle row's line
//! names, once by its tag now, in the order the lines name them, with its arms in words.
//!
//! dfo-ui-cards `hall_of_records` already lays the Roll out from guilds picked by hand (`hall_of_records_roll` over
//! `RollGuild`s); this is the missing half that picks them from the rows: each row's line (dfo-seats `chronicle_line`),
//! the guilds its line names in the line's order, a guild renamed since read as it is named now, and its arms from the
//! host's lookup (dfo-netrest `heraldry_of`, dfo-ui-cards `heraldry_text`). The book's tokens around it are dfo-ui-cards'.

use dfo_items::js::js_key_order;
use dfo_scene::naval::flag::Arms;
use dfo_seats::seat_law::{chronicle_line, guild_words};
use dfo_ui_cards::hall_of_records::{hall_of_records_roll as roll_lines, RollGuild};
use dfo_ui_cards::heraldry::heraldry_text;
use serde_json::Value;

/// The host's heraldry lookup, `armsOf(tag, name)`: the raw heraldry it knows for the guild bearing that tag and name.
pub type ArmsOf<'a> = &'a dyn Fn(&str, &str) -> Option<Value>;

/// A guild as the Roll reads it: `{ tag, name }` both strings, else none.
fn named(g: &Value) -> Option<(&str, &str)> {
    Some((g.get("tag")?.as_str()?, g.get("name")?.as_str()?))
}

/// heraldryOf's answer as the cards' Arms.
fn arms(h: &Value) -> Arms {
    let s = |k: &str| h.get(k).and_then(Value::as_str).map(String::from);
    Arms {
        field: s("field").unwrap_or_default(),
        border: s("border").unwrap_or_default(),
        device: s("device").unwrap_or_default(),
        division: s("division"),
        field2: s("field2"),
        charge: s("charge"),
    }
}

/// `Object.values(r?.data ?? {})`: an object's values in JS key order, an array's elements.
fn values(data: Option<&Value>) -> Vec<&Value> {
    match data {
        Some(Value::Object(m)) => js_key_order(m).into_iter().map(|k| &m[k]).collect(),
        Some(Value::Array(a)) => a.iter().collect(),
        _ => Vec::new(),
    }
}

/// `hallOfRecordsRoll(rows, seat, armsOf)`: the Roll's lines - "The Silver Hand <SH>: Azure bordered Gold, a Tower." -
/// or none without a lookup.
pub fn hall_of_records_roll(rows: &Value, seat: &Value, arms_of: Option<ArmsOf>) -> Vec<String> {
    let Some(arms_of) = arms_of else { return Vec::new() };
    let rows = rows.as_array().map_or(&[][..], Vec::as_slice);
    let mut lines = Vec::new();
    for r in rows {
        let Some(line) = chronicle_line(r, seat, None) else { continue };
        // each guild the line names (by its words in the line), in the order the line names them
        let mut named_here: Vec<(usize, &Value)> = values(r.get("data"))
            .into_iter()
            .filter(|g| named(g).is_some())
            .filter_map(|g| line.find(&guild_words(g)).map(|at| (at, g)))
            .collect();
        named_here.sort_by_key(|&(at, _)| at); // stable, as JS's sort is
        lines.push(
            named_here
                .into_iter()
                .map(|(_, g)| {
                    let now = g.get("now").filter(|n| named(n).is_some());
                    let (tag, name) = named(now.unwrap_or(g)).unwrap_or_default();
                    let h = dfo_netrest::side::heraldry::heraldry_of(arms_of(tag, name).as_ref());
                    RollGuild {
                        words: guild_words(g),
                        tag: tag.into(),
                        now_words: now.map(guild_words),
                        arms: h.map(|h| heraldry_text(&arms(&h))),
                    }
                })
                .collect::<Vec<_>>(),
        );
    }
    roll_lines(&lines)
}
