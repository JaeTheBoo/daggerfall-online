//! Holds the Firmament's port to the JS: each case in conformance/fixtures/powers/firmament.json is
//! `[name, args, answer]`, written by conformance/powers/firmament.mjs from the real modules.

mod common;

use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::rc::Rc;

use common::{cases, check, f, num};
use serde_json::{json, Map, Value};

use dfo_powers::firmament::book::{self, BookAsk, BookStore, Done, Effect, FirmamentBook, Outcome, Step, Wallet};
use dfo_powers::firmament::law::{self as l, Blow, Capped};
use dfo_powers::firmament::live::{sky_at_scale, FirmamentLive};
use dfo_powers::firmament::powers::{self as p, Foe, Sleep, Striker, TakenOwed, Target, Vitals, Who};
use dfo_powers::firmament::tree::{self as t, sky};
use dfo_powers::firmament::{Stats, Tree};

const MIN_CASES: usize = 11_000;

fn s(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}
fn b(v: &Value) -> bool {
    match v {
        Value::Bool(x) => *x,
        Value::Null => false,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0),
        _ => true,
    }
}
/// -0 as `JSON.parse(JSON.stringify(x))` leaves it.
fn pz(x: f64) -> f64 {
    if x == 0.0 {
        0.0
    } else {
        x
    }
}
fn opt_num(x: Option<f64>) -> Value {
    x.map_or(Value::Null, num)
}
fn strs(v: &[String]) -> Value {
    Value::from(v.to_vec())
}

fn sorted_keys() -> Vec<String> {
    let mut k: Vec<String> = sky().nodes.iter().map(|n| n.key.clone()).collect();
    k.sort();
    k
}

/// The shared trees, decoded: a sky key is written as its index in the sorted sky.
fn table() -> Vec<Value> {
    let sorted = sorted_keys();
    let all = cases("firmament.json");
    let tbl = all.iter().find(|c| c[0] == "trees").expect("trees")[2].as_array().unwrap().clone();
    tbl.into_iter()
        .map(|t| {
            let keys: Vec<Value> = t["keys"]
                .as_array()
                .unwrap()
                .iter()
                .map(|k| match k.as_u64() {
                    Some(i) => Value::from(sorted[i as usize].clone()),
                    None => k.clone(),
                })
                .collect();
            json!({ "start": t["start"], "keys": keys })
        })
        .collect()
}

fn tree_of(v: &Value) -> Tree {
    Tree {
        start: v.get("start").and_then(Value::as_str).map(str::to_string),
        keys: v
            .get("keys")
            .and_then(Value::as_array)
            .map_or(Vec::new(), |a| a.iter().filter_map(Value::as_str).map(str::to_string).collect()),
    }
}
fn tree_json(t: &Tree) -> Value {
    json!({ "start": t.start, "keys": t.keys })
}
fn stats_json(st: &Stats) -> Value {
    Value::Object(st.iter().map(|(k, v)| (k.to_string(), num(v))).collect())
}
fn stats_of(v: &Value) -> Stats {
    let mut st = Stats::new();
    if let Some(o) = v.as_object() {
        for (k, x) in o {
            st.set(k, if x.is_number() || x.is_string() { f(x) } else { f64::NAN });
        }
    }
    st
}
fn node_json(n: &t::FirmNode) -> Value {
    let mut o = Map::new();
    o.insert("key".into(), n.key.clone().into());
    o.insert("kind".into(), n.kind.as_str().into());
    o.insert("ring".into(), n.ring.as_str().into());
    o.insert("sector".into(), n.sector.into());
    o.insert("cluster".into(), n.cluster.clone().map_or(Value::Null, Value::from));
    o.insert("name".into(), n.name.into());
    o.insert("stats".into(), stats_json(&n.stats));
    if let Some(text) = n.text {
        o.insert("text".into(), text.into());
    }
    o.insert("x".into(), num(n.x));
    o.insert("y".into(), num(n.y));
    Value::Object(o)
}
fn blow_of(v: &Value) -> Blow<'_> {
    Blow {
        skill: v["skill"].as_str(),
        group: v["group"].as_str(),
        unaware: b(&v["unaware"]),
        wounded: b(&v["wounded"]),
    }
}
fn outcome_json(o: &Outcome) -> Value {
    let mut m = Map::new();
    m.insert("ok".into(), o.ok.into());
    if let Some(e) = &o.error {
        m.insert("error".into(), e.clone().into());
    }
    if o.queued {
        m.insert("queued".into(), true.into());
    }
    if let Some(sv) = o.silver {
        m.insert("silver".into(), num(sv));
    }
    Value::Object(m)
}

/// A fight's page and entity, as `setupFight` lays them.
struct Fight {
    live: FirmamentLive,
    own: bool,
    served: bool,
    sky: Option<Capped>,
    scale: f64,
    dueling: bool,
}

impl Fight {
    fn new(fa: &Value, tbl: &[Value]) -> Self {
        let mut live = FirmamentLive::new();
        let has_tree = fa["tree"].is_number();
        if has_tree {
            live.set_tree(Some(&tree_of(&tbl[fa["tree"].as_u64().unwrap() as usize])));
            live.set_online(fa["online"] != json!(false));
        }
        let served = b(&fa["served"]);
        let peer = b(&fa["peer"]);
        let sky = served.then(|| match fa["servedSky"].as_i64() {
            Some(i) if i >= 0 => l::tree_stats(&tree_of(&tbl[i as usize])),
            _ => Capped::default(),
        });
        // a served sky came over the wire: its prices stay behind
        let sky = sky.map(|c| Capped::plain(c.stats));
        Fight { live, own: served || !peer, served, sky, scale: f(&fa["scale"]), dueling: b(&fa["dueling"]) }
    }
    fn who(&self) -> Who<'_> {
        Who { own: self.own, served: self.served, served_sky: self.sky.as_ref(), mentor_scale: self.scale }
    }
    fn fight(&self) -> Capped {
        p::fight(&self.live, &self.who(), Sleep { dueling: self.dueling, quiet: false })
    }
}

#[derive(Default)]
struct MemStore(Rc<RefCell<Map<String, Value>>>);
impl BookStore for MemStore {
    fn get(&self, key: &str) -> Option<String> {
        self.0.borrow().get(key).map(|v| v.as_str().unwrap_or("").to_string())
    }
    fn set(&mut self, key: &str, value: String) {
        self.0.borrow_mut().insert(key.to_string(), value.into());
    }
}

fn run_book(sc: &Value) -> Value {
    let mem = Rc::new(RefCell::new(sc["store"].as_object().cloned().unwrap_or_default()));
    let mut n = 0;
    let mut bk = FirmamentBook::new(Box::new(move || {
        n += 1;
        format!("rid{n}xxxxx")
    }));
    if !b(&sc["noStore"]) {
        bk = bk.with_store(Box::new(MemStore(mem.clone())));
    }
    bk.account = sc["account"].as_str().map(str::to_string);
    bk.character = sc["character"].as_str().map(str::to_string);
    bk.realm = b(&sc["realm"]);
    bk.door_respec = sc["doorRespec"] != json!(false);
    let mut log: Vec<Value> = Vec::new();
    let mut pending: VecDeque<(u64, Option<usize>)> = VecDeque::new();
    let mut later = 0usize;
    let mut counted = 0usize;
    let handle = |bk: &mut FirmamentBook,
                  step: Step<Value>,
                  op: Option<usize>,
                  log: &mut Vec<Value>,
                  pending: &mut VecDeque<(u64, Option<usize>)>,
                  later: &mut usize,
                  counted: &mut usize| {
        for e in bk.take_effects() {
            match e {
                Effect::Told => log.push(json!(["tell"])),
                Effect::Later(ms) => {
                    *later += 1;
                    log.push(json!(["later", num(ms)]));
                }
                Effect::StarsTaken(k) => *counted += k,
            }
        }
        match step {
            Step::Done(v) => {
                if let Some(i) = op {
                    log.push(json!(["done", i, v]));
                }
            }
            Step::Ask(job, ask) => {
                log.push(match ask {
                    BookAsk::State { character } => json!(["ask", "state", character]),
                    BookAsk::Set { character, tree, rid } => json!(["ask", "set", character, tree, rid]),
                    BookAsk::Respec { character, rid, region, .. } => {
                        json!(["ask", "respec", character, rid, opt_num(region)])
                    }
                });
                pending.push_back((job, op));
            }
        }
    };
    let read_v = |s: Step<bool>| match s {
        Step::Done(x) => Step::Done(Value::from(x)),
        Step::Ask(j, a) => Step::Ask(j, a),
    };
    let out_v = |s: Step<Outcome>| match s {
        Step::Done(o) => Step::Done(outcome_json(&o)),
        Step::Ask(j, a) => Step::Ask(j, a),
    };
    let wallet = |w: &Value| {
        (!w.is_null()).then(|| Wallet { gold: f(&w["gold"]), region: w.get("region").filter(|r| !r.is_null()).map(f) })
    };
    for (i, op) in sc["ops"].as_array().unwrap().iter().enumerate() {
        let st = match s(&op[0]) {
            "read" => Some((read_v(bk.read()), Some(i))),
            "commit" => {
                let t = &op[1];
                let tree = Tree {
                    start: t["start"].as_str().map(str::to_string),
                    keys: t["keys"].as_array().map_or(Vec::new(), |a| a.iter().map(|k| s(k).to_string()).collect()),
                };
                Some((out_v(bk.commit(&tree)), Some(i)))
            }
            "respec" => Some((out_v(bk.respec(wallet(&op[1]))), Some(i))),
            "canRespec" => {
                log.push(json!(["can", bk.can_respec(wallet(&op[1]))]));
                None
            }
            "answer" => pending.pop_front().map(|(job, o)| {
                let step = match bk.answer(job, &op[1]).expect("known job") {
                    Step::Done(Done::Read(x)) => Step::Done(Value::from(x)),
                    Step::Done(Done::Commit(o) | Done::Respec(o)) => Step::Done(outcome_json(&o)),
                    Step::Ask(j, a) => Step::Ask(j, a),
                };
                (step, o)
            }),
            "retry" => {
                if later > 0 {
                    later -= 1;
                    bk.retry_due().map(|s| (read_v(s), None))
                } else {
                    None
                }
            }
            "character" => {
                bk.character = op[1].as_str().map(str::to_string);
                None
            }
            "account" => {
                bk.account = op[1].as_str().map(str::to_string);
                None
            }
            other => panic!("op {other}"),
        };
        if let Some((step, o)) = st {
            handle(&mut bk, step, o, &mut log, &mut pending, &mut later, &mut counted);
        }
    }
    let stt = &bk.state;
    let left = bk.left(None);
    let mut state = Map::new();
    state.insert("open".into(), stt.open.map_or(Value::Null, Value::from));
    state.insert("error".into(), stt.error.clone().map_or(Value::Null, Value::from));
    state.insert("tree".into(), tree_json(&stt.tree));
    state.insert("renown".into(), num(pz(stt.renown)));
    state.insert("stars".into(), num(pz(stt.stars)));
    state.insert("craft".into(), num(pz(stt.craft)));
    state.insert("ranks".into(), stt.ranks.clone());
    state.insert(
        "refund".into(),
        json!({ "freeBelow": num(stt.refund.free_below), "perStar": num(stt.refund.per_star) }),
    );
    state.insert("status".into(), opt_num(stt.status));
    state.insert("sending".into(), stt.sending.as_ref().map_or(Value::Null, tree_json));
    state.insert("character".into(), stt.character.clone().map_or(Value::Null, Value::from));
    state.insert("left".into(), json!({ "stars": num(pz(left.stars)), "craft": num(pz(left.craft)) }));
    state.insert("current".into(), tree_json(bk.current()));
    let store = mem.borrow().clone();
    json!({ "log": log, "state": state, "store": store, "counted": counted })
}

#[test]
fn firmament_matches_js() {
    let tbl = table();
    let raw_tbl = cases("firmament.json").into_iter().find(|c| c[0] == "trees").unwrap()[2].clone();
    let tr = |v: &Value| -> Tree {
        match v.as_u64() {
            Some(i) => tree_of(&tbl[i as usize]),
            None => tree_of(v),
        }
    };
    let trv = |v: &Value| -> Value {
        match v.as_u64() {
            Some(i) => tbl[i as usize].clone(),
            None => v.clone(),
        }
    };
    check("firmament.json", MIN_CASES, |name, a| {
        let a0 = a.first().cloned().unwrap_or(Value::Null);
        let a1 = a.get(1).cloned().unwrap_or(Value::Null);
        let a2 = a.get(2).cloned().unwrap_or(Value::Null);
        match name {
            "trees" => raw_tbl.clone(),
            "node" => t::firm_node(s(&a0)).map_or(Value::Null, node_json),
            "edges" => Value::from(
                sky()
                    .edges
                    .iter()
                    .map(|e| {
                        let mut o = Map::new();
                        o.insert("a".into(), e.a.clone().into());
                        o.insert("b".into(), e.b.clone().into());
                        if let Some(arc) = e.arc {
                            o.insert("arc".into(), json!({ "cx": num(arc.cx), "cy": num(arc.cy), "r": num(arc.r) }));
                        }
                        Value::Object(o)
                    })
                    .collect::<Vec<_>>(),
            ),
            "adj" => strs(sky().adj(s(&a0))),
            "startKeys" => json!(t::START_KEYS),
            "nodeCount" => json!(sky().nodes.len()),
            "signById" => t::sign_by_id(s(&a0)).map_or(Value::Null, |sg| {
                if sg.id == "sp" {
                    json!({ "id": sg.id, "name": sg.name, "lore": sg.lore })
                } else {
                    json!({ "id": sg.id, "name": sg.name, "angle": num(sg.angle), "attrs": sg.attrs, "lore": sg.lore })
                }
            }),
            "smallStats" => {
                let st = stats_of(&a0);
                stats_json(&t::small_stats(st.iter()))
            }
            "starsFor" => num(l::stars_for((!a0.is_null()).then(|| f(&a0)))),
            "craftPointsFor" => num(l::craft_points_for(&a0.as_array().unwrap().iter().map(f).collect::<Vec<_>>())),
            "statDef" => l::stat_def(s(&a0))
                .map_or(Value::Null, |d| json!({ "kind": d.kind.as_str(), "max": num(d.max), "min": num(d.min) })),
            "statWords" => l::stat_words(s(&a0), f(&a1)).into(),
            "pctOf" => num(l::pct_of(f(&a0), f(&a1))),
            "blowPct" => num(l::blow_pct(&l::tree_stats(&tr(&a0)), blow_of(&a1))),
            "blowPctSky" => num(l::blow_pct(&Capped::plain(stats_of(&a0)), blow_of(&a1))),
            "castCostPct" | "castCostPctSky" => {
                let c = if name == "castCostPct" { l::tree_stats(&tr(&a0)) } else { Capped::plain(stats_of(&a0)) };
                let sch: Vec<&str> = a1.as_array().unwrap().iter().map(s).collect();
                num(l::cast_cost_pct(&c, &sch))
            }
            "isStart" => l::is_start(s(&a0)).into(),
            "cleanKeys" => strs(&l::clean_keys(&tr(&a0).keys)),
            "firmCostOf" => {
                let c = l::firm_cost_of(&tr(&a0).keys);
                json!({ "combat": num(c.combat), "life": num(c.life) })
            }
            "fits" => l::fits(&tr(&a0).keys, f(&a1), f(&a2)).into(),
            "pointsLeft" => {
                let lf = l::points_left(&tr(&a0).keys, f(&a1), f(&a2));
                json!({ "stars": num(lf.stars), "craft": num(lf.craft) })
            }
            "treeFault" => l::tree_fault(&trv(&a0), f(&a1), f(&a2)).map_or(Value::Null, Value::from),
            "treeFaultRaw" => l::tree_fault(&a0, f(&a1), f(&a2)).map_or(Value::Null, Value::from),
            "totals" => stats_json(&l::totals(&tr(&a0))),
            "treeParts" => {
                let (g, pr) = l::tree_parts(&tr(&a0));
                json!({ "gains": stats_json(&g), "prices": stats_json(&pr) })
            }
            "treeStats" => {
                let c = l::tree_stats(&tr(&a0));
                json!({ "stats": stats_json(&c.stats), "prices": stats_json(&c.prices) })
            }
            "cappedTotals" => stats_json(&l::capped(&l::totals(&tr(&a0)))),
            "capped" => stats_json(&l::capped(&stats_of(&a0))),
            "overCap" | "overCapTotals" => {
                let raw = if name == "overCap" { stats_of(&a0) } else { l::totals(&tr(&a0)) };
                Value::from(
                    l::over_cap(&raw)
                        .iter()
                        .map(|h| json!({ "key": h.key, "raw": num(h.raw), "held": num(h.held) }))
                        .collect::<Vec<_>>(),
                )
            }
            "packTree" => l::pack_tree(&tr(&a0)).into(),
            "buildCode" => l::build_code(&tr(&a0)).map_or(Value::Null, Value::from),
            "treeOfCode" => match l::tree_of_code(a0.as_str().unwrap_or("")) {
                Ok(t) => json!({ "tree": tree_json(&t) }),
                Err(e) => json!({ "error": e }),
            },
            "refundTakes" => strs(&l::refund_takes(&tr(&a0), s(&a1))),
            "pathTo" => strs(&l::path_to(&tr(&a0), s(&a1))),
            "treeDiff" => {
                let d = l::tree_diff(&tr(&a0), &tr(&a1));
                json!({ "added": d.added, "removed": d.removed, "startChanged": d.start_changed })
            }
            "refundSilver" => num(l::refund_silver(f(&a0), (!a1.is_null()).then(|| f(&a1)))),
            "isPrice" => l::is_price(s(&a0), f(&a1)).into(),
            "yieldXp" => {
                let c = l::tree_stats(&tr(&a0)).stats;
                let profs = l::GATHERING.iter().chain(l::CRAFTING.iter()).copied().chain(["nope"]);
                Value::from(
                    profs.map(|pr| json!([num(l::yield_pct(&c, pr)), num(l::xp_pct(&c, pr))])).collect::<Vec<_>>(),
                )
            }
            "scaleQty" => num(l::scale_qty(f(&a0), f(&a1), f(&a2))),
            "scaleXp" => num(l::scale_xp(f(&a0), f(&a1))),
            "unpackTree" => tree_json(&l::unpack_tree(a0.as_str().unwrap_or(""))),
            "skyTag" => l::sky_tag().into(),
            "ridRe" => l::is_firm_rid(s(&a0)).into(),
            "live" => {
                let mut lv = FirmamentLive::new();
                let mut told = 0;
                let mut out = Vec::new();
                for op in a0.as_array().unwrap() {
                    match s(&op[0]) {
                        "tree" => {
                            let t = (!op[1].is_null()).then(|| tr(&op[1]));
                            lv.set_tree(t.as_ref());
                            told += 1;
                        }
                        "online" => told += usize::from(lv.set_online(b(&op[1]))),
                        "scale" => told += usize::from(lv.set_mentor_scale(f(&op[1]))),
                        _ => {
                            let k = f(&op[1]);
                            let stat: Map<String, Value> = [
                                "hp",
                                "carry",
                                "speed",
                                "pct.speed",
                                "act.herbalism",
                                "act.fishing",
                                "sailSpeed",
                                "nope",
                            ]
                            .iter()
                            .map(|st| (st.to_string(), num(lv.firm_stat(st))))
                            .collect();
                            let status: Vec<&str> = [(false, false), (true, false), (false, true), (true, true)]
                                .iter()
                                .map(|&(r, d)| lv.status(r, d).as_str())
                                .collect();
                            out.push(json!({
                                "told": told,
                                "tree": tree_json(lv.tree()),
                                "inForce": lv.in_force(),
                                "scale": num(lv.mentor_scale()),
                                "stats": stats_json(&lv.stats().stats),
                                "statsAt": stats_json(&lv.stats_at(k).stats),
                                "stat": stat,
                                "act": [num(lv.act_mult("herbalism")), num(lv.act_mult("fishing")), num(lv.act_mult("mining"))],
                                "status": status,
                            }));
                        }
                    }
                }
                Value::from(out)
            }
            "skyAtScale" => {
                let c = Capped::plain(l::tree_stats(&tr(&a0)).stats);
                stats_json(&sky_at_scale(&c, f(&a1)).stats)
            }
            "fold" => {
                let mut fi = Fight::new(&a0, &tbl);
                let quiet_ask = b(&a.get(3).cloned().unwrap_or(Value::Null));
                let mut quiet = false;
                if quiet_ask {
                    let on = fi.live.in_force() || a0["tree"].is_number();
                    fi.live.set_online(on);
                    quiet = fi.live.in_force();
                }
                let st = a1.clone();
                let perm = a2.clone();
                let attr = |k: &str| match st.get(k) {
                    None => f64::NAN,
                    Some(v) => f(v),
                };
                let skill = |k: &str| f(&perm[k]);
                let m = p::firmament_fold(&fi.live, &fi.who(), Sleep { dueling: fi.dueling, quiet }, attr, skill)
                    .unwrap_or_default();
                let obj =
                    |l: &[(&str, f64)]| Value::Object(l.iter().map(|(k, v)| (k.to_string(), num(pz(*v)))).collect());
                json!({
                    "armorParts": vec![num(pz(m.armor)); 7],
                    "stats": obj(&m.stats),
                    "statMax": obj(&m.stat_max),
                    "skills": obj(&m.skills),
                    "resist": obj(&m.resist),
                    "weightMult": num(pz(m.weight_mult)),
                    "standing": vec![num(pz(m.standing)); 5],
                    "warmth": num(pz(m.warmth)),
                    "dry": num(pz(m.dry)),
                    "coldDegrees": num(pz(m.cold_degrees)),
                    "heatDegrees": num(pz(m.heat_degrees)),
                    "fatigueLess": num(pz(m.fatigue_less)),
                    "fallLess": num(pz(m.fall_less)),
                    "magicka": 0,
                })
            }
            "blow" => {
                let fi = Fight::new(&a0, &tbl);
                let mut carry: HashMap<u64, f64> = HashMap::new();
                let c = fi.fight();
                let out: Vec<Value> = a1
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|bl| {
                        let target = (!bl["target"].is_null()).then(|| Target {
                            is_player: b(&bl["target"]["isPlayer"]),
                            warded: b(&bl["target"]["warded"]),
                        });
                        let slot = carry.entry(bl["weapon"].as_u64().unwrap()).or_insert(0.0);
                        num(p::firmament_blow(
                            &c,
                            f(&bl["damage"]),
                            target,
                            Striker { health: f(&bl["health"]), max_health: f(&bl["maxHealth"]) },
                            Blow {
                                skill: bl["skill"].as_str(),
                                group: bl["group"].as_str(),
                                unaware: b(&bl["unaware"]),
                                wounded: false,
                            },
                            |x| x,
                            slot,
                            !b(&bl["estimate"]),
                        ))
                    })
                    .collect();
                Value::from(out)
            }
            "spell" => {
                let fi = Fight::new(&a0, &tbl);
                let c = fi.fight();
                let sch: Vec<&str> = a1.as_array().unwrap().iter().map(s).collect();
                let mut owed = TakenOwed::default();
                let taken: Vec<Value> = a
                    .get(3)
                    .unwrap()
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|x| num(p::firmament_damage(&c, f(&x["dmg"]), b(&x["blow"]), |v| v, &mut owed)))
                    .collect();
                let rolls: Vec<f64> = a.get(4).unwrap().as_array().unwrap().iter().map(f).collect();
                let mut at = 0usize;
                let evades: Vec<bool> = [true, false, true, true, true]
                    .iter()
                    .map(|&pend| {
                        p::firmament_evade(&c, pend, || {
                            let r = rolls[at % rolls.len()];
                            at += 1;
                            r
                        })
                    })
                    .collect();
                json!({
                    "power": num(p::spell_power(&c)),
                    "pierce": num(p::spell_pierce(&c)),
                    "speed": num(p::cast_speed(&c)),
                    "cost": num(p::firmament_cast_cost(&c, f(&a2), &sch)),
                    "absorb": num(p::absorb(&c)),
                    "taken": taken,
                    "evades": evades,
                    "drawn": at,
                })
            }
            "killRound" => {
                let fi = Fight::new(&a0, &tbl);
                let c = fi.fight();
                let foe = (!a1.is_null()).then(|| Foe {
                    is_player: b(&a1["isPlayer"]),
                    peer: b(&a1["peer"]),
                    city_watch: b(&a1["watch"]),
                    ally: b(&a1["ally"]),
                });
                let v = Vitals {
                    health: f(&a2["health"]),
                    max_health: f(&a2["maxHealth"]),
                    magicka: f(&a2["magicka"]),
                    max_magicka: f(&a2["maxMagicka"]),
                };
                let k = p::firmament_kill(foe, &c, v.max_health, v.max_magicka);
                let mut kill = Vec::new();
                if let Some(h) = k.health {
                    kill.push(json!(["hp", num(h)]));
                }
                if let Some(m) = k.magicka {
                    kill.push(json!(["mp", num(m)]));
                }
                let r = p::firmament_round(&c, v);
                let mut round = Vec::new();
                if let Some(h) = r.health.filter(|h| *h > 0.0) {
                    round.push(json!(["hp", num(h)]));
                }
                if let Some(m) = r.magicka {
                    round.push(json!(["mp", num(m)]));
                }
                json!({ "kill": kill, "round": round })
            }
            "layer" => {
                let fi = Fight::new(&a0, &tbl);
                let c = fi.fight();
                let ch: dfo_sheet::Character = serde_json::from_value(a1.clone()).expect("sheet");
                let x = p::firmament_layer(&ch, &c);
                let w = |v: f64| if v.is_nan() || v == 0.0 { 0.0 } else { pz(v.trunc()) };
                let (hp, mp, end) = (pz(w(x.hp).max(0.0)), pz(w(x.mp).max(0.0)), w(x.end));
                json!({ "hp": num(hp), "mp": num(mp), "end": num(end) })
            }
            "book" => run_book(&a0),
            "mintRid" => {
                let bytes: Vec<u8> = a0.as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as u8).collect();
                book::mint_firm_rid(&bytes.try_into().unwrap()).into()
            }
            other => panic!("no case {other}"),
        }
    });
}
