//! The pause menu's Holdings tab under the Enhanced skins (src/ui/enhanced/enhancedMenu.js `pauseHoldings`): its rail
//! of the sea's pages, the Fleet (src/ui/fleetPage.js) and the Captain (src/ui/captainPage.js), each a short page
//! over the world's rows with a door to its own window (dfo-ui-world's fleet page, dfo-ui-desk's captain's stars).
//! The Stable and the followers' pages are not on this rail yet.

use dfo_ui_enhanced::menu::enhanced_menu::{Block, CardAct, JournalData, JournalRow, MenuData, MenuRequest, PauseTab};

use super::feed::Feed;
use super::{Out, PanelId};

const FLEET: &str = "fleet";
const CAPTAIN: &str = "captain";

/// The tab's journal with page `on` shown, from the feed's rows; a page whose rows are not in shows its line alone.
pub fn journal(feed: &Feed, on: &str) -> JournalData {
    let row = |id: &str, label: &str| JournalRow {
        id: id.into(),
        label: label.into(),
        heading: None,
        done: false,
        timed: false,
    };
    let mut j =
        JournalData { rail: vec![row(FLEET, "Fleet"), row(CAPTAIN, "Captain")], on: on.into(), ..Default::default() };
    if on == CAPTAIN {
        j.detail.push(Block::Name("Captain".into()));
        match &feed.captain {
            Some(c) => {
                let i = &c.captain;
                let mut stats =
                    vec![("Level".to_string(), i.level.to_string()), ("Star points".into(), i.points.to_string())];
                stats.push(("Stars held".into(), c.committed.len().to_string()));
                j.detail.push(Block::Stats(stats));
                if let Some(next) = i.next {
                    j.detail.push(Block::Meter {
                        label: "Captain XP".into(),
                        now: i.xp,
                        max: next,
                        tone: dfo_ui_enhanced::menu::parts::Tone::Gold,
                    });
                }
                j.doors.push(CardAct::new("Stars", CAPTAIN, true));
            }
            None => j.detail.push(Block::Note("Your captain's ledger has not been read yet.".into())),
        }
    } else {
        j.detail.push(Block::Name("Fleet".into()));
        let ships = feed.fleet.as_deref().map(|f| f.ships()).unwrap_or_default();
        if ships.is_empty() {
            j.detail.push(Block::Note("You hold no ships.".into()));
        } else {
            for s in &ships {
                let (state, _) = dfo_ui_world::fleet::where_words(s);
                j.detail.push(Block::Entry(format!("{} ({}): {state}", s.label, s.hull_name)));
            }
            j.doors.push(CardAct::new("Open the fleet", FLEET, true));
        }
    }
    j
}

/// A Holdings press: the tab chosen or left, a page of its rail, a page's door. None for a press it does not answer.
pub fn act(d: &mut MenuData, r: &MenuRequest, feed: &Feed) -> Option<Out> {
    let holdings = d.pause_tab == PauseTab::Holdings;
    match r {
        MenuRequest::PauseTab(PauseTab::Holdings) => {
            d.pause_tab = PauseTab::Holdings;
            d.journal = journal(feed, FLEET);
        }
        // the tab left: its journal goes with it
        MenuRequest::PauseTab(_) if holdings => {
            d.journal = JournalData::default();
            return None;
        }
        MenuRequest::JournalPage(id) if holdings => d.journal = journal(feed, id),
        MenuRequest::JournalAct(id) if holdings && id == FLEET => return Some(Out::Open(PanelId::Fleet)),
        MenuRequest::JournalAct(id) if holdings && id == CAPTAIN => return Some(Out::Open(PanelId::Captain)),
        _ => return None,
    }
    Some(Out::None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_holdings_rail_opens_the_fleet_and_the_stars() {
        let mut feed = Feed::default();
        let save = serde_json::json!({ "modData": {
            "Fleet": { "ships": [{ "uid": "a1", "hull": 2, "variant": 1, "title": true, "port": { "name": "Wayrest" } }] },
            "Captain": { "tree": ["helm"] } } });
        feed.fleet = crate::online::sea::SaveFleet::of(Some(&save)).map(|f| Box::new(f) as Box<_>);
        feed.captain = crate::online::sea::captain_sky(Some(&save));
        let mut d = crate::panels::samples::enh::menu::data(
            dfo_ui_enhanced::menu::enhanced_menu::Mode::Pause,
            dfo_ui_enhanced::menu::enhanced_menu::Section::Home,
        );
        assert_eq!(act(&mut d, &MenuRequest::JournalAct(FLEET.into()), &feed), None, "not on the tab");
        assert_eq!(act(&mut d, &MenuRequest::PauseTab(PauseTab::Holdings), &feed), Some(Out::None));
        assert_eq!(d.journal.rail.len(), 2);
        assert!(d.journal.detail.contains(&Block::Entry("Small Ship 'II' (Small Ship): Laid up".into())));
        assert_eq!(act(&mut d, &MenuRequest::JournalAct(FLEET.into()), &feed), Some(Out::Open(PanelId::Fleet)));
        act(&mut d, &MenuRequest::JournalPage(CAPTAIN.into()), &feed);
        assert!(d.journal.detail.contains(&Block::Stats(vec![
            ("Level".into(), "1".into()),
            ("Star points".into(), "0".into()),
            ("Stars held".into(), "1".into())
        ])));
        assert_eq!(act(&mut d, &MenuRequest::JournalAct(CAPTAIN.into()), &feed), Some(Out::Open(PanelId::Captain)));
        assert_eq!(act(&mut d, &MenuRequest::PauseTab(PauseTab::Stats), &feed), None);
        assert!(d.journal.rail.is_empty());
    }
}
