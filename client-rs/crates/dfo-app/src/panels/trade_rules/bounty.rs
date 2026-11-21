//! The bounty board online (pkg-panels-trade): src/scenes/bountyHost.js `boardRows`/`heldRows` over the town the
//! player stands at, through dfo-trades `bounty::host::BountyHost::board_rows` (the JS ported there), with the
//! world's clock, the player's level and the town from what the client already has.

use dfo_trades::bounty::board::{Posting as LawPosting, MINUTES_PER_DAY};
use dfo_trades::bounty::host::{BountyDeps, BountyHost, Pixel, Social, StandOrder, Stood};
use dfo_ui_systems::bounty::{BountyState, Held, ItemRule, NoticeRow, NoticeState, Posting};

/// What the board is read with online.
#[derive(Debug, Clone, PartialEq)]
pub struct BoardAt {
    /// Classic minutes, the world's clock (bountyHost.js deps.now).
    pub now: f64,
    pub level: f64,
    pub px: i64,
    pub py: i64,
    pub town: String,
}

struct NetDeps<'a>(&'a BoardAt, &'a Option<Social>, Vec<String>);

impl BountyDeps for NetDeps<'_> {
    fn now(&self) -> f64 {
        self.0.now
    }
    fn level(&self) -> f64 {
        self.0.level
    }
    fn town_name(&self, px: i64, py: i64) -> String {
        if (px, py) == (self.0.px, self.0.py) {
            self.0.town.clone()
        } else {
            String::new()
        }
    }
    fn site_ok(&self, x: i64, y: i64) -> bool {
        // shortcut: world.js siteOk also refuses quest places and dungeon pixels (provinceQuestPlaces, spawnsDungeon),
        // which the client does not hold; only the world's pixel bound is read (TAMRIEL-WIDE). Upgrade when those
        // tables are on the client.
        dfo_trades::bounty::board::world_pixel_ok(x) && dfo_trades::bounty::board::world_pixel_ok(y)
    }
    fn player_pixel(&self) -> Option<Pixel> {
        Some(Pixel { x: self.0.px, y: self.0.py })
    }
    fn can_stand(&self) -> bool {
        false
    }
    fn stand_pack(&mut self, _o: &StandOrder) -> Option<Stood> {
        None
    }
    fn say(&mut self, line: &str) {
        self.2.push(line.to_string());
    }
    fn social(&self) -> Option<Social> {
        self.1.clone()
    }
    fn show_notice(&mut self, _n: &dfo_trades::bounty::host::Notice) -> bool {
        false
    }
}

fn posting_of(p: &LawPosting) -> Posting {
    Posting {
        id: p.id.clone(),
        slot_key: p.slot_key.clone(),
        title: p.title.clone(),
        tier: p.tier as u32,
        tier_label: p.tier_label.clone(),
        count: p.count.max(0) as u32,
        foes: p.foes.clone(),
        graveyard: p.graveyard,
        dungeon: p.kind == "dungeon",
        far: format!("{} {}", p.far, p.dir),
        gold: p.gold.max(0.0) as u32,
        story: p.story.clone(),
        poster: p.poster.into(),
        map_line: p.map_line.clone(),
        item: ItemRule { condition: p.item.condition, magic: p.item.magic_chance > 0.0 },
        town: p.town.name.clone(),
    }
}

fn state_of(s: &str) -> NoticeState {
    match s {
        "held" => NoticeState::Held,
        "paid" => NoticeState::Paid,
        "full" => NoticeState::Full,
        _ => NoticeState::Open,
    }
}

/// The board's feed: bountyHost.js `openBoard`'s window deps, read as the window draws, over the ledger kept on
/// NetWorld (`trade.bounty_save`) and the hub party's mates (`{ acct, name, p, online }`, their poses' `bq`).
pub struct LiveBounty {
    pub at: BoardAt,
    pub social: Option<Social>,
    pub host: std::cell::RefCell<BountyHost>,
}

impl LiveBounty {
    pub fn with(at: BoardAt, save: Option<&serde_json::Value>, social: Option<Social>) -> Self {
        let mut host = BountyHost::new();
        if let Some(rec) = save {
            host.reset(rec);
        }
        LiveBounty { at, social, host: std::cell::RefCell::new(host) }
    }

    /// bountyHost.js take/drop/share for each press (verb, id), in order: the ledger's new save record and the lines
    /// said (the refusals' words among them).
    pub fn apply(&self, presses: &[(String, String)]) -> (serde_json::Value, Vec<String>) {
        let mut d = NetDeps(&self.at, &self.social, Vec::new());
        let mut h = self.host.borrow_mut();
        for (verb, id) in presses {
            match verb.as_str() {
                "Take" => {
                    if let Err(why) = h.take(&mut d, id) {
                        d.2.push(why.to_string());
                    }
                }
                "Drop" => {
                    h.drop_bounty(&mut d, id);
                }
                "Share" => {
                    h.share(&mut d, id);
                }
                _ => {}
            }
        }
        (h.save_data(), d.2)
    }
}

impl BountyState for LiveBounty {
    fn town(&self) -> String {
        self.at.town.clone()
    }
    /// bountyHost.js `boardRows(town)`.
    fn rows(&self) -> Vec<NoticeRow> {
        let d = NetDeps(&self.at, &self.social, Vec::new());
        let rows = self.host.borrow_mut().board_rows(&d, self.at.px, self.at.py, &self.at.town);
        rows.into_iter()
            .map(|r| {
                let posting = posting_of(&r.posting);
                NoticeRow {
                    held: r.held.map(|(killed, left, shared)| Held {
                        id: posting.id.clone(),
                        posting: posting.clone(),
                        killed: killed.max(0) as u32,
                        left,
                        from: None,
                        shared,
                    }),
                    state: state_of(r.state),
                    mates: r.mates,
                    posting,
                }
            })
            .collect()
    }
    /// bountyHost.js `heldRows()`.
    fn held(&self) -> Vec<Held> {
        let d = NetDeps(&self.at, &self.social, Vec::new());
        self.host
            .borrow_mut()
            .held_rows(&d)
            .into_iter()
            .map(|(id, p, killed, left, shared, from)| Held {
                id,
                posting: posting_of(&p),
                killed: killed.max(0) as u32,
                left,
                from,
                shared,
            })
            .collect()
    }
    /// bountyHost.js `nextDayIn`.
    fn next_day_in(&self) -> f64 {
        MINUTES_PER_DAY - self.at.now.rem_euclid(MINUTES_PER_DAY)
    }
    fn in_party(&self) -> bool {
        self.social.as_ref().is_some_and(|s| s.in_party)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_town_board_reads_its_days_notices() {
        let b = LiveBounty::with(
            BoardAt { now: 3000.0, level: 5.0, px: 200, py: 200, town: "Daggerfall".into() },
            None,
            None,
        );
        let rows = b.rows();
        assert!(!rows.is_empty());
        assert!(rows.iter().all(|r| r.state == NoticeState::Open && r.posting.town == "Daggerfall"));
        assert_eq!(b.next_day_in(), 1440.0 - 120.0);
        // a Take holds it in the ledger's save, and the board read over that save shows it held
        let id = rows[0].posting.id.clone();
        let (save, said) = b.apply(&[("Take".into(), id.clone())]);
        assert!(!said.is_empty());
        let b2 = LiveBounty::with(b.at.clone(), Some(&save), None);
        assert!(b2.held().iter().any(|h| h.id == id));
        let (save, _) = b2.apply(&[("Drop".into(), id.clone())]);
        assert!(LiveBounty::with(b.at.clone(), Some(&save), None).held().is_empty());
    }
}
