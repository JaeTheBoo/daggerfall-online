//! Customs' words (src/systems/realmCustoms.js): what customs settled, said before and after an offline character
//! comes into the realm, and what it gave back. The settling itself (`applyCustoms`, `cardCustoms`,
//! `reclaimCustomsDeeds`) reads realmGoldLaw's and cardWorthLaw's books, which no crate ports yet.

use crate::js::number_to_string as n2s;

/// `LEVELING_CROSS_LINE`.
pub mod leveling_cross_line {
    pub const BEFORE: &str = "Online characters level the classic way: this character will level by its skills from here on, starting from its current level.";
    pub const AFTER: &str = "Online, this character levels the classic way, by its skills.";
    pub const SWITCHED: &str = "Online characters now level the classic way: you will level by your skills from here on, starting from your current level.";
}

/// `CUSTOMS_PROMISE`.
pub const CUSTOMS_PROMISE: [&str; 3] = [
    "Your online homes and your guild place come with you.",
    "Your offline character stays exactly as it is, loans and gold included, and keeps playing offline.",
    "A character comes into the realm once.",
];

/// What `reclaimCustomsDeeds` gave back.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Reclaimed {
    pub houses: Vec<String>,
    pub ship: bool,
    pub pieces: f64,
}

/// `reclaimLines(back)`.
pub fn reclaim_lines(back: Option<&Reclaimed>) -> Vec<String> {
    let Some(b) = back.filter(|b| !b.houses.is_empty() || b.ship) else { return Vec::new() };
    let mut what: Vec<String> = if b.ship { vec!["your ship".into()] } else { Vec::new() };
    what.extend(b.houses.iter().map(|l| if l.is_empty() { "your house".into() } else { format!("your house in {l}") }));
    let many = b.houses.len() + usize::from(b.ship) > 1;
    vec![format!(
        "Customs had kept back {}. {} yours again, with every piece in {}. The realm's bank does not buy back what came through customs.",
        what.join(" and "),
        if many { "They are" } else { "It is" },
        if many { "them" } else { "it" }
    )]
}

/// What `applyCustoms` settled, as `customsLines` reads it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Settled {
    pub called: f64,
    pub owed: f64,
    pub wealth: f64,
    pub allowance: f64,
    pub taken: f64,
    /// `house` or `ship`, each deed that crossed.
    pub crossed: Vec<String>,
    pub fleet: f64,
    pub rest_kept: f64,
    pub cards_kept: f64,
    pub card_worth: f64,
    pub card_allowance: f64,
    pub decks_short: f64,
}

/// `customsLines(settled, { before })`: the lines before the crossing carry the promise after them.
pub fn customs_lines(s: &Settled, before: bool) -> Vec<String> {
    let mut lines = Vec::new();
    let pick = |a: &str, b: &str| if before { a.to_string() } else { b.to_string() };
    if s.called > 0.0 {
        let (c, o) = (n2s(s.called), n2s(s.owed));
        lines.push(match (before, s.owed > 0.0) {
            (true, true) => format!("Customs will call in {c} gold of loans; {o} cannot be paid and falls due."),
            (true, false) => format!("Customs will call in {c} gold of loans and pay them from your bank and purse."),
            (false, true) => format!("Customs called in {c} gold of loans; {o} could not be paid and falls due."),
            (false, false) => format!("Customs called in {c} gold of loans, and they are paid."),
        });
    }
    if s.taken > 0.0 {
        let (w, a, t) = (n2s(s.wealth), n2s(s.allowance), n2s(s.taken));
        lines.push(if before {
            format!("You carry {w} gold; the realm lets a character of this level bring {a}. {t} will stay behind.")
        } else {
            format!("You carried {w} gold; the realm lets a character of this level bring {a}. {t} stays behind.")
        });
    }
    let houses = s.crossed.iter().filter(|d| *d == "house").count();
    let parts: Vec<String> = [
        if s.crossed.iter().any(|d| d == "ship") { "your ship".to_string() } else { String::new() },
        match houses {
            0 => String::new(),
            1 => "your house".into(),
            h => format!("{h} houses"),
        },
    ]
    .into_iter()
    .filter(|p| !p.is_empty())
    .collect();
    let what = parts.join(" and ");
    if !what.is_empty() {
        let mut c = what.chars();
        let cap: String = c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default();
        lines.push(format!(
            "{cap} {} with you, every piece in {}; the realm's bank does not buy back what comes through customs.",
            pick("will come", "came"),
            if s.crossed.len() > 1 { "them" } else { "it" }
        ));
    }
    if s.fleet > 0.0 {
        let boats = if s.fleet == 1.0 { "Your boat".into() } else { format!("Your {} boats", n2s(s.fleet)) };
        lines.push(format!(
            "{boats} {} with you; no shipyard in the realm buys a boat that comes through customs.",
            pick("will come", "came")
        ));
    }
    if s.rest_kept > 0.0 {
        lines.push(format!(
            "Your rest supplies {} with your offline character. They are not yet sold in the realm.",
            pick("will stay", "stayed")
        ));
    }
    if s.cards_kept > 0.0 {
        lines.push(format!(
            "Your cards are worth {} gold; the realm lets a character of this level bring {}. {} {}, the dearest, {} with your offline character.",
            n2s(s.card_worth),
            n2s(s.card_allowance),
            n2s(s.cards_kept),
            if s.cards_kept == 1.0 { "card" } else { "cards" },
            pick("will stay", "stayed")
        ));
    }
    if s.decks_short > 0.0 {
        let decks = if s.decks_short == 1.0 { "One deck".into() } else { format!("{} decks", n2s(s.decks_short)) };
        let name = if before {
            "will name"
        } else if s.decks_short == 1.0 {
            "names"
        } else {
            "name"
        };
        lines.push(format!(
            "{decks} in your binder {name} cards that {} behind; the table deals a deck only when your binder holds every card it names.",
            pick("stay", "stayed")
        ));
    }
    if lines.is_empty() {
        lines.push(pick("Customs finds nothing to settle.", "Customs found nothing to settle."));
    }
    if before {
        lines.extend(CUSTOMS_PROMISE.iter().map(|s| s.to_string()));
    }
    lines
}
