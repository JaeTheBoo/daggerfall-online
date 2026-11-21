//! src/scenes/hostCombat.js windupDoor against the JS (conformance/dfo-rulest/e_door.mjs).
mod common;

use common::{check, f, num};
use dfo_actors::ai::foe_blows::Blow;
use dfo_actors::ai::tells::{BlowKind, BlowWeapon};
use dfo_motor::collider::Collider;
use dfo_rulesd::ai::enemy_motor::{Cx, EnemyAi, EnemyOpts, MotorHost};
use dfo_rulesd::ai::tactics_brain::{TBlow, Tac, TacticsBrain};
use dfo_rulest::door::*;
use serde_json::{json, Value};

struct Flat;
impl dfo_motor::terrain::HeightSource for Flat {
    fn height_at(&self, _x: f64, _z: f64) -> f64 {
        0.0
    }
}
struct Host;
impl MotorHost for Host {
    fn roll(&mut self) -> f64 {
        0.5
    }
}

fn pt(v: &Value) -> Option<[f64; 3]> {
    let a = v.as_array()?;
    Some([f(&a[0]), f(&a[1]), f(&a[2])])
}

fn weapon(v: &Value) -> Option<BlowWeapon> {
    let a = v.as_array()?;
    Some(BlowWeapon { skill: a[0].as_i64(), both: a[1] == true })
}

fn tac(state: &str, blow: Option<TBlow>) -> Tac {
    Tac {
        key: None,
        kind: "melee",
        state: state.into(),
        until: 0.0,
        slot: 0.0,
        hp: Vec::new(),
        fled: false,
        seen: None,
        swung: 0.0,
        shot: 0.0,
        kiting: false,
        melee_until: 0.0,
        leased: 0.0,
        kite_until: 0.0,
        kite_ready: 0.0,
        back_until: 0.0,
        backoff_ready: 0.0,
        face_until: 0.0,
        blow,
        blow_ready: 0.0,
        stagger_ready: f64::NEG_INFINITY,
        sig_ready: 0.0,
        windups: 0.0,
        last_feint: f64::NEG_INFINITY,
        chain_at: 0.0,
        chain_shape: String::new(),
        chain_n: 0.0,
        chain_key: None,
        dash: None,
        landed: None,
        puppet: false,
    }
}

fn tblow(origin: [f64; 3], yaw: f64) -> TBlow {
    TBlow {
        b: Blow {
            kind: "slam".into(),
            origin,
            yaw,
            start: 0.0,
            land: 1.0,
            mult: 1.0,
            color: None,
            guard: "poise",
            cut: None,
            chain_until: None,
            dash_until: None,
            ahead: None,
            sand: false,
            slope: None,
        },
        chain: 0.0,
        tracked_at: 0.0,
        n: 0,
        key: None,
        feint: false,
        cut_at: 0.0,
        sig: false,
        wind_pitch: None,
        poise: Some(1e12),
        taken: None,
        late_in: None,
        jump_at: 0.0,
        jumping: false,
        roar: false,
    }
}

#[test]
fn e_door() {
    let col = Collider::with_ground(Box::new(Flat));
    check("e_door.json", 700, |name, a| match name {
        "windupDoor" => {
            let mut brain = TacticsBrain::new(true, Box::new(|| 0.5));
            let mut ai = EnemyAi::new(pt(&a[5]).unwrap(), 0.0, EnemyOpts::default());
            ai.can_act = true;
            ai.height = f(&a[17]);
            match a[0].as_str().unwrap() {
                "windup" => ai.tac = Some(Box::new(tac("windup", Some(tblow(pt(&a[1]).unwrap(), f(&a[2])))))),
                "idle" => ai.tac = Some(Box::new(tac("idle", None))),
                "overreach" => {
                    let mut t = tac("overreach", None);
                    t.until = 1e12;
                    ai.tac = Some(Box::new(t));
                }
                _ => {}
            }
            let kind = match a[6].as_str().unwrap() {
                "melee" => BlowKind::Melee,
                "arrow" => BlowKind::Arrow,
                "spell" => BlowKind::Spell,
                _ => BlowKind::Other,
            };
            let by = match a[8].as_str().unwrap() {
                "peer" => By::Peer {
                    wc: a[11].as_object().map(|w| PeerClass {
                        k: f(&w["k"]),
                        back: w["back"] == true,
                        weak: w["weak"] == true,
                    }),
                },
                "foe" => By::Foe { weapon: weapon(&a[12][0]), mobile_type: a[12][1].as_i64().unwrap() },
                who => By::Player { weapon: weapon(&a[9]), claws: a[10] == true, from_player: who != "nobody" },
            };
            let blow = DoorBlow { kind, round: a[7] == true, by, from: pt(&a[13]) };
            let foe =
                DoorFoe { mobile_type: a[3].as_i64().unwrap(), quiet_voice: a[18] == true, watchful: a[4] == true };
            let mut host = Host;
            let mut cx = Cx { collider: &col, host: &mut host };
            let mut asked = 0;
            let d = windup_door(
                &mut brain,
                &mut ai,
                &mut cx,
                foe,
                f(&a[14]),
                &blow,
                || 100.0,
                || {
                    // feudWeakBlow asks its hook only for a revenant
                    asked += i32::from(a[16] == true);
                    a[16] == true && a[15] == true
                },
                &mut || 0.5,
            );
            let taken = ai.tac.as_ref().and_then(|t| t.blow.as_ref()).and_then(|b| b.taken);
            let feud =
                (d.feud_stagger || d.feud_back).then(|| json!([i32::from(d.feud_stagger), i32::from(d.feud_back)]));
            let played: Vec<Value> =
                d.feedback.plays.iter().map(|p| json!([p.clip, p.at.map(num), num(p.volume)])).collect();
            json!([d.word.map(|w| format!("{w:?}").to_lowercase()), taken.map(num), asked, feud, played])
        }
        _ => panic!("unknown case {name}"),
    });
}
