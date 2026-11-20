//! Iliac Hand at the tavern table, the words its panel and log show (`src/scenes/iliacTableGame.js`): a game event's
//! line offline, the relay's events online, a watched game's end, and the relay's refusals. The game, its deals and
//! the cards a win mints are the table session's and the relay's; these only say what happened.
//!
//! The holdings come in as card names (the caller maps ids with dfo-realm's `card_by_id`, an unknown id kept as is).

/// `ILIAC_TEMPER_NAMES`: the regulars' three tempers, Hold'em's names.
pub const ILIAC_TEMPER_NAMES: [&str; 3] = ["tight", "loose", "bluffer"];

/// `iliacTemperOf`: a regular's temper at Iliac Hand by his seed (taken as an unsigned 32-bit number).
pub fn iliac_temper_of(seed: i64) -> &'static str {
    ILIAC_TEMPER_NAMES[(seed as u32 as usize) % ILIAC_TEMPER_NAMES.len()]
}

/// One event of the game, offline or the relay's. Fields an event does not carry stay at their defaults.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IliacEvent {
    /// The event's kind (`t`): game, commit, turn, unveil, sit, leave, gone, back, end.
    pub t: String,
    /// The seat (offline `p`, online `seat`).
    pub seat: i64,
    /// Offline commit: whether it committed (`n`).
    pub n: bool,
    pub turn: i64,
    /// The holdings' card names.
    pub holdings: Vec<String>,
    pub for_keeps: bool,
    pub ranked: bool,
    pub idle: bool,
    pub timeout: bool,
    /// A leaver's name, if the relay gave one.
    pub name: Option<String>,
    pub winner: i64,
    /// How the game ended: left, void, holdings, power ...
    pub how: String,
}

fn holdings_line(e: &IliacEvent, tail: &str) -> String {
    format!("The holdings: {}.{tail}", e.holdings.join(", "))
}

/// `iliacEventLine`: a log line for an offline game event; `names` the two seats', the player's first.
pub fn iliac_event_line(e: &IliacEvent, names: &[&str]) -> String {
    let who = |p: i64| {
        if p == 0 {
            "You".to_string()
        } else {
            usize::try_from(p).ok().and_then(|i| names.get(i)).unwrap_or(&"Your opponent").to_string()
        }
    };
    match e.t.as_str() {
        "game" => holdings_line(e, if e.for_keeps { " For a card." } else { "" }),
        "commit" if e.seat == 0 => String::new(),
        "commit" => format!("{} {}.", who(e.seat), if e.n { "commits" } else { "passes" }),
        "turn" => format!("Turn {}.", e.turn),
        "unveil" => "The face-down cards are turned up.".into(),
        _ => String::new(),
    }
}

/// `ILIAC_ONLINE_REFUSALS`: the relay's refusal of an Iliac word as the panel says it, None for a word it has none for.
pub fn iliac_online_refusal(word: &str) -> Option<&'static str> {
    Some(match word {
        "taken" => "Someone sits in that chair.",
        "full" => "Two already play at this table.",
        "seated" => "You already sit here.",
        "bad deck" => "The table will not take that deck.",
        "other game" => "Another game is being played at this table.",
        "account seated" => "Your account already sits at a table here.",
        "busy" => "The room is busy. Try again.",
        "table differs" => "That table has changed.",
        "deck refused" => "The realm could not confirm that deck.",
        "ranked closed" => "Ranked games are closed here.",
        "no game" => "No game is under way.",
        "not seated" => "You do not sit in this game.",
        "no table" => "Nobody sits at this table.",
        "stale" => "Too late. That turn has already ended.",
        _ => return None,
    })
}

/// `iliacOnlineLine`: a log line for one of the relay's events; `names` the seats' (None: unnamed), `me` my seat or -1.
/// `idle_turns` is the relay's ILIAC_IDLE_TURNS.
pub fn iliac_online_line(e: &IliacEvent, names: &[Option<&str>], me: i64, idle_turns: u32) -> String {
    let named = |p: i64| usize::try_from(p).ok().and_then(|i| names.get(i).copied().flatten());
    let who = |p: i64| if p == me { "You".to_string() } else { named(p).unwrap_or("A player").to_string() };
    let mine = e.seat == me;
    let pick = |a: &'static str, b: &'static str| if mine { a } else { b };
    let other = e.name.as_deref().unwrap_or("A player");
    match e.t.as_str() {
        "sit" => format!("{} {} down to Iliac Hand.", who(e.seat), pick("sit", "sits")),
        "leave" if e.idle => format!(
            "{} removed from the seat: the clock passed {} {idle_turns} turns in a row.",
            if mine { "You are".to_string() } else { format!("{other} is") },
            pick("you", "them"),
        ),
        "leave" => format!("{} {} up.", if mine { "You" } else { other }, pick("stand", "stands")),
        "gone" => {
            format!("{} {} lost the connection. The seat is held for a moment.", who(e.seat), pick("have", "has"))
        }
        "back" => format!("{} {} back at the table.", who(e.seat), pick("are", "is")),
        "game" => holdings_line(e, if e.ranked { " A ranked game." } else { "" }),
        "commit" if mine => {
            if e.timeout {
                "Your time runs out and you pass.".into()
            } else {
                String::new()
            }
        }
        "commit" => {
            format!("{} {}.", who(e.seat), if e.timeout { "runs out of time and passes" } else { "commits" })
        }
        "turn" => format!("Turn {}.", e.turn),
        "unveil" => "The face-down cards are turned up.".into(),
        "end" if e.how == "left" => {
            let l = 1 - e.winner;
            format!("{} {} the game.", who(l), if l == me { "concede" } else { "concedes" })
        }
        "end" if e.how == "void" => "No contest. The game is abandoned.".into(),
        _ => String::new(),
    }
}

/// A watched game's end as the relay keeps it (`last`): the winner's seat (None: drawn), how, the seats' names.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IliacLast {
    pub winner: Option<i64>,
    pub how: String,
    pub names: Vec<Option<String>>,
}

/// `lastLineOf`: a watched game's end, as its watcher hears it.
pub fn last_line_of(last: Option<&IliacLast>) -> Option<String> {
    let last = last?;
    if last.how == "void" {
        return Some("No contest. The game was abandoned.".into());
    }
    let Some(w) = last.winner else { return Some("The game is drawn.".into()) };
    let name = |p: i64| usize::try_from(p).ok().and_then(|i| last.names.get(i).cloned().flatten());
    let wn = name(w).unwrap_or_else(|| "A player".into());
    let ln = name(1 - w).unwrap_or_else(|| "the other".into());
    Some(match last.how.as_str() {
        "left" => format!("{ln} concedes. {wn} wins."),
        "holdings" => format!("{wn} beats {ln} on the holdings."),
        "power" => format!("{wn} beats {ln} on power."),
        _ => format!("{wn} beats {ln}."),
    })
}
