//! The classic screens match the JS (conformance/assets/screens.mjs): every button rect, the bars' click values, the
//! message box's layout and quads, the talk windows' quads and option rows, the main menu's hits and quads, the
//! pause window drawn whole and with its quit box, and the inventory list scroller's hits, scrolls, labels and thumb.
use std::collections::HashMap;

use dfo_assets::fnt::FntFile;
use dfo_ui::charsheet::{rects as sheet, PAPERDOLL_ORIGIN, STATS_SELECT, STATS_SPINNER};
use dfo_ui::hud::Art;
use dfo_ui::inventory::{
    accessory_rect, apply_scroll, arrow_states, draw_stack_label, draw_target_icon, draw_thumb, rects as inv,
    scroller_hit, thumb_span, RailHit, ARMOR_LABEL_POS, INFO_LABEL, SCROLLBAR_H, SCROLLBAR_W, SCROLLBAR_Y,
};
use dfo_ui::menu::{
    bar_click_value, detail_bar_width, detail_click_value, pause_rects as pr, PauseState, PauseWindow, StartAction,
    StartWindow, TitleScreen, BAR_MAX, PAUSE_PANEL_Y, QUALITY_COUNT, START_BUTTONS, TICK_RECT,
};
use dfo_ui::msgbox::{
    draw_message_box, fit_box_rows, layout_message_box, BoxRow, MbButton, MsgBoxArt, BOX_FIT_W, DEFAULT_HIGHLIGHT_COLOR,
};
use dfo_ui::native::native_metrics;
use dfo_ui::talk::{ChoiceIntent, ChoiceOption, ChoiceWindow, TalkWindow};
use dfo_ui::text::Font;
use dfo_ui::{Quads, TexId};
use serde_json::Value;

fn fixture() -> Option<(std::path::PathBuf, Value)> {
    let arena2 = dfo_assets::arena2_path()?;
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/screens.json");
    let text = std::fs::read_to_string(p).ok()?;
    Some((arena2, serde_json::from_str(&text).expect("fixture is JSON")))
}

fn font(arena2: &std::path::Path, name: &str, tex: u32) -> Font {
    let hit = std::fs::read_dir(arena2)
        .unwrap()
        .filter_map(|e| e.ok())
        .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(name))
        .unwrap_or_else(|| panic!("ARENA2 has no {name}"));
    Font { fnt: FntFile::load(&std::fs::read(hit.path()).unwrap()).unwrap(), tex: TexId(tex) }
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| panic!("not a number: {v}"))
}

fn same(a: f64, b: f64) -> bool {
    a == b || (a - b).abs() < 1e-9
}

fn rect(v: &Value) -> [f64; 4] {
    let a = v.as_array().unwrap();
    [f(&a[0]), f(&a[1]), f(&a[2]), f(&a[3])]
}

/// The JS stub names each texture by its art; ours are numbered.
fn tex_ids() -> HashMap<String, TexId> {
    let mut m = HashMap::from([
        ("atlas".to_string(), TexId(0)),
        ("atlas4".to_string(), TexId(1)),
        ("OPTN00I0.IMG".to_string(), TexId(300)),
        ("PICK03I0.IMG".to_string(), TexId(301)),
        ("TITL00I0.IMG".to_string(), TexId(302)),
        ("INVE16I0.CIF:9".to_string(), TexId(310)),
        ("INVE16I0.CIF:2".to_string(), TexId(311)),
    ]);
    for i in 0..9 {
        m.insert(format!("spop:{i}"), TexId(100 + i));
    }
    for i in 0..21 {
        m.insert(format!("buttons:{i}"), TexId(200 + i));
    }
    m
}

fn check_quads(want: &Value, got: &Quads, ctx: &str) {
    let ids = tex_ids();
    let want = want.as_array().unwrap();
    assert_eq!(want.len(), got.len(), "{ctx}: quad count");
    for (i, (w, q)) in want.iter().zip(got).enumerate() {
        let w = w.as_array().unwrap();
        let ours =
            [q.x, q.y, q.w, q.h, q.uv[0], q.uv[1], q.uv[2], q.uv[3], q.color[0], q.color[1], q.color[2], q.color[3]];
        for (k, o) in ours.iter().enumerate() {
            assert!(same(f(&w[k + 1]), *o), "{ctx}: quad {i} field {k}: JS {} Rust {o}", w[k + 1]);
        }
        let tex = w[0].as_str().map(|n| *ids.get(n).unwrap_or_else(|| panic!("{ctx}: unknown texture {n}")));
        assert_eq!(tex, q.tex, "{ctx}: quad {i} texture");
    }
}

fn box_art() -> MsgBoxArt {
    let art = |tex: u32, w: f64, h: f64| Art { tex: TexId(tex), w, h };
    MsgBoxArt {
        slices: (0..9).map(|i| art(100 + i, 22.0, 22.0)).collect(),
        buttons: (0..21).map(|i| art(200 + i, 32.0, 16.0)).collect(),
    }
}

fn rows(v: &Value) -> Vec<BoxRow> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|r| match r.as_str() {
            Some(t) => BoxRow::centred(t),
            None => BoxRow {
                text: r["text"].as_str().unwrap().to_string(),
                center: r["center"].as_bool() != Some(false),
                highlight: r["highlight"].as_bool() == Some(true),
            },
        })
        .collect()
}

fn buttons(v: &Value) -> Vec<MbButton> {
    use MbButton::*;
    let all = [Accept, Reject, Cancel, Yes, No, Ok];
    v.as_array().unwrap().iter().map(|b| all[b.as_u64().unwrap() as usize]).collect()
}

fn canvases() -> [(f64, f64); 3] {
    [(960.0, 600.0), (1000.0, 640.0), (640.0, 400.0)]
}

#[test]
fn rects_match_the_js() {
    let Some((_, fx)) = fixture() else {
        eprintln!("skipped: no ARENA2 or no fixture (node conformance/run-all.mjs)");
        return;
    };
    let r = &fx["rects"];
    for (action, key) in [(StartAction::Load, "load"), (StartAction::NewGame, "newGame"), (StartAction::Exit, "exit")] {
        let ours = START_BUTTONS.iter().find(|(a, _)| *a == action).unwrap().1;
        assert_eq!(rect(&r["start"][key]), ours, "start {key}");
    }
    let p = &r["pause"];
    for (key, ours) in [
        ("save", pr::SAVE),
        ("load", pr::LOAD),
        ("exit", pr::EXIT),
        ("soundBar", pr::SOUND_BAR),
        ("musicBar", pr::MUSIC_BAR),
        ("detailBar", pr::DETAIL_BAR),
        ("fullScreen", pr::FULL_SCREEN),
        ("headBobbing", pr::HEAD_BOBBING),
        ("controls", pr::CONTROLS),
        ("continue", pr::CONTINUE),
        ("tick", TICK_RECT),
    ] {
        assert_eq!(rect(&p[key]), ours, "pause {key}");
    }
    assert_eq!(f(&p["barMax"]), BAR_MAX);
    assert_eq!(f(&p["panelY"]), PAUSE_PANEL_Y);
    assert_eq!(f(&p["qualityCount"]) as i32, QUALITY_COUNT);
    let s = &r["sheet"];
    for (key, ours) in [
        ("name", sheet::NAME),
        ("level", sheet::LEVEL),
        ("gold", sheet::GOLD),
        ("health", sheet::HEALTH),
        ("affiliations", sheet::AFFILIATIONS),
        ("primarySkills", sheet::SKILLS[0]),
        ("majorSkills", sheet::SKILLS[1]),
        ("minorSkills", sheet::SKILLS[2]),
        ("miscSkills", sheet::SKILLS[3]),
        ("inventory", sheet::INVENTORY),
        ("spellbook", sheet::SPELLBOOK),
        ("logbook", sheet::LOGBOOK),
        ("history", sheet::HISTORY),
        ("exit", sheet::EXIT),
    ] {
        assert_eq!(rect(&s[key]), ours, "sheet {key}");
    }
    for (key, ours) in [("select", STATS_SELECT), ("spinner", STATS_SPINNER)] {
        let v = &s[key];
        assert_eq!([f(&v["x"]), f(&v["y"]), f(&v["w"]), f(&v["h"]), f(&v["step"])], ours, "sheet {key}");
    }
    assert_eq!([f(&s["doll"][0]), f(&s["doll"][1])], PAPERDOLL_ORIGIN);
    let i = &r["inventory"];
    for (n, key) in ["tabWeapons", "tabMagic", "tabClothing", "tabIngredients"].iter().enumerate() {
        assert_eq!(rect(&i[key]), inv::TAB_RECTS[n], "inventory {key}");
    }
    for (key, ours) in [
        ("wagon", inv::WAGON),
        ("info", inv::INFO),
        ("equip", inv::EQUIP),
        ("remove", inv::REMOVE),
        ("use", inv::USE),
        ("gold", inv::GOLD),
        ("paperDoll", inv::PAPER_DOLL),
        ("localList", inv::LOCAL_LIST),
        ("remoteList", inv::REMOTE_LIST),
        ("localTargetIcon", inv::LOCAL_TARGET_ICON),
        ("remoteTargetIcon", inv::REMOTE_TARGET_ICON),
        ("exit", inv::EXIT),
        ("itemInfoPanel", inv::ITEM_INFO_PANEL),
        ("infoCutout", inv::INFO_CUTOUT),
    ] {
        assert_eq!(rect(&i[key]), ours, "inventory {key}");
    }
    let acc = i["accessories"].as_array().unwrap();
    assert_eq!(acc.len(), 12);
    for (n, a) in acc.iter().enumerate() {
        assert_eq!(rect(a), accessory_rect(n), "accessory {n}");
    }
    for (n, a) in i["armorLabels"].as_array().unwrap().iter().enumerate() {
        assert_eq!([f(&a[0]), f(&a[1])], ARMOR_LABEL_POS[n], "armour label {n}");
    }
    let il = &i["infoLabel"];
    assert_eq!([f(&il["x"]), f(&il["scale"]), f(&il["extraLeading"])], INFO_LABEL);
    let sc = &r["scroller"];
    assert_eq!([f(&sc["barY"]), f(&sc["barW"]), f(&sc["barH"])], [SCROLLBAR_Y, SCROLLBAR_W, SCROLLBAR_H]);
    for (x, v, d) in fx["bars"].as_array().unwrap().iter().map(|b| (f(&b[0]), f(&b[1]), f(&b[2]))) {
        assert!(same(bar_click_value(x), v), "barClickValue({x})");
        assert_eq!(detail_click_value(x, BAR_MAX) as f64, d, "detailClickValue({x})");
    }
    for (v, w) in fx["detailWidths"].as_array().unwrap().iter().enumerate() {
        assert!(same(detail_bar_width(v as f64), f(w)), "detailBarWidth({v})");
    }
}

#[test]
fn message_boxes_match_the_js() {
    let Some((arena2, fx)) = fixture() else {
        eprintln!("skipped: no ARENA2 or no fixture");
        return;
    };
    let cases = fx["boxCases"].as_array().unwrap();
    for (name, want) in fx["boxes"].as_object().unwrap() {
        let font = font(&arena2, name, 0);
        for (c, w) in cases.iter().zip(want["layouts"].as_array().unwrap()) {
            let b = layout_message_box(&font, rows(&c["rows"]), &buttons(&c["buttons"]));
            let ctx = format!("{name} {}", c["rows"]);
            assert_eq!(
                [b.x, b.y, b.w, b.h, b.text_y, b.text_w],
                [f(&w["x"]), f(&w["y"]), f(&w["w"]), f(&w["h"]), f(&w["textY"]), f(&w["textW"])],
                "{ctx}"
            );
            let wb: Vec<(u64, [f64; 4])> = w["buttons"]
                .as_array()
                .unwrap()
                .iter()
                .map(|x| (x[0].as_u64().unwrap(), [f(&x[1]), f(&x[2]), f(&x[3]), f(&x[4])]))
                .collect();
            let ob: Vec<(u64, [f64; 4])> = b.buttons.iter().map(|(id, r)| (*id as u64, *r)).collect();
            assert_eq!(ob, wb, "{ctx} buttons");
        }
        let fit = fit_box_rows(&font, rows(&fx["fitRows"]), BOX_FIT_W);
        let want_fit: Vec<String> =
            want["fit"].as_array().unwrap().iter().map(|r| r.as_str().unwrap().to_string()).collect();
        assert_eq!(fit.iter().map(|r| r.text.clone()).collect::<Vec<_>>(), want_fit, "{name} fitBoxRows");
    }
    let font = font(&arena2, "FONT0003.FNT", 0);
    let art = box_art();
    for ((w, h), draws) in canvases().into_iter().zip(fx["boxDraws"].as_array().unwrap()) {
        for (c, want) in cases.iter().zip(draws.as_array().unwrap()) {
            let mut q = Quads::new();
            let b = layout_message_box(&font, rows(&c["rows"]), &buttons(&c["buttons"]));
            draw_message_box(&mut q, &art, native_metrics(w, h), &font, &b, None, DEFAULT_HIGHLIGHT_COLOR);
            check_quads(want, &q, &format!("box {w}x{h} {}", c["rows"]));
        }
    }
}

#[test]
fn talk_windows_match_the_js() {
    let Some((arena2, fx)) = fixture() else {
        eprintln!("skipped: no ARENA2 or no fixture");
        return;
    };
    let font = font(&arena2, "FONT0003.FNT", 0);
    let text = fx["talkText"].as_str().unwrap();
    let art = box_art();
    for d in fx["talkDraws"].as_array().unwrap() {
        let (w, h, s) = (f(&d["width"]), f(&d["height"]), f(&d["s"]));
        let ctx = format!("{w}x{h} s{s}");
        let mut q = Quads::new();
        TalkWindow { text: text.to_string() }.draw(&mut q, &font, w, h, s);
        check_quads(&d["talk"], &q, &format!("talk {ctx}"));
        let opt = |code: &str, label: &str| ChoiceOption { code: code.into(), label: label.into() };
        let lines = vec![text.to_string(), String::new(), "Will you help?".to_string()];
        let mut win = ChoiceWindow::new(lines, vec![opt("KeyY", "Y - yes"), opt("KeyN", "N - no"), opt("Escape", "")]);
        let mut q = Quads::new();
        win.draw(&mut q, &font, w, h, s, Some(&art));
        check_quads(&d["choice"], &q, &format!("choice {ctx}"));
        for c in d["clicks"].as_array().unwrap() {
            let want = match c[2].as_str() {
                Some(code) => ChoiceIntent::Pick(code.to_string()),
                None => ChoiceIntent::None,
            };
            assert_eq!(win.click(f(&c[0]), f(&c[1])), want, "choice click {ctx} at {c}");
        }
        let notice = ["The shop is closed.", "Come back in the morning."].map(String::from).to_vec();
        let mut q = Quads::new();
        ChoiceWindow::new(notice, vec![]).draw(&mut q, &font, w, h, s, Some(&art));
        check_quads(&d["notice"], &q, &format!("notice {ctx}"));
    }
}

#[test]
fn main_menu_matches_the_js() {
    let Some((_, fx)) = fixture() else {
        eprintln!("skipped: no ARENA2 or no fixture");
        return;
    };
    let start = StartWindow { art: Some(Art { tex: TexId(301), w: 320.0, h: 200.0 }) };
    for hit in fx["startHits"].as_array().unwrap() {
        let want = match hit[2].as_str() {
            Some("load") => Some(StartAction::Load),
            Some("newGame") => Some(StartAction::NewGame),
            Some("exit") => Some(StartAction::Exit),
            _ => None,
        };
        assert_eq!(start.click(f(&hit[0]), f(&hit[1])), want, "start hit {hit}");
    }
    let title = TitleScreen { art: Some(Art { tex: TexId(302), w: 320.0, h: 200.0 }) };
    for ((w, h), d) in canvases().into_iter().zip(fx["menuDraws"].as_array().unwrap()) {
        let mut q = Quads::new();
        start.draw(&mut q, w, h);
        check_quads(&d["start"], &q, &format!("start {w}x{h}"));
        let mut q = Quads::new();
        title.draw(&mut q, w, h);
        check_quads(&d["title"], &q, &format!("title {w}x{h}"));
    }
}

struct Settings(Value, String);

impl PauseState for Settings {
    fn sound_volume(&self) -> f64 {
        f(&self.0["sound"])
    }
    fn music_volume(&self) -> f64 {
        f(&self.0["music"])
    }
    fn quality_level(&self) -> i32 {
        f(&self.0["quality"]) as i32
    }
    fn large_hud(&self) -> bool {
        self.0["largeHud"].as_bool().unwrap()
    }
    fn head_bobbing(&self) -> bool {
        self.0["headBobbing"].as_bool().unwrap()
    }
    fn version(&self) -> String {
        self.1.clone()
    }
}

#[test]
fn pause_window_matches_the_js() {
    let Some((arena2, fx)) = fixture() else {
        eprintln!("skipped: no ARENA2 or no fixture");
        return;
    };
    let font = font(&arena2, "FONT0003.FNT", 0);
    let st = Settings(fx["pauseState"].clone(), fx["pauseVersion"].as_str().unwrap().to_string());
    let p = &fx["rects"]["pause"];
    let art = Art { tex: TexId(300), w: f(&p["panelW"]), h: f(&p["panelH"]) };
    let boxes = box_art();
    for ((w, h), d) in canvases().into_iter().zip(fx["pauseDraws"].as_array().unwrap()) {
        let mut win = PauseWindow::new(art);
        let mut q = Quads::new();
        win.draw(&mut q, &st, w, h, &font, Some(&boxes));
        check_quads(&d["plain"], &q, &format!("pause {w}x{h}"));
        let px = ((320.0 - art.w) / 2.0f64).round();
        let asked = win.click(&st, px + pr::EXIT[0] + 2.0, PAUSE_PANEL_Y + pr::EXIT[1] + 2.0, Vec::new);
        assert_eq!(asked, dfo_ui::menu::PauseIntent::Click);
        let mut q = Quads::new();
        win.draw(&mut q, &st, w, h, &font, Some(&boxes));
        check_quads(&d["asked"], &q, &format!("pause quit box {w}x{h}"));
    }
}

#[test]
fn list_scroller_matches_the_js() {
    let Some((arena2, fx)) = fixture() else {
        eprintln!("skipped: no ARENA2 or no fixture");
        return;
    };
    for r in fx["rail"].as_array().unwrap() {
        let (len, scroll) = (r["len"].as_u64().unwrap() as usize, r["scroll"].as_u64().unwrap() as usize);
        let ctx = format!("len {len} scroll {scroll}");
        let span = thumb_span(scroll, len);
        match (&r["span"], span) {
            (Value::Null, None) => {}
            (v, Some((y, h))) => assert!(same(f(&v["y"]), y) && same(f(&v["h"]), h), "{ctx} span"),
            (v, s) => panic!("{ctx} span: JS {v} Rust {s:?}"),
        }
        let (up, down) = arrow_states(scroll, len);
        assert_eq!((r["arrows"]["up"] == "green", r["arrows"]["down"] == "green"), (up, down), "{ctx} arrows");
        let kinds = [RailHit::Up, RailHit::Down, RailHit::PageUp, RailHit::PageDown, RailHit::Thumb];
        for (k, want) in kinds.iter().zip(r["applied"].as_array().unwrap()) {
            assert_eq!(apply_scroll(scroll, *k, len) as u64, want.as_u64().unwrap(), "{ctx} applyScroll {k:?}");
        }
        for hit in r["hits"].as_array().unwrap() {
            let want = match hit[2]["kind"].as_str() {
                None => None,
                Some("up") => Some(RailHit::Up),
                Some("down") => Some(RailHit::Down),
                Some("page-up") => Some(RailHit::PageUp),
                Some("page-down") => Some(RailHit::PageDown),
                Some("thumb") => Some(RailHit::Thumb),
                Some("slot") => Some(RailHit::Slot(hit[2]["slot"].as_u64().unwrap() as usize)),
                Some(k) => panic!("unknown kind {k}"),
            };
            assert_eq!(scroller_hit(inv::LOCAL_LIST, f(&hit[0]), f(&hit[1]), scroll, len), want, "{ctx} hit {hit}");
        }
    }
    let font4 = font(&arena2, "FONT0004.FNT", 1);
    let font = font(&arena2, "FONT0003.FNT", 0);
    for ((w, h), want) in canvases().into_iter().zip(fx["invDraws"].as_array().unwrap()) {
        let m = native_metrics(w, h);
        let mut q = Quads::new();
        for (slot, n) in [(0, 1), (1, 2), (2, 37), (3, 1234)] {
            draw_stack_label(&mut q, m, &font4, inv::REMOTE_LIST, slot, n);
        }
        let bar = [inv::LOCAL_LIST[0] + 1.0, inv::LOCAL_LIST[1] + SCROLLBAR_Y, SCROLLBAR_W, SCROLLBAR_H];
        for (scroll, len) in [(0, 9), (5, 9), (0, 40), (36, 40), (3, 3)] {
            draw_thumb(&mut q, m, bar, thumb_span(scroll, len));
        }
        let bag = Art { tex: TexId(310), w: 37.0, h: 24.0 };
        draw_target_icon(&mut q, m, &font, inv::LOCAL_TARGET_ICON, Some(bag), "12/158");
        let ground = Art { tex: TexId(311), w: 70.0, h: 20.0 };
        draw_target_icon(&mut q, m, &font, inv::REMOTE_TARGET_ICON, Some(ground), "");
        check_quads(want, &q, &format!("inventory labels {w}x{h}"));
    }
}
