//! The bounty board in the world, its rule half (`src/scenes/bountyHost.js` `createBountyHost`): the ledger held,
//! the party's word read, the pack's stand asked for and its kills counted, the purse asked of the home, the quest
//! log's and the map's rows. It reaches the world only through [`BountyDeps`], as the JS host does through its deps.
//!
//! CLIENT-DECIDES: a pack's kills are counted off the page's own foes (src/scenes/bountyHost.js:463 `packTick`), and a mate's
//! clear pays the page (src/scenes/bountyHost.js:420 `partyTick`); the home pays the purse on the kills the game server saw
//! (`spoil` with `w`), so the server would need each kill of the hunt's pack and the party's holders.

use std::collections::{HashMap, HashSet, VecDeque};

use dfo_motor::jsmath;
use serde::Serialize;
use serde_json::{json, Map, Value};

use super::board::{self as bb, BoardInput, BountyLedger, Dungeon, Posting};
use super::js::{self, items, string_of, truthy};
use super::reward::{bounty_item_name, bounty_reward_rows, RewardRows, BOUNTY_QUEST_PREFIX};

pub const BOUNTY_TICK_S: f64 = 0.5;
pub const BOUNTY_RETRY_S: f64 = 4.0;
pub const BOUNTY_SPLIT_MIN: i64 = 6;
const FAR_RECHECK_S: f64 = 1.5;
const SHARE_MAX_AGE_DAYS: f64 = 1.0;
/// `BOUNTY_RING_R`: a bounty's black circle on the maps, in map pixels.
pub const BOUNTY_RING_R: f64 = 1.5;

/// `BOUNTY_REFUSALS[reason]`: the words the board's Take speaks.
pub fn bounty_refusal(reason: &str) -> &'static str {
    match reason {
        "held" => "You have already taken this bounty.",
        "paid" => "You have already claimed this bounty today.",
        "full" => "You can hold no more than 4 bounties at once.",
        "party" => "Your party has already claimed this bounty today.",
        _ => "That notice is too faded to read.",
    }
}

/// `bountyGroups(p)`: the groups a posting is hunted in, `[first, second]` or `[all]`.
pub fn bounty_groups(kind: &str, count: i64) -> Vec<i64> {
    if kind == "dungeon" || count < BOUNTY_SPLIT_MIN {
        return vec![count];
    }
    let first = (count + 1) / 2;
    vec![first, count - first]
}

/// `bountyStage(p, killed)`: 0 the first group, 1 the second.
pub fn bounty_stage(kind: &str, count: i64, killed: i64) -> usize {
    let g = bounty_groups(kind, count);
    usize::from(g.len() > 1 && killed >= g[0])
}

/// `compass8(dx, dz)`: scene east/north metres to an eight-point word.
pub fn compass8(dx: f64, dz: f64) -> &'static str {
    let zero = |v: f64| v == 0.0 || v.is_nan();
    if zero(dx) && zero(dz) {
        return "north";
    }
    bb::eighth(jsmath::atan2(dz, dx) * 180.0 / std::f64::consts::PI)
}

/// The party as the host reads it: my account, whether I am in one, and the mates' `{ acct, name, p, online }`.
#[derive(Debug, Clone, Default)]
pub struct Social {
    pub acct: Option<String>,
    pub in_party: bool,
    pub mates: Vec<Value>,
}

/// A map pixel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pixel {
    pub x: i64,
    pub y: i64,
}

/// What a pack's stand is asked (`standPack`'s and `standDungeonPack`'s argument).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StandOrder {
    pub id: String,
    pub mobile_type: i64,
    pub count: i64,
    /// The open-ground stand's fields; `None` for a dungeon's.
    #[serde(flatten)]
    pub field: Option<FieldStand>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FieldStand {
    pub stage: usize,
    pub farm: bool,
    pub target: bb::PixelRef,
    pub farm_key: String,
    pub hunt_key: String,
    pub place: Option<bb::PixelRef>,
}

/// The stand's answer: nothing stood, the group waits at its spot, or `count` foes stood `dx, dz` from the hunter.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Stood {
    Far { dx: f64, dz: f64 },
    Foes { dx: f64, dz: f64, count: usize },
}

/// One beast of a pack, as the host judges it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Foe {
    pub dead: bool,
    pub corpse: bool,
    pub health: f64,
    /// Still in the pool the pack is judged by (a culled foe or one a load took is not).
    pub in_pool: bool,
    pub counted: bool,
}

impl Foe {
    pub fn alive() -> Self {
        Foe { health: 10.0, in_pool: true, ..Foe::default() }
    }
    fn killed(&self) -> bool {
        self.dead && (self.corpse || self.health <= 0.0)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum PackSlot {
    /// A pack standing (its foes `None` until they come).
    Pack(Option<Vec<Foe>>),
    /// `retry:<id>`: not before this host clock.
    Retry(f64),
}

/// The reward's notice, held until the screen is free.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Notice {
    pub title: String,
    pub heading: String,
    pub story: String,
    pub by_mate: Option<String>,
    pub reward: RewardRows,
}

/// A bounty paid: what the page asks of the home (`spoil({ p, r, w })`), and the board's region: the law's thanks
/// where it is 0 or more (`rewardContract`), the hunt's report as it is. The festival's and the pass's finds follow.
#[derive(Debug, Clone, PartialEq)]
pub struct PaidBounty {
    pub id: String,
    pub region: Option<i64>,
    pub spoil: Value,
    pub by_mate: Option<String>,
}

/// The world as the host reaches it (`createBountyHost`'s deps).
pub trait BountyDeps {
    /// Classic minutes, the world's clock.
    fn now(&self) -> f64;
    fn level(&self) -> f64;
    fn town_name(&self, px: i64, py: i64) -> String;
    fn region_at(&self, _px: i64, _py: i64) -> Option<i64> {
        None
    }
    fn site_ok(&self, x: i64, y: i64) -> bool;
    fn dungeon_at(&self, _x: i64, _y: i64) -> Option<String> {
        None
    }
    fn graveyard_at(&self, _x: i64, _y: i64) -> Option<bool> {
        None
    }
    fn places_version(&self) -> String {
        String::new()
    }
    fn wild_at(&self, _px: i64, _py: i64) -> Option<Vec<(f64, f64)>> {
        None
    }
    fn player_pixel(&self) -> Option<Pixel>;
    fn dungeon_pixel(&self) -> Option<Pixel> {
        None
    }
    fn pose_pixel(&self) -> Option<Pixel> {
        None
    }
    fn can_stand(&self) -> bool;
    fn can_stand_dungeon(&self) -> bool {
        false
    }
    fn stand_pack(&mut self, o: &StandOrder) -> Option<Stood>;
    fn stand_dungeon_pack(&mut self, _o: &StandOrder) -> Option<Stood> {
        None
    }
    fn social(&self) -> Option<Social> {
        None
    }
    fn say(&mut self, line: &str);
    /// Raise the reward's notice: false while another window holds the screen.
    fn show_notice(&mut self, n: &Notice) -> bool;
    /// `sharedClockOn()`: online, on the shared clock.
    fn shared_clock_on(&self) -> bool {
        false
    }
    /// The reward's answer where it comes at once (`servedReward` with no home: the page's own roll), as
    /// `(gold, piece, story roll)`; `None` while the home is asked, and [`BountyHost::rewarded`] tells it later.
    fn reward_now(&mut self, _spoil: &Value) -> Option<(f64, Option<Value>, f64)> {
        None
    }
}

/// A board's row as the window draws it.
#[derive(Debug, Clone, PartialEq)]
pub struct BoardRow {
    pub posting: Posting,
    pub state: &'static str,
    pub mates: Vec<String>,
    /// `(killed, minutes left, shared)` where I hold it.
    pub held: Option<(i64, f64, bool)>,
}

/// The bounty host.
#[derive(Debug, Clone, Default)]
pub struct BountyHost {
    pub ledger: BountyLedger,
    /// slotKey -> the id I was paid for, in the order paid.
    paid_ids: Vec<(String, String)>,
    packs: Vec<(String, PackSlot)>,
    notices: VecDeque<Notice>,
    sites: HashMap<String, Vec<(i64, i64)>>,
    dungeons: HashMap<String, Vec<Dungeon>>,
    clock: f64,
    acc: f64,
    told_owner: HashSet<String>,
    clues: Vec<(String, String)>,
    tier_refused: HashSet<String>,
    orphans: Vec<(String, PackSlot)>,
    /// Postings awaiting the home's answer, by id, with who cleared them.
    awaiting: Vec<(String, Posting, Option<String>)>,
    /// The bounties paid since the host last took them (`take_paid`).
    paid: Vec<PaidBounty>,
}

fn map_get<'a, T>(m: &'a [(String, T)], k: &str) -> Option<&'a T> {
    m.iter().find(|(x, _)| x == k).map(|(_, v)| v)
}
fn map_set<T>(m: &mut Vec<(String, T)>, k: &str, v: T) {
    match m.iter_mut().find(|(x, _)| x == k) {
        Some(e) => e.1 = v,
        None => m.push((k.into(), v)),
    }
}
fn map_del<T>(m: &mut Vec<(String, T)>, k: &str) -> Option<T> {
    let i = m.iter().position(|(x, _)| x == k)?;
    Some(m.remove(i).1)
}

fn mate_name(m: &Value) -> String {
    match m.get("name") {
        None | Some(Value::Null) => "A companion".into(),
        v => string_of(v),
    }
}
fn bq(m: &Value) -> &[Value] {
    items(m.get("p").and_then(|p| p.get("bq")))
}
fn row_id(r: &Value) -> String {
    match r.get("i") {
        None | Some(Value::Null) => String::new(),
        v => string_of(v),
    }
}

impl BountyHost {
    pub fn new() -> Self {
        BountyHost::default()
    }

    fn key_of(d: &dyn BountyDeps, px: i64, py: i64) -> String {
        format!("{px},{py}|{}", d.places_version())
    }
    fn sites_for(&mut self, d: &dyn BountyDeps, px: i64, py: i64) -> Vec<(i64, i64)> {
        let k = Self::key_of(d, px, py);
        self.sites.entry(k).or_insert_with(|| bb::bounty_sites(px, py, |x, y| d.site_ok(x, y))).clone()
    }
    fn dungeons_for(&mut self, d: &dyn BountyDeps, px: i64, py: i64) -> Vec<Dungeon> {
        let k = Self::key_of(d, px, py);
        self.dungeons
            .entry(k)
            .or_insert_with(|| {
                let grave = |x: i64, y: i64| d.graveyard_at(x, y).unwrap_or(false);
                bb::bounty_dungeons(px, py, |x, y| d.dungeon_at(x, y), Some(&grave))
            })
            .clone()
    }

    /// `postingOf(id)`: a held (or a mate's) bounty's posting, rebuilt from its id over the town's ground.
    pub fn posting_of(&mut self, d: &dyn BountyDeps, id: &str) -> Option<Posting> {
        let b = bb::parse_bounty_id(id)?;
        let name = d.town_name(b.px, b.py);
        let sites = self.sites_for(d, b.px, b.py);
        let dungeons = self.dungeons_for(d, b.px, b.py);
        let wild = d.wild_at(b.px, b.py);
        let o = BoardInput {
            day: b.day,
            px: b.px,
            py: b.py,
            name: &name,
            level: b.level as f64,
            sites: &sites,
            dungeons: &dungeons,
            wild: wild.as_deref(),
        };
        bb::posting_from_id(id, &o)
    }

    /// The save's record: the ledger and the ids paid (`getSaveData`).
    pub fn save_data(&self) -> Value {
        let mut v = self.ledger.to_json();
        if let Some(o) = v.as_object_mut() {
            o.insert(
                "paidIds".into(),
                self.paid_ids.iter().map(|(_, id)| Value::from(id.clone())).collect::<Vec<_>>().into(),
            );
        }
        v
    }

    /// `reset(rec)`: a save restored.
    pub fn reset(&mut self, rec: &Value) {
        self.ledger = BountyLedger::read(rec);
        self.paid_ids.clear();
        for id in items(rec.get("paidIds")) {
            let Some(b) = bb::parse_bounty_id(&string_of(Some(id))) else { continue };
            if self.ledger.paid.contains(&b.slot_key) {
                map_set(&mut self.paid_ids, &b.slot_key, string_of(Some(id)));
            }
        }
        let held: Vec<String> = self.ledger.held.iter().map(|h| h.id.clone()).collect();
        self.packs.retain(|(k, _)| !k.starts_with("retry:") && held.contains(k));
        self.orphans.clear();
        self.notices.clear();
        self.clues.clear();
        self.told_owner.clear();
        self.tier_refused.clear();
    }

    fn mate_cleared(social: &Option<Social>, hunt_key: &Option<String>) -> bool {
        let Some(s) = social.as_ref().filter(|s| s.in_party) else { return false };
        s.mates.iter().any(|m| bq(m).iter().any(|r| truthy(r.get("c")) && bb::bounty_hunt_key(&row_id(r)) == *hunt_key))
    }

    fn mine(d: &dyn BountyDeps, id: &str) -> String {
        let lv = d.level();
        if bb::bounty_tier_fits(id, lv) {
            bb::bounty_id_at_level(id, lv).unwrap_or_else(|| id.into())
        } else {
            id.into()
        }
    }

    fn adopt(&mut self, slot_key: &str, id: &str) {
        let Some(PackSlot::Pack(Some(foes))) = map_del(&mut self.orphans, slot_key) else { return };
        if !foes.iter().any(|f| !f.counted && !f.dead && f.in_pool) {
            return;
        }
        map_set(&mut self.packs, id, PackSlot::Pack(Some(foes)));
    }

    /// `take(given)`: the board's Take - `Ok` or the refusal's words.
    pub fn take(&mut self, d: &mut dyn BountyDeps, given: &str) -> Result<(), &'static str> {
        let id = Self::mine(d, given);
        if Self::mate_cleared(&d.social(), &bb::bounty_hunt_key(&id)) {
            return Err(bounty_refusal("party"));
        }
        self.ledger.take(&id, d.now(), false, None).map_err(bounty_refusal)?;
        if let Some(b) = bb::parse_bounty_id(&id) {
            self.adopt(&b.slot_key, &id);
        }
        if let Some(p) = self.posting_of(d, &id) {
            d.say(&format!("Bounty taken: {}. It is marked on your map.", p.title));
        }
        Ok(())
    }

    /// `drop(id)`: given up; its pack kept for a retake.
    pub fn drop_bounty(&mut self, d: &mut dyn BountyDeps, id: &str) -> bool {
        let p = self.posting_of(d, id);
        if !self.ledger.drop_bounty(id) {
            return false;
        }
        let pack = map_del(&mut self.packs, id);
        if let (Some(pack), Some(p)) = (pack, p.as_ref()) {
            map_set(&mut self.orphans, &p.slot_key, pack);
        }
        if let Some(p) = p {
            d.say(&format!("You gave up the bounty on the {}.", p.foes));
        }
        true
    }

    /// `share(id)`: shared with the party; the mates whose tier shuts them out, `(name, level, low)`.
    pub fn share(&mut self, d: &mut dyn BountyDeps, id: &str) -> Option<Vec<(String, i64, bool)>> {
        let s = d.social().filter(|s| s.in_party)?;
        let row = self.ledger.held.iter_mut().find(|h| h.id == id)?;
        row.shared = true;
        if let Some(p) = self.posting_of(d, id) {
            d.say(&format!("You shared the bounty on the {} with your party.", p.foes));
        }
        let mut shut = Vec::new();
        for m in &s.mates {
            let Some(lv) = js::safe_int(m.get("p").and_then(|p| p.get("lv"))) else { continue };
            if bb::bounty_tier_fits(id, lv as f64) {
                continue;
            }
            let low = lv < bb::parse_bounty_id(id).map_or(lv, |b| b.level);
            shut.push((mate_name(m), lv, low));
        }
        for (name, lv, low) in &shut {
            d.say(&format!(
                "{name} (level {lv}) is too {} level to take this bounty, but can still help you hunt.",
                if *low { "low" } else { "high" }
            ));
        }
        Some(shut)
    }

    /// `pay(id, { byMate })`: paid out of the ledger, the home asked for the purse.
    pub fn pay(&mut self, d: &mut dyn BountyDeps, id: &str, by_mate: Option<String>) -> bool {
        let posting = self.posting_of(d, id);
        let row = self.ledger.pay(id, Some(d.now()));
        let (Some(_), Some(p)) = (row, posting) else { return false };
        map_set(&mut self.paid_ids, &p.slot_key, id.to_string());
        map_del(&mut self.packs, id);
        let spoil = json!({ "p": "bounty", "r": id, "w": { "g": p.gold, "n": p.count, "b": p.mobile_type, "u": i64::from(p.kind == "dungeon") } });
        let region = d.region_at(p.town.px, p.town.py);
        let now = d.reward_now(&spoil);
        self.paid.push(PaidBounty { id: id.into(), region, spoil, by_mate: by_mate.clone() });
        self.awaiting.push((id.into(), p, by_mate));
        if let Some((gold, item, h)) = now {
            self.rewarded(d, id, gold, item.as_ref(), h);
        }
        true
    }

    /// The bounties paid since last asked: each one's `spoil` goes to the home, its region to the law, the festival,
    /// the pass and the hunt's book.
    pub fn take_paid(&mut self) -> Vec<PaidBounty> {
        std::mem::take(&mut self.paid)
    }

    /// The home's answer to a paid bounty: the gold and the piece it gave (`told`). Nothing given, nothing told. `h`
    /// is the roll that picks the notice's story.
    pub fn rewarded(&mut self, d: &mut dyn BountyDeps, id: &str, gold: f64, item: Option<&Value>, h: f64) {
        let Some(i) = self.awaiting.iter().position(|(x, _, _)| x == id) else { return };
        let (_, p, by_mate) = self.awaiting.remove(i);
        if gold == 0.0 && item.is_none() {
            return;
        }
        let null = Value::Null;
        let reward = bounty_reward_rows(gold, item.unwrap_or(&null));
        let name = bounty_item_name(item.and_then(|i| i.get("name")).and_then(Value::as_str));
        let gold_s = js::num_str(gold);
        let story = bb::reward_story(&p.town.name, &gold_s, &name, h);
        d.say(&format!("Bounty fulfilled: {}. +{gold_s} gold, {}.", p.title, reward.item));
        self.notices.push_back(Notice {
            title: bb::BOUNTY_REWARD_TITLE.into(),
            heading: p.title,
            story,
            by_mate,
            reward,
        });
    }

    fn party_tick(&mut self, d: &mut dyn BountyDeps, now: f64) {
        let Some(s) = d.social().filter(|s| s.in_party) else { return };
        let today = bb::bounty_day(now);
        for m in &s.mates {
            for r in bq(m) {
                let rid = row_id(r);
                let Some(b) = bb::parse_bounty_id(&rid) else { continue };
                let hunt = bb::bounty_hunt_key(&rid);
                let held = self.ledger.held.iter().find(|h| bb::bounty_hunt_key(&h.id) == hunt).cloned();
                if truthy(r.get("c")) {
                    if let Some(h) = held.filter(|h| bb::bounty_clear_pays(r, h.taken_at)) {
                        self.pay(d, &h.id, Some(mate_name(m)));
                    }
                    continue;
                }
                if !truthy(r.get("s")) || today - b.day as f64 > SHARE_MAX_AGE_DAYS {
                    continue;
                }
                if self.ledger.held.iter().any(|h| bb::parse_bounty_id(&h.id).is_some_and(|x| x.slot_key == b.slot_key))
                {
                    continue;
                }
                if !bb::bounty_tier_fits(&rid, d.level()) {
                    if self.tier_refused.insert(rid.clone()) {
                        if let Some(p) = self.posting_of(d, &rid) {
                            let which = if b.level as f64 > d.level() { "stronger" } else { "weaker" };
                            d.say(&format!(
                                "{} shared a bounty meant for {which} hunters ({}). You cannot take it, but you can help them hunt.",
                                mate_name(m),
                                p.title
                            ));
                        }
                    }
                    continue;
                }
                let l = &self.ledger;
                if l.paid.contains(&b.slot_key)
                    || l.dropped.contains(&b.slot_key)
                    || l.held.len() >= bb::BOUNTY_ACTIVE_MAX
                {
                    continue;
                }
                if Self::mate_cleared(&Some(s.clone()), &hunt) {
                    continue;
                }
                let id = Self::mine(d, &rid);
                let from = match m.get("name") {
                    None | Some(Value::Null) => String::new(),
                    v => string_of(v),
                };
                if self.ledger.take(&id, now, true, Some(&from)).is_ok() {
                    if let Some(p) = self.posting_of(d, &id) {
                        d.say(&format!(
                            "{} shared a bounty with you: {}. It is marked on your map.",
                            mate_name(m),
                            p.title
                        ));
                    }
                }
            }
        }
        let ids: Vec<String> = self.ledger.held.iter().map(|h| h.id.clone()).collect();
        for id in ids {
            let count = self.posting_of(d, &id).map_or(0, |p| p.count);
            let k = count.min(bb::bounty_hunt_key(&id).map_or(0, |hk| bb::bounty_party_kills(&s.mates, &hk)));
            if let Some(h) = self.ledger.held.iter_mut().find(|h| h.id == id) {
                if k > h.killed {
                    h.killed = k;
                }
            }
        }
    }

    fn pack_tick(&mut self, d: &mut dyn BountyDeps) {
        let outside = d.player_pixel();
        let below = d.dungeon_pixel();
        let s = d.social();
        let ids: Vec<String> = self.ledger.held.iter().map(|h| h.id.clone()).collect();
        for id in ids {
            let Some(p) = self.posting_of(d, &id) else { continue };
            let Some(mut killed) = self.ledger.held.iter().find(|h| h.id == id).map(|h| h.killed) else { continue };
            let mut has_pack = map_get(&self.packs, &id).is_some();
            if let Some(PackSlot::Pack(Some(foes))) = self.packs.iter_mut().find(|(k, _)| *k == id).map(|(_, v)| v) {
                let mut lines = Vec::new();
                for f in foes.iter_mut() {
                    if f.counted || !f.killed() {
                        continue;
                    }
                    f.counted = true;
                    let before = bounty_stage(p.kind, p.count, killed);
                    killed = p.count.min(killed + 1);
                    if before == 0 && bounty_stage(p.kind, p.count, killed) == 1 && killed < p.count {
                        lines.push(format!(
                            "The first group is dead, but {} {} got away. Look for their trail.",
                            p.count - killed,
                            p.foes
                        ));
                    }
                }
                let spent = foes.iter().all(|f| f.counted || f.dead || !f.in_pool);
                if let Some(h) = self.ledger.held.iter_mut().find(|h| h.id == id) {
                    h.killed = killed;
                }
                for l in lines {
                    d.say(&l);
                }
                if killed >= p.count {
                    self.pay(d, &id, None);
                    continue;
                }
                if spent {
                    map_del(&mut self.packs, &id);
                    has_pack = false;
                }
            }
            if has_pack {
                continue;
            }
            let underground = p.kind == "dungeon" && !p.graveyard;
            let here = if underground { below } else { outside };
            if here != Some(Pixel { x: p.target.px, y: p.target.py }) {
                continue;
            }
            if !(if underground { d.can_stand_dungeon() } else { d.can_stand() }) {
                continue;
            }
            let party = s.as_ref().filter(|s| s.in_party);
            let target = d.pose_pixel().map_or((p.target.px as f64, p.target.py as f64), |q| (q.x as f64, q.y as f64));
            let hunt_key = bb::bounty_hunt_key(&id).unwrap_or_default();
            let owner = bb::bounty_pack_owner(
                party.and_then(|s| s.acct.as_deref()),
                party.map_or(&[][..], |s| &s.mates),
                &hunt_key,
                target,
                if underground { 1.0 } else { 0.0 },
            );
            let me = s.as_ref().and_then(|s| s.acct.clone()).filter(|a| !a.is_empty());
            if let (Some(owner), Some(me)) = (owner.filter(|o| !o.is_empty()), me) {
                if owner != me {
                    if self.told_owner.insert(id.clone()) {
                        d.say(&format!("Your party is already on the trail of the {} here.", p.foes));
                    }
                    continue;
                }
            }
            let retry_key = format!("retry:{id}");
            if let Some(PackSlot::Retry(at)) = map_get(&self.packs, &retry_key) {
                if *at > self.clock {
                    continue;
                }
            }
            let groups = bounty_groups(p.kind, p.count);
            let stage = bounty_stage(p.kind, p.count, killed);
            let remaining = 1.max(if stage == 0 { groups[0] - killed } else { p.count - killed });
            let stood = if underground {
                d.stand_dungeon_pack(&StandOrder {
                    id: id.clone(),
                    mobile_type: p.mobile_type,
                    count: remaining,
                    field: None,
                })
            } else {
                d.stand_pack(&StandOrder {
                    id: id.clone(),
                    mobile_type: p.mobile_type,
                    count: remaining,
                    field: Some(FieldStand {
                        stage,
                        farm: p.farm && stage == 0,
                        target: p.target,
                        farm_key: p.slot_key.clone(),
                        hunt_key,
                        place: p.graveyard.then_some(p.target),
                    }),
                })
            };
            match stood {
                None => map_set(&mut self.packs, &retry_key, PackSlot::Retry(self.clock + BOUNTY_RETRY_S)),
                Some(Stood::Far { dx, dz }) => {
                    let key = format!("{id}:{stage}");
                    if map_get(&self.clues, &key).is_none() {
                        let m = 10f64.max(js::round(jsmath::hypot2(dx, dz) / 10.0) * 10.0);
                        let way = compass8(dx, dz);
                        let m = js::num_str(m);
                        let words = if stage == 1 {
                            format!("You find tracks leading away from the bodies: the rest of the {} fled {m} meters to the {way}.", p.foes)
                        } else {
                            format!("The farmstead lies {m} meters to the {way}.")
                        };
                        d.say(&words);
                        map_set(&mut self.clues, &key, words);
                    }
                    map_set(&mut self.packs, &retry_key, PackSlot::Retry(self.clock + FAR_RECHECK_S));
                }
                Some(Stood::Foes { dx, dz, count }) => {
                    map_del(&mut self.packs, &retry_key);
                    let metres = js::num_str(js::round(jsmath::hypot2(dx, dz)));
                    d.say(&if underground {
                        format!(
                            "You hear {} somewhere deeper in {}: {remaining} of them, about {metres} meters away.",
                            p.foes,
                            p.place.as_deref().unwrap_or("")
                        )
                    } else {
                        format!("You spot {remaining} {}, {metres} meters to the {}!", p.foes, compass8(dx, dz))
                    });
                    if count == 0 {
                        map_set(&mut self.packs, &retry_key, PackSlot::Retry(self.clock + BOUNTY_RETRY_S));
                    } else {
                        map_set(&mut self.packs, &id, PackSlot::Pack(Some(vec![Foe::alive(); count])));
                    }
                }
            }
        }
    }

    /// `tick(dt)`: the lapse, the party's word, the packs, the next notice.
    pub fn tick(&mut self, d: &mut dyn BountyDeps, dt: f64) {
        self.clock += dt;
        self.acc += dt;
        if self.acc < BOUNTY_TICK_S {
            self.show_next_notice(d);
            return;
        }
        self.acc = 0.0;
        let now = d.now();
        if d.shared_clock_on() {
            self.ledger.restamp_never_lapsed(now);
        }
        for h in &mut self.ledger.held {
            if h.taken_at > now {
                h.taken_at = now;
            }
        }
        for gone in self.ledger.lapse(now) {
            let p = self.posting_of(d, &gone.id);
            map_del(&mut self.packs, &gone.id);
            if let Some(p) = p {
                d.say(&format!("The bounty on the {} has lapsed.", p.foes));
            }
        }
        self.ledger.prune(bb::bounty_day(now));
        let paid = self.ledger.paid.clone();
        self.paid_ids.retain(|(k, _)| paid.contains(k));
        self.party_tick(d, now);
        self.pack_tick(d);
        self.show_next_notice(d);
    }

    fn show_next_notice(&mut self, d: &mut dyn BountyDeps) {
        if let Some(n) = self.notices.front() {
            if d.show_notice(n) {
                self.notices.pop_front();
            }
        }
    }

    /// Notices waiting for the screen.
    pub fn pending_notices(&self) -> usize {
        self.notices.len()
    }

    /// A notice taken down unread goes back to the front of the queue.
    pub fn requeue(&mut self, n: Notice) {
        if !self.notices.contains(&n) {
            self.notices.push_front(n);
        }
    }

    /// The packs: `(key, slot)` in their order (a pack by its id, a wait by `retry:<id>`).
    pub fn packs(&self) -> &[(String, PackSlot)] {
        &self.packs
    }

    /// A standing pack's foes, for the world to mark the dead and the gone.
    pub fn pack_mut(&mut self, id: &str) -> Option<&mut Vec<Foe>> {
        match self.packs.iter_mut().find(|(k, _)| k == id).map(|(_, v)| v) {
            Some(PackSlot::Pack(Some(f))) => Some(f),
            _ => None,
        }
    }

    /// `poseField()`: my pose's `bq`, a row's `a` while its pack stands here.
    pub fn pose_field(&self) -> Value {
        bb::bounty_pose_field(&self.ledger, &self.paid_ids, |id| map_get(&self.packs, id).is_some())
    }

    /// `questLogEntries()`: my bounties as the quest log's active side quests.
    pub fn quest_log_entries(&mut self, d: &dyn BountyDeps) -> Vec<Value> {
        let now = d.now();
        let held = self.ledger.held.clone();
        let mut out = Vec::new();
        for h in held {
            let Some(p) = self.posting_of(d, &h.id) else { continue };
            let where_ = if p.kind == "dungeon" && !p.graveyard {
                format!(
                    "Where: {}, {} of {}. Marked on your map with a black circle.",
                    p.place.as_deref().unwrap_or(""),
                    p.dir,
                    p.town.name
                )
            } else {
                format!("Where: {} {} of {}. Marked on your map with a black circle.", p.far, p.dir, p.town.name)
            };
            let mut lines = vec![
                p.tier_label.clone(),
                p.story.clone(),
                String::new(),
                format!("Slain: {} of {} {}.", h.killed, p.count, p.foes),
                where_,
                format!("Reward: {} gold pieces and a piece of kit.", js::num_str(p.gold)),
            ];
            let groups = bounty_groups(p.kind, p.count);
            let stage = bounty_stage(p.kind, p.count, h.killed);
            if groups.len() > 1 {
                lines.push(if stage == 0 {
                    format!("They move in two groups: {} first, then {} more.", groups[0], groups[1])
                } else {
                    format!("The first group is dead. {} {} fled. Follow their trail.", p.count - h.killed, p.foes)
                });
            }
            if let Some(c) = map_get(&self.clues, &format!("{}:{stage}", h.id)) {
                lines.push(c.clone());
            }
            if let Some(f) = &h.from {
                lines.push(format!("Shared with you by {f}."));
            }
            out.push(json!({
                "id": format!("{BOUNTY_QUEST_PREFIX}{}", h.id), "name": format!("Bounty: {}", p.title), "questName": "BOUNTY", "bounty": true,
                "clockSeconds": bb::bounty_minutes_left(Some(h.taken_at), now) * 60.0,
                "messages": [lines.into_iter().map(|t| json!({ "formatting": "text", "text": t })).collect::<Vec<_>>()],
            }));
        }
        out
    }

    /// The board's rows for a town, as I read them now (`boardRows`).
    pub fn board_rows(&mut self, d: &dyn BountyDeps, px: i64, py: i64, name: &str) -> Vec<BoardRow> {
        let now = d.now();
        let level = d.level();
        let sites = self.sites_for(d, px, py);
        let dungeons = self.dungeons_for(d, px, py);
        let wild = d.wild_at(px, py);
        let o = BoardInput {
            day: bb::bounty_day(now) as i64,
            px,
            py,
            name,
            level,
            sites: &sites,
            dungeons: &dungeons,
            wild: wild.as_deref(),
        };
        let posts = bb::board_postings(&o);
        let mut mates: Vec<(String, Vec<(String, String)>)> = Vec::new();
        if let Some(s) = d.social().filter(|s| s.in_party) {
            for m in &s.mates {
                for r in bq(m) {
                    if truthy(r.get("c")) {
                        continue;
                    }
                    let rid = row_id(r);
                    let Some(b) = bb::parse_bounty_id(&rid).filter(|_| bb::bounty_tier_fits(&rid, level)) else {
                        continue;
                    };
                    match mates.iter_mut().find(|(k, _)| *k == b.slot_key) {
                        Some(e) => e.1.push((rid, mate_name(m))),
                        None => mates.push((b.slot_key, vec![(rid, mate_name(m))])),
                    }
                }
            }
        }
        let mut out = Vec::new();
        for p in posts {
            let held = self
                .ledger
                .held
                .iter()
                .find(|h| bb::parse_bounty_id(&h.id).is_some_and(|b| b.slot_key == p.slot_key))
                .cloned();
            let joined = map_get(&mates, &p.slot_key).cloned().unwrap_or_default();
            let shown = match (&held, joined.first()) {
                (Some(h), _) => self.posting_of(d, &h.id),
                (None, Some((jid, _))) => self.posting_of(d, jid),
                _ => None,
            };
            out.push(BoardRow {
                state: self.ledger.posting_state(&p.slot_key),
                mates: joined.into_iter().map(|(_, n)| n).collect(),
                held: held.map(|h| (h.killed, bb::bounty_minutes_left(Some(h.taken_at), now), h.shared)),
                posting: shown.unwrap_or(p),
            });
        }
        out
    }

    /// The bounties I hold for the window's list: `(id, posting, killed, minutes left, shared, from)`.
    pub fn held_rows(&mut self, d: &dyn BountyDeps) -> Vec<(String, Posting, i64, f64, bool, Option<String>)> {
        let now = d.now();
        let held = self.ledger.held.clone();
        held.into_iter()
            .filter_map(|h| {
                let p = self.posting_of(d, &h.id)?;
                Some((h.id.clone(), p, h.killed, bb::bounty_minutes_left(Some(h.taken_at), now), h.shared, h.from))
            })
            .collect()
    }

    /// `mapMarks()`: the black circles, for both maps.
    pub fn map_marks(&mut self, d: &dyn BountyDeps) -> Vec<Value> {
        let held = self.ledger.held.clone();
        held.iter()
            .filter_map(|h| {
                let p = self.posting_of(d, &h.id)?;
                let label = match &p.place {
                    Some(pl) => format!("{} - {pl}", p.foes),
                    None => p.foes.clone(),
                };
                Some(json!({
                    "cx": p.target.px as f64 + 0.5, "cy": p.target.py as f64 + 0.5, "r": BOUNTY_RING_R, "label": label, "id": h.id,
                    "place": p.kind == "dungeon", "farmKey": if p.farm { Value::from(p.slot_key.clone()) } else { Value::Null },
                }))
            })
            .collect()
    }

    /// `farmsWanted()`: the farm bounties I and my party hold, one farm a notice.
    pub fn farms_wanted(&mut self, d: &dyn BountyDeps) -> Vec<Value> {
        let mut ids: Vec<String> = self.ledger.held.iter().map(|h| h.id.clone()).collect();
        if let Some(s) = d.social().filter(|s| s.in_party) {
            for m in &s.mates {
                for r in bq(m) {
                    let rid = row_id(r);
                    if !truthy(r.get("c")) && bb::parse_bounty_id(&rid).is_some() && !ids.contains(&rid) {
                        ids.push(rid);
                    }
                }
            }
        }
        let mut out: Vec<(String, Value)> = Vec::new();
        for id in ids {
            if let Some(p) = self.posting_of(d, &id).filter(|p| p.farm) {
                if map_get(&out, &p.slot_key).is_none() {
                    out.push((p.slot_key.clone(), json!({ "id": p.slot_key, "px": p.target.px, "py": p.target.py })));
                }
            }
        }
        out.into_iter().map(|(_, v)| v).collect()
    }

    /// The host's clock (seconds of ticks), for a test.
    pub fn clock(&self) -> f64 {
        self.clock
    }
}

/// The notices' JSON shape (`{ title, heading, byMate }` and the rest).
pub fn notice_json(n: &Notice) -> Value {
    let mut m = Map::new();
    m.insert("title".into(), n.title.clone().into());
    m.insert("heading".into(), n.heading.clone().into());
    m.insert("byMate".into(), n.by_mate.clone().map_or(Value::Null, Value::from));
    Value::Object(m)
}
