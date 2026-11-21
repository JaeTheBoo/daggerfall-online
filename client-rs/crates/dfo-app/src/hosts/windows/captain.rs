//! The captain's page (src/scenes/captainPageHost.js): each crown's rank with its perks by notoriety, the letter of
//! marque's days left, the log's lines, and the stars' window (dfo-ui-desk's `captain`). The ledger is the world's;
//! the office's contracts and charts are its own rows.

use dfo_sysb::naval::captain_ledger::{log_lines, perks_of, Perks, PERKS_REFUSED_AT};
use serde_json::Value;

use super::WinOut;
use crate::panels::PanelId;

pub const SCREEN: &str = "captain";

pub const UNPORTED: &[(&str, &str)] = &[
    (
        "captain",
        "src/systems/naval/captainLedger.js:createCaptainLedger (crowns, marque, tree: the world's ledger rows)",
    ),
    ("captain", "src/scenes/naval/navalOffice.js:pageContracts, pageCharts (the office's rows)"),
];

// shortcut: the page's rows (a crown, the marque, the log) wait on the captain pane's feed; read them there.
/// A crown's row on the page.
#[allow(dead_code)]
#[derive(Clone, Debug, PartialEq)]
pub struct CrownRow {
    pub crown: String,
    pub rank: f64,
    pub notoriety: f64,
    pub perks: Perks,
}

#[derive(Default)]
pub struct CaptainPage;

impl CaptainPage {
    /// A crown's row: its perks refused at `PERKS_REFUSED_AT` notoriety.
    #[allow(dead_code)]
    pub fn crown(crown: &str, rank: f64, notoriety: f64) -> CrownRow {
        CrownRow { crown: crown.into(), rank, notoriety, perks: perks_of(rank, notoriety) }
    }

    #[allow(dead_code)]
    pub const REFUSED_AT: f64 = PERKS_REFUSED_AT;

    /// The letter's days left at `at` (the captain's minutes): at least one while it stands.
    #[allow(dead_code)]
    pub fn marque_days(until: f64, at: f64) -> f64 {
        ((until - at) / 1440.0).ceil().max(1.0)
    }

    /// The log's lines (the ledger's `log`).
    #[allow(dead_code)]
    pub fn log(log: &Value) -> Vec<(String, String)> {
        log_lines(log)
    }

    /// `openStars()`: the stars' window.
    pub fn open_stars(&self) -> WinOut {
        WinOut { opens: vec![PanelId::Captain], ..Default::default() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_marque_has_a_day_at_least_and_the_stars_open() {
        assert_eq!(CaptainPage::marque_days(100.0, 99.0), 1.0);
        assert_eq!(CaptainPage::marque_days(1440.0 * 3.0 + 1.0, 0.0), 4.0);
        assert_eq!(CaptainPage.open_stars().opens, vec![PanelId::Captain]);
        let r = CaptainPage::crown("Wayrest", 2.0, PERKS_REFUSED_AT);
        assert_eq!(r.perks, perks_of(2.0, PERKS_REFUSED_AT));
    }
}
