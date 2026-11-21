//! The rest window, the Grimoire dress and the drawn icons match the JS (conformance/assets/sysui_rest.mjs): the rest
//! window's rects, hits and lines, the dress's colour laws and words, the art tables, the game-grid mean, the icon
//! kit's paths, and the still drawings' JSON as the JS lays it out today.
use dfo_ui::image::UiImage;
use dfo_ui_systems::grimoire::{art, dress};
use dfo_ui_systems::icons;
use dfo_ui_systems::rest::{self, RestButton, RestVitals};
use serde_json::Value;

fn fixture() -> Option<Value> {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/sysui_rest.json");
    let text = std::fs::read_to_string(p).ok()?;
    Some(serde_json::from_str(&text).expect("fixture is JSON"))
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap()
}

fn rect(v: &Value) -> [f64; 4] {
    let a: Vec<f64> = v.as_array().unwrap().iter().map(f).collect();
    [a[0], a[1], a[2], a[3]]
}

fn fnv(s: &str) -> u64 {
    // the JS hashes UTF-16 code units; the JSON is ASCII
    let mut h: u32 = 0x811c9dc5;
    for b in s.encode_utf16() {
        h ^= b as u32;
        h = h.wrapping_mul(0x01000193);
    }
    h as u64
}

#[test]
fn rest_window_matches_the_js() {
    let Some(fx) = fixture() else { return };
    let r = &fx["rest"];
    assert_eq!(rect(&r["rects"]["while"]), rest::REST_WHILE);
    assert_eq!(rect(&r["rects"]["healed"]), rest::REST_HEALED);
    assert_eq!(rect(&r["rects"]["loiter"]), rest::REST_LOITER);
    assert_eq!(rect(&r["counter"]), rest::REST_COUNTER_RECT);
    assert_eq!(rect(&r["counterText"]), rest::REST_COUNTER_TEXT_RECT);
    assert_eq!(rect(&r["stop"]), rest::REST_STOP_RECT);
    assert_eq!(f(&r["counterX"]), rest::REST_COUNTER_X);
    assert_eq!(f(&r["panelY"]), rest::REST_PANEL_Y);
    let hits = r["hits"].as_array().unwrap();
    assert!(hits.len() > 500);
    for h in hits {
        let want = match h[3].as_str() {
            Some("while") => Some(RestButton::While),
            Some("healed") => Some(RestButton::Healed),
            Some("loiter") => Some(RestButton::Loiter),
            _ => None,
        };
        assert_eq!(rest::rest_button_at(f(&h[1]), f(&h[2]), f(&h[0])), want, "{h}");
    }
    for s in r["stops"].as_array().unwrap() {
        assert_eq!(rest::rest_stop_hit(f(&s[0]), f(&s[1])), s[2].as_bool().unwrap(), "{s}");
    }
    let v1 = RestVitals { health: 40.7, max_health: 80.0, fatigue: 12.0, magicka: 3.9 };
    let v2 = RestVitals { health: f64::NAN, max_health: 1e3, fatigue: -1.5, magicka: f64::NAN };
    assert_eq!(rest::rest_vitals_line(&v1), r["vitals"][0].as_str().unwrap());
    assert_eq!(rest::rest_vitals_line(&v2), r["vitals"][1].as_str().unwrap());
    assert_eq!(r["loiterOffer"], rest::LOITER_OFFER_LINE);
    assert_eq!(r["prompts"][0], rest::REST_PROMPT);
    assert_eq!(r["prompts"][1], rest::LOITER_PROMPT);
    assert_eq!(r["prompts"][2], rest::ILLEGAL_REST_WARNING);
    assert_eq!(r["promptMax"].as_u64().unwrap() as usize, rest::PROMPT_MAX_CHARS);
    assert_eq!(r["promptInitial"], rest::PROMPT_INITIAL);
}

#[test]
fn grimoire_dress_matches_the_js() {
    let Some(fx) = fixture() else { return };
    let d = &fx["dress"];
    let s = |v: &Value| v.as_str().map(str::to_string);
    for l in d["laws"].as_array().unwrap() {
        let c = l[0].as_str().unwrap();
        assert_eq!(dress::ink_colour(c), s(&l[1]), "ink {c}");
        assert_eq!(dress::wood_colour(c), s(&l[2]), "wood {c}");
        assert_eq!(dress::wood_wash(c), s(&l[3]), "woodWash {c}");
        assert_eq!(dress::wash_colour(c), s(&l[4]), "wash {c}");
        assert_eq!(dress::line_colour(c, false), s(&l[5]), "line {c}");
        assert_eq!(dress::line_colour(c, true), s(&l[6]), "shadow line {c}");
    }
    for p in d["snap"].as_array().unwrap() {
        assert_eq!(dress::snap_size(f(&p[0])) as u64, p[1].as_u64().unwrap());
    }
    for w in d["words"].as_array().unwrap() {
        let t = w[0].as_str().unwrap();
        assert_eq!(dress::is_cancel_word(t), w[1].as_bool().unwrap(), "cancel {t}");
        assert_eq!(dress::is_exit_word(t), w[2].as_bool().unwrap(), "exit {t}");
        assert_eq!(dress::is_attribute_word(t), w[3].as_bool().unwrap(), "attribute {t}");
        assert_eq!(dress::is_vital_word(t), w[4].as_bool().unwrap(), "vital {t}");
        assert_eq!(dress::dial_word(t), w[5].as_str(), "dial {t}");
    }
    for (k, v) in d["tones"].as_object().unwrap() {
        assert_eq!(dress::tone(k), v.as_str(), "{k}");
    }
    let rarity = d["rarity"].as_object().unwrap();
    assert_eq!(rarity.len(), dress::RARITY_INK.len());
    for (k, v) in dress::RARITY_INK {
        assert_eq!(rarity[*k], *v);
    }
}

#[test]
fn grimoire_art_tables_match_the_js() {
    let Some(fx) = fixture() else { return };
    let a = &fx["art"];
    let crops = a["crops"].as_array().unwrap();
    assert_eq!(crops.len(), art::GRIMOIRE_CROPS.len());
    for (c, j) in art::GRIMOIRE_CROPS.iter().zip(crops) {
        assert_eq!(c.name, j[0].as_str().unwrap());
        assert_eq!(c.img, j[1].as_str().unwrap());
        assert_eq!(c.bx.map(|v| v as f64), rect(&j[2]), "{}", c.name);
        let make = format!("{:?}", c.make).to_lowercase();
        assert_eq!(make, j[3].as_str().unwrap(), "{}", c.name);
        assert_eq!(c.crisp, j[4].as_bool().unwrap(), "{}", c.name);
        let clarity: Vec<Vec<f64>> =
            j[5].as_array().unwrap().iter().map(|p| p.as_array().unwrap().iter().map(f).collect()).collect();
        assert_eq!(c.clarity.iter().map(|p| p.to_vec()).collect::<Vec<_>>(), clarity, "{}", c.name);
        assert_eq!(c.contrast, f(&j[6]), "{}", c.name);
        let ns = art::native_size(c.name).unwrap();
        assert_eq!([ns[0] as f64, ns[1] as f64], [f(&j[7][0]), f(&j[7][1])], "{}", c.name);
    }
    for d in a["dials"].as_array().unwrap() {
        let n = d[0].as_str().unwrap();
        assert_eq!(art::dial_icon_box(n).unwrap(), rect(&d[1]), "{n}");
        let sz = art::dial_icon_size(n).unwrap();
        assert_eq!(sz, [f(&d[2][0]), f(&d[2][1])], "{n}");
        assert_eq!(art::dial_art_name(n), d[3].as_str().unwrap());
        let rows = art::dial_rows(n);
        let js: String = format!(
            "[{}]",
            rows.iter()
                .map(|r| format!("[{}]", r.iter().map(|[x, y]| format!("[{x},{y}]")).collect::<Vec<_>>().join(",")))
                .collect::<Vec<_>>()
                .join(",")
        );
        assert_eq!(fnv(&js), d[4].as_u64().unwrap(), "{n} rows");
    }
    for g in a["grids"].as_array().unwrap() {
        let gr = art::grimoire_grid(f(&g[0]), f(&g[1]), f(&g[2]));
        let j = &g[3];
        let want = [&j["gp"], &j["gq"], &j["gk"], &j["gs"], &j["cover"], &j["fit"]].map(|v| v.as_i64().unwrap());
        assert_eq!([gr.gp, gr.gq, gr.gk, gr.gs, gr.cover, gr.fit], want, "{g}");
        assert_eq!(art::desk_scale(f(&g[0]), f(&g[1])), f(&g[4]));
    }
    // the same made-up picture the JS cut down
    let mut pic = UiImage { width: 31, height: 20, rgba: vec![0; 31 * 20 * 4] };
    for (i, v) in pic.rgba.iter_mut().enumerate() {
        *v = ((i * 37 + (i >> 2) * 11) % 256) as u8;
    }
    let g = art::to_game_grid(&pic, art::NATIVE);
    assert_eq!((g.width as u64, g.height as u64), (a["grid"][0].as_u64().unwrap(), a["grid"][1].as_u64().unwrap()));
    let want: Vec<u8> = a["grid"][2].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as u8).collect();
    assert_eq!(g.rgba, want);
}

#[test]
fn icons_match_the_js() {
    let Some(fx) = fixture() else { return };
    let k = &fx["kit"];
    assert_eq!(icons::gear_path(32.0, 31.0, 20.4, 17.2, 12), k["gear"].as_str().unwrap());
    assert_eq!(icons::star_path(32.0, 32.0, 10.0, 4.5, 5, icons::STAR_UP), k["star"].as_str().unwrap());
    assert_eq!(icons::star_path(10.0, 12.0, 3.0, 1.0, 4, 0.3), k["star2"].as_str().unwrap());
    assert_eq!(icons::glint_path(48.0, 15.4, 4.4), k["glint"].as_str().unwrap());
    // art.json is the drawing the JS lays out today (rewrite it with SYSUI_WRITE_ICONS=1 when this fails)
    assert_eq!(fnv(icons::ART_JSON.trim_end()), fx["icons"]["hash"].as_u64().unwrap(), "src/icons/art.json is stale");
    let mut keys: Vec<&str> = fx["icons"]["keys"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
    keys.sort_unstable();
    assert_eq!(icons::icon_keys(), keys);
}
