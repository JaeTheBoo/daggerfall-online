//! The ketch's, the gate's and the Shattered Hour's display side (dfo_hosts::{ketch, gate, sd}) against the JS
//! (conformance/assets/scb_arena.mjs): the deck's cage and carried glows, the halos, the shaft's gates, the frame
//! look, the lid and roof, the sky's pose and the lift ride, the constructs' acts, the client's presses, the gate's
//! placement, opening and stone, his host's lines and looks, a night's mobiles, the Captive, the pillar's hands, the
//! lamps' dimming, the veil's pick and the hanging clocks. Paths through sin, cos and atan2 compare to 1e-9; the rest
//! bit for bit. Skips when the fixture is missing.

use dfo_events::gate::brain::{AtkWord, Captive};
use dfo_events::gate::law::gate_times;
use dfo_hosts::gate::captive::{captive_chains, captive_shown, CourtView, CAPTIVE_AT};
use dfo_hosts::gate::host::{host_look_of, wave_line};
use dfo_hosts::gate::pool::{fire_box, gate_local, gate_placement, in_gate_root, opening_half_width, Place, Standing};
use dfo_hosts::gate::sprite_warm::night_mobiles;
use dfo_hosts::ketch::client::*;
use dfo_hosts::ketch::deck::*;
use dfo_hosts::ketch::fight::{kt_body_act, kt_floor_of, kt_look, Blow};
use dfo_hosts::ketch::sky::{ketch_sky_matrix, ketch_sky_pose, KetchSky};
use dfo_hosts::sd::arena_watch::{hand_toward, sd_lamp_dim_at, DimView};
use dfo_hosts::sd::hang::hang_now;
use dfo_hosts::sd::through::{sd_through_nearer, sd_veil_model_of};
use dfo_scene::gate::model::ARCH_PROFILE_N;
use dfo_scene::ketch::atmos::Zone;
use dfo_scene::sd::pillar::sd_pillar_dials;
use serde_json::Value;

fn fixture() -> Option<Value> {
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/assets/scb_arena.json");
    match std::fs::read_to_string(p) {
        Ok(s) => Some(serde_json::from_str(&s).unwrap()),
        Err(_) => {
            eprintln!("skip: no {p} (node conformance/run-part.mjs scb_arena)");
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
fn o3(v: &Value) -> Option<[f64; 3]> {
    (!v.is_null()).then(|| v3(v))
}
fn close(a: f64, b: f64, what: &str) {
    assert!(a == b || (a - b).abs() <= 1e-9 * b.abs().max(1.0), "{what}: {a} != {b}");
}
fn close_all(a: &[f64], b: &Value, what: &str) {
    let b = b.as_array().unwrap_or_else(|| panic!("{what}: {b}"));
    assert_eq!(a.len(), b.len(), "{what}");
    for (i, (x, y)) in a.iter().zip(b).enumerate() {
        close(*x, f(y), &format!("{what}[{i}]"));
    }
}
fn ints(v: &Value) -> Vec<i64> {
    v.as_array().map_or(Vec::new(), |a| a.iter().map(|x| x.as_i64().unwrap()).collect())
}
fn rows<const N: usize>(v: &Value) -> Vec<[f64; N]> {
    rows_or(v, 0.0)
}
fn rows_or<const N: usize>(v: &Value, missing: f64) -> Vec<[f64; N]> {
    v.as_array()
        .map_or(Vec::new(), |a| a.iter().map(|r| std::array::from_fn(|i| r.get(i).map_or(missing, f))).collect())
}

fn deck_state(v: &Value) -> Option<DeckState> {
    if v.is_null() {
        return None;
    }
    let cl = &v["cl"];
    let ws = &v["ws"];
    Some(DeckState {
        sg: v["sg"].as_i64().unwrap(),
        cl: (!cl.is_null()).then(|| Cells {
            cr: ints(&cl["cr"]),
            br: ints(&cl["br"]),
            sk: ints(&cl["sk"]),
            lo: rows(&cl["lo"]),
            bk: cl["bk"].as_f64().unwrap_or(0.0),
            nd: cl["nd"].as_f64().unwrap_or(0.0),
        }),
        ws: (!ws.is_null()).then(|| WardenView {
            ph: ws["ph"].as_i64().unwrap(),
            sec: rows(&ws["sec"]),
            rs: ints(&ws["rs"]),
            ward: ws["ward"].as_bool().unwrap_or(false),
            fk: (!ws["fk"].is_null()).then(|| rows_or(&ws["fk"]["c"], 1.0)),
        }),
    })
}

#[test]
fn ketch_deck_matches_js() {
    let Some(j) = fixture() else { return };
    let d = &j["deck"];
    let mut deck = KetchDeck::new(d["arcFrames"].as_u64().unwrap() as usize);
    for (i, fr) in d["frames"].as_array().unwrap().iter().enumerate() {
        let what = format!("deck frame {i}");
        let state = deck_state(&fr["v"]);
        let p = deck.pose(state.as_ref(), f(&fr["t"]), f(&fr["now"]), &rows::<3>(&fr["carried"]));
        close(p.cage_y, f(&fr["cageY"]), &format!("{what} cageY"));
        let glows = fr["glows"].as_array().unwrap();
        let mine: Vec<&Light> = p.glows.iter().filter(|l| l.carried).collect();
        assert_eq!(mine.len(), glows.len(), "{what} glows");
        for (k, (a, b)) in mine.iter().zip(glows).enumerate() {
            close_all(&a.at, &b["at"], &format!("{what} glow {k} at"));
            close(a.range, f(&b["range"]), &format!("{what} glow {k} range"));
            close_all(&a.color, &b["color"], &format!("{what} glow {k} color"));
        }
    }
}

#[test]
fn ketch_deck_pure_matches_js() {
    let Some(j) = fixture() else { return };
    let d = &j["deckPure"];
    let lights: Vec<Light> = d["lights"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| Light {
            at: [f(&l["x"]), f(&l["y"]), f(&l["z"])],
            range: f(&l["range"]),
            color: v3(&l["color"]),
            carried: l["carried"].as_bool().unwrap_or(false),
            zone: match l["zone"].as_str() {
                Some("deck") => Some("deck"),
                Some("below") => Some("below"),
                Some("cabin") => Some("cabin"),
                _ => None,
            },
        })
        .collect();
    let halos = ketch_halos(&lights);
    let want = d["halos"].as_array().unwrap();
    assert_eq!(halos.len(), want.len());
    for (i, (h, w)) in halos.iter().zip(want).enumerate() {
        close_all(&h.at, &w["at"], &format!("halo {i} at"));
        close(h.size, f(&w["size"]), &format!("halo {i} size"));
        close_all(&h.color, &w["color"], &format!("halo {i} color"));
    }
    for g in d["gates"].as_array().unwrap() {
        let (hold, top) = ketch_shaft_gates(f(&g["y"]), g["runs"].as_bool().unwrap());
        assert_eq!((hold, top), (g["out"]["hold"].as_bool().unwrap(), g["out"]["top"].as_bool().unwrap()), "{g}");
    }
    for c in d["looks"].as_array().unwrap() {
        let moon = (!c["moon"].is_null()).then(|| Moon { dir: v3(&c["moon"]["dir"]), scale: f(&c["moon"]["scale"]) });
        let l = ketch_frame_look(o3(&c["eye"]), f(&c["minute"]), c["lane"].as_bool().unwrap(), moon);
        let o = &c["out"];
        let what = format!("look {} {} {} {}", c["eye"], c["minute"], c["lane"], c["moon"]);
        close_all(&l.light.ambient, &o["ambient"], &format!("{what} ambient"));
        close_all(&l.light.tri_sky, &o["triSky"], &format!("{what} triSky"));
        close_all(&l.light.tri_equator, &o["triEq"], &format!("{what} triEq"));
        close_all(&l.light.tri_ground, &o["triGround"], &format!("{what} triGround"));
        close_all(&l.light.sun_color, &o["sunColor"], &format!("{what} sunColor"));
        close(l.light.sun_scale, f(&o["sunScale"]), &format!("{what} sunScale"));
        close(l.light.key_scale, f(&o["keyScale"]), &format!("{what} keyScale"));
        if let Some(k) = l.key_dir {
            close_all(&k, &o["keyDir"], &format!("{what} keyDir"));
        }
        close_all(&l.light.fog_color, &o["fogColor"], &format!("{what} fogColor"));
        close(l.light.fog_density, f(&o["fogDensity"]), &format!("{what} fogDensity"));
        close(l.light.lamps, f(&o["lamps"]), &format!("{what} lamps"));
        close_all(&l.clear, &o["clear"], &format!("{what} clear"));
        assert_eq!(l.below, o["below"].as_bool().unwrap(), "{what} below");
        let zone = match l.zone {
            Zone::Deck => "deck",
            Zone::Below => "below",
            Zone::Cabin => "cabin",
        };
        assert_eq!(zone, o["zone"].as_str().unwrap(), "{what} zone");
    }
    for c in d["foot"].as_array().unwrap() {
        close_all(&ketch_sky_foot(f(&c["m"])), &c["out"], "sky foot");
    }
    for c in d["pts"].as_array().unwrap() {
        let p = v3(&c["p"]);
        assert_eq!(ketch_on_lid(p[0], p[1], p[2]), c["lid"].as_bool().unwrap(), "lid {p:?}");
        assert_eq!(ketch_on_roof(p[0], p[1], p[2]), c["roof"].as_bool().unwrap(), "roof {p:?}");
    }
    close(kt_far_m(), f(&d["farM"]), "farM");
}

#[test]
fn ketch_sky_matches_js() {
    let Some(j) = fixture() else { return };
    let s = &j["sky"];
    for c in s["poses"].as_array().unwrap() {
        let what = format!("sky pose {} {}", c["now"], c["theatre"]);
        let p = ketch_sky_pose(f(&c["now"]), f(&c["theatre"]));
        let o = &c["out"];
        assert_eq!(p.is_some(), !o.is_null(), "{what}");
        let Some(p) = p else { continue };
        assert_eq!(p.phase, o["phase"].as_str().unwrap(), "{what} phase");
        close(p.dx, f(&o["dx"]), &format!("{what} dx"));
        close(p.dy, f(&o["dy"]), &format!("{what} dy"));
        close(p.dz, f(&o["dz"]), &format!("{what} dz"));
        close(p.yaw, f(&o["yaw"]), &format!("{what} yaw"));
        close(p.lift, f(&o["lift"]), &format!("{what} lift"));
        assert_eq!(p.moving, o["moving"].as_bool().unwrap(), "{what} moving");
        close(p.v.n, f(&o["n"]), &format!("{what} n"));
        close_all(&ketch_sky_matrix([100.0, 50.0, -30.0], &p), &c["m"], &format!("{what} matrix"));
    }
    let city = [f(&s["city"][0]), f(&s["city"][1])];
    let mut sky = KetchSky::new(0.0);
    let mut said = Vec::new();
    let mut boards = Vec::new();
    for (i, r) in s["ride"].as_array().unwrap().iter().enumerate() {
        let now = f(&r["now"]);
        let fr = sky.frame(now, Some(city), |_, _| 12.5, 3.0, o3(&r["feet"]), true);
        for t in fr.say {
            said.push((now, t));
        }
        if fr.board.is_some() {
            boards.push(now);
        }
        let pl = &r["place"];
        let what = format!("ride {i}");
        assert_eq!(fr.place.is_some(), !pl.is_null(), "{what}");
        if let Some(p) = fr.place {
            close_all(&p.lift, &pl["lift"], &format!("{what} lift"));
            close(p.deck, f(&pl["deck"]), &format!("{what} deck"));
            close(p.ground, f(&pl["ground"]), &format!("{what} ground"));
            close(p.let_out, f(&pl["let"]), &format!("{what} let"));
            assert_eq!(p.still, pl["still"].as_bool().unwrap(), "{what} still");
        }
    }
    let want: Vec<(f64, String)> =
        s["said"].as_array().unwrap().iter().map(|x| (f(&x[0]), x[1].as_str().unwrap().to_string())).collect();
    assert_eq!(said, want, "said");
    let want_b: Vec<f64> = s["board"].as_array().unwrap().iter().map(f).collect();
    assert_eq!(boards, want_b, "board");
}

#[test]
fn ketch_fight_matches_js() {
    let Some(j) = fixture() else { return };
    let fi = &j["fight"];
    for c in fi["acts"].as_array().unwrap() {
        let what = format!("act {} {} {}", c["B"], c["now"], c["mobile"]);
        let blow = (!c["blow"].is_null()).then(|| Blow { at: f(&c["blow"]["at"]), wu: f(&c["blow"]["wu"]) });
        let look = c["look"].as_str().and_then(kt_look);
        let a = kt_body_act(&c["B"], f(&c["now"]), c["mobile"].as_u64().unwrap() as u16, blow, look);
        let o = &c["out"];
        assert_eq!(a.act.act, o["act"].as_str().unwrap(), "{what} act");
        close(a.act.frame, f(&o["frame"]), &format!("{what} frame"));
        assert_eq!(a.act.looped, o["loop"].as_bool().unwrap(), "{what} loop");
        close(a.lift, f(&o["lift"]), &format!("{what} lift"));
        assert_eq!(a.act.k, o["k"].as_f64(), "{what} k");
        assert_eq!(a.act.anims.first().map(|x| f64::from(x.record)), o["rec0"].as_f64(), "{what} rec0");
    }
    for c in fi["floors"].as_array().unwrap() {
        assert_eq!(kt_floor_of(f(&c["y"]), f(&c["z"])), c["out"].as_str().unwrap(), "floor {c}");
    }
}

#[test]
fn ketch_client_matches_js() {
    let Some(j) = fixture() else { return };
    let c = &j["client"];
    let cl = serde_json::json!({ "lo": [[4, 1, -12, 80], [9, -3, 0, 40]] });
    for s in c["spots"].as_array().unwrap() {
        let got = ketch_press_spot(s["k"].as_str().unwrap(), Some(&cl));
        let want = (!s["out"].is_null()).then(|| [f(&s["out"][0]), f(&s["out"][1])]);
        assert_eq!(got, want, "spot {}", s["k"]);
    }
    for s in c["far"].as_array().unwrap() {
        assert_eq!(
            ketch_press_far(s["k"].as_str().unwrap(), Some(&cl), o3(&s["feet"])),
            s["out"].as_bool().unwrap(),
            "far {s}"
        );
    }
    for s in c["kept"].as_array().unwrap() {
        let at = (f(&s["at"]["n"]), s["at"]["owner"].as_str().unwrap());
        let got = ketch_ship_kept(&s["w"], s["mine"].as_str(), Some(at), s["party"].as_str());
        let o = &s["out"];
        match got {
            None => assert!(o.is_null(), "kept {s}"),
            Some(k) => {
                assert_eq!(k.n, f(&o["n"]), "kept n");
                assert_eq!(k.a, o["a"].as_str().unwrap());
                assert_eq!(k.o, o["o"].as_str().unwrap());
                assert_eq!(k.p.as_deref(), o["p"].as_str());
            }
        }
    }
    for s in c["choice"].as_array().unwrap() {
        let kept = (!s["kept"].is_null()).then(|| Kept {
            n: f(&s["kept"]["n"]),
            a: s["kept"]["a"].as_str().unwrap().into(),
            o: s["kept"]["o"].as_str().unwrap().into(),
            p: s["kept"]["p"].as_str().map(Into::into),
        });
        let got = ketch_ship_choice(
            f(&s["n"]),
            s["mine"].as_str().unwrap(),
            s["leader"].as_str(),
            kept.as_ref(),
            s["party"].as_str(),
        );
        let o = &s["out"];
        let want = if let Some(x) = o["owner"].as_str() {
            ShipAsk::Owner(x.into())
        } else {
            ShipAsk::Captain(o["captain"].as_str().unwrap().into())
        };
        assert_eq!(got, want, "choice {s}");
    }
    for s in c["unheard"].as_array().unwrap() {
        assert_eq!(ketch_ship_unheard(s["n"].as_f64(), f(&s["s"])), s["out"].as_bool().unwrap(), "unheard {s}");
    }
    close(KT_PRESS_REACH, f(&c["reach"]), "reach");
}

fn place_of(v: &Value) -> Place {
    Place {
        day: f(&v["day"]),
        phase: match v["phase"].as_str().unwrap() {
            "rising" => "rising",
            "open" => "open",
            "sealed" => "sealed",
            "collapsing" => "collapsing",
            p => panic!("phase {p}"),
        },
        origin: v3(&v["origin"]),
        ground: f(&v["ground"]),
        yaw: f(&v["yaw"]),
        fade: f(&v["fade"]),
        risen: v["risen"].as_bool().unwrap(),
        coarse: v["coarse"].as_bool().unwrap(),
    }
}
fn same_place(p: &Place, w: &Value, what: &str) {
    assert_eq!(p.phase, w["phase"].as_str().unwrap(), "{what} phase");
    close(p.day, f(&w["day"]), what);
    close_all(&p.origin, &w["origin"], &format!("{what} origin"));
    close(p.ground, f(&w["ground"]), &format!("{what} ground"));
    close(p.yaw, f(&w["yaw"]), &format!("{what} yaw"));
    close(p.fade, f(&w["fade"]), &format!("{what} fade"));
    assert_eq!((p.risen, p.coarse), (w["risen"].as_bool().unwrap(), w["coarse"].as_bool().unwrap()), "{what}");
}

#[test]
fn gate_matches_js() {
    let Some(j) = fixture() else { return };
    let g = &j["gate"];
    let day = 20_000.0;
    let t = gate_times(day);
    let tr = |px: f64, py: f64| [px * 100.0, 0.0, py * 100.0];
    let h_at = |x: f64, z: f64| if x > 1e9 { f64::NAN } else { 5.0 + (x * 0.01).sin() * 3.0 + z * 0.001 };
    let base = Standing { day, px: 10.0, py: 20.0, spot: [12.5, 40.25], t, fell_at: None };
    for c in g["places"].as_array().unwrap() {
        let s = Standing { fell_at: c["fell"].as_f64(), ..base.clone() };
        let got = gate_placement(&s, tr, h_at, f(&c["now"]), None);
        let what = format!("place {} {}", c["now"], c["fell"]);
        assert_eq!(got.is_some(), !c["out"].is_null(), "{what}");
        if let Some(p) = got {
            same_place(&p, &c["out"], &what);
        }
    }
    let ground7 = |_: f64, _: f64, _: f64, _: f64| 7.0;
    let coarse =
        gate_placement(&Standing { px: 1e8, ..base.clone() }, tr, h_at, t.open_at + 5.0, Some(&ground7)).unwrap();
    same_place(&coarse, &g["coarse"], "coarse");
    let profile: [f32; ARCH_PROFILE_N] = std::array::from_fn(|i| f(&g["profile"][i]) as f32);
    for c in g["widths"].as_array().unwrap() {
        close(opening_half_width(&profile, f(&c["y"])), f(&c["out"]), &format!("width {}", c["y"]));
    }
    let place = place_of(&g["place"]);
    let (min, max) = fire_box(&place, &profile, None);
    close_all(&min, &g["box"]["min"], "box min");
    close_all(&max, &g["box"]["max"], "box max");
    for c in g["local"].as_array().unwrap() {
        let p = v3(&c["p"]);
        close_all(&gate_local(&place, p), &c["l"], &format!("local {p:?}"));
        assert_eq!(in_gate_root(&place, p), c["root"].as_bool().unwrap(), "root {p:?}");
    }
    for c in g["waves"].as_array().unwrap() {
        let got = wave_line(c["vg"].as_f64(), c["k"].as_i64().unwrap(), "Imps");
        assert_eq!(got.as_deref(), c["out"].as_str(), "wave {c}");
    }
    for c in g["looks"].as_array().unwrap() {
        let l = host_look_of(c["k"].as_i64().unwrap(), c["a"].as_str().unwrap());
        let o = &c["out"];
        let what = format!("look {} {}", c["k"], c["a"]);
        assert_eq!(f64::from(l.mobile), f(&o["mobile"]), "{what}");
        assert_eq!((l.name, l.plural), (o["name"].as_str().unwrap(), o["plural"].as_str().unwrap()), "{what}");
        assert_eq!((l.hover, l.scale), (f(&o["hover"]), f(&o["scale"])), "{what}");
        assert_eq!(l.winged, o["winged"].as_bool().unwrap(), "{what}");
    }
    for c in g["nights"].as_array().unwrap() {
        let got = if c["none"].as_bool() == Some(true) {
            night_mobiles(false, "burning", false, &[])
        } else {
            let pt: Vec<&str> = c["pt"].as_array().unwrap().iter().map(|x| x.as_str().unwrap()).collect();
            night_mobiles(true, c["a"].as_str().unwrap(), c["legion"].as_bool().unwrap(), &pt)
        };
        let want: Vec<u16> = c["out"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as u16).collect();
        assert_eq!(got, want, "night {c}");
    }
    for c in g["captive"].as_array().unwrap() {
        let cp = (!c["cp"].is_null()).then(|| Captive {
            at: f(&c["cp"]["at"]),
            n: f(&c["cp"]["n"]),
            f: f(&c["cp"]["f"]),
            w: f(&c["cp"]["w"]),
            s: f(&c["cp"]["s"]),
        });
        let atk = (!c["atk"].is_null()).then(|| AtkWord {
            i: f(&c["atk"]["i"]),
            a: f(&c["atk"]["a"]),
            at: f(&c["atk"]["at"]),
            x: 0.0,
            z: 0.0,
            yw: 0.0,
            tg: Vec::new(),
            pk: None,
        });
        let view = CourtView { cp: cp.as_ref(), atk: atk.as_ref(), ended: c["ended"].as_bool().unwrap() };
        let now = f(&c["now"]);
        let what = format!("captive {} {} {} {now}", c["cp"], c["atk"], c["ended"]);
        assert_eq!(captive_shown(&view, now), c["shown"].as_bool().unwrap(), "{what}");
        // the state's gaolers (lg.ads of kind 7), as the court hands them in
        let chains = captive_chains(&view, now, &[[60.0, -5.0], [75.0, -15.0]], 4);
        let want = c["chains"].as_array().unwrap();
        assert_eq!(chains.len(), want.len(), "{what} chains");
        for (ch, w) in chains.iter().zip(want) {
            close_all(&ch.origin, &w["origin"], &format!("{what} origin"));
            close_all(&ch.end, &w["end"], &format!("{what} end"));
            close(ch.since, f(&w["since"]), &format!("{what} since"));
        }
    }
    let _ = CAPTIVE_AT;
    close(dfo_hosts::gate::captive::captive_yaw(), f(&g["yaw"]), "captive yaw");
}

#[test]
fn shattered_hour_matches_js() {
    let Some(j) = fixture() else { return };
    let s = &j["sd"];
    let dials = sd_pillar_dials();
    for c in s["toward"].as_array().unwrap() {
        let d = &dials[c["i"].as_u64().unwrap() as usize];
        close(hand_toward(d, v3(&c["p"])), f(&c["out"]), &format!("toward {c}"));
    }
    const RESET: f64 = 4.0;
    let views: [Option<DimView>; 6] = [
        None,
        Some(DimView::default()),
        Some(DimView { fighting: true, atk: Some((RESET, 20000.0)), ..Default::default() }),
        Some(DimView { fighting: true, atk: Some((0.0, 20000.0)), ..Default::default() }),
        Some(DimView { fighting: true, lost: true, atk: Some((RESET, 20000.0)), ..Default::default() }),
        Some(DimView {
            fighting: true,
            su: 30000.0,
            stun_at: 19000.0,
            atk: Some((RESET, 20000.0)),
            ..Default::default()
        }),
    ];
    for c in s["dim"].as_array().unwrap() {
        let v = &views[c["si"].as_u64().unwrap() as usize];
        close(sd_lamp_dim_at(v.as_ref(), f(&c["t"])), f(&c["out"]), &format!("dim {c}"));
    }
    let m = |x: f64| {
        let mut a = [0.0; 16];
        a[12] = x;
        a
    };
    let (a, b) = (m(0.0), m(10.0));
    for c in s["veil"].as_array().unwrap() {
        let th = c["th"].as_bool().unwrap().then_some(&a);
        let en = c["en"].as_bool().unwrap().then_some(&b);
        let eye = o3(&c["eye"]);
        let got = sd_veil_model_of(eye, th, en);
        let pick = match got {
            Some(x) if std::ptr::eq(x, &a) => Some("through"),
            Some(_) => Some("end"),
            None => None,
        };
        assert_eq!(pick, c["pick"].as_str(), "veil {c}");
        assert_eq!(sd_through_nearer(eye, th, en), c["nearThrough"].as_bool().unwrap(), "nearer {c}");
    }
    for c in s["hang"].as_array().unwrap() {
        close_all(&hang_now(f(&c["t"])), &c["now"], &format!("hang {}", c["t"]));
    }
}

#[test]
fn sd_focus_picks_the_lane() {
    use dfo_hosts::sd::lanes::sd_focus;
    let hollows = [(0, Some([10.0, 10.0])), (2, Some([100.0, 100.0])), (3, None)];
    assert_eq!(sd_focus(Some(2), None, &hollows), 2, "standing lane with a host");
    assert_eq!(sd_focus(Some(5), None, &hollows), 0, "standing lane without a host falls to the Bay");
    assert_eq!(sd_focus(None, Some([90.0, 95.0]), &hollows), 2, "nearest Hollow");
    assert_eq!(sd_focus(None, Some([12.0, 9.0]), &hollows), 0);
    assert_eq!(sd_focus(None, None, &hollows), 0, "nowhere: the Bay's");
    assert_eq!(sd_focus(None, Some([0.0, 0.0]), &[(3, None)]), 0, "no Hollow stands");
}
