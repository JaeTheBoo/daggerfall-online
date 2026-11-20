//! The bank's rules (`src/systems/banking.js`, DaggerfallBankManager and LoanChecker) and the bank's realm acts
//! (`src/systems/bankActs.js`): the prices, the loan math, the accounts, the deeds, the ship, the window's decisions,
//! the status box and the bank's words.
//!
//! A region is an `i64` (the act law holds it whole, 0..70; every JS caller passes an index). Where the JS throws (a
//! region outside the table) the answer is `Err(BadRegion)`, and what the JS changed before it threw stays changed.
//! The page's online flag is a parameter, never read from the page. The purse is the host's (`Purse`).

// `!(x > 0)` is the JS's test: NaN fails it, as there
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use std::collections::HashMap;

use dfo_items::inventory::GOLD_PIECE_WEIGHT_KG;
use dfo_items::js::{number, to_int32, to_uint32};
use dfo_items::{Item, TemplateBook};
use serde_json::{json, Map, Value};

use crate::js::{floor, locale_en, max, min, num_text, safe_int, trunc};

/// `TRANSACTION_RESULT`: TEXT.RSC record ids for what the bank says, 0 for nothing and 1 for too heavy.
pub mod tr {
    pub const NONE: i32 = 0;
    pub const TOO_HEAVY: i32 = 1;
    pub const PURCHASED_HOUSE: i32 = 282;
    pub const PURCHASED_SHIP: i32 = 283;
    pub const ALREADY_OWN_SHIP: i32 = 284;
    pub const NOT_PORT_TOWN: i32 = 285;
    pub const ALREADY_OWN_HOUSE: i32 = 286;
    pub const NO_HOUSES_FOR_SALE: i32 = 287;
    pub const ALREADY_DEFAULTED: i32 = 288;
    pub const ALREADY_HAVE_LOAN: i32 = 289;
    pub const NOT_ENOUGH_ACCOUNT: i32 = 290;
    pub const DEPOSIT_LOC: i32 = 291;
    pub const NOT_ENOUGH_ACCOUNT_LOC: i32 = 292;
    pub const LOC_REQUEST_TOO_SMALL: i32 = 293;
    pub const OVERPAID_LOAN: i32 = 294;
    pub const LOAN_REQUEST_TOO_HIGH: i32 = 295;
    pub const LOAN_REQUEST_TOO_LOW: i32 = 296;
    pub const BOUNTY_DEFAULT_LOAN: i32 = 297;
    pub const SELL_HOUSE_OFFER: i32 = 298;
    pub const SELL_SHIP_OFFER: i32 = 299;
    pub const NOT_ENOUGH_GOLD: i32 = 454;
    /// Every result with its JS name.
    pub const ALL: [(&str, i32); 21] = [
        ("NONE", NONE),
        ("TOO_HEAVY", TOO_HEAVY),
        ("PURCHASED_HOUSE", PURCHASED_HOUSE),
        ("PURCHASED_SHIP", PURCHASED_SHIP),
        ("ALREADY_OWN_SHIP", ALREADY_OWN_SHIP),
        ("NOT_PORT_TOWN", NOT_PORT_TOWN),
        ("ALREADY_OWN_HOUSE", ALREADY_OWN_HOUSE),
        ("NO_HOUSES_FOR_SALE", NO_HOUSES_FOR_SALE),
        ("ALREADY_DEFAULTED", ALREADY_DEFAULTED),
        ("ALREADY_HAVE_LOAN", ALREADY_HAVE_LOAN),
        ("NOT_ENOUGH_ACCOUNT", NOT_ENOUGH_ACCOUNT),
        ("DEPOSIT_LOC", DEPOSIT_LOC),
        ("NOT_ENOUGH_ACCOUNT_LOC", NOT_ENOUGH_ACCOUNT_LOC),
        ("LOC_REQUEST_TOO_SMALL", LOC_REQUEST_TOO_SMALL),
        ("OVERPAID_LOAN", OVERPAID_LOAN),
        ("LOAN_REQUEST_TOO_HIGH", LOAN_REQUEST_TOO_HIGH),
        ("LOAN_REQUEST_TOO_LOW", LOAN_REQUEST_TOO_LOW),
        ("BOUNTY_DEFAULT_LOAN", BOUNTY_DEFAULT_LOAN),
        ("SELL_HOUSE_OFFER", SELL_HOUSE_OFFER),
        ("SELL_SHIP_OFFER", SELL_SHIP_OFFER),
        ("NOT_ENOUGH_GOLD", NOT_ENOUGH_GOLD),
    ];
}

/// `TRANSACTION_TYPE`: the one amount the bank window asks for at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransactionType {
    None,
    DepositingGold,
    WithdrawingGold,
    WithdrawingLetter,
    DepositingLoc,
    RepayingLoan,
    BorrowingLoan,
    RepayingLoanFromAccount,
    BuyHouse,
    SellHouse,
    BuyShip,
    SellShip,
}

impl TransactionType {
    pub const ALL: [TransactionType; 12] = [
        Self::None,
        Self::DepositingGold,
        Self::WithdrawingGold,
        Self::WithdrawingLetter,
        Self::DepositingLoc,
        Self::RepayingLoan,
        Self::BorrowingLoan,
        Self::RepayingLoanFromAccount,
        Self::BuyHouse,
        Self::SellHouse,
        Self::BuyShip,
        Self::SellShip,
    ];
    /// The JS's name for the type.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::DepositingGold => "Depositing_gold",
            Self::WithdrawingGold => "Withdrawing_gold",
            Self::WithdrawingLetter => "Withdrawing_Letter",
            Self::DepositingLoc => "Depositing_LOC",
            Self::RepayingLoan => "Repaying_loan",
            Self::BorrowingLoan => "Borrowing_loan",
            Self::RepayingLoanFromAccount => "Repaying_loan_from_account",
            Self::BuyHouse => "Buy_house",
            Self::SellHouse => "Sell_house",
            Self::BuyShip => "Buy_ship",
            Self::SellShip => "Sell_ship",
        }
    }
    /// The type by its JS name.
    pub fn from_name(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|t| t.as_str() == s)
    }
}

/// `SHIP_TYPES.None`: no ship, which indexes nothing.
pub const SHIP_NONE: f64 = -1.0;
pub const SHIP_SMALL: f64 = 0.0;
pub const SHIP_LARGE: f64 = 1.0;
pub const SHIP_PRICES: [f64; 2] = [100_000.0, 200_000.0];
pub const SHIP_MODEL_IDS: [f64; 2] = [910.0, 909.0];
pub const SHIP_CAMERA_DIST: [f64; 2] = [-30.0, -50.0];
/// `SHIP_COORDS`: the map pixel each ship sits on.
pub const SHIP_COORDS: [(f64, f64); 2] = [(2.0, 2.0), (5.0, 5.0)];
pub const SHIP_INTERIOR_MAP_IDS: [f64; 2] = [1_050_578.0, 2_102_157.0];
pub const DEED_SELL_MULT: f64 = 0.85;
pub const HOUSE_PRICE_MULT: f64 = 1280.0;
const MINUTES_PER_DAY: f64 = 1440.0;
const DAYS_PER_MONTH: f64 = 30.0;
const DAYS_PER_YEAR: f64 = 360.0;
/// `LOAN_REPAY_MINUTES`: a loan runs one game year.
pub const LOAN_REPAY_MINUTES: f64 = DAYS_PER_YEAR * MINUTES_PER_DAY;
pub const LOAN_MAX_PER_LEVEL: f64 = 50_000.0;
pub const LOC_COMMISSION: f64 = 1.01;
pub const LOC_MINIMUM: f64 = 100.0;
pub const LOAN_MINIMUM: f64 = 100.0;
pub const MINUTES_PER_MONTH: f64 = MINUTES_PER_DAY * DAYS_PER_MONTH;
pub const LOAN_REMINDER_MONTHS: [f64; 3] = [6.0, 3.0, 1.0];
/// `BANK_REGION_COUNT`: every region of Tamriel (`mapsTables.js` REGION_NAMES), the Bay's 62 and the provinces'.
pub const BANK_REGION_COUNT: usize = 71;
/// `HOUSES_PER_REGION` (`net/homeLaw.js` HOME_CAP).
pub const HOUSES_PER_REGION: usize = 3;
pub const MAX_HOUSES_FOR_SALE: f64 = 20.0;
/// `EMPIRE_ACCOUNT_REGION`: online, the one account every branch keeps, at Daggerfall's index.
pub const EMPIRE_ACCOUNT_REGION: i64 = 17;
pub const EMPIRE_LOAN_DIVISOR: f64 = 10.0;
/// `LOAN_AMNESTY` (`net/realm/realmGoldLaw.js`).
pub const LOAN_AMNESTY: f64 = 1.0;
/// `CRIMES.LoanDefault` (`systems/crimes.js`): the crime a default costs.
pub const CRIME_LOAN_DEFAULT: i32 = 15;
pub const CROSSED_DEED_LINES: [&str; 2] =
    ["That came into the realm through customs.", "The bank of the Empire does not buy it back."];
pub const BANKING_STATUS_COLUMNS: [f64; 4] = [0.0, 60.0, 120.0, 180.0];
pub const BANKING_STATUS_HEADERS: [&str; 4] = ["Region", "Account", "Loan", "Loan Due Date"];
pub const NO_ACCOUNT_TEXT: &str = "None";
/// `BUILDING_TYPES.HouseForSale` and House1..House4 (`world/buildingNames.js`).
const HOUSE_FOR_SALE: f64 = 1.0;
const HOUSE1: f64 = 17.0;
const HOUSE4: f64 = 20.0;
/// `LETTER_OF_CREDIT_TEMPLATE` (`systems/inventory.js`).
pub const LETTER_OF_CREDIT_TEMPLATE: i64 = 275;

/// The JS threw: a region outside the account or house table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BadRegion;

// ── prices ───────────────────────────────────────────────────────────

fn ship_at<T: Copy>(table: &[T; 2], ship: f64) -> Option<T> {
    if ship == 0.0 {
        Some(table[0])
    } else if ship == 1.0 {
        Some(table[1])
    } else {
        None
    }
}
// `ship >= 0 ? TABLE[ship] : 0`, NaN where the JS reads past the table (undefined)
fn ship_table(table: &[f64; 2], ship: f64) -> f64 {
    if ship >= 0.0 {
        ship_at(table, ship).unwrap_or(f64::NAN)
    } else {
        0.0
    }
}

/// `shipPrice`: a ship's price, 0 for none.
pub fn ship_price(ship: f64) -> f64 {
    ship_table(&SHIP_PRICES, ship)
}
/// `shipSellPrice`: GetShipSellPrice, truncated.
pub fn ship_sell_price(ship: f64) -> f64 {
    trunc(ship_price(ship) * DEED_SELL_MULT)
}
/// `housePrice`: the model's radius times 1280, truncated.
pub fn house_price(mesh_radius: f64) -> f64 {
    trunc(mesh_radius * HOUSE_PRICE_MULT)
}
/// `houseSellPrice`.
pub fn house_sell_price(mesh_radius: f64) -> f64 {
    trunc(house_price(mesh_radius) * DEED_SELL_MULT)
}
/// `shipModelId`: 0 for none.
pub fn ship_model_id(ship: f64) -> f64 {
    ship_table(&SHIP_MODEL_IDS, ship)
}
/// `shipCameraDist`: 0 for none.
pub fn ship_camera_dist(ship: f64) -> f64 {
    ship_table(&SHIP_CAMERA_DIST, ship)
}

// ── the accounts ─────────────────────────────────────────────────────

/// One region's bank account (`blankAccount`'s shape).
#[derive(Clone, Debug, PartialEq)]
pub struct Account {
    pub region_index: f64,
    pub account_gold: f64,
    pub loan_total: f64,
    pub loan_due_date: f64,
    pub has_defaulted: bool,
}

/// `blankAccount`: a region's account, opened empty.
pub fn blank_account(region_index: usize) -> Account {
    Account {
        region_index: region_index as f64,
        account_gold: 0.0,
        loan_total: 0.0,
        loan_due_date: 0.0,
        has_defaulted: false,
    }
}
/// `createBankAccounts`.
pub fn create_bank_accounts(region_count: usize) -> Vec<Account> {
    (0..region_count).map(blank_account).collect()
}
/// `padRegionTable` for the accounts: a table shorter than the world's regions gets the new regions' blank rows.
pub fn pad_accounts(rows: &mut Vec<Account>) {
    for i in rows.len()..BANK_REGION_COUNT {
        rows.push(blank_account(i));
    }
}

fn at(len: usize, r: i64) -> Option<usize> {
    usize::try_from(r).ok().filter(|&i| i < len)
}

/// `validateRegion`.
pub fn validate_region(len: usize, r: i64) -> bool {
    at(len, r).is_some()
}
/// `goldRegion`: the index whose gold region `r`'s gold moves in: the Empire's online (where the table holds it).
pub fn gold_region(len: usize, r: i64, online: bool) -> i64 {
    if online && validate_region(len, EMPIRE_ACCOUNT_REGION) {
        EMPIRE_ACCOUNT_REGION
    } else {
        r
    }
}
fn acct(accounts: &[Account], r: i64) -> Result<usize, BadRegion> {
    at(accounts.len(), r).ok_or(BadRegion)
}
fn gold_at(accounts: &[Account], r: i64, online: bool) -> Result<usize, BadRegion> {
    acct(accounts, gold_region(accounts.len(), r, online))
}

/// `accountTotal`.
pub fn account_total(accounts: &[Account], r: i64) -> Result<f64, BadRegion> {
    Ok(accounts[acct(accounts, r)?].account_gold)
}
/// `loanedTotal`.
pub fn loaned_total(accounts: &[Account], r: i64) -> Result<f64, BadRegion> {
    Ok(accounts[acct(accounts, r)?].loan_total)
}
/// `loanDueDate`.
pub fn loan_due_date(accounts: &[Account], r: i64) -> Result<f64, BadRegion> {
    Ok(accounts[acct(accounts, r)?].loan_due_date)
}
/// `hasLoan`: false for a bad region.
pub fn has_loan(accounts: &[Account], r: i64) -> bool {
    at(accounts.len(), r).is_some_and(|i| accounts[i].loan_total > 0.0)
}
/// `hasDefaulted`: false for a bad region.
pub fn has_defaulted(accounts: &[Account], r: i64) -> bool {
    at(accounts.len(), r).is_some_and(|i| accounts[i].has_defaulted)
}
/// `setDefaulted`: nothing for a bad region.
pub fn set_defaulted(accounts: &mut [Account], r: i64, defaulted: bool) {
    if let Some(i) = at(accounts.len(), r) {
        accounts[i].has_defaulted = defaulted;
    }
}
/// `bankedGold`: the finite gold every account holds together.
pub fn banked_gold(accounts: &[Account]) -> f64 {
    accounts.iter().fold(0.0, |s, a| s + if a.account_gold.is_finite() { a.account_gold } else { 0.0 })
}

/// `foldEmpireAccounts` over a save's loose JSON: every other branch's finite, non-zero gold moves into the Empire's
/// account. Answers `(gold, branches)`, or None when nothing moved or the save has no Empire account.
pub fn fold_empire_accounts(snap: &mut Value) -> Option<(f64, f64)> {
    let accounts = snap.get_mut("bankAccounts")?.as_array_mut()?;
    let e = EMPIRE_ACCOUNT_REGION as usize;
    if !accounts.get(e).is_some_and(Value::is_object) {
        return None;
    }
    let (mut gold, mut branches) = (0.0, 0.0);
    for i in 0..accounts.len() {
        if i == e {
            continue;
        }
        let Some(g) = accounts[i].as_object().and_then(|a| a.get("accountGold")).and_then(Value::as_f64) else {
            continue;
        };
        if g == 0.0 {
            continue;
        }
        let had = accounts[e].get("accountGold").and_then(Value::as_f64).unwrap_or(0.0);
        accounts[e]["accountGold"] = number(had + g);
        gold += g;
        accounts[i]["accountGold"] = json!(0);
        branches += 1.0;
    }
    (branches > 0.0).then_some((gold, branches))
}

/// `empireAccountLines`: what the character is told when the fold moved `gold` in.
pub fn empire_account_lines(gold: f64) -> Vec<String> {
    if !(gold > 0.0) {
        return vec![];
    }
    vec![
        "The Bank of the Empire keeps one account now,".into(),
        format!("open at every branch. {} gold came in from other regions.", locale_en(gold)),
    ]
}
/// `empireDrawLines`: what the Empire took for an overdue loan.
pub fn empire_draw_lines(taken: f64, region_name: &str) -> Vec<String> {
    if !(taken > 0.0) {
        return vec![];
    }
    let where_ = if region_name.is_empty() { String::new() } else { format!(" in {region_name}") };
    vec!["The Empire takes".into(), format!("{} gold from your account for your loan{where_}.", num_text(taken))]
}
/// `creditMarksSale`: Marks sold at the counter pay into the account. Answers the account's new total.
pub fn credit_marks_sale(accounts: &mut [Account], r: i64, gold: f64, online: bool) -> Result<f64, BadRegion> {
    acct(accounts, r)?;
    let g = gold_at(accounts, r, online)?;
    if !safe_int(gold) || gold <= 0.0 {
        return Ok(accounts[g].account_gold);
    }
    accounts[g].account_gold += gold;
    Ok(accounts[g].account_gold)
}

/// A mod's `CalculateMaxBankLoan` override (`registerMaxBankLoan`): None answers DFU's.
pub type MaxLoanOverride<'a> = Option<&'a dyn Fn(f64) -> Option<f64>>;

/// `calculateMaxBankLoan`: level times 50,000 (or the override's), a tenth of it online.
pub fn calculate_max_bank_loan(level: f64, online: bool, overridden: MaxLoanOverride) -> f64 {
    let cap = overridden.and_then(|f| f(level)).unwrap_or(level * LOAN_MAX_PER_LEVEL);
    if online {
        floor(cap / EMPIRE_LOAN_DIVISOR)
    } else {
        cap
    }
}
/// `calculateBankLoanRepayment`: the amount and its 10%, truncated once.
pub fn calculate_bank_loan_repayment(amount: f64) -> f64 {
    trunc(amount + amount * 0.1)
}

// ── the Empire as one lender ─────────────────────────────────────────

/// `empireLoanRegion`: the first region with a loan, or -1.
pub fn empire_loan_region(accounts: &[Account]) -> i64 {
    accounts.iter().position(|a| a.loan_total > 0.0).map_or(-1, |i| i as i64)
}
/// Why the Empire will not lend (`empireRefusal`): `(result, region)`.
pub fn empire_refusal(accounts: &[Account]) -> Option<(i32, i64)> {
    if let Some(d) = accounts.iter().position(|a| a.has_defaulted) {
        return Some((tr::ALREADY_DEFAULTED, d as i64));
    }
    let loan = empire_loan_region(accounts);
    (loan >= 0).then_some((tr::ALREADY_HAVE_LOAN, loan))
}
/// `empireRefusalLines`: the Empire's words for a refusal another branch caused.
pub fn empire_refusal_lines(result: i32, region_name: &str) -> [String; 2] {
    let where_ = if region_name.is_empty() { "another region" } else { region_name };
    if result == tr::ALREADY_DEFAULTED {
        ["The Empire lends nothing to one".into(), format!("who defaulted on it, in {where_}.")]
    } else {
        ["The Empire lends one loan at a time.".into(), format!("Yours stands in {where_}.")]
    }
}
/// `empireDefaultOwed`: what the defaulted loans still owe.
pub fn empire_default_owed(accounts: &[Account]) -> f64 {
    accounts.iter().fold(0.0, |s, a| s + if a.has_defaulted && a.loan_total > 0.0 { a.loan_total } else { 0.0 })
}
/// `drawEmpireAccounts`: up to `owed` (None: the loan's total) of region `r`'s loan paid from the other accounts in
/// region order. Answers the gold taken.
pub fn draw_empire_accounts(
    accounts: &mut [Account],
    r: i64,
    owed: Option<f64>,
    online: bool,
) -> Result<f64, BadRegion> {
    let owed = match owed {
        Some(o) => o,
        None => accounts[acct(accounts, r)?].loan_total,
    };
    let paid_first = gold_region(accounts.len(), r, online);
    let mut drawn = 0.0;
    let mut i = 0;
    while i < accounts.len() && drawn < owed {
        if i as i64 != paid_first {
            let take = min(owed - drawn, accounts[i].account_gold);
            if take > 0.0 {
                accounts[i].account_gold -= take;
                drawn += take;
            }
        }
        i += 1;
    }
    let loan = acct(accounts, r)?;
    accounts[loan].loan_total -= drawn;
    if accounts[loan].loan_total <= 0.0 {
        accounts[loan].loan_due_date = 0.0;
    }
    Ok(drawn)
}
/// `garnishDeposit`: gold just paid into `r` goes to the defaulted loans first, up to `amount`.
pub fn garnish_deposit(accounts: &mut [Account], r: i64, amount: f64) -> Result<f64, BadRegion> {
    let mut taken = 0.0;
    for l in 0..accounts.len() {
        if !accounts[l].has_defaulted || !(accounts[l].loan_total > 0.0) {
            continue;
        }
        let a = acct(accounts, r)?;
        let take = min(min(accounts[l].loan_total, amount - taken), accounts[a].account_gold);
        if take <= 0.0 {
            break;
        }
        accounts[a].account_gold -= take;
        accounts[l].loan_total -= take;
        if accounts[l].loan_total <= 0.0 {
            accounts[l].loan_due_date = 0.0;
        }
        taken += take;
    }
    Ok(taken)
}
/// `empireGarnishLines`.
pub fn empire_garnish_lines(taken: f64) -> [String; 2] {
    ["The Empire takes".into(), format!("{} gold of it for your default.", num_text(taken))]
}

/// `callInEmpireDebt`'s answer.
#[derive(Clone, Debug, PartialEq)]
pub struct CallIn {
    pub called: f64,
    pub paid: f64,
    pub owed: f64,
    pub unpaid: Vec<usize>,
}

/// `callInEmpireDebt`: the Empire keeps the largest loan up to its own cap's repayment and calls in the rest, paid
/// from the loan's account, the other accounts, then the purse. A call not paid in full falls due at `now_minutes`.
pub fn call_in_empire_debt(
    accounts: &mut [Account],
    player: &mut dyn Purse,
    cap: f64,
    now_minutes: f64,
    online: bool,
) -> CallIn {
    let mut out = CallIn { called: 0.0, paid: 0.0, owed: 0.0, unpaid: vec![] };
    let mut loans: Vec<usize> = (0..accounts.len()).filter(|&i| accounts[i].loan_total > 0.0).collect();
    // `y - x || x - y` over positive totals: the largest first, a tie by region
    loans.sort_by(|&x, &y| {
        accounts[y].loan_total.partial_cmp(&accounts[x].loan_total).unwrap_or(std::cmp::Ordering::Equal).then(x.cmp(&y))
    });
    let kept = calculate_bank_loan_repayment(cap);
    for (n, &r) in loans.iter().enumerate() {
        let call = if n == 0 { max(0.0, accounts[r].loan_total - kept) } else { accounts[r].loan_total };
        if !(call > 0.0) {
            continue;
        }
        let standing = accounts[r].loan_total - call;
        let g = gold_region(accounts.len(), r as i64, online) as usize;
        let own = min(call, accounts[g].account_gold);
        accounts[g].account_gold -= own;
        accounts[r].loan_total -= own;
        if accounts[r].loan_total > standing {
            let owed = accounts[r].loan_total - standing;
            let _ = draw_empire_accounts(accounts, r as i64, Some(owed), online);
        }
        if accounts[r].loan_total > standing {
            accounts[r].loan_total = standing + player.deduct_gold(accounts[r].loan_total - standing);
        }
        out.called += call;
        out.paid += call - (accounts[r].loan_total - standing);
        if accounts[r].loan_total > standing {
            out.owed += accounts[r].loan_total - standing;
            out.unpaid.push(r);
            accounts[r].loan_due_date = now_minutes;
        } else if accounts[r].loan_total <= 0.0 {
            accounts[r].loan_due_date = 0.0;
        }
    }
    out
}

/// `forgiveLoans` over a save's loose JSON: once, every loan, due date and default struck off. Answers
/// `(forgiven, defaulted)`, or None when nothing was forgiven or the amnesty was had.
pub fn forgive_loans(snap: &mut Value) -> Option<(f64, f64)> {
    let obj = snap.as_object_mut()?;
    let had = obj.get("loanAmnesty").and_then(Value::as_f64).filter(|&x| safe_int(x)).unwrap_or(0.0);
    if had >= LOAN_AMNESTY {
        return None;
    }
    obj.insert("loanAmnesty".into(), number(LOAN_AMNESTY));
    let (mut forgiven, mut defaulted) = (0.0, 0.0);
    if let Some(Value::Array(rows)) = obj.get_mut("bankAccounts") {
        for a in rows.iter_mut().filter_map(Value::as_object_mut) {
            let loan = loose_num(a.get("loanTotal"));
            let def = a.get("hasDefaulted") == Some(&Value::Bool(true));
            if !(loan > 0.0) && !def && !dfo_items::js::truthy(a.get("loanDueDate")) {
                continue;
            }
            if loan > 0.0 {
                forgiven += trunc(loan);
            }
            if def {
                defaulted += 1.0;
            }
            a.insert("loanTotal".into(), json!(0));
            a.insert("loanDueDate".into(), json!(0));
            a.insert("hasDefaulted".into(), json!(false));
        }
    }
    (forgiven > 0.0 || defaulted > 0.0).then_some((forgiven, defaulted))
}

// `a.loanTotal > 0` on a loose save: a number compares, a string, boolean or null coerces, an object never passes
fn loose_num(v: Option<&Value>) -> f64 {
    match v {
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(_) | Value::Bool(_) | Value::Null) => dfo_items::js::to_number(v),
        _ => f64::NAN,
    }
}

/// `loanAmnestyLines`: `forgiven` from forgiveLoans' answer, None for no answer.
pub fn loan_amnesty_lines(forgiven: Option<f64>) -> Vec<String> {
    let Some(f) = forgiven else { return vec![] };
    vec![
        if f > 0.0 {
            format!("The Bank of the Empire has forgiven your loan of {} gold.", locale_en(f))
        } else {
            "The Bank of the Empire has forgiven your debt.".into()
        },
        "Its branches will lend to you again.".into(),
    ]
}
/// `empireCallInLines`.
pub fn empire_call_in_lines(called: f64, owed: f64) -> Vec<String> {
    if !(called > 0.0) {
        return vec![];
    }
    let first = format!("The Empire calls in {} gold of your loans.", num_text(called));
    if owed > 0.0 {
        vec![first, format!("{} gold is unpaid: you are in default.", num_text(owed))]
    } else {
        vec![first, "Your accounts and purse have paid it.".into()]
    }
}

// ── the transactions ─────────────────────────────────────────────────

/// The host's purse the transactions take (banking.js's `player`, bankActs.js bankPurseOf).
pub trait Purse {
    /// The coins.
    fn gold(&self) -> f64;
    /// The coins and the letters of credit (GetGoldAmount).
    fn total_gold(&self) -> f64 {
        self.gold()
    }
    /// Spends `n`, answering the shortfall it could not cover (DeductGoldAmount).
    fn deduct_gold(&mut self, n: f64) -> f64;
    fn add_gold(&mut self, n: f64);
    fn wagon_gold(&self) -> f64 {
        0.0
    }
    fn take_wagon_gold(&mut self, _n: f64) {}
    /// Whether the pack holds a letter of credit.
    fn has_letter(&self) -> bool;
    /// The next letter of credit out of the pack, by its value (`value ?? 0`).
    fn take_letter(&mut self) -> Option<f64>;
    /// A letter of credit for `amount` into the pack's front (`letter_of_credit` mints the item).
    fn add_letter(&mut self, amount: f64);
    fn carried_weight_kg(&self) -> f64;
    fn max_encumbrance_kg(&self) -> f64;
}

/// `letterOfCredit` (`systems/inventory.js`): the letter a bank writes.
pub fn letter_of_credit(book: &TemplateBook, value: f64) -> Item {
    let name = book
        .by_index(LETTER_OF_CREDIT_TEMPLATE as f64)
        .and_then(|t| t.name.clone())
        .unwrap_or_else(|| "Letter of credit".into());
    let mut m = Map::new();
    m.insert("group".into(), json!("MiscItems"));
    m.insert("templateIndex".into(), json!(LETTER_OF_CREDIT_TEMPLATE));
    m.insert("name".into(), json!(name));
    m.insert("value".into(), number(value));
    m.insert("stackCount".into(), json!(1));
    Item(m)
}

/// `depositGold`: the wagon counts and is drawn on for the shortfall after the purse.
pub fn deposit_gold(
    accounts: &mut [Account],
    r: i64,
    amount: f64,
    player: &mut dyn Purse,
    online: bool,
) -> Result<i32, BadRegion> {
    acct(accounts, r)?;
    let g = gold_at(accounts, r, online)?;
    let purse = player.gold();
    let wagon = player.wagon_gold();
    if amount > purse + wagon {
        return Ok(tr::NOT_ENOUGH_GOLD);
    }
    accounts[g].account_gold += amount;
    if amount > purse && wagon > 0.0 {
        player.take_wagon_gold(amount - purse);
        player.deduct_gold(purse);
    } else {
        player.deduct_gold(amount);
    }
    if online {
        garnish_deposit(accounts, g as i64, amount)?;
    }
    Ok(tr::NONE)
}

/// `withdrawGold`: refused outright when the coin would be too heavy.
pub fn withdraw_gold(
    accounts: &mut [Account],
    r: i64,
    amount: f64,
    player: &mut dyn Purse,
    online: bool,
) -> Result<i32, BadRegion> {
    acct(accounts, r)?;
    let g = gold_at(accounts, r, online)?;
    if amount > accounts[g].account_gold {
        return Ok(tr::NOT_ENOUGH_ACCOUNT);
    }
    if player.carried_weight_kg() + amount * GOLD_PIECE_WEIGHT_KG > player.max_encumbrance_kg() {
        return Ok(tr::TOO_HEAVY);
    }
    accounts[g].account_gold -= amount;
    player.add_gold(amount);
    Ok(tr::NONE)
}

/// `depositAllLetters`: every letter in the pack, at face value.
pub fn deposit_all_letters(
    accounts: &mut [Account],
    r: i64,
    player: &mut dyn Purse,
    online: bool,
) -> Result<i32, BadRegion> {
    acct(accounts, r)?;
    let g = gold_at(accounts, r, online)?;
    let mut paid = 0.0;
    while let Some(v) = player.take_letter() {
        accounts[g].account_gold += v;
        paid += v;
    }
    if online {
        garnish_deposit(accounts, g as i64, paid)?;
    }
    Ok(tr::NONE)
}

/// `withdrawLetter`: the 1% commission leaves the account; the balance is tested before the minimum.
pub fn withdraw_letter(
    accounts: &mut [Account],
    r: i64,
    amount: f64,
    player: &mut dyn Purse,
    online: bool,
) -> Result<i32, BadRegion> {
    acct(accounts, r)?;
    let g = gold_at(accounts, r, online)?;
    let with_commission = trunc(amount * LOC_COMMISSION);
    if with_commission > accounts[g].account_gold {
        return Ok(tr::NOT_ENOUGH_ACCOUNT_LOC);
    }
    if amount < LOC_MINIMUM {
        return Ok(tr::LOC_REQUEST_TOO_SMALL);
    }
    accounts[g].account_gold -= with_commission;
    player.add_letter(amount);
    Ok(tr::NONE)
}

/// `repayLoan`: answers the result and the amount paid (clamped to the loan on an overpayment). `account_only` is
/// the overdue sweep's arm, which never touches the purse.
pub fn repay_loan(
    accounts: &mut [Account],
    r: i64,
    amount: f64,
    player: &mut dyn Purse,
    account_only: bool,
    online: bool,
) -> Result<(i32, f64), BadRegion> {
    let a = acct(accounts, r)?;
    let g = gold_at(accounts, r, online)?;
    let mut available = accounts[g].account_gold;
    if !account_only {
        available += player.total_gold();
    }
    if !has_loan(accounts, r) {
        return Ok((tr::NONE, amount));
    }
    if amount > available {
        return Ok((tr::NOT_ENOUGH_GOLD, amount));
    }
    let mut result = tr::NONE;
    let mut paid = amount;
    if paid > accounts[a].loan_total {
        result = tr::OVERPAID_LOAN;
        paid = accounts[a].loan_total;
    }
    accounts[a].loan_total -= paid;
    let mut remainder = paid;
    if !account_only {
        remainder = player.deduct_gold(paid);
    }
    if remainder > 0.0 {
        accounts[g].account_gold -= remainder;
    }
    if accounts[a].loan_total <= 0.0 {
        accounts[a].loan_due_date = 0.0;
    }
    Ok((result, paid))
}

/// `borrowLoan`: the account gets `amount`, the loan owes it and 10%, due a year from `now_minutes`.
pub fn borrow_loan(
    accounts: &mut [Account],
    r: i64,
    amount: f64,
    level: f64,
    now_minutes: f64,
    online: bool,
    max_loan_override: MaxLoanOverride,
) -> Result<i32, BadRegion> {
    let a = acct(accounts, r)?;
    if online {
        if let Some((result, _)) = empire_refusal(accounts) {
            return Ok(result);
        }
    }
    if amount < LOAN_MINIMUM {
        return Ok(tr::LOAN_REQUEST_TOO_LOW);
    }
    if amount > calculate_max_bank_loan(level, online, max_loan_override) {
        return Ok(tr::LOAN_REQUEST_TOO_HIGH);
    }
    accounts[a].loan_total += calculate_bank_loan_repayment(amount);
    let g = gold_at(accounts, r, online)?;
    accounts[g].account_gold += amount;
    accounts[a].loan_due_date = now_minutes + LOAN_REPAY_MINUTES;
    Ok(tr::NONE)
}

/// A loan reminder `checkOverdueLoans` raises.
#[derive(Clone, Debug, PartialEq)]
pub struct LoanReminder {
    pub region_index: usize,
    pub owed: f64,
    pub months: f64,
}

/// `checkOverdueLoans`: the reminders that fire on crossing 6, 3 or 1 months left, and the regions overdue.
pub fn check_overdue_loans(accounts: &[Account], last_minutes: f64, minutes: f64) -> (Vec<LoanReminder>, Vec<usize>) {
    let (mut reminders, mut overdue) = (vec![], vec![]);
    for (i, a) in accounts.iter().enumerate() {
        let due = a.loan_due_date;
        if due == 0.0 || due.is_nan() {
            continue;
        }
        if due < minutes {
            overdue.push(i);
            continue;
        }
        let last = trunc((due - last_minutes) / MINUTES_PER_MONTH);
        let now = trunc((due - minutes) / MINUTES_PER_MONTH);
        if now >= last {
            continue;
        }
        if LOAN_REMINDER_MONTHS.iter().any(|&m| last >= m && now < m) {
            reminders.push(LoanReminder { region_index: i, owed: a.loan_total, months: now + 1.0 });
        }
    }
    (reminders, overdue)
}

/// `settleOverdueLoan`'s answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Settled {
    Settled,
    AlreadyDefaulted,
    /// A default: the host costs the crime (`CRIME_LOAN_DEFAULT`).
    Defaulted,
}

/// `settleOverdueLoan`: the account pays what it can (online every branch too); a loan still standing defaults once.
pub fn settle_overdue_loan(
    accounts: &mut [Account],
    r: i64,
    player: &mut dyn Purse,
    online: bool,
) -> Result<Settled, BadRegion> {
    let owed = loaned_total(accounts, r)?;
    let transfer = min(owed, account_total(accounts, gold_region(accounts.len(), r, online))?);
    repay_loan(accounts, r, transfer, player, true, online)?;
    if online && has_loan(accounts, r) {
        draw_empire_accounts(accounts, r, None, online)?;
    }
    if !has_loan(accounts, r) {
        return Ok(Settled::Settled);
    }
    if has_defaulted(accounts, r) {
        return Ok(Settled::AlreadyDefaulted);
    }
    set_defaulted(accounts, r, true);
    Ok(Settled::Defaulted)
}

// ── the window's decisions ───────────────────────────────────────────

/// `bankButtonEnabled`: every button is dead while an amount is asked; Repay (`loan_repay`) also with no loan.
pub fn bank_button_enabled(loan_repay: bool, open: TransactionType, accounts: Option<&[Account]>, r: i64) -> bool {
    if open != TransactionType::None {
        return false;
    }
    !loan_repay || accounts.is_some_and(|a| has_loan(a, r))
}
/// `toggleTransactionInput`: a move only through None.
pub fn toggle_transaction_input(current: TransactionType, next: TransactionType) -> TransactionType {
    if current == next || (current != TransactionType::None && next != TransactionType::None) {
        current
    } else {
        next
    }
}

fn js_space(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}')
        || matches!(c, '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}')
}

/// `Number.parseInt(text, 10)`: NaN where no digit leads.
pub fn parse_int10(text: &str) -> f64 {
    let s = text.trim_start_matches(js_space);
    let (neg, rest) = match s.as_bytes().first() {
        Some(b'-') => (true, &s[1..]),
        Some(b'+') => (false, &s[1..]),
        _ => (false, s),
    };
    let digits = &rest[..rest.bytes().take_while(u8::is_ascii_digit).count()];
    let n: f64 = if digits.is_empty() { f64::NAN } else { digits.parse().unwrap_or(f64::NAN) };
    if neg {
        -n
    } else {
        n
    }
}
/// `parseTransactionAmount`: a whole amount of at least 1, else None (the window does nothing).
pub fn parse_transaction_amount(text: Option<&str>) -> Option<f64> {
    let n = parse_int10(text.filter(|t| !t.is_empty())?);
    (n.is_finite() && n >= 1.0).then_some(n)
}

/// A button's answer before it opens anything (`borrowDecision`, `buyHouseDecision`, `buyShipDecision`).
#[derive(Clone, Debug, PartialEq)]
pub enum Decision {
    /// Refused with the bank's record; `empire_region` the branch the Empire names, `lines` the bank's own words.
    Refuse { result: i32, empire_region: Option<i64>, lines: Vec<String> },
    /// The amount input opens.
    Input(TransactionType),
    /// The purchase list opens.
    Pick,
}

fn refuse(result: i32) -> Decision {
    Decision::Refuse { result, empire_region: None, lines: vec![] }
}

/// `borrowDecision`: a defaulted region is told so first, then a standing loan, then (online) another branch's.
pub fn borrow_decision(accounts: &[Account], r: i64, online: bool) -> Decision {
    if has_defaulted(accounts, r) {
        return refuse(tr::ALREADY_DEFAULTED);
    }
    if has_loan(accounts, r) {
        return refuse(tr::ALREADY_HAVE_LOAN);
    }
    if online {
        if let Some((result, region)) = empire_refusal(accounts) {
            return Decision::Refuse { result, empire_region: Some(region), lines: vec![] };
        }
    }
    Decision::Input(TransactionType::BorrowingLoan)
}
/// `buyHouseDecision`.
pub fn buy_house_decision(houses_full: bool, houses_for_sale: f64) -> Decision {
    if houses_full {
        return Decision::Refuse {
            result: tr::ALREADY_OWN_HOUSE,
            empire_region: None,
            lines: vec![houses_full_text()],
        };
    }
    if houses_for_sale < 1.0 {
        return refuse(tr::NO_HOUSES_FOR_SALE);
    }
    Decision::Pick
}
/// `buyShipDecision`.
pub fn buy_ship_decision(owns_ship: bool, is_port_town: bool) -> Decision {
    if owns_ship {
        return refuse(tr::ALREADY_OWN_SHIP);
    }
    if !is_port_town {
        return refuse(tr::NOT_PORT_TOWN);
    }
    Decision::Pick
}
/// `sellDecision`: owning nothing is a silent no-op (None); else the offer's record and price.
pub fn sell_decision(ship: bool, owns: bool, price: f64) -> Option<(i32, f64)> {
    owns.then_some((if ship { tr::SELL_SHIP_OFFER } else { tr::SELL_HOUSE_OFFER }, price))
}

// ── the status box ───────────────────────────────────────────────────

/// `shortenName`: whole when it fits, else `max_length - 1` UTF-16 units and "...". None is a null name: empty when
/// whole, but the JS cuts `String(null)`, "null".
pub fn shorten_name(name: Option<&str>, max_length: f64) -> String {
    if name.unwrap_or("").encode_utf16().count() as f64 <= max_length {
        return name.unwrap_or("").to_string();
    }
    let units: Vec<u16> = name.unwrap_or("null").encode_utf16().collect();
    let len = units.len() as f64;
    let end = max_length - 1.0;
    let end = if end.is_nan() { 0.0 } else { end.trunc() };
    let end = if end < 0.0 { max(len + end, 0.0) } else { min(end, len) };
    format!("{}...", String::from_utf16_lossy(&units[..end as usize]))
}

/// One row of the banking status box.
#[derive(Clone, Debug, PartialEq)]
pub enum StatusRow {
    /// Four tab-stopped cells `(x, text)`, highlighted for a default.
    Cells { highlight: bool, cells: Vec<(f64, String)> },
    /// A plain line.
    Text(String),
}

/// `bankingStatusRows`: the header, a blank row, a row for every account with gold or a loan, or "None".
/// `region_name` is the shown name (GetLocalizedRegionName); `due_text` the host's due words, None for the date.
// shortcut: English headers only (localizedText's tables are not in this crate), port the text tables to localize.
pub fn banking_status_rows(
    accounts: &[Account],
    region_name: &dyn Fn(usize) -> String,
    due_text: Option<&dyn Fn(f64) -> String>,
) -> Vec<StatusRow> {
    let cells = |texts: [String; 4]| -> Vec<(f64, String)> { BANKING_STATUS_COLUMNS.into_iter().zip(texts).collect() };
    let mut rows = vec![
        StatusRow::Cells { highlight: false, cells: cells(BANKING_STATUS_HEADERS.map(String::from)) },
        StatusRow::Text(String::new()),
    ];
    let mut found = false;
    for (i, a) in accounts.iter().enumerate() {
        if !(a.account_gold > 0.0 || a.loan_total > 0.0) {
            continue;
        }
        let due = a.loan_due_date;
        let due = if due > 0.0 {
            due_text.map_or_else(|| date_string_of_classic_minutes(due), |f| f(due))
        } else {
            String::new()
        };
        rows.push(StatusRow::Cells {
            highlight: a.has_defaulted,
            cells: cells([
                shorten_name(Some(&region_name(i)), 12.0),
                num_text(a.account_gold),
                num_text(a.loan_total),
                due,
            ]),
        });
        found = true;
    }
    if !found {
        rows.push(StatusRow::Text(NO_ACCOUNT_TEXT.into()));
    }
    rows
}

const DAY_NAMES: [&str; 7] = ["Sundas", "Morndas", "Tirdas", "Middas", "Turdas", "Fredas", "Loredas"];
const MONTH_NAMES: [&str; 12] = [
    "Morning Star",
    "Sun's Dawn",
    "First Seed",
    "Rain's Hand",
    "Second Seed",
    "Midyear",
    "Sun's Height",
    "Last Seed",
    "Hearthfire",
    "Frostfall",
    "Sun's Dusk",
    "Evening Star",
];

// shortcut: private copy of src/systems/gameDate.js dateString(dateFromClassicMinutes(m)), English names, whole minutes
// only (dfo-travel's clock is not a dependency); dedupe at merge.
fn date_string_of_classic_minutes(minutes: f64) -> String {
    const EPOCH: f64 = 12_566_016_000.0;
    let all_days = ((EPOCH + minutes * 60.0) / 86_400.0).floor();
    let year = (all_days / DAYS_PER_YEAR).floor();
    let dayno = all_days - year * DAYS_PER_YEAR;
    let month = (dayno / DAYS_PER_MONTH).floor();
    let day = dayno - month * DAYS_PER_MONTH;
    // String(undefined ?? ''): a name past the list is empty
    let name = |list: &[&'static str], i: f64| if i >= 0.0 { list.get(i as usize).copied().unwrap_or("") } else { "" };
    let dom = day + 1.0;
    let suffix = match dom as i64 {
        1 | 21 => "st",
        2 | 22 => "nd",
        3 | 23 => "rd",
        _ => "th",
    };
    format!(
        "{} the {}{} of {}",
        name(&DAY_NAMES, day - (day / 7.0).floor() * 7.0),
        num_text(dom),
        suffix,
        name(&MONTH_NAMES, month)
    )
}

// ── the houses ───────────────────────────────────────────────────────

/// A region's house slot or a deed beside it (`blankHouse`'s shape; `more` the slot's other deeds).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct House {
    pub region_index: f64,
    pub location: String,
    pub map_id: f64,
    pub building_key: f64,
    /// The layout the deed's town stood in when bought (`layoutPins.js` stampLayout); None the classic.
    pub layout: Option<String>,
    /// Came through customs (`crossed`).
    pub crossed: bool,
    pub more: Vec<House>,
}

/// `blankHouse`.
pub fn blank_house(region_index: usize) -> House {
    House { region_index: region_index as f64, ..House::default() }
}
/// `createHouses`.
pub fn create_houses(region_count: usize) -> Vec<House> {
    (0..region_count).map(blank_house).collect()
}
/// `padRegionTable` for the houses.
pub fn pad_houses(rows: &mut Vec<House>) {
    for i in rows.len()..BANK_REGION_COUNT {
        rows.push(blank_house(i));
    }
}

/// A deed by where it is: region `region`'s slot (`at` 0) or its `more[at - 1]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeedRef {
    pub region: usize,
    pub at: usize,
}

/// The deed a reference names.
pub fn deed(houses: &[House], d: DeedRef) -> Option<&House> {
    let slot = houses.get(d.region)?;
    if d.at == 0 {
        Some(slot)
    } else {
        slot.more.get(d.at - 1)
    }
}

/// `regionDeeds` (`net/homeLaw.js` regionDeedsOf): the region's deeds, its slot's own first.
pub fn region_deeds(houses: &[House], r: i64) -> Vec<DeedRef> {
    let Some(region) = at(houses.len(), r) else { return vec![] };
    let slot = &houses[region];
    std::iter::once(slot)
        .chain(slot.more.iter())
        .enumerate()
        .filter(|(_, d)| d.building_key > 0.0)
        .map(|(at, _)| DeedRef { region, at })
        .collect()
}
/// `allDeeds`: every deed, region by region.
pub fn all_deeds(houses: &[House]) -> Vec<DeedRef> {
    (0..houses.len()).flat_map(|r| region_deeds(houses, r as i64)).collect()
}
/// `ownsHouse`.
pub fn owns_house(houses: &[House], r: i64) -> bool {
    !region_deeds(houses, r).is_empty()
}
/// `ownedHouseKey`: the region's slot's key, 0 for none.
pub fn owned_house_key(houses: &[House], r: i64) -> f64 {
    at(houses.len(), r).map_or(0.0, |i| houses[i].building_key)
}
/// `regionHousesFull`.
pub fn region_houses_full(houses: &[House], r: i64) -> bool {
    region_deeds(houses, r).len() >= HOUSES_PER_REGION
}
/// `regionDeedOf`: the region's deed to building `key` of town `map_id` (both compared as the JS's int casts).
pub fn region_deed_of(houses: &[House], r: i64, map_id: f64, key: f64) -> Option<DeedRef> {
    region_deeds(houses, r).into_iter().find(|&d| {
        deed(houses, d)
            .is_some_and(|h| to_int32(h.building_key) == to_int32(key) && to_uint32(h.map_id) == to_uint32(map_id))
    })
}
/// `housesFullText`.
pub fn houses_full_text() -> String {
    format!(
        "You already own {HOUSES_PER_REGION} houses in this region. You must sell one before we can sell you another."
    )
}
/// `houseOfferText`.
pub fn house_offer_text(n: f64, count: f64) -> String {
    format!("This is your house {} of {} in this town.", num_text(n), num_text(count))
}

/// `BAY_PIXEL_IDS` (`world/placeIds.js`): the Bay's pixel ids, 1000 x 500.
const BAY_PIXEL_IDS: u32 = 500_000;
// shortcut: private copy of src/world/placeIds.js isMadePlaceId, dedupe at merge.
fn is_made_place_id(id: f64) -> bool {
    (to_uint32(id) & 0xfffff) >= BAY_PIXEL_IDS
}

/// `deedHeldIn`: a deed stands in a town the port made only if it was bought there; `map_id` None asks no town.
pub fn deed_held_in(slot: &House, map_id: Option<f64>) -> bool {
    match map_id {
        None => true,
        Some(m) => !is_made_place_id(m) || to_uint32(slot.map_id) == to_uint32(m),
    }
}
/// `isHouseOwned`: one of the region's deeds is to building `key`, stands (`stands`, the host's layoutPins
/// recordStands) and is held in the asking town.
pub fn is_house_owned(
    houses: &[House],
    r: i64,
    key: f64,
    map_id: Option<f64>,
    stands: &dyn Fn(&House) -> bool,
) -> bool {
    if !(key > 0.0) {
        return false;
    }
    region_deeds(houses, r)
        .into_iter()
        .filter_map(|d| deed(houses, d))
        .any(|d| d.building_key == key && stands(d) && deed_held_in(d, map_id))
}
/// `townDeeds`: the region's deeds that stand, are held in the town and resolve in its directory (`dir_keys`, the
/// directory's building keys in order). Answers each deed and its building's position in the directory.
pub fn town_deeds(
    houses: &[House],
    r: i64,
    dir_map_id: Option<f64>,
    dir_keys: &[f64],
    stands: &dyn Fn(&House) -> bool,
) -> Vec<(DeedRef, usize)> {
    if dir_keys.is_empty() {
        return vec![];
    }
    region_deeds(houses, r)
        .into_iter()
        .filter_map(|d| {
            let h = deed(houses, d)?;
            if !(stands(h) && deed_held_in(h, dir_map_id)) {
                return None;
            }
            dir_keys.iter().position(|&k| k == h.building_key).map(|b| (d, b))
        })
        .collect()
}
/// `dropDeed`: a `more` deed leaves the list; the slot's own is replaced by the next of `more`, else blanked.
pub fn drop_deed(houses: &mut [House], d: DeedRef) {
    let Some(slot) = houses.get_mut(d.region) else { return };
    if d.at > 0 {
        if d.at - 1 < slot.more.len() {
            slot.more.remove(d.at - 1);
        }
        return;
    }
    let mut more = std::mem::take(&mut slot.more);
    *slot = if more.is_empty() {
        blank_house(d.region)
    } else {
        let mut next = more.remove(0);
        next.region_index = d.region as f64;
        next.more = more;
        next
    };
}

/// What `allocateHouseToPlayer` asks the host to do: discover the building by that name, keep its interior
/// (the deed's map id and key) and write the note.
#[derive(Clone, Debug, PartialEq)]
pub struct Allocated {
    pub deed: DeedRef,
    pub residence_name: String,
    pub note: String,
}

/// The house bought: its building, its town, the town's layout stamp (None the classic layout), and the names the
/// note and the map read (the player's, the region's as shown).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct HouseBuy<'a> {
    pub building_key: f64,
    pub map_id: f64,
    pub location: &'a str,
    pub layout: Option<&'a str>,
    pub player_name: &'a str,
    pub region_name: &'a str,
}

/// `allocateHouseToPlayer`: the region's slot while it holds none, else a deed beside it; None at three or for a
/// region outside the table.
pub fn allocate_house_to_player(houses: &mut [House], r: i64, buy: &HouseBuy) -> Option<Allocated> {
    let region = at(houses.len(), r)?;
    let first_owned = houses[region].building_key > 0.0;
    if first_owned && region_houses_full(houses, r) {
        return None;
    }
    let (d, slot) = if first_owned {
        let more = &mut houses[region].more;
        more.push(blank_house(region));
        let at = more.len();
        (DeedRef { region, at }, &mut more[at - 1])
    } else {
        (DeedRef { region, at: 0 }, &mut houses[region])
    };
    slot.location = buy.location.to_string();
    slot.map_id = buy.map_id;
    slot.building_key = buy.building_key;
    slot.crossed = false;
    slot.layout = buy.layout.filter(|s| !s.is_empty()).map(String::from);
    Some(Allocated {
        deed: d,
        residence_name: format!("{}'s residence", buy.player_name),
        note: format!("Deed to a house in {}, {}.", buy.location, buy.region_name),
    })
}

/// `purchaseHouse`'s answer: the result, the price where one was asked, the allocation on a purchase.
#[derive(Clone, Debug, PartialEq)]
pub struct HousePurchase {
    pub result: i32,
    pub amount: Option<f64>,
    pub allocated: Option<Allocated>,
}

/// `purchaseHouse`: the purse pays first (coins and letters) and the region's own account the shortfall. Online the
/// bank sells none.
pub fn purchase_house(
    accounts: &mut [Account],
    houses: &mut [House],
    r: i64,
    buy: &HouseBuy,
    player: &mut dyn Purse,
    mesh_radius: f64,
    online: bool,
) -> Result<HousePurchase, BadRegion> {
    let none = |result| HousePurchase { result, amount: None, allocated: None };
    if !(buy.building_key > 0.0) {
        return Ok(none(tr::NONE));
    }
    if online {
        return Ok(none(tr::NO_HOUSES_FOR_SALE));
    }
    if region_houses_full(houses, r) {
        return Ok(none(tr::NONE));
    }
    let amount = house_price(mesh_radius);
    let purse = player.total_gold();
    let a = acct(accounts, r)?;
    if amount > purse + accounts[a].account_gold {
        return Ok(HousePurchase { result: tr::NOT_ENOUGH_GOLD, amount: Some(amount), allocated: None });
    }
    accounts[a].account_gold -= player.deduct_gold(amount);
    if at(houses.len(), r).is_none() {
        return Err(BadRegion);
    }
    let allocated = allocate_house_to_player(houses, r, buy);
    Ok(HousePurchase { result: tr::PURCHASED_HOUSE, amount: Some(amount), allocated })
}

/// `sellHouse`'s answer.
#[derive(Clone, Debug, PartialEq)]
pub enum HouseSale {
    None,
    Crossed,
    /// Sold: the price paid in, and the building (map id, key) whose interior and discovery the host drops.
    Sold {
        price: f64,
        map_id: f64,
        building_key: f64,
    },
}

/// `sellHouse`: the deed `deed_ref` (None: the region's slot) sells into the account, only where its building
/// resolved (`found`). `price` None is GetHouseSellPrice of `mesh_radius`.
#[allow(clippy::too_many_arguments)]
pub fn sell_house(
    accounts: &mut [Account],
    houses: &mut [House],
    r: i64,
    mesh_radius: f64,
    found: bool,
    online: bool,
    price: Option<f64>,
    deed_ref: Option<DeedRef>,
) -> Result<HouseSale, BadRegion> {
    let price = price.unwrap_or_else(|| house_sell_price(mesh_radius));
    let Some(d) = deed_ref.or_else(|| at(houses.len(), r).map(|region| DeedRef { region, at: 0 })) else {
        return Ok(HouseSale::None);
    };
    let Some(slot) = deed(houses, d) else { return Ok(HouseSale::None) };
    if !(slot.building_key > 0.0) || !region_deeds(houses, r).contains(&d) {
        return Ok(HouseSale::None);
    }
    if online && slot.crossed {
        return Ok(HouseSale::Crossed);
    }
    if !found {
        return Ok(HouseSale::None);
    }
    let (map_id, building_key) = (slot.map_id, slot.building_key);
    let g = gold_at(accounts, r, online)?;
    accounts[g].account_gold += price;
    drop_deed(houses, d);
    Ok(HouseSale::Sold { price, map_id, building_key })
}

/// `crossedDeedLines` for a house: online, a crossed deed (`deed_ref`, else the region's slot) is not bought back.
pub fn crossed_house_lines(
    houses: &[House],
    r: i64,
    deed_ref: Option<DeedRef>,
    online: bool,
) -> Option<[&'static str; 2]> {
    if !online {
        return None;
    }
    let slot = match deed_ref {
        Some(d) => deed(houses, d),
        None => at(houses.len(), r).map(|i| &houses[i]),
    };
    slot.is_some_and(|s| s.building_key > 0.0 && s.crossed).then_some(CROSSED_DEED_LINES)
}
/// `crossedDeedLines` for the ship.
pub fn crossed_ship_lines(player: &ShipHolder, online: bool) -> Option<[&'static str; 2]> {
    (online && owns_ship(player) && player.ship_crossed).then_some(CROSSED_DEED_LINES)
}

/// A town's buildings as `housesForSale` asks them, each by its position: whether it stands on a model of its own,
/// is someone's already, or is an active quest's site.
#[derive(Default)]
pub struct SaleAsks<'a> {
    pub stands: Option<&'a dyn Fn(usize) -> bool>,
    pub owned: Option<&'a dyn Fn(usize) -> bool>,
    pub quest_site: Option<&'a dyn Fn(usize) -> bool>,
}

/// `housesForSale`: every HouseForSale building, topped up from House1-4 residences that are not a quest's site, to
/// `min(floor(n / 10), 20)`, drawn by an xorshift32 seeded by the town and the month. Answers the positions.
pub fn houses_for_sale(building_types: &[f64], map_id: f64, month: f64, asks: &SaleAsks) -> Vec<usize> {
    let max_for_sale = min(floor(building_types.len() as f64 / 10.0), MAX_HOUSES_FOR_SALE);
    let (mut for_sale, mut candidates) = (vec![], vec![]);
    for (i, &t) in building_types.iter().enumerate() {
        if asks.stands.is_some_and(|f| !f(i)) || asks.owned.is_some_and(|f| f(i)) {
            continue;
        }
        if t == HOUSE_FOR_SALE {
            for_sale.push(i);
        } else if (HOUSE1..=HOUSE4).contains(&t) && !asks.quest_site.is_some_and(|f| f(i)) {
            candidates.push(i);
        }
    }
    let mut seed = (to_int32(map_id * 2_654_435_761.0) ^ to_int32(month + 1.0)) as u32;
    if seed == 0 {
        seed = 1;
    }
    let mut roll = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        f64::from(seed) / 4_294_967_296.0
    };
    let mut c = max_for_sale - for_sale.len() as f64;
    while c > 0.0 && !candidates.is_empty() {
        let pick = floor(roll() * candidates.len() as f64) as usize;
        for_sale.push(candidates.remove(pick));
        c -= 1.0;
    }
    for_sale
}

// ── the ship ─────────────────────────────────────────────────────────

/// The player's ship fields (the entity is the save's envelope).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct ShipHolder {
    /// `ownedShip`; None reads as `SHIP_NONE`.
    pub owned_ship: Option<f64>,
    /// `lentShip`: a quest's ship, the page's own.
    pub lent_ship: Option<f64>,
    /// `shipCrossed`: came through customs.
    pub ship_crossed: bool,
    /// `boatCabinLink`, which a change of ship drops.
    pub boat_cabin_link: Option<Value>,
}

/// `ownedShipType`.
pub fn owned_ship_type(p: &ShipHolder) -> f64 {
    p.owned_ship.unwrap_or(SHIP_NONE)
}
/// `ownsShip`.
pub fn owns_ship(p: &ShipHolder) -> bool {
    owned_ship_type(p) != SHIP_NONE
}
/// `shipCoords`: None with no ship or one past the table.
pub fn ship_coords(p: &ShipHolder) -> Option<(f64, f64)> {
    if owns_ship(p) {
        ship_at(&SHIP_COORDS, owned_ship_type(p))
    } else {
        None
    }
}
/// `assignShipToPlayer`: answers whether the host adds the ship's scenes.
pub fn assign_ship_to_player(p: &mut ShipHolder, ship: f64) -> bool {
    if p.owned_ship != Some(ship) {
        p.boat_cabin_link = None;
    }
    p.owned_ship = Some(ship);
    p.ship_crossed = false;
    ship != SHIP_NONE
}
/// `resetShip`.
pub fn reset_ship(p: &mut ShipHolder) {
    p.owned_ship = Some(SHIP_NONE);
    p.boat_cabin_link = None;
    p.ship_crossed = false;
}
/// `lendShip`: through a realm home (`loans_served`) the lend is the page's own; else the owned ship. Answers
/// whether the host adds the ship's scenes.
pub fn lend_ship(p: &mut ShipHolder, ship: f64, loans_served: bool) -> bool {
    if !loans_served {
        return assign_ship_to_player(p, ship);
    }
    if ship == SHIP_NONE {
        p.lent_ship = None;
        false
    } else {
        p.lent_ship = Some(ship);
        true
    }
}
/// `returnLentShip`.
pub fn return_lent_ship(p: &mut ShipHolder, loans_served: bool) {
    if loans_served {
        p.lent_ship = None;
    } else {
        reset_ship(p);
    }
}
/// `sailingShip`: the owned ship, else the lent one.
pub fn sailing_ship(p: &ShipHolder) -> f64 {
    if owns_ship(p) {
        owned_ship_type(p)
    } else {
        p.lent_ship.unwrap_or(SHIP_NONE)
    }
}
/// `sailsShip`.
pub fn sails_ship(p: &ShipHolder) -> bool {
    sailing_ship(p) != SHIP_NONE
}
/// `sailingShipCoords`.
pub fn sailing_ship_coords(p: &ShipHolder) -> Option<(f64, f64)> {
    if sails_ship(p) {
        ship_at(&SHIP_COORDS, sailing_ship(p))
    } else {
        None
    }
}

/// `purchaseShip`'s answer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ShipPurchase {
    None,
    Refuse(i32),
    /// Bought: the host adds the ship's scenes.
    Purchased {
        price: f64,
    },
}

/// `purchaseShip`: the purse pays first, the account (online the Empire's) the shortfall.
pub fn purchase_ship(
    accounts: &mut [Account],
    r: i64,
    ship: f64,
    holder: &mut ShipHolder,
    purse: &mut dyn Purse,
    online: bool,
) -> Result<ShipPurchase, BadRegion> {
    if ship == SHIP_NONE {
        return Ok(ShipPurchase::None);
    }
    let amount = ship_price(ship);
    let g = gold_at(accounts, r, online)?;
    if amount > purse.total_gold() + accounts[g].account_gold {
        return Ok(ShipPurchase::Refuse(tr::NOT_ENOUGH_GOLD));
    }
    accounts[g].account_gold -= purse.deduct_gold(amount);
    assign_ship_to_player(holder, ship);
    Ok(ShipPurchase::Purchased { price: amount })
}

/// `sellShip`'s answer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ShipSale {
    None,
    Crossed,
    /// Sold: the host drops the ship's scenes (`ship`).
    Sold {
        price: f64,
        ship: f64,
    },
}

/// `sellShip`: the account (online the Empire's) gets the ship's sell price.
pub fn sell_ship(
    accounts: &mut [Account],
    r: i64,
    holder: &mut ShipHolder,
    online: bool,
) -> Result<ShipSale, BadRegion> {
    let ship = owned_ship_type(holder);
    if ship == SHIP_NONE {
        return Ok(ShipSale::None);
    }
    if online && holder.ship_crossed {
        return Ok(ShipSale::Crossed);
    }
    let price = ship_sell_price(ship);
    let g = gold_at(accounts, r, online)?;
    accounts[g].account_gold += price;
    holder.owned_ship = Some(SHIP_NONE);
    holder.boat_cabin_link = None;
    holder.ship_crossed = false;
    Ok(ShipSale::Sold { price, ship })
}

// ── the bank's realm acts (bankActs.js) ──────────────────────────────

/// `accountsOf`: the character's table (a fresh one where it has none), padded to every region, in place.
pub fn accounts_of(rows: &mut Vec<Account>) -> &mut Vec<Account> {
    if rows.is_empty() {
        *rows = create_bank_accounts(BANK_REGION_COUNT);
    }
    pad_accounts(rows);
    rows
}

/// `refusalText`: the bank's words for a result that refuses.
pub fn refusal_text(result: i32) -> &'static str {
    match result {
        tr::NOT_ENOUGH_GOLD => "You do not have that much gold.",
        tr::NOT_ENOUGH_ACCOUNT => "Your account does not hold that much.",
        tr::TOO_HEAVY => "You cannot carry that much gold.",
        tr::NOT_ENOUGH_ACCOUNT_LOC => "Your account cannot pay for the letter and its fee.",
        tr::LOC_REQUEST_TOO_SMALL => "A letter of credit is worth at least 100 gold.",
        tr::LOAN_REQUEST_TOO_HIGH => "The bank will not lend you that much.",
        tr::LOAN_REQUEST_TOO_LOW => "The bank lends at least 100 gold.",
        tr::ALREADY_HAVE_LOAN => "Repay your loan before you borrow again.",
        tr::ALREADY_DEFAULTED => "The bank lends nothing to one who did not repay a loan.",
        tr::ALREADY_OWN_SHIP => "You already own a ship.",
        tr::NOT_PORT_TOWN => "You can buy a ship only in a port town.",
        _ => "The realm refused this change. Try again later.",
    }
}

/// A bank act's answer: `{ ok, text }`.
#[derive(Clone, Debug, PartialEq)]
pub struct ActAnswer {
    pub ok: bool,
    pub text: String,
}

fn yes(text: impl Into<String>) -> ActAnswer {
    ActAnswer { ok: true, text: text.into() }
}
fn no(text: impl Into<String>) -> ActAnswer {
    ActAnswer { ok: false, text: text.into() }
}

/// `answerOf`: NONE is a yes in `done`'s words, anything else the refusal's.
pub fn answer_of(result: i32, done: String) -> ActAnswer {
    if result == tr::NONE {
        yes(done)
    } else {
        no(refusal_text(result))
    }
}

/// The place an act is asked at, as the judge resolved it (`actPlace.js` actPlaceOf).
#[derive(Clone, Debug, PartialEq)]
pub enum ActPlace {
    /// The act carries no seat (the page's own run).
    Unseated,
    /// A seat no reader can place.
    Unknown,
    /// A place: its kind ("interior"...), region and building type (None for no building or no type).
    At { kind: String, region_index: f64, building_type: Option<f64> },
}

/// `BANK_BUILDING`: a bank's building type in the game's files.
pub const BANK_BUILDING: f64 = 3.0;

/// `atBank`: an account's act stands in a bank of its own region (`r`), or carries no seat.
pub fn at_bank(place: &ActPlace, r: f64) -> bool {
    match place {
        ActPlace::Unseated => true,
        ActPlace::Unknown => false,
        ActPlace::At { kind, region_index, building_type } => {
            kind == "interior" && *region_index == r && *building_type == Some(BANK_BUILDING)
        }
    }
}

/// `cabinRow`: the ship's cabin's row in `sceneDecorPaid` (`sceneCache.js` interiorSceneName, BUILDING_KEY_0).
pub fn cabin_row(ship: f64) -> String {
    let map_id = ship_at(&SHIP_INTERIOR_MAP_IDS, ship).map_or_else(|| "undefined".to_string(), num_text);
    format!("DaggerfallInterior [MapID={map_id}, BuildingKey={}]", 1 << 24)
}

// `{g, number}`: en-US grouping where finite, else String(g)
fn gold_words(g: f64) -> String {
    if g.is_finite() {
        locale_en(g)
    } else {
        num_text(g)
    }
}

/// The bank acts' words for what was done (`bank.act.*`), each over its `{g, number}`.
pub fn deposited_text(g: f64) -> String {
    format!("You deposited {} gold.", gold_words(g))
}
pub fn withdrew_text(g: f64) -> String {
    format!("You withdrew {} gold.", gold_words(g))
}
pub const NO_LETTERS_TEXT: &str = "You carry no letters of credit.";
pub const LETTERS_IN_TEXT: &str = "You deposited your letters of credit.";
pub fn letter_out_text(g: f64) -> String {
    format!("The bank wrote you a letter of credit for {} gold.", gold_words(g))
}
pub const NO_LOAN_TEXT: &str = "You have no loan to repay.";
pub fn repaid_text(g: f64) -> String {
    format!("You repaid {} gold of your loan.", gold_words(g))
}
pub fn lent_text(g: f64) -> String {
    format!("The bank lent you {} gold. Repay it within a year.", gold_words(g))
}
pub const SHIP_GOLD_TEXT: &str = "You cannot afford this ship.";
pub const SHIP_BOUGHT_TEXT: &str = "You bought a ship.";
pub const NO_SHIP_TEXT: &str = "You do not own a ship.";
pub const SHIP_CROSSED_TEXT: &str = "The bank does not buy back this ship.";
pub fn ship_sold_text(g: f64) -> String {
    format!("You sold your ship for {} gold.", gold_words(g))
}

/// A bank act as the law reads it (`net/realm/actKinds.js`): `g` the gold, `m`/`c` the held and the sky's minutes,
/// `s` the ship, `port` the port flag.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BankAct {
    Deposit { g: f64 },
    Withdraw { g: f64 },
    DepositLetters,
    Letter { g: f64 },
    Repay { g: f64 },
    Borrow { g: f64, m: Option<f64>, c: Option<f64> },
    ShipBuy { s: f64, port: bool },
    ShipSell,
}

/// The character's fields a bank act reads and writes (the purse aside).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct BankCharacter {
    /// `bankAccounts`; empty for none.
    pub accounts: Vec<Account>,
    /// `level`; None reads 1.
    pub level: Option<f64>,
    pub ship: ShipHolder,
    /// `loanHeldDue`: a loan's due on the held clock.
    pub loan_held_due: Option<f64>,
    /// `sceneDecorPaid`: what the server recorded paid for each scene's decor.
    pub scene_decor_paid: HashMap<String, f64>,
}

/// `BANK_RULES[kind](entity, a)`: an act at region `r` judged on the character. The ship's scenes (the scene cache)
/// are the host's: on a yes to ShipBuy or ShipSell it adds or drops them.
pub fn bank_act(
    who: &mut BankCharacter,
    purse: &mut dyn Purse,
    r: i64,
    act: BankAct,
    place: &ActPlace,
    online: bool,
) -> Result<ActAnswer, BadRegion> {
    let banked = !matches!(act, BankAct::ShipBuy { .. } | BankAct::ShipSell);
    if banked && !at_bank(place, r as f64) {
        return Ok(no(refusal_text(-1)));
    }
    Ok(match act {
        BankAct::Deposit { g } => {
            answer_of(deposit_gold(accounts_of(&mut who.accounts), r, g, purse, online)?, deposited_text(g))
        }
        BankAct::Withdraw { g } => {
            answer_of(withdraw_gold(accounts_of(&mut who.accounts), r, g, purse, online)?, withdrew_text(g))
        }
        BankAct::DepositLetters => {
            if !purse.has_letter() {
                return Ok(no(NO_LETTERS_TEXT));
            }
            answer_of(deposit_all_letters(accounts_of(&mut who.accounts), r, purse, online)?, LETTERS_IN_TEXT.into())
        }
        BankAct::Letter { g } => {
            answer_of(withdraw_letter(accounts_of(&mut who.accounts), r, g, purse, online)?, letter_out_text(g))
        }
        BankAct::Repay { g } => {
            let accounts = accounts_of(&mut who.accounts);
            if !has_loan(accounts, r) {
                return Ok(no(NO_LOAN_TEXT));
            }
            let (mut result, amount) = repay_loan(accounts, r, g, purse, false, online)?;
            if result == tr::OVERPAID_LOAN {
                result = tr::NONE;
            }
            if !has_loan(accounts, r) {
                who.loan_held_due = None;
            }
            answer_of(result, repaid_text(amount))
        }
        BankAct::Borrow { g, m, c } => {
            let level = who.level.unwrap_or(1.0);
            let now = c.filter(|&c| safe_int(c)).unwrap_or(0.0);
            let result = borrow_loan(accounts_of(&mut who.accounts), r, g, level, now, online, None)?;
            if let Some(m) = m.filter(|&m| result == tr::NONE && safe_int(m)) {
                who.loan_held_due = Some(m + LOAN_REPAY_MINUTES);
            }
            answer_of(result, lent_text(g))
        }
        BankAct::ShipBuy { s, port } => {
            if let Decision::Refuse { result, .. } = buy_ship_decision(owns_ship(&who.ship), port) {
                return Ok(no(refusal_text(result)));
            }
            match purchase_ship(accounts_of(&mut who.accounts), r, s, &mut who.ship, purse, online)? {
                ShipPurchase::Refuse(_) => no(SHIP_GOLD_TEXT),
                _ => yes(SHIP_BOUGHT_TEXT),
            }
        }
        BankAct::ShipSell => {
            let ship = owned_ship_type(&who.ship);
            let accounts = accounts_of(&mut who.accounts);
            match sell_ship(accounts, r, &mut who.ship, online)? {
                ShipSale::None => no(NO_SHIP_TEXT),
                ShipSale::Crossed => no(SHIP_CROSSED_TEXT),
                ShipSale::Sold { .. } => {
                    let row = cabin_row(ship);
                    let paid = who.scene_decor_paid.get(&row).copied().unwrap_or(0.0);
                    if paid > 0.0 {
                        let g = gold_at(accounts, r, online)?;
                        accounts[g].account_gold += paid;
                        who.scene_decor_paid.remove(&row);
                    }
                    yes(ship_sold_text(ship_sell_price(ship) + paid))
                }
            }
        }
    })
}
