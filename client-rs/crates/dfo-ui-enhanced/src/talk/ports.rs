//! The ported windows' specs, ported from `src/ui/enhanced/enhancedPorts.js` (`PORT_SPECS`): each builds the
//! `PortView` the classic window shows, from the state the app reads off it. Acts are names the app maps to the
//! classic press (the JS's `at(win, rect)`) or method.
//!
//! Departures: the potion maker, item enchanter, spellmaker and spell shop are not built here yet; the bank's
//! Silver rows come in already worded (the app owns `marksText` and the day's caps).

use dfo_ui::TexId;

use crate::talk::port::{Block, PortButton, PortSize, PortView};

/// The kinds `PORT_SPECS` holds.
pub const PORT_KINDS: [&str; 10] =
    ["guild", "coven", "bank", "bankpurchase", "transport", "daedra", "potion", "itemmaker", "spellmaker", "spellshop"];

/// The guild service rows the classic window adds (`REFORGE_ROW`, `LIFT_ROW`, `HEAL_CURSE_ROW`).
pub const REFORGE_ROW: &str = "Reforge";
pub const LIFT_ROW: &str = "Lift Curse";
pub const HEAL_CURSE_ROW: &str = "Heal Curse";
/// `EMPIRE_BANK_OF`.
pub const EMPIRE_BANK_OF: &str = "the Empire";

fn actions(items: Vec<PortButton>) -> Block {
    Block::Actions { items, column: true }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct GuildState {
    pub title: Option<String>,
    pub member: bool,
    /// `rankNeeds` for a member, `wayBack` for a stranger.
    pub needs: Option<Vec<String>>,
    /// `serviceLabel(service)`, empty when it has none.
    pub service: String,
    pub heal_curse: bool,
    pub reforge: bool,
    pub lift: bool,
}

pub fn guild(w: &GuildState) -> PortView {
    let mut items = Vec::new();
    if !w.member {
        items.push(PortButton::new("Join guild", "join").primary(true));
    }
    items.push(PortButton::new("Talk", "talk"));
    let service = if w.service.is_empty() { "Service" } else { &w.service };
    items.push(PortButton::new(service, "service").primary(w.member));
    if w.heal_curse {
        items.push(PortButton::new(HEAL_CURSE_ROW, "healCurse"));
    }
    if w.reforge {
        items.push(PortButton::new(REFORGE_ROW, "reforge"));
    } else if w.lift {
        items.push(PortButton::new(LIFT_ROW, "lift"));
    }
    let mut blocks = Vec::new();
    if let Some(rows) = &w.needs {
        blocks.push(Block::Text { rows: rows.clone(), center: false });
    }
    blocks.push(actions(items));
    PortView {
        kind: "guild".into(),
        title: w.title.clone().unwrap_or_else(|| "Guild Hall".into()),
        sub: (if w.member { "Member" } else { "Not a member" }).into(),
        size: PortSize::Narrow,
        blocks,
        foot: vec![PortButton::new("Exit", "exit")],
    }
}

pub fn coven() -> PortView {
    PortView {
        kind: "coven".into(),
        title: "Witches' Coven".into(),
        sub: "The daedra answer here".into(),
        size: PortSize::Narrow,
        blocks: vec![actions(vec![
            PortButton::new("Talk", "talk"),
            PortButton::new("Summon daedra", "summon").primary(true),
            PortButton::new("Quest", "quest"),
        ])],
        foot: vec![PortButton::new("Exit", "exit")],
    }
}

/// `TRANSACTION_TYPE` as the bank's entry field names it (`BANK_FIELD_LABEL`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BankEntry {
    Deposit,
    Withdraw,
    Letter,
    Repay,
    Borrow,
    Marks,
    Other,
}

pub fn bank_field_label(e: BankEntry) -> &'static str {
    match e {
        BankEntry::Deposit => "Amount to deposit",
        BankEntry::Withdraw => "Amount to withdraw",
        BankEntry::Letter => "Letter of credit for",
        BankEntry::Repay => "Amount to repay",
        BankEntry::Borrow => "Amount to borrow",
        BankEntry::Marks => "Silver to sell",
        BankEntry::Other => "Amount",
    }
}

/// The bank's buttons, by the classic rect's name.
pub const BANK_GOLD: [(&str, &str); 4] = [
    ("depositGold", "Deposit gold"),
    ("withdrawGold", "Withdraw gold"),
    ("depositLetters", "Deposit letters"),
    ("withdrawLetter", "Letter of credit"),
];
pub const BANK_LOANS: [(&str, &str); 6] = [
    ("loanRepay", "Repay loan"),
    ("loanBorrow", "Borrow"),
    ("buyHouse", "Buy house"),
    ("sellHouse", "Sell house"),
    ("buyShip", "Buy ship"),
    ("sellShip", "Sell ship"),
];

/// The Silver group, online: its stats rows, the sell press's words and whether it may sell.
pub type Silver = (Vec<(String, String)>, String, bool);

#[derive(Debug, Clone, PartialEq, Default)]
pub struct BankState {
    pub online: bool,
    pub city: Option<String>,
    pub region_name: Option<String>,
    /// The account row's label (`Empire account`, `Account in <region>` or `Account balance`) is the app's.
    pub account_label: String,
    pub account: String,
    /// `Banked in <region>` rows.
    pub elsewhere: Vec<(String, String)>,
    pub inventory: String,
    pub loan_due: String,
    pub loan_by: String,
    /// Rect names `w.enabled` refuses.
    pub refused: Vec<String>,
    pub silver: Option<Silver>,
    /// The open entry and its typed value.
    pub entry: Option<(BankEntry, String)>,
}

pub fn bank(w: &BankState) -> PortView {
    let busy = w.entry.is_some();
    let btn = |(name, label): &(&str, &str)| {
        PortButton::new(*label, *name).disabled(busy || w.refused.iter().any(|r| r == name))
    };
    let mut stats = vec![(w.account_label.clone(), w.account.clone(), false)];
    stats.extend(w.elsewhere.iter().map(|(a, b)| (a.clone(), b.clone(), false)));
    stats.push(("Gold carried".into(), w.inventory.clone(), false));
    let owed = w.loan_due.trim().parse::<f64>().is_ok_and(|n| n > 0.0);
    stats.push(("Loan owed".into(), w.loan_due.clone(), owed));
    stats.push(((if w.online { "Loan due" } else { "Loan due by" }).into(), w.loan_by.clone(), false));
    let group = |title: &str, items: Vec<PortButton>| Block::Group {
        title: Some(title.into()),
        blocks: vec![actions(items)],
        card: true,
    };
    let mut blocks = vec![
        Block::Stats(stats),
        Block::Cols(vec![
            vec![group("Gold", BANK_GOLD.iter().map(btn).collect())],
            vec![group("Loans & property", BANK_LOANS.iter().map(btn).collect())],
        ]),
    ];
    if let Some((rows, label, may)) = &w.silver {
        blocks.push(Block::Group {
            title: Some("Silver".into()),
            blocks: vec![
                Block::Stats(rows.iter().map(|(a, b)| (a.clone(), b.clone(), false)).collect()),
                actions(vec![PortButton::new(label.clone(), "sellMarks").disabled(!may)]),
            ],
            card: true,
        });
    }
    if let Some((e, value)) = &w.entry {
        blocks.push(Block::Field {
            label: Some(bank_field_label(*e).into()),
            value: value.clone(),
            active: true,
            placeholder: String::new(),
            button: None,
        });
    }
    let title = match (&w.city, w.online) {
        (_, true) => format!("Bank of {EMPIRE_BANK_OF}"),
        (Some(c), false) => format!("Bank of {c}"),
        (None, false) => "The Bank".into(),
    };
    let sub = if w.online { w.city.clone().or_else(|| w.region_name.clone()) } else { w.region_name.clone() };
    PortView {
        kind: "bank".into(),
        title,
        sub: sub.unwrap_or_default(),
        size: PortSize::Medium,
        blocks,
        foot: if busy {
            vec![PortButton::new("Confirm", "confirm").key("Enter").primary(true), PortButton::new("Cancel", "cancel")]
        } else {
            vec![PortButton::new("Exit", "exit")]
        },
    }
}

/// `bankPurchase`: the rows are `priceText(item)`; a row's act is `select:<i>`.
pub fn bank_purchase(ships: bool, rows: &[String], selected: i32, first: usize) -> PortView {
    use crate::talk::port::PortItem;
    let items = rows
        .iter()
        .enumerate()
        .map(|(i, r)| PortItem {
            label: r.clone(),
            on: i as i32 == selected,
            act: Some(format!("select:{i}")),
            ..PortItem::default()
        })
        .collect();
    PortView {
        kind: "bankpurchase".into(),
        title: (if ships { "Ships for sale" } else { "Houses for sale" }).into(),
        sub: String::new(),
        size: PortSize::Narrow,
        blocks: vec![Block::Rows {
            title: None,
            items,
            empty: "Nothing is for sale here.".into(),
            first,
            max_h: Some(320.0),
        }],
        foot: vec![
            PortButton::new("Buy", "buy").key("B").primary(true).disabled(selected < 0),
            PortButton::new("Exit", "exit"),
        ],
    }
}

/// `w.enabled` of the transport window; `dragon` carries `transportDragonText()`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TransportState {
    pub horse: bool,
    pub cart: bool,
    pub ship: bool,
    pub dragon: Option<String>,
}

pub fn transport(w: &TransportState) -> PortView {
    let mut items = vec![
        PortButton::new("On foot", "Foot"),
        PortButton::new("Horse", "Horse").disabled(!w.horse),
        PortButton::new("Cart", "Cart").disabled(!w.cart),
        PortButton::new("Ship", "Ship").disabled(!w.ship),
    ];
    if let Some(d) = &w.dragon {
        items.push(PortButton::new(d.clone(), "Dragon"));
    }
    PortView {
        kind: "transport".into(),
        title: "Transport".into(),
        sub: "How will you travel?".into(),
        size: PortSize::Narrow,
        blocks: vec![actions(items)],
        foot: vec![PortButton::new("Exit", "Escape")],
    }
}

/// The daedra speaking: its name, picture, the chunk of words, and whether it asks or is done.
pub fn daedra(
    name: Option<&str>,
    frame: Option<TexId>,
    chunk: &[String],
    last_chunk: bool,
    answer_given: bool,
) -> PortView {
    let foot = if last_chunk && !answer_given {
        vec![PortButton::new("Accept", "KeyY").key("Y").primary(true), PortButton::new("Refuse", "KeyN").key("N")]
    } else {
        vec![PortButton::new(if last_chunk { "Close" } else { "Continue" }, "continue").primary(true)]
    };
    PortView {
        kind: "daedra".into(),
        title: name.unwrap_or("A daedra answers").into(),
        sub: String::new(),
        size: PortSize::Wide,
        blocks: vec![Block::Canvas(frame), Block::Text { rows: chunk.to_vec(), center: true }],
        foot,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::talk::common::{inside, test_view::views};
    use crate::talk::port::{sheet, PortRequest};

    fn hits(v: &crate::sheet::View, p: &PortView) -> Vec<String> {
        sheet(v, p)
            .items
            .iter()
            .filter_map(|i| match i {
                crate::sheet::Item::Hit { req: PortRequest::Act(a), .. } => Some(a.clone()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn specs_lay_out_and_press() {
        let g = guild(&GuildState {
            member: false,
            service: String::new(),
            reforge: true,
            lift: true,
            ..Default::default()
        });
        let Block::Actions { items, .. } = &g.blocks[0] else { panic!() };
        assert_eq!(
            items.iter().map(|b| b.label.as_str()).collect::<Vec<_>>(),
            ["Join guild", "Talk", "Service", "Reforge"]
        );
        let b = bank(&BankState {
            entry: Some((BankEntry::Borrow, "12".into())),
            loan_due: "30".into(),
            ..Default::default()
        });
        assert_eq!(b.title, "The Bank");
        let t = transport(&TransportState::default());
        let p = bank_purchase(true, &["Small ship  10000".into()], -1, 0);
        for v in views() {
            for view in [&g, &coven(), &b, &t, &p, &daedra(None, None, &["Will you?".into()], true, false)] {
                assert!(inside(&v, &sheet(&v, view)), "{} at {}x{}", view.kind, v.w, v.h);
            }
            let th = hits(&v, &t);
            assert!(th.contains(&"Foot".into()) && !th.contains(&"Horse".into()), "a disabled mode has no press");
            let bh = hits(&v, &b);
            assert!(bh.contains(&"confirm".into()) && !bh.contains(&"depositGold".into()), "busy: only the entry");
            assert!(!hits(&v, &p).contains(&"buy".into()));
        }
    }
}
