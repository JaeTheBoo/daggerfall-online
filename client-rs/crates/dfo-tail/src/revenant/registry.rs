//! `revenant.js`'s module state as a struct the caller owns: the list of records, the last day the daily loop ran,
//! the wounds a flight just left and the last kill. The JS's storage mirror (`ensureMirror`, `persist`), its live
//! bodies and its listeners stay with the caller; each method is the list change the JS makes, in its order.
//! Every draw is the caller's `rolls`.

use serde_json::{json, Value};

use super::feud::TOOK_MAX;
use super::js::{self, get, i32_of, id_stream, str_of, to_number, truthy};
use super::mark::{is_event_foe, is_unquiet};
use super::record::*;
use super::unquiet::{ambition_of, AMBITION_VENGEANCE_DUE as VENGEANCE_DUE};

/// `HISTORY_MAX`: the deeds a record keeps.
pub const HISTORY_MAX: usize = 12;

/// The JS's `_state` and the module's own memory.
#[derive(Clone, Debug, Default)]
pub struct Registry {
    /// `_state.list`: every record, tombs (`{ id, rev, gone }`) among them.
    pub list: Vec<Value>,
    /// `_state.lastDay`.
    pub last_day: Option<f64>,
    /// `_newWounds`: the wound a flight just left on a record, by its id.
    pub new_wounds: Vec<(String, String)>,
    /// `_lastSlew`: the record that last killed the player (its id, and the wall clock then).
    pub last_slew: Option<(String, f64)>,
}

fn flag(r: &Value, k: &str) -> bool {
    truthy(r.get(k))
}

impl Registry {
    /// `livingRevenants()`: neither fallen, buried nor sworn.
    pub fn living(&self) -> Vec<&Value> {
        self.list.iter().filter(|r| !flag(r, "defeated") && !flag(r, "gone") && !flag(r, "sworn")).collect()
    }
    /// `huntingRevenants()`: the living that are not the Dread.
    pub fn hunting(&self) -> Vec<&Value> {
        self.living().into_iter().filter(|r| !flag(r, "dread")).collect()
    }
    /// `swornRevenants()`.
    pub fn sworn(&self) -> Vec<&Value> {
        self.list.iter().filter(|r| flag(r, "sworn") && !flag(r, "defeated") && !flag(r, "gone")).collect()
    }
    /// `allRevenants()`: every record but the tombs.
    pub fn all(&self) -> Vec<&Value> {
        self.list.iter().filter(|r| !flag(r, "gone")).collect()
    }
    /// `revenantById(id)`'s place in the list.
    pub fn index_of(&self, id: &str) -> Option<usize> {
        self.list.iter().position(|r| str_of(r.get("id")) == Some(id) && !flag(r, "gone"))
    }
    /// `revenantById(id)`.
    pub fn by_id(&self, id: &str) -> Option<&Value> {
        self.index_of(id).map(|i| &self.list[i])
    }

    /// `touch(r)`: one more revision.
    pub fn touch(&mut self, i: usize) {
        let rev = i32_of(self.list[i].get("rev")).wrapping_add(1);
        self.list[i]["rev"] = json!(rev);
    }

    /// `bury(r)`: a tomb in its place.
    pub fn bury(&mut self, i: usize) {
        let r = &self.list[i];
        let tomb = json!({ "id": r.get("id").cloned().unwrap_or(Value::Null), "rev": i32_of(r.get("rev")).wrapping_add(1), "gone": true });
        self.list[i] = tomb;
    }

    /// `prune()`: the fallen past `REVENANT_FALLEN_MAX` (latest kept) buried, and the oldest tombs past
    /// `REVENANT_TOMBS_MAX` dropped.
    pub fn prune(&mut self) {
        let mut fallen: Vec<usize> =
            (0..self.list.len()).filter(|&i| flag(&self.list[i], "defeated") && !flag(&self.list[i], "gone")).collect();
        let at = |r: &Value| match r.get("defeatedAt") {
            None | Some(Value::Null) => 0.0,
            v => to_number(v),
        };
        fallen.sort_by(|&a, &b| js_cmp(at(&self.list[b]) - at(&self.list[a])));
        for i in fallen.into_iter().skip(REVENANT_FALLEN_MAX) {
            self.bury(i);
        }
        let tombs: Vec<usize> = (0..self.list.len()).filter(|&i| flag(&self.list[i], "gone")).collect();
        if tombs.len() > REVENANT_TOMBS_MAX {
            let drop: Vec<usize> = tombs[..tombs.len() - REVENANT_TOMBS_MAX].to_vec();
            let mut i = 0;
            self.list.retain(|_| {
                i += 1;
                !drop.contains(&(i - 1))
            });
        }
    }

    /// `trimLiving(keep)`: past `REVENANT_MAX` hunters, the lowest-ranked, oldest one that is not out and holds
    /// nothing of the player's is buried. `keep` is the list index spared.
    pub fn trim_living(&mut self, keep: Option<usize>) {
        let hunting: Vec<usize> = (0..self.list.len())
            .filter(|&i| {
                let r = &self.list[i];
                !flag(r, "defeated") && !flag(r, "gone") && !flag(r, "sworn") && !flag(r, "dread")
            })
            .collect();
        if hunting.len() <= REVENANT_MAX {
            return;
        }
        let mut drop: Vec<usize> = hunting
            .into_iter()
            .filter(|&i| {
                let r = &self.list[i];
                Some(i) != keep
                    && !flag(r, "out")
                    && get(Some(r), "took").and_then(Value::as_array).is_none_or(Vec::is_empty)
            })
            .collect();
        let key = |r: &Value, k: &str| to_number(r.get(k));
        drop.sort_by(|&x, &y| {
            let (a, b) = (&self.list[x], &self.list[y]);
            let d = key(a, "rank") - key(b, "rank");
            js_cmp(if d != 0.0 && !d.is_nan() { d } else { key(a, "born") - key(b, "born") })
        });
        if let Some(&i) = drop.first() {
            self.bury(i);
        }
    }

    /// `deed(r, d, at, extra)`: a deed on its history, the oldest past `HISTORY_MAX` dropped.
    pub fn deed(&mut self, i: usize, d: &str, at: f64, extra: Option<Value>) {
        let mut row = json!({ "deed": d, "at": js::num(at) });
        if let (Some(o), Some(Value::Object(x))) = (row.as_object_mut(), extra) {
            o.extend(x);
        }
        let r = &mut self.list[i];
        if !r.get("history").is_some_and(Value::is_array) {
            r["history"] = json!([]);
        }
        let h = r["history"].as_array_mut().expect("history");
        h.push(row);
        if h.len() > HISTORY_MAX {
            let n = h.len() - HISTORY_MAX;
            h.drain(..n);
        }
    }

    /// `revenantSlain(player, entity, { now, deedName })`: the record of `id` falls. `stale` is `revenantStale`;
    /// `took_carried` is whether the body carried what it took (the player has it back with the body).
    pub fn slain(&mut self, id: &str, stale: bool, now: f64, deed_name: &str, took_carried: bool) -> Option<usize> {
        if id.is_empty() || stale {
            return None;
        }
        let i = self.index_of(id)?;
        let r = &mut self.list[i];
        if flag(r, "defeated") || flag(r, "sworn") {
            return None;
        }
        r["defeated"] = json!(true);
        r["defeatedAt"] = js::num(now);
        r["out"] = json!(false);
        r["notice"] = Value::Null;
        if took_carried {
            r["took"] = json!([]);
        }
        self.deed(i, deed_name, now, None);
        self.touch(i);
        self.prune();
        self.index_of(id).or(Some(i))
    }

    /// `revenantYielded(player, entity, { now })`.
    pub fn yielded(&mut self, id: &str, stale: bool, now: f64) -> Option<usize> {
        let i = self.live_index(id, stale)?;
        self.deed(i, "yielded", now, None);
        self.touch(i);
        Some(i)
    }

    /// `revenantExecuted(player, entity, { now })`.
    pub fn executed(&mut self, id: &str, stale: bool, now: f64, took_carried: bool) -> Option<usize> {
        let i = self.slain(id, stale, now, "executed", took_carried)?;
        self.list[i]["fate"] = json!("executed");
        self.touch(i);
        Some(i)
    }

    /// `revenantSpared(player, entity, { now, state, health, maxHealth })`: sworn to the player.
    pub fn spared(
        &mut self,
        id: &str,
        stale: bool,
        now: f64,
        state: &str,
        health: Option<f64>,
        max_health: Option<f64>,
    ) -> Option<usize> {
        let i = self.live_index(id, stale)?;
        let r = &mut self.list[i];
        for (k, v) in [
            ("sworn", json!(true)),
            ("fate", json!("sworn")),
            ("swornAt", js::num(now)),
            ("out", json!(false)),
            ("notice", Value::Null),
            ("dread", json!(false)),
        ] {
            r[k] = v;
        }
        let c = json!({ "state": state, "health": health.map_or(Value::Null, js::num), "maxHealth": max_health.map_or(Value::Null, js::num) });
        let rank = i32_of(r.get("rank"));
        r["companion"] = sanitize_companion(Some(&c), str_of(r.get("personality")), rank);
        self.deed(i, "spared", now, None);
        self.touch(i);
        Some(i)
    }

    /// `revenantCompanionUpdate(player, id, change)`: `change` edits the companion and answers whether it is
    /// released (`'release'`).
    pub fn companion_update(
        &mut self,
        id: &str,
        now: f64,
        change: &mut dyn FnMut(&mut Value) -> bool,
    ) -> Option<usize> {
        let i = self.index_of(id)?;
        if !flag(&self.list[i], "sworn") || flag(&self.list[i], "defeated") {
            return None;
        }
        let r = &mut self.list[i];
        if r.get("companion").is_none_or(Value::is_null) {
            let rank = i32_of(r.get("rank"));
            r["companion"] = sanitize_companion(None, str_of(r.get("personality")), rank);
        }
        if change(&mut r["companion"]) {
            for (k, v) in [
                ("sworn", json!(false)),
                ("fate", json!("released")),
                ("defeated", json!(true)),
                ("defeatedAt", js::num(now)),
                ("companion", Value::Null),
            ] {
                r[k] = v;
            }
            self.deed(i, "released", now, None);
        }
        self.touch(i);
        self.prune();
        self.index_of(id)
    }

    fn live_index(&self, id: &str, stale: bool) -> Option<usize> {
        if id.is_empty() || stale {
            return None;
        }
        let i = self.index_of(id)?;
        (!flag(&self.list[i], "defeated") && !flag(&self.list[i], "sworn")).then_some(i)
    }

    /// `revenantTakes(player, { online })`'s list part: the last killer takes `item` (already picked by
    /// `pick_taken` and taken from the player). `None` where it may not; `Some(None)` where it holds all it can.
    pub fn takes(
        &mut self,
        online: bool,
        casual: bool,
        item: &mut dyn FnMut(&Value) -> Option<Value>,
    ) -> Option<(usize, Option<Value>)> {
        let s = self.last_slew.take();
        let (id, _) = s.filter(|_| online && !casual)?;
        let i = self.live_index(&id, false)?;
        let took = self.list[i].get("took").and_then(Value::as_array).map_or(0, Vec::len);
        if took >= TOOK_MAX {
            return Some((i, None));
        }
        let it = item(&self.list[i])?;
        let r = &mut self.list[i];
        let mut list = r.get("took").and_then(Value::as_array).cloned().unwrap_or_default();
        list.push(it.clone());
        r["took"] = Value::Array(list);
        self.touch(i);
        Some((i, Some(it)))
    }

    /// `revenantHandBack(player, r)`: what record `i` took, given back (the list emptied).
    pub fn hand_back(&mut self, i: usize) -> Vec<Value> {
        let back = self.list[i].get("took").and_then(Value::as_array).cloned().unwrap_or_default();
        if back.is_empty() {
            return back;
        }
        self.list[i]["took"] = json!([]);
        self.touch(i);
        back
    }
}

/// A sort comparator's number read as the order V8's sort takes it (NaN as equal).
fn js_cmp(d: f64) -> std::cmp::Ordering {
    d.partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal)
}

/// `dueFrom(now, rolls, r)`: when it comes back, sooner for one bent on vengeance. One draw.
pub fn due_from(now: f64, rolls: &mut dyn FnMut() -> f64, r: Option<&Value>) -> f64 {
    let [lo, hi] = if r.is_some() && ambition_of(str_of(get(r, "personality"))) == "vengeance" {
        VENGEANCE_DUE
    } else {
        [REVENANT_RETURN_MIN_MINUTES, REVENANT_RETURN_MAX_MINUTES]
    };
    now + lo + (rolls() * (hi - lo + 1.0)).floor()
}

/// `revenantCandidate(entity, rec)`: whether a foe may become (or stays) a revenant. `on` is `revenantOn()`, `held`
/// is `revenantHeld()` and `hunting` the count of hunting revenants.
pub fn candidate(entity: Option<&Value>, rec: Option<&Value>, on: bool, held: bool, hunting: usize) -> bool {
    let Some(e) = entity.filter(|e| truthy(Some(e))) else { return false };
    let f = |k: &str| truthy(e.get(k));
    if !on || held || e.get("retinueOf").is_some_and(|v| !v.is_null()) || f("wildFoe") || f("wildGiant") || f("bout") {
        return false;
    }
    if is_event_foe(Some(e)) {
        return false;
    }
    let champion = e.get("champion").and_then(Value::as_str).is_some_and(|c| !c.is_empty());
    if !f("revenant") && !f("eliteFoe") && !champion {
        return false;
    }
    if !f("revenant") && (!is_unquiet(Some(e)) || hunting >= REVENANT_MAX) {
        return false;
    }
    if i32_of(e.get("level")) < REVENANT_MIN_LEVEL {
        return false;
    }
    let ally = |k: &str| e.get(k).and_then(Value::as_str) == Some("PlayerAlly");
    if e.get("mobileType").and_then(Value::as_f64) == Some(super::kinds::KNIGHT_CITY_WATCH as f64)
        || ally("team")
        || ally("mobileTeam")
    {
        return false;
    }
    !["questBehaviour", "allied", "questMarker", "puppet", "riteRole"].iter().any(|k| truthy(get(rec, k)))
}

/// `youngRevenant(entity)`: a revenant whose will does not yet matter.
pub fn young(entity: Option<&Value>) -> bool {
    let rev = get(entity, "revenant");
    truthy(rev) && !super::feud::will_matters(i32_of(get(rev, "rank")))
}

/// `rollRevenantFlee(entity, rolls)`: `candidate` is `revenantCandidate(entity)`. One draw where it may flee.
pub fn roll_flee(entity: Option<&Value>, candidate: bool, rolls: &mut dyn FnMut() -> f64) -> bool {
    if !candidate || truthy(get(get(entity, "revenant"), "dread")) {
        return false;
    }
    let chance = if !truthy(get(entity, "revenant")) {
        REVENANT_FLEE_CHANCE
    } else if young(entity) {
        REVENANT_FLEE_CHANCE_YOUNG
    } else {
        REVENANT_FLEE_CHANCE_REVENANT
    };
    rolls() < chance
}

/// `revenantFleeHealth(entity)`: hurt enough to run.
pub fn flee_health(entity: Option<&Value>) -> bool {
    let Some(e) = entity.filter(|e| truthy(Some(e))) else { return false };
    let h = to_number(e.get("health"));
    let max = to_number(e.get("maxHealth"));
    let max = if max == 0.0 || max.is_nan() { 1.0 } else { max };
    let share =
        if !truthy(e.get("revenant")) || young(entity) { REVENANT_FLEE_HEALTH_YOUNG } else { REVENANT_FLEE_HEALTH };
    h > 0.0 && h < max * share
}

/// `revenantLoot(level, rank, rolls, goldMult)`: what a beaten revenant drops. `tiered_gear` is `eliteFoes.js`
/// tieredGear; `roller_level` and `legendary_gate` are `lootLevelGate.js`'s, read as the JS reads them;
/// `gold_stack` makes the gold.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn revenant_loot(
    level: f64,
    rank: f64,
    rolls: &mut dyn FnMut() -> f64,
    gold_mult: f64,
    tiered_gear: &mut dyn FnMut(i32, &str, &mut dyn FnMut() -> f64) -> Option<Value>,
    roller_level: Option<f64>,
    legendary_gate: &dyn Fn(f64) -> f64,
    gold_stack: &dyn Fn(f64) -> Value,
) -> Vec<Value> {
    let lv = js::to_int32(level).max(1);
    let rk = js::to_int32(rank).clamp(1, REVENANT_MAX_RANK);
    let mut out = Vec::new();
    if rolls() < LOOT_MAGIC_CHANCE {
        out.extend(tiered_gear(lv, "magic", rolls));
    }
    if rk >= LOOT_RARE_FROM_RANK || rolls() < LOOT_RARE_CHANCE + LOOT_RARE_PER_RANK * f64::from(rk) {
        out.extend(tiered_gear(lv, "rare", rolls));
    }
    let at = roller_level.unwrap_or(f64::from(lv));
    if rolls() < (LOOT_LEGENDARY_CHANCE + LOOT_LEGENDARY_PER_RANK * f64::from(rk)) * legendary_gate(at) {
        out.extend(tiered_gear(lv, "legendary", rolls));
    }
    let [lo, hi] = LOOT_GOLD_PER_LEVEL;
    let mult = if gold_mult > 0.0 { gold_mult } else { 1.0 };
    out.push(gold_stack(js::round(f64::from(lv) * f64::from(rk) * (lo + rolls() * (hi - lo)) * mult)));
    out
}

/// `grantRevenantLoot(entity, level, rolls, { goldMult })`'s multiplier: the hoard a record carries.
pub fn hoard_mult(rev: Option<&Value>) -> f64 {
    js::fin(get(rev, "hoard")).filter(|h| *h > 0.0).unwrap_or(1.0)
}

/// `pickTaken(id, kills, weapon, items)`: what a killer takes - the weapon in hand or one of the five most
/// valuable things it may take, by the hash of its id and kills. Returns an index: `None` the weapon, `Some(i)`
/// `items[i]`. `may_take` is `revenantMayTake`; `value_of` is `itemValueOf`.
pub fn pick_taken(
    id: &str,
    kills: Option<&Value>,
    weapon: Option<&Value>,
    items: Option<&Value>,
    may_take: &dyn Fn(&Value) -> bool,
    value_of: &dyn Fn(&Value) -> f64,
) -> Option<Option<usize>> {
    let list = items.and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[]);
    let mut pack: Vec<usize> = (0..list.len()).filter(|&i| Some(&list[i]) != weapon && may_take(&list[i])).collect();
    pack.sort_by(|&a, &b| js_cmp(value_of(&list[b]) - value_of(&list[a])));
    pack.truncate(5);
    let mut pool: Vec<Option<usize>> = weapon.filter(|w| may_take(w)).map(|_| None).into_iter().collect();
    pool.extend(pack.into_iter().map(Some));
    if pool.is_empty() {
        return None;
    }
    let x = id_stream(id, &format!("took:{}", i32_of(kills)))();
    Some(pool[((x * pool.len() as f64).floor() as usize).min(pool.len() - 1)])
}

/// What a daily loop and a sworn one's leaving read from the page: the player's name, its pack's rules and where
/// the player's goods go back.
pub struct PackRules<'a> {
    /// `itemValueOf`.
    pub value: &'a dyn Fn(&Value) -> f64,
    /// `isGoldPieces(it) || !revenantMayTake(it)`: what a deserter leaves.
    pub left: &'a dyn Fn(&Value) -> bool,
    /// `takenName`.
    pub name: &'a dyn Fn(&Value) -> String,
}

/// What a deserter kept (named) and how many things it left, as `revenantDesertEvent` tells it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DesertWords {
    pub kept: Vec<String>,
    pub back: usize,
}

impl Registry {
    /// `splitPack(player, r)`: record `i`'s pack split; it keeps the kept (on `took`); the rest goes back to the
    /// player (returned).
    pub fn split_pack(&mut self, i: usize, p: &PackRules) -> (Vec<Value>, Vec<Value>) {
        let r = &self.list[i];
        let c = r.get("companion");
        let mut all: Vec<Value> = get(c, "items").and_then(Value::as_array).cloned().unwrap_or_default();
        all.extend(super::gear::gear_items(get(c, "gear")));
        let took = r.get("took").and_then(Value::as_array).map_or(0, Vec::len);
        let room = TOOK_MAX as i32 - took as i32;
        let (kept, back) = super::feud::deserter_split(Some(&Value::Array(all)), p.value, p.left, room);
        let mut list = r.get("took").and_then(Value::as_array).cloned().unwrap_or_default();
        list.extend(kept.iter().cloned());
        self.list[i]["took"] = Value::Array(list);
        (kept, back)
    }

    fn left_oath(&mut self, i: usize, now: f64, out: bool) {
        let r = &mut self.list[i];
        r["sworn"] = json!(false);
        r["fate"] = Value::Null;
        r["companion"] = Value::Null;
        if out {
            r["out"] = json!(false);
        }
        if r.get("wounds").and_then(Value::as_array).is_some_and(|w| !w.is_empty()) {
            r["woundDay"] = js::num((now / super::errands::MINUTES_PER_DAY).floor());
        }
    }

    fn named(&mut self, i: usize, epithet: &str) {
        let r = &mut self.list[i];
        r["epithet"] = json!(epithet);
        let given = js::js_string(r.get("given"));
        r["name"] = json!(join_name(&given, epithet));
    }

    /// `revenantDeserts(player, r, { now, rolls })`: a sworn one breaks its oath, keeps the best of its pack and
    /// hunts again. Returns the goods given back and the words its card tells. One draw.
    pub fn deserts(
        &mut self,
        i: usize,
        now: f64,
        rolls: &mut dyn FnMut() -> f64,
        p: &PackRules,
    ) -> Option<(Vec<Value>, DesertWords)> {
        let r = &self.list[i];
        if !flag(r, "sworn") || flag(r, "defeated") {
            return None;
        }
        let (kept, back) = self.split_pack(i, p);
        self.left_oath(i, now, true);
        self.named(i, "the Oathbreaker");
        let due = due_from(now, rolls, Some(&self.list[i]));
        let r = &mut self.list[i];
        r["dueAt"] = js::num(due);
        r["notice"] = json!("deserted");
        self.deed(i, "deserted", now, None);
        let id = self.list[i].clone();
        self.trim_living(Some(i));
        let i = self.position_of(&id).unwrap_or(i);
        let words = DesertWords { kept: kept.iter().map(p.name).collect(), back: back.len() };
        self.touch(i);
        Some((back, words))
    }

    /// `revenantBetrays(player, r, { now, rolls })`: a sworn one turns on the player, a rank higher. `held` is
    /// `revenantHeld()`. One draw.
    pub fn betrays(
        &mut self,
        i: usize,
        held: bool,
        now: f64,
        rolls: &mut dyn FnMut() -> f64,
        p: &PackRules,
    ) -> Option<Vec<Value>> {
        let r = &self.list[i];
        if held || !flag(r, "sworn") || flag(r, "defeated") {
            return None;
        }
        let (_, back) = self.split_pack(i, p);
        self.left_oath(i, now, false);
        let r = &mut self.list[i];
        let rank = (to_number(r.get("rank")) + 1.0).min(f64::from(REVENANT_MAX_RANK));
        r["rank"] = js::num(rank);
        r["blood"] = json!(0);
        r["tears"] = json!(0);
        if rank >= f64::from(super::feud::SIG_RANK) && !truthy(r.get("sig")) {
            let id = js::js_string(r.get("id"));
            r["sig"] = json!(super::feud::draw_signature(&id, to_number(r.get("mobileType")) as i64));
        }
        self.named(i, "the Betrayer");
        let due = due_from(now, rolls, Some(&self.list[i]));
        self.list[i]["dueAt"] = js::num(due);
        self.list[i]["notice"] = Value::Null;
        self.deed(i, "betrayed", now, None);
        let id = self.list[i].clone();
        self.trim_living(Some(i));
        let i = self.position_of(&id).unwrap_or(i);
        self.touch(i);
        Some(back)
    }

    fn position_of(&self, r: &Value) -> Option<usize> {
        self.list.iter().position(|x| x == r)
    }

    /// `revenantFester(player, { now, rolls })`: the daily loop - wounds heal, idle hunters grow bolder (a rank at
    /// `WRATH_MAX`), the mastery-bent train, the sworn grow fonder or colder, and the faithless desert. Returns the
    /// ids that rose and what each deserter left (its goods back and its words). `on`/`held` are
    /// `revenantOn()`/`revenantHeld()`.
    #[allow(clippy::too_many_arguments, clippy::type_complexity)]
    pub fn fester(
        &mut self,
        player_name: &str,
        now: f64,
        rolls: &mut dyn FnMut() -> f64,
        on: bool,
        held: bool,
        p: &PackRules,
    ) -> (Vec<String>, Vec<(String, Vec<Value>, DesertWords)>) {
        use super::feud::{
            draw_signature, festers_on, moved_loyalty, with_lesson, DESERT_AT, DESERT_CHANCE, FESTER_CATCHUP,
            LOYALTY_DAY_AWAY, LOYALTY_DAY_WITH, SIG_RANK, WRATH_MAX,
        };
        use super::unquiet::{heals_on, mastery_festers_on, train_lesson, HUNT_MINUTES};
        const DAY: f64 = super::errands::MINUTES_PER_DAY;
        let mut up = Vec::new();
        let mut left = Vec::new();
        if !on {
            return (up, left);
        }
        let day = (now / DAY).floor();
        if !(day.is_finite() && day >= 0.0) {
            return (up, left);
        }
        for i in 0..self.list.len() {
            if flag(&self.list[i], "gone") {
                continue;
            }
            if to_number(self.list[i].get("trail")) > now + HUNT_MINUTES {
                self.list[i]["trail"] = js::num(now + HUNT_MINUTES);
                self.touch(i);
            }
            if to_number(self.list[i].get("woundDay")) > day {
                self.list[i]["woundDay"] = js::num(day);
                self.touch(i);
            }
        }
        let Some(last) = self.last_day else {
            self.last_day = Some(day);
            return (up, left);
        };
        if day <= last {
            return (up, left);
        }
        let mut trained: Vec<String> = Vec::new();
        let mut d = (last + 1.0).max(day - FESTER_CATCHUP + 1.0);
        while d <= day {
            let living: Vec<usize> = if held {
                vec![]
            } else {
                self.indices(|r| !flag(r, "defeated") && !flag(r, "gone") && !flag(r, "sworn"))
            };
            for i in living {
                let r = &self.list[i];
                if flag(r, "out") || flag(r, "dread") {
                    continue;
                }
                if r.get("wounds").and_then(Value::as_array).is_some_and(|w| !w.is_empty())
                    && heals_on(r.get("woundDay"), d)
                {
                    let w: Vec<Value> = r["wounds"].as_array().expect("wounds")[1..].to_vec();
                    self.list[i]["wounds"] = Value::Array(w);
                    self.touch(i);
                }
                let r = &self.list[i];
                let due_at = match r.get("dueAt") {
                    None | Some(Value::Null) => 0.0,
                    v => to_number(v),
                };
                let due_day = (due_at / DAY).floor();
                let mastery = ambition_of(str_of(r.get("personality"))) == "mastery";
                if !(if mastery { mastery_festers_on(due_day, d) } else { festers_on(due_day, d) }) {
                    continue;
                }
                let id = js::js_string(r.get("id"));
                let lesson = if trained.contains(&id) { None } else { train_lesson(Some(r)) };
                if let Some(a) = lesson {
                    let learned = super::feud::strings(r.get("learned"));
                    let rank = i32_of(r.get("rank"));
                    let r = &mut self.list[i];
                    r["learned"] = js::str_list(&with_lesson(&learned, a, rank));
                    if !truthy(r.get("notice")) {
                        r["notice"] = json!("trained");
                    }
                    trained.push(id.clone());
                    self.touch(i);
                }
                let r = &mut self.list[i];
                let wrath = i32_of(r.get("wrath"));
                if to_number(r.get("rank")) >= f64::from(REVENANT_MAX_RANK) {
                    r["wrath"] = json!(WRATH_MAX.min(wrath.wrapping_add(1)));
                    self.touch(i);
                    continue;
                }
                r["wrath"] = json!(wrath.wrapping_add(1));
                if wrath.wrapping_add(1) >= WRATH_MAX {
                    let rank = to_number(r.get("rank")) + 1.0;
                    r["rank"] = js::num(rank);
                    r["wrath"] = json!(0);
                    r["blood"] = json!(0);
                    r["tears"] = json!(0);
                    let cur = r.get("epithet").and_then(Value::as_str).map(str::to_string);
                    let ep = revenant_epithet("festered", rank as i32, Some(player_name), rolls, cur.as_deref(), "");
                    self.named(i, &ep);
                    let r = &mut self.list[i];
                    if rank >= f64::from(SIG_RANK) && !truthy(r.get("sig")) {
                        r["sig"] = json!(draw_signature(&id, to_number(r.get("mobileType")) as i64));
                    }
                    self.deed(i, "festered", d * DAY, None);
                    self.list[i]["notice"] = json!("festered");
                    up.push(id);
                }
                self.touch(i);
            }
            for i in self.indices(|r| flag(r, "sworn") && !flag(r, "defeated") && !flag(r, "gone")) {
                let st = str_of(get(self.list[i].get("companion"), "state")).map(str::to_string);
                let with = st.as_deref() == Some("with");
                if !with && st.as_deref() != Some("away") {
                    continue;
                }
                let delta = if with {
                    LOYALTY_DAY_WITH
                } else {
                    let (whole, carry) = super::stars::loyalty_move(
                        Some(&self.list[i]),
                        LOYALTY_DAY_AWAY,
                        self.list[i].get("companion"),
                    );
                    if let Some(c) = carry {
                        self.list[i]["companion"]["lossCarry"] = js::num(c);
                    }
                    whole
                };
                let c = &mut self.list[i]["companion"];
                c["loyalty"] = js::num(moved_loyalty(js::fin(c.get("loyalty")), delta));
                self.touch(i);
            }
            for i in self.indices(|r| flag(r, "sworn") && !flag(r, "defeated") && !flag(r, "gone")) {
                let c = self.list[i].get("companion");
                if str_of(get(c, "state")) == Some("errand") {
                    continue;
                }
                // `undefined < 20` is false (no loyalty, no desertion); `null < 20` is true
                let low = get(c, "loyalty").is_some_and(|v| to_number(Some(v)) < DESERT_AT);
                if low && rolls() < DESERT_CHANCE {
                    let id = js::js_string(self.list[i].get("id"));
                    if let Some((back, words)) = self.deserts(i, d * DAY, rolls, p) {
                        left.push((id, back, words));
                    }
                }
            }
            d += 1.0;
        }
        self.last_day = Some(day);
        (up, left)
    }

    fn indices(&self, keep: impl Fn(&Value) -> bool) -> Vec<usize> {
        (0..self.list.len()).filter(|&i| keep(&self.list[i])).collect()
    }

    /// `revenantLastStand(player, entity, { now })`.
    pub fn last_stand(&mut self, id: &str, now: f64) -> Option<usize> {
        let i = self.live_index(id, false)?;
        self.deed(i, "laststand", now, None);
        self.touch(i);
        Some(i)
    }

    /// `revenantFlinch(f)`'s list part: its weakness hinted (`weakKnown` 1) the first time. The JS's body checks
    /// (hurt past `FLINCH_HEALTH`, not flinched before) are the caller's.
    pub fn flinch(&mut self, id: &str) -> Option<usize> {
        let i = self.live_index(id, false)?;
        if i32_of(self.list[i].get("weakKnown")) > 0 {
            return None;
        }
        self.list[i]["weakKnown"] = json!(1);
        self.touch(i);
        Some(i)
    }

    /// `revenantOmen(now)`: the first idle hunter due back (the night-stalker only at night) shows its omen once.
    pub fn omen(&mut self, now: f64, night: bool, on: bool, held: bool) -> Option<usize> {
        if !on || held {
            return None;
        }
        let i =
            self.indices(|r| !flag(r, "defeated") && !flag(r, "gone") && !flag(r, "sworn")).into_iter().find(|&i| {
                let r = &self.list[i];
                let due = to_number(r.get("dueAt"));
                !flag(r, "out")
                    && !flag(r, "dread")
                    && due <= now
                    && !js::strict_eq(r.get("omen"), r.get("dueAt"))
                    && (night || !super::feud::strings(r.get("learned")).iter().any(|a| a == "nightStalker"))
            })?;
        self.list[i]["omen"] = self.list[i].get("dueAt").cloned().unwrap_or(Value::Null);
        self.touch(i);
        Some(i)
    }

    /// `takeRevenantNotice`'s pick: the first record with a notice not yet told, its notice cleared. Returns its
    /// index and the notice (`slew`, `festered`, `deserted`, `trained` ...).
    pub fn take_notice(&mut self) -> Option<(usize, Value)> {
        let i = self.list.iter().position(|r| truthy(r.get("notice")) && !flag(r, "defeated"))?;
        let n = std::mem::replace(&mut self.list[i]["notice"], Value::Null);
        self.touch(i);
        Some((i, n))
    }
}

/// What `revenantDeed` reads beside the record: the page's switches, the deed's details and the body's.
pub struct DeedIn<'a> {
    /// `revenantOn()`, `revenantHeld()`, `revenantStale(entity)`.
    pub on: bool,
    pub held: bool,
    pub stale: bool,
    /// The deed: `slew`, `fled`, `felled`, `routed` ...
    pub deed: &'a str,
    pub mobile_type: Option<&'a Value>,
    pub gender: &'a str,
    /// The foe's record (`rec`): its quest flags, and its body's seed and race where it has one.
    pub rec: Option<&'a Value>,
    /// `foeSeed(rec)` and `bodyRaceOf(rec)` where there is a `rec`.
    pub body: Option<(Value, Value)>,
    pub archive: Option<&'a Value>,
    pub now: f64,
    /// `Date.now()`: when a killer went out, and the last kill.
    pub wall: f64,
    pub player_name: &'a str,
    pub ally: Option<&'a Value>,
    pub unbroken: bool,
    pub slip: bool,
    /// `takeFeud(entity)`: the fight's ledger (none for `felled`).
    pub ledger: Option<&'a Value>,
    /// The foe's own minted id (`entity._voiceId`), a new record's id: `voiceIdOf` reads it once a stamp with no
    /// record is cleared.
    pub voice_id: &'a str,
    /// `playerDoor().lairHere()`.
    pub here: Option<&'a super::feud::LairHere<'a>>,
}

impl Registry {
    /// `revenantDeed(player, entity, deedName, opts)`: a foe's deed against the player - it is born a revenant, or
    /// its record grows (ranks, epithet, scars, lessons, wounds, its lair) - and the entity wears its new stamp
    /// (`revenant`, keeping its phase two and blows). Returns the record's index. The JS's mirror, its entity mods and
    /// its bodies are the caller's.
    pub fn deed_of(&mut self, entity: &mut Value, d: &DeedIn, rolls: &mut dyn FnMut() -> f64) -> Option<usize> {
        use super::feud::{
            draw_signature, feud_scars, lair_after, lesson_of, new_feud_fields, same_lair, strings, with_lesson,
            with_scars, SIG_RANK,
        };
        use super::unquiet::{deed_ranks, may_ascend, nearest_lair, with_wound, wound_of, BLOOD_DEEDS, HUNT_MINUTES};
        let int = |v: Option<&Value>| js::fin(v).filter(|x| x.trunc() == *x);
        const DAY: f64 = super::errands::MINUTES_PER_DAY;
        if d.stale {
            return None;
        }
        let ledger = if d.deed == "felled" { None } else { d.ledger };
        if !candidate(Some(entity), d.rec, d.on, d.held, self.hunting().len()) {
            return None;
        }
        let mt = int(d.mobile_type)?;
        let stamp_id = str_of(get(get(Some(entity), "revenant"), "id")).filter(|s| !s.is_empty()).map(str::to_string);
        let mut at = stamp_id.as_deref().and_then(|id| self.index_of(id));
        if let Some(i) = at {
            if flag(&self.list[i], "defeated") || flag(&self.list[i], "sworn") {
                return None;
            }
        }
        if at.is_none() && stamp_id.is_some() {
            entity["revenant"] = Value::Null;
        }
        if at.is_none() && (!is_unquiet(Some(entity)) || self.hunting().len() >= REVENANT_MAX) {
            return None;
        }
        let ally = ally_name(d.ally);
        let born = at.is_none();
        let mut rank_up = false;
        let i = match at.take() {
            Some(i) => {
                let r = &mut self.list[i];
                if BLOOD_DEEDS.contains(&d.deed) {
                    r["blood"] = json!(i32_of(r.get("blood")).wrapping_add(1));
                }
                if d.deed == "fled" && d.unbroken {
                    r["tears"] = json!(i32_of(r.get("tears")).wrapping_add(1));
                }
                rank_up = deed_ranks(d.deed, i32_of(r.get("blood")), d.unbroken, i32_of(r.get("tears")));
                i
            }
            None => {
                let id = d.voice_id;
                let female = d.gender == "female";
                let given = revenant_given_name(id, mt as i64, d.gender == "female");
                let epithet =
                    revenant_epithet(d.deed, 1, Some(d.player_name), rolls, None, ally.as_deref().unwrap_or(""));
                let champion = entity.get("champion").and_then(Value::as_str).filter(|c| !c.is_empty());
                let (person, race) = d
                    .body
                    .clone()
                    .unwrap_or_else(|| (js::num(revenant_person(Some(&json!({ "id": id })))), Value::Null));
                let mut f: Vec<(&str, Value)> = vec![
                    ("id", json!(id)),
                    ("rev", json!(0)),
                    ("mobileType", js::num(mt)),
                    ("gender", json!(if female { "female" } else { "male" })),
                    ("given", json!(given)),
                    ("epithet", json!(epithet)),
                    ("name", json!("")),
                    ("rank", json!(1)),
                    ("kills", json!(0)),
                    ("escapes", json!(0)),
                    ("returns", json!(0)),
                    ("trait", champion.map_or(Value::Null, |c| json!(c))),
                    ("elite", json!(truthy(entity.get("eliteFoe")))),
                    ("born", js::num(d.now)),
                    ("dueAt", json!(0)),
                    ("out", json!(false)),
                    ("outAt", json!(0)),
                    ("defeated", json!(false)),
                    ("defeatedAt", Value::Null),
                    ("notice", Value::Null),
                    ("history", json!([])),
                    ("archive", int(d.archive).map_or(Value::Null, js::num)),
                    ("personality", json!(super::personality::personality_for(Some(id), mt as i32))),
                    ("fate", Value::Null),
                    ("sworn", json!(false)),
                    ("swornAt", Value::Null),
                    ("companion", Value::Null),
                    ("person", person),
                    ("race", race),
                ];
                f.extend(new_feud_fields(id, mt as i64, 1, entity.get("career").filter(|c| !c.is_null())));
                for (k, v) in [
                    ("wounds", json!([])),
                    ("blood", json!(0)),
                    ("tears", json!(0)),
                    ("dread", json!(false)),
                    ("trail", json!(0)),
                    ("omen", json!(0)),
                    ("woundDay", json!(-1)),
                ] {
                    f.retain(|(x, _)| *x != k);
                    f.push((k, v));
                }
                self.list.push(js::obj(f));
                self.list.len() - 1
            }
        };
        let dread = flag(&self.list[i], "dread");
        let den = if d.deed == "fled" && !dread {
            d.here.and_then(|h| nearest_lair(h.px.as_ref(), h.py.as_ref(), h.dungeons.as_ref()))
        } else {
            None
        };
        let lair = den.clone().or_else(|| lair_after(Some(&self.list[i]), d.here));
        if !same_lair(lair.as_ref(), self.list[i].get("lair")) {
            self.list[i]["lair"] = lair.unwrap_or(Value::Null);
            self.list[i]["lairKnown"] = json!(false);
        }
        let mut ascended = false;
        if !born && rank_up {
            let r = &mut self.list[i];
            r["blood"] = json!(0);
            r["tears"] = json!(0);
            let rank = to_number(r.get("rank"));
            if rank < f64::from(REVENANT_MAX_RANK) {
                let rank = rank + 1.0;
                r["rank"] = js::num(rank);
                let cur = r.get("epithet").and_then(Value::as_str).map(str::to_string);
                r["epithet"] = json!(revenant_epithet(
                    d.deed,
                    rank as i32,
                    Some(d.player_name),
                    rolls,
                    cur.as_deref(),
                    ally.as_deref().unwrap_or("")
                ));
                if rank >= f64::from(SIG_RANK) && !truthy(r.get("sig")) {
                    let id = js::js_string(r.get("id"));
                    r["sig"] = json!(draw_signature(&id, to_number(r.get("mobileType")) as i64));
                }
            } else {
                let dreads = self.living().iter().filter(|x| flag(x, "dread")).count() as i32;
                if d.deed == "fled" && !d.slip && may_ascend(Some(&self.list[i]), REVENANT_MAX_RANK, dreads) {
                    let r = &mut self.list[i];
                    r["dread"] = json!(true);
                    r["lairKnown"] = json!(true);
                    r["wrath"] = json!(0);
                    r["epithet"] = json!("the Dread");
                    ascended = true;
                }
            }
        }
        let r = &mut self.list[i];
        let (given, epithet) = (js::js_string(r.get("given")), js::js_string(r.get("epithet")));
        r["name"] = json!(join_name(&given, &epithet));
        let id = js::js_string(r.get("id"));
        if d.deed == "slew" {
            r["kills"] = js::num(to_number(r.get("kills")) + 1.0);
            r["notice"] = json!("slew");
            self.last_slew = Some((id.clone(), d.wall));
        } else if d.deed == "fled" {
            r["escapes"] = js::num(to_number(r.get("escapes")) + 1.0);
            r["notice"] = Value::Null;
        }
        let due = due_from(d.now, rolls, Some(&self.list[i]));
        self.list[i]["dueAt"] = js::num(due);
        let extra = if d.deed == "felled" && ally.is_some() {
            Some(json!({ "ally": ally }))
        } else if d.deed == "fled" && d.unbroken {
            Some(json!({ "unbroken": true }))
        } else {
            None
        };
        self.deed(i, d.deed, d.now, extra);
        if ascended {
            self.deed(i, "ascended", d.now, None);
        }
        if d.deed == "fled" {
            self.new_wounds.retain(|(k, _)| *k != id);
            if let Some(w) = wound_of(str_of(get(ledger, "last"))) {
                let r = &mut self.list[i];
                r["wounds"] = with_wound(r.get("wounds"), Some(w));
                r["woundDay"] = js::num((d.now / DAY).floor());
                self.new_wounds.push((id.clone(), w.to_string()));
            }
        }
        let r = &mut self.list[i];
        if den.is_some() && !flag(r, "dread") {
            r["trail"] = js::num(d.now + HUNT_MINUTES);
            r["lairKnown"] = json!(true);
        }
        let kinds = feud_scars(ledger, Some(d.deed));
        r["scars"] = with_scars(r.get("scars"), &kinds, d.now);
        r["fights"] = json!(i32_of(r.get("fights")).wrapping_add(1));
        let learned = strings(r.get("learned"));
        if let Some(a) = lesson_of(&kinds, &learned, r.get("mobileType"), entity.get("career").filter(|c| !c.is_null()))
        {
            r["learned"] = js::str_list(&with_lesson(&learned, a, i32_of(r.get("rank"))));
        }
        let old = entity.get("revenant").cloned();
        let mut stamp = revenant_stamp(r);
        for k in ["p2", "blows"] {
            if let Some(v) = get(old.as_ref(), k).filter(|v| truthy(Some(v))) {
                stamp[k] = v.clone();
            }
        }
        entity["revenant"] = stamp;
        let out = d.deed == "slew" || d.deed == "felled";
        r["out"] = json!(out);
        r["outAt"] = if out { js::num(d.wall) } else { json!(0) };
        self.touch(i);
        let keep = self.list[i].clone();
        self.prune();
        self.position_of(&keep)
    }
}

/// `MAX_ANSWERS_TELL_ME_ABOUT_OR_RUMORS` (`rumorMill.js`): a person's answers.
pub const MAX_ANSWERS: i32 = 1;

impl Registry {
    /// `revenantRumor(here, session, { rolls })`: a town's news of a living revenant whose lair is near `here`
    /// (`px`, `py`, `region`), in its region, or (the Dread) anywhere; one time in `RUMOR_CHANCE`. `answers` is the
    /// session's answers given, `spy` whether the person is a spymaster. Answers the record's index and the words;
    /// the caller counts the answer. The JS mends the lairs (`mendRevenantLairs`) before the list is read.
    #[allow(clippy::too_many_arguments)]
    pub fn rumor(
        &mut self,
        px: Option<&Value>,
        py: Option<&Value>,
        region: Option<&Value>,
        answers: Option<&Value>,
        spy: bool,
        on: bool,
        held: bool,
        rolls: &mut dyn FnMut() -> f64,
    ) -> Option<(usize, String)> {
        use super::feud::{RUMOR_CHANCE, RUMOR_NAMED, RUMOR_PX, RUMOR_WEAK};
        if held || !on {
            return None;
        }
        let (px, py) = (js::int(px)?, js::int(py)?);
        if !(i32_of(answers) < MAX_ANSWERS || spy) {
            return None;
        }
        let region = js::int(region).filter(|r| *r >= 0.0);
        let near: Vec<usize> = (0..self.list.len())
            .filter(|&i| {
                let r = &self.list[i];
                let lair = r.get("lair").filter(|l| truthy(Some(l)));
                !flag(r, "defeated")
                    && !flag(r, "gone")
                    && !flag(r, "sworn")
                    && lair.is_some_and(|l| {
                        flag(r, "dread")
                            || region.is_some_and(|g| js::strict_eq(l.get("region"), Some(&js::num(g))))
                            || dfo_motor::jsmath::hypot2(to_number(l.get("px")) - px, to_number(l.get("py")) - py)
                                <= RUMOR_PX
                    })
            })
            .collect();
        if near.is_empty() || rolls() >= RUMOR_CHANCE {
            return None;
        }
        let i = near[js::pick_index(rolls(), near.len())];
        let r = &mut self.list[i];
        let dx = to_number(r.pointer("/lair/px")) - px;
        let dy = to_number(r.pointer("/lair/py")) - py;
        let mut weak = None;
        if flag(r, "weak") && rolls() < RUMOR_WEAK {
            let named = rolls() < RUMOR_NAMED;
            r["weakKnown"] = json!(i32_of(r.get("weakKnown")).max(if named { 2 } else { 1 }));
            weak = Some(named);
        }
        let words = super::events::rumor_words(r, dx, dy, weak);
        r["lairKnown"] = json!(true);
        self.touch(i);
        Some((i, words))
    }

    /// `revenantRouted(player, f)`: the foe marked routed and the deed `routed` written (`d.deed` is `routed`).
    pub fn routed(&mut self, f: &mut Value, d: &DeedIn, rolls: &mut dyn FnMut() -> f64) -> Option<usize> {
        let e = f.get_mut("entity").filter(|e| truthy(Some(e)))?;
        let mut entity = e.clone();
        let out = self.deed_of(&mut entity, d, rolls);
        f["entity"] = entity;
        f["_routed"] = json!(true);
        out
    }
}

/// `revenantRoutable(f, { now })`: a special foe, alive, hostile and on the player, not held by its fate nor running,
/// that may be a revenant (`candidate`: `revenantCandidate(f.entity, f)`) and whose fight saw the player brought low
/// (`low`: `playerLowSince(harmFightSince(f.entity, now))`).
pub fn routable(f: &Value, candidate: bool, low: bool) -> bool {
    let held = ["dead", "_routed", "yielded", "executing", "sparing", "leaving", "fleeing"].iter().any(|k| flag(f, k));
    if !truthy(f.get("entity"))
        || held
        || to_number(f.pointer("/entity/health")).partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater)
    {
        return false;
    }
    let ai = f.get("ai");
    if !truthy(get(ai, "isHostile"))
        || !truthy(get(ai, "detected"))
        || get(ai, "targetIsLocalPlayer") == Some(&Value::Bool(false))
    {
        return false;
    }
    candidate && low
}
