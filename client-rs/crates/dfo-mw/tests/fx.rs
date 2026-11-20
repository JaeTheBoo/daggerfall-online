//! The particle systems, effect meshes, spell visual plans and creature binds match src/formats/morrowind on the
//! generated fixtures and on the synthetic effect files conformance/assets/mw_fx.mjs writes (their bytes ride in
//! the fixture). The dice are mulberry32 seeded as the JS seeds them.
use dfo_mw::affine::{Affine, Mat3};
use dfo_mw::canon::{canon_hash, fnv_f32};
use dfo_mw::character::{bind_creature_model, bind_part, BindOpts};
use dfo_mw::jsmath::v8math;
use dfo_mw::mesh::FlattenOpts;
use dfo_mw::nif::{parse_nif, Key, KeyGroup, KeyValue, Nif, VisKey};
use dfo_mw::particles::{
    affine_inverse, affine_ortho_normalize, affine_scale, controller_time, interp_color_key, pack_particle_quads,
    particle_systems_of, planar_collide, shoot_direction, spherical_collide, Collider, ParticleDesc, ParticleSystem,
    Timing, PARTICLE_FLOATS,
};
use dfo_mw::skin::build_skeleton;
use dfo_mw::spellfx::{
    actor_fx_transform, area_visual_scale, bolt_attitude, bolt_spin, destruction, mgef_colour, mw_effect_of,
    mw_effects_of_spell, spell_fx_plan, DfEffect, Mgef, SpellFx,
};
use dfo_mw::vfx::{billboard_rotation, flip_index, uv_at, vfx_capacity, vfx_of, vfx_textures, vis_at};
use dfo_mw::vfx::{Eye, UvTransform, Vfx, VfxDesc, VfxFrame, VfxOpts, VfxUpdate};
use serde_json::{json, Value};
use std::collections::HashMap;

mod common;
use common::{assert_same, fixtures_dir, skip_part};

const SYNTHETIC: [&str; 4] = ["torch.nif", "sparks.nif", "effect.nif", "creature.nif"];

/// mulberry32, as the JS part has it.
struct Mulberry(u32);
impl Mulberry {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6d2b79f5);
        let mut t = self.0;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        (t ^ (t >> 14)) as f64 / 4294967296.0
    }
}

/// One particle step: dt, the clock, the emitter and the system placement.
type Step<'a> = (f64, Option<f64>, Option<&'a Affine>, Option<&'a Affine>);

fn hex(s: &str) -> Vec<u8> {
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
}

fn affine(v: &Value) -> Affine {
    let a: Vec<f32> = v["a"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap() as f32).collect();
    let t: Vec<f64> = v["t"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
    Affine { a: a.try_into().unwrap(), t: t.try_into().unwrap() }
}

struct Consts {
    f: Affine,
    e: Affine,
    place: Affine,
    view: Affine,
    bases: Vec<Mat3>,
}

fn consts(fx: &Value) -> Consts {
    let c = &fx["consts"];
    let bases = c["BASES"]
        .as_array()
        .unwrap()
        .iter()
        .map(|b| {
            b.as_array().unwrap().iter().map(|x| x.as_f64().unwrap() as f32).collect::<Vec<_>>().try_into().unwrap()
        })
        .collect();
    Consts { f: affine(&c["F"]), e: affine(&c["E"]), place: affine(&c["PLACE"]), view: affine(&c["VIEW"]), bases }
}

fn refusal<T>(r: Result<T, String>, f: impl FnOnce(T) -> Value) -> Value {
    r.map_or_else(|e| json!({ "error": e }), f)
}

fn particle_run(desc: &ParticleDesc, seed: u32, k: &Consts) -> Value {
    let mut rng = Mulberry(seed);
    let mut rolls = || rng.next();
    let mut sys = ParticleSystem::new(desc);
    let start = canon_hash(&json!({
        "quota": sys.quota, "rate": sys.rate, "emitterToPs": sys.emitter_to_ps,
        "unsupported": sys.unsupported, "frozen": sys.frozen,
    }));
    let steps: [Step; 10] = [
        (0.1, Some(0.0), None, None),
        (0.1, Some(0.1), None, None),
        (0.2, Some(0.3), None, None),
        (0.05, None, None, None),
        (0.25, Some(0.55), Some(&k.f), None),
        (0.25, Some(0.8), Some(&k.f), Some(&k.e)),
        (0.5, Some(1.3), Some(&k.f), Some(&k.e)),
        (0.5, Some(2.6), None, None),
        (0.7, Some(7.0), None, None),
        (0.3, Some(-1.0), None, None),
    ];
    let mut out = vec![];
    for (dt, clock, frame, em) in steps {
        sys.update(dt, clock, frame, em, &mut rolls);
        out.push(canon_hash(&json!({ "frozen": sys.frozen, "enabled": sys.enabled, "quads": sys.quads() })));
    }
    let f = k.f;
    let packed =
        pack_particle_quads(&sys.quads(), Some(&|x, y, z| dfo_mw::affine::affine_apply(&f, x, y, z)), affine_scale(&f));
    json!({ "start": start, "steps": out, "packed": fnv_f32(&packed) })
}

fn stream_canon(r: &VfxUpdate) -> Value {
    json!({
        "time": r.time,
        "done": r.done,
        "streams": r.streams.iter().map(|s| json!({
            "key": s.key,
            "count": s.count,
            "packed": fnv_f32(&s.packed[..s.count * PARTICLE_FLOATS]),
            "drawState": canon_hash(&s.draw_state),
            "texture": s.texture,
        })).collect::<Vec<_>>(),
    })
}

fn vfx_run(desc: &VfxDesc, seed: u32, k: &Consts) -> Value {
    let mut rng = Mulberry(seed);
    let mut rolls = || rng.next();
    let mut a = Vfx::new(desc, VfxOpts::default());
    let plain: Vec<Value> = [0.1, 0.1, 0.3, 0.5, 1.0, 2.0]
        .iter()
        .map(|&dt| stream_canon(&a.update(dt, &VfxFrame::default(), &mut rolls)))
        .collect();
    let longer = VfxDesc { length: desc.length.max(1.0), ..desc.clone() };
    let mut b = Vfx::new(&longer, VfxOpts { texture_override: Some("textures\\ptex.dds".into()), looping: true });
    let eye = Eye { position: [10.0, -60.0, 30.0], look: [0.0, 1.0, -0.2], up: [0.0, 0.0, 1.0] };
    let mut looped = vec![];
    for i in 0..8 {
        let f = match i % 3 {
            0 => VfxFrame { place: Some(k.place), ..VfxFrame::default() },
            1 => VfxFrame { place: Some(k.place), view: Some(k.view), eye: Some(eye) },
            _ => VfxFrame { place: None, view: Some(k.view), eye: Some(Eye { position: [0.0; 3], ..eye }) },
        };
        looped.push(stream_canon(&b.update(0.17 * (i + 1) as f64, &f, &mut rolls)));
    }
    json!({
        "nodes": canon_hash(&desc.nodes),
        "shapes": canon_hash(&desc.shapes),
        "particles": canon_hash(&desc.particles),
        "length": desc.length,
        "textures": vfx_textures(desc),
        "capacity": vfx_capacity(desc),
        "plain": plain,
        "looped": looped,
    })
}

fn nif_runs(nif: &Nif, seed: u32, k: &Consts) -> Value {
    let hidden = FlattenOpts { include_hidden: true, ..FlattenOpts::default() };
    let sk = build_skeleton(nif);
    json!({
        "systems": refusal(particle_systems_of(nif, &FlattenOpts::default()), |d| json!(d.iter().map(canon_hash).collect::<Vec<_>>())),
        "hidden": refusal(particle_systems_of(nif, &hidden), |all| json!({
            "descs": all.iter().map(canon_hash).collect::<Vec<_>>(),
            "runs": all.iter().enumerate().map(|(i, d)| particle_run(d, seed + i as u32, k)).collect::<Vec<_>>(),
        })),
        "vfx": refusal(vfx_of(nif), |d| vfx_run(&d, seed + 100, k)),
        "self": refusal(bind_part(&sk, nif, &BindOpts::default()), |b| json!(b.effects.iter().map(canon_hash).collect::<Vec<_>>())),
        "creature": refusal(bind_creature_model(&sk, nif), |c| json!({
            "skinned": c.skinned.iter().map(|b| &b.name).collect::<Vec<_>>(),
            "rigid": c.rigid.iter().map(|r| json!([r.item.name, r.attach_ref, canon_hash(&r.pre)])).collect::<Vec<_>>(),
            "effects": c.effects.iter().map(|e| json!([canon_hash(&e.item), e.attach_ref, canon_hash(&e.pre)])).collect::<Vec<_>>(),
            "missingBones": c.missing_bones,
            "dropped": c.dropped,
        })),
    })
}

/// The fixture files in the JS part's order: the generated fixtures sorted, then the synthetic ones.
fn files(fx: &Value) -> Vec<(String, Vec<u8>)> {
    let mut names: Vec<String> = std::fs::read_dir(fixtures_dir())
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|n| n.ends_with(".nif") || n.ends_with(".kf"))
        .collect();
    names.sort();
    let mut out: Vec<(String, Vec<u8>)> =
        names.into_iter().map(|n| (n.clone(), std::fs::read(fixtures_dir().join(&n)).unwrap())).collect();
    for n in SYNTHETIC {
        out.push((n.to_string(), hex(fx["synthetic"][n].as_str().unwrap())));
    }
    out
}

#[test]
fn particles_and_effects_run_like_the_js() {
    let Some(fx) = skip_part("mw_fx") else { return };
    let k = consts(&fx);
    let want = fx["nifs"].as_object().unwrap();
    let mut seed = 1;
    let mut seen = 0;
    for (name, bytes) in files(&fx) {
        let Ok(nif) = parse_nif(&bytes) else { continue };
        assert_same(&nif_runs(&nif, seed, &k), &want[&name], &name);
        seed += 1000;
        seen += 1;
    }
    assert_eq!(seen, want.len());
    assert!(want["torch.nif"]["hidden"]["runs"].as_array().unwrap().len() == 1, "the torch has its one system");
}

#[test]
fn parts_carry_their_particle_systems_onto_other_skeletons() {
    let Some(fx) = skip_part("mw_fx") else { return };
    let all: HashMap<String, Vec<u8>> = files(&fx).into_iter().collect();
    let nif = |n: &str| parse_nif(&all[n]).unwrap();
    for (key, w) in fx["binds"].as_object().unwrap() {
        let (base, part) = key.split_once('|').unwrap();
        let sk = build_skeleton(&nif(base));
        let got = refusal(bind_part(&sk, &nif(part), &BindOpts::default()), |b| {
            json!(b.effects.iter().map(canon_hash).collect::<Vec<_>>())
        });
        assert_same(&got, w, key);
    }
}

fn timing(frequency: f32, phase: f32, start_time: f32, stop_time: f32, extrapolation: u16) -> Timing {
    Timing { frequency, phase, start_time, stop_time, extrapolation }
}

#[test]
fn particle_and_effect_laws_match_the_js() {
    let Some(fx) = skip_part("mw_fx") else { return };
    let k = consts(&fx);
    let mut rng = Mulberry(99);
    let timings: Vec<Timing> =
        [0, 2, 4, 6].iter().flat_map(|&x| [timing(1.5, 0.25, 0.5, 2.0, x), timing(1.0, 0.0, 1.0, 1.0, x)]).collect();
    let values = [-3.3, -1.0, 0.0, 0.4, 1.0, 2.5, 7.77, 100.1];
    let ct: Vec<Vec<f64>> = timings.iter().map(|c| values.iter().map(|&v| controller_time(c, v)).collect()).collect();
    let shots: Vec<[f64; 3]> = (0..40)
        .map(|_| {
            let h = (rng.next() - 0.5) * 8.0;
            shoot_direction(h, (rng.next() - 0.5) * 8.0)
        })
        .collect();
    let planar = Collider::Planar {
        bounce: 0.5,
        height: 4.0,
        width: 6.0,
        position: [0.0, 0.0, -1.0],
        x_vector: [1.0, 0.0, 0.0],
        y_vector: [0.0, 1.0, 0.0],
        normal: [0.0, 0.5, 0.75],
        constant: 1.0,
    };
    let sphere = Collider::Spherical { bounce: 0.75, radius: 3.0, position: [0.5, 0.0, 0.0] };
    let mut collide = vec![];
    for _ in 0..60 {
        let mut v3 = |s: f64| [(rng.next() - 0.5) * s, (rng.next() - 0.5) * s, (rng.next() - 0.5) * s];
        let pos = v3(8.0);
        let vel = v3(20.0);
        collide.push(json!([planar_collide(&planar, pos, vel, 0.5), spherical_collide(&sphere, pos, vel, 0.5)]));
    }
    collide.push(json!([spherical_collide(&sphere, [0.0; 3], [0.0; 3], 1.0)]));
    let key = |time: f32, value: [f32; 4], in_tan: [f32; 4], out_tan: [f32; 4]| Key {
        time,
        value: KeyValue::Vector(value.to_vec()),
        in_tan: Some(KeyValue::Vector(in_tan.to_vec())),
        out_tan: Some(KeyValue::Vector(out_tan.to_vec())),
        tbc: None,
    };
    let keys = vec![
        key(0.0, [1.0, 0.0, 0.0, 1.0], [0.0; 4], [1.0, 1.0, 0.0, 0.0]),
        key(0.5, [0.0, 1.0, 0.0, 0.5], [0.0, 1.0, 1.0, 0.0], [0.0; 4]),
        key(1.0, [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0], [0.0; 4]),
    ];
    let mut colours: Vec<Vec<[f64; 4]>> = [1, 2, 5]
        .iter()
        .map(|&kind| {
            let g = KeyGroup { kind, keys: keys.clone() };
            [-0.5, 0.0, 0.2, 0.5, 0.75, 1.0, 2.0].iter().map(|&t| interp_color_key(&g, t)).collect()
        })
        .collect();
    colours.push(vec![interp_color_key(&KeyGroup::default(), 0.5)]);
    let zero = Affine { a: [0.0; 9], t: [1.0, 2.0, 3.0] };
    let affs: Vec<Value> = [k.f, k.e, zero]
        .iter()
        .map(|m| json!([affine_inverse(m), affine_ortho_normalize(m), affine_scale(m)]))
        .collect();
    let mut bill = vec![];
    for mode in 0..4 {
        for base in &k.bases {
            bill.push(billboard_rotation(
                mode,
                base,
                [1.0, 2.0, 3.0],
                [5.0, -10.0, 4.0],
                [0.0, 1.0, 0.0],
                [0.0, 0.0, 1.0],
            ));
            bill.push(billboard_rotation(
                mode,
                base,
                [1.0, 2.0, 3.0],
                [1.0, 2.0, 3.0],
                [0.0, 0.0, 1.0],
                [0.0, 0.0, 1.0],
            ));
        }
    }
    let uv = [
        uv_at(0.25, 0.75, &UvTransform::default()),
        uv_at(0.1, 0.9, &UvTransform { u_trans: 0.5, v_trans: -0.25, u_scale: 2.0, v_scale: 0.5 }),
    ];
    let flips: Vec<i64> = [(0.3, 0.1, 4), (-0.35, 0.1, 4), (1.0, 0.0, 3), (5.0, 0.25, 0), (0.99, 0.33, 3)]
        .iter()
        .map(|&(t, d, n)| flip_index(t, d, n))
        .collect();
    let vk = |time, value| VisKey { time, value };
    let vis_keys = [vk(0.0, 1), vk(0.5, 0), vk(1.0, 1)];
    let mut vis: Vec<bool> = [-1.0, 0.0, 0.25, 0.5, 0.75, 1.0, 3.0].iter().map(|&t| vis_at(&vis_keys, t)).collect();
    vis.push(vis_at(&[], 1.0));
    let got = canon_hash(&json!({
        "ct": ct, "shots": shots, "collide": collide, "colours": colours, "affs": affs, "bill": bill, "uv": uv,
        "flips": flips, "vis": vis,
    }));
    assert_eq!(got, fx["units"].as_str().unwrap());
}

#[test]
fn maths_round_as_v8_does() {
    let Some(fx) = skip_part("mw_fx") else { return };
    let mut rng = Mulberry(7);
    let pi = std::f64::consts::PI;
    let mut xs = vec![0.0, -0.0, 1.0, -1.0, 0.5, pi / 4.0, pi / 2.0, pi, 3.0 * pi / 4.0, 1e-9, 1e-300, 709.0];
    xs.extend([-745.0, 800.0, -800.0, f64::INFINITY, f64::NEG_INFINITY, f64::NAN]);
    for scale in [1.0, 4.0, 30.0, 1000.0, 1e6] {
        for _ in 0..400 {
            xs.push((rng.next() - 0.5) * 2.0 * scale);
        }
    }
    let mut unit: Vec<f64> = xs.iter().copied().filter(|x| x.abs() <= 1.0 || x.is_nan()).collect();
    for _ in 0..400 {
        unit.push((rng.next() - 0.5) * 2.0);
    }
    let map = |f: fn(f64) -> f64, v: &[f64]| v.iter().map(|&x| f(x)).collect::<Vec<_>>();
    let atan2: Vec<f64> = xs.iter().enumerate().map(|(i, &y)| v8math::atan2(y, xs[(i * 7 + 3) % xs.len()])).collect();
    let got = canon_hash(&json!({
        "sin": map(v8math::sin, &xs), "cos": map(v8math::cos, &xs), "exp": map(v8math::exp, &xs),
        "asin": map(v8math::asin, &unit), "atan2": atan2,
    }));
    assert_eq!(got, fx["maths"].as_str().unwrap());
}

fn eff(kind: i32, sub_type: Option<i32>) -> Option<DfEffect> {
    Some(DfEffect { kind, sub_type })
}

#[test]
fn spell_visual_plans_match_the_js() {
    let Some(fx) = skip_part("mw_fx") else { return };
    let mut grid = vec![];
    for kind in 0..48 {
        for sub in [None, Some(0), Some(1), Some(2), Some(3), Some(4), Some(8), Some(9), Some(255), Some(300)] {
            for element in [-1, 0, 1, 2, 3, 4] {
                for school in [22, 23, 24, 25, 26, 27, 5] {
                    grid.push(mw_effect_of(eff(kind, sub).as_ref(), element, school));
                }
            }
        }
    }
    grid.push(mw_effect_of(None, 4, 22));
    grid.push(mw_effect_of(None, 2, 22));
    let sp = |element: Option<i32>, effects: Vec<Option<DfEffect>>, range_type: Option<i32>| SpellFx {
        element,
        effects,
        range_type,
    };
    let spells = [
        SpellFx::default(),
        sp(Some(0), vec![], None),
        sp(Some(7), vec![], None),
        sp(Some(1), vec![eff(1, Some(0)), None, eff(10, Some(8))], Some(2)),
        sp(Some(4), vec![eff(1, Some(0))], Some(4)),
        sp(Some(2), vec![eff(14, None), eff(99, Some(3)), eff(15, None)], Some(0)),
        sp(Some(3), vec![eff(1, Some(0)), eff(1, Some(1))], Some(2)),
        sp(None, vec![eff(50, None), eff(51, None), eff(52, None)], Some(4)),
    ];
    let school_of = |x: &DfEffect| if x.kind % 2 != 0 { 23 } else { 25 };
    let of_spells: Vec<Value> = spells
        .iter()
        .map(|s| json!([mw_effects_of_spell(s, &destruction), mw_effects_of_spell(s, &school_of)]))
        .collect();
    let st = |s: &str| Some(s.to_string());
    let mgef = |casting, bolt: Option<&str>, hit: Option<&str>, area: Option<&str>, particle, color, flags| Mgef {
        casting: st(casting),
        bolt: bolt.map(String::from),
        hit: hit.map(String::from),
        area: area.map(String::from),
        particle: st(particle),
        color,
        flags,
    };
    let mgefs: HashMap<i32, Mgef> = [
        (
            14,
            mgef(
                "VFX_DestructCast",
                Some("VFX_DestructBolt"),
                Some("VFX_DestructHit"),
                Some("VFX_DestructArea"),
                "vfx_firealpha.tga",
                Some([255.0, 64.0, 0.0]),
                Some(0),
            ),
        ),
        (
            16,
            mgef(
                "VFX_FrostCast",
                Some(""),
                Some("vfx_frosthit"),
                Some("VFX_DestructArea"),
                "vfx_frost.tga",
                Some([0.0, 128.0, 255.0]),
                Some(0x800),
            ),
        ),
        (
            75,
            mgef(
                "VFX_RestoreCast",
                Some("VFX_RestoreBolt"),
                Some(""),
                Some("vfx_missing"),
                "",
                Some([10.0, 200.0, 10.0]),
                Some(0x20),
            ),
        ),
        (
            23,
            mgef(
                "VFX_DestructCast",
                Some("VFX_DestructBolt"),
                Some("VFX_DestructHit"),
                Some("VFX_DestructArea"),
                "vfx_firealpha.tga",
                None,
                Some(0),
            ),
        ),
        (10, mgef("VFX_AltCast", None, None, None, "vfx_alt.tga", Some([50.0, 60.0, 70.0]), None)),
    ]
    .into_iter()
    .collect();
    let models: HashMap<&str, &str> = [
        ("vfx_destructcast", "meshes/e/cast_dst.nif"),
        ("vfx_destructbolt", "meshes/e/bolt_dst.nif"),
        ("vfx_destructhit", "meshes/e/hit_dst.nif"),
        ("vfx_destructarea", "meshes/e/area_dst.nif"),
        ("vfx_frostcast", "meshes/e/cast_dst.nif"),
        ("vfx_frosthit", "meshes/e/hit_frost.nif"),
        ("vfx_restorecast", "meshes/e/cast_rst.nif"),
        ("vfx_restorebolt", ""),
        ("vfx_defaultbolt", "meshes/e/bolt_default.nif"),
        ("vfx_defaulthit", "meshes/e/hit_default.nif"),
        ("vfx_defaultcast", "meshes/e/cast_default.nif"),
        ("vfx_hands", "meshes/e/hands.nif"),
    ]
    .into_iter()
    .collect();
    let model_of = |id: &str| models.get(id).map(|s| s.to_string());
    let no_hands = |id: &str| if id == "vfx_hands" { None } else { model_of(id) };
    let plans: Vec<Value> = spells
        .iter()
        .flat_map(|s| {
            [
                json!(spell_fx_plan(s, Some(&mgefs), &model_of, &destruction)),
                json!(spell_fx_plan(s, Some(&mgefs), &no_hands, &school_of)),
                json!(spell_fx_plan(s, None, &model_of, &destruction)),
            ]
        })
        .collect();
    let colours: Vec<[f64; 3]> = [
        None,
        Some(Mgef { color: Some([255.0, 0.0, 128.0]), ..Mgef::default() }),
        Some(Mgef { color: Some([10.0, 20.0, 30.0]), flags: Some(0x800), ..Mgef::default() }),
        Some(Mgef { flags: Some(0x820), ..Mgef::default() }),
    ]
    .iter()
    .map(|m| mgef_colour(m.as_ref()))
    .collect();
    let area: Vec<f64> = [(0.0, 64.0), (1.0, 64.0), (3.5, 70.0), (12.0, 69.99125109)]
        .iter()
        .map(|&(r, u)| area_visual_scale(r, u))
        .collect();
    let actors: Vec<Value> = [(1.8, 0.4), (0.5, 0.3), (3.0, 2.4), (1.2, 1.5), (2.0, 0.1)]
        .iter()
        .map(|&(h, r)| json!(actor_fx_transform(h, r, 69.99125109)))
        .collect();
    let dirs = [
        [0.0, 1.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, -2.0],
        [0.3, -0.8, 0.5],
        [0.0; 3],
        [-1.0, -1.0, 0.1],
    ];
    let bolts: Vec<[f32; 9]> = dirs.iter().map(|&d| bolt_attitude(d)).collect();
    let spins: Vec<[f32; 9]> = [0.0, 0.1, 0.25, 0.5, 1.3, -0.7].iter().map(|&s| bolt_spin(s)).collect();
    let got = canon_hash(&json!({
        "grid": grid, "ofSpells": of_spells, "plans": plans, "colours": colours, "area": area, "actors": actors,
        "bolts": bolts, "spins": spins,
    }));
    assert_eq!(got, fx["spells"].as_str().unwrap());
}
