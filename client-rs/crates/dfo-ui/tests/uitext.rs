//! Text layout and the HUD's screen maths match the JS (conformance/assets/uitext.mjs): every font's measures, glyph
//! quads, wraps and shadowed labels, the popup rows through their clock, the 320x200 mapping, and the compass, bar
//! and rounding rules.
use dfo_assets::fnt::FntFile;
use dfo_ui::hud::{bar_fill, compass_scroll, hud_scale, mathf_round, HudText};
use dfo_ui::native::{native_metrics, point_to_native};
use dfo_ui::text::{draw_text, measure_text, shadow_text, wrap_text, Font, Label};
use dfo_ui::{Quads, TexId};
use serde_json::Value;

fn fixture() -> Option<(std::path::PathBuf, Value)> {
    let arena2 = dfo_assets::arena2_path()?;
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/uitext.json");
    let text = std::fs::read_to_string(p).ok()?;
    Some((arena2, serde_json::from_str(&text).expect("fixture is JSON")))
}

fn read(arena2: &std::path::Path, name: &str) -> Vec<u8> {
    let hit = std::fs::read_dir(arena2)
        .unwrap()
        .filter_map(|e| e.ok())
        .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(name))
        .unwrap_or_else(|| panic!("ARENA2 has no {name}"));
    std::fs::read(hit.path()).unwrap()
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| panic!("not a number: {v}"))
}

fn same(a: f64, b: f64) -> bool {
    a == b || (a - b).abs() < 1e-9
}

/// Each recorded JS quad `[tex, x, y, w, h, u0, v0, u1, v1, r, g, b, a]` against ours.
fn check_quads(want: &Value, got: &Quads, ctx: &str) {
    let want = want.as_array().unwrap();
    assert_eq!(want.len(), got.len(), "{ctx}: quad count");
    for (i, (w, q)) in want.iter().zip(got).enumerate() {
        let w = w.as_array().unwrap();
        let ours =
            [q.x, q.y, q.w, q.h, q.uv[0], q.uv[1], q.uv[2], q.uv[3], q.color[0], q.color[1], q.color[2], q.color[3]];
        for (k, o) in ours.iter().enumerate() {
            assert!(same(f(&w[k + 1]), *o), "{ctx}: quad {i} field {k}: JS {} Rust {o}", w[k + 1]);
        }
        assert_eq!(w[0].is_null(), q.tex.is_none(), "{ctx}: quad {i} texture");
    }
}

#[test]
fn text_layout_matches_the_js() {
    let Some((arena2, fx)) = fixture() else {
        eprintln!("skipped: no ARENA2 or no fixture (node conformance/run-all.mjs)");
        return;
    };
    let fonts = fx["fonts"].as_object().unwrap();
    assert_eq!(fonts.len(), 5, "FONT0000..FONT0004");
    for (name, want) in fonts {
        let font = Font { fnt: FntFile::load(&read(&arena2, name)).unwrap(), tex: TexId(1) };
        let fnt = &font.fnt;
        assert_eq!(fnt.fixed_height as u64, want["fixedHeight"].as_u64().unwrap());
        for (i, d) in want["draws"].as_array().unwrap().iter().enumerate() {
            let text = d["text"].as_str().unwrap();
            let ctx = format!("{name} {text:?}");
            assert!(same(measure_text(fnt, text), f(&d["measure"])), "{ctx}: measure");
            let mut q = Quads::new();
            let adv = draw_text(&mut q, &font, text, 5.5, 7.0, 3.0, [0.25, 0.5, 0.75, 1.0]);
            assert!(same(adv, f(&d["advance"])), "{ctx}: advance");
            check_quads(&d["quads"], &q, &ctx);
            for (wi, lines) in want["wraps"][i].as_array().unwrap().iter().enumerate() {
                let width = [1.0, 20.0, 60.0, 120.0, 320.0][wi];
                let lines: Vec<&str> = lines.as_array().unwrap().iter().map(|l| l.as_str().unwrap()).collect();
                assert_eq!(wrap_text(fnt, text, width), lines, "{ctx}: wrap at {width}");
            }
        }
        for (si, s) in want["shadows"].as_array().unwrap().iter().enumerate() {
            let sc = &fx["screens"][si];
            let m = native_metrics(f(&sc["width"]), f(&sc["height"]));
            let mut q = Quads::new();
            let left = shadow_text(&mut q, &font, "Shadowed", m, 10.0, 20.0, Label::default());
            let centre = shadow_text(
                &mut q,
                &font,
                "Centred",
                m,
                0.0,
                40.0,
                Label { center_in: Some(320.0), shadow_offset: 2.0, scale: 0.5, ..Label::default() },
            );
            let red = Label { shadow_offset: 0.0, color: [1.0, 0.0, 0.0, 1.0], ..Label::default() };
            shadow_text(&mut q, &font, "No shadow", m, 3.0, 60.0, red);
            assert!(same(left, f(&s["left"])) && same(centre, f(&s["centre"])), "{name} screen {si}: widths");
            check_quads(&s["quads"], &q, &format!("{name} shadows on screen {si}"));
        }
        // the popup rows: nine said, a repeat dropped, then the clock run step by step
        let mut t = HudText::default();
        for i in 0..9 {
            t.say(&format!("Message number {i}"));
        }
        t.say("Message number 8");
        let steps = want["hudText"].as_array().unwrap();
        assert_eq!(steps.len(), 16, "{name}: popup steps");
        let dts = [0.5, 0.6, 0.3, 0.7, 1.4, 0.05, 2.5, 4.0];
        for (k, step) in steps.iter().enumerate() {
            // the clock steps, then uitext.mjs's POPUP_TAIL in its order
            match k {
                0 => {}
                1..=8 => t.tick(dts[k - 1]),
                9 => t.add("Alone", 0.5),
                10 => t.add("Alone", 3.0),
                11 => t.tick(3.5),
                12 => t.add("Second", 2.5),
                13 => t.add("  \t", 1.0),
                14 => t.tick(0.6),
                15 => t.tick(2.0),
                _ => panic!("a popup step the test does not replay: {}", step["what"]),
            }
            let ctx = format!("{name} popup {}", step["what"]);
            assert!(same(t.timer, f(&step["timer"])), "{ctx}: timer {} vs {}", t.timer, step["timer"]);
            assert!(same(t.next_pop_delay, f(&step["next"])), "{ctx}: next pop delay");
            let rows: Vec<&str> = step["rows"].as_array().unwrap().iter().map(|l| l.as_str().unwrap()).collect();
            assert_eq!(t.lines, rows, "{ctx}");
            let mut q = Quads::new();
            t.draw(&mut q, 960.0, 600.0, &font);
            check_quads(&step["quads"], &q, &ctx);
        }
    }
}

#[test]
fn screen_maths_match_the_js() {
    let Some((_, fx)) = fixture() else {
        eprintln!("skipped: no ARENA2 or no fixture (node conformance/run-all.mjs)");
        return;
    };
    for sc in fx["screens"].as_array().unwrap() {
        let (w, h) = (f(&sc["width"]), f(&sc["height"]));
        let m = native_metrics(w, h);
        assert_eq!((m.s, m.ox, m.oy), (f(&sc["m"]["s"]), f(&sc["m"]["ox"]), f(&sc["m"]["oy"])), "{w}x{h}");
        assert_eq!(hud_scale(w, h), f(&sc["hudScale"]), "{w}x{h}");
        for p in sc["points"].as_array().unwrap() {
            let got = point_to_native(m, f(&p[0]), f(&p[1]));
            match &p[2] {
                Value::Null => assert_eq!(got, None, "{w}x{h} {p}"),
                v => {
                    let (x, y) = got.unwrap_or_else(|| panic!("{w}x{h} {p}"));
                    assert!(same(x, f(&v[0])) && same(y, f(&v[1])), "{w}x{h} {p}");
                }
            }
        }
    }
    for c in fx["compass"].as_array().unwrap() {
        assert_eq!(compass_scroll(f(&c[0])), f(&c[1]), "heading {}", c[0]);
    }
    for r in fx["rounds"].as_array().unwrap() {
        assert_eq!(mathf_round(f(&r[0])), f(&r[1]), "round {}", r[0]);
    }
    for b in fx["fills"].as_array().unwrap() {
        let (ratio, v0, v1) = bar_fill(f(&b[0]), f(&b[1]));
        let w = &b[2];
        assert!(same(ratio, f(&w["ratio"])) && same(v0, f(&w["v0"])) && same(v1, f(&w["v1"])), "fill {b}");
    }
}
