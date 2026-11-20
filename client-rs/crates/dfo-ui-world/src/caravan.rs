//! A caravan on the road, the words and the choice its leader offers (the display side of `src/scenes/caravanHost.js`):
//! the lines a leader says (CARAVAN_LINES) and the rows of the choice the door opens (`offers`). Whether the leader
//! keeps a counter, was robbed, offers escort work and its pay, and whether a journey may go are the rules' answers
//! (the living world's law); a row's press comes back as a [`CaravanPress`] for the caller to send.

/// CARAVAN_LINES.ask.
pub fn ask_line(name: &str) -> String {
    format!("{name}: \"What'll it be, traveler?\"")
}
/// CARAVAN_LINES.hired: `pay` the server's figure.
pub fn hired_line(name: &str, pay: i64) -> String {
    format!("{name}: \"Good. {pay} gold when we're in, more for every fight we win. Keep up.\"")
}
/// CARAVAN_LINES.noCoin.
pub fn no_coin_line(name: &str) -> String {
    format!("{name}: \"I've no more coin this trip.\"")
}
/// CARAVAN_LINES.bandTook.
pub fn band_took_line(name: &str) -> String {
    format!("{name}: \"Coin? The outlaws took every septim we had, and half the goods besides.\"")
}
/// CARAVAN_LINES.yield.
pub fn yield_line(name: &str) -> String {
    format!("{name}: \"Take it! Take what you want - just let us be!\"")
}
/// CARAVAN_LINES.paid and .paidRobbed.
pub fn paid_line(name: &str, gold: i64, robbed: bool) -> String {
    if robbed {
        format!("{name}: \"We're in - robbed, but alive. {gold} gold, as agreed.\"")
    } else {
        format!("{name}: \"We're in, and in one piece. {gold} gold, as agreed.\"")
    }
}
/// CARAVAN_LINES.broken, .turned, .fell, .betrayed: an escort contract's end without pay, by its word.
pub fn unpaid_line(word: &str, name: &str) -> Option<String> {
    Some(match word {
        "broken" => format!("{name} hired you to keep up. The contract is broken."),
        "turned" => format!("{name}'s caravan turned back. There is no pay for a road not finished."),
        "fell" => format!("{name} did not live to pay you."),
        "betrayed" => format!("{name} hired you to keep the caravan, not to turn on it. There is no pay."),
        _ => return None,
    })
}

/// What a row of the leader's choice asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaravanPress {
    /// Open the counter on what the outlaws left (a robbed caravan).
    Take,
    Buy,
    Sell,
    /// Hire on as the caravan's escort.
    Hire,
    /// Travel on with the caravan to its next stop.
    Travel,
    Talk,
    Goodbye,
}

/// The rules' answers the choice is built from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CaravanOffer {
    pub keeps_counter: bool,
    pub robbed: bool,
    /// The escort's pay when the leader offers escort work (and the character holds no contract), else None.
    pub hire_pay: Option<i64>,
    /// The character's contract is this trip's and a journey may go from here.
    pub may_travel: bool,
}

/// One row of the choice: its key code, its label, its press.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CaravanRow {
    pub code: &'static str,
    pub label: String,
    pub press: CaravanPress,
}

/// src/scenes/caravanHost.js `offers`: the choice's rows, or none (the leader opens no choice and the talk goes on).
pub fn caravan_rows(o: &CaravanOffer) -> Vec<CaravanRow> {
    let row = |code, label: &str, press| CaravanRow { code, label: label.into(), press };
    let mut out = Vec::new();
    if o.keeps_counter {
        if o.robbed {
            out.push(row("KeyT", "T - take", CaravanPress::Take));
        } else {
            out.push(row("KeyB", "B - buy", CaravanPress::Buy));
            out.push(row("KeyS", "S - sell", CaravanPress::Sell));
        }
    }
    if let (Some(pay), false) = (o.hire_pay, o.robbed) {
        out.push(row("KeyH", &format!("H - hire on ({pay} gold)"), CaravanPress::Hire));
    }
    if o.may_travel {
        out.push(row("KeyR", "R - travel on with them", CaravanPress::Travel));
    }
    if out.is_empty() {
        return out;
    }
    out.push(row("KeyA", "A - talk", CaravanPress::Talk));
    out.push(row("Escape", "Esc - goodbye", CaravanPress::Goodbye));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_follow_the_offer() {
        assert!(caravan_rows(&CaravanOffer::default()).is_empty());
        let r = caravan_rows(&CaravanOffer { keeps_counter: true, hire_pay: Some(40), ..Default::default() });
        let labels: Vec<_> = r.iter().map(|r| r.label.as_str()).collect();
        assert_eq!(labels, ["B - buy", "S - sell", "H - hire on (40 gold)", "A - talk", "Esc - goodbye"]);
    }
}
