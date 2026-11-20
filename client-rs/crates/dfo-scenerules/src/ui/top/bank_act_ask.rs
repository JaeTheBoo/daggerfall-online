//! The bank window's acts through a home (`src/ui/bankActAsk.js`): which act each DFU transaction asks, and the ship
//! purchase's arguments. The act itself goes through realmActs (`doAct`), which the servers referee.

use serde_json::{json, Value};

/// `BANK_ACT_OF_TYPE`: DFU's TransactionType (src/systems/banking.js) to the realm act it asks.
pub fn bank_act_of_type(transaction: &str) -> Option<&'static str> {
    match transaction {
        "Depositing_gold" => Some("deposit"),
        "Withdrawing_gold" => Some("withdraw"),
        "Withdrawing_Letter" => Some("letter"),
        "Repaying_loan" => Some("repay"),
        "Borrowing_loan" => Some("borrow"),
        _ => None,
    }
}

/// `shipBuyAsk(s, buy)`'s act arguments: the region the ship list was opened at, the ship, and 1 where it was a port.
pub fn ship_buy_args(region: &Value, port: bool, ship: &Value) -> Value {
    json!({ "r": region, "s": ship, "p": u8::from(port) })
}
