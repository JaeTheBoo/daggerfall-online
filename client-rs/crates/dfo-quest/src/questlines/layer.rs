//! The layer (`qlLayer.js`) and the line runner (`qlLineRunner.js`), kept on the machine
//! ([`crate::Machine::questlines`]). The machine calls it where the JS deps do: a quest's stamp at its start, its
//! reward at GivePc's moment, its outcome at its `end quest`. The host calls [`crate::Machine::questlines_look`] after
//! each tick, as the bridge calls `look`, and answers the service's claims with
//! [`crate::Machine::questlines_answer_claim`] (the JS awaits them).

use std::collections::{BTreeMap, HashMap};

use serde::Serialize;
use serde_json::{json, Value};

use super::law::{self, Moved, Probe};
use super::lines::{self, Line, LineProbe, Need, QL_LINES};
use super::rewards::{self, PaidGold, Piece, RewardRoll};
use super::sheets::sheet_for;
use super::state::{safe_int, QlState};
use crate::action::Kind;
use crate::quest::{Globals, Quest};
use crate::table::QuestTables;
use crate::{Machine, World};

/// How many rewards may wait at once (`OFFERS_MAX`).
pub const OFFERS_MAX: usize = 12;
/// Game seconds between one step's end and the next's start (`STEP_GAP_S`).
pub const STEP_GAP_S: f64 = 3600.0;
/// A later step that ended badly is offered again this much later (`RETRY_GAP_S`).
pub const RETRY_GAP_S: f64 = 86_400.0;
/// A claim not answered is asked again this many ms later, [`CLAIM_TRIES`] times, then every [`CLAIM_SLOW_MS`].
pub const CLAIM_RETRY_MS: f64 = 60_000.0;
/// See [`CLAIM_RETRY_MS`].
pub const CLAIM_TRIES: u32 = 5;
/// See [`CLAIM_RETRY_MS`].
pub const CLAIM_SLOW_MS: f64 = 600_000.0;

/// A reward waiting to be chosen.
#[derive(Clone, Debug, PartialEq, Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Offer {
    /// Its id.
    pub id: i64,
    /// The quest that rolled it.
    pub quest_name: String,
    /// The quest's title.
    pub title: String,
    /// The outcome it pays.
    pub outcome: String,
    /// The reward's tier.
    pub tier: i64,
    /// The pieces, one to take.
    pub pieces: Vec<Piece>,
}

/// `trimOffers`: the waiting rewards cut to [`OFFERS_MAX`], the oldest naming no piece first. Answers those dropped.
pub fn trim_offers(list: &mut Vec<Offer>) -> Vec<Offer> {
    let mut dropped = Vec::new();
    while list.len() > OFFERS_MAX {
        let i = list
            .iter()
            .position(|o| !o.pieces.iter().any(|p| p.named))
            .unwrap_or(0);
        dropped.push(list.remove(i));
    }
    dropped
}

/// One line's record (`freshLine`).
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct LineRecord {
    /// The step it stands at.
    pub step: usize,
    /// Each step's outcome: `{ id, text }`.
    pub outcomes: BTreeMap<String, Value>,
    /// Done.
    pub done: bool,
    /// When its next step may start (the character's clock).
    pub wait: f64,
    /// What the service said of each step's claim.
    pub claims: BTreeMap<String, String>,
    /// When it was taken.
    pub begun: f64,
    /// When its last letter came.
    pub lettered: f64,
    /// Its step set aside by the runner, out of season.
    pub aside: bool,
    /// The player took it.
    pub taken: bool,
    /// Its next step could not begin here.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub stalled: bool,
    /// A later step failed and is offered again.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub retry: bool,
}

/// A claim the service is asked (`{ line, step, phase, choice }`).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Claim {
    /// The line.
    pub line: String,
    /// The step.
    pub step: usize,
    /// `open` or `end`.
    pub phase: &'static str,
    /// A choice the claim carries.
    pub choice: Option<String>,
    #[serde(skip)]
    next: f64,
    #[serde(skip)]
    tries: u32,
    #[serde(skip)]
    busy: bool,
    #[serde(skip)]
    lost: bool,
    #[serde(skip)]
    generation: u64,
    /// The service's refusal while it waits.
    #[serde(skip)]
    pub refused: Option<String>,
}

/// The service's answer to a claim: `ok` with its data, or the error and HTTP status.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClaimAnswer {
    /// Answered.
    pub ok: bool,
    /// Its data (`opened`, `witnessed`, `title`, `titleHeld`, `key`, `keyHeld`, `keys`, `why`).
    pub data: Value,
    /// The error word.
    pub error: Option<String>,
    /// The HTTP status, where one came.
    pub status: Option<u16>,
}

/// What the layer tells the host at a look (`look`'s news): a quest whose latch moved.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct News {
    /// The quest.
    pub uid: u64,
    /// What moved.
    #[serde(flatten)]
    pub moved: Moved,
}

/// The layer's state.
#[derive(Clone, Debug, Default)]
pub struct Layer {
    /// The rewards waiting, oldest first.
    pub offers: Vec<Offer>,
    /// The next offer's id.
    pub next_offer: i64,
    /// The gold each running quest's GivePc paid, by uid.
    pub golds: BTreeMap<u64, PaidGold>,
    /// The quests finished well (upper-case name to outcome id) and the named pieces taken (`named:<QUEST>`).
    pub history: BTreeMap<String, String>,
    /// The lines begun.
    pub lines: BTreeMap<String, LineRecord>,
    /// The claims still to ask.
    pub pending: Vec<Claim>,
    waiting: HashMap<u64, (Offer, RewardRoll)>,
    generation: u64,
}

struct RunProbe<'a> {
    world: &'a dyn World,
    lines: &'a BTreeMap<String, LineRecord>,
}

impl LineProbe for RunProbe<'_> {
    fn level(&self) -> i64 {
        i64::from(self.world.player_level().max(1))
    }
    fn line_done(&self, id: &str) -> bool {
        self.lines.get(id).is_some_and(|r| r.done)
    }
    fn online(&self) -> bool {
        self.world.ql_service() && self.world.is_online()
    }
    fn registered(&self) -> bool {
        self.world.ql_service() && !self.world.ql_guest()
    }
    fn need(&self, n: Need) -> bool {
        self.world.ql_need(n)
    }
}

fn scripts_pay(q: &Quest) -> bool {
    q.tasks
        .iter()
        .flat_map(|t| &t.actions)
        .any(|a| match &a.kind {
            Kind::QlPaid(_) | Kind::TrainPc(_) => true,
            Kind::GivePc(g) => {
                g.is_nothing
                    || q.resource(&g.item_symbol.name)
                        .and_then(|r| r.item())
                        .is_none_or(|i| i.item_name != "letter")
            }
            _ => false,
        })
}

fn courier_give(q: &Quest, a: &crate::action::Action) -> bool {
    matches!(&a.kind, Kind::GivePc(g) if g.text_id != 0 && !a.is_complete
        && q.resource(&g.item_symbol.name).and_then(|r| r.item()).is_some_and(|i| i.item_name == "letter"))
}

/// `letterOnItsWay`: a step's courier letter sent and not yet handed over.
pub fn letter_on_its_way(q: &Quest) -> bool {
    if q.complete || q.shelved_at.is_some() {
        return false;
    }
    q.tasks.iter().any(|t| {
        let clock = q.resource(&t.symbol.name).and_then(|r| r.clock());
        (t.triggered || clock.is_some_and(|c| c.enabled && !c.finished))
            && t.actions.iter().any(|a| courier_give(q, a))
    })
}

fn has_courier(q: &Quest) -> bool {
    q.tasks
        .iter()
        .flat_map(|t| &t.actions)
        .any(|a| courier_give(q, a))
}

fn running(q: &Quest, name: &str) -> bool {
    q.name == name && !q.complete && !q.tombstoned
}

impl Layer {
    /// A layer with nothing waiting.
    pub fn new() -> Layer {
        Layer {
            next_offer: 1,
            ..Layer::default()
        }
    }

    /// `stamp` (`deps.questlinesStamp`): a fresh state with the quest's tier while the switch is on, else `None`.
    pub fn stamp(&self, q: &Quest, world: &mut dyn World) -> Option<QlState> {
        if !world.questlines_on() {
            return None;
        }
        let meta = world.quest_meta(&q.name);
        let init = meta
            .as_ref()
            .is_some_and(|m| m.scope == crate::share::MetaScope::Init);
        let sheet = sheet_for(&q.name);
        if sheet.is_some()
            && !["S0000977", "_BRISIEN"].contains(&q.name.as_str())
            && !world.is_start_quest(&q.name)
            && !init
        {
            world.questlines_first_use();
        }
        let tier = law::quest_tier_of(
            if init {
                None
            } else {
                world.quest_min_req(&q.name)
            },
            i64::from(world.player_level().max(1)),
            meta.as_ref()
                .is_some_and(|m| m.scope == crate::share::MetaScope::Social),
            sheet.and_then(|s| safe_int(s.tier.as_ref())),
        );
        Some(QlState {
            tier,
            ..QlState::default()
        })
    }

    /// `reward` (GivePc's moment): the gold reward scaled by the outcome the state holds now, the quest marked paid.
    /// `item` is the reward's Item symbol (`None`: `give pc nothing`, or gold already paid). A letter is no pay.
    pub fn reward(
        &mut self,
        q: &mut Quest,
        item: Option<&str>,
        shares: i32,
        world: &mut dyn World,
        globals: &Globals,
    ) {
        if q.ql.is_none() {
            return;
        }
        let res = item.and_then(|s| q.resource(s)).and_then(|r| r.item());
        if res.is_some_and(|i| i.item_name == "letter") {
            self.lettered(q, world);
            return;
        }
        let sheet = sheet_for(&q.name);
        if let Some(sheet) = sheet {
            let p = Probe {
                world,
                globals,
                ending: false,
            };
            law::observe(q, sheet, &p, false, false);
        }
        let paid = q.ql.as_ref().is_some_and(|s| s.paid);
        if let (Some(sheet), Some(sym), false) = (sheet, item, paid) {
            let p = Probe {
                world,
                globals,
                ending: false,
            };
            let now = law::outcome_now(q, sheet, &p).or_else(|| law::fallback_outcome(true, sheet));
            if let Some(it) = q.resource_mut(sym).and_then(|r| r.item_mut()) {
                let gold = it.data.as_ref().is_some_and(crate::save::is_gold_pieces);
                if gold {
                    let before = it
                        .data
                        .as_ref()
                        .and_then(|d| d.get("stackCount"))
                        .and_then(Value::as_f64)
                        .unwrap_or(0.0)
                        .floor()
                        .max(0.0) as i64;
                    let after = rewards::scaled_gold(before, now);
                    if let Some(d) = it.data.as_mut() {
                        d["stackCount"] = json!(after);
                    }
                    if it.gold.is_some() {
                        it.gold = Some(after as i32);
                    }
                    self.golds.insert(
                        q.uid,
                        PaidGold {
                            base: before,
                            factor: rewards::gold_factor(now),
                            shares: i64::from(shares.max(1)),
                        },
                    );
                }
            }
        }
        if let Some(st) = q.ql.as_mut() {
            st.paid = true;
        }
    }

    /// `ending` (`deps.questEnding`, a quest's own `end quest`): the outcome settled, the standing it names moved, the
    /// gold still owed paid, and its choice of gear rolled and set waiting. Once a quest. Answers the offer made.
    pub fn ending(
        &mut self,
        q: &mut Quest,
        world: &mut dyn World,
        globals: &Globals,
        tables: &QuestTables,
    ) -> Option<Offer> {
        if q.ql.as_ref().is_none_or(|s| s.moved) {
            return None;
        }
        let sheet = sheet_for(&q.name)?;
        law::observe(
            q,
            sheet,
            &Probe {
                world,
                globals,
                ending: true,
            },
            true,
            true,
        );
        if let Some(st) = q.ql.as_mut() {
            st.moved = true;
        }
        let outcome = law::outcome_of(q, sheet);
        self.ended(q, outcome, world);
        if outcome.map_or(q.success, |o| !o.failure) {
            self.history.insert(
                q.name.to_uppercase(),
                outcome.map_or("done".into(), |o| o.id.clone()),
            );
        }
        let paid_gold = self.golds.remove(&q.uid);
        let outcome = outcome?;
        if !(outcome.failure && world.shared_clock()) {
            for (fid, _, amount) in rewards::standing_moves_of(tables, outcome) {
                world.change_reputation(fid, amount as i32, false);
            }
        }
        if let Some(l) = safe_int(outcome.legal.as_ref()).filter(|&l| l != 0) {
            world.change_legal_rep(l as i32);
        }
        let owed = rewards::gold_still_owed(paid_gold.as_ref(), Some(outcome));
        if owed > 0 {
            world.add_gold(owed as i32);
            world.add_hud_text(&format!(
                "You receive {owed} more gold pieces for how it ended."
            ));
        }
        let st = q.ql.as_ref()?;
        if !rewards::pay_profile_of(Some(outcome)).gear
            || outcome.failure
            || !(st.paid || q.success)
        {
            return None;
        }
        let tier = rewards::reward_tier(st.tier, Some(outcome));
        let line = q.name.clone();
        let named = outcome.named.clone().filter(|_| {
            !self.history.contains_key(&format!("named:{line}"))
                && !self
                    .offers
                    .iter()
                    .any(|x| x.quest_name == line && x.pieces.iter().any(|p| p.named))
        });
        let meta = Offer {
            id: 0,
            quest_name: q.name.clone(),
            title: q
                .display_name
                .clone()
                .filter(|t| !t.is_empty())
                .unwrap_or_else(|| q.name.clone()),
            outcome: outcome.id.clone(),
            tier,
            pieces: Vec::new(),
        };
        let roll = RewardRoll {
            seed: rewards::reward_seed(&q.name, q.uid, q.start_time),
            level: i64::from(world.player_level().max(1)),
            tier,
            named,
        };
        if world.quest_home_holds(q.uid) {
            self.waiting.insert(q.uid, (meta, roll));
            return None;
        }
        let pieces = world.roll_reward_choice(&roll);
        self.offered(meta, pieces, world)
    }

    /// `gearHeard`: the home's answer to a quest's end - its pieces, or (`off`) the page's own roll.
    pub fn gear_heard(&mut self, uid: u64, answer: &Value, world: &mut dyn World) -> Option<Offer> {
        let (meta, roll) = self.waiting.remove(&uid)?;
        let pieces = if answer.get("ok") == Some(&Value::Bool(false))
            && answer.get("why").and_then(Value::as_str) == Some("off")
        {
            world.roll_reward_choice(&roll)
        } else {
            answer
                .get("gear")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter(|p| {
                    p.get("item").is_some_and(Value::is_object)
                        && p.get("kind").is_some_and(Value::is_string)
                })
                .take(rewards::REWARD_CHOICES)
                .map(|p| Piece {
                    item: p["item"].clone(),
                    tier: match &p["tier"] {
                        Value::String(s) => s.clone(),
                        v => v.to_string(),
                    },
                    kind: p["kind"].as_str().unwrap_or("").to_string(),
                    named: p.get("named") == Some(&Value::Bool(true)),
                })
                .collect()
        };
        self.offered(meta, pieces, world)
    }

    fn offered(
        &mut self,
        mut meta: Offer,
        pieces: Vec<Piece>,
        world: &mut dyn World,
    ) -> Option<Offer> {
        if pieces.is_empty() {
            return None;
        }
        meta.id = self.next_offer;
        meta.pieces = pieces;
        self.next_offer += 1;
        self.offers.push(meta.clone());
        let dropped = trim_offers(&mut self.offers);
        for gone in &dropped {
            world.questline_offer_dropped(gone);
        }
        if dropped.iter().any(|d| d.id == meta.id) {
            return None;
        }
        world.questline_offer(&meta);
        Some(meta)
    }

    /// `take`: the player takes piece `index` of offer `id`; it goes through the host's door and the offer is gone.
    pub fn take(&mut self, id: i64, index: usize, world: &mut dyn World) -> Option<Value> {
        if !world.has_reward_door() {
            return None;
        }
        let i = self.offers.iter().position(|o| o.id == id)?;
        let piece = self.offers[i].pieces.get(index)?.clone();
        world.offer_reward_piece(&piece.item);
        let offer = self.offers.remove(i);
        if piece.named {
            let name = match piece.item.get("name") {
                Some(Value::String(s)) => s.clone(),
                Some(v) => v.to_string(),
                None => "undefined".into(),
            };
            self.history
                .insert(format!("named:{}", offer.quest_name), name);
        }
        Some(piece.item)
    }

    /// The offers the window shows: none on a host with no door.
    pub fn visible_offers(&self, world: &dyn World) -> Vec<Offer> {
        if world.has_reward_door() {
            self.offers.clone()
        } else {
            Vec::new()
        }
    }

    /// `act`: an act heard by every running stamped quest. Answers how many heard it.
    pub fn act(quests: &mut [Quest], kind: &str, n: f64) -> usize {
        if kind.is_empty() || n.is_nan() || n <= 0.0 {
            return 0;
        }
        let mut heard = 0;
        for q in quests {
            if q.complete || q.tombstoned || q.shelved_at.is_some() {
                continue;
            }
            if let Some(st) = q.ql.as_mut() {
                *st.acts.entry(kind.to_string()).or_insert(0) += n.floor() as i64;
                heard += 1;
            }
        }
        heard
    }

    /// `outcomeLine`: the settled outcome's words (the sheet's English), or `None`.
    pub fn outcome_line(q: &Quest) -> Option<String> {
        q.ql.as_ref()?;
        Some(law::outcome_of(q, sheet_for(&q.name)?)?.text.clone())
    }

    /// The row's `gear`: whether the quest can still pay a choice of gear.
    pub fn gear_of(q: &Quest) -> bool {
        let (Some(sheet), Some(st)) = (sheet_for(&q.name), q.ql.as_ref()) else {
            return false;
        };
        let pays = |x: &super::sheets::Outcome| !x.failure && rewards::pay_profile_of(Some(x)).gear;
        let o = law::outcome_of(q, sheet);
        if !o.map_or_else(|| sheet.outcomes.iter().any(pays), pays) {
            return false;
        }
        st.paid || q.success || (!q.complete && scripts_pay(q))
    }

    // ---- the line runner ----

    fn queue_claim(
        &mut self,
        line: &str,
        step: usize,
        phase: &'static str,
        choice: Option<String>,
        world: &dyn World,
    ) -> Option<usize> {
        if !world.ql_service() {
            return None;
        }
        let paid = if phase == "open" {
            lines::line_service_of(line).is_some()
        } else {
            lines::ql_step_claimed(line, step)
        };
        if !paid
            || self
                .pending
                .iter()
                .any(|c| c.line == line && c.step == step && c.phase == phase)
        {
            return None;
        }
        self.pending.push(Claim {
            line: line.into(),
            step,
            phase,
            choice,
            next: 0.0,
            tries: 0,
            busy: false,
            lost: false,
            generation: self.generation,
            refused: None,
        });
        Some(self.pending.len() - 1)
    }

    /// `lettered`: a line's step handed its letter; the next courier waits [`STEP_GAP_S`] from it.
    pub fn lettered(&mut self, q: &Quest, world: &dyn World) {
        if let Some((l, i)) = lines::line_step_of(&q.name) {
            if let Some(r) = self.lines.get_mut(l.id).filter(|r| !r.done && r.step == i) {
                r.lettered = world.now_seconds().max(1.0);
            }
        }
    }

    /// `ended`: a line's step ended - the line moves on, a failed later step waits a day, a failed first step goes
    /// back on offer.
    pub fn ended(
        &mut self,
        q: &Quest,
        outcome: Option<&super::sheets::Outcome>,
        world: &dyn World,
    ) {
        let Some((l, i)) = lines::line_step_of(&q.name) else {
            return;
        };
        let now = world.now_seconds();
        let Some(r) = self.lines.get_mut(l.id).filter(|r| !r.done && r.step == i) else {
            return;
        };
        let good = outcome.map_or(q.success, |o| !o.failure);
        r.stalled = false;
        if !good && i == 0 {
            self.reoffer(l.id);
            return;
        }
        if !good {
            r.wait = now + RETRY_GAP_S;
            r.retry = true;
            return;
        }
        r.retry = false;
        r.outcomes.insert(i.to_string(), json!({ "id": outcome.map_or("done", |o| o.id.as_str()), "text": Layer::outcome_line(q) }));
        r.step += 1;
        r.wait = now + STEP_GAP_S;
        if r.step >= l.steps.len() {
            r.done = true;
        }
        self.queue_claim(l.id, i, "end", outcome.map(|o| o.id.clone()), world);
    }

    /// `dropped`: a step's quest gone without its end is offered again a day later.
    pub fn dropped(&mut self, q: &Quest, world: &dyn World) {
        let now = world.now_seconds();
        let Some((l, i)) = lines::line_step_of(&q.name) else {
            return;
        };
        if let Some(r) = self.lines.get_mut(l.id) {
            if !r.done && r.step == i && !q.complete && r.wait <= now {
                r.wait = now + RETRY_GAP_S;
                r.stalled = true;
            }
        }
    }

    fn reoffer(&mut self, id: &str) {
        self.lines.remove(id);
        self.pending.retain(|c| c.line != id);
    }

    /// The claims due now, marked busy: the host asks the service and answers each with
    /// [`Machine::questlines_answer_claim`].
    pub fn due_claims(&mut self, now_ms: f64) -> Vec<Claim> {
        let mut out = Vec::new();
        for c in &mut self.pending {
            if c.next <= now_ms && !c.busy {
                c.busy = true;
                out.push(c.clone());
            }
        }
        out
    }

    /// The service's answer to a claim (`ask`'s second half).
    pub fn answer_claim(
        &mut self,
        claim: &Claim,
        a: &ClaimAnswer,
        now_ms: f64,
        world: &mut dyn World,
    ) {
        let Some(ci) = self
            .pending
            .iter()
            .position(|c| c.line == claim.line && c.step == claim.step && c.phase == claim.phase)
        else {
            return;
        };
        self.pending[ci].busy = false;
        if claim.generation != self.generation || !self.lines.contains_key(&claim.line) {
            return;
        }
        let d = a.ok.then(|| {
            if a.data.is_object() {
                a.data.clone()
            } else {
                json!({})
            }
        });
        let why = d
            .as_ref()
            .and_then(|d| d.get("why"))
            .and_then(Value::as_str)
            .map(str::to_string);
        let answered = d.as_ref().is_some_and(|d| {
            why.as_deref() == Some("unpaid")
                || if claim.phase == "open" {
                    d.get("opened")
                        .is_some_and(|v| !matches!(v, Value::Null | Value::Bool(false)))
                } else {
                    d.get("witnessed") == Some(&Value::Bool(true))
                }
        });
        let key = claim.step.to_string();
        if answered {
            let c = self.pending.remove(ci);
            let Some(rec) = self.lines.get_mut(&claim.line) else {
                return;
            };
            let said = if why.as_deref() == Some("unpaid") {
                "refused:unpaid".to_string()
            } else if claim.phase == "open" {
                rec.claims
                    .get(&key)
                    .cloned()
                    .unwrap_or_else(|| "opened".into())
            } else {
                "witnessed".into()
            };
            rec.claims.insert(key, said);
            let d = d.unwrap_or_default();
            let title = d.get("title").filter(|v| !v.is_null()).or_else(|| {
                c.lost
                    .then(|| d.get("titleHeld"))
                    .flatten()
                    .filter(|v| !v.is_null())
            });
            let truthy = |k: &str| {
                d.get(k)
                    .is_some_and(|v| !matches!(v, Value::Null | Value::Bool(false)))
            };
            if title.is_some() || truthy("key") || truthy("keyHeld") {
                world.questline_honour(&json!({
                    "line": claim.line, "title": title.cloned().unwrap_or(Value::Null), "key": truthy("key"),
                    "keys": safe_int(d.get("keys")), "keyHeld": truthy("keyHeld"),
                }));
            }
            return;
        }
        let c = &mut self.pending[ci];
        if d.is_none() && !a.status.is_some_and(|s| (400..500).contains(&s)) {
            c.lost = true;
        }
        if d.is_some() && claim.phase == "end" {
            if let Some(rec) = self.lines.get_mut(&claim.line) {
                rec.claims.insert(
                    key,
                    if why.as_deref() == Some("guest") {
                        "refused:guest".into()
                    } else {
                        "unseen".into()
                    },
                );
            }
        }
        c.refused = (!a.ok)
            .then(|| {
                a.error
                    .clone()
                    .filter(|e| e == "ql-closed" || e == "ql-body")
            })
            .flatten();
        c.tries += 1;
        c.next = now_ms
            + if c.tries < CLAIM_TRIES {
                CLAIM_RETRY_MS
            } else {
                CLAIM_SLOW_MS
            };
    }

    /// The runner's save (`snapshot`'s `lines`).
    pub fn lines_snapshot(&self) -> Value {
        serde_json::to_value(&self.lines).unwrap_or(Value::Null)
    }

    /// The layer's save (`snapshot`): offers, the next id, the lines, history and the gold of quests still held.
    pub fn snapshot(&self, held: &[u64]) -> Value {
        json!({
            "offers": self.offers,
            "nextOffer": self.next_offer,
            "lines": self.lines_snapshot(),
            "history": self.history,
            "gold": self.golds.iter().filter(|(u, _)| held.contains(u)).map(|(u, g)| (u.to_string(), json!(g))).collect::<serde_json::Map<_, _>>(),
        })
    }
}

fn history_key_ok(k: &str) -> bool {
    let body = k.strip_prefix("named:").unwrap_or(k);
    (1..=12).contains(&body.len())
        && body
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'$' || b == b'_')
}

impl Machine {
    /// `stamp` through the machine's layer (`deps.questlinesStamp`), `None` with no layer.
    pub(crate) fn questlines_stamp(&mut self, q: &Quest, world: &mut dyn World) -> Option<QlState> {
        self.questlines.as_ref()?.stamp(q, world)
    }

    /// The bridge's `look` after a tick: latch what each stamped quest's state shows, then each begun line's next
    /// step when it is due. Answers the quests whose latch moved.
    pub fn questlines_look(&mut self, world: &mut dyn World) -> Vec<News> {
        let Some(mut layer) = self.questlines.take() else {
            return Vec::new();
        };
        let mut news = Vec::new();
        for q in &mut self.quests {
            if q.ql.is_none() || q.tombstoned {
                continue;
            }
            let Some(sheet) = sheet_for(&q.name) else {
                continue;
            };
            let moved = law::observe(
                q,
                sheet,
                &Probe {
                    world,
                    globals: &self.globals,
                    ending: false,
                },
                false,
                false,
            );
            if !moved.is_empty() {
                news.push(News { uid: q.uid, moved });
            }
        }
        self.run_lines(&mut layer, world);
        self.questlines = Some(layer);
        news
    }

    fn running_step(&self, name: &str) -> Option<(u64, bool, bool)> {
        self.quests
            .iter()
            .find(|q| running(q, name))
            .map(|q| (q.uid, q.shelved_at.is_some(), false))
            .or_else(|| {
                self.to_invoke
                    .iter()
                    .find(|q| q.name == name)
                    .map(|q| (q.uid, q.shelved_at.is_some(), true))
            })
    }

    fn step_quest(&self, uid: u64) -> Option<&Quest> {
        self.quests
            .iter()
            .chain(self.to_invoke.iter())
            .find(|q| q.uid == uid)
    }

    fn courier_may(&self, layer: &Layer, s: f64) -> bool {
        layer.lines.iter().all(|(id, r)| {
            if r.lettered > 0.0 && r.lettered > s - STEP_GAP_S {
                return false;
            }
            let step = (!r.done)
                .then(|| lines::line_by_id(id).and_then(|l| l.steps.get(r.step)))
                .flatten();
            let q = step
                .and_then(|st| self.running_step(st.quest))
                .and_then(|(u, _, inv)| self.step_quest(u).map(|q| (q, inv)));
            !q.is_some_and(|(q, inv)| letter_on_its_way(q) || (inv && has_courier(q)))
        })
    }

    fn run_lines(&mut self, layer: &mut Layer, world: &mut dyn World) {
        if !world.questlines_on() {
            return;
        }
        let s = world.now_seconds();
        for l in &QL_LINES {
            let Some(rec) = layer.lines.get(l.id).cloned() else {
                continue;
            };
            let step_name = l.steps.get(rec.step).map(|st| st.quest);
            let run = step_name.and_then(|n| self.running_step(n));
            if rec.stalled && !rec.done && run.is_some() {
                if let Some(r) = layer.lines.get_mut(l.id) {
                    r.stalled = false;
                    r.wait = 0.0;
                }
            }
            if !rec.done && rec.step == 0 && run.is_none() {
                layer.reoffer(l.id);
                continue;
            }
            let rec = layer.lines.get(l.id).cloned().unwrap_or_default();
            if rec.done || rec.wait > s {
                continue;
            }
            if let Some((uid, shelved, _)) = run {
                self.keep_season(layer, l, uid, shelved, world);
            }
            let probe = RunProbe {
                world,
                lines: &layer.lines,
            };
            if l.opens.online && !probe.online() || l.opens.account && !probe.registered() {
                continue;
            }
            self.start_step(layer, l, world);
        }
    }

    fn keep_season(
        &mut self,
        layer: &mut Layer,
        l: &Line,
        uid: u64,
        shelved: bool,
        world: &mut dyn World,
    ) {
        let step = layer.lines.get(l.id).map_or(0, |r| r.step);
        let unmet = !lines::unmet_needs(
            l,
            step,
            &RunProbe {
                world,
                lines: &layer.lines,
            },
        )
        .is_empty();
        if unmet {
            if !shelved && self.shelve_quest(uid, None, world).is_ok() {
                if let Some(r) = layer.lines.get_mut(l.id) {
                    r.aside = true;
                }
            }
            return;
        }
        if !layer.lines.get(l.id).is_some_and(|r| r.aside)
            || (shelved && self.reclaim_quest(uid, world).is_err())
        {
            return;
        }
        if let Some(r) = layer.lines.get_mut(l.id) {
            r.aside = false;
        }
    }

    fn start_step(&mut self, layer: &mut Layer, l: &'static Line, world: &mut dyn World) {
        let Some(rec) = layer.lines.get(l.id) else {
            return;
        };
        let i = rec.step;
        let Some(step) = l.steps.get(i) else { return };
        if self.running_step(step.quest).is_some() {
            if !rec.claims.contains_key(&i.to_string()) {
                layer.queue_claim(l.id, i, "open", None, world);
            }
            return;
        }
        if !lines::unmet_needs(
            l,
            i,
            &RunProbe {
                world,
                lines: &layer.lines,
            },
        )
        .is_empty()
        {
            return;
        }
        if !self.courier_may(layer, world.now_seconds()) {
            return;
        }
        let started = self.schedule_quest_by_name(step.quest, world).is_some();
        let now = world.now_seconds();
        let Some(rec) = layer.lines.get_mut(l.id) else {
            return;
        };
        if !started {
            rec.wait = now + RETRY_GAP_S;
            rec.stalled = true;
            return;
        }
        rec.stalled = false;
        rec.retry = false;
        layer.queue_claim(l.id, i, "open", None, world);
    }

    /// `scheduleQuestByName`: the quest read and parsed now, started on the next tick; its uid, `None` where it has
    /// no script or will not parse.
    pub fn schedule_quest_by_name(&mut self, name: &str, world: &mut dyn World) -> Option<u64> {
        let lines = world.quest_source(name)?;
        let dice = (self.new_dice)(name);
        match self.parse(&lines, 0, world, dice) {
            Ok(q) => {
                let uid = q.uid;
                self.schedule(q);
                Some(uid)
            }
            Err(e) => {
                self.faults.push((name.to_string(), e));
                None
            }
        }
    }

    fn first_shelved(&self, layer: &Layer, l: &Line) -> Option<u64> {
        let rec = layer.lines.get(l.id)?;
        if rec.done || rec.step != 0 || rec.aside {
            return None;
        }
        self.running_step(l.steps.first()?.quest)
            .filter(|r| r.1)
            .map(|r| r.0)
    }

    /// `takeLine`: the player takes a line on offer; its first step's quest starts now (`read`: the one an offer was
    /// parsed from). `Err` names why not: `off`, `unknown`, `begun`, `closed`, `noplace`.
    pub fn questlines_take_line(
        &mut self,
        id: &str,
        read: Option<Quest>,
        world: &mut dyn World,
    ) -> Result<(), &'static str> {
        let Some(mut layer) = self.questlines.take() else {
            return Err("off");
        };
        let r = self.take_line(&mut layer, id, read, world);
        self.questlines = Some(layer);
        r
    }

    fn take_line(
        &mut self,
        layer: &mut Layer,
        id: &str,
        read: Option<Quest>,
        world: &mut dyn World,
    ) -> Result<(), &'static str> {
        if !world.questlines_on() {
            return Err("off");
        }
        let l = lines::line_by_id(id).ok_or("unknown")?;
        if let Some(uid) = self.first_shelved(layer, l) {
            return self
                .reclaim_quest(uid, world)
                .map(|_| ())
                .map_err(|_| "begun");
        }
        if layer.lines.contains_key(id) {
            return Err("begun");
        }
        if !lines::line_opens(
            l,
            &RunProbe {
                world,
                lines: &layer.lines,
            },
        ) {
            return Err("closed");
        }
        let first = l.steps.first().map_or("", |s| s.quest);
        let copy = self.running_step(first);
        if let Some((uid, true, _)) = copy {
            if self.reclaim_quest(uid, world).is_err() {
                return Err("begun");
            }
        }
        let read = read.filter(|q| copy.is_none() && q.name.to_uppercase() == first && !q.complete);
        let ok = if let Some(q) = read {
            self.start(q, world).is_ok()
        } else {
            copy.is_some() || self.schedule_quest_by_name(first, world).is_some()
        };
        if !ok {
            return Err("noplace");
        }
        let s = world.now_seconds().max(1.0);
        layer.lines.insert(
            id.into(),
            LineRecord {
                begun: s,
                lettered: s,
                taken: true,
                ..LineRecord::default()
            },
        );
        layer.queue_claim(id, 0, "open", None, world);
        Ok(())
    }

    /// `onOffer`: the line is on offer now.
    pub fn questlines_on_offer(&self, id: &str, world: &dyn World) -> bool {
        let (Some(layer), Some(l)) = (self.questlines.as_ref(), lines::line_by_id(id)) else {
            return false;
        };
        world.questlines_on()
            && if layer.lines.contains_key(id) {
                self.first_shelved(layer, l).is_some()
            } else {
                lines::line_opens(
                    l,
                    &RunProbe {
                        world,
                        lines: &layer.lines,
                    },
                )
            }
    }

    /// The service's answer to a claim [`Layer::due_claims`] handed out.
    pub fn questlines_answer_claim(
        &mut self,
        claim: &Claim,
        answer: &ClaimAnswer,
        now_ms: f64,
        world: &mut dyn World,
    ) {
        if let Some(l) = self.questlines.as_mut() {
            l.answer_claim(claim, answer, now_ms, world);
        }
    }

    /// QL11 (`act`): an act the player did, heard by every running stamped quest.
    pub fn questlines_act(&mut self, kind: &str, n: f64) -> usize {
        if self.questlines.is_none() || !super::acts::is_act(kind) {
            return 0;
        }
        Layer::act(&mut self.quests, kind, n)
    }

    /// The layer's save, `None` with no layer.
    pub fn questlines_snapshot(&self) -> Option<Value> {
        let held: Vec<u64> = self.quests.iter().map(|q| q.uid).collect();
        self.questlines.as_ref().map(|l| l.snapshot(&held))
    }

    /// `restore`: the layer's save read back (the machine restored first).
    pub fn questlines_restore(&mut self, data: &Value, world: &mut dyn World) {
        let mut layer = Layer::new();
        if let Some(h) = data.get("history").and_then(Value::as_object) {
            for (k, v) in h {
                if let (Some(v), true) = (v.as_str(), history_key_ok(k)) {
                    layer.history.insert(k.clone(), v.to_string());
                }
            }
        }
        layer.offers = data
            .get("offers")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter(|o| {
                safe_int(o.get("id")).is_some()
                    && o.get("pieces")
                        .and_then(Value::as_array)
                        .is_some_and(|p| !p.is_empty())
            })
            .filter_map(|o| serde_json::from_value(o.clone()).ok())
            .collect();
        trim_offers(&mut layer.offers);
        layer.next_offer = safe_int(data.get("nextOffer"))
            .unwrap_or(1)
            .max(layer.offers.iter().map(|o| o.id + 1).max().unwrap_or(1))
            .max(1);
        for (k, g) in data
            .get("gold")
            .and_then(Value::as_object)
            .into_iter()
            .flatten()
        {
            let Ok(uid) = k.parse::<u64>() else { continue };
            let base = safe_int(g.get("base")).filter(|&b| b >= 0);
            let factor = g
                .get("factor")
                .and_then(Value::as_f64)
                .filter(|f| f.is_finite());
            let shares = safe_int(g.get("shares")).filter(|&s| s >= 1);
            if let (true, Some(base), Some(factor), Some(shares)) =
                (self.quest(uid).is_some(), base, factor, shares)
            {
                layer.golds.insert(
                    uid,
                    PaidGold {
                        base,
                        factor,
                        shares,
                    },
                );
            }
        }
        layer.generation = self.questlines.as_ref().map_or(0, |l| l.generation) + 1;
        self.restore_lines(&mut layer, data.get("lines").unwrap_or(&Value::Null), world);
        self.questlines = Some(layer);
    }

    fn restore_lines(&mut self, layer: &mut Layer, data: &Value, world: &mut dyn World) {
        let Some(map) = data.as_object() else { return };
        for (id, r) in map {
            let (Some(l), true) = (lines::line_by_id(id), r.is_object()) else {
                continue;
            };
            let step0 = safe_int(r.get("step")).unwrap_or(0);
            let b = |k: &str| {
                r.get(k).is_some_and(|v| {
                    !matches!(v, Value::Null | Value::Bool(false)) && v.as_f64() != Some(0.0)
                })
            };
            if !b("taken")
                && !b("done")
                && step0 == 0
                && self.sent_undelivered(l.steps[0].quest, world)
            {
                continue;
            }
            let step = step0.clamp(0, l.steps.len() as i64) as usize;
            let num = |k: &str| {
                r.get(k)
                    .and_then(Value::as_f64)
                    .filter(|f| f.is_finite())
                    .unwrap_or(0.0)
            };
            let rec = LineRecord {
                step,
                done: b("done") || step >= l.steps.len(),
                wait: num("wait"),
                begun: num("begun"),
                lettered: num("lettered"),
                stalled: b("stalled"),
                retry: b("retry"),
                aside: b("aside"),
                taken: true,
                outcomes: r
                    .get("outcomes")
                    .and_then(Value::as_object)
                    .map(|m| m.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
                    .unwrap_or_default(),
                claims: r
                    .get("claims")
                    .and_then(Value::as_object)
                    .map(|m| {
                        m.iter()
                            .filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_string())))
                            .collect()
                    })
                    .unwrap_or_default(),
            };
            layer.lines.insert(id.clone(), rec.clone());
            for i in 0..=rec.step.min(l.steps.len() - 1) {
                let ended = i < rec.step;
                let said = rec.claims.get(&i.to_string()).map(String::as_str);
                if ended && said != Some("witnessed") && said != Some("refused:unpaid") {
                    let choice = rec
                        .outcomes
                        .get(&i.to_string())
                        .and_then(|o| o.get("id"))
                        .and_then(Value::as_str)
                        .map(str::to_string);
                    if let Some(ci) = layer.queue_claim(id, i, "end", choice, world) {
                        if said.is_none() || said == Some("opened") {
                            layer.pending[ci].lost = true;
                        }
                    }
                } else if !ended && !rec.done && said.is_none() {
                    layer.queue_claim(id, i, "open", None, world);
                }
            }
        }
    }

    fn sent_undelivered(&mut self, name: &str, world: &mut dyn World) -> bool {
        let undelivered = |q: &Quest| !q.complete && !q.tombstoned && q.log.is_empty();
        let gone: Vec<u64> = self
            .quests
            .iter()
            .filter(|q| q.name == name && undelivered(q))
            .map(|q| q.uid)
            .collect();
        let mut found = !gone.is_empty();
        for uid in gone {
            self.remove_quest(uid, world);
        }
        let before = self.to_invoke.len();
        self.to_invoke
            .retain(|q| !(q.name == name && undelivered(q)));
        found |= self.to_invoke.len() != before;
        found
    }
}
