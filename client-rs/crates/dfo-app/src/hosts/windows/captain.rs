//! The captain's page (src/scenes/captainPageHost.js): each crown's rank with its perks by notoriety, the letter of
//! marque's days left, the office's contracts and charts, the log's lines, and the stars' window (dfo-ui-desk's
//! `captain`). The ledger is dfo-rulesn's (`CaptainLedger`, read back from the save); the office's rows dfo-rulesn's
//! `office_page`; the page itself dfo-ui-panes' `captain` model.

use dfo_rulesn::ledger::CaptainLedger;
use dfo_rulesn::office_page::{page_charts, page_contracts};
use dfo_sysb::naval::captain_ledger::{log_lines, perks_of, PERKS_REFUSED_AT};
use dfo_sysb::naval::captain_tree::xp_for_level;
use dfo_ui_panes::captain::{CaptainModel, Crown, Entry, Perks, Stars};
use serde_json::Value;

use super::WinOut;
use crate::panels::PanelId;

pub const SCREEN: &str = "captain";

pub const UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct CaptainPage;

impl CaptainPage {
    /// The letter's days left at `at` (the captain's minutes): at least one while it stands.
    pub fn marque_days(until: f64, at: f64) -> f64 {
        ((until - at) / 1440.0).ceil().max(1.0)
    }

    /// `model()`: the page's rows over the ledger `l` at the captain's minute `at`, each crown's notoriety read by
    /// `notoriety` (the sea fight's).
    pub fn model(l: &CaptainLedger, at: f64, notoriety: &dyn Fn(&str) -> f64) -> CaptainModel {
        let at = at.floor();
        let crowns = l
            .crowns()
            .into_iter()
            .map(|c| {
                let n = notoriety(c.crown);
                let p = perks_of(c.rank.rank as f64, n);
                Crown {
                    crown: c.crown.into(),
                    ruler: c.ruler.into(),
                    standing: c.standing,
                    rank: c.rank.rank as u32,
                    title: c.rank.title.into(),
                    floor: c.rank.at.is_finite().then_some(c.rank.at),
                    next: c.next.map(|(r, _)| (r.at, r.title.to_string())),
                    refused: n >= PERKS_REFUSED_AT,
                    perks: Some(Perks {
                        yard: p.yard,
                        pay: p.pay,
                        offers: p.offers as u32,
                        marque: p.marque,
                        admiralty: p.admiralty,
                        seasoned: p.seasoned,
                        relief: p.relief,
                    }),
                }
            })
            .collect();
        let marque = l.marque(at).map(|(crown, until)| (crown, Self::marque_days(until, at) as u32));
        let contracts = page_contracts(&l.contracts(), at)
            .into_iter()
            .map(|k| Entry {
                title: k.title.as_str().unwrap_or_default().into(),
                state: Some(k.state),
                line: Some(k.line).filter(|s| !s.is_empty()),
            })
            .collect();
        let charts = page_charts(&l.charts())
            .into_iter()
            .map(|(title, line)| Entry { title, state: None, line: Some(line).filter(|s| !s.is_empty()) })
            .collect();
        let c = l.captain();
        let stars = Stars {
            level: c.level as u32,
            xp: c.xp,
            next: c.next,
            floor: xp_for_level(c.level),
            points: c.points as u32,
            set: l.tree().len().saturating_sub(1) as u32,
        };
        CaptainModel { stars: Some(stars), can_open: true, crowns, marque, contracts, charts, log: log_lines(l.log()) }
    }

    /// The page's model from a save's captain ledger (`modData.Captain`), None before the save is read.
    pub fn of_save(save: Option<&Value>, notoriety: &dyn Fn(&str) -> f64) -> Option<CaptainModel> {
        let save = save?;
        let mut l = CaptainLedger::new();
        l.restore_save_data(save.pointer("/modData/Captain").unwrap_or(&Value::Null));
        let at = save.get("classicMinutes").and_then(Value::as_f64).unwrap_or(0.0);
        Some(Self::model(&l, at, notoriety))
    }

    /// `openStars()`: the stars' window.
    pub fn open_stars(&self) -> WinOut {
        WinOut { opens: vec![PanelId::Captain], ..Default::default() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_marque_has_a_day_at_least_and_the_stars_open() {
        assert_eq!(CaptainPage::marque_days(100.0, 99.0), 1.0);
        assert_eq!(CaptainPage::marque_days(1440.0 * 3.0 + 1.0, 0.0), 4.0);
        assert_eq!(CaptainPage.open_stars().opens, vec![PanelId::Captain]);
    }

    #[test]
    fn the_page_reads_the_saves_ledger_crowns_marque_and_log() {
        let save = json!({ "classicMinutes": 1000.0, "modData": { "Captain": {
            "standing": { "Wayrest": 20 },
            "marque": { "crown": "Wayrest", "until": 1000.0 + 1440.0 * 2.0 + 5.0 },
        } } });
        let hunted = |c: &str| if c == "Wayrest" { PERKS_REFUSED_AT } else { 0.0 };
        let m = CaptainPage::of_save(Some(&save), &hunted).expect("a model");
        assert_eq!(m.crowns.len(), 3);
        let w = m.crowns.iter().find(|c| c.crown == "Wayrest").expect("Wayrest's row");
        assert!(w.refused);
        assert_eq!((w.standing, w.title.as_str()), (20.0, "Sworn Captain"));
        assert_eq!(m.marque, Some(("Wayrest".into(), 3)));
        assert!(!m.log.is_empty());
        assert!(m.stars.as_ref().is_some_and(|s| s.level >= 1 && s.set == 0));
        assert!(CaptainPage::of_save(None, &|_| 0.0).is_none());
    }
}
