//! The bank window's rules (`src/ui/bankWindow.js`): which buttons stand, what each press opens or refuses, which
//! results ask Yes or No and what a Yes runs, the amount the field commits, and the town's houses offered in turn. The
//! banking law is dfo-economy's (`bank`); the panel, the boxes' drawing and the macro pass are the drawing thread's.

use dfo_economy::bank::{
    bank_button_enabled, borrow_decision, buy_house_decision, buy_ship_decision, parse_transaction_amount,
    sell_decision, ship_sell_price, tr, Account, Decision, TransactionType,
};

use super::bank_act_ask::bank_act_of_type;

/// The Marks sale's amount field: the port's own entry, never a DFU transaction type.
pub const MARKS_ENTRY: &str = "marks";
pub const MARKS_COUNTING: &str = "The Bank counts your silver...";
pub const CANNOT_CARRY_GOLD: &str = "You cannot carry that much gold.";
/// TextBox.Numeric, MaxCharacters 9.
pub const AMOUNT_MAX_CHARACTERS: usize = 9;

/// What the amount field is open for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    /// A DFU transaction (None: the field is shut).
    Bank(TransactionType),
    /// The Marks sale.
    Marks,
}

/// The Marks service as the window reads it, where the host has one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MarksSeen {
    pub open: bool,
    /// The silver held (null reads 0).
    pub balance: f64,
    pub pending: bool,
}

/// What a press reads of the window and its host.
#[derive(Debug, Clone, PartialEq)]
pub struct BankSeen<'a> {
    pub accounts: &'a [Account],
    pub region: i64,
    /// The online page (another branch's loan or default refuses a loan here).
    pub online: bool,
    pub field: Field,
    /// A box stands.
    pub boxed: bool,
    pub marks: Option<MarksSeen>,
    /// Online the bank sells no house: the host's words instead.
    pub online_home_lines: Option<Vec<String>>,
    pub houses_full: bool,
    pub houses_for_sale: f64,
    pub owns_ship: bool,
    pub is_port_town: bool,
    /// The ship owned (-1 none).
    pub owned_ship: f64,
    /// RESTORE's words for a ship that came through customs, which the bank does not buy back.
    pub crossed_ship: Option<Vec<String>>,
}

/// `enabled(button)`: the Marks sale stands while the service is open, holds silver, asks nothing, and no field or box
/// is open; every other button is the law's.
pub fn bank_enabled(button: &str, s: &BankSeen) -> bool {
    if button == "sellMarks" {
        return s.marks.is_some_and(|m| m.open && m.balance > 0.0 && !m.pending)
            && s.field == Field::Bank(TransactionType::None)
            && !s.boxed;
    }
    match s.field {
        Field::Bank(t) => bank_button_enabled(button == "loanRepay", t, Some(s.accounts), s.region),
        Field::Marks => false,
    }
}

/// What a press does.
#[derive(Debug, Clone, PartialEq)]
pub enum BankPress {
    /// A dead button.
    Nothing,
    /// The amount field opens for this.
    Open(Field),
    /// The box of this result and amount (0 for none).
    Popup(i32, f64),
    /// A box of the bank's own lines.
    Lines(Vec<String>),
    /// Another branch's loan or default refuses, in the Empire's words of that region.
    EmpireRefusal { result: i32, region: i64 },
    /// The house purchase window opens; a host with none says NO_HOUSES_FOR_SALE.
    OpenHousePurchase,
    /// The ship purchase list opens at this region (and port).
    OpenShipPurchase,
    /// The town's houses are offered in turn (`offer_house`).
    OfferHouses,
}

/// `_button(name)` without its sound: what the press opens, refuses or offers.
/// A refused loan closes the open field in DFU (`_openInput(None)`), but the loan button is dead while a field is open,
/// so the refusal has no field to close.
pub fn bank_button(name: &str, s: &BankSeen) -> BankPress {
    if !bank_enabled(name, s) {
        return BankPress::Nothing;
    }
    let refused = |d: Decision| match d {
        Decision::Refuse { result, empire_region: Some(region), .. } => {
            Some(BankPress::EmpireRefusal { result, region })
        }
        Decision::Refuse { lines, .. } if !lines.is_empty() => Some(BankPress::Lines(lines)),
        Decision::Refuse { result, .. } => Some(BankPress::Popup(result, 0.0)),
        _ => None,
    };
    match name {
        "sellMarks" => BankPress::Open(Field::Marks),
        "depositGold" => BankPress::Open(Field::Bank(TransactionType::DepositingGold)),
        "withdrawGold" => BankPress::Open(Field::Bank(TransactionType::WithdrawingGold)),
        "withdrawLetter" => BankPress::Open(Field::Bank(TransactionType::WithdrawingLetter)),
        "loanRepay" => BankPress::Open(Field::Bank(TransactionType::RepayingLoan)),
        "depositLetters" => BankPress::Popup(tr::DEPOSIT_LOC, 0.0),
        "loanBorrow" => {
            let d = borrow_decision(s.accounts, s.region, s.online);
            match d {
                Decision::Input(t) => BankPress::Open(Field::Bank(t)),
                d => refused(d).unwrap_or(BankPress::Nothing),
            }
        }
        "buyHouse" => {
            if let Some(lines) = &s.online_home_lines {
                return BankPress::Lines(lines.clone());
            }
            // `if (d.lines)`: buyHouseDecision sets lines (even an empty list) only for houses full
            match buy_house_decision(s.houses_full, s.houses_for_sale) {
                Decision::Refuse { result: tr::ALREADY_OWN_HOUSE, lines, .. } => BankPress::Lines(lines),
                d => refused(d).unwrap_or(BankPress::OpenHousePurchase),
            }
        }
        "buyShip" => refused(buy_ship_decision(s.owns_ship, s.is_port_town)).unwrap_or(BankPress::OpenShipPurchase),
        "sellHouse" => BankPress::OfferHouses,
        "sellShip" => {
            if let Some(lines) = &s.crossed_ship {
                return BankPress::Lines(lines.clone());
            }
            match sell_decision(true, s.owned_ship >= 0.0, ship_sell_price(s.owned_ship)) {
                Some((result, price)) => BankPress::Popup(result, price),
                None => BankPress::Nothing,
            }
        }
        _ => BankPress::Nothing,
    }
}

/// The three results that ask Yes or No, and what the Yes runs: the letters' deposit (the realm's `depositLetters`
/// act), the house sale, the ship sale (the realm's `shipSell` act).
pub fn popup_yes(result: i32) -> Option<&'static str> {
    match result {
        tr::DEPOSIT_LOC => Some("depositLetters"),
        tr::SELL_HOUSE_OFFER => Some("sellHouse"),
        tr::SELL_SHIP_OFFER => Some("shipSell"),
        _ => None,
    }
}

/// What the field's Enter commits.
#[derive(Debug, Clone, PartialEq)]
pub enum BankCommit {
    /// Nothing typed that is an amount of at least 1, or a field with no act.
    Nothing,
    /// The Marks sale of this many.
    SellMarks(f64),
    /// The realm act (`deposit`, `withdraw`, `letter`, `repay`, `borrow`) of this amount.
    Act(&'static str, f64),
}

/// `_commit()`: the field shuts either way; a whole amount of at least 1 commits its act.
pub fn bank_commit(field: Field, typed: &str) -> BankCommit {
    let Some(amount) = parse_transaction_amount(Some(typed)) else { return BankCommit::Nothing };
    match field {
        Field::Marks => BankCommit::SellMarks(amount),
        Field::Bank(t) => bank_act_of_type(t.as_str()).map_or(BankCommit::Nothing, |k| BankCommit::Act(k, amount)),
    }
}

/// One house of the town the bank may buy back: its price, or RESTORE's words where it came through customs.
#[derive(Debug, Clone, PartialEq)]
pub struct HouseOffer {
    pub price: f64,
    pub crossed: Option<Vec<String>>,
}

/// What the house offer walk says.
#[derive(Debug, Clone, PartialEq)]
pub enum HouseOfferStep {
    /// Offer house `index` at `price` (SELL_HOUSE_OFFER); `of` the count said beside it when there is more than one.
    Offer { index: usize, price: f64, of: Option<usize> },
    /// The only words: every house came through customs (said only on the first walk).
    Crossed(Vec<String>),
    /// Daggerfall's silence.
    Silent,
}

/// `_offerHouse(offers, from)`: the next house from `from` the bank buys back; No offers the one after.
pub fn offer_house(offers: &[HouseOffer], from: usize) -> HouseOfferStep {
    if let Some((index, o)) = offers.iter().enumerate().skip(from).find(|(_, o)| o.crossed.is_none()) {
        return HouseOfferStep::Offer { index, price: o.price, of: (offers.len() > 1).then_some(offers.len()) };
    }
    match offers.iter().find_map(|o| o.crossed.clone()) {
        Some(lines) if from == 0 => HouseOfferStep::Crossed(lines),
        _ => HouseOfferStep::Silent,
    }
}

/// `_oneHouseOffer()`: Daggerfall's one house a region, as an offer list - RESTORE's words, else owned and resolved in
/// this town's directory, else none.
pub fn one_house_offer(crossed: Option<Vec<String>>, owns: bool, resolved: bool, price: f64) -> Vec<HouseOffer> {
    if crossed.is_some() {
        return vec![HouseOffer { price: 0.0, crossed }];
    }
    if owns && resolved {
        vec![HouseOffer { price, crossed: None }]
    } else {
        vec![]
    }
}
