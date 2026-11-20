//! Holds `dfo_actors::ai::tells` to src/ai/blowShapes.js and src/ai/tells.js: replays conformance/actors/ai.mjs.

mod common;
use common::*;
use dfo_actors::ai::tells::*;
use dfo_actors::shared::acos;

fn opt(v: &Value) -> Option<f64> {
    if v.is_null() {
        None
    } else {
        Some(n(v))
    }
}

/// The JS entity as the tell law reads it.
fn foe(v: &Value) -> Option<TellFoe> {
    if v.is_null() {
        return None;
    }
    let revenant = (!v["revenant"].is_null()).then(|| {
        let r = &v["revenant"];
        let e = &r["edge"];
        let p = &r["p2"];
        Revenant {
            rank: opt(&r["rank"]),
            edge: Edge {
                poise: opt(&e["poise"]),
                iron: opt(&e["iron"]),
                feint: opt(&e["feint"]),
                track: opt(&e["track"]),
                wind: (!e["wind"].is_null()).then(|| (n(&e["wind"][0]), n(&e["wind"][1]))),
            },
            p2: PhaseTwo {
                iron: opt(&p["iron"]),
                windup: opt(&p["windup"]),
                chain_max: opt(&p["chainMax"]),
                cooldown: opt(&p["cooldown"]),
            },
        }
    });
    Some(TellFoe {
        elite_foe: v["eliteFoe"] == Value::Bool(true),
        elite: v["elite"] == Value::Bool(true),
        champion: match &v["champion"] {
            Value::Bool(true) => Some("true".into()),
            Value::String(s) if !s.is_empty() => Some(s.clone()),
            _ => None,
        },
        revenant,
        max_health: if v["maxHealth"].is_null() { 0.0 } else { n(&v["maxHealth"]) },
        health_mult: opt(&v["healthMult"]).unwrap_or(f64::NAN),
    })
}

fn strs(v: &Value) -> Vec<&str> {
    v.as_array().unwrap().iter().map(|s| s.as_str().unwrap()).collect()
}

#[test]
fn shapes_match_js() {
    let mut seen = 0;
    for c in load("ai") {
        let (f, a, r) = (c["f"].as_str().unwrap(), &c["a"], &c["r"]);
        match f {
            "blow" => {
                let s = blow(a[0].as_str().unwrap()).unwrap();
                for (k, got) in [
                    ("windup", s.windup),
                    ("len", s.len),
                    ("halfW", s.half_w),
                    ("r", s.r),
                    ("rIn", s.r_in),
                    ("rOut", s.r_out),
                    ("halfArc", s.half_arc),
                    ("ahead", s.ahead),
                    ("mult", s.mult),
                    ("cross", s.cross),
                    ("from", s.from),
                    ("to", s.to),
                    ("range", s.range),
                    ("arc", s.arc),
                    ("speed", s.speed),
                ] {
                    let want = if r[k].is_null() { &Value::from(0) } else { &r[k] };
                    check(k, got, want);
                }
            }
            "family" => {
                let t = n(&a[0]) as i64;
                assert_eq!(blow_family(t), r["family"].as_str(), "family {t}");
                assert_eq!(extra_shapes_of(t), strs(&r["extra"]), "extra {t}");
            }
            "shapes" => {
                let e = foe(&a[1]);
                assert_eq!(blow_shapes_of(n(&a[0]) as i64, e.as_ref()), strs(r), "shapes {a}");
            }
            "inBlow" => {
                let b = &a[0];
                let gb = GroundBlow {
                    kind: b["kind"].as_str().unwrap().into(),
                    origin: [n(&b["origin"][0]), n(&b["origin"][1]), n(&b["origin"][2])],
                    yaw: n(&b["yaw"]),
                    ahead: opt(&b["ahead"]),
                };
                assert_eq!(in_blow(&gb, n(&a[1]), n(&a[2])), r.as_bool().unwrap(), "inBlow {a}");
            }
            "acos" => check("acos", acos(n(&a[0])), r),
            _ => panic!("unknown case {f}"),
        }
        seen += 1;
    }
    assert!(seen > 5000);
}

#[test]
fn tells_match_js() {
    let mut seen = 0;
    for c in load("tells") {
        let (f, a, r) = (c["f"].as_str().unwrap(), &c["a"], &c["r"]);
        match f {
            "poise" => {
                let e = foe(&a[0]);
                let e = e.as_ref();
                let w = n(&a[1]);
                assert_eq!(weight_class(w), r["cls"].as_str().unwrap());
                check("stagger", stagger_seconds(w), &r["stagger"]);
                check("kind", kind_health(e), &r["kind"]);
                check("special", poise_special(e), &r["special"]);
                check("poise", poise_of(e, w), &r["poise"]);
                check("rank", revenant_rank(e), &r["rank"]);
                assert_eq!(higher_tier(e), r["higher"].as_bool().unwrap(), "higher {a}");
                assert_eq!(is_elite(e), r["elite"].as_bool().unwrap());
                assert_eq!(whole_set(e), r["whole"].as_bool().unwrap());
                check("feint", feint_chance(e), &r["feint"]);
                check("track", track_share(e), &r["track"]);
                check("chainMax", chain_max(e), &r["chainMax"]);
            }
            "blowK" => {
                let kind = match a[0].as_str().unwrap() {
                    "melee" => BlowKind::Melee,
                    "arrow" => BlowKind::Arrow,
                    "spell" => BlowKind::Spell,
                    _ => BlowKind::Other,
                };
                let w = (!a[1].is_null())
                    .then(|| BlowWeapon { skill: a[1]["skill"].as_i64(), both: a[1]["both"].as_bool().unwrap() });
                let got = blow_k(kind, w, a[2].as_bool().unwrap(), a[3].as_bool().unwrap(), a[4].as_bool().unwrap());
                check("blowK", got, r);
            }
            "behind" => {
                let p = |v: &Value| (!v.is_null()).then(|| [n(&v[0]), n(&v[1]), n(&v[2])]);
                assert_eq!(behind(p(&a[0]), n(&a[1]), p(&a[2])), r.as_bool().unwrap(), "behind {a}");
            }
            "weight" => check(
                "weight",
                blow_weight(n(&a[0]), n(&a[1]), a[2].as_bool().unwrap(), a[3].as_bool().unwrap()),
                r,
            ),
            "glint" => check("glint", glint_strength(n(&a[0]), n(&a[1]), a[2].as_bool().unwrap()), r),
            "pattern" => {
                let e = foe(&a[0]);
                let e = e.as_ref();
                let kind = a[1].as_str().unwrap();
                let guard = blow_guard(kind, n(&a[2]), e, n(&a[3]));
                assert_eq!(guard, r["guard"].as_str().unwrap(), "guard {a}");
                check("punish", punish_seconds(kind, guard, a[4].as_bool().unwrap()), &r["punish"]);
                check("windup", windup_seconds(n(&a[5]), e, guard, opt(&a[6]), n(&a[7])), &r["windup"]);
                let fam = a[8].as_str();
                let since = n(&a[9]);
                let shapes = strs(&a[10]);
                assert_eq!(feints(fam, e, since), r["feints"].as_bool().unwrap(), "feints {a}");
                assert_eq!(chains(fam, e, &shapes), r["chains"].as_bool().unwrap(), "chains {a}");
                assert_eq!(chain_shape(a[11].as_str().unwrap(), &shapes), r["next"].as_str(), "next {a}");
                check("track", track_yaw(n(&a[12]), n(&a[13]), n(&a[14])), &r["track"]);
                check("cooldown", blow_cooldown(e, n(&a[15])), &r["cooldown"]);
            }
            _ => panic!("unknown case {f}"),
        }
        seen += 1;
    }
    assert!(seen > 5000);
}
