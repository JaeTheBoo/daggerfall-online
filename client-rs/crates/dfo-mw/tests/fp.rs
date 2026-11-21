//! The first-person rig's records, tables, body-part law, arm and creature assembly, the part clock and the item map
//! match src/formats/morrowind (src/formats/morrowind/mwFirstPerson.js, src/formats/morrowind/mwItemMap.js, src/formats/morrowind/mwPartClock.js) on the synthetic ESM and bows that
//! conformance/assets/mw_fp.mjs writes (their bytes ride in the fixture) and the repo's generated MW fixtures.
use dfo_mw::affine::Affine;
use dfo_mw::anim::{clip_groups, collect_text_keys, extract_tracks, normalize_text_keys, ClipKey, ClipOpts, ClipState};
use dfo_mw::canon::{canon_hash, fnv_f32};
use dfo_mw::character::node_transform_of;
use dfo_mw::fp_records::*;
use dfo_mw::fp_rig::*;
use dfo_mw::fp_tables::*;
use dfo_mw::itemmap::*;
use dfo_mw::mesh::{flatten_nif, FlattenOpts};
use dfo_mw::nif::parse_nif;
use dfo_mw::partclock::{batch_moves, clock_for, node_affine_at, node_clock_at, part_clock_of, pose_part_batch};
use dfo_mw::skin::{accum_root_ref, build_skeleton};
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::sync::Arc;

mod common;
use common::{assert_same, fixtures_dir, root, skip_part};

fn hex(s: &str) -> Vec<u8> {
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
}
fn file(n: &str) -> Vec<u8> {
    std::fs::read(fixtures_dir().join(n)).unwrap()
}
fn h<T: Serialize + ?Sized>(v: &T) -> Value {
    Value::String(canon_hash(&serde_json::to_value(v).unwrap()))
}
fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}
fn strs(v: &Value) -> Vec<String> {
    v.as_array().map_or(vec![], |a| a.iter().map(|x| x.as_str().unwrap().to_string()).collect())
}
fn opt_str(v: &Value) -> Option<String> {
    v.as_str().map(str::to_string)
}
fn err_obj(e: String) -> Value {
    json!({ "error": e })
}

fn load() -> Option<Value> {
    skip_part("mw_fp")
}

/// The id-keyed stand-in colour the JS part samples with (`colourOf`).
fn colour_by_id(id: &str) -> Option<[f64; 3]> {
    if id.contains("02") {
        return None;
    }
    let units: Vec<u16> = id.encode_utf16().collect();
    let s: f64 = units.iter().map(|&c| c as f64).sum();
    Some([(s * 7.0) % 256.0, (units.len() as f64 * 31.0) % 256.0, (units[0] as f64 * 13.0) % 256.0])
}

fn records_of(esm: &[u8]) -> Value {
    let ids = ["i1stpersonsneakdelta", "FSOMETHING", "sname", "iempty", "nope"];
    let beasts = ["fprace", "BRETON", "argonian", "shortradt", "nope"];
    json!({
        "walk": h(&walk_esm(esm, None)),
        "walkLimit": h(&walk_esm(esm, Some(3))),
        "bodies": h(&body_parts(esm)),
        "races": h(&race_records(esm)),
        "weapons": h(&weapon_records(esm)),
        "creatures": h(&creature_records(esm)),
        "lights": h(&light_records(esm)),
        "magicEffects": h(&magic_effect_records(esm)),
        "statics": h(&vfx_static_records(esm)),
        "clothes": h(&clothing_records(esm).unwrap()),
        "armors": h(&armor_records(esm).unwrap()),
        "gmst": h(&ids.iter().map(|id| gmst_value(esm, id)).collect::<Vec<_>>()),
        "beast": h(&beasts.iter().map(|id| race_beast_flag(esm, id)).collect::<Vec<_>>()),
        "extract": h(&extract_arm_records(esm, &ARM_GMST_IDS).unwrap()),
        "extractGmst": h(&extract_arm_records(esm, &["fsomething", "SNAME", "i1stpersonsneakdelta", "nope"]).unwrap()),
    })
}

#[test]
fn records_match() {
    let Some(fx) = load() else { return };
    let esm = hex(fx["esm"].as_str().unwrap());
    assert_same(&records_of(&esm), &fx["records"], "records");
    assert_same(&records_of(&file("armfp.esm")), &fx["armfpRecords"], "armfp");
    assert_same(&records_of(&file("armparts.esm")), &fx["armpartsRecords"], "armparts");
    let bad = hex(fx["badEsm"].as_str().unwrap());
    let got = json!({
        "clothes": clothing_records(&bad).map_or_else(err_obj, |v| json!(v)),
        "armors": armor_records(&bad).map_or_else(err_obj, |v| json!(v)),
        "extract": extract_arm_records(&bad, &ARM_GMST_IDS).map_or_else(err_obj, |v| json!(v)),
    });
    assert_same(&got, &fx["bad"], "bad");
    assert_eq!(got, fx["bad"], "the refusals' own words");
}

// 3.14159 is the JS part's own input, not a stand-in for PI
#[allow(clippy::approx_constant)]
#[test]
fn tables_match() {
    let Some(fx) = load() else { return };
    let sp = &fx["spec"];
    let types: Vec<i32> = sp["types"].as_array().unwrap().iter().map(|v| v.as_i64().unwrap() as i32).collect();
    let per_type: Vec<Value> = types
        .iter()
        .map(|&t| {
            json!([
                t,
                weapon_short_group(t),
                weapon_long_group(t),
                weapon_class(t),
                weapon_flags(t),
                is_real_weapon(t),
                is_two_handed_melee(t),
                weapon_attach_bone(t),
                ammo_type_for(t),
                arrow_attach_bone(t),
                reloads_itself(t),
                shoots_rather_than_swings(t)
            ])
        })
        .collect();
    let bases = strs(&sp["bases"]);
    let mut groups: Vec<Value> = vec![];
    for set in sp["groupSets"].as_array().unwrap() {
        let set = strs(set);
        let has = |g: &str| set.iter().any(|s| s == g);
        for &t in &types {
            groups.push(json!(compose_weapon_group(t, &has)));
            for b in &bases {
                groups.push(json!([compose_stance_group(b, t, &has), compose_movement_group(b, t, &has)]));
            }
        }
    }
    let mut keys = vec![];
    for a in ["chop", "slash", "thrust", "shoot"] {
        for s in [0.0, 0.32, 0.33, 0.5, 0.66, 1.0] {
            for r in [false, true] {
                keys.push(attack_keys(a, s, r));
            }
        }
    }
    let times = [-1.0, 0.0, 0.2, 0.5, 0.8, 1.0, 1.5];
    let mut wind = vec![];
    for c in times {
        for a in times {
            for b in times {
                wind.push(calculate_wind_up(c, a, b));
            }
        }
    }
    let mut release = vec![];
    for s in [0.0, 0.4, 1.0] {
        for a in times {
            for b in times {
                for hh in [-1.0, 0.5, 1.2] {
                    release.push(release_start_point(s, a, b, hh, 1.0));
                }
            }
        }
    }
    let mut moves = vec![];
    for forward in [0.0, 1.0, -1.0, 0.3] {
        for strafe in [0.0, 1.0, -1.0, 0.7] {
            for running in [false, true] {
                for sneaking in [false, true] {
                    for turning in [0.0, 1.0, -1.0] {
                        for third_person in [false, true] {
                            let m = MoveInput { forward, strafe, running, sneaking, turning, third_person };
                            moves.push(movement_anim_state(&m));
                        }
                    }
                }
            }
        }
    }
    let jumps: Vec<JumpState> = (0..64)
        .map(|m| {
            let b = |i: u32| m & (1 << i) != 0;
            jump_anim_state(&JumpInput {
                grounded: b(0),
                swimming: b(1),
                levitating: b(2),
                jump_queued: b(3),
                prior_in_air: b(4),
                jump_playing: b(5),
            })
        })
        .collect();
    let strikes: Vec<Value> =
        ["StrikeDown", "StrikeDownLeft", "StrikeDownRight", "StrikeLeft", "StrikeRight", "StrikeUp", "Nope"]
            .iter()
            .map(|s| json!([mw_attack_type(s, false), mw_attack_type(s, true), strike_reversed(s)]))
            .collect();
    let misc = json!({
        "turn": ([0.0, 1.0, -2.0, 3.14159, 10.0].map(turn_anim_speed)),
        "sneak": [sneak_offset(true, 10.0), sneak_offset(false, 10.0), sneak_offset(true, 0.0)],
        "aim": [aiming_factor(0.7, false, 0.5), aiming_factor(0.7, true, 0.5), aiming_factor(0.1, false, 1.0), aiming_factor(f64::NAN, false, 0.1)],
        "neck": ([0.0, 0.5, 1.0].map(neck_rotate_factor)),
        "shortGroups": all_weapon_short_groups(),
        "strikes": strikes,
    });
    let got = json!({
        "perType": h(&per_type), "groups": h(&groups), "keys": h(&keys), "wind": h(&wind), "release": h(&release),
        "moves": h(&moves), "jumps": h(&jumps), "misc": h(&misc),
    });
    assert_same(&got, &fx["tables"], "tables");
}

fn weapons_table(fx: &Value) -> Vec<(String, i32)> {
    fx["weaponsTable"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| (e[0].as_str().unwrap().to_string(), e[1].as_i64().unwrap() as i32))
        .collect()
}

#[test]
fn picks_match() {
    let Some(fx) = load() else { return };
    let rr = extract_arm_records(&hex(fx["esm"].as_str().unwrap()), &ARM_GMST_IDS).unwrap();
    let owned = weapons_table(&fx);
    let table: Vec<(&str, i32)> = owned.iter().map(|(n, i)| (n.as_str(), *i)).collect();
    assert_eq!(table, WEAPONS.to_vec(), "the template table");
    let mut items: Vec<Option<DfWeaponItem>> =
        table.iter().map(|(_, i)| Some(DfWeaponItem { template_index: *i, ..Default::default() })).collect();
    for t in [513, 514, 999] {
        items.push(Some(DfWeaponItem { template_index: t, ..Default::default() }));
    }
    items.push(Some(DfWeaponItem { template_index: 113, werecreature_claws: true }));
    items.push(None);
    let weapon: Vec<Value> = items
        .iter()
        .map(|it| json!([df_weapon_to_mw(it.as_ref(), &table), df_weapon_shape(it.as_ref(), &table)]))
        .collect();
    let has_sets: Vec<Option<Vec<String>>> =
        fx["spec"]["hasSets"].as_array().unwrap().iter().map(|v| v.as_array().map(|_| strs(v))).collect();
    let mut pick = vec![];
    for hs in &has_sets {
        let hf = |p: &str| hs.as_ref().unwrap().iter().any(|x| x == p);
        let has: Option<&dyn Fn(&str) -> bool> = if hs.is_some() { Some(&hf) } else { None };
        for t in [0, 1, 2, 7, 8, 9, 12, 3] {
            for m in [
                None,
                Some("Iron"),
                Some("Steel"),
                Some("Silver"),
                Some("Elven"),
                Some("Orcish"),
                Some("Daedric"),
                Some("Nope"),
            ] {
                for shape in [None, Some("katana"), Some("longsword"), Some("waraxe")] {
                    pick.push(pick_weapon_record(&rr.weapons, t, m, has, shape).map(|r| r.id.clone()));
                }
            }
        }
    }
    let lights: Vec<Value> = has_sets
        .iter()
        .map(|hs| {
            let hf = |p: &str| hs.as_ref().unwrap().iter().any(|x| x == p);
            let has: Option<&dyn Fn(&str) -> bool> = if hs.is_some() { Some(&hf) } else { None };
            json!([
                pick_torch_record(&rr.lights, has).map(|l| &l.id),
                pick_lantern_record(&rr.lights, has).map(|l| &l.id)
            ])
        })
        .collect();
    let got = json!({ "weapon": h(&weapon), "pick": h(&pick), "lights": h(&lights) });
    assert_same(&got, &fx["picks"], "picks");
}

fn kf_source(n: &str) -> AnimSource {
    let nif = parse_nif(&file(n)).unwrap();
    let keys = normalize_text_keys(&collect_text_keys(&nif));
    let group_set = clip_groups(&keys).into_iter().collect();
    AnimSource { track_map: extract_tracks(&nif), keys, group_set }
}

/// A clip state as the JS part hashes it: its fields without `ok`.
fn state(s: &ClipState) -> Value {
    json!(s)
}

#[test]
fn sources_match() {
    let Some(fx) = load() else { return };
    let want = &fx["sources"];
    let mut lists = vec![];
    let exists: [&dyn Fn(&str) -> bool; 3] = [&|_| true, &|p| p.contains("xbase"), &|_| false];
    for e in exists {
        for p in [
            "meshes/xbase_anim.1st.nif",
            "meshes/base_anim_female.1st.NIF",
            "meshes/wolf/skin.1st.nif",
            "meshes/x.kf",
            "meshes/xbase_anim.nif",
        ] {
            for flag in [false, true] {
                lists.push(json!([
                    fp_anim_sources(p, e, flag),
                    tp_anim_sources(p, e, flag),
                    creature_anim_sources(p, e, flag)
                ]));
            }
        }
    }
    assert_same(&h(&lists), &want["lists"], "lists");
    let opts = ClipOpts { loop_fallback: true, ..Default::default() };
    for (i, set) in fx["spec"]["kfSets"].as_array().unwrap().iter().enumerate() {
        let srcs: Vec<AnimSource> = strs(set).iter().map(|n| kf_source(n)).collect();
        let mut groups: Vec<String> =
            srcs.iter().flat_map(|s| s.group_set.iter().cloned()).collect::<BTreeSet<_>>().into_iter().collect();
        groups.push("nope".into());
        let key_time: Vec<f64> = groups
            .iter()
            .flat_map(|g| [format!("{g}: start"), format!("{g}: stop"), format!("{g}: loop start")])
            .map(|k| sources_key_time(&srcs, &k))
            .collect();
        let velocity: Vec<[f64; 2]> =
            groups.iter().map(|g| [sources_velocity(&srcs, g), source_velocity_of(srcs.first(), g)]).collect();
        let pick: Vec<Value> = groups
            .iter()
            .map(|g| pick_anim_source(&srcs, g, &opts).map_or(Value::Null, |(i, s)| json!([i, state(&s)])))
            .collect();
        let keys: Vec<&[ClipKey]> = srcs.iter().map(|s| s.keys.as_slice()).collect();
        let got = json!({
            "groups": groups,
            "keyTime": h(&key_time),
            "velocity": h(&velocity),
            "pick": h(&pick),
            "has": groups.iter().map(|g| any_source_has_group(&srcs, g)).collect::<Vec<_>>(),
            "sweep": h(&clip_sweep_times(&keys, Some((0.5, 2.0)), 5)),
            "sweepIdle": h(&clip_sweep_times(&[], Some((0.5, 2.0)), 9)),
        });
        assert_same(&got, &want["searches"][i], &format!("searches[{i}]"));
    }
}

fn face_table() -> Value {
    serde_json::from_str(&std::fs::read_to_string(root().join("../src/formats/mwFaceTable.json")).unwrap()).unwrap()
}

fn body_law(parts: &[BodyPart], fx: &Value, table: &Value) -> Value {
    let sp = &fx["spec"];
    let has_sets: Vec<Option<Vec<String>>> =
        sp["bodyHas"].as_array().unwrap().iter().map(|v| v.as_array().map(|_| strs(v))).collect();
    let mut cases = vec![];
    for race in strs(&sp["races"]) {
        for female in [false, true] {
            let rep = arm_report(parts, &race, female);
            let pools: Vec<Value> = has_sets
                .iter()
                .map(|hs| {
                    let hf = |p: &str| hs.as_ref().unwrap().iter().any(|x| x == p);
                    let has: Option<&dyn Fn(&str) -> bool> = if hs.is_some() { Some(&hf) } else { None };
                    json!([false, true].map(|own| h(&face_pools(parts, &race, female, has, own))))
                })
                .collect();
            let rows: Vec<Value> = sp["rowOpts"]
                .as_array()
                .unwrap()
                .iter()
                .map(|o| {
                    let has_list = o["has"].as_u64().map(|i| has_sets[i as usize].clone().unwrap());
                    let hf = |p: &str| has_list.as_ref().unwrap().iter().any(|x| x == p);
                    let opts = BodyRowsOpts {
                        beast: o["beast"].as_bool().unwrap_or(false),
                        face_index: o["faceIndex"].as_i64().unwrap_or(0),
                        face_table: if o.get("faceTable").is_some_and(Value::is_null) { None } else { Some(table) },
                        face_match: o.get("faceMatch").map(|m| (opt_str(&m["head"]), opt_str(&m["hair"]))),
                        vampire: o["vampire"].as_bool().unwrap_or(false),
                        walk: o.get("walk").map(|w| (w["head"].as_i64(), w["hair"].as_i64())),
                        has: if has_list.is_some() { Some(&hf) } else { None },
                        own_heads: o["ownHeads"].as_bool().unwrap_or(false),
                    };
                    h(&player_body_rows(parts, &race, female, &opts))
                })
                .collect();
            let pools0 = face_pools(parts, &race, female, None, false);
            cases.push(json!({
                "fp": h(&resolve_body_parts(parts, &race, female, true)),
                "tp": h(&resolve_body_parts(parts, &race, female, false)),
                "report": h(&rep),
                "paths": h(&arm_mesh_paths(&rep)),
                "pools": pools,
                "rows": rows,
                "vampire": h(&vampire_head_record(parts, &race, female)),
                "curated": ([0, 1, 2, 3, 9].map(|i| curated_answers_face(&pools0, &race, female, i, Some(table)))),
            }));
        }
    }
    json!({ "cases": cases, "werewolf": h(&werewolf_head_rows(parts)) })
}

#[test]
fn body_law_matches() {
    let Some(fx) = load() else { return };
    let table = face_table();
    let rr = extract_arm_records(&hex(fx["esm"].as_str().unwrap()), &ARM_GMST_IDS).unwrap();
    let want = &fx["body"];
    assert_same(&body_law(&rr.parts, &fx, &table), &want["synthetic"], "synthetic");
    assert_same(&body_law(&body_parts(&file("armfp.esm")), &fx, &table), &want["armfp"], "armfp");
    assert_same(&body_law(&body_parts(&file("armparts.esm")), &fx, &table), &want["armparts"], "armparts");
}

fn bytes_of(fx: &Value, name: &str) -> Vec<u8> {
    match fx["bows"].get(name) {
        Some(b) => hex(b.as_str().unwrap()),
        None => file(name),
    }
}

fn part_of(fx: &Value, spec: &Value) -> FpPart {
    let mut p = FpPart {
        slot: spec["slot"].as_str().unwrap().into(),
        bytes: bytes_of(fx, spec["file"].as_str().unwrap()),
        bones: spec.get("bones").map(strs),
        ammo: spec["ammo"].as_bool().unwrap_or(false),
        ..Default::default()
    };
    if let Some(pc) = spec.get("preClip") {
        let nif = Arc::new(parse_nif(&bytes_of(fx, pc["file"].as_str().unwrap())).unwrap());
        let node = pc["node"].as_str().unwrap().to_string();
        p.pre_transform = node_transform_of(&nif, &node);
        p.pre_clip = Some(PreClipSpec { nif, node });
    }
    p
}

fn asm_state(asm: &FpAssembly) -> Value {
    json!({
        "rows": h(&arm_piece_rows(&asm.pieces)),
        "positions": asm.pieces.iter().map(|p| fnv_f32(&p.positions)).collect::<Vec<_>>(),
        "normals": asm.pieces.iter().map(|p| p.normals.as_deref().map(fnv_f32)).collect::<Vec<_>>(),
        "sources": asm.pieces.iter().map(|p| p.source.as_deref().map(fnv_f32)).collect::<Vec<_>>(),
        "boxes": h(&asm.pieces.iter().map(|p| p.bbox).collect::<Vec<_>>()),
        "bounds": h(&asm.bounds),
    })
}

fn affine_t(a: &Affine) -> Value {
    json!({ "a": a.a, "t": a.t })
}

#[test]
fn assemblies_match() {
    let Some(fx) = load() else { return };
    let times: Vec<f64> = fx["spec"]["times"].as_array().unwrap().iter().map(f).collect();
    let clock_times: Vec<f64> = fx["spec"]["clockTimes"].as_array().unwrap().iter().map(f).collect();
    for (i, c) in fx["spec"]["asmCases"].as_array().unwrap().iter().enumerate() {
        let parts: Vec<FpPart> = c["parts"].as_array().unwrap().iter().map(|p| part_of(&fx, p)).collect();
        let mut asm = assemble_first_person_arm(&file(c["skel"].as_str().unwrap()), &parts, &[]).unwrap();
        let mut res = json!({ "ok": asm.ok, "error": asm.error, "notes": asm.notes, "effects": asm.effects.len() });
        if asm.ok {
            res["rest"] = asm_state(&asm);
            res["camera"] = json!(first_person_camera_ref(&asm.skeleton));
            res["mask"] = json!(blend_mask_bones(&asm.skeleton, "bip01 l clavicle"));
            let mut poses = vec![];
            if let Some(kf) = c["kf"].as_str() {
                let tracks = extract_tracks(&parse_nif(&file(kf)).unwrap());
                let accum = accum_root_ref(&asm.skeleton, &tracks);
                for &t in &times {
                    let o = PoseOpts {
                        tracks: Some(&tracks),
                        time: t,
                        accum_root: accum,
                        neck_pitch: t / 3.0,
                        neck_aim: 0.5,
                        neck_offset: Some(sneak_offset(t > 1.0, 10.0)),
                        skin: true,
                    };
                    pose_assembly(&mut asm, &o);
                    poses.push(asm_state(&asm));
                }
                let sweep = clip_sweep_times(&[], Some((0.0, 2.0)), 5);
                let mut pose_at = |a: &mut FpAssembly, t: f64| {
                    pose_assembly(
                        a,
                        &PoseOpts { tracks: Some(&tracks), time: t, accum_root: accum, ..Default::default() },
                    )
                };
                res["union"] = h(&clip_union_bounds(&mut asm, &mut pose_at, &sweep));
                pose_assembly(&mut asm, &PoseOpts::default());
                if let Some(rest) = asm.bounds {
                    let map = front_view_mapper(&rest, 320.0, 240.0, 8.0);
                    let at = |p: &[f32], k: usize| p.get(k).map_or(f64::NAN, |v| *v as f64);
                    let pts: Vec<[f64; 2]> = asm
                        .pieces
                        .iter()
                        .map(|p| map(at(&p.positions, 0), at(&p.positions, 1), at(&p.positions, 2)))
                        .collect();
                    res["mapper"] = h(&pts);
                }
            }
            res["poses"] = json!(poses);
            if c["clocks"].as_bool() == Some(true) {
                let mut clocks = vec![];
                for &t in &clock_times {
                    let moved = pose_part_clocks(&mut asm, t, t * 2.0, &WEAPON_CLOCK_SLOTS);
                    pose_assembly(&mut asm, &PoseOpts { time: t, ..Default::default() });
                    let gens: Vec<u32> = asm.pieces.iter().map(|p| p.source_gen).collect();
                    clocks.push(json!({ "moved": moved, "state": asm_state(&asm), "gens": gens }));
                }
                clocks.push(json!({ "moved": pose_part_clocks(&mut asm, 0.7, 0.7, &["shield"]) }));
                res["clocks"] = json!(clocks);
            }
        }
        assert_same(&res, &fx["assemblies"][i], &format!("assemblies[{i}]"));
    }
}

#[test]
fn creatures_match() {
    let Some(fx) = load() else { return };
    let want = &fx["creatures"];
    let tracks = extract_tracks(&parse_nif(&hex(want["clip"].as_str().unwrap())).unwrap());
    for name in ["plain", "normals", "noTriBip"] {
        let w = &want[name];
        let bytes = w["bytes"].as_str().unwrap();
        let mut asm = assemble_creature(&hex(bytes)).unwrap();
        let mut res = json!({
            "bytes": bytes, "ok": asm.ok, "error": asm.error, "notes": asm.notes, "dropped": asm.dropped,
            "effects": asm.effects.len(), "rest": asm_state(&asm),
        });
        let mut poses = vec![];
        for t in [0.0, 1.5, 2.35, 2.5, 4.0] {
            let accum = accum_root_ref(&asm.skeleton, &tracks);
            pose_assembly(
                &mut asm,
                &PoseOpts { tracks: Some(&tracks), time: t, accum_root: accum, ..Default::default() },
            );
            poses.push(asm_state(&asm));
        }
        res["poses"] = json!(poses);
        assert_same(&res, w, name);
    }
    assert_eq!(assemble_creature(&file("armfp.esm")).is_ok_and(|a| a.ok), want["junk"].as_bool().unwrap());
}

#[test]
fn part_clocks_match() {
    let Some(fx) = load() else { return };
    let want = &fx["partClocks"];
    let mut times: Vec<f64> = fx["spec"]["times"].as_array().unwrap().iter().map(f).collect();
    times.extend(fx["spec"]["clockTimes"].as_array().unwrap().iter().map(f));
    let mut files: Vec<(String, Vec<u8>)> = vec![];
    let mut names: Vec<String> = std::fs::read_dir(fixtures_dir())
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|n| n.ends_with(".nif") || n.ends_with(".kf"))
        .collect();
    names.sort();
    for n in names {
        files.push((n.clone(), file(&n)));
    }
    for (k, v) in fx["bows"].as_object().unwrap() {
        files.push((k.clone(), hex(v.as_str().unwrap())));
    }
    let mut seen = 0;
    for (name, bytes) in files {
        let Ok(nif) = parse_nif(&bytes) else {
            assert!(want.get(&name).is_none(), "{name}: the JS read it");
            continue;
        };
        let w = &want[&name];
        seen += 1;
        let pc = part_clock_of(&nif);
        let node_names = strs(&w["names"]);
        let nodes: Vec<Vec<Value>> = node_names
            .iter()
            .map(|n| {
                times
                    .iter()
                    .map(|&t| {
                        let a = node_affine_at(&nif, &pc, n, t, t + 1.0);
                        json!([node_clock_at(&nif, &pc, n, t, t + 1.0), a.as_ref().map(affine_t)])
                    })
                    .collect()
            })
            .collect();
        let batches = flatten_nif(&nif, &FlattenOpts::default()).map(|b| b.0).unwrap_or_default();
        let batches: Vec<Value> = batches
            .iter()
            .map(|b| {
                let poses: Vec<Value> = times
                    .iter()
                    .map(|&t| {
                        let mut out = vec![0.0f32; b.positions.len()];
                        let mut nrm = b.normals.as_ref().map(|n| vec![0.0f32; n.len()]);
                        if pose_part_batch(&nif, &pc, b, t, &mut out, nrm.as_deref_mut(), t + 0.25) {
                            json!([fnv_f32(&out), nrm.as_deref().map(fnv_f32)])
                        } else {
                            json!(false)
                        }
                    })
                    .collect();
                json!({ "moves": batch_moves(&pc, b), "poses": poses })
            })
            .collect();
        let got = json!({
            "names": node_names,
            "tracks": pc.tracks.keys().collect::<Vec<_>>(),
            "morphs": pc.morphs.keys().collect::<Vec<_>>(),
            "animated": pc.animated,
            "nodes": h(&nodes),
            "batches": batches,
        });
        assert_same(&got, w, &name);
    }
    assert_eq!(seen + 1, want.as_object().unwrap().len(), "every file the JS read");
    let cf =
        [(0, 1.0, 2.0), (0x20, 1.0, 2.0), (0x21, 3.0, 4.0), (0x10, 5.0, 6.0)].map(|(fl, v, t)| clock_for(fl, v, t));
    assert_same(&json!(cf), &want["clockFor"], "clockFor");
}

#[test]
fn item_map_matches() {
    let Some(fx) = load() else { return };
    let want = &fx["items"];
    let rr = extract_arm_records(&hex(fx["esm"].as_str().unwrap()), &ARM_GMST_IDS).unwrap();
    let colour_c = |c: &Clothing| colour_by_id(&c.id);
    let colour_a = |c: &Armor| colour_by_id(&c.id);
    let colour_w = |c: &Weapon| colour_by_id(&c.id);
    let mut clothing = vec![];
    for name in strs(&fx["spec"]["garments"]) {
        for dye in [None, Some(0), Some(2), Some(9), Some(12)] {
            for tier in [None, Some(0), Some(2), Some(3)] {
                for pick in [None, Some(0), Some(1), Some(5)] {
                    let co: Option<ColourOf<Clothing>> = if dye == Some(12) { None } else { Some(&colour_c) };
                    clothing.push(mw_clothing_record(&rr.clothes, &name, dye, co, tier, pick));
                }
            }
        }
    }
    let armor: Vec<ArmorPick> = want["armorCases"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| mw_armor_records(&rr.armors, c[0].as_i64().unwrap() as i32, Some(c[1].as_i64().unwrap() as i32)))
        .collect();
    let skin_rows: Vec<(String, Vec<String>)> = want["skinRows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| (r["slot"].as_str().unwrap().to_string(), strs(&r["bones"])))
        .collect();
    let mut worn = vec![];
    for l in want["loadouts"].as_array().unwrap() {
        let slot = |k: &str| {
            l.get(k).map(|v| DfItem {
                template_index: v[0].as_i64().map(|x| x as i32),
                material: v[1].as_i64().map(|x| x as i32),
                dye: v.get(2).and_then(Value::as_i64),
            })
        };
        let pieces = df_worn_equipment(&slot);
        let mut cases = vec![];
        for female in [false, true] {
            for beast in [false, true] {
                for helm_style in [None, Some("open")] {
                    let wear = if beast && helm_style.is_some() {
                        BeastWear { feet: "bare", helm: "refuse" }
                    } else {
                        BEAST_WEAR_WORN
                    };
                    let args = ComposeArgs {
                        pieces: pieces.clone(),
                        armors: &rr.armors,
                        clothes: &rr.clothes,
                        body_pool: &rr.parts,
                        female,
                        colour_of: Some(&colour_c),
                        helm_style,
                        beast,
                        beast_wear: wear,
                    };
                    let w = compose_worn_armor(&args);
                    cases.push(json!([
                        h(&w),
                        h(&fp_worn_adds(&w.adds)),
                        h(&compose_worn_modest(&args, false)),
                        h(&shadow_skin_rows(&skin_rows, &w.shadows))
                    ]));
                }
            }
        }
        worn.push(json!({ "pieces": h(&pieces), "armor": h(&df_worn_armor(&slot)), "cases": cases }));
    }
    let robe = werewolf_robe_of(&rr.clothes);
    let pick_weapon = |ws: &[Weapon], t: i32, m: &str| pick_weapon_record(ws, t, Some(m), None, None).cloned();
    let report_full = ReportArgs {
        weapons: Some(&rr.weapons),
        pick_weapon: Some(&pick_weapon),
        clothes: Some(&rr.clothes),
        armor_colour: Some(&colour_a),
        weapon_colour: Some(&colour_w),
        clothing_colour: Some(&colour_c),
    };
    let report_bare = ReportArgs {
        weapons: None,
        pick_weapon: None,
        clothes: None,
        armor_colour: None,
        weapon_colour: None,
        clothing_colour: None,
    };
    let got = json!({
        "armorCases": want["armorCases"],
        "loadouts": want["loadouts"],
        "skinRows": want["skinRows"],
        "coverage": h(&item_map_coverage()),
        "clothing": h(&clothing),
        "armor": h(&armor),
        "worn": worn,
        "robe": h(&robe),
        "robeGroup": ([false, true].map(|fe| robe.map(|r| h(&first_person_part_group(r, &rr.parts, fe))))),
        "tiers": (["common_shirt", "Expensive_x", "extravagant_", "exquisite", "mod_shirt", ""].map(clothing_tier_of)),
        "report": [h(&mw_item_report(&rr.armors, &report_bare)), h(&mw_item_report(&rr.armors, &report_full))],
    });
    assert_same(&got, want, "items");
}

#[test]
fn inspector_matches() {
    let Some(fx) = load() else { return };
    let want = &fx["inspector"];
    let rr = json!(extract_arm_records(&hex(fx["esm"].as_str().unwrap()), &ARM_GMST_IDS).unwrap());
    let with = |k: &str, v: Value| {
        let mut r = rr.clone();
        r[k] = v;
        r
    };
    let cases = [
        rr.clone(),
        with("version", json!(5)),
        with("statics", Value::Null),
        with("gmst", Value::Null),
        Value::Null,
        json!(7),
        json!({}),
    ];
    let mut got =
        json!({ "isArm": cases.iter().map(is_arm_records).collect::<Vec<_>>(), "isArmJson": is_arm_records(&rr) });
    let mut skeletons = serde_json::Map::new();
    for n in ["armskel.nif", "armskelx.nif", "armskelw.nif", "armskelcam.nif", "armfp.nif", "armfp.esm"] {
        let v = match skeleton_report(&file(n)) {
            Ok(r) => {
                json!({ "boneCount": r.bone_count, "names": r.names, "required": h(&check_required_bones(Some(&r))) })
            }
            Err(_) => json!({ "ok": false, "stage": "parse" }),
        };
        skeletons.insert(n.into(), v);
    }
    got["skeletons"] = Value::Object(skeletons);
    let mut previews = serde_json::Map::new();
    for n in ["armhand.nif", "armcuff.nif", "part.nif", "bowmesh.nif", "armfpidle.kf", "armfp.esm", "skinned.nif"] {
        let v = match parse_mesh_for_preview(&file(n)) {
            Ok(r) => {
                let mut v = json!(r);
                v["ok"] = json!(true);
                for (s, shape) in r.shapes.iter().enumerate() {
                    v["shapes"][s]["positions"] = json!(fnv_f32(&shape.positions));
                    v["shapes"][s]["indices"] = json!(dfo_mw::canon::fnv_u16(&shape.indices));
                }
                h(&v)
            }
            Err((stage, _)) => json!({ "ok": false, "stage": stage }),
        };
        previews.insert(n.into(), v);
    }
    got["previews"] = Value::Object(previews);
    let skel = build_skeleton(&parse_nif(&file("armfp.nif")).unwrap());
    let mut clips = serde_json::Map::new();
    for n in ["armfpidle.kf", "armfpweapon.kf", "armfpmove.kf", "armidle.kf", "armfp.esm"] {
        for group in ["Idle", "idle", "WeaponOneHand", "BowAndArrow", "Nope"] {
            for (si, sk) in [None, Some(&skel)].into_iter().enumerate() {
                let v = match clip_report(&file(n), sk, group, &ClipOpts::default()) {
                    Ok(r) => {
                        let binding = r.binding.as_ref().map(|(m, u, b)| {
                            let mut u = u.clone();
                            u.sort();
                            let matched: Vec<Value> =
                                m.iter().map(|(bone, r)| json!({ "bone": bone, "ref": r })).collect();
                            json!({ "matched": matched, "unmatchedTracks": u, "untrackedBones": b })
                        });
                        h(&json!({
                            "header": r.header,
                            "rawKeys": r.raw_keys,
                            "keys": r.keys,
                            "groups": r.groups,
                            "group": r.group,
                            "clip": r.clip.as_ref().map_or_else(|e| json!({ "error": e }), |c| json!(c)),
                            "loopStopFinite": r.loop_stop_finite,
                            "legacy": r.legacy.as_ref().map(|g| json!({ "start": g.start, "stop": g.stop, "loopStart": g.loop_start, "loopStop": g.loop_stop })),
                            "tracks": r.tracks,
                            "binding": binding,
                            "accumRoot": r.accum_root,
                        }))
                    }
                    Err(_) => json!({ "ok": false }),
                };
                clips.insert(format!("{n}|{group}|{si}"), v);
            }
        }
    }
    got["clips"] = Value::Object(clips);
    got["empty"] = json!(clip_report(&[], None, "Idle", &ClipOpts::default()).is_ok());
    let mut readers = serde_json::Map::new();
    let skeletons: Vec<Value> = FP_SKELETONS.iter().map(|(path, who)| json!({ "path": path, "who": who })).collect();
    readers.insert("skeletons".into(), h(&skeletons));
    let bsa = file("fixture.bsa");
    for (k, b) in [("whole", &bsa[..]), ("cut", &bsa[..40]), ("tiny", &bsa[..8]), ("nif", &file("armfp.nif")[..])] {
        let v = parse_bsa_index(b).map_or_else(|e| json!({ "error": e }), |i| h(&i));
        readers.insert(format!("bsa|{k}"), v);
    }
    let mut names: Vec<String> = std::fs::read_dir(fixtures_dir())
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|n| n.ends_with(".nif") || n.ends_with(".kf"))
        .collect();
    names.sort();
    for n in names {
        readers.insert(format!("scan|{n}"), h(&scan_nif_record_types(&file(&n))));
        readers.insert(format!("verdict|{n}"), h(&skin_verdict(&file(&n))));
    }
    got["readers"] = Value::Object(readers);
    assert_same(&got, want, "inspector");
}
