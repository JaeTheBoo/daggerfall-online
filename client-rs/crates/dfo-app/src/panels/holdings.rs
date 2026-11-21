//! The pause menu's Holdings tab under the Enhanced skins (src/ui/enhanced/enhancedMenu.js `pauseHoldings`): its rail
//! of the sea's pages, the Fleet (src/ui/fleetPage.js) and the Captain (src/ui/captainPage.js), each a short page
//! over the world's rows with a door to its own window (dfo-ui-world's fleet page, dfo-ui-desk's captain's stars).
//! The Stable and the followers' pages are not on this rail yet.

use dfo_ui_enhanced::menu::enhanced_menu::{Block, CardAct, JournalData, JournalRow, MenuData, MenuRequest, PauseTab};

use super::feed::Feed;
use super::{Out, PanelId};

const FLEET: &str = "fleet";
const CAPTAIN: &str = "captain";
const SHIPYARD: &str = "shipyard";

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
        match &feed.captain_page {
            Some(m) => captain_blocks(&mut j, m, feed.captain.is_some()),
            None => j.detail.push(Block::Note("Your standing at sea is shown once you are in the game.".into())),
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
        // a departure from the JS, whose shipyard opens from the port's yard alone (portHost.js, not stood online):
        // while a port town's counter is fed, the Fleet page opens it too
        if feed.shipyard.is_some() {
            j.doors.push(CardAct::new("Shipyard", SHIPYARD, false));
        }
    }
    j
}

/// src/ui/captainPage.js `drawCaptainPage` as the tab's blocks: the stars' card, each crown's rank and favours, the
/// letter of marque, the contracts, the treasure charts and the log. `stars` is whether the stars' window has its rows.
fn captain_blocks(j: &mut JournalData, m: &dfo_ui_panes::captain::CaptainModel, stars: bool) {
    use dfo_ui_enhanced::menu::parts::Tone;
    use dfo_ui_panes::captain::{level_meter, perk_words, standing_meter};
    let d = &mut j.detail;
    if let Some(s) = &m.stars {
        d.push(Block::Divider(format!("The Captain's Stars - Level {}", s.level)));
        let mtr = level_meter(s);
        d.push(Block::Meter { label: "XP".into(), now: mtr.now, max: mtr.max, tone: Tone::Gold });
        d.push(Block::Note(mtr.label));
        let left = s.points.saturating_sub(s.set);
        d.push(Block::Para(if left > 0 {
            format!("{} of {} stars set - {left} to spend.", s.set, s.points)
        } else {
            format!("{} of {} stars set.", s.set, s.points)
        }));
        d.push(Block::Para(
            "Master stars improve your ships' speed, steering, cargo, hull and trade prices. Commander stars improve \
             guns, shot and boarding. Your captain's level also opens metal refits, from Steel at level 3 up to Daedric."
                .into(),
        ));
        if m.can_open && stars {
            j.doors.push(CardAct::new("Open the stars", CAPTAIN, true));
        }
    }
    let d = &mut j.detail;
    d.push(Block::Note(
        "The Bay's three crowns rank you by your deeds at sea. Defeating pirates in their waters and finishing their \
         harbor contracts raises your rank. Piracy against their ships lowers it. Each rank brings favors in that \
         crown's harbors."
            .into(),
    ));
    for c in &m.crowns {
        d.push(Block::Divider(format!("{} - {}", c.crown, c.title)));
        d.push(Block::Meta(vec![format!("{}'s waters - standing {}", c.ruler, c.standing)]));
        let mtr = standing_meter(c.standing, c.floor, c.next.as_ref().map(|(a, t)| (*a, t.as_str())));
        d.push(Block::Meter { label: "Rank".into(), now: mtr.now, max: mtr.max, tone: Tone::Verdigris });
        d.push(Block::Note(mtr.label));
        let words = perk_words(c.perks.as_ref());
        if c.refused {
            d.push(Block::Para("Your notoriety in these waters is too high for any favors in its harbors.".into()));
        } else if !words.is_empty() {
            d.push(Block::Para(format!("In its harbors: {words}.")));
        }
    }
    if let Some((crown, days)) = &m.marque {
        let w = if *days == 1 { "day" } else { "days" };
        d.push(Block::Para(format!(
            "Sailing under {crown}'s letter of marque ({days} {w} left). {crown} counts its rivals' ships as lawful \
             prizes, though their own crowns still call it piracy. {crown}'s own ships are not prizes."
        )));
    }
    for (head, list) in [("Contracts", &m.contracts), ("Treasure charts", &m.charts)] {
        if list.is_empty() {
            continue;
        }
        d.push(Block::Divider(format!("{head} ({})", list.len())));
        for k in list {
            let state = k.state.as_deref().map(|s| format!(" ({s})")).unwrap_or_default();
            d.push(Block::Entry(format!("{}{state}", k.title)));
            if let Some(l) = &k.line {
                d.push(Block::Meta(vec![l.clone()]));
            }
        }
    }
    d.push(Block::Divider("The log".into()));
    d.push(Block::Stats(m.log.clone()));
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
        // the Fleet page's door (holdingsPages.js `openFleet` -> fleetHost.js), the pause put down first
        MenuRequest::JournalAct(id) if holdings && id == FLEET => {
            return Some(Out::SendClose(super::ask(PanelId::Fleet, "open", Vec::new())))
        }
        MenuRequest::JournalAct(id) if holdings && id == SHIPYARD => {
            return Some(Out::SendClose(super::ask(PanelId::Shipyard, "open", Vec::new())))
        }
        // captainPageHost.js `openStars`, the pause put down first (the menu's `door`)
        MenuRequest::JournalAct(id) if holdings && id == CAPTAIN => {
            return Some(Out::SendClose(super::ask(PanelId::Captain, "openStars", Vec::new())))
        }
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
            "Fleet": { "ships": [{ "uid": 11, "hull": 1, "variant": 1, "title": true, "port": { "name": "Wayrest" } }] },
            "Captain": { "tree": ["helm"] } } });
        feed.fleet = crate::online::sea::SaveFleet::of(Some(&save)).map(|f| Box::new(f) as Box<_>);
        feed.captain = crate::online::sea::captain_sky(Some(&save));
        feed.captain_page = crate::hosts::windows::captain::CaptainPage::of_save(Some(&save), &|_| 0.0);
        let mut d = crate::panels::samples::enh::menu::data(
            dfo_ui_enhanced::menu::enhanced_menu::Mode::Pause,
            dfo_ui_enhanced::menu::enhanced_menu::Section::Home,
        );
        assert_eq!(act(&mut d, &MenuRequest::JournalAct(FLEET.into()), &feed), None, "not on the tab");
        assert_eq!(act(&mut d, &MenuRequest::PauseTab(PauseTab::Holdings), &feed), Some(Out::None));
        assert_eq!(d.journal.rail.len(), 2);
        assert!(d.journal.detail.contains(&Block::Entry("Large Boat 'II' (Large Boat): Laid up".into())));
        assert_eq!(
            act(&mut d, &MenuRequest::JournalAct(FLEET.into()), &feed),
            Some(Out::SendClose(crate::panels::ask(PanelId::Fleet, "open", Vec::new())))
        );
        act(&mut d, &MenuRequest::JournalPage(CAPTAIN.into()), &feed);
        assert!(d.journal.detail.contains(&Block::Divider("The Captain's Stars - Level 1".into())));
        assert!(d.journal.detail.contains(&Block::Divider("Wayrest - Unsworn".into())));
        assert!(d.journal.detail.contains(&Block::Divider("The log".into())));
        assert_eq!(d.journal.doors, vec![CardAct::new("Open the stars", CAPTAIN, true)]);
        assert_eq!(
            act(&mut d, &MenuRequest::JournalAct(CAPTAIN.into()), &feed),
            Some(Out::SendClose(crate::panels::ask(PanelId::Captain, "openStars", Vec::new())))
        );
        assert_eq!(act(&mut d, &MenuRequest::PauseTab(PauseTab::Stats), &feed), None);
        assert!(d.journal.rail.is_empty());
    }
}
