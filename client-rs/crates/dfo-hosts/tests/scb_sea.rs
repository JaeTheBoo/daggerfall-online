//! The sea's hosts' display side against the JS (conformance/assets/scb_sea.mjs): src/scenes/naval/navalFeel.js, src/scenes/naval/navalTally.js,
//! src/scenes/crewAshore.js and src/scenes/naval/passageHelm.js from the fixture (skipped when it is missing); src/scenes/portHost.js, src/scenes/serpentHost.js's cues,
//! src/scenes/comeSailAway/comeSailAwayAboard.js's frames, the ocean pits' records and the flat animation checked by hand against values read
//! off the JS (src/scenes/portHost.js and src/scenes/comeSailAway/comeSailAwayAboard.js need the generated src/firstVisitPins.js to load in node).

use dfo_events::serpent::brain::attack;
use dfo_hosts::sea::aboard::{deck_pose, local_of, world_of, Link, Pose};
use dfo_hosts::sea::feel::{self, FeelCue, NavalFeel};
use dfo_hosts::sea::flames::{FlatAnim, NavalFlames};
use dfo_hosts::sea::ocean_holes as oh;
use dfo_hosts::sea::passage::{passenger_card, CharterTo, Dial, JourneyHand, PassengerInput, PASSENGER_KEYS};
use dfo_hosts::sea::port::{self, PortKind};
use dfo_hosts::sea::serpent as sp;
use dfo_hosts::sea::tally::{ShotEvent, VolleyTally};
use dfo_hosts::sea::{crew_ashore as crew, fnv_utf16};
use serde_json::Value;

fn fixture() -> Option<Value> {
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/assets/scb_sea.json");
    match std::fs::read_to_string(p) {
        Ok(s) => Some(serde_json::from_str(&s).unwrap()),
        Err(_) => {
            eprintln!("skip: no {p} (node conformance/run-part.mjs scb_sea)");
            None
        }
    }
}
fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}
fn v3(v: &Value) -> [f64; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}
fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-12 * (1.0 + b.abs())
}

#[test]
fn feel_matches_js() {
    let Some(fx) = fixture() else { return };
    let fe = &fx["feel"];
    for r in fe["share"].as_array().unwrap() {
        let s = f(&r["s"]) as u32;
        assert_eq!(feel::seed_share(s, f(&r["salt"]) as u32), f(&r["v"]), "{r}");
    }
    for r in fe["magazine"].as_array().unwrap() {
        assert_eq!(feel::magazine_of(f(&r["s"]) as u32), r["v"].as_f64(), "{r}");
    }
    for r in fe["side"].as_array().unwrap() {
        assert_eq!(feel::blow_side(v3(&r["fwd"]), v3(&r["dir"])), r["v"].as_str().unwrap(), "{r}");
    }
    for r in fe["deck"].as_array().unwrap() {
        let (p, b) = (&r["pose"], &r["build"]);
        let q = [f(&p["rotation"][0]), f(&p["rotation"][1]), f(&p["rotation"][2]), f(&p["rotation"][3])];
        let (a, z) = feel::deck_line(v3(&p["position"]), q, f(&b["deck"]), f(&b["aftZ"]), f(&b["bowZ"]));
        let (wa, wb) = (v3(&r["v"]["a"]), v3(&r["v"]["b"]));
        for k in 0..3 {
            assert!(close(a[k], wa[k]) && close(z[k], wb[k]), "{r}");
        }
    }
}

#[test]
fn feel_cues() {
    let mut fl = NavalFeel::default();
    assert_eq!(fl.passed(true, Some([0.0; 3]), 1.0), None, "my own ball never whistles");
    assert_eq!(
        fl.passed(false, Some([1.0, 2.0, 3.0]), 4.0),
        Some(FeelCue::Sound { key: feel::SFX_WHISTLE, at: [1.0, 2.0, 3.0], vol: 0.55 + 0.45 * 0.5 })
    );
    let cues = fl.splashed([0.0; 3], &[([5.0, 0.0, 0.0], 7.0, 0.0), ([1.0, 0.0, 0.0], 3.0, 1.5)]);
    assert_eq!(cues[0], FeelCue::Drench { at: [0.0; 3], hull: [1.0, 0.0, 0.0], k: 0.5 });
    assert_eq!(cues[1], FeelCue::Shake(feel::NEAR_SHAKE * 0.7));
    fl.struck([0.0, 0.0, 1.0], [0.0, 0.0, -1.0]);
    assert_eq!(fl.blow(), Some("bow"));
    // seed 1's magazine goes up (fixture: magazineOf(1) is a number)
    let seed = (0..100u32).find(|&s| feel::magazine_of(s).is_some()).unwrap();
    fl.sinking(9, seed, true);
    fl.sinking(9, seed, true);
    let cues = fl.frame(10.0, [0.0; 3], |_| Some([100.0, 0.0, 0.0]));
    assert_eq!(cues.len(), 3, "{cues:?}");
    assert_eq!(fl.blow(), None, "the blow's flash is over");
    assert!(fl.frame(1.0, [0.0; 3], |_| Some([0.0; 3])).is_empty(), "once");
}

#[test]
fn tally_matches_js() {
    let Some(fx) = fixture() else { return };
    let want = fx["tally"].as_array().unwrap();
    let shown = |t: &VolleyTally, now: f64| t.shown(now, 5.0);
    let mut t = VolleyTally::default();
    let v = Some("v1");
    let hit = |target, zone| ShotEvent::Hit { target, on_sea: target.starts_with("ship"), zone };
    t.fired("v1", 4);
    t.count(v, &hit("ship:a", "holed"), 0.0);
    t.count(v, &hit("ship:a", "rig"), 0.0);
    t.men(v, 0.4);
    t.count(v, &ShotEvent::Splash, 0.0);
    t.count(v, &hit("serpent:3", "body"), 0.0);
    let mut got = vec![shown(&t, 2.0)];
    t.count(v, &hit("rock", "hull"), 2.0);
    got.push(shown(&t, 3.0));
    t.men(v, 0.7);
    got.push(shown(&t, 3.0));
    got.push(shown(&t, 8.0));
    for (g, w) in got.iter().zip(want) {
        match g {
            None => assert!(w.is_null()),
            Some((b, h, ho, r, m)) => {
                assert_eq!(
                    (*b as f64, *h as f64, *ho as f64, *r as f64, *m),
                    (f(&w["balls"]), f(&w["hits"]), f(&w["holed"]), f(&w["rig"]), f(&w["men"]))
                )
            }
        }
    }
}

#[test]
fn person_and_card_match_js() {
    let Some(fx) = fixture() else { return };
    for r in fx["person"].as_array().unwrap() {
        let c = &r["c"];
        let s = |k: &str| c[k].as_str().unwrap_or("undefined").to_string();
        let key = crew::companion_key_of(c["key"].as_str(), &s("boat"), &s("name"));
        assert_eq!(key, r["key"].as_str().unwrap());
        assert_eq!(crew::companion_person(c["person"].as_f64(), &key) as f64, f(&r["v"]), "{r}");
    }
    for r in fx["card"].as_array().unwrap() {
        let b = &r["boat"];
        let charter = b["charter"]["to"]["name"].as_str().map(|n| CharterTo {
            name: n.into(),
            px: f(&b["charter"]["to"]["px"]) as i32,
            py: f(&b["charter"]["to"]["py"]) as i32,
        });
        let journey = JourneyHand { live: r["journey"]["live"].as_bool().unwrap(), ..Default::default() };
        let h = &r["helm"];
        let helm = (!h.is_null()).then(|| {
            let d = Dial {
                time_dial: f(&h["timeDial"]),
                time_scale: f(&h["timeScale"]),
                time_scale_index: f(&h["timeScaleIndex"]) as i32,
                time_scale_max: f(&h["timeScaleMax"]) as i32,
            };
            (h["heavy"].as_bool().unwrap(), d)
        });
        let got = passenger_card(f(&b["hull"]) as i64, b["charter"]["ship"].as_str(), charter.as_ref(), &journey, helm);
        let w = &r["v"];
        match got {
            None => assert!(w.is_null(), "{r}"),
            Some(c) => {
                assert_eq!(c.hull as f64, f(&w["hull"]));
                assert_eq!(c.port, w["passage"]["port"].as_str().unwrap());
                assert_eq!(c.ship.as_deref(), w["passage"]["ship"].as_str());
                assert_eq!(c.heavy, w["heavy"].as_bool().unwrap());
                assert_eq!(c.dial.is_some(), !w["dial"].is_null());
            }
        }
    }
    let keys: Vec<&str> = fx["keys"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
    assert_eq!(keys, PASSENGER_KEYS);
}

#[test]
fn passenger_keys_pass_only_while_master_sails() {
    let j = JourneyHand { held: vec!["Forward".into()], edges: vec!["Jump".into()], row: true, live: true };
    let p = PassengerInput { master: true, journey: &j };
    assert!(p.has("Forward", false) && !p.has("Back", true));
    assert!(!p.started("Back", true), "a passenger's own key does nothing");
    assert!(p.started("BoatDisembark", true), "going ashore passes");
    assert!(p.started("Jump", false), "the journey's press passes");
    let mut own = true;
    assert!(p.autorun(&mut own) && !own);
    assert_eq!(p.axis(0.7), 0.0);
    let q = PassengerInput { master: false, journey: &j };
    assert!(q.has("Back", true) && q.axis(0.7) == 0.7);
}

#[test]
fn port_by_hand() {
    // src/scenes/portHost.js stairRefusal
    assert_eq!(port::stair_refusal(true, false, true, false, false), Some(port::text::SHUT_STAIR));
    assert_eq!(port::stair_refusal(false, true, false, true, true), None, "down always");
    assert_eq!(port::stair_refusal(true, true, false, false, false), Some(port::text::RIDING));
    assert_eq!(port::stair_refusal(true, true, true, true, false), Some(port::text::SHUT_STAIR));
    assert_eq!(port::stair_refusal(true, true, true, false, true), Some(port::text::FOES));
    assert_eq!(port::stair_feet_y(true, 1.0, 3.0), 3.02);
    assert_eq!(port::stair_feet_y(false, 1.0, 3.0), 1.0);
    // beamPuffs: the k-th puff at BEAM_LEN_M (k/18)^2 along the bearing, dipping, growing, fading
    let p = port::beam_puffs([0.0, 30.0, 0.0], 0.0);
    assert_eq!(p.len(), port::BEAM_PUFFS);
    let last = p[17];
    assert_eq!(last.pos, [0.0, 30.0 - port::BEAM_DIP * 150.0, 150.0]);
    assert_eq!(last.size, port::BEAM_SIZE1);
    assert_eq!(last.alpha, 0.0);
    assert!(close(p[8].pos[2], 150.0 * 0.5 * 0.5) && close(p[8].alpha, 0.42 * 0.5f64.powf(1.3)));
    // nearFade: none inside half its size, whole from 1.5 of it
    assert_eq!(port::near_fade(1.0, 4.0), 0.0);
    assert_eq!(port::near_fade(6.0, 4.0), 1.0);
    assert_eq!(port::near_fade(4.0, 4.0), 0.5);
    // the glows: none past BEAM_SEEN_M; a glow and two beams within
    assert!(port::lighthouse_glows([0.0; 3], 0.0, [3000.0, 0.0, 0.0], 0.0).is_empty());
    let g = port::lighthouse_glows([0.0; 3], 0.0, [1000.0, 0.0, 0.0], 3.5);
    assert_eq!(g.len(), 1 + 2 * port::BEAM_PUFFS);
    assert_eq!(g[0].size, 12.0, "1000 m * GLOW_ANGLE");
    // folkOf: textSeed's FNV over `${key}|${role}|${i}`
    let h = fnv_utf16("yard|recruit|1");
    assert_eq!(port::folk_of("yard", "recruit", 1), (((h >> 4) & 0xff) as f64 / 256.0 < 0.35, (h >> 13) & 3));
    let people = port::people_of(PortKind::Shipyard, "k", (false, 1), (true, 2));
    assert_eq!(people.len(), 7);
    assert_eq!(people[6].at, [-8.3, 0.0, 3.55], "the second shipwright at the firebox");
    assert_eq!(port::people_of(PortKind::Lighthouse, "k", (false, 0), (false, 0)).len(), 1);
    // the hover plates
    let hv = port::hover_name(PortKind::Lighthouse, "door", "Wayrest Light", "Ann", None, "", true);
    assert_eq!(hv.subs, vec!["Lightkeeper: Ann".to_string(), port::text::STAIR.into()]);
    assert_eq!(hv.actions, port::CLIMB_ROWS.to_vec());
    let hv = port::hover_name(PortKind::Shipyard, "notices", "Yard", "Bo", None, "Cy", false);
    assert_eq!((hv.title.as_str(), hv.subs[0].as_str()), ("Crew Hall", "Crewmaster: Cy"));
    assert_eq!(port::shipyard_page("sign", Some("refits")), "refits");
    assert_eq!(port::shipyard_page("hull", None), "ships");
    assert_eq!(port::shipyard_page("recruit", Some("fleet")), "crew");
    // a yard's frame turned a quarter: its +x is the scene's -z
    let p = port::yard_to_scene([10.0, 1.0, 10.0], 90.0, 1.0, 0.0, 0.0);
    assert!(close(p[0], 10.0) && close(p[2], 9.0));
    // the feet at a lighthouse's foot hold its collider back; up the tower inside the lantern too
    assert!(port::feet_in_port(PortKind::Lighthouse, 0.0, [0.0; 3], [0.0, 0.0, -1.7]));
    assert!(!port::feet_in_port(PortKind::Lighthouse, 0.0, [0.0; 3], [20.0, 0.0, 0.0]));
    assert_eq!(port::overworld_mark(PortKind::Lighthouse, "a", [0.0; 3], "L").1, [0.0, 24.5, 0.0]);
}

#[test]
fn serpent_cues_by_hand() {
    let roar = attack("roar").unwrap();
    assert_eq!(sp::begun_cue(roar, [1.0, 2.0], [9.0, 9.0], 0.5).unwrap().at, [1.0, 18.5, 2.0]);
    let ram = attack("ram").unwrap();
    assert_eq!(
        sp::begun_cue(ram, [1.0, 2.0], [9.0, 8.0], 0.0).unwrap(),
        sp::Cue { sound: "bubbles", at: [9.0, 0.0, 8.0], vol: 0.8 }
    );
    let lash = attack("lash").unwrap();
    assert_eq!(sp::begun_cue(lash, [0.0; 2], [0.0; 2], 0.0), None);
    let (fx, snd) = sp::landed_cue(attack("spit").unwrap(), [0.0; 3]);
    assert_eq!((fx.unwrap().kind, snd.unwrap().sound), ("venom", "splash"));
    // the telegraph: half through a lash's wind-up when its word was seen
    let t = sp::telegraph(lash, 2000.0, Some(1000.0), 1500.0, [0.0; 2], None, 0.3, true, false).unwrap();
    assert_eq!((t.k, t.landed, t.mine, t.shape), (0.5, false, true, lash.shape));
    let mael = attack("mael").unwrap();
    let t = sp::telegraph(mael, 10_000.0, None, 7500.0, [3.0, 4.0], None, 0.0, true, false).unwrap();
    assert_eq!((t.shape, t.r, t.mine, t.k), ("disc", dfo_events::serpent::brain::MAEL_R, false, 0.5));
    assert!(sp::telegraph(mael, 10_000.0, None, 7500.0, [3.0, 4.0], None, 0.0, true, true).is_none());
    assert_eq!(sp::bar_attack(attack("cry").unwrap(), 5000.0, None, 4000.0, true).unwrap().t, 0.0);
    assert!(sp::wake_due(0.0, 150.0) && !sp::wake_due(0.0, 100.0) && sp::wake_due(200.0, 100.0));
    assert_eq!(sp::coil_crush_line(true), "The coil crushes your ship!");
}

#[test]
fn aboard_frames_by_hand() {
    let q = [0.0, (0.3f64).sin(), 0.0, (0.3f64).cos()];
    let root = Pose { position: [100.0, 2.0, -50.0], rotation: q };
    let p = [103.0, 4.0, -47.0];
    let l = local_of(&root, p).unwrap();
    let back = world_of(&root, l);
    for k in 0..3 {
        assert!((back[k] - p[k]).abs() < 1e-4, "{back:?}");
    }
    // at rest the deck is her root's own frame
    let mo = Link { position: [0.0, 1.0, 0.0], rotation: [0.0, 0.0, 0.0, 1.0] };
    assert_eq!(deck_pose(root, &[], Some(mo)), root);
    // a bob of a turn about x at her MeshObject's place leaves that place where it was
    let bob = [(0.1f64).sin(), 0.0, 0.0, (0.1f64).cos()];
    let d = deck_pose(root, &[], Some(Link { position: [0.0, 1.0, 2.0], rotation: bob }));
    let rest = world_of(&root, [0.0, 1.0, 2.0]);
    let rocked = world_of(&d, [0.0, 1.0, 2.0]);
    for k in 0..3 {
        assert!((rest[k] - rocked[k]).abs() < 1e-4);
    }
}

#[test]
fn ocean_pits_by_hand() {
    assert_eq!(oh::round_half_even(2.5), 2.0);
    assert_eq!(oh::round_half_even(3.5), 4.0);
    assert_eq!(oh::round_half_even(3.4), 3.0);
    assert!(!oh::ocean_holes_on(false, Some(true)) && oh::ocean_holes_on(true, Some(true)));
    let s = oh::pit_settings(|_| f64::NAN);
    assert_eq!((s.pit_spawn_rate, s.dungeon_visual_darkness), (0.0, 0.0));
    let s = oh::pit_settings(|k| if k == "PitSpawnRate" { 1.5 } else { 0.5 });
    assert_eq!(s.pit_spawn_rate, 1.0);
    let pit = oh::pit_record([3, 4], [110.0, 220.0], [100.0, 5.0, 200.0], 0.0, -80.0, &s);
    assert_eq!((pit.local_x, pit.local_z), (10.0, 20.0));
    assert_eq!(pit.entrance_size[1], dfo_motor::jsmath::fround(0.35));
    let (pos, idx) = oh::entrance_box(&pit);
    assert_eq!(pos[0], pit.local_x - pit.entrance_size[0] / 2.0);
    assert_eq!(idx.len(), 36);
}

#[test]
fn flames_by_hand() {
    // FlatAnim: frame 0 drawn at once; at the lights' 12 fps a second turns 12 frames (looping 4)
    let mut a = FlatAnim::new(210, 4, false, 5.0);
    assert_eq!(a.frame, 0);
    assert_eq!(a.tick(1.0 / 12.0 + 1e-9), 1);
    assert_eq!(a.tick(2.0 / 12.0 + 1e-9), 3);
    assert_eq!(a.tick(1.0 / 12.0 + 1e-9), 0);
    let mut once = FlatAnim::new(1, 2, true, 5.0);
    once.tick(10.0);
    assert!(once.done);
    let mut fl = NavalFlames::default();
    let id = fl.flame([1.0, 2.0, 3.0]);
    assert!(fl.billboards().is_empty(), "nothing before the picture is in");
    fl.art_loaded(4, 40.0, 80.0);
    assert_eq!(fl.billboards(), vec![([1.0, 2.0, 3.0], 0, [40.0 * 0.025 * 1.8, 80.0 * 0.025 * 1.8])]);
    fl.show(id, false);
    assert!(fl.billboards().is_empty());
    fl.retire(id);
    assert_eq!(fl.count(), 0);
}

#[test]
fn port_matches_js() {
    let Some(fx) = fixture() else { return };
    let p = &fx["port"];
    for r in p["puffs"].as_array().unwrap() {
        let got = port::beam_puffs(v3(&r["lamp"]), f(&r["th"]));
        for (g, w) in got.iter().zip(r["v"].as_array().unwrap()) {
            let wp = v3(&w["pos"]);
            assert!((0..3).all(|k| close(g.pos[k], wp[k])), "{r}");
            assert!(close(g.size, f(&w["size"])) && close(g.alpha, f(&w["alpha"])), "{w}");
        }
    }
    for r in p["fade"].as_array().unwrap() {
        assert_eq!(port::near_fade(f(&r["e"]), f(&r["s"])), f(&r["v"]), "{r}");
    }
    for r in p["folk"].as_array().unwrap() {
        let (female, variant) = port::folk_of(r["k"].as_str().unwrap(), r["r"].as_str().unwrap(), f(&r["i"]) as usize);
        assert_eq!((female, variant as f64), (r["v"]["sex"] == "female", f(&r["v"]["variant"])), "{r}");
    }
    let people = port::people_of(PortKind::Shipyard, "yard-7", (true, 2), (false, 1));
    let want = p["people"].as_array().unwrap();
    assert_eq!(people.len(), want.len());
    for (g, w) in people.iter().zip(want) {
        assert_eq!(
            (g.role, g.i as f64, g.at, g.female, g.variant as f64),
            (w["role"].as_str().unwrap(), f(&w["i"]), v3(&w["at"]), w["sex"] == "female", f(&w["variant"]))
        );
    }
    for r in p["feet"].as_array().unwrap() {
        let s = &r["s"];
        let kind = if s["kind"] == "lighthouse" { PortKind::Lighthouse } else { PortKind::Shipyard };
        let (yaw, at, ft) = (f(&s["yaw"]), v3(&s["at"]), v3(&r["f"]));
        assert_eq!(port::feet_in_port(kind, yaw, at, ft), r["inPort"].as_bool().unwrap(), "{r}");
        assert_eq!(port::guard_for(yaw, at, ft, true), r["guardOn"].as_bool().unwrap(), "{r}");
        assert_eq!(port::guard_for(yaw, at, ft, false), r["guardOff"].as_bool().unwrap(), "{r}");
    }
}

#[test]
fn aboard_matches_js() {
    let Some(fx) = fixture() else { return };
    let a = &fx["aboard"];
    let q4 = |v: &Value| [f(&v[0]), f(&v[1]), f(&v[2]), f(&v[3])];
    let root = Pose { position: v3(&a["root"]["position"]), rotation: q4(&a["root"]["rotation"]) };
    let links: Vec<Link> =
        a["links"].as_array().unwrap().iter().map(|l| Link { position: v3(&l["p"]), rotation: q4(&l["r"]) }).collect();
    let mo = Link { position: v3(&a["mo"]["p"]), rotation: q4(&a["mo"]["r"]) };
    let d = deck_pose(root, &links, Some(mo));
    let (wp, wr) = (v3(&a["deck"]["position"]), q4(&a["deck"]["rotation"]));
    assert!((0..3).all(|k| close(d.position[k], wp[k])) && (0..4).all(|k| close(d.rotation[k], wr[k])), "{d:?}");
    for r in a["local"].as_array().unwrap() {
        let (g, w) = (local_of(&root, v3(&r["p"])).unwrap(), v3(&r["v"]));
        assert!((0..3).all(|k| close(g[k], w[k])), "{g:?} {w:?}");
    }
    for r in a["world"].as_array().unwrap() {
        let (g, w) = (world_of(&d, v3(&r["p"])), v3(&r["v"]));
        assert!((0..3).all(|k| close(g[k], w[k])), "{g:?} {w:?}");
    }
}
