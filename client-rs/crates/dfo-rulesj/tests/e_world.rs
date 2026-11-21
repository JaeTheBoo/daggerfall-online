//! The farms' windmills, the curated temple summoners and the line's own bodies against the JS
//! (conformance/dfo-rulesj/e_world.mjs). The mill and curate cases take their index from the order the JS wrote them.
mod common;

use common::{check, f, num};
use serde_json::{json, Map, Value};

use dfo_rulesj::curated_people::{
    curate_block_people, curated_summoners_of, summoner_factions, CuratedBlock, CuratedPerson,
    CURATED_TEMPLE_SUMMONERS, TEMPLE_SUMMONER_VENDOR,
};
use dfo_rulesj::family_bodies::{family_peer_id, family_shown, family_stands, family_talk_seed};
use dfo_rulesj::windmills::{
    advance_machinery, advance_rotor, machinery_child_pos, mill_sound_position, mount_machinery_child, mount_rotor,
    rotor_matrix, rotor_phase, rotor_rate, skinned_body, wind_speed, CALM_ROTOR_DEG_PER_SEC, FURL_DEG_PER_SEC,
    MACHINERY, MILL_SOUND_CLIP, MILL_SOUND_MAX, MILL_SOUND_REF, MILL_SOUND_VOLUME, ROTOR_AXIS, ROTOR_GAIN, ROTOR_HUB,
    ROTOR_SIGN, STALL_WIND,
};
use dfo_scene::mat::{trs, Mat4};
use dfo_scene::windmill::BODY;

fn v3(v: &Value) -> [f64; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}
fn wind(v: &Value) -> Option<[f64; 2]> {
    v.as_array().map(|w| [f(&w[0]), f(&w[1])])
}
fn mat(m: &Mat4) -> Value {
    m.iter().map(|x| num(f64::from(*x))).collect()
}
fn axis(v: &Value) -> char {
    v.as_str().unwrap().chars().next().unwrap()
}
fn person(p: &CuratedPerson) -> Value {
    json!({ "position": p.position, "xPos": p.x_pos, "yPos": p.y_pos, "zPos": p.z_pos, "factionID": p.faction_id,
        "flags": p.flags, "textureArchive": p.texture_archive, "textureRecord": p.texture_record })
}

/// The JS case's block: each record's interior (its people, made when first needed) and header count.
struct Block {
    spec: Vec<Value>,
    people: Vec<Option<Vec<Value>>>,
    counts: Vec<Option<f64>>,
}
impl CuratedBlock for Block {
    fn has_interior(&self, record: usize) -> bool {
        self.spec.get(record).is_some_and(|s| s["interior"] == true)
    }
    fn building_faction(&self, record: usize) -> Option<f64> {
        self.spec.get(record).map(|s| f(&s["faction"]))
    }
    fn people_factions(&self, record: usize) -> Vec<f64> {
        self.people[record].iter().flatten().map(|p| f(&p["factionID"])).collect()
    }
    fn push_person(&mut self, record: usize, p: &CuratedPerson) {
        let mut v = person(p);
        v["textureBitfield"] = json!(p.texture_bitfield());
        let people = self.people[record].get_or_insert_with(Vec::new);
        people.push(v);
        if let Some(c) = self.counts[record].as_mut() {
            *c = people.len() as f64;
        }
    }
}

#[test]
fn e_world() {
    let (mut mill_i, mut curate_k) = (0usize, 0usize);
    check("e_world.json", 90, |name, a| match name {
        "millConsts" => json!({
            "axis": ROTOR_AXIS.to_string(), "sign": ROTOR_SIGN, "hub": ROTOR_HUB,
            "sound": { "clip": MILL_SOUND_CLIP, "volume": MILL_SOUND_VOLUME, "refDistance": MILL_SOUND_REF,
                "maxDistance": MILL_SOUND_MAX, "distanceModel": "inverse" },
            "calm": CALM_ROTOR_DEG_PER_SEC, "stall": STALL_WIND, "furl": FURL_DEG_PER_SEC, "gain": ROTOR_GAIN,
            "machinery": MACHINERY.iter().map(|c| json!({ "name": c.name, "position": c.position,
                "rotation": c.rotation, "axis": c.axis.to_string(), "degPerSec": c.deg_per_sec })).collect::<Vec<_>>(),
        }),
        "rotorRate" => json!([num(wind_speed(wind(&a[0]))), num(rotor_rate(wind(&a[0])))]),
        "rotorPhase" => num(rotor_phase(f(&a[0]), f(&a[1]))),
        "advanceRotor" => {
            let mut angle = f(&a[0]);
            let dt = if a[1].is_null() { f64::NAN } else { f(&a[1]) };
            num(advance_rotor(&mut angle, dt, wind(&a[2])))
        }
        "mill" => {
            let (t, yaw, ang, ax) = (v3(&a[0]), f(&a[1]), f(&a[2]), axis(&a[3]));
            let model = trs(t, 0.0, yaw, 0.0, [1.0; 3]);
            let i = mill_i as f64;
            mill_i += 1;
            let kids: Vec<Value> = MACHINERY
                .iter()
                .map(|c| {
                    let mut st = ang;
                    json!({ "m": mat(&mount_machinery_child(&model, c, ang)),
                        "pos": machinery_child_pos(&model, c).map(num),
                        "adv": num(advance_machinery(&mut st, 0.37 * i, c)) })
                })
                .collect();
            json!({ "sound": mill_sound_position(&model).map(num), "mount": mat(&mount_rotor(&model, ROTOR_HUB, ang, ax)),
                "matrix": mat(&rotor_matrix(&model, ROTOR_HUB, ang, ax)), "kids": kids })
        }
        "skinnedBody" => {
            let body: Vec<[u32; 2]> = BODY.sub_meshes.iter().map(|s| [s[0], s[1]]).collect();
            json!(skinned_body(&body, f(&a[0]) as u32, a[1] == true))
        }
        "curatedTable" => json!({
            "vendor": TEMPLE_SUMMONER_VENDOR, "factions": summoner_factions(),
            "rows": CURATED_TEMPLE_SUMMONERS.iter().map(|r| json!({ "vendor": TEMPLE_SUMMONER_VENDOR, "block": r.block,
                "record": r.record, "deity": r.deity, "person": person(&r.person) })).collect::<Vec<_>>(),
        }),
        "summonersOf" => {
            json!(curated_summoners_of(a[0].as_str().unwrap(), a[1].as_str().unwrap())
                .iter()
                .map(|r| r.record)
                .collect::<Vec<_>>())
        }
        "curate" => {
            let k = curate_k;
            curate_k += 1;
            let spec = a[1].as_array().unwrap().clone();
            let people = spec
                .iter()
                .map(|s| {
                    let ps = s["people"].as_array().unwrap();
                    (s["interior"] == true && (!ps.is_empty() || k % 2 == 1))
                        .then(|| ps.iter().map(|p| json!({ "factionID": p })).collect())
                })
                .collect();
            let counts = spec.iter().map(|s| (s["interior"] == true && s["header"] == true).then_some(0.0)).collect();
            let mut b = Block { spec, people, counts };
            let stood = curate_block_people(&mut b, a[0].as_str().unwrap(), a[2].as_str().unwrap());
            json!({ "stood": stood, "people": b.people, "counts": b.counts })
        }
        "familyPeerId" => json!(family_peer_id(a[0].as_str().unwrap())),
        "familyShown" => {
            let yaw = if a[1].is_null() { None } else { Some(f(&a[1])) };
            let s = family_shown(v3(&a[0]), yaw, a[2] == true, f(&a[3]));
            let mut o = Map::new();
            for (k, v) in [("x", s.x), ("y", s.y), ("z", s.z), ("yaw", s.yaw), ("mv", f64::from(s.mv))] {
                o.insert(k.into(), num(v));
            }
            if let Some(st) = s.st {
                o.insert("st".into(), num(st));
            }
            Value::Object(o)
        }
        "familyRoom" => {
            let (mut rest, mut seats) = (Vec::new(), Vec::new());
            for m in a[0].as_array().unwrap() {
                let id = m[1].as_str().unwrap();
                if family_stands(m[2] == true, m[3] == true) {
                    seats.push(json!([id, family_talk_seed(id)]));
                } else {
                    rest.push(m[0].clone());
                }
            }
            json!({ "rest": rest, "size": seats.len(), "seats": seats })
        }
        _ => panic!("unknown case {name}"),
    });
}
