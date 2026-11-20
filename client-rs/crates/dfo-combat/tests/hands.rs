//! Holds `dfo_combat::hands` to the JS two-hands laws: replays every case `conformance/combat_hands.fixture.mjs`
//! recorded and compares each answer, numbers bit for bit.

use dfo_combat::hands::diverse::{self, Enchantment};
use dfo_combat::hands::*;
use serde_json::Value;

fn load() -> Vec<Value> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/combat/hands/hands.json");
    let text = std::fs::read_to_string(path).expect("run `node conformance/combat_hands.fixture.mjs` first");
    serde_json::from_str(&text).expect("fixture JSON")
}

/// A fixture number: JSON's, or the strings it writes for the ones JSON cannot hold.
fn n(v: &Value) -> f64 {
    match v {
        Value::Number(x) => x.as_f64().unwrap(),
        Value::String(s) => match s.as_str() {
            "NaN" => f64::NAN,
            "Inf" => f64::INFINITY,
            "-Inf" => f64::NEG_INFINITY,
            "-0" => -0.0,
            _ => panic!("not a number: {s}"),
        },
        _ => panic!("not a number: {v}"),
    }
}

fn on(v: &Value) -> Option<f64> {
    if v.is_null() {
        None
    } else {
        Some(n(v))
    }
}

fn same(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
}

fn hand(v: &Value) -> Option<Hand> {
    match v.as_str() {
        Some("L") => Some(Hand::L),
        Some("R") => Some(Hand::R),
        _ => None,
    }
}

fn hand_val(h: Option<Hand>) -> Value {
    h.map_or(Value::Null, |h| Value::from(h.as_str()))
}

fn desc(v: &Value) -> Option<HandDesc> {
    if v.is_null() {
        return None;
    }
    let i = |k: &str| v[k].as_i64();
    Some(HandDesc {
        item: v["item"].as_bool().unwrap(),
        template_index: i("ti"),
        shield: v["sh"].as_bool().unwrap(),
        hands: i("ha"),
        weapon_type: i("ty"),
    })
}

fn piece(v: &Value) -> Option<HeldPiece> {
    if v.is_null() {
        return None;
    }
    Some(HeldPiece { hold_as: v["holdAs"].as_str().map(str::to_owned), weapon_type: on(&v["type"]) })
}

fn mode(v: &Value) -> HandsMode {
    match v.as_str().unwrap() {
        "fists" => HandsMode::Fists,
        "dual" => HandsMode::Dual,
        _ => HandsMode::Single,
    }
}

fn strike_val(s: Strike) -> Value {
    serde_json::json!({ "hand": s.hand.as_str(), "flurry": s.flurry, "off": s.off })
}

fn strike(v: &Value) -> Strike {
    Strike { hand: hand(&v["hand"]).unwrap(), flurry: v["flurry"].as_bool().unwrap(), off: v["off"].as_bool().unwrap() }
}

fn check_num(f: &str, i: usize, got: f64, want: &Value) {
    assert!(same(got, n(want)), "{f} case {i}: got {got:?}, JS {want}");
}

fn check_opt(f: &str, i: usize, got: Option<f64>, want: &Value) {
    match got {
        None => assert!(want.is_null(), "{f} case {i}: got None, JS {want}"),
        Some(g) => check_num(f, i, g, want),
    }
}

fn enchantments(v: &Value) -> Vec<Enchantment> {
    v.as_array().unwrap().iter().map(|e| Enchantment { kind: e["kind"].as_i64(), param: e["param"].as_i64() }).collect()
}

#[test]
fn hands_match_js() {
    let cases = load();
    let mut seen = std::collections::BTreeMap::new();
    let mut live = SpellHandLive::default();
    for (i, c) in cases.iter().enumerate() {
        let f = c["f"].as_str().unwrap();
        let a = &c["a"];
        let r = &c["r"];
        *seen.entry(f.to_owned()).or_insert(0) += 1;
        let b = |k: usize| a[k].as_bool().unwrap();
        match f {
            "dualEligible" => assert_eq!(dual_eligible(desc(&a[0]).as_ref()), r.as_bool().unwrap(), "{f} {i}"),
            "handsModeOf" => {
                let got = hands_mode_of(desc(&a[0]).as_ref(), desc(&a[1]).as_ref(), b(2), b(3));
                assert_eq!(got.as_str(), r.as_str().unwrap(), "{f} {i}");
            }
            "gunHandOf" => assert_eq!(hand_val(gun_hand_of(desc(&a[0]).as_ref(), desc(&a[1]).as_ref())), *r, "{f} {i}"),
            "spellHandOf" => {
                let got = spell_hand_of(hand(&a[0]).unwrap(), desc(&a[1]).as_ref(), desc(&a[2]).as_ref(), b(3));
                let want = if r.is_null() {
                    None
                } else {
                    Some((hand(&r["weaponHand"]).unwrap(), hand(&r["spellHand"]).unwrap()))
                };
                assert_eq!(got, want, "{f} {i}");
            }
            "strikeHandOf" => {
                let got = strike_hand_of(mode(&a[0]), hand(&a[1]).unwrap(), hand(&a[2]), n(&a[3]));
                assert_eq!(strike_val(got), *r, "{f} {i}");
            }
            "mixedStrike" => {
                let got = mixed_strike(strike(&a[0]), hand(&a[1]), b(2), hand(&a[3]).unwrap());
                assert_eq!(strike_val(got), *r, "{f} {i}");
            }
            "twoHanded" => assert_eq!(two_handed(mode(&a[0])), r.as_bool().unwrap(), "{f} {i}"),
            "mirrorStrike" => assert_eq!(mirror_strike(a[0].as_str().unwrap()), r.as_str().unwrap(), "{f} {i}"),
            "strikePicture" => {
                let fists = b(3);
                let (state, mirror) =
                    strike_picture(hand(&a[0]).unwrap(), a[1].as_str().unwrap(), b(2), |s| painted_side(s, fists));
                assert_eq!(state, r["state"].as_str().unwrap(), "{f} {i}");
                assert_eq!(mirror, r["mirror"].as_bool().unwrap(), "{f} {i}");
            }
            "mirrorRect" => check_num(f, i, mirror_rect_x(n(&a[0]), n(&a[1]), n(&a[2]), n(&a[3])), r),
            "offHandToHit" => check_num(f, i, off_hand_to_hit(n(&a[0])), r),
            "offHandBurden" => check_num(f, i, off_hand_burden(n(&a[0]), n(&a[1])), r),
            "offHandHold" => {
                let (hold, carry) = off_hand_hold(n(&a[0]), n(&a[1]), n(&a[2]), n(&a[3]));
                check_num(f, i, hold, &r["hold"]);
                check_num(f, i, carry, &r["carry"]);
            }
            "offHandDamage" => check_num(f, i, off_hand_damage(n(&a[0])), r),
            "easeTo" => check_num(f, i, ease_to(n(&a[0]), n(&a[1]), n(&a[2]), n(&a[3])), r),
            "guardStep" => check_num(f, i, guard_step(n(&a[0]), b(1), n(&a[2])), r),
            "guardOffset" => {
                let got = guard_offset(n(&a[0]), b(1), n(&a[2]), n(&a[3]), hand(&a[4]).unwrap(), on(&a[5]));
                check_num(f, i, got[0], &r[0]);
                check_num(f, i, got[1], &r[1]);
            }
            "guardDrop" => check_num(f, i, guard_drop(n(&a[0]), n(&a[1])), r),
            "pairSpreadAngle" => {
                let (k, c0, none) = (n(&a[0]), n(&a[1]), b(2));
                let got = pair_spread_angle(|x| if none { None } else { Some((k * x + c0, k * x + c0)) }, n(&a[3]));
                check_num(f, i, got, r);
            }
            "runPhaseOfBob" => check_num(f, i, run_phase_of_bob(n(&a[0])), r),
            "runPhaseStep" => check_num(f, i, run_phase_step(n(&a[0]), n(&a[1]), n(&a[2])), r),
            "runPhaseFollow" => check_num(f, i, run_phase_follow(n(&a[0]), n(&a[1]), n(&a[2]), n(&a[3]), b(4)), r),
            "pumpOf" => {
                let p = pump_of(n(&a[0]), hand(&a[1]).unwrap());
                check_num(f, i, p.dx, &r["dx"]);
                check_num(f, i, p.dy, &r["dy"]);
                check_num(f, i, p.frame, &r["frame"]);
                check_num(f, i, p.s, &r["s"]);
            }
            "pumpTarget3D" => {
                let p = pump_target_3d(n(&a[0]), hand(&a[1]).unwrap());
                for (k, name) in ["x", "y", "d", "s"].iter().enumerate() {
                    check_num(f, i, p[k], &r[*name]);
                }
            }
            "runWeightStep" => check_num(f, i, run_weight_step(n(&a[0]), b(1), b(2), n(&a[3])), r),
            "runHandsKept" => assert_eq!(run_hands_kept(b(0), b(1), b(2), n(&a[3])), r.as_bool().unwrap(), "{f} {i}"),
            "runHandsWanted" => {
                let o = &a[0];
                let ob = |k: &str| o[k].as_bool().unwrap();
                let s = RunState {
                    running: ob("running"),
                    standing: ob("standing"),
                    grounded: ob("grounded"),
                    crouching: ob("crouching"),
                    riding: ob("riding"),
                    swimming: ob("swimming"),
                    climbing: ob("climbing"),
                    speed: n(&o["speed"]),
                    empty_hands: ob("emptyHands"),
                    attacking: ob("attacking"),
                };
                assert_eq!(run_hands_wanted(&s), r.as_bool().unwrap(), "{f} {i}");
            }
            "gunArmOf" => {
                let got = gun_arm_of(b(0), piece(&a[1]).as_ref(), piece(&a[2]).as_ref());
                assert_eq!(hand_val(got), *r, "{f} {i}");
            }
            "gunHoldOf" => {
                let got = gun_hold_of(piece(&a[0]).as_ref(), piece(&a[1]).as_ref(), b(2), b(3), b(4));
                let got = got.map_or(Value::Null, |h| {
                    serde_json::json!({ "row": h.row.as_str(), "pair": h.pair, "only": hand_val(h.only), "lone": h.lone })
                });
                assert_eq!(got, *r, "{f} {i}");
            }
            "offStanceTypeOf" => check_opt(f, i, off_stance_type_of(piece(&a[0]).as_ref(), piece(&a[1]).as_ref()), r),
            "gunAimShooting" => {
                let hold = (!a[1].is_null()).then(|| GunHold {
                    row: Hand::R,
                    pair: false,
                    only: hand(&a[1]["only"]),
                    lone: false,
                });
                assert_eq!(gun_aim_shooting(b(0), hold.as_ref(), b(2), hand(&a[3])), r.as_bool().unwrap(), "{f} {i}");
            }
            "blowWeaponOf" => assert_eq!(blow_weapon_of(hand(&a[0]), b(1)).as_str(), r.as_str().unwrap(), "{f} {i}"),
            "blowTypeOf" => check_opt(f, i, blow_type_of(hand(&a[0]), hand(&a[1]).unwrap(), on(&a[2])), r),
            "muzzlePieceOf" => {
                let slots: Vec<&str> = a[0].as_array().unwrap().iter().map(|s| s.as_str().unwrap()).collect();
                let got = muzzle_piece_of(&slots, hand(&a[1]).unwrap());
                assert_eq!(got.map(|x| x as u64), r.as_u64(), "{f} {i}");
            }
            "spellHandLive" => {
                // the JS live state persists across cases, and so does this one
                live.tell(b(0), b(1), b(2));
                live.tell_cast_pending(b(3));
                assert_eq!(live.up, r["up"].as_bool().unwrap(), "{f} {i}");
                assert_eq!(live.busy(), r["busy"].as_bool().unwrap(), "{f} {i}");
                assert_eq!(live.pending, r["pending"].as_bool().unwrap(), "{f} {i}");
            }
            "constants" => {
                assert_eq!(r["special"].as_i64(), Some(diverse::SPECIAL_ARTIFACT_EFFECT));
                assert_eq!(r["wabbajack"].as_i64(), Some(diverse::WABBAJACK));
                assert_eq!(r["weapons"]["Dagger"].as_i64(), Some(diverse::weapons::DAGGER));
                assert_eq!(r["weapons"]["Arrow"].as_i64(), Some(diverse::weapons::ARROW));
            }
            "moddedWeaponFilename" => {
                let e = enchantments(&a[3]);
                let got = diverse::modded_weapon_filename(a[0].as_i64().unwrap(), b(1), b(2), &e);
                assert_eq!(got, r.as_str().unwrap(), "{f} {i}");
            }
            "atlasFileName" => {
                let got =
                    diverse::atlas_file_name(Some((a[0].as_i64().unwrap(), b(1), b(2), &[])), "CLASSIC.CIF", b(3));
                assert_eq!(got, r.as_str().unwrap(), "{f} {i}");
            }
            "atlasFileNameEmpty" => {
                assert_eq!(diverse::atlas_file_name(None, "CLASSIC.CIF", b(0)), r.as_str().unwrap(), "{f} {i}");
            }
            "customTextureNames" => {
                let got = diverse::custom_texture_names(
                    a[0].as_str().unwrap(),
                    a[1].as_i64().unwrap(),
                    a[2].as_i64().unwrap(),
                    a[3].as_str().unwrap(),
                    b(4),
                );
                let want: Vec<String> = r.as_array().unwrap().iter().map(|s| s.as_str().unwrap().to_owned()).collect();
                assert_eq!(got, want, "{f} {i}");
            }
            other => panic!("unknown case {other}"),
        }
    }
    assert!(seen.len() >= 39, "every law was recorded: {seen:?}");
}
