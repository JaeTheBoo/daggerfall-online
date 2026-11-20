//! What each rank of a player guild may do, in words (`src/net/guild/guildPowers.js`): the roster's rank page reads
//! each rank's acts, and how a rank differs from the one below. The acts come from the guild's own powers
//! (`guild_law`), the hall's, the writs', the seats' and the vault's defaults.

use crate::guild_law::{Powers, GUILD_POWERS, GUILD_RANKS_MAX, GUILD_RANK_NAMES, HALL_POWERS};
use crate::guild_vault::VAULT_RANK_DEFAULTS;
use crate::guild_words::{t, Words};

/// The writs' powers (`WRIT_POWERS`, `src/net/writLaw.js`).
pub const WRIT_POWERS: [(&str, &[i64]); 3] = [("postWrit", &[0, 1]), ("writBudget", &[0]), ("storesWithdraw", &[0, 1])];
/// The seats' powers (`SEAT_POWERS`, `src/net/townSeatLaw.js`), and the ranks that run a held seat.
pub const SEAT_POWERS: [(&str, &[i64]); 2] = [("pledge", &[0, 1]), ("tribute", &[0])];
pub const SEAT_LEVER_RANKS: [i64; 2] = [0, 1];

/// How a row finds the ranks that may do it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActRule {
    /// A power of a table: "guild", "hall", "writ", "seat" or "levers".
    Table(&'static str, &'static str),
    /// The vault's defaults: one row per act the rank's standing allows.
    Vault,
    /// Every rank.
    Any,
    /// The guildmaster alone.
    Master,
    /// A writ law: "deliver" or "paid".
    Rule(&'static str),
}

/// One row of `GUILD_RANK_ACTS`: its rule, and its words (a key of Port_Strings where the words are the port's own).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RankAct {
    pub rule: ActRule,
    pub words: &'static str,
    pub key: Option<&'static str>,
}

const fn act(rule: ActRule, words: &'static str) -> RankAct {
    RankAct { rule, words, key: None }
}

/// `GUILD_RANK_ACTS`, in the JS's order.
pub const GUILD_RANK_ACTS: [RankAct; 31] = [
    act(ActRule::Table("guild", "deposit"), "put gold and silver into the treasuries"),
    act(ActRule::Vault, ""),
    act(ActRule::Any, "pin notes on the guild's board"),
    act(ActRule::Any, "put materials into the guild Stores, and take their own back out"),
    act(ActRule::Rule("deliver"), "fill the guild's own writs for their pay"),
    act(ActRule::Rule("paid"), "be paid by the guild's own contracts"),
    act(ActRule::Table("guild", "invite"), "invite new members, and pin the guild's call for them on a town's Notice Board"),
    act(ActRule::Table("guild", "promote"), "promote and demote the ranks below their own"),
    act(ActRule::Table("guild", "remove"), "remove a member of a lower rank"),
    act(ActRule::Table("hall", "hallEntry"), "choose who may enter the hall"),
    act(ActRule::Table("hall", "decorate"), "decorate the hall, its yard and its outside"),
    act(ActRule::Table("hall", "notes"), "take down anyone's note on the guild's board"),
    act(
        ActRule::Table("writ", "postWrit"),
        "post guild writs and contracts (Officers within the weekly budget the guildmaster sets) and withdraw the ones they posted",
    ),
    act(ActRule::Table("writ", "storesWithdraw"), "take any materials out of the guild Stores"),
    act(ActRule::Table("seat", "pledge"), "pledge the guild to a seat in the Muster"),
    act(ActRule::Table("levers", "levers"), "run a held seat: its Tithe, Edict, battle window, Works, fealty and Pacts"),
    act(ActRule::Table("guild", "withdraw"), "take gold and silver out of the treasuries"),
    act(ActRule::Table("writ", "writBudget"), "set the Officers' weekly silver budget for guild writs and contracts"),
    act(ActRule::Master, "withdraw any guild writ or contract"),
    act(ActRule::Table("seat", "tribute"), "pay Tribute at the seat the guild pledged"),
    act(ActRule::Master, "hire Sellswords for the guild's battles"),
    act(ActRule::Master, "give a held Charter up"),
    act(ActRule::Table("hall", "hall"), "buy and sell the hall"),
    act(ActRule::Table("hall", "heraldry"), "choose the guild's arms"),
    act(ActRule::Table("guild", "vaultGrant"), "grant or take back each member's use of the vault"),
    RankAct {
        rule: ActRule::Table("guild", "renameRanks"),
        words: "rename, add and remove the ranks, and choose what each may do",
        key: Some("guild.power.ranks"),
    },
    act(ActRule::Table("guild", "rename"), "give the guild a new name, for a price"),
    RankAct {
        rule: ActRule::Table("guild", "shop"),
        words: "buy hall furniture from the guild shop with the silver treasury",
        key: Some("guild.power.shop"),
    },
    RankAct {
        rule: ActRule::Table("guild", "logo"),
        words: "send the guild's own logo to the moderators for review",
        key: Some("guild.power.logo"),
    },
    act(ActRule::Table("guild", "handOver"), "hand the guild on"),
    act(ActRule::Table("guild", "disband"), "disband it"),
];

impl RankAct {
    /// The row's words in the player's language.
    pub fn words(&self, w: &dyn Words) -> String {
        match self.key {
            Some(k) => t(w, k, self.words, &[]),
            None => self.words.to_string(),
        }
    }
}

/// `ranksOf(n)`: a guild's ranks, the four first where it keeps no more.
pub fn ranks_of(n: f64) -> Vec<i64> {
    if n.is_finite() && n.fract() == 0.0 && n > 4.0 {
        (0..(n.min(GUILD_RANKS_MAX as f64) as i64)).collect()
    } else {
        vec![0, 1, 2, 3]
    }
}

fn table_ranks(table: &str, power: &str) -> Vec<i64> {
    let rows: &[(&str, &[i64])] = match table {
        "guild" => &GUILD_POWERS,
        "hall" => &HALL_POWERS,
        "writ" => &WRIT_POWERS,
        "seat" => &SEAT_POWERS,
        _ => &[],
    };
    rows.iter().find(|(p, _)| *p == power).map_or_else(Vec::new, |(_, r)| r.to_vec())
}

fn writ_may(rank: i64, power: &str) -> bool {
    table_ranks("writ", power).contains(&rank)
}

/// `guildActRanks(row, powers, n)`: the ranks a row's act belongs to.
pub fn guild_act_ranks(row: &RankAct, powers: Option<&Powers>, n: f64) -> Vec<i64> {
    let all = ranks_of(n);
    match row.rule {
        ActRule::Any => all,
        ActRule::Master => vec![0],
        ActRule::Vault => all.into_iter().filter(|r| !guild_vault_acts_of(*r as f64).is_empty()).collect(),
        ActRule::Rule(rule) => match rule {
            "deliver" => all.into_iter().filter(|r| !writ_may(*r, "storesWithdraw")).collect(),
            "paid" => all.into_iter().filter(|r| !writ_may(*r, "postWrit")).collect(),
            _ => Vec::new(),
        },
        ActRule::Table("levers", _) => SEAT_LEVER_RANKS.to_vec(),
        ActRule::Table(table, power) => {
            let own = if table == "guild" || table == "hall" {
                powers.and_then(|p| p.iter().find(|(name, _)| *name == power)).map(|(_, r)| r)
            } else {
                None
            };
            match own {
                Some(own) => own.iter().copied().filter(|r| all.contains(r)).collect(),
                None => table_ranks(table, power),
            }
        }
    }
}

/// One act a rank may do: its key (`act-<row>`, `vault-in`, `vault-out`), its words, and a take's daily limit.
#[derive(Clone, Debug, PartialEq)]
pub struct Act {
    pub key: String,
    pub words: String,
    pub limit: Option<f64>,
}

fn vault_default_of(rank: f64) -> Option<(&'static str, f64)> {
    let whole = rank.is_finite() && rank.fract() == 0.0;
    if whole && (0.0..4.0).contains(&rank) {
        return Some(VAULT_RANK_DEFAULTS[rank as usize]);
    }
    (whole && rank > 3.0 && rank < GUILD_RANKS_MAX as f64).then_some(VAULT_RANK_DEFAULTS[3])
}

/// `guildVaultActsOf(rank)`: what a rank does at the vault by default.
pub fn guild_vault_acts_of(rank: f64) -> Vec<Act> {
    let mut out = Vec::new();
    let Some((level, limit)) = vault_default_of(rank) else { return out };
    if level == "deposit" || level == "withdraw" {
        out.push(Act { key: "vault-in".into(), words: "put pieces into the vault".into(), limit: None });
    }
    if level == "withdraw" {
        let take =
            if limit > 0.0 { format!("{} a day", dfo_sheet::js::number_to_string(limit)) } else { "any number".into() };
        out.push(Act {
            key: "vault-out".into(),
            words: format!("take pieces out of the vault, {take}"),
            limit: Some(limit),
        });
    }
    out
}

/// `actsOf(rank, powers, n)`.
pub fn acts_of(rank: i64, powers: Option<&Powers>, n: f64, w: &dyn Words) -> Vec<Act> {
    let mut out = Vec::new();
    for (i, row) in GUILD_RANK_ACTS.iter().enumerate() {
        if row.rule == ActRule::Vault {
            out.extend(guild_vault_acts_of(rank as f64));
            continue;
        }
        if guild_act_ranks(row, powers, n).contains(&rank) {
            out.push(Act { key: format!("act-{i}"), words: row.words(w), limit: None });
        }
    }
    out
}

/// `guildRankActsOf(rank)`: a rank's acts' words, at the four first ranks' defaults.
pub fn guild_rank_acts_of(rank: i64, w: &dyn Words) -> Vec<String> {
    acts_of(rank, None, 4.0, w).into_iter().map(|a| a.words).collect()
}

fn capital(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}

/// `guildRankActsText(rank)`.
pub fn guild_rank_acts_text(rank: i64, w: &dyn Words) -> String {
    let acts = guild_rank_acts_of(rank, w);
    if acts.is_empty() {
        return "Nothing yet.".into();
    }
    format!("{}.", capital(&acts.join("; ")))
}

fn covers(a: &Act, b: &Act) -> bool {
    a.key == b.key
        && (a.key != "vault-out"
            || a.limit == Some(0.0)
            || (b.limit != Some(0.0) && a.limit.unwrap_or(f64::NAN) >= b.limit.unwrap_or(f64::NAN)))
}

fn the_rank(name: &str) -> String {
    let b = name.as_bytes();
    let the = b.len() >= 4
        && b[..3].eq_ignore_ascii_case(b"the")
        && crate::jstext::is_js_space(name[3..].chars().next().unwrap_or('x'));
    if the {
        name.to_string()
    } else {
        format!("the {name}")
    }
}

const EXCEPT_MAX: usize = 2;

/// One rank's line on the rank page.
#[derive(Clone, Debug, PartialEq)]
pub struct RankLine {
    pub rank: i64,
    pub name: String,
    pub text: String,
}

/// `rankLinesOf(acts, names)`: each rank's acts, said against the rank below where that is shorter.
pub fn rank_lines_of(acts: &dyn Fn(i64) -> Vec<Act>, names: Option<&[String]>) -> Vec<RankLine> {
    let name_of = |r: i64| {
        names
            .and_then(|n| n.get(r as usize).cloned())
            .or_else(|| GUILD_RANK_NAMES.get(r as usize).map(|s| s.to_string()))
            .unwrap_or_else(|| (r + 1).to_string())
    };
    let ranks = ranks_of(names.map_or(4.0, |n| n.len() as f64));
    let mut out = Vec::new();
    for (i, &rank) in ranks.iter().enumerate() {
        let mine = acts(rank);
        let all: Vec<&str> = mine.iter().map(|a| a.words.as_str()).collect();
        let mut text =
            if all.is_empty() { "Nothing yet.".to_string() } else { format!("{}.", capital(&all.join("; "))) };
        if let Some(&below) = ranks.get(i + 1) {
            let theirs = acts(below);
            let more: Vec<&str> = mine
                .iter()
                .filter(|a| !theirs.iter().any(|t| t.key == a.key && t.words == a.words))
                .map(|a| a.words.as_str())
                .collect();
            let less: Vec<&str> =
                theirs.iter().filter(|t| !mine.iter().any(|a| covers(a, t))).map(|t| t.words.as_str()).collect();
            let them = the_rank(&name_of(below));
            if less.is_empty() {
                text = if more.is_empty() {
                    format!("The same as {them}.")
                } else {
                    format!("Everything {them} may, and: {}.", more.join("; "))
                };
            } else if less.len() <= EXCEPT_MAX && !more.is_empty() {
                text = format!("Everything {them} may except {}, and: {}.", less.join(" or "), more.join("; "));
            }
        }
        out.push(RankLine { rank, name: name_of(rank), text });
    }
    out
}

/// `guildRankLines(names, powers)`: the rank page of a guild with these rank names and powers.
pub fn guild_rank_lines(names: Option<&[String]>, powers: Option<&Powers>, w: &dyn Words) -> Vec<RankLine> {
    let n = names.map_or(4.0, |n| n.len() as f64);
    rank_lines_of(&|r| acts_of(r, powers, n, w), Some(names.unwrap_or(&default_names())))
}

fn default_names() -> Vec<String> {
    GUILD_RANK_NAMES.iter().map(|s| s.to_string()).collect()
}

/// What the rank page says of the vault (`GUILD_RANK_ACTS_NOTE`).
pub const GUILD_RANK_ACTS_NOTE: &str = "The guildmaster can grant or remove each member's vault access on this page.";
