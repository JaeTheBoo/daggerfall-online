//! A player guild's law (`src/net/guild/guildLaw.js`, with the hall's powers from `src/net/hallLaw.js`): who founds
//! one, its ranks, what each rank may do, its name and tag, and the treasury's bounds. The account service decides
//! every guild act; the client reads these to show the roster and to grey a button the service would refuse.

use crate::jstext::{is_integer, js_len, tidy, trim};
use dfo_sheet::js::is_safe_integer;
use serde_json::Value;

/// What founding costs: gold, and the founder's Renown.
pub const GUILD_FOUND_GOLD: i64 = 10_000;
pub const GUILD_FOUND_RENOWN: i64 = 10;
/// How many characters one guild holds.
pub const GUILD_MEMBERS_MAX: i64 = 75;
/// A guild name's bounds, in UTF-16 units as the JS counts them.
pub const GUILD_NAME_MIN: usize = 3;
pub const GUILD_NAME_MAX: usize = 32;
/// The four first ranks, highest first.
pub const GUILD_RANK_MASTER: i64 = 0;
pub const GUILD_RANK_OFFICER: i64 = 1;
pub const GUILD_RANK_MEMBER: i64 = 2;
pub const GUILD_RANK_RECRUIT: i64 = 3;
/// What the four ranks are called until the guildmaster says otherwise.
pub const GUILD_RANK_NAMES: [&str; 4] = ["Guildmaster", "Officer", "Member", "Recruit"];
pub const GUILD_RANK_NAME_MAX: usize = 20;
/// The fewest and the most ranks a guild keeps.
pub const GUILD_RANKS_MIN: i64 = 4;
pub const GUILD_RANKS_MAX: i64 = 8;
/// One deposit or withdrawal, and the most a treasury holds.
pub const GUILD_MOVE_MAX: i64 = 1_000_000;
pub const GUILD_TREASURY_MAX: i64 = 1_000_000_000;
/// The ledger's latest entries a roster shows.
pub const GUILD_LEDGER_SHOWN: usize = 50;
/// Writes an account may make an hour to its guilds.
pub const GUILD_OPS_MAX: i64 = 300;
pub const GUILD_OPS_WINDOW_S: i64 = 3600;
/// How long an invitation, and a join request, stands, in seconds.
pub const GUILD_INVITE_TTL_S: i64 = 7 * 24 * 3600;
pub const GUILD_REQUEST_TTL_S: i64 = GUILD_INVITE_TTL_S;
/// The join requests a character holds at once, and a guild hears.
pub const GUILD_REQUESTS_MAX: usize = 3;
pub const GUILD_REQUESTS_GUILD_MAX: usize = 30;
/// How long a guild keeps a name before it may change it again, in seconds.
pub const GUILD_RENAME_COOLDOWN_S: f64 = 14.0 * 24.0 * 3600.0;

/// The hall's powers (`HALL_POWERS`): each power and the ranks that hold it by default.
pub const HALL_POWERS: [(&str, &[i64]); 5] =
    [("hall", &[0]), ("heraldry", &[0]), ("hallEntry", &[0, 1]), ("decorate", &[0, 1]), ("notes", &[0, 1])];
/// The guild's own powers (`GUILD_POWERS`), in the JS's order.
pub const GUILD_POWERS: [(&str, &[i64]); 12] = [
    ("invite", &[0, 1]),
    ("remove", &[0, 1]),
    ("promote", &[0, 1]),
    ("deposit", &[0, 1, 2, 3]),
    ("withdraw", &[0]),
    ("renameRanks", &[0]),
    ("handOver", &[0]),
    ("disband", &[0]),
    ("rename", &[0]),
    ("vaultGrant", &[0]),
    ("shop", &[0]),
    ("logo", &[0]),
];
/// The powers a guildmaster may give to ranks.
pub const GUILD_POWERS_EDITABLE: [&str; 11] = [
    "invite",
    "remove",
    "promote",
    "deposit",
    "withdraw",
    "vaultGrant",
    "shop",
    "logo",
    "hallEntry",
    "decorate",
    "notes",
];

/// A guild's powers, whole: each power (the hall's, then the guild's) and the ranks that hold it, ascending.
pub type Powers = Vec<(&'static str, Vec<i64>)>;

/// `guildRankOk(r, n)`: whether `r` is a rank of a guild of `n` ranks (`n` 8 in the JS's default).
pub fn guild_rank_ok(r: &Value, n: f64) -> bool {
    is_integer(r) && rank_ok(r.as_f64().unwrap_or(f64::NAN), n)
}

/// `guildRankOk` for a known number.
pub fn rank_ok(r: f64, n: f64) -> bool {
    r.is_finite() && r.trunc() == r && r >= 0.0 && r < dfo_sheet::js::min(GUILD_RANKS_MAX as f64, n)
}

/// A JSON value, or the JSON a string holds (`null` for a string that is not JSON).
fn parsed(raw: &Value) -> Value {
    match raw {
        Value::String(s) => serde_json::from_str(s).unwrap_or(Value::Null),
        v => v.clone(),
    }
}

/// `guildRankCount(raw)`: how many ranks a guild's names say it keeps, four where they say none.
pub fn guild_rank_count(raw: &Value) -> i64 {
    match parsed(raw) {
        Value::Array(a) if (GUILD_RANKS_MIN..=GUILD_RANKS_MAX).contains(&(a.len() as i64)) => a.len() as i64,
        _ => GUILD_RANKS_MIN,
    }
}

/// The ranks a list holds, sorted, without repeats, with the guildmaster's 0 always among them.
fn with_master(ranks: impl IntoIterator<Item = i64>) -> Vec<i64> {
    let mut out: Vec<i64> = std::iter::once(0).chain(ranks).collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// `guildPowersOf(raw, n)`: a guild's powers for a guild of `n` ranks, an editable power as the guild set it (its
/// `powers` row: JSON or an object), else at its default; the guildmaster in every one.
pub fn guild_powers_of(raw: &Value, n: i64) -> Powers {
    let set = parsed(raw);
    let n = if n == 0 { GUILD_RANKS_MIN } else { n };
    let k = n.clamp(GUILD_RANKS_MIN, GUILD_RANKS_MAX);
    HALL_POWERS
        .iter()
        .chain(GUILD_POWERS.iter())
        .map(|&(p, def)| {
            let given = if GUILD_POWERS_EDITABLE.contains(&p) { set.as_object().and_then(|o| o.get(p)) } else { None };
            let ranks: Vec<i64> = match given {
                Some(Value::Array(a)) => a
                    .iter()
                    .filter(|r| guild_rank_ok(r, k as f64))
                    .filter_map(|r| r.as_f64().map(|f| f as i64))
                    .collect(),
                _ if p == "deposit" => (0..k).collect(),
                _ => def.iter().copied().filter(|&r| r < k).collect(),
            };
            (p, with_master(ranks))
        })
        .collect()
}

/// `guildPowersEditOf(raw, n)`: a guildmaster's edit as the guild keeps it, each editable power's ranks beside the
/// guildmaster within `n` ranks, or `None` for anything else. The powers come in `raw`'s key order, which a
/// serde_json map sorts; the JS keeps the order written (the guild stores the edit as an object either way).
pub fn guild_powers_edit_of(raw: &Value, n: f64) -> Option<Vec<(String, Vec<i64>)>> {
    let obj = raw.as_object()?;
    let mut out = Vec::new();
    for (p, ranks) in obj {
        let list = ranks.as_array()?;
        if !GUILD_POWERS_EDITABLE.contains(&p.as_str()) || list.len() as i64 > GUILD_RANKS_MAX {
            return None;
        }
        if !list.iter().all(|r| guild_rank_ok(r, n) && r.as_f64().is_some_and(|v| v > 0.0)) {
            return None;
        }
        let mut got: Vec<i64> = list.iter().filter_map(|r| r.as_f64().map(|f| f as i64)).collect();
        got.sort_unstable();
        got.dedup();
        out.push((p.clone(), got));
    }
    Some(out)
}

/// The table a law asked without a guild's own reads.
pub fn default_powers() -> Powers {
    guild_powers_of(&Value::Null, GUILD_RANKS_MAX)
}

fn ranks_in<'a>(table: &'a Powers, power: &str) -> Option<&'a [i64]> {
    table.iter().find(|(p, _)| *p == power).map(|(_, r)| r.as_slice())
}

/// `guildMay(rank, power, table)`: whether a rank may do a thing, by its guild's own powers, else the defaults.
pub fn guild_may(rank: i64, power: &str, table: Option<&Powers>) -> bool {
    let own;
    let table = match table {
        Some(t) => t,
        None => {
            own = default_powers();
            &own
        }
    };
    let ranks = ranks_in(table, power)
        .or_else(|| GUILD_POWERS.iter().find(|(p, _)| *p == power).map(|(_, r)| *r))
        .unwrap_or(&[]);
    ranks.contains(&rank)
}

/// `guildPowerRanks(power, table)`: the ranks that hold `power`, `[0]` for a power the table does not hold.
pub fn guild_power_ranks(power: &str, table: Option<&Powers>) -> Vec<i64> {
    let own;
    let table = match table {
        Some(t) => t,
        None => {
            own = default_powers();
            &own
        }
    };
    ranks_in(table, power).map_or_else(|| vec![0], <[i64]>::to_vec)
}

/// `guildOutranks(actor, target)`: an actor acts only on a rank below its own.
pub fn guild_outranks(actor: i64, target: i64) -> bool {
    let n = GUILD_RANKS_MAX as f64;
    rank_ok(actor as f64, n) && rank_ok(target as f64, n) && actor < target
}

/// `guildMayMove(actor, from, to, table, n)`: whether an actor may move a member from rank `from` to `to`.
pub fn guild_may_move(actor: i64, from: i64, to: i64, table: Option<&Powers>, n: i64) -> bool {
    if !guild_may(actor, "promote", table)
        || !rank_ok(from as f64, n as f64)
        || !rank_ok(to as f64, n as f64)
        || from == to
    {
        return false;
    }
    guild_outranks(actor, from) && guild_outranks(actor, to)
}

fn alnum(c: char) -> bool {
    c.is_ascii_alphanumeric()
}

/// `guildNameOf(raw)`: a guild's name tidied (spaces collapsed, ends trimmed), or `None`.
pub fn guild_name_of(raw: &str) -> Option<String> {
    let s = tidy(raw);
    let len = js_len(&s);
    if !(GUILD_NAME_MIN..=GUILD_NAME_MAX).contains(&len) {
        return None;
    }
    let ok = s.chars().next().is_some_and(alnum)
        && s.chars().last().is_some_and(alnum)
        && s.chars().all(|c| alnum(c) || c == ' ' || c == '\'' || c == '-');
    ok.then_some(s)
}

/// `guildNameKey(name)`: the key two names are the same guild by, the case and the spaces aside.
pub fn guild_name_key(name: &str) -> String {
    name.to_lowercase().chars().filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit()).collect()
}

/// `GUILD_TAG_RE`: two to four capitals or digits.
pub fn tag_shape_ok(t: &str) -> bool {
    (2..=4).contains(&t.len()) && t.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
}

/// `guildTagOf(raw)`: a guild's tag upper-cased, or `None`.
pub fn guild_tag_of(raw: &str) -> Option<String> {
    let t = trim(raw).to_uppercase();
    tag_shape_ok(&t).then_some(t)
}

/// `guildTagText(tag)`: a tag as a name wears it, `<TAG>`, never upper-cased on the way.
pub fn guild_tag_text(tag: &str) -> Option<String> {
    tag_shape_ok(tag).then(|| format!("<{tag}>"))
}

/// `guildRankNamesOf(raw)`: four to eight rank names, each tidied, or `None` when any is empty, too long, not plain
/// words, or two are the same name.
pub fn guild_rank_names_of(raw: &Value) -> Option<Vec<String>> {
    let list = raw.as_array()?;
    if !(GUILD_RANKS_MIN..=GUILD_RANKS_MAX).contains(&(list.len() as i64)) {
        return None;
    }
    let out: Vec<String> = list.iter().map(|n| n.as_str().map(tidy).unwrap_or_default()).collect();
    let ok = out.iter().all(|n| {
        (1..=GUILD_RANK_NAME_MAX).contains(&js_len(n))
            && n.chars().all(|c| alnum(c) || c == ' ' || c == '\'' || c == '-')
    });
    let mut keys: Vec<String> = out.iter().map(|n| n.to_lowercase()).collect();
    keys.sort();
    keys.dedup();
    (ok && keys.len() == out.len()).then_some(out)
}

/// `guildRenameAt(renamedAt)`: when a guild renamed at `renamed_at` (epoch seconds) may rename again; `None` for now.
pub fn guild_rename_at(renamed_at: Option<f64>) -> Option<f64> {
    renamed_at.filter(|&r| is_safe_integer(r) && r > 0.0).map(|r| r + GUILD_RENAME_COOLDOWN_S)
}

/// `guildRenameOpen(renamedAt, nowS)`.
pub fn guild_rename_open(renamed_at: Option<f64>, now_s: f64) -> bool {
    guild_rename_at(renamed_at).is_none_or(|at| now_s >= at)
}

/// `guildGoldOk(n)`: a treasury movement, a whole number of gold from 1 to `GUILD_MOVE_MAX`.
pub fn guild_gold_ok(n: &Value) -> bool {
    n.as_f64().is_some_and(|n| is_safe_integer(n) && n >= 1.0 && n <= GUILD_MOVE_MAX as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deposit_defaults_to_every_rank() {
        let p = guild_powers_of(&Value::Null, 6);
        assert_eq!(ranks_in(&p, "deposit"), Some(&[0, 1, 2, 3, 4, 5][..]));
        assert!(guild_may(1, "invite", None));
        assert!(!guild_may(1, "withdraw", None));
    }
}
