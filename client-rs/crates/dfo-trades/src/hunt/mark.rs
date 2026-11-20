//! The week's named mark (`src/systems/hunt/namedMark.js`, `src/scenes/huntersMark.js` `createHuntersMark`): one beast
//! of the reader's tier a week, the same at every board, with two boss traits off the week's seed; the hunter's rank
//! on the board's header, read off the hunt's book. The beast's crowning as an elite is the combat side's.
//!
//! CLIENT-DECIDES: the mark's kill is the page's own foe's (src/scenes/huntersMark.js:241 `packTick`), and its purse and trophy
//! the home's roll where it holds the rules (`spoil` `{ p: 'mark', r }`); the server would need the mark's kill.

use dfo_motor::jsmath;
use serde::Serialize;
use serde_json::{json, Value};

use super::book::{HuntAsk, HuntBook};
use super::law::{self as hl, HUNT_MARK_NAMES, HUNT_RUNGS};
use super::trophies::{trophy_item_name, trophy_title};
use crate::bounty::board::{self as bb, PixelRef, TownRef, BOUNTY_TIERS};
use crate::bounty::host::{FieldStand, Foe, Pixel, StandOrder, Stood, BOUNTY_RING_R};
use crate::bounty::js;
use crate::bounty::reward::{RewardRows, BOUNTY_QUEST_PREFIX};

/// `eliteRng(seed)`: mulberry32, a [0, 1) stream the same on every client.
#[derive(Debug, Clone)]
pub struct EliteRng(u32);

impl EliteRng {
    pub fn new(seed: u32) -> Self {
        EliteRng(seed)
    }
    pub fn next_f64(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6d2b_79f5);
        let mut t = self.0;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }
}

/// src/systems/bossTraits.js `BOSS_TRAITS`.
pub const BOSS_TRAITS: [&str; 11] = [
    "warded",
    "flameproof",
    "frostproof",
    "venomproof",
    "stormproof",
    "spellproof",
    "bladeturning",
    "stoneskin",
    "curbing",
    "wrathful",
    "thorned",
];
const EXCLUSIVE: [[&str; 2]; 1] = [["bladeturning", "stoneskin"]];

/// `rollBossTraits(n, roll)`: `n` distinct traits, never two that exclude each other.
pub fn roll_boss_traits(n: usize, roll: &mut impl FnMut() -> f64) -> Vec<&'static str> {
    let mut pool: Vec<&'static str> = BOSS_TRAITS.to_vec();
    let mut out = Vec::new();
    while out.len() < n && !pool.is_empty() {
        let i = ((roll() * pool.len() as f64).floor().max(0.0) as usize).min(pool.len() - 1);
        let id = pool.remove(i);
        out.push(id);
        for pair in EXCLUSIVE {
            if pair.contains(&id) {
                pool.retain(|o| !pair.contains(o));
            }
        }
    }
    out
}

/// `bossTraitMask(traits)`: a bit for each.
pub fn boss_trait_mask(traits: &[&str]) -> i64 {
    traits.iter().filter_map(|t| BOSS_TRAITS.iter().position(|b| b == t)).fold(0, |m, i| m | (1 << i))
}

pub const HUNT_MARK_TRAITS: usize = 2;

/// `huntMarkTraits(week, tier)`: the week's two traits for a tier.
pub fn hunt_mark_traits(week: f64, tier: f64) -> Vec<&'static str> {
    let mut r = EliteRng::new(hl::hunt_mark_seed(week, tier));
    roll_boss_traits(HUNT_MARK_TRAITS, &mut || r.next_f64())
}

/// A peer's leader read as the week's named mark.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MarkSeen {
    pub week: i64,
    pub tier: usize,
    pub foe: i64,
    pub name_index: i64,
    pub title: String,
}

/// `huntMarkSeen(mobileType, mask, nowMs)`: this week's mark first, then last week's.
pub fn hunt_mark_seen(mobile_type: i64, mask: &Value, now_ms: f64) -> Option<MarkSeen> {
    let mask = mask.as_f64()?;
    let week = hl::hunt_week_at(now_ms);
    for w in [week, week - 1.0] {
        for (tier, row) in BOUNTY_TIERS.iter().enumerate() {
            if !row.foes.contains(&mobile_type) {
                continue;
            }
            let m = hl::hunt_mark_of(w, row.min as f64);
            if m.foe != mobile_type || boss_trait_mask(&hunt_mark_traits(w, tier as f64)) as f64 != mask {
                continue;
            }
            let name_index = HUNT_MARK_NAMES.iter().position(|n| *n == m.name).map_or(-1, |i| i as i64);
            return Some(MarkSeen {
                week: w as i64,
                tier,
                foe: m.foe,
                name_index,
                title: trophy_title(m.foe, Some(name_index)),
            });
        }
    }
    None
}

/// `huntMarkTier(level)`: the tier a mark's level hunts, from 1.
pub fn hunt_mark_tier(level: f64) -> usize {
    bb::bounty_tier_index(level) + 1
}

/// A mark's posting, the board's shape (`postingOf`).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MarkPosting {
    pub id: String,
    pub slot_key: String,
    pub week: i64,
    pub level: i64,
    pub mark: bool,
    pub foe: i64,
    pub name_index: i64,
    pub mobile_type: i64,
    pub count: i64,
    pub foes: String,
    pub town: TownRef,
    pub target: PixelRef,
    pub kind: &'static str,
    pub place: Option<String>,
    pub graveyard: bool,
    pub farm: bool,
    pub tier: usize,
    pub tier_label: String,
    pub title: String,
    pub dir: &'static str,
    pub far: &'static str,
    pub story: String,
    pub poster: String,
    pub map_line: &'static str,
    pub gold: f64,
    pub traits: Vec<&'static str>,
}

/// The mark's notice at its payday.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MarkNotice {
    pub title: String,
    pub heading: String,
    pub story: String,
    pub reward: RewardRows,
}

/// The world as the mark host reaches it.
pub trait MarkDeps {
    /// The event clock's wall instant (ms).
    fn wall_now(&self) -> f64;
    fn level(&self) -> f64;
    fn town_name(&self, px: i64, py: i64) -> String;
    fn region_at(&self, _px: i64, _py: i64) -> Option<i64> {
        None
    }
    fn sites_for(&self, px: i64, py: i64) -> Vec<(i64, i64)>;
    fn player_pixel(&self) -> Option<Pixel>;
    fn can_stand(&self) -> bool;
    fn stand_pack(&mut self, o: &StandOrder) -> Option<Stood>;
    fn say(&mut self, line: &str);
    fn notice(&mut self, n: MarkNotice);
    /// The reward's answer where it comes at once, as the gold and how many pieces; `None` while the home is asked.
    fn reward_now(&mut self, _spoil: &Value) -> Option<(f64, usize)> {
        None
    }
}

/// The hunter's rank on a board's header (`boardRank`).
#[derive(Debug, Clone, PartialEq)]
pub enum BoardRank {
    /// Offline: no rank.
    None,
    Reading,
    Closed,
    Rank {
        rung: &'static str,
        clears: i64,
        next: Option<(&'static str, i64)>,
        from: i64,
        region: Option<f64>,
        waiting: usize,
    },
}

/// The named mark's host.
#[derive(Debug, Clone)]
pub struct HuntersMark {
    pub book: Option<HuntBook>,
    held: Option<(String, f64)>,
    done: Vec<i64>,
    /// The mark standing: its foes (one).
    pack: Option<Vec<Foe>>,
    retry_at: f64,
    clock: f64,
    asks: Vec<HuntAsk>,
    spoils: Vec<Value>,
    awaiting: Vec<MarkPosting>,
}

const RETRY_S: f64 = 4.0;
const FAR_S: f64 = 1.5;
/// src/ui/playerBadge.js `cssRgba(TITLE_RGBA.huntlegend)`.
pub const HUNT_LEGEND_CSS: &str = "#d5b787";

impl HuntersMark {
    /// `book` online, `None` offline (the rank and the marks are the service's alone).
    pub fn new(book: Option<HuntBook>) -> Self {
        HuntersMark {
            book,
            held: None,
            done: vec![],
            pack: None,
            retry_at: 0.0,
            clock: 0.0,
            asks: vec![],
            spoils: vec![],
            awaiting: vec![],
        }
    }

    /// The save's record (`{ held, done }`).
    pub fn save_data(&self) -> Value {
        json!({ "held": self.held.as_ref().map(|(id, t)| json!({ "id": id, "takenAt": t })), "done": self.done })
    }

    /// `restoreSaveData(rec)`.
    pub fn restore(&mut self, rec: &Value) {
        let h = rec.get("held");
        let id = h.and_then(|h| h.get("id")).and_then(Value::as_str);
        let at = h.and_then(|h| h.get("takenAt")).and_then(Value::as_f64).filter(|t| t.is_finite());
        self.held = match (id.filter(|i| hl::parse_hunt_mark_id(i).is_some()), at) {
            (Some(i), Some(t)) => Some((i.into(), t)),
            _ => None,
        };
        self.done = js::items(rec.get("done")).iter().filter_map(|w| js::safe_int(Some(w))).fold(vec![], |mut v, w| {
            if !v.contains(&w) {
                v.push(w);
            }
            v
        });
        self.pack = None;
    }

    pub fn held(&self) -> Option<&(String, f64)> {
        self.held.as_ref()
    }
    pub fn done(&self) -> &[i64] {
        &self.done
    }
    pub fn pack_mut(&mut self) -> Option<&mut Vec<Foe>> {
        self.pack.as_mut()
    }
    /// The book's asks since last taken.
    pub fn take_asks(&mut self) -> Vec<HuntAsk> {
        std::mem::take(&mut self.asks)
    }
    /// The marks paid since last taken: each one's `spoil` for the home.
    pub fn take_spoils(&mut self) -> Vec<Value> {
        std::mem::take(&mut self.spoils)
    }

    fn clears(&self) -> Option<i64> {
        self.book.as_ref().and_then(|b| b.state()).map(|s| s.clears)
    }
    fn week(d: &dyn MarkDeps) -> f64 {
        hl::hunt_week_at(d.wall_now())
    }
    fn done_this_week(&self, d: &dyn MarkDeps) -> bool {
        let w = Self::week(d) as i64;
        self.done.contains(&w) || self.book.as_ref().and_then(|b| b.state()).is_some_and(|s| s.mark_done)
    }

    /// `postingOf(id)`.
    pub fn posting_of(&self, d: &dyn MarkDeps, id: &str) -> Option<MarkPosting> {
        let m = hl::parse_hunt_mark_id(id)?;
        let site = hl::hunt_mark_site(m.week as f64, m.px as f64, m.py as f64, &d.sites_for(m.px, m.py))?;
        let mk = hl::hunt_mark_of(m.week as f64, m.level as f64);
        let name_index = HUNT_MARK_NAMES.iter().position(|n| *n == mk.name).map_or(-1, |i| i as i64);
        let town = Some(d.town_name(m.px, m.py)).filter(|t| !t.is_empty()).unwrap_or_else(|| "town".into());
        let dir = bb::compass_word((site.0 - m.px) as f64, (site.1 - m.py) as f64);
        let far = bb::distance_word((site.0 - m.px).abs().max((site.1 - m.py).abs()) as f64);
        let title = trophy_title(mk.foe, Some(name_index));
        Some(MarkPosting {
            id: id.into(),
            slot_key: format!("m.{}", m.week),
            week: m.week,
            level: m.level,
            mark: true,
            foe: mk.foe,
            name_index,
            mobile_type: mk.foe,
            count: 1,
            foes: title.clone(),
            story: format!(
                "{title} has been seen {far} {dir} of {town}. It has killed hunters before. Bring it down this week."
            ),
            poster: format!("the hunters of {town}"),
            town: TownRef { px: m.px, py: m.py, name: town },
            target: PixelRef { px: site.0, py: site.1 },
            kind: "field",
            place: None,
            graveyard: false,
            farm: false,
            tier: mk.tier + 1,
            tier_label: bb::bounty_tier_label(m.level as f64),
            title,
            dir,
            far,
            map_line: bb::BOUNTY_MAP_LINE,
            gold: hl::hunt_mark_gold(m.level as f64),
            traits: hunt_mark_traits(m.week as f64, mk.tier as f64),
        })
    }

    /// `boardMark(town)`: this board's mark for its reader and its state ("open", "held", "paid"), or `None` below
    /// the marks' rung, offline or with no ground for it.
    pub fn board_mark(&self, d: &dyn MarkDeps, px: i64, py: i64) -> Option<(MarkPosting, &'static str)> {
        let n = self.clears()?;
        if !hl::hunt_marks_open(n as f64) {
            return None;
        }
        let w = Self::week(d);
        let held_now =
            self.held.as_ref().filter(|(id, _)| hl::parse_hunt_mark_id(id).is_some_and(|m| m.week as f64 == w));
        let id = held_now.map_or_else(|| hl::hunt_mark_id(w, px as f64, py as f64, d.level()), |(id, _)| id.clone());
        let posting = self.posting_of(d, &id)?;
        let state = if held_now.is_some() {
            "held"
        } else if self.done_this_week(d) {
            "paid"
        } else {
            "open"
        };
        Some((posting, state))
    }

    /// `boardRank(town)`: the board's header.
    pub fn board_rank(&self, d: &dyn MarkDeps, px: i64, py: i64) -> BoardRank {
        let Some(book) = &self.book else { return BoardRank::None };
        let Some(s) = book.state() else { return if book.closed() { BoardRank::Closed } else { BoardRank::Reading } };
        let n = s.clears;
        let rung = HUNT_RUNGS[hl::hunt_rung_of(n as f64)];
        let region = d.region_at(px, py).map(|r| {
            let v = s.regions.get(js::num_str(r as f64));
            match v {
                None | Some(Value::Null) => 0.0,
                Some(Value::Number(x)) => x.as_f64().unwrap_or(f64::NAN),
                Some(Value::String(t)) => js::number_of_str(t),
                Some(Value::Bool(b)) => f64::from(u8::from(*b)),
                Some(_) => f64::NAN,
            }
        });
        BoardRank::Rank {
            rung: rung.0,
            clears: n,
            next: hl::hunt_next_rung(n as f64),
            from: rung.1,
            region,
            waiting: book.kept(d.wall_now()).len(),
        }
    }

    /// `take(id)`: the board's Take of a mark - `Ok` or the refusal's words.
    pub fn take(&mut self, d: &mut dyn MarkDeps, id: &str) -> Result<(), &'static str> {
        let p = self
            .posting_of(d, id)
            .filter(|p| p.week as f64 == Self::week(d))
            .ok_or("That notice has been taken down.")?;
        if self.held.is_some() {
            return Err("You are already hunting a named beast.");
        }
        if self.done_this_week(d) {
            return Err("You have slain this week's named beast.");
        }
        if !hl::hunt_marks_open(self.clears().unwrap_or(0) as f64) {
            return Err("Named beasts are posted to Stalkers and above.");
        }
        self.held = Some((id.into(), d.wall_now()));
        self.pack = None;
        d.say(&format!("You took the hunt for {}. It is marked on your map.", p.title));
        Ok(())
    }

    /// `drop(id)`: the held mark given up (`None` drops whatever is held).
    pub fn drop_mark(&mut self, d: &mut dyn MarkDeps, id: Option<&str>) -> bool {
        let Some((held, _)) = self.held.clone() else { return false };
        if id.is_some_and(|i| i != held) {
            return false;
        }
        let p = self.posting_of(d, &held);
        self.held = None;
        self.pack = None;
        if let Some(p) = p {
            d.say(&format!("You gave up the hunt for {}.", p.title));
        }
        true
    }

    /// `isMark(id)`.
    pub fn is_mark(id: &str) -> bool {
        hl::parse_hunt_mark_id(id).is_some()
    }

    /// `cleared(id, region)`: a board bounty paid, reported to the book.
    pub fn cleared(&mut self, d: &dyn MarkDeps, id: &str, region: Option<i64>) {
        let now = d.wall_now();
        if let Some(b) = self.book.as_mut() {
            self.asks.extend(b.report(id, region, now).unwrap_or_default());
        }
    }

    fn pay(&mut self, d: &mut dyn MarkDeps, p: MarkPosting) {
        let spoil = json!({ "p": "mark", "r": p.id });
        let now = d.wall_now();
        let region = d.region_at(p.town.px, p.town.py);
        if let Some(b) = self.book.as_mut() {
            self.asks.extend(b.report(&p.id, region, now).unwrap_or_default());
        }
        if !self.done.contains(&p.week) {
            self.done.push(p.week);
        }
        self.held = None;
        self.pack = None;
        let at_once = d.reward_now(&spoil);
        self.spoils.push(spoil);
        let id = p.id.clone();
        self.awaiting.push(p);
        if let Some((gold, pieces)) = at_once {
            self.rewarded(d, &id, gold, pieces);
        }
    }

    /// The home's answer to a mark paid: its gold and how many pieces (`paid`). Nothing given, nothing told.
    pub fn rewarded(&mut self, d: &mut dyn MarkDeps, id: &str, gold: f64, pieces: usize) {
        let Some(i) = self.awaiting.iter().position(|p| p.id == id) else { return };
        let p = self.awaiting.remove(i);
        if pieces == 0 {
            return;
        }
        let g = js::num_str(gold);
        d.notice(MarkNotice {
            title: "Named Beast Slain".into(),
            heading: p.title.clone(),
            story: format!(
                "Word of {}'s death reaches {} before you do. The hunters send a heavy purse, and the beast is yours to mount.",
                p.title, p.town.name
            ),
            reward: RewardRows {
                gold: format!("{g} gold pieces"),
                item: trophy_item_name(p.foe, Some(p.name_index)),
                tier: "A mounted trophy".into(),
                colour: HUNT_LEGEND_CSS.into(),
                condition: String::new(),
            },
        });
        d.say(&format!("Named beast slain: {}. +{g} gold and its trophy.", p.title));
    }

    fn pack_tick(&mut self, d: &mut dyn MarkDeps) {
        let Some((id, _)) = self.held.clone() else { return };
        let p = self.posting_of(d, &id);
        let Some(p) = p.filter(|p| p.week as f64 >= Self::week(d)) else {
            if let Some(p) = self.posting_of(d, &id) {
                d.say(&format!("The week is over. {} has gone to ground.", p.title));
            }
            self.held = None;
            self.pack = None;
            return;
        };
        if let Some(foes) = &self.pack {
            if foes.iter().any(|f| f.dead && (f.corpse || f.health <= 0.0)) {
                self.pay(d, p);
                return;
            }
            if foes.iter().all(|f| f.dead || !f.in_pool) {
                self.pack = None;
            }
        }
        if self.pack.is_some() || self.retry_at > self.clock {
            return;
        }
        if d.player_pixel() != Some(Pixel { x: p.target.px, y: p.target.py }) || !d.can_stand() {
            return;
        }
        let order = StandOrder {
            id: p.id.clone(),
            mobile_type: p.foe,
            count: 1,
            field: Some(FieldStand {
                stage: 0,
                farm: false,
                target: p.target,
                farm_key: p.id.clone(),
                hunt_key: p.id.clone(),
                place: None,
            }),
        };
        match d.stand_pack(&order) {
            None => self.retry_at = self.clock + RETRY_S,
            Some(Stood::Far { .. }) => self.retry_at = self.clock + FAR_S,
            Some(Stood::Foes { dx, dz, count }) => {
                d.say(&format!(
                    "You find the tracks of {}, {} meters away. It knows you are here.",
                    p.title,
                    js::num_str(js::round(jsmath::hypot2(dx, dz)))
                ));
                if count == 0 {
                    self.retry_at = self.clock + RETRY_S;
                } else {
                    self.pack = Some(vec![Foe::alive(); count]);
                }
            }
        }
    }

    /// `tick(dt)`: the book's beat and the mark's stand.
    pub fn tick(&mut self, d: &mut dyn MarkDeps, dt: f64) {
        self.clock += dt;
        let now = d.wall_now();
        if let Some(b) = self.book.as_mut() {
            self.asks.extend(b.tick(now));
        }
        self.pack_tick(d);
    }

    /// `mapMarks()`: the held mark's circle.
    pub fn map_marks(&self, d: &dyn MarkDeps) -> Vec<Value> {
        let Some(p) = self.held.as_ref().and_then(|(id, _)| self.posting_of(d, id)) else { return vec![] };
        vec![
            json!({ "cx": p.target.px as f64 + 0.5, "cy": p.target.py as f64 + 0.5, "r": BOUNTY_RING_R, "label": p.title, "id": p.id, "place": false, "farmKey": null }),
        ]
    }

    /// `questLogEntries()`: the held mark as the quest log's side quest, its clock the week's end.
    pub fn quest_log_entries(&self, d: &dyn MarkDeps) -> Vec<Value> {
        let Some(p) = self.held.as_ref().and_then(|(id, _)| self.posting_of(d, id)) else { return vec![] };
        let left = (hl::seat_week_start_ms(p.week as f64) + hl::SEAT_WEEK_MS - d.wall_now()).max(0.0);
        let lines = [
            p.tier_label.clone(),
            p.story.clone(),
            String::new(),
            format!("Where: {} {} of {}. Marked on your map with a black circle.", p.far, p.dir, p.town.name),
            format!("Reward: {} gold pieces and its mounted trophy.", js::num_str(p.gold)),
        ];
        vec![json!({
            "id": format!("{BOUNTY_QUEST_PREFIX}{}", p.id), "name": format!("Named beast: {}", p.title), "questName": "BOUNTY", "bounty": true,
            "clockSeconds": (left / 1000.0).floor(),
            "messages": [lines.iter().map(|t| json!({ "formatting": "text", "text": t })).collect::<Vec<_>>()],
        })]
    }

    /// The host clock (seconds of ticks).
    pub fn clock(&self) -> f64 {
        self.clock
    }
}
