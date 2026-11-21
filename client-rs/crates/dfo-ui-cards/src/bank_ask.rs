//! The bank's acts through a home's realm (src/ui/bankActAsk.js): which act a bank transaction asks for, and the ship buy.
//! The realm's acts and their answers are the server's (realmActs); this answers the request to send.

/// `BANK_ACT_OF_TYPE`: a bank transaction's act, by DFU's TransactionType name.
pub fn bank_act_of_type(t: &str) -> Option<&'static str> {
    match t {
        "Depositing_gold" => Some("deposit"),
        "Withdrawing_gold" => Some("withdraw"),
        "Withdrawing_Letter" => Some("letter"),
        "Repaying_loan" => Some("repay"),
        "Borrowing_loan" => Some("borrow"),
        _ => None,
    }
}

/// A bank act to send through the home's realm entity.
#[derive(Debug, Clone, PartialEq)]
pub enum BankAsk {
    /// `bankAsk(kind, amount)`.
    Act { kind: &'static str, amount: i64 },
    /// `shipBuyAsk`: a ship by its index in the region's list, at a port (`port`), bought or sold.
    Ship { region: i32, ship: i32, port: bool, buy: bool },
}

/// The ship list's place, kept from when the bank opened its list (`shipListAt`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ShipListAt {
    pub region: i32,
    pub port: bool,
}

impl ShipListAt {
    pub fn ask(&self, ship: i32, buy: bool) -> BankAsk {
        BankAsk::Ship { region: self.region, ship, port: self.port, buy }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acts() {
        assert_eq!(bank_act_of_type("Borrowing_loan"), Some("borrow"));
        assert_eq!(bank_act_of_type("Buy_house"), None);
        let at = ShipListAt { region: 17, port: true };
        assert_eq!(at.ask(2, true), BankAsk::Ship { region: 17, ship: 2, port: true, buy: true });
    }
}
