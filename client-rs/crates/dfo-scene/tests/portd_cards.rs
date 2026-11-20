//! The card faces (`dfo_scene::card_faces`) and the atlases they paint against src/render/cardFaces.js,
//! iliacCardFaces.js, cardTableDraw.js, iliacTableDraw.js and gambitTableDraw.js (conformance/portd-cards.fixture.mjs):
//! every painter's canvas calls, number for number within 1e-9, the pure tables, and iliacTableDraw's renderer calls.
//! Skips without the fixture.

use std::path::PathBuf;

use dfo_scene::card_faces::house::{card_title, paint_back, paint_charge, paint_face};
use dfo_scene::card_faces::iliac::{
    emblem_keys, iliac_layout, paint_emblem, paint_iliac_back, paint_iliac_card, wrap_card_text, IliacCard, Layout,
};
use dfo_scene::card_faces::picture;
use dfo_scene::cards::iliac_table_draw::{
    iliac_atlas_cell, iliac_atlas_rows, iliac_cell_uv, iliac_cloth_cards, paint_iliac_atlas, IliacCmd, IliacPose,
    IliacTableDraw,
};
use dfo_scene::cards::table_draw::paint_atlas;
use dfo_scene::gambit_draw::canvas::{half_em, Ctx};
use dfo_scene::gambit_draw::{gambit_atlas_keys, gambit_cell_picture, paint_gambit_cell};
use serde_json::{json, Value};

fn fixture(name: &str) -> Option<Value> {
    let p =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("../../conformance/fixtures/portd-cards/{name}.json"));
    match std::fs::read_to_string(p) {
        Ok(s) => Some(serde_json::from_str(&s).expect("fixture is JSON")),
        Err(_) => {
            eprintln!("no fixture portd-cards/{name}.json: run `node conformance/portd-cards.fixture.mjs`; skipped");
            None
        }
    }
}

fn eq(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => {
            let (x, y) = (x.as_f64().unwrap(), y.as_f64().unwrap());
            (x - y).abs() <= 1e-9 * x.abs().max(y.abs()).max(1.0)
        }
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| eq(p, q)),
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| eq(v, w)))
        }
        _ => a == b,
    }
}

fn first_diff(path: String, a: &Value, b: &Value) -> Option<String> {
    match (a, b) {
        (Value::Array(x), Value::Array(y)) if x.len() == y.len() => {
            x.iter().zip(y).enumerate().find_map(|(i, (p, q))| first_diff(format!("{path}[{i}]"), p, q))
        }
        (Value::Array(x), Value::Array(y)) => {
            let i = x.iter().zip(y).position(|(p, q)| !eq(p, q)).unwrap_or(x.len().min(y.len()));
            Some(format!(
                "{path}: lengths {} vs {}; first differing at {i}: got {:?} want {:?}",
                x.len(),
                y.len(),
                x.get(i),
                y.get(i)
            ))
        }
        (Value::Object(x), Value::Object(y)) if x.len() == y.len() && x.keys().all(|k| y.contains_key(k)) => {
            x.iter().find_map(|(k, v)| first_diff(format!("{path}.{k}"), v, &y[k]))
        }
        _ if eq(a, b) => None,
        _ => Some(format!("{path}: got {a} want {b}")),
    }
}

fn same(what: &str, got: &Value, want: &Value) {
    assert!(eq(got, want), "{what}: {}", first_diff(String::new(), got, want).unwrap_or_default());
}

/// A context measuring as the fixture's recorder does (half an em to a letter).
fn calls(paint: impl FnOnce(&mut Ctx)) -> Value {
    let mut c = Ctx::with_measure(half_em);
    paint(&mut c);
    c.to_json()
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap()
}

#[test]
fn the_house_deck_paints_as_the_js() {
    let Some(fx) = fixture("house") else { return };
    for t in fx["titles"].as_array().unwrap() {
        assert_eq!(card_title(t[0].as_i64().unwrap()), t[1].as_str().unwrap());
    }
    for set in ["faces", "small"] {
        for row in fx[set].as_array().unwrap() {
            let c = row[0].as_i64().unwrap();
            let got = calls(|x| paint_face(x, c, f(&row[1]), f(&row[2])));
            same(&format!("{set} {c}"), &got, &row[3]);
        }
    }
    for row in fx["backs"].as_array().unwrap() {
        same("back", &calls(|x| paint_back(x, f(&row[0]), f(&row[1]))), &row[2]);
    }
    for row in fx["charges"].as_array().unwrap() {
        let k = row[0].as_str().unwrap();
        same(k, &calls(|x| paint_charge(x, k, 20.0, "#112233", "#f4ecd6")), &row[1]);
    }
}

fn layout_json(l: &Layout) -> Value {
    let r = |b: Option<dfo_scene::card_faces::iliac::Rect>| {
        b.map_or(Value::Null, |b| json!({"x": b.x, "y": b.y, "w": b.w, "h": b.h}))
    };
    let nf = l.name_font;
    json!({
        "u": l.u, "p": l.p, "tile": l.tile, "art": l.art.window,
        "frame": [l.frame.band, l.frame.studs, l.frame.double, l.frame.glow],
        "rim": {"mid": l.rim.mid, "width": l.rim.width, "inner": l.rim.inner},
        "studs": l.studs, "studR": l.stud_r, "win": r(Some(l.win)),
        "emblem": {"cx": l.emblem.cx, "cy": l.emblem.cy, "size": l.emblem.size},
        "banner": r(l.banner), "notch": l.notch, "nameBox": r(l.name_box),
        "nameFont": {"one": nf.one, "oneMin": nf.one_min, "two": nf.two, "twoMin": nf.two_min, "step": nf.step, "lh": nf.lh},
        "box": r(l.text_box),
        "gem": l.gem.map_or(Value::Null, |g| json!({"x": g.x, "y": g.y, "r": g.r})),
        "shield": l.shield.map_or(Value::Null, |s| json!({"x": s.x, "y": s.y, "hw": s.hw, "hh": s.hh})),
        "shape": l.shape,
    })
}

fn card_of(v: &Value) -> IliacCard<'_> {
    IliacCard {
        name: v["name"].as_str().unwrap_or(""),
        kind: v["kind"].as_str().unwrap_or(""),
        cost: v["cost"].as_i64().unwrap_or(0),
        power: v["power"].as_i64(),
        tier: v["tier"].as_str().unwrap_or(""),
        emblem: v["emblem"].as_str().unwrap_or(""),
    }
}

#[test]
fn the_iliac_faces_paint_as_the_js() {
    let Some(fx) = fixture("iliac") else { return };
    let keys: Vec<&str> = emblem_keys().collect();
    same("emblem keys", &json!(keys), &fx["keys"]);
    for row in fx["layouts"].as_array().unwrap() {
        let (kind, tier) = (row[0].as_str().unwrap(), row[1].as_str().unwrap());
        let l = iliac_layout(kind, tier, f(&row[2]), f(&row[3]), row[4].as_bool().unwrap());
        same(&format!("layout {kind} {tier} {} {}", row[2], row[4]), &layout_json(&l), &row[5]);
    }
    for row in fx["emblems"].as_array().unwrap() {
        let k = row[0].as_str().unwrap();
        same(k, &calls(|x| assert!(paint_emblem(x, k, 10.0, 20.0, 30.0, "#123456"))), &row[1]);
    }
    for row in fx["wrap"].as_array().unwrap() {
        let mut c = Ctx::with_measure(half_em);
        c.font(row[0].as_str().unwrap());
        let w = f(&row[2]);
        let got = wrap_card_text(&c, row[1].as_str().unwrap(), &|_| w);
        same("wrap", &json!(got), &row[3]);
    }
    for (i, row) in fx["cards"].as_array().unwrap().iter().enumerate() {
        let card = card_of(&row[0]);
        let words = (row[3]["rules"].as_str().unwrap(), row[3]["flavor"].as_str().unwrap());
        let got = calls(|x| paint_iliac_card(x, &card, f(&row[1]), f(&row[2]), words, row[4].as_bool().unwrap()));
        same(&format!("card {i} {} {}x{}", row[0], row[1], row[2]), &got, &row[5]);
    }
    for row in fx["backs"].as_array().unwrap() {
        same("iliac back", &calls(|x| paint_iliac_back(x, f(&row[0]), f(&row[1]))), &row[2]);
    }
}

#[test]
fn the_atlases_paint_as_the_js() {
    let Some(fx) = fixture("atlases") else { return };
    let keys = gambit_atlas_keys();
    assert_eq!(keys.len(), fx["gambit"].as_array().unwrap().len());
    for row in fx["gambit"].as_array().unwrap() {
        let k = row[0].as_str().unwrap();
        same(&format!("gambit cell {k}"), &calls(|x| assert!(paint_gambit_cell(x, k))), &row[1]);
    }
    same("cloth atlas", &calls(paint_atlas), &fx["cloth"]);
    same("iliac atlas", &calls(paint_iliac_atlas), &fx["iliacAtlas"]);
    let il = &fx["iliac"];
    same("cloth cards", &json!(iliac_cloth_cards().collect::<Vec<_>>()), &il["clothCards"]);
    assert_eq!(iliac_atlas_rows() as u64, il["rows"].as_u64().unwrap());
    for row in il["cells"].as_array().unwrap() {
        let cell = iliac_atlas_cell(row[0].as_str());
        same("cell", &json!(cell), &row[1]);
        same("uv", &json!(iliac_cell_uv(cell)), &row[2]);
    }
}

#[test]
fn the_iliac_table_draw_calls_the_renderer_as_the_js() {
    let Some(fx) = fixture("atlases") else { return };
    let il = &fx["iliac"];
    let mut d = IliacTableDraw::new();
    let mut ids: Vec<Option<String>> = Vec::new();
    let id_of = |ids: &mut Vec<Option<String>>, k: &Option<String>| ids.iter().position(|x| x == k).unwrap();
    for (frame, want) in il["frames"].as_array().unwrap().iter().zip(il["draws"].as_array().unwrap()) {
        let poses: Vec<IliacPose> = frame
            .as_array()
            .unwrap()
            .iter()
            .map(|p| IliacPose {
                card: p["card"].as_str().map(str::to_string),
                pos: [f(&p["pos"][0]), f(&p["pos"][1]), f(&p["pos"][2])],
                yaw: f(&p["yaw"]),
                roll: p["roll"].as_f64().unwrap_or(0.0),
            })
            .collect();
        let got: Vec<Value> = d
            .draw(&poses)
            .into_iter()
            .map(|c| match c {
                IliacCmd::Upload(p) => json!(["upload", p.width, p.height]),
                IliacCmd::Make(k, m) => {
                    ids.push(k);
                    json!(["make", ids.len() - 1, m.positions.len() / 3, m.uvs[..8].to_vec()])
                }
                IliacCmd::Draw(k, m) => json!(["draw", id_of(&mut ids, &k), m.to_vec(), true]),
                other => panic!("{other:?} in a draw"),
            })
            .collect();
        same("iliac draw", &json!(got), want);
    }
    assert_eq!(d.mesh_count() as u64, il["count"].as_u64().unwrap());
    let got: Vec<Value> = d
        .destroy()
        .into_iter()
        .map(|c| match c {
            IliacCmd::Destroy(k) => json!(["destroy", id_of(&mut ids, &k)]),
            IliacCmd::Release => json!(["release"]),
            other => panic!("{other:?} in destroy"),
        })
        .collect();
    same("iliac destroy", &json!(got), &il["destroyed"]);
}

/// The replay paints what the calls say: a King on the stock, a picture's frame dark at its edge, the back's water.
#[test]
fn the_faces_raster() {
    let at = |p: &dfo_scene::makers::paint::Picture, x: u32, y: u32| {
        let i = ((y * p.width + x) * 4) as usize;
        [p.rgba[i], p.rgba[i + 1], p.rgba[i + 2], p.rgba[i + 3]]
    };
    let king = picture(128, 180, |c| paint_face(c, 3 * 13 + 11, 128.0, 180.0));
    assert_eq!(at(&king, 4, 90)[3], 255);
    assert_eq!(at(&king, 64, 5), [0xf4, 0xec, 0xd6, 255], "the stock between the border and the crown's rule");
    let back = gambit_cell_picture("back").unwrap();
    assert!(at(&back, 0, 0)[3] < 255, "the back's rounded corner is clear");
    assert_eq!(at(&back, 6, 45), [0x16, 0x38, 0x4a, 255], "the Bay's deep water");
    let unit = gambit_cell_picture("u9").unwrap();
    assert_eq!(at(&unit, 32, 1)[..3], [0x8a, 0x74, 0x54], "the picture's bronze rim");
    assert!(gambit_cell_picture("nope").is_none());
    if std::env::var_os("PORTD_SHOTS").is_some() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/portd-shots");
        std::fs::create_dir_all(&dir).unwrap();
        let card = IliacCard {
            name: "Daedra Lord",
            kind: "prince",
            cost: 7,
            power: Some(9),
            tier: "gilded",
            emblem: "daedric",
        };
        let shots = [
            ("v2_king", king),
            ("v2_back", back),
            ("v2_unit", unit),
            ("v2_atlas", dfo_scene::cards::table_draw::atlas_picture()),
            ("v2_iliac_atlas", dfo_scene::cards::iliac_table_draw::iliac_atlas_picture()),
            (
                "v2_prince",
                picture(260, 371, |c| paint_iliac_card(c, &card, 260.0, 371.0, ("Deal 3 damage.", "Fear."), false)),
            ),
        ];
        for (name, p) in shots {
            let f = std::fs::File::create(dir.join(format!("{name}.png"))).unwrap();
            let mut e = png::Encoder::new(f, p.width, p.height);
            e.set_color(png::ColorType::Rgba);
            e.write_header().unwrap().write_image_data(&p.rgba).unwrap();
        }
    }
}
