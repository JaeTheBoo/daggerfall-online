//! The chain (`src/net/chainLaw.js`): a station plans the refining a craft needs. A recipe whose inputs the Stores and the
//! bag lack is offered where the works that make them can be planned from what is held, and the craft runs them first,
//! each the account service's own work. The page plans and words it; the service does each work.

use serde_json::{json, Value};

use dfo_trades::professions::law::{profession_name, SMELT_MAX, STORES_MAX};
use dfo_trades::professions::materials::material_of;
use dfo_trades::professions::works::{smelt_recipe, work_open, work_per, work_spec_rank, works, Work};

use crate::net::v::{is_safe, MAX_SAFE};

/// `CHAIN_DEPTH`: the deepest a chain plans.
pub const CHAIN_DEPTH: usize = 4;

/// A character's track as the book views it (`{ rank, specs }`), by profession.
pub type Track<'a> = &'a dyn Fn(&str) -> Option<Value>;

fn tier_of(key: &str) -> f64 {
    material_of(key, &|_| None).map_or(0.0, |m| m.tier)
}

/// `chainWorkOk`: a work never trades down a tier and spends no Ember.
pub fn chain_work_ok(r: &Work) -> bool {
    r.spec.is_none() && r.embers.is_none_or(|e| e == 0.0) && r.inputs.iter().all(|i| tier_of(&i.key) <= tier_of(&r.out))
}

/// `CHAIN_WORKS`: the works a chain may plan.
pub fn chain_works_all() -> impl Iterator<Item = &'static Work> {
    works().all().filter(|r| chain_work_ok(r))
}

/// `producersOf`: the works that make `key`, the cheapest first.
pub fn producers_of(key: &str) -> Vec<&'static Work> {
    chain_works_all().filter(|r| r.out == key).collect()
}

/// `chainYield`: what a unit of work makes for a character (the choice that raises its yield, at its rank).
pub fn chain_yield(r: &Work, track: Track) -> f64 {
    let rank = work_spec_rank(r);
    let spec = |prof: &str| -> Option<String> {
        let t = track(prof)?;
        let specs = t.get("specs")?;
        let key = crate::js::number_to_string(rank);
        specs.get(key.as_str())?.as_str().map(str::to_string)
    };
    work_per(r, &spec)
}

/// A work in a plan and its count.
#[derive(Debug, Clone, PartialEq)]
pub struct ChainWork {
    pub id: String,
    pub count: f64,
}

/// A material and a count.
#[derive(Debug, Clone, PartialEq)]
pub struct Need {
    pub key: String,
    pub n: f64,
}

/// What `chainPlan` answers.
#[derive(Debug, Clone, PartialEq)]
pub struct ChainPlan {
    pub ok: bool,
    pub works: Vec<ChainWork>,
    pub spent: Vec<Need>,
    pub short: Vec<Need>,
    pub full: Vec<Need>,
}

impl ChainPlan {
    /// The plan as the JS writes it.
    pub fn to_json(&self) -> Value {
        let needs = |l: &[Need]| l.iter().map(|x| json!({ "key": x.key, "n": x.n })).collect::<Vec<_>>();
        json!({ "ok": self.ok, "works": self.works.iter().map(|w| json!({ "id": w.id, "count": w.count })).collect::<Vec<_>>(),
            "spent": needs(&self.spent), "short": needs(&self.short), "full": needs(&self.full) })
    }
}

/// A JS `Map<string, number>`: keys in the order first set.
#[derive(Debug, Clone, Default)]
struct OMap(Vec<(String, f64)>);

impl OMap {
    fn get(&self, k: &str) -> Option<f64> {
        self.0.iter().find(|(x, _)| x == k).map(|(_, n)| *n)
    }
    fn set(&mut self, k: &str, n: f64) {
        match self.0.iter_mut().find(|(x, _)| x == k) {
            Some(e) => e.1 = n,
            None => self.0.push((k.to_string(), n)),
        }
    }
    fn list(&self) -> Vec<Need> {
        self.0.iter().map(|(key, n)| Need { key: key.clone(), n: *n }).collect()
    }
}

fn units(v: f64) -> f64 {
    if is_safe(Some(&json!(v))) && v > 0.0 {
        v
    } else {
        0.0
    }
}

#[derive(Clone)]
struct Plan<'a> {
    held: &'a dyn Fn(&str) -> f64,
    room: &'a dyn Fn(&str) -> f64,
    held_left: OMap,
    pool: OMap,
    made: OMap,
    spent: OMap,
    short: OMap,
    full: OMap,
    works: Vec<ChainWork>,
}

impl Plan<'_> {
    fn held_of(&self, key: &str) -> f64 {
        self.held_left.get(key).unwrap_or_else(|| units((self.held)(key)))
    }
    fn use_(&mut self, key: &str, n: f64) -> f64 {
        let from_pool = crate::js::min(self.pool.get(key).unwrap_or(0.0), n);
        if from_pool != 0.0 && !from_pool.is_nan() {
            let p = self.pool.get(key).unwrap_or(0.0);
            self.pool.set(key, p - from_pool);
        }
        let have = self.held_of(key);
        let t = crate::js::min(have, n - from_pool);
        self.held_left.set(key, have - t);
        if t > 0.0 {
            let s = self.spent.get(key).unwrap_or(0.0);
            self.spent.set(key, s + t);
        }
        n - from_pool - t
    }
    fn room_for(&self, key: &str) -> f64 {
        let r = (self.room)(key);
        let r = if r.is_finite() { r.floor() } else { MAX_SAFE };
        crate::js::max(0.0, r - self.made.get(key).unwrap_or(0.0))
    }
    fn produce(&mut self, key: &str, made: f64, want: f64) {
        let m = self.made.get(key).unwrap_or(0.0);
        self.made.set(key, m + made);
        if made > want {
            let p = self.pool.get(key).unwrap_or(0.0);
            self.pool.set(key, p + made - want);
        }
    }
}

/// `chainPlan`: what the works must make, and in what order, for `inputs` to be held. `held(key)` the Stores and
/// what is carried, `track` the book's track view, `room(key)` the Stores' room for a product (Infinity: no bound).
pub fn chain_plan(inputs: &[Value], held: &dyn Fn(&str) -> f64, track: Track, room: &dyn Fn(&str) -> f64) -> ChainPlan {
    let rank_of =
        |r: &Work| -> f64 { r.xp.and_then(track).and_then(|t| t.get("rank").and_then(Value::as_f64)).unwrap_or(0.0) };
    fn cover(
        p: &mut Plan,
        key: &str,
        n: f64,
        depth: usize,
        lenient: bool,
        rank_of: &dyn Fn(&Work) -> f64,
        track: Track,
    ) -> bool {
        let mut left = p.use_(key, n);
        if left == 0.0 {
            return true;
        }
        let works: Vec<&Work> = if depth < CHAIN_DEPTH {
            producers_of(key).into_iter().filter(|r| work_open(Some(r), rank_of(r))).collect()
        } else {
            vec![]
        };
        for r in &works {
            let per = chain_yield(r, track);
            let mut lo = 0.0;
            // Math.min: a NaN bound ends the search at once, where f64::min would drop it
            let mut hi = crate::js::min((left / per).ceil(), (p.room_for(key) / per).floor());
            let mut best: Option<(Plan, f64)> = None;
            while lo < hi {
                let mid = ((lo + hi) / 2.0).ceil();
                let mut t = p.clone();
                if r.inputs.iter().all(|inp| cover(&mut t, &inp.key, inp.n * mid, depth + 1, false, rank_of, track)) {
                    best = Some((t, mid));
                    lo = mid;
                } else {
                    hi = mid - 1.0;
                }
            }
            if let Some((mut t, mid)) = best.filter(|(_, m)| *m > 0.0) {
                t.works.push(ChainWork { id: r.id.clone(), count: mid });
                *p = t;
                let made = mid * per;
                p.produce(key, made, made.min(left));
                left = (left - made).max(0.0);
                if left == 0.0 {
                    return true;
                }
            }
        }
        if !lenient {
            return false;
        }
        match works.first() {
            Some(r) => {
                let per = chain_yield(r, track);
                let count = (left / per).ceil();
                if count * per > p.room_for(key) {
                    let f = p.full.get(key).unwrap_or(0.0);
                    p.full.set(key, f + count * per);
                }
                for inp in &r.inputs {
                    cover(p, &inp.key, inp.n * count, depth + 1, true, rank_of, track);
                }
                p.works.push(ChainWork { id: r.id.clone(), count });
                p.produce(key, count * per, left);
            }
            None => {
                let s = p.short.get(key).unwrap_or(0.0);
                p.short.set(key, s + left);
            }
        }
        true
    }
    let mut p = Plan {
        held,
        room,
        held_left: OMap::default(),
        pool: OMap::default(),
        made: OMap::default(),
        spent: OMap::default(),
        short: OMap::default(),
        full: OMap::default(),
        works: vec![],
    };
    let asked: Vec<(String, f64)> = inputs
        .iter()
        .filter_map(|inp| {
            let key = inp.get("key")?.as_str()?;
            let n = units(crate::js::to_number(inp.get("n")));
            (n > 0.0).then(|| (key.to_string(), n))
        })
        .collect();
    let rest: Vec<(String, f64)> = asked.iter().map(|(k, n)| (k.clone(), p.use_(k, *n))).collect();
    for (k, n) in &rest {
        if *n > 0.0 {
            cover(&mut p, k, *n, 0, true, &rank_of, track);
        }
    }
    ChainPlan {
        ok: p.short.0.is_empty() && p.full.0.is_empty(),
        // a plan's counts are bounded by the Stores' room, so never past chainWorks' limit
        works: chain_works(&p.works).unwrap_or_default(),
        spent: p.spent.list(),
        short: p.short.list(),
        full: p.full.list(),
    }
}

/// `chainWorks`: a work asked twice in a row asked once, each request at most SMELT_MAX units. None where the JS
/// throws: a count past 2^32 - 1 requests (Infinity among them) is `Array.from`'s RangeError.
pub fn chain_works(works: &[ChainWork]) -> Option<Vec<ChainWork>> {
    let mut joined: Vec<ChainWork> = Vec::new();
    for w in works {
        match joined.last_mut() {
            Some(last) if last.id == w.id => last.count += w.count,
            _ => joined.push(w.clone()),
        }
    }
    let mut out = Vec::new();
    for w in joined {
        // ToLength: NaN and below zero are none
        let parts = (w.count / SMELT_MAX).ceil().max(0.0);
        if parts > 4_294_967_295.0 {
            return None;
        }
        out.extend(
            (0..parts as usize)
                .map(|i| ChainWork { id: w.id.clone(), count: SMELT_MAX.min(w.count - i as f64 * SMELT_MAX) }),
        );
    }
    Some(out)
}

/// `storesRoom`: STORES_MAX less every origin a book's view holds (`own`, `bought`, `gold`, `loose`).
pub fn stores_room(s: Option<&Value>) -> f64 {
    let part = |k: &str| match s.and_then(|s| s.get(k)) {
        None | Some(Value::Null) => 0.0,
        Some(v) => f64::from(crate::js::to_int32(crate::js::to_number(Some(v)))),
    };
    (STORES_MAX - part("own") - part("bought") - part("gold") - part("loose")).max(0.0)
}

/// `chainNeeded`: some input not held as it stands.
pub fn chain_needed(inputs: &[Value], held: &dyn Fn(&str) -> f64) -> bool {
    inputs.iter().any(|inp| {
        let key = inp.get("key").and_then(Value::as_str).unwrap_or("undefined");
        let h = held(key);
        let h = if h.is_nan() || h == 0.0 { 0.0 } else { h };
        crate::js::lt(Some(&json!(h)), inp.get("n"))
    })
}

/// `refinedText`: what a chain refined, said after the craft it ran for; empty where nothing was.
pub fn refined_text(refined: Option<&Value>, name: &dyn Fn(&str) -> String, track: Track) -> String {
    let Some(list) = refined.and_then(Value::as_array).filter(|l| !l.is_empty()) else { return String::new() };
    let mut made = OMap::default();
    let mut xp = OMap::default();
    for w in list {
        let Some(r) = w.get("id").and_then(Value::as_str).and_then(smelt_recipe) else { continue };
        let count = crate::js::to_number(w.get("count"));
        let n = match w.get("made") {
            Some(m) if is_safe(Some(m)) && m.as_f64().is_some_and(|x| x >= 0.0) => m.as_f64().unwrap_or(0.0),
            _ => count * chain_yield(r, track),
        };
        made.set(&r.out, made.get(&r.out).unwrap_or(0.0) + n);
        let wx = crate::js::to_number(w.get("xp"));
        if let Some(prof) = r.xp.filter(|_| wx > 0.0) {
            xp.set(prof, xp.get(prof).unwrap_or(0.0) + wx);
        }
    }
    if made.0.is_empty() {
        return String::new();
    }
    let ns = crate::js::number_to_string;
    let xps: Vec<String> = xp.0.iter().map(|(p, n)| format!("+{} {} experience", ns(*n), profession_name(p))).collect();
    let goods: Vec<String> = made.0.iter().map(|(k, n)| format!("{} x{}", name(k), ns(*n))).collect();
    let tail = if xps.is_empty() { String::new() } else { format!(" ({})", xps.join(", ")) };
    format!("Refined first: {}{tail}.", goods.join(", "))
}

/// `chainStopText`: where a chain stopped, said after the refusal; empty where none stopped.
pub fn chain_stop_text(stopped: Option<&str>, material: Option<&str>, name: &dyn Fn(&str) -> String) -> String {
    let Some(r) = stopped.and_then(smelt_recipe) else { return String::new() };
    let short = match material.filter(|m| !m.is_empty()) {
        Some(m) => format!(", short of {}", name(m)),
        None => String::new(),
    };
    format!("The chain stopped at the {}{short}.", name(&r.out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_count_past_the_array_limit_is_refused() {
        let w = |count: f64| ChainWork { id: "smelt".into(), count };
        assert!(chain_works(&[w(f64::INFINITY)]).is_none());
        assert!(chain_works(&[w(1e300)]).is_none());
        assert_eq!(chain_works(&[w(f64::NAN)]).map(|v| v.len()), Some(0));
        assert_eq!(chain_works(&[w(SMELT_MAX + 1.0)]).map(|v| v.len()), Some(2));
    }

    #[test]
    fn a_nan_held_count_spends_nothing() {
        // a NaN held count: Math.min keeps the NaN, so nothing is spent; the JS answers
        // {"ok":false,"works":[{"id":"ingot:iron","count":3}],"spent":[],"short":[{"key":"metal:iron","n":6}],"full":[]}
        let plan = chain_plan(&[json!({ "key": "ingot:iron", "n": 3 })], &|_| f64::NAN, &|_| None, &|_| f64::INFINITY);
        assert_eq!(
            plan.to_json(),
            json!({ "ok": false, "works": [{ "id": "ingot:iron", "count": 3.0 }], "spent": [],
                "short": [{ "key": "metal:iron", "n": 6.0 }], "full": [] })
        );
    }
}
