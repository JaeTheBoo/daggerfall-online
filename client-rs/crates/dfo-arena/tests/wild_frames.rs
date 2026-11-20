//! Replays `fixtures/arena-wild/frames.json`, `truce.json` and `alert.json`: the zone's per-frame state machines.
#[path = "wild_fx.rs"]
mod fx;

use dfo_arena::wild::alert::{notice_chance, notice_roll, AlertStep, Concealment, WildAlert};
use dfo_arena::wild::edge::ZoneEdge;
use dfo_arena::wild::grace::{GraceWord, WildGrace};
use dfo_arena::wild::rejoin::{WildRejoin, WILD_REJOIN_KNOWN_MS};
use dfo_arena::wild::safe::ZoneSafe;
use dfo_arena::wild::store_lock::WildStoreLock;
use dfo_arena::wild::zone::{PartyTruce, WildDeathState, WildHere};
use fx::{f, fo, jf, load};
use serde_json::{json, Value};

#[test]
fn truce() {
    let d = load("truce");
    let mut tr = PartyTruce::new(f(&d["ms"]));
    for s in d["steps"].as_array().unwrap() {
        let peers: Vec<String> = s["peers"].as_array().unwrap().iter().map(|p| p.as_str().unwrap().into()).collect();
        let now = f(&s["now"]);
        assert_eq!(json!(tr.frame(&peers, now)), s["gone"], "{s}");
        let holds: Vec<bool> = ["a", "b", "c", "d", "e"].iter().map(|id| tr.holds(id, now + 1.0)).collect();
        assert_eq!(json!(holds), s["holds"], "{s}");
    }
}

#[test]
fn grace() {
    let d = load("frames");
    let mut g = WildGrace::default();
    for s in d["grace"].as_array().unwrap() {
        let at = f(&s["at"]);
        let said = match s["op"].as_str().unwrap() {
            "heard" => {
                let a = &s["arg"];
                let w = GraceWord { id: a["id"].as_str().unwrap().into(), ms: f(&a["ms"]), n: fo(a.get("n")) };
                g.heard(&w, "me", at)
            }
            "frame" => g.frame(s["arg"].as_bool().unwrap(), at),
            _ => {
                g.clear();
                vec![]
            }
        };
        assert_eq!(json!(said), s["said"], "{s}");
        assert_eq!(jf(g.mine(at)), s["mine"], "{s}");
        let gr: Vec<bool> = ["me", "x", "y", "z", "q"].iter().map(|id| g.graced(id, at)).collect();
        assert_eq!(json!(gr), s["graced"], "{s}");
    }
}

#[test]
fn rejoin() {
    let d = load("frames");
    assert_eq!(jf(WILD_REJOIN_KNOWN_MS), d["rejoinKnownMs"]);
    let mut rj = WildRejoin::default();
    let mut death = WildDeathState::default();
    let here = WildHere::default();
    let mut presented = 0;
    for s in d["rejoin"].as_array().unwrap() {
        let at = f(&s["at"]);
        let res = match s["op"].as_str().unwrap() {
            "heard" => {
                let word = fx::dec(&s["word"]);
                let r = rj.heard(
                    Some(&word).filter(|w| !w.is_null()),
                    s["alive"].as_bool().unwrap(),
                    at,
                    &mut death,
                    &here,
                );
                if r.is_some() {
                    presented += 1;
                }
                r.map_or(Value::Null, |w| json!({ "servedS": jf(w.served_s), "p": w.p }))
            }
            "begin" => rj.begin(at).map_or(Value::Null, |w| json!({ "servedS": jf(w.served_s), "p": w.p })),
            _ => {
                let dungeon = if at > 5000.0 { Some("D1") } else { None };
                let b = WildRejoin::body_at([1.0, 2.0, 3.0], "room9", dungeon, Some((3.0, 4.0)));
                json!({ "p": [jf(b.p[0]), jf(b.p[1]), jf(b.p[2])], "room": b.room, "dungeon": b.dungeon,
                    "px": { "x": jf(b.px.unwrap().0), "y": jf(b.px.unwrap().1) } })
            }
        };
        assert_eq!(res, s["res"], "{s}");
        assert_eq!(json!(presented), s["presented"], "{s}");
        let got = death.death.as_ref().map_or(Value::Null, |x| fx::enc(&x.to_value()));
        assert_eq!(got, s["death"], "{s}");
    }
}

#[test]
fn edge_store_safe() {
    let d = load("frames");
    let mut e = ZoneEdge::default();
    for s in d["edge"].as_array().unwrap() {
        let p = s["pos"].as_array().unwrap();
        let n = |v: &Value| v.as_f64().unwrap_or(f64::NAN);
        let pos = [n(&p[0]), n(&p[1]), n(&p[2])];
        assert_eq!(json!(e.see(s["here"].as_bool().unwrap(), pos, f(&s["now"]))), s["see"], "{s}");
    }
    let mut lock = WildStoreLock::default();
    // the fixture's module state: death.json's hand fell at 1000 and locked the store a minute past it
    lock.note_blow(61_000.0);
    for s in d["store"].as_array().unwrap() {
        let at = f(&s["at"]);
        let out = if s["op"] == "blow" {
            lock.note_blow(at);
            None
        } else {
            lock.refusal(at)
        };
        assert_eq!(json!(out), s["out"], "{s}");
    }
    let mut z = ZoneSafe::default();
    for s in d["safe"].as_array().unwrap() {
        let (got, say) =
            z.frame(s["here"].as_bool().unwrap(), s["settled"].as_bool().unwrap(), s["keep"].as_bool().unwrap());
        assert_eq!(json!(got), s["got"], "{s}");
        assert_eq!(json!(say.into_iter().collect::<Vec<_>>()), s["said"], "{s}");
        assert_eq!(json!(z.safe()), s["safe"], "{s}");
    }
}

fn conc(v: &Value) -> Option<Concealment> {
    let o = v.as_object()?;
    let b = |k: &str| o.get(k) == Some(&json!(true));
    Some(Concealment { invisible: b("invisible"), blending: b("blending"), shade: b("shade") })
}

#[test]
fn notice() {
    let d = load("alert");
    for c in d["chances"].as_array().unwrap() {
        assert_eq!(jf(notice_chance(f(&c[0]), f(&c[1]), f(&c[2]))), c[3], "{c}");
    }
    for r in d["rolls"].as_array().unwrap() {
        let seq: Vec<f64> = r["seq"].as_array().unwrap().iter().map(f).collect();
        let mut i = 0;
        let mut rng = || {
            i += 1;
            seq[i - 1]
        };
        let a = &r["args"];
        let got = notice_roll(f(&a[0]), f(&a[1]), f(&a[2]), r["sees"].as_bool().unwrap(), conc(&r["conc"]), &mut rng);
        assert_eq!(json!(got), r["got"], "{r}");
        assert_eq!(json!(i), r["used"], "{r}");
    }
    let seq: Vec<f64> = d["seq"].as_array().unwrap().iter().map(f).collect();
    let mut i = 0usize;
    let mut al: WildAlert<String> = WildAlert::default();
    for s in d["steps"].as_array().unwrap() {
        let key: String = s["key"].as_str().unwrap().into();
        let a = &s["args"];
        let mut rng = || {
            i += 1;
            seq[i - 1]
        };
        let res = match s["op"].as_str().unwrap() {
            "step" => {
                let st = AlertStep {
                    dist_m: f(&a["distM"]),
                    reach_m: f(&a["reachM"]),
                    stealth: f(&a["stealth"]),
                    scaled_dt: f(&a["scaledDt"]),
                    now: f(&a["now"]),
                    sees_through: a["seesThrough"].as_bool().unwrap(),
                    concealment: conc(&a["concealment"]),
                };
                let r = al.step(&key, st, &mut rng);
                json!({ "alerted": r.alerted, "noticed": r.noticed })
            }
            "alert" => {
                al.alert(&key, f(&a["now"]) / 100.0);
                Value::Null
            }
            "forget" => {
                al.forget(&key);
                Value::Null
            }
            "checked" => {
                al.checked(&key);
                Value::Null
            }
            _ => {
                al.prune(|k| k != "b");
                Value::Null
            }
        };
        assert_eq!(res, s["res"], "{s}");
        assert_eq!(json!(i), s["used"], "{s}");
        let view: Vec<Value> = ["a", "b", "c"]
            .iter()
            .map(|x| {
                let k = x.to_string();
                json!([al.alerted(&k), al.alerted_at(&k).map(jf), al.unaware(&k)])
            })
            .collect();
        assert_eq!(Value::Array(view), s["view"], "{s}");
    }
}
