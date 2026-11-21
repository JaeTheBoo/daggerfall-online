//! The client-run quest machine stood in the app (src/scenes/quest/questBridge.js `createQuestBridge`'s frame,
//! src/scenes/questWorld.js its world): the machine made once over the quest pack's tables, ticked at
//! TICKS_PER_SECOND of real time (the timer drops its excess on fire, as QuestMachine.Update), and after each tick
//! the lens's look: the journal's quests as the map marks, the tracker and the Find read them.
//!
//! The machine's rules are dfo-quest's; the pack is dfo-rulesg's. CLIENT-DECIDES: the acts that pay or change the
//! character go out as requests (world.rs).

pub mod foe;
pub mod lens;
pub mod ql_letters; // pkg-panels-open
pub mod questline;
pub mod world;

use dfo_intent::{Player, Tracker};
use dfo_quest::{Dice, Formatting, Machine, Quest};
use dfo_ui_marks::quest::{quest_title_of, Find, QuestView};
use serde_json::Value;

use lens::{entry_target, QuestWhere};
use world::{ClientWorld, QuestActs};

/// src/systems/quest/machine.js TICKS_PER_SECOND.
pub const TICKS_PER_SECOND: f64 = 10.0;

/// The engine's dice (the JS's Math.random): mulberry32 off a seed.
struct Roll(u32);

impl Dice for Roll {
    fn draw(&mut self, _site: &str) -> f64 {
        self.0 = self.0.wrapping_add(0x6d2b_79f5);
        let mut t = self.0;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        (t ^ (t >> 14)) as f64 / 4_294_967_296.0
    }
}

/// The feed's quest rows: the views, the followed quest's id, each Find's world pixel.
pub type FeedRows = (Vec<QuestView>, Option<String>, Vec<(Find, (i64, i64))>);

/// One quest as the lens looked at it after the last tick: its view and its latest entry's lines.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Looked {
    pub view: QuestView,
    pub lines: Vec<String>,
}

/// The quest machine's host.
pub struct QuestHost {
    pub machine: Option<Machine>,
    timer: f64,
    /// The character's clock (game seconds) as the frame's minute moves it.
    now: f64,
    last_minute: Option<u16>,
    /// The followed quest's id (the tracker's pin), if any.
    pub tracked: Option<String>,
    pub looked: Vec<Looked>,
    pub acts: QuestActs,
    /// The map the lens and the binding ask: the streamed world's answer, else the classic map's.
    pub where_: Box<dyn QuestWhere>,
    /// The kills my copies counted on a party mate's word (world.js `keptKills`).
    kept: dfo_scenerules::scenes::quest::KeptKillLedger,
    /// The board's parsed offers (questlineOffers.js board). // pkg-panels-open
    letters: ql_letters::Letters, // pkg-panels-open
}

impl Default for QuestHost {
    fn default() -> Self {
        Self::new()
    }
}

impl QuestHost {
    /// The machine over the pack's tables and the classic map (none without the game's data).
    pub fn new() -> QuestHost {
        let where_ = lens::MapsWhere::load().map_or(Box::new(lens::NoWhere) as Box<dyn QuestWhere>, |m| Box::new(m));
        QuestHost::with_where(where_)
    }

    /// The machine over the pack's tables, asking `where_`; None (and a line said) where the tables do not parse.
    pub fn with_where(where_: Box<dyn QuestWhere>) -> QuestHost {
        let machine = match crate::world::sites::quest_pack().quest_tables() {
            Ok(t) => {
                let mut seed = 0x5eed_u32;
                Some(Machine::new(
                    t,
                    Box::new(move |_| {
                        seed = seed.wrapping_add(1);
                        Box::new(Roll(seed))
                    }),
                ))
            }
            Err(e) => {
                eprintln!("dfo-app: the quest tables did not load ({e:?}); no quest machine stands");
                None
            }
        };
        QuestHost {
            machine,
            timer: 0.0,
            now: 0.0,
            last_minute: None,
            tracked: None,
            looked: Vec::new(),
            acts: QuestActs::default(),
            where_,
            kept: Default::default(),
            letters: Default::default(), // pkg-panels-open
        }
    }

    /// A party mate's (`owner`) kept-kill rows off their pose, onto my copies once each (`creditKeptKills`) at the
    /// wall clock `now` (ms). Answers how many it counted.
    pub fn kept_kills(&mut self, owner: &str, rows: &[dfo_scenerules::scenes::quest::KeptKillRow], now: f64) -> usize {
        let Some(machine) = self.machine.as_mut() else { return 0 };
        foe::credit_kept_kills(machine, &mut self.kept, owner, rows, now)
    }

    /// The world clock's minute of the day carried into the character's clock: a minute that wraps is a new day.
    // shortcut: the source names only the minute of the day; read the server's whole clock once a WorldView carries it.
    fn advance(&mut self, minute: u16) {
        if let Some(last) = self.last_minute {
            let d = (minute as f64 - last as f64).rem_euclid(1440.0);
            self.now += d * 60.0;
        }
        self.last_minute = Some(minute);
    }

    /// One frame of `dt` real seconds: the machine ticks on its pace, then the lens looks. Answers whether it ticked.
    pub fn step(&mut self, dt: f64, minute: u16, place: Option<&dfo_intent::Place>, player: Option<&Player>) -> bool {
        self.advance(minute);
        self.where_.stand(place);
        let Some(machine) = self.machine.as_mut() else { return false };
        self.timer += dt;
        if self.timer < 1.0 / TICKS_PER_SECOND {
            return false;
        }
        self.timer = 0.0;
        // shortcut: no quest box stands in the app yet, so a tick's popups are held until the next tick only.
        self.acts.popups.clear();
        let places = Some(&mut *self.where_);
        let mut world = ClientWorld { now: self.now, player, acts: &mut self.acts, places };
        machine.tick(&mut world);
        self.look(player);
        true
    }

    // shortcut: the save's and the start's doors wait for the character's load (the account's quest save); drop
    // the allow when the load calls them.
    #[allow(dead_code)]
    /// Starts a quest by its script's name (`startQuestByName`), None where it would not start.
    pub fn start(&mut self, name: &str, player: Option<&Player>) -> Option<u64> {
        let machine = self.machine.as_mut()?;
        let places = Some(&mut *self.where_);
        let mut world = ClientWorld { now: self.now, player, acts: &mut self.acts, places };
        machine.start_by_name(name, 0, &mut world)
    }

    // shortcut: the save's and the start's doors wait for the character's load (the account's quest save); drop
    // the allow when the load calls them.
    #[allow(dead_code)]
    /// The save envelope's machine (`snapshot().machine`).
    pub fn snapshot(&self) -> Value {
        let mut acts = QuestActs::default();
        let world = ClientWorld { now: self.now, player: None, acts: &mut acts, places: None };
        self.machine.as_ref().map_or(Value::Null, |m| m.save_data(&world))
    }

    // shortcut: the save's and the start's doors wait for the character's load (the account's quest save); drop
    // the allow when the load calls them.
    #[allow(dead_code)]
    /// `restore(data)`: the machine cleared, then the save's machine read.
    pub fn restore(&mut self, data: &Value, player: Option<&Player>) {
        let Some(machine) = self.machine.as_mut() else { return };
        let places = Some(&mut *self.where_);
        let mut world = ClientWorld { now: self.now, player, acts: &mut self.acts, places };
        machine.clear_state();
        machine.restore(data.get("machine").unwrap_or(data), &mut world);
        self.looked.clear();
    }

    /// The lens's look over the running quests: each one's view and its latest entry's words.
    fn look(&mut self, player: Option<&Player>) {
        let Some(machine) = self.machine.as_mut() else { return };
        let uids: Vec<u64> = machine.quests().iter().filter(|q| shown(q)).map(|q| q.uid).collect();
        let mut looked = Vec::new();
        for uid in uids {
            let Some(q) = machine.quest_mut(uid) else { continue };
            let latest = q.log.iter().max_by(|a, b| a.time.total_cmp(&b.time)).map(|e| e.message);
            let target = latest.and_then(|m| entry_target(q, m, &*self.where_)).unwrap_or_default();
            let places = Some(&mut *self.where_);
            let mut world = ClientWorld { now: self.now, player, acts: &mut self.acts, places };
            let lines = latest.map(|m| entry_lines(q, m, &mut world)).unwrap_or_default();
            let title = quest_title_of(q.display_name.as_deref().unwrap_or(&q.name));
            let view = QuestView { id: Some(uid.to_string()), title, target, ..QuestView::default() };
            looked.push(Looked { view, lines });
        }
        self.looked = looked;
    }

    /// The feed's three rows: the views, the followed quest (the pin, else the first), each Find's pixel.
    pub fn feed_rows(&self) -> FeedRows {
        let w = &*self.where_;
        let views: Vec<QuestView> = self.looked.iter().map(|l| l.view.clone()).collect();
        let tracked = self.tracked.clone().filter(|t| views.iter().any(|v| v.id.as_ref() == Some(t)));
        let tracked = tracked.or_else(|| views.first().and_then(|v| v.id.clone()));
        let pixels = views
            .iter()
            .filter_map(|v| v.target.find.clone())
            .filter_map(|f| {
                let p = f.world_pixel.or_else(|| w.pixel_of(&f.region_name, &f.location_name))?;
                Some((f, p))
            })
            .collect();
        (views, tracked, pixels)
    }

    /// The tracker card's quest, worded as the source's tracker is, for a source that sends none.
    pub fn tracker(&self) -> Option<Tracker> {
        let id = self.feed_rows().1?;
        let l = self.looked.iter().find(|l| l.view.id.as_deref() == Some(id.as_str()))?;
        let t = &l.view.target;
        let place = t.location_name.clone().unwrap_or_default();
        Some(Tracker {
            title: l.view.title.clone(),
            pinned: self.tracked.is_some(),
            opening: dfo_ui_marks::quest::entry_opening(&l.lines, 120),
            place,
            ..Tracker::default()
        })
    }

    /// pkg-panels-open: questlineOffers.js board: the lines posted at the notice board and on offer, `(id, title)`.
    pub fn board_lines(&self, player: Option<&Player>) -> Vec<(String, String)> {
        let Some(m) = self.machine.as_ref() else { return Vec::new() };
        let mut acts = QuestActs::default();
        let world = ClientWorld { now: self.now, player, acts: &mut acts, places: None };
        dfo_quest::questlines::lines::QL_LINES
            .iter()
            .filter(|l| l.post == Some("board") && m.questlines_on_offer(l.id, &world))
            .map(|l| (l.id.to_string(), l.title.to_string()))
            .collect()
    }

    /// pkg-panels-open: questlineOffers.js take: the line begun, and the HUD's words (takeWords).
    pub fn take_board_line(&mut self, id: &str, player: Option<&Player>) -> String {
        let title = dfo_quest::questlines::lines::line_by_id(id).map_or(id, |l| l.title).to_string();
        let read = self.take_letter(id);
        let Some(m) = self.machine.as_mut() else {
            return dfo_ui_systems::scene_doors::take_words(false, None, &title);
        };
        let places = Some(&mut *self.where_);
        let mut world = ClientWorld { now: self.now, player, acts: &mut self.acts, places };
        match m.questlines_take_line(id, read, &mut world) {
            Ok(()) => dfo_ui_systems::scene_doors::take_words(true, None, &title),
            Err(why) => dfo_ui_systems::scene_doors::take_words(false, Some(why), &title),
        }
    }
}

/// A quest the journal shows: running, not set aside.
fn shown(q: &Quest) -> bool {
    !q.complete && !q.tombstoned && q.shelved_at.is_none() && !q.log.is_empty()
}

/// A journal entry's words: the quiet variant's tokens, macros expanded, a line a break.
fn entry_lines(q: &mut Quest, message_id: i32, w: &mut ClientWorld) -> Vec<String> {
    let Some(mut tokens) = q.message(message_id).and_then(|m| m.variants.first().cloned()) else {
        return Vec::new();
    };
    if dfo_quest::macros::expand_quest_message(q, &mut tokens, false, w).is_err() {
        return Vec::new();
    }
    let mut lines = vec![String::new()];
    for t in tokens {
        match t.formatting {
            Formatting::Text => {
                let l = lines.last_mut().expect("one line at least");
                if !l.is_empty() {
                    l.push(' ');
                }
                l.push_str(t.text.trim());
            }
            _ => lines.push(String::new()),
        }
    }
    lines.retain(|l| !l.is_empty());
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_machine_stands_over_the_pack_and_ticks_on_its_pace() {
        let mut h = QuestHost::new();
        assert!(h.machine.is_some(), "the pack's tables parse");
        assert!(!h.step(0.05, 0, None, None), "half a tick's time: no tick");
        assert!(h.step(0.05, 0, None, None), "a tick's time: it ticks");
        assert!(!h.step(0.05, 0, None, None), "the timer dropped to zero on fire");
    }

    #[test]
    fn the_clock_carries_the_minute_over_midnight() {
        let mut h = QuestHost::new();
        h.advance(1430);
        h.advance(10);
        assert_eq!(h.now, 20.0 * 60.0);
    }

    #[test]
    fn a_started_quest_reaches_the_feed_and_saves() {
        let mut h = QuestHost::new();
        if dfo_assets::arena2_path().is_none() {
            return; // the binding reads MAPS.BSA and BLOCKS.BSA
        }
        let uid = h.start("_STARTIB", None).expect("the Bay's start quest binds on the classic map");
        for _ in 0..3 {
            h.step(0.1, 0, None, None);
        }
        let (views, tracked, pixels) = h.feed_rows();
        assert_eq!(views.len(), 1);
        assert_eq!(views[0].id, Some(uid.to_string()));
        assert_eq!(views[0].title, "The Emperor's Commission");
        assert_eq!(tracked, views[0].id, "with no pin the first quest is followed");
        let find = views[0].target.find.clone().expect("Privateer's Hold is on the map");
        assert_eq!(find.location_name, "Privateer's Hold");
        assert_eq!(pixels.len(), 1, "the Find's pixel is the map's");
        assert_eq!(h.tracker().map(|t| t.title), Some("The Emperor's Commission".into()));
        let save = h.snapshot();
        assert!(save["quests"].as_array().is_some_and(|q| !q.is_empty()), "the save holds the quest");
        let mut again = QuestHost::new();
        again.restore(&save, None);
        assert_eq!(again.machine.as_ref().map(|m| m.quests().len()), Some(1));
    }

    #[test]
    fn a_find_past_the_bay_keeps_its_own_pixel() {
        // TAMRIEL-WIDE: a place past the Bay has no MAPS row; its site's pixel is the Find's.
        let mut h = QuestHost::with_where(Box::new(lens::NoWhere));
        let find = Find {
            region_index: 63,
            region_name: "Skyrim".into(),
            location_name: "Whiterun".into(),
            world_pixel: Some((1840, -620)),
        };
        let target = dfo_ui_marks::quest::Target { find: Some(find.clone()), past_bay: true, ..Default::default() };
        let view = QuestView { id: Some("9".into()), title: "North".into(), target, ..QuestView::default() };
        h.looked = vec![Looked { view, lines: Vec::new() }];
        assert_eq!(h.feed_rows().2, vec![(find, (1840, -620))]);
    }

    #[test]
    fn rewards_go_out_as_requests() {
        use dfo_quest::World;
        let mut acts = QuestActs::default();
        let mut w = ClientWorld { now: 0.0, player: None, acts: &mut acts, places: None };
        w.add_gold(50);
        w.change_reputation(40, 5, true);
        let verbs: Vec<String> = acts
            .intents
            .iter()
            .filter_map(|i| match i {
                dfo_intent::Intent::Ui(a) if a.screen == "quest" => Some(a.verb.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(verbs, ["addGold", "changeReputation"]);
    }
}
