//! The Rust readers match src/formats/morrowind on every generated fixture in test/fixtures/mw/ (and on the
//! player's Morrowind data when MW_DATA_PATH names it): record by record, batch by batch, pose by pose, by hashes
//! that conformance/assets/mw.mjs writes from the JS (`node conformance/run-all.mjs`).
use dfo_mw::anim::{
    advance_clip, anim_velocity, clip_groups, collect_text_keys, extract_tracks, get_start_time, is_looping_animation,
    normalize_text_keys, parse_anim_groups, reset_clip, sample_track, ClipKey, ClipOpts,
};
use dfo_mw::bsa::MwBsaFile;
use dfo_mw::canon::{canon_hash, fnv, fnv_f32, fnv_u16};
use dfo_mw::character::{bind_part, bone_offset_of, node_transform_of, BindOpts};
use dfo_mw::dds::decode_dds;
use dfo_mw::esm::parse_esm;
use dfo_mw::mesh::{flatten_nif, FlattenOpts};
use dfo_mw::nif::{parse_nif, Nif};
use dfo_mw::npc::assemble_npc;
use dfo_mw::skin::{accum_root_ref, build_skeleton, pose_skeleton, skeleton_space_matrices, skin_batch, GRAPH_ROOT};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;

mod common;
use common::{assert_same, fixtures_dir, skip};

const TIMES: [f64; 9] = [-0.5, 0.0, 0.1, 0.25, 0.5, 0.75, 1.0, 1.7, 3.0];

fn opt_f32(v: &Option<Vec<f32>>) -> Value {
    v.as_ref().map_or(Value::Null, |v| json!(fnv_f32(v)))
}

fn mesh_of(nif: &Nif) -> Value {
    match flatten_nif(nif, &FlattenOpts::default()) {
        Err(e) => json!({ "error": e }),
        Ok((batches, effects)) => json!({
            "batches": batches.iter().map(|b| json!({
                "name": b.name,
                "shape": b.shape,
                "chain": b.chain,
                "animFlags": b.anim_flags,
                "skinned": b.skinned,
                "skin": b.skin.as_ref().map(canon_hash),
                "positions": fnv_f32(&b.positions),
                "normals": opt_f32(&b.normals),
                "uvs": opt_f32(&b.uvs),
                "colors": opt_f32(&b.colors),
                "indices": fnv_u16(&b.indices),
                "material": canon_hash(&b.material),
                "parentRef": b.parent_ref,
            })).collect::<Vec<_>>(),
            "effects": effects.iter().map(|e| json!({
                "shape": e.shape,
                "world": canon_hash(&e.world),
                "props": e.props,
                "animFlags": e.anim_flags,
                "parentRef": e.parent_ref,
            })).collect::<Vec<_>>(),
        }),
    }
}

fn clip_of(keys: &[ClipKey], group: &str, o: &ClipOpts) -> Value {
    match reset_clip(keys, group, o) {
        Err(e) => json!({ "error": e }),
        Ok(mut s) => {
            let start = canon_hash(&s);
            let mut fired = vec![];
            for _ in 0..40 {
                advance_clip(&mut s, keys, 0.07, |t, tm, mine| fired.push(json!([t, tm, mine])));
            }
            json!({ "start": start, "fired": canon_hash(&fired), "end": canon_hash(&s) })
        }
    }
}

fn anim_of(nif: &Nif) -> Value {
    let text_keys = collect_text_keys(nif);
    let groups = parse_anim_groups(&text_keys);
    let groups: Vec<Value> = groups
        .iter()
        .map(|(n, g)| {
            json!([n, {
                "start": g.start, "stop": g.stop, "loopStart": g.loop_start, "loopStop": g.loop_stop,
                "markers": g.markers,
            }])
        })
        .collect();
    let tracks = extract_tracks(nif);
    let mut out_tracks = serde_json::Map::new();
    let sorted: BTreeMap<_, _> = tracks.iter().collect();
    for (name, t) in sorted {
        let (lo, hi) = (t.start_time as f64, t.stop_time as f64);
        let mut times = TIMES.to_vec();
        times.extend([lo, hi, (lo + hi) / 2.0, lo + (hi - lo) / 3.0]);
        let samples: Vec<_> = times.iter().map(|&tm| sample_track(t, tm)).collect();
        out_tracks.insert(name.clone(), json!({ "track": canon_hash(t), "samples": canon_hash(&samples) }));
    }
    let keys = normalize_text_keys(&text_keys);
    let mut clips = serde_json::Map::new();
    for g in clip_groups(&keys) {
        let loop_opts = ClipOpts { loop_fallback: true, start_point: 0.25, loop_count: 2.0, ..ClipOpts::default() };
        let from_loop = ClipOpts { start: "loop start", stop: "loop stop", ..ClipOpts::default() };
        clips.insert(
            g.clone(),
            json!({
                "once": clip_of(&keys, &g, &ClipOpts::default()),
                "loop": clip_of(&keys, &g, &loop_opts),
                "fromLoopStart": clip_of(&keys, &g, &from_loop),
                "looping": is_looping_animation(&keys, &g),
                "startTime": get_start_time(&keys, &g),
                "velocity": anim_velocity(&keys, tracks.get("bip01"), &g),
            }),
        );
    }
    json!({
        "textKeys": canon_hash(&text_keys),
        "groups": canon_hash(&groups),
        "normalized": canon_hash(&keys),
        "tracks": out_tracks,
        "clips": clips,
    })
}

fn nif_entry(bytes: &[u8]) -> Value {
    let nif = match parse_nif(bytes) {
        Ok(n) => n,
        Err(e) => return json!({ "error": e }),
    };
    json!({
        "records": nif.records.iter().map(canon_hash).collect::<Vec<_>>(),
        "roots": nif.roots,
        "mesh": mesh_of(&nif),
        "anim": anim_of(&nif),
        "boneOffset": bone_offset_of(&nif),
        "arrowBone": node_transform_of(&nif, "ArrowBone").map(|m| canon_hash(&m)),
    })
}

fn dds_entry(bytes: &[u8], levels: Option<u32>) -> Value {
    match decode_dds(bytes, levels) {
        Err(e) => json!({ "error": e }),
        Ok(d) => json!({
            "width": d.width, "height": d.height,
            "mips": d.mips.iter().map(|m| json!({ "width": m.width, "height": m.height, "hash": fnv(&m.rgba) })).collect::<Vec<_>>(),
        }),
    }
}

fn esm_entry(bytes: &[u8]) -> Value {
    match parse_esm(bytes) {
        Err(e) => json!({ "error": e }),
        Ok(esm) => {
            let mut npcs = serde_json::Map::new();
            for id in esm.npcs.keys() {
                npcs.insert(
                    id.clone(),
                    match assemble_npc(&esm, id) {
                        Ok(a) => json!(canon_hash(&a)),
                        Err(e) => json!({ "error": e }),
                    },
                );
            }
            json!({ "hash": canon_hash(&esm), "npcs": npcs })
        }
    }
}

fn file_entry(name: &str, bytes: &[u8]) -> Option<Value> {
    let n = name.to_lowercase();
    if n.ends_with(".nif") || n.ends_with(".kf") {
        Some(json!({ "nif": nif_entry(bytes) }))
    } else if n.ends_with(".dds") {
        Some(json!({ "dds": dds_entry(bytes, None) }))
    } else if n.ends_with(".esm") || n.ends_with(".esp") {
        Some(json!({ "esm": esm_entry(bytes) }))
    } else {
        None
    }
}

#[test]
fn loose_fixtures_match_the_js_readers() {
    let Some(fx) = skip() else { return };
    let want = fx["fixtures"].as_object().unwrap();
    assert!(want.len() > 40, "the fixture set is the generated one");
    for (name, w) in want {
        let bytes = std::fs::read(fixtures_dir().join(name)).unwrap();
        assert_same(&file_entry(name, &bytes).unwrap(), w, name);
    }
}

#[test]
fn fixture_bsa_matches_the_js_reader() {
    let Some(fx) = skip() else { return };
    for (name, w) in fx["bsa"].as_object().unwrap() {
        let a = MwBsaFile::new(std::fs::read(fixtures_dir().join(name)).unwrap()).unwrap();
        assert_eq!(a.file_count() as u64, w["fileCount"].as_u64().unwrap());
        let entries: Vec<Value> =
            a.entries().iter().map(|e| json!({ "name": e.name, "hash": fnv(a.get(&e.name).unwrap()) })).collect();
        assert_same(&json!(entries), &w["entries"], name);
        let mut files = serde_json::Map::new();
        for e in a.entries() {
            if let Some(v) = file_entry(&e.name, a.get(&e.name).unwrap()) {
                files.insert(e.name.clone(), v);
            }
        }
        assert_same(&Value::Object(files), &w["files"], name);
    }
}

fn load(name: &str) -> Option<Nif> {
    if name.is_empty() {
        return None;
    }
    Some(parse_nif(&std::fs::read(fixtures_dir().join(name)).unwrap()).unwrap())
}

#[test]
fn skins_pose_like_the_js() {
    let Some(fx) = skip() else { return };
    let runs = fx["skins"].as_object().unwrap();
    assert!(!runs.is_empty());
    for (key, w) in runs {
        let (s, k) = key.split_once('|').unwrap();
        let nif = load(s).unwrap();
        let kf = load(k);
        let tracks = extract_tracks(kf.as_ref().unwrap_or(&nif));
        let sk = build_skeleton(&nif);
        let accum = accum_root_ref(&sk, &tracks);
        let (batches, _) = flatten_nif(&nif, &FlattenOpts::default()).unwrap();
        let mut out = vec![];
        for t in TIMES {
            let pose = pose_skeleton(&sk, &tracks, t, accum);
            for b in batches.iter().filter(|b| b.skinned) {
                let mats = skeleton_space_matrices(&sk, &pose, b.skin.as_ref().unwrap().skeleton_root);
                let (pos, nrm) = skin_batch(b, &sk, &pose, &mats);
                out.push(json!([t, b.name, fnv_f32(&pos), nrm.as_ref().map(|n| fnv_f32(n))]));
            }
        }
        assert_same(&json!({ "accumRoot": accum, "poses": canon_hash(&out) }), w, key);
    }
}

#[test]
fn parts_bind_onto_skeletons_like_the_js() {
    let Some(fx) = skip() else { return };
    let runs = fx["binds"].as_object().unwrap();
    assert!(runs.len() > 100);
    let mut cache: HashMap<String, Nif> = HashMap::new();
    let mut get = |n: &str| -> Option<Nif> {
        if n.is_empty() {
            return None;
        }
        Some(cache.entry(n.to_string()).or_insert_with(|| load(n).unwrap()).clone())
    };
    for (key, w) in runs {
        let mut it = key.split('|');
        let (b, p, k) = (it.next().unwrap(), it.next().unwrap(), it.next().unwrap());
        let (base, part, kf) = (get(b).unwrap(), get(p).unwrap(), get(k));
        let sk = build_skeleton(&base);
        let got = match bind_part(&sk, &part, &BindOpts::default()) {
            Err(e) => json!({ "error": e }),
            Ok(bound) => {
                let tracks = kf.as_ref().map(extract_tracks).unwrap_or_default();
                let accum = accum_root_ref(&sk, &tracks);
                let mut out = vec![];
                for t in [0.0, 0.5] {
                    let pose = pose_skeleton(&sk, &tracks, t, accum);
                    let mats = skeleton_space_matrices(&sk, &pose, GRAPH_ROOT);
                    for b in &bound.skinned {
                        out.push(json!([t, b.name, fnv_f32(&skin_batch(b, &sk, &pose, &mats).0)]));
                    }
                    for b in &bound.attached {
                        out.push(json!([t, b.name, bound.attach_ref.and_then(|r| mats.get(&r)).map(canon_hash)]));
                    }
                }
                json!({
                    "attachRef": bound.attach_ref,
                    "boneOffset": bound.bone_offset,
                    "missingBones": bound.missing_bones,
                    "skinned": bound.skinned.len(),
                    "attached": bound.attached.len(),
                    "poses": canon_hash(&out),
                })
            }
        };
        assert_same(&got, w, key);
    }
}

#[test]
fn garments_take_the_body_skin_like_the_js() {
    use dfo_mw::skintransfer::{fit_lift, lift_batch, source_skin, transfer_skin, SkinCtx};
    let Some(fx) = skip() else { return };
    let runs = fx["transfers"].as_object().unwrap();
    assert!(runs.len() >= 5);
    let (base, part) = (load("skinned.nif").unwrap(), load("part.nif").unwrap());
    let sk = build_skeleton(&base);
    let bound = bind_part(&sk, &base, &BindOpts::default()).unwrap();
    let rigid = bind_part(&sk, &part, &BindOpts::default()).unwrap();
    let mut sources = bound.skinned.clone();
    for (i, b) in rigid.attached.iter().enumerate() {
        sources.push(source_skin(b, rigid.attach_ref, i % 2 == 1, rigid.bone_offset));
    }
    for (key, w) in runs {
        let (g, k) = key.split_once('|').unwrap();
        let kf = load(k);
        let tracks = kf.as_ref().map(extract_tracks).unwrap_or_default();
        let pose0 = pose_skeleton(&sk, &tracks, 0.0, None);
        let mats0 = skeleton_space_matrices(&sk, &pose0, GRAPH_ROOT);
        let ctx = SkinCtx { skeleton: &sk, pose: &pose0, mats: &mats0 };
        let pose1 = pose_skeleton(&sk, &tracks, 0.5, None);
        let mats1 = skeleton_space_matrices(&sk, &pose1, GRAPH_ROOT);
        let (batches, _) = flatten_nif(&load(g).unwrap(), &FlattenOpts::default()).unwrap();
        let garments: Vec<_> = batches.into_iter().filter(|b| !b.skinned).collect();
        let lift = fit_lift(&garments, &sources, &ctx);
        let mut out = vec![];
        for gb in &garments {
            let lifted = lift.map_or_else(|| gb.clone(), |l| lift_batch(gb, l.0));
            for b in transfer_skin(&lifted, &sources, &ctx) {
                let pos = skin_batch(&b, &sk, &pose1, &mats1).0;
                out.push(json!([
                    b.name,
                    fnv_f32(&b.positions),
                    opt_f32(&b.normals),
                    opt_f32(&b.uvs),
                    fnv_u16(&b.indices),
                    canon_hash(b.skin.as_ref().unwrap()),
                    fnv_f32(&pos)
                ]));
            }
        }
        let lift = lift.map(|(lift, top, anchor_top)| json!({ "lift": lift, "top": top, "anchorTop": anchor_top }));
        assert_same(&json!({ "lift": lift, "out": canon_hash(&out), "count": out.len() }), w, key);
    }
}

#[test]
fn players_morrowind_data_matches_when_present() {
    let Some(fx) = skip() else { return };
    let (Some(want), Ok(dir)) = (fx.get("mwData").and_then(|v| v.as_object()), std::env::var("MW_DATA_PATH")) else {
        eprintln!("skipped: no MW_DATA_PATH data in the fixture");
        return;
    };
    for (name, w) in want {
        let bytes = std::fs::read(PathBuf::from(&dir).join(name)).unwrap();
        if name.to_lowercase().ends_with(".bsa") {
            let a = MwBsaFile::new(bytes).unwrap();
            for e in w["entries"].as_array().unwrap() {
                let n = e["name"].as_str().unwrap();
                assert_eq!(fnv(a.get(n).unwrap()), e["hash"].as_str().unwrap(), "{name}:{n}");
            }
            for (n, f) in w["files"].as_object().unwrap() {
                let b = a.get(n).unwrap();
                let got = if n.ends_with(".dds") {
                    json!({ "dds": dds_entry(b, Some(1)) })
                } else {
                    match parse_nif(b) {
                        Ok(nif) => json!({ "records": nif.records.iter().map(canon_hash).collect::<Vec<_>>() }),
                        Err(e) => json!({ "error": e }),
                    }
                };
                assert_same(&got, f, &format!("{name}:{n}"));
            }
        } else {
            assert_same(&json!({ "esm": esm_entry(&bytes) }), w, name);
        }
    }
}
