//! The bounty host (src/scenes/bountyHost.js `createBountyHost`), stood over dfo-trades `bounty::host::BountyHost`: its
//! `tick` each frame (the lapse, the party's word, the packs, the next notice), reaching the world through
//! [`BountyDeps`] as the JS host does through its deps.
//!
//! CLIENT-DECIDES (dfo-trades names the JS lines): a hunt's pack is stood by the page and its kills counted off the
//! page's foes. The Rust client stands no pack (`can_stand` false): the game server stands and counts them.
//! Not wired: the board's window (Take, Drop, Share), the party's word, the purse's home and the save; the ledger
//! starts empty each run, so the tick has nothing to lapse until a board hands it a bounty.

use dfo_trades::bounty::host::{BountyDeps, BountyHost as Law, Notice, Pixel, StandOrder, Stood};

use super::{HostFrame, HostOut};

/// The minutes in a classic day.
const DAY_MINUTES: f64 = 1440.0;

pub struct BountyHost {
    pub law: Law,
    /// The world's clock in classic minutes, counted from the minute of the day the view tells (a day is added each
    /// time the minute wraps).
    days: f64,
    last_minute: Option<f64>,
}

impl Default for BountyHost {
    fn default() -> Self {
        BountyHost { law: Law::new(), days: 0.0, last_minute: None }
    }
}

struct Deps<'a, 'b> {
    now: f64,
    f: &'a HostFrame<'b>,
    out: &'a mut HostOut,
}

impl BountyDeps for Deps<'_, '_> {
    fn now(&self) -> f64 {
        self.now
    }
    fn level(&self) -> f64 {
        // shortcut: the view carries no character level; the board's postings are sized by it once a board stands
        1.0
    }
    fn town_name(&self, px: i64, py: i64) -> String {
        match &self.f.view.place {
            Some(p @ dfo_intent::Place::Exterior { location, .. })
                if p.pixel().is_some_and(|(x, y)| (i64::from(x), i64::from(y)) == (px, py)) =>
            {
                location.clone()
            }
            _ => String::new(),
        }
    }
    fn site_ok(&self, _x: i64, _y: i64) -> bool {
        false
    }
    fn player_pixel(&self) -> Option<Pixel> {
        let (x, y) = self.f.view.place.as_ref()?.pixel()?;
        Some(Pixel { x: i64::from(x), y: i64::from(y) })
    }
    fn can_stand(&self) -> bool {
        false
    }
    fn stand_pack(&mut self, _o: &StandOrder) -> Option<Stood> {
        None
    }
    fn say(&mut self, line: &str) {
        self.out.says.push(line.to_owned());
    }
    fn show_notice(&mut self, n: &Notice) -> bool {
        // shortcut: the reward's window is not ported; its title and heading are said on the message stack
        self.out.says.push(format!("{}: {}", n.title, n.heading));
        true
    }
}

impl BountyHost {
    /// The world's clock, classic minutes.
    pub fn now(&mut self, minute: f64) -> f64 {
        if self.last_minute.is_some_and(|m| minute < m) {
            self.days += 1.0;
        }
        self.last_minute = Some(minute);
        self.days * DAY_MINUTES + minute
    }

    /// `tick(dt)`: indoors and out, as world.js ticks it.
    pub fn tick(&mut self, f: &HostFrame, out: &mut HostOut) {
        let now = self.now(f64::from(f.view.minute));
        let mut d = Deps { now, f, out };
        self.law.tick(&mut d, f.dt);
    }
}
