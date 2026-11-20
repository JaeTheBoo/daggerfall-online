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
