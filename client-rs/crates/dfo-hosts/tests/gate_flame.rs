//! The Warden's and his Flame's look against Node runs of src/world/gate/gateBoss.js, src/render/gate/gateTelegraph.js and
//! src/scenes/gate/gateFlame.js (the pins below are their outputs).

use dfo_events::gate::brain::{attack, profile_of, AtkWord, Move};
use dfo_hosts::events::gate_boss::*;
use dfo_hosts::events::gate_flame::*;
use dfo_hosts::events::gate_telegraph::*;

fn atk(k: &str, at: f64, tg: &[[f64; 2]]) -> Option<AtkWord> {
    Some(AtkWord { i: 3.0, a: f64::from(attack(k).id), at, x: 0.0, z: 0.0, yw: 0.3, tg: tg.to_vec(), pk: None })
}
fn base() -> BossView {
    BossView { day: Some(1.0), x: 1.0, z: 2.0, yaw: 0.5, phase: 1.0, hp: 100.0, max: 100.0, ..Default::default() }
}
fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

#[test]
fn acts_places_and_frames_match_the_js() {
    let t3 = [[0.0, 3.0]];
    let walk = Move { x: 0.0, z: 0.0, tx: 10.0, tz: 0.0, v: 3.2, at: 0.0 };
    // (name, state, now, hurt_at, act, frame, looping, atk, t, sink, place, hop, record, frame shown)
    #[allow(clippy::type_complexity)]
    let cases: Vec<(BossView, f64, f64, Act, i64, bool, Option<&str>, f64, f64, [f64; 2], f64, u16, i64)> = vec![
        (base(), 1234.0, f64::NEG_INFINITY, Act::Idle, 4, true, None, 0.0, 0.0, [1.0, 2.0], 0.0, 17, 4),
        (
            BossView { mv: Some(walk), ..base() },
            1000.0,
            f64::NEG_INFINITY,
            Act::Walk,
            6,
            true,
            None,
            0.0,
            0.0,
            [3.2, 0.0],
            0.0,
            2,
            1,
        ),
        (
            BossView { atk: atk("cleave", 5000.0, &t3), ..base() },
            4500.0,
            f64::NEG_INFINITY,
            Act::Windup,
            1,
            false,
            Some("cleave"),
            0.6428571428571429,
            0.0,
            [1.0, 2.0],
            0.0,
            7,
            1,
        ),
        (
            BossView { atk: atk("hellfire", 5000.0, &[[1.0, 1.0], [2.0, 2.0]]), ..base() },
            4500.0,
            f64::NEG_INFINITY,
            Act::Windup,
            1,
            false,
            Some("hellfire"),
            0.75,
            0.0,
            [1.0, 2.0],
            0.0,
            7,
            1,
        ),
        (
            BossView { atk: atk("cleave", 5000.0, &t3), ..base() },
            5150.0,
            f64::NEG_INFINITY,
            Act::Strike,
            3,
            false,
            Some("cleave"),
            1.0,
            0.0,
            [1.0, 2.0],
            0.0,
            7,
            3,
        ),
        (
            BossView { atk: atk("slam", 5000.0, &t3), ..base() },
            5500.0,
            f64::NEG_INFINITY,
            Act::Spent,
            4,
            false,
            Some("slam"),
            1.0,
            0.0,
            [1.0, 2.0],
            0.0,
            7,
            4,
        ),
        (
            BossView { atk: atk("charge", 5000.0, &[[0.0, 10.0]]), ..base() },
            5300.0,
            f64::NEG_INFINITY,
            Act::Run,
            4,
            true,
            Some("charge"),
            1.0,
            0.0,
            [0.0, 3.333333333333333],
            0.0,
            2,
            4,
        ),
        (
            BossView { atk: atk("leap", 5000.0, &[[6.0, 4.0]]), ..base() },
            4700.0,
            f64::NEG_INFINITY,
            Act::Run,
            4,
            true,
            Some("leap"),
            0.8,
            0.0,
            [3.230769230769231, 2.1538461538461537],
            3.181065088757397,
            2,
            4,
        ),
        (
            BossView { fell: Some(1000.0), ..base() },
            2800.0,
            f64::NEG_INFINITY,
            Act::Fall,
            4,
            false,
            None,
            0.75,
            0.5,
            [1.0, 2.0],
            0.0,
            12,
            4,
        ),
        (
            BossView { stun_until: Some(9000.0), stun_at: Some(1000.0), ..base() },
            2500.0,
            f64::NEG_INFINITY,
            Act::Stunned,
            4,
            true,
            None,
            0.0,
            0.0,
            [1.0, 2.0],
            0.0,
            12,
            4,
        ),
        (base(), 1300.0, 1000.0, Act::Flinch, 1, false, None, 0.0, 0.0, [1.0, 2.0], 0.0, 12, 1),
    ];
    for (i, (s, now, hurt, act, frame, looping, key, t, sink, place, hop, rec, fr)) in cases.into_iter().enumerate() {
        let a = boss_act(&s, now, hurt);
        assert_eq!((a.act, a.frame, a.looping, a.atk), (act, frame, looping, key), "case {i}");
        assert!(close(a.t, t) && close(a.sink, sink), "case {i}: t {} sink {}", a.t, a.sink);
        let p = boss_place(&s, now);
        assert!(close(p[0], place[0]) && close(p[1], place[1]), "case {i}: place {p:?}");
        assert!(close(boss_hop(&s, now), hop), "case {i}: hop");
        let f = boss_frame(&a, s.yaw, [3.0, 0.0, 4.0], Some([10.0, 1.6, -2.0]), |_| 5);
        assert_eq!((f.record, f.frame, f.flip), (rec, fr, true), "case {i}");
    }
}

#[test]
fn glows_match_the_js() {
    let p = profile_of(None, None, false);
    let t3 = [[0.0, 3.0]];
    let after = 5000.0 + attack("cleave").active.max(1.0) + 100.0;
    let cases: Vec<(BossView, f64, [f64; 5])> = vec![
        (base(), 1234.0, [3.08, 7.0, 0.405, 0.144, 0.045]),
        (
            BossView { atk: atk("cleave", 5000.0, &t3), ..base() },
            4500.0,
            [3.08, 12.0, 0.8665816326530612, 0.25997448979591836, 0.10398979591836734],
        ),
        (BossView { atk: atk("slam", 5000.0, &t3), ..base() }, 5100.0, [0.6, 18.0, 2.4, 1.248, 0.24]),
        (
            BossView { atk: atk("cleave", 5000.0, &t3), ..base() },
            after,
            [0.6, 18.0, 1.7142857142857142, 0.5142857142857142, 0.20571428571428568],
        ),
        (BossView { atk: atk("hellfire", 5000.0, &t3), ..base() }, 5050.0, [3.08, 7.0, 0.405, 0.144, 0.045]),
        (
            BossView { shield_until: 9000.0, ..base() },
            1234.0,
            [3.08, 12.0, 1.1731808653691145, 1.0089355442174384, 0.5865904326845572],
        ),
        (
            BossView { stun_until: Some(9000.0), stun_at: Some(0.0), ..base() },
            1234.0,
            [3.08, 12.0, 0.4944512644262045, 0.5582514275779729, 0.7975020393971041],
        ),
        (
            BossView { open_until: Some(3000.0), ..base() },
            2300.0,
            [3.08, 18.0, 2.1197302994931886, 0.7536818842642449, 0.23552558883257652],
        ),
        (
            BossView { hp: 5.0, ..base() },
            1234.0,
            [3.08, 7.0, 0.40343566413979, 0.14344379169414753, 0.04482618490442111],
        ),
        (
            BossView { fell: Some(1000.0), ..base() },
            2000.0,
            [3.08, 18.0, 1.155, 0.4106666666666666, 0.12833333333333333],
        ),
    ];
    for (i, (s, now, want)) in cases.into_iter().enumerate() {
        let g = boss_glow(&s, now, &p).unwrap();
        let got = [g.pos[1], g.range, g.color[0], g.color[1], g.color[2]];
        assert!(close(f64::from(g.pos[0]), 26.6) && close(f64::from(g.pos[2]), 27.6), "case {i}");
        for k in 0..5 {
            assert!((f64::from(got[k]) - want[k]).abs() < 1e-5, "case {i} [{k}]: {got:?} vs {want:?}");
        }
    }
    let rime = profile_of(Some(&["rime"]), None, false);
    let g = boss_glow(&BossView { atk: atk("hellfire", 5000.0, &t3), ..base() }, 4000.0, &rime).unwrap();
    assert_eq!(g.range, 12.0);
    assert!((f64::from(g.color[2]) - 0.6625).abs() < 1e-6 && (f64::from(g.color[0]) - 0.33125).abs() < 1e-6);
    assert!(boss_glow(&BossView { fell: Some(0.0), ..base() }, 2400.0, &p).is_none());
    assert!(boss_glow(&BossView { day: None, ..base() }, 0.0, &p).is_none());
}

#[test]
fn cues_names_flashes_match_the_js() {
    let cue = |k: CueKind, a: &str, md: Option<&[&str]>| boss_cue(k, attack(a), &profile_of(md, None, false)).unwrap();
    assert_eq!(
        cue(CueKind::Windup, "hellfire", Some(&["rime"])),
        Cue { sound: Sound::Id(353), pitch: 0.8, volume: 1.3, reach: 60.0, at: CueAt::Him }
    );
    let m = cue(CueKind::Land, "meteor", Some(&["storm"]));
    assert_eq!((m.sound, m.volume, m.reach, m.at), (Sound::Clip(350), 2.0, 80.0, CueAt::Targets));
    assert!(close(m.pitch, 0.7071428571428573));
    let v = cue(CueKind::Land, "hellfire", Some(&["venom"]));
    assert_eq!(v.sound, Sound::Id(350));
    assert!(close(v.pitch, 0.6428571428571429));
    assert_eq!(
        cue(CueKind::Release, "cleave", None),
        Cue { sound: Sound::Clip(105), pitch: 0.45, volume: 1.5, reach: 40.0, at: CueAt::Him }
    );
    assert_eq!(cue(CueKind::Land, "wrath", Some(&["rime"])).sound, Sound::Clip(420));
    assert_eq!(half_name(1, Some("storm"), "Valkynaz  Ruhn "), "Ruhn's Storm");
    assert_eq!(half_name(0, Some("burning"), ""), "Ruhn's Blade");
    assert_eq!(half_name(1, Some("burning"), "X"), "X's Flame");
    assert!(close(gate_hit_flash(1000.0, f64::NEG_INFINITY, 1100.0), 0.7727272727272727));
    assert!(close(gate_hit_flash(f64::NEG_INFINITY, 1000.0, 1200.0), 0.15454545454545454));
    assert_eq!(gate_hit_flash(1000.0, 1000.0, 1500.0), 0.0);
    assert!((sputter(1234.0) - 0.996137442320469).abs() < 1e-9);
    assert!((sputter(99999.0) - 0.9576939254649914).abs() < 1e-9);
    assert_eq!(flame_look_of(Some("rime")).mobile, 38);
    assert_eq!(GateFlame::archive_of(Some("burning")), Some(290));
}

#[test]
fn telegraph_shapes_match_the_js() {
    let p = profile_of(None, None, false);
    let mark_at = |k: usize| if k == 0 { Some([5.0, 5.0]) } else { None };
    let shape = |k: &str, tg: &[[f64; 2]], now: f64| {
        telegraph_shape(atk(k, 5000.0, tg).as_ref(), 1.0, now, &p, &mark_at).unwrap()
    };
    let c = shape("cleave", &[[0.0, 3.0]], 4500.0);
    assert_eq!((c.kind, c.r, c.body, c.end, c.court, c.style, c.flash), (kind::CONE, 9.0, 1.8, [0.0, 3.0], 0, 0, 0.0));
    assert!(close(c.half_arc, 0.9599310885968813) && close(c.t, 0.6428571428571429));
    assert!(close(c.since, 0.9) && close(c.span, 1.4) && c.after == -1.0 && c.color == [1.0, 0.3, 0.12]);
    let h = shape("hellfire", &[[1.0, 1.0], [2.0, 2.0]], 5100.0);
    assert_eq!(
        (h.kind, h.r, h.points.clone(), h.style, h.flash),
        (kind::DISCS, 3.5, vec![[5.0, 5.0], [2.0, 2.0]], 1, 1.0)
    );
    assert!(close(h.since, 2.1) && close(h.after, 0.1) && h.end == [1.0, 1.0]);
    let t = shape("chains", &[[20.0, 3.0]], 4800.0);
    assert_eq!(
        (t.kind, t.r, t.end, t.half_w, t.pool, t.color),
        (kind::LANE, 16.0, [5.0, 5.0], 0.35, pool::PATH, [1.0, 0.34, 0.1])
    );
    let w = shape("wheel", &[[0.0, 3.0]], 5400.0);
    assert_eq!((w.kind, w.r, w.half_w, w.n, w.flash, w.after), (kind::SPOKES, 16.0, 1.75, 2.0, 0.0, -1.0));
    assert!(close(w.yaw, 0.44399999999999995) && close(w.since, 2.6));
    let ch = shape("charge", &[[0.0, 10.0]], 4900.0);
    assert_eq!((ch.kind, ch.half_w, ch.end), (kind::LANE, 1.8, [0.0, 10.0]));
    assert!(close(ch.run_s, 0.9) && close(ch.t, 0.9166666666666666));
    let u = shape("unmake", &[[2.0, 1.0]], 4900.0);
    assert_eq!(
        (u.kind, u.origin, u.r, u.body, u.n, u.points.clone()),
        (kind::WEDGES, [2.0, 1.0], 25.0, 0.0, 4.0, vec![[2.0, 1.0]])
    );
    assert!(close(u.half_arc, std::f64::consts::FRAC_PI_8));
    let m = mark_shape([1.0, 2.0], 0.4, [1.0, 0.0, 0.0], 2.5);
    assert!(close(m.r, 2.8499999999999996) && m.kind == kind::MARK && m.r1 == 1.6 && m.half_w == 0.85);
}

#[test]
fn the_flame_hears_says_and_marks_as_the_js() {
    let sd = Sunder {
        fl: FlameBody { atk: atk("hellfire", 5000.0, &[[1.0, 1.0]]), ..Default::default() },
        h: [50.0, 60.0],
        m: 100.0,
        kn: [4000.0, 0.0],
        rj: 0.0,
    };
    let s = CourtState {
        boss: BossView { day: Some(1.0), x: 5.0, z: 5.0, phase: 2.0, hp: 50.0, max: 100.0, ..Default::default() },
        sd: Some(sd),
        wrath: None,
        md: Some(vec!["rime".into()]),
    };
    let mut f = GateFlame::new();
    let feet = Some([26.6, 0.0, 26.6]);
    let mut events = Vec::new();
    for t in [4000.0, 4700.0, 5000.0, 5100.0] {
        events.extend(f.frame(&s, t, feet, None, "Valkynaz Ruhn", &|_| None, None));
    }
    let says: Vec<_> =
        events.iter().filter_map(|e| if let FlameEvent::Say(t) = e { Some(t.as_str()) } else { None }).collect();
    assert_eq!(says, ["Ruhn's Blade kneels! Bring the other half down!"]);
    let sounds: Vec<_> =
        events.iter().filter_map(|e| if let FlameEvent::Sound(c) = e { Some(*c) } else { None }).collect();
    assert_eq!(sounds.len(), 3);
    assert_eq!((sounds[0].sound, sounds[0].pitch), (Sound::Id(353), 0.8));
    assert_eq!((sounds[1].sound, sounds[1].pitch, sounds[1].at), (Sound::Id(353), 1.1, CueAt::Targets));
    assert!(close(sounds[2].pitch, 0.7071428571428573));
    let lays: Vec<_> =
        events.iter().filter_map(|e| if let FlameEvent::Lay(p) = e { Some(p.len()) } else { None }).collect();
    assert_eq!(lays, [1]);
    assert!(f.target().is_some_and(|t| t.i == -1 && t.m == 100.0));
    let shapes = f.shapes();
    let m = shapes[0];
    assert!(close(m.r, 1.7) && close(m.body, 1.35) && m.color == [0.34, 0.6, 0.95] && m.court == 0);
    assert_eq!((shapes[1].kind, shapes[1].t, shapes[1].flash), (kind::DISCS, 1.0, 1.0));
    // No art: no sprite and no glow, as the JS's unloaded body.
    assert!(f.sprite().is_none() && f.light(&s, 5100.0).is_none());
    // With art: a sprite of its Atronach at its half's size.
    let art = FlameArt { frame_count: &|_| 5, size: &|_| [2.0, 3.0] };
    f.frame(&s, 5200.0, feet, Some([30.0, 1.6, 20.0]), "Valkynaz Ruhn", &|_| None, Some(&art));
    let sp = f.sprite().unwrap();
    assert_eq!(sp.archive, 293);
    assert!(close(sp.w, 2.0 * 3.0 * 0.75) && close(sp.h, 3.0 * 3.0 * 0.75));
    assert!(f.light(&s, 5200.0).is_some());
    // A blow from its court goes; from outside it, or under its ward, it does not.
    assert_eq!(f.hit(&s, 12.4, 0, 5200.0, feet, false), Some(FlameBlow { d: 12.0, r: 0, b: 1 }));
    assert_eq!(f.hit(&s, 12.4, 0, 5200.0, Some([200.0, 0.0, 200.0]), false), None);
    assert_eq!(f.hit(&s, 0.4, 0, 5200.0, feet, false), None);
    assert_eq!(f.hit(&s, 12.0, 0, 5200.0, feet, true), None);
}
