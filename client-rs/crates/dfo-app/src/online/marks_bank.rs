//! pkg-panels-shops: the bank ledger's silver row over the Marks hooks (bankWindow.js enabled('sellMarks'),
//! _sellMarks; enhancedPorts.js's row words): the row's words and whether it may be pressed, and its Commit asked
//! of the Marks book.

use dfo_intent::Intent;

use super::OnlineWorld;

/// enhancedPorts.js bank row: the label while a sale counts, else the sale's words with the silver held.
fn row_words(balance: i64, pending: bool) -> String {
    if pending {
        "Counting a sale...".into()
    } else {
        format!("Sell silver ({balance})")
    }
}

impl OnlineWorld {
    /// The ledger's silver row: None until the Marks service is read open.
    pub(super) fn marks_row(&self) -> Option<(String, bool)> {
        let m = self.marks_state();
        let balance = m.balance.unwrap_or(0);
        // bankWindow.js enabled('sellMarks'): open, silver held, no sale counting (the window adds no field or box)
        (m.open == Some(true)).then(|| (row_words(balance, m.pending), balance > 0 && !m.pending))
    }

    /// The ledger's ("bankledger", "Commit", ["SellMarks", n]) is the Marks book's sale; a refusal is said.
    pub(super) fn marks_commit(&mut self, intents: &[Intent]) -> Vec<Intent> {
        let mut rest = Vec::new();
        for i in intents {
            match i {
                Intent::Ui(a)
                    if a.screen == "bankledger"
                        && a.verb == "Commit"
                        && a.args.first().is_some_and(|t| t == "SellMarks") =>
                {
                    if let Some(Err(why)) =
                        a.args.get(1).and_then(|n| n.parse::<u64>().ok()).map(|n| self.sell_marks(n))
                    {
                        self.driver.said.push(why);
                    }
                }
                _ => rest.push(i.clone()),
            }
        }
        rest
    }
}

#[cfg(test)]
mod tests {
    use super::row_words;

    #[test]
    fn the_row_says_the_silver_or_the_count() {
        assert_eq!(row_words(12, false), "Sell silver (12)");
        assert_eq!(row_words(12, true), "Counting a sale...");
    }
}
