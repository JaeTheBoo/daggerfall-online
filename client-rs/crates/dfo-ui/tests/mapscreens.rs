//! The map and book screens match the JS (conformance/assets/mapscreens.mjs): the automap chrome's hit scan and its
//! press-hold machine over a scripted session in both tables, the micro-map and the town layout pictures, the travel
//! map's page and dot laws, the Find box's matches over MAPS.BSA's names, every book's layout and scroll, the
//! journal's page lines, the doll's backdrop choice, the dye law and the spellbook's rects.
use dfo_assets::book::BookFile;
use dfo_assets::fnt::FntFile;
use dfo_assets::maps::MapsFile;
use dfo_ui::automap::{
    build_exterior_layout, build_micro_map, compass_heading01, hit_chrome, AutomapChrome, Chrome, Drag, LayoutBlock,
    MicroBlock, Phase, Side, Table, ViewMode, CLASSIC_COLOURS, MICRO_BORDER, MICRO_INNER,
};
use dfo_ui::book::{layout_book_lines, place_book_labels, BookReader, EXIT, NEXT_PAGE, PREVIOUS_PAGE};
use dfo_ui::finder::DaggerfallDistance;
use dfo_ui::journal::{page_lines, rects as jr, JournalMode, JournalToken, TokenKind};
use dfo_ui::paperdoll::{apply_dye_to_index, paper_doll_background, DyeTarget};
use dfo_ui::spellbook::{rects as sr, PANEL_X, PANEL_Y, ROWS_DISPLAYED};
use dfo_ui::text::Font;
use dfo_ui::travelmap::{
    has_region_page, page_origin, pixel_color_index, rects as tr, region_map_names, region_map_scale, Filters,
};
use dfo_ui::TexId;
use serde_json::Value;

fn fixture() -> Option<(std::path::PathBuf, Value)> {
    let arena2 = dfo_assets::arena2_path()?;
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/mapscreens.json");
    let text = std::fs::read_to_string(p).ok()?;
    Some((arena2, serde_json::from_str(&text).expect("fixture is JSON")))
}

fn read(arena2: &std::path::Path, dir: Option<&str>, name: &str) -> Vec<u8> {
    let base = match dir {
        Some(d) => std::fs::read_dir(arena2)
            .unwrap()
            .filter_map(|e| e.ok())
            .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(d))
            .unwrap()
            .path(),
        None => arena2.to_path_buf(),
    };
    let hit = std::fs::read_dir(&base)
        .unwrap()
        .filter_map(|e| e.ok())
        .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(name))
        .unwrap_or_else(|| panic!("ARENA2 has no {name}"));
    std::fs::read(hit.path()).unwrap()
}

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| panic!("not a number: {v}"))
}

fn rect4(v: &Value) -> [f64; 4] {
    let a = v.as_array().unwrap();
    [f(&a[0]), f(&a[1]), f(&a[2]), f(&a[3])]
}

fn chrome_name(c: Chrome) -> &'static str {
    match c {
        Chrome::Panel => "panel",
        Chrome::Grid => "grid",
        Chrome::Forward => "forward",
        Chrome::Backward => "backward",
        Chrome::Left => "left",
        Chrome::Right => "right",
        Chrome::RotateLeft => "rotateLeft",
        Chrome::RotateRight => "rotateRight",
        Chrome::Upstairs => "upstairs",
        Chrome::Downstairs => "downstairs",
        Chrome::Exit => "exit",
        Chrome::Compass => "compass",
    }
}

/// The same script the JS part runs: [kind, phase|dt|dir, nx, ny, button].
const SCRIPT: &[(&str, &str, f64, f64, f64, i32)] = &[
    ("p", "move", 0.0, 110.0, 175.0, 0),
    ("t", "", 0.5, 0.0, 0.0, 0),
    ("t", "", 0.6, 0.0, 0.0, 0),
    ("p", "down", 0.0, 110.0, 175.0, 0),
    ("t", "", 0.016, 0.0, 0.0, 0),
    ("t", "", 0.016, 0.0, 0.0, 0),
    ("p", "down", 0.0, 196.0, 175.0, 2),
    ("p", "down", 0.0, 240.0, 175.0, 0),
    ("t", "", 0.016, 0.0, 0.0, 0),
    ("p", "up", 0.0, 110.0, 175.0, 0),
    ("t", "", 0.016, 0.0, 0.0, 0),
    ("p", "up", 0.0, 196.0, 175.0, 2),
    ("p", "down", 0.0, 196.0, 175.0, 2),
    ("p", "down", 0.0, 240.0, 175.0, 2),
    ("t", "", 0.016, 0.0, 0.0, 0),
    ("p", "up", 0.0, 240.0, 175.0, 2),
    ("p", "down", 0.0, 90.0, 180.0, 0),
    ("p", "up", 0.0, 90.0, 180.0, 0),
    ("p", "down", 0.0, 90.0, 180.0, 2),
    ("p", "up", 0.0, 100.0, 180.0, 2),
    ("p", "down", 0.0, 50.0, 180.0, 2),
    ("p", "up", 0.0, 50.0, 180.0, 2),
    ("p", "down", 0.0, 290.0, 180.0, 0),
    ("p", "up", 0.0, 290.0, 180.0, 0),
    ("w", "", -1.0, 90.0, 180.0, 0),
    ("w", "", 1.0, 90.0, 180.0, 0),
    ("w", "", 1.0, 110.0, 175.0, 0),
    ("p", "down", 0.0, 100.0, 100.0, 0),
    ("p", "move", 0.0, 104.0, 98.0, 0),
    ("w", "", -1.0, 90.0, 180.0, 0),
    ("p", "down", 0.0, 110.0, 175.0, 0),
    ("p", "up", 0.0, 106.0, 100.0, 0),
    ("t", "", 0.1, 0.0, 0.0, 0),
    ("p", "down", 0.0, 101.0, 101.0, 0),
    ("p", "up", 0.0, 101.0, 101.0, 0),
    ("p", "down", 0.0, 50.0, 60.0, 2),
    ("p", "move", 0.0, 40.0, 70.0, 2),
    ("p", "up", 0.0, 40.0, 70.0, 2),
    ("p", "down", 0.0, 50.0, 60.0, 1),
    ("p", "move", 0.0, 52.0, 50.0, 1),
    ("p", "up", 0.0, 52.0, 50.0, 1),
    ("p", "down", 0.0, 10.0, 60.0, 0),
    ("p", "up", 0.0, 10.0, 60.0, 0),
    ("t", "", 1.5, 0.0, 0.0, 0),
    ("p", "move", 0.0, 0.0, 199.0, 0),
    ("t", "", 1.2, 0.0, 0.0, 0),
];

fn run_chrome(table: Table, want: &Value) {
    let mut c = AutomapChrome::new(table);
    let want = want.as_array().unwrap();
    assert_eq!(want.len(), SCRIPT.len());
    for (i, ((kind, phase, a, nx, ny, b), w)) in SCRIPT.iter().zip(want).enumerate() {
        let verbs = |v: &Value| {
            v["verbs"].as_array().unwrap().iter().map(|s| s.as_str().unwrap().to_string()).collect::<Vec<_>>()
        };
        match *kind {
            "p" => {
                let ph = match *phase {
                    "down" => Phase::Down,
                    "move" => Phase::Move,
                    _ => Phase::Up,
                };
                let side = [Side::Left, Side::Middle, Side::Right][*b as usize];
                let o = c.pointer(ph, *nx, *ny, side);
                assert_eq!(o.verbs, verbs(w), "{table:?} step {i}");
                assert_eq!(o.sound, w["sound"].as_bool().unwrap(), "{table:?} step {i} sound");
                assert_eq!(o.double_click, w["doubleClick"].as_bool().unwrap(), "{table:?} step {i} double");
                let drag = o.drag.map(|d| match d {
                    Drag::Pan(x, y) => ("pan", x, y),
                    Drag::Rotate(x, y) => ("rotate", x, y),
                    Drag::Slice(x, y) => ("slice", x, y),
                });
                let wd = (!w["drag"].is_null())
                    .then(|| (w["drag"]["kind"].as_str().unwrap(), f(&w["drag"]["dx"]), f(&w["drag"]["dy"])));
                assert_eq!(
                    drag.map(|d| (d.0.to_string(), d.1, d.2)),
                    wd.map(|d| (d.0.to_string(), d.1, d.2)),
                    "step {i}"
                );
            }
            "w" => assert_eq!(c.wheel(*nx, *ny, *a), w["wheel"].as_str(), "{table:?} step {i} wheel"),
            _ => {
                let (v, tip) = c.tick(*a);
                assert_eq!(v, verbs(w), "{table:?} step {i}");
                assert_eq!(tip.map(chrome_name), w["tooltip"].as_str(), "{table:?} step {i} tooltip");
            }
        }
    }
}

#[test]
fn automap_chrome_matches_the_js() {
    let Some((_, fx)) = fixture() else { return };
    let ch = &fx["chrome"];
    for c in [Chrome::Panel, Chrome::Grid, Chrome::Exit, Chrome::Compass, Chrome::RotateLeft, Chrome::Downstairs] {
        let r = &ch["rects"][chrome_name(c)];
        let got = c.rect();
        assert_eq!([got.x, got.y, got.w, got.h], [f(&r["x"]), f(&r["y"]), f(&r["w"]), f(&r["h"])]);
    }
    let mut k = 0;
    let mut y = -1.0;
    while y < 201.0 {
        let mut x = -1.0;
        while x < 321.0 {
            assert_eq!(hit_chrome(x, y).map(chrome_name), ch["hits"][k].as_str(), "hit at ({x}, {y})");
            k += 1;
            x += 3.0;
        }
        y += 3.0;
    }
    run_chrome(Table::Dungeon, &ch["dungeon"]);
    run_chrome(Table::Exterior, &ch["exterior"]);
    for (deg, w) in [-725.0, -90.0, 0.0, 45.0, 359.5, 360.0, 721.0].iter().zip(ch["heading"].as_array().unwrap()) {
        assert!((compass_heading01(*deg) - f(w)).abs() < 1e-12);
    }
}

#[test]
fn micro_map_and_town_layout_match_the_js() {
    let Some((_, fx)) = fixture() else { return };
    let b = |x, z, n: &str| MicroBlock { x, z, name: n.into() };
    type Case = (Vec<MicroBlock>, Option<(f64, f64)>, Option<(f64, f64)>);
    let cases: Vec<Case> = vec![
        (vec![b(0, 0, "N0000001.RDB")], Some((10.0, 10.0)), Some((60.0, 30.0))),
        (
            vec![
                b(-1, -1, "B0000001.RDB"),
                b(0, -1, "N0000002.RDB"),
                b(1, 0, "W0000003.RDB"),
                b(2, 3, "B0000004.RDB"),
                b(8, 1, "N0000005.RDB"),
            ],
            Some((-40.0, -30.0)),
            Some((400.0, 60.0)),
        ),
        (vec![], None, None),
    ];
    for (i, (blocks, e, p)) in cases.iter().enumerate() {
        for (j, qol) in [true, false].into_iter().enumerate() {
            let want = &fx["micro"][i][j];
            let got = build_micro_map(blocks, *e, *p, qol, MICRO_INNER, MICRO_BORDER);
            match got {
                None => assert!(want.is_null()),
                Some(img) => {
                    assert_eq!((img.width as f64, img.height as f64), (f(&want["w"]), f(&want["h"])));
                    assert_eq!(fnv(&img.rgba), want["hash"].as_str().unwrap(), "micro {i} qol {qol}");
                }
            }
        }
    }
    let data: Vec<Vec<u8>> = (0..6)
        .map(|k: usize| (0..4096usize).map(|i| ((i * (k + 7) + k * 13 + (i >> 6)) & 0xff) as u8).collect())
        .collect();
    let blocks: Vec<LayoutBlock> =
        data.iter().enumerate().map(|(k, d)| LayoutBlock { x: k % 3, y: k / 3, auto_map: d }).collect();
    for (i, mode) in [ViewMode::Original, ViewMode::Extra, ViewMode::All].into_iter().enumerate() {
        let img = build_exterior_layout(3, 2, &blocks, mode, CLASSIC_COLOURS);
        assert_eq!(fnv(&img.rgba), fx["layout"][i]["hash"].as_str().unwrap(), "layout {mode:?}");
    }
}

#[test]
fn travel_map_laws_match_the_js() {
    let Some((_, fx)) = fixture() else { return };
    let t = &fx["travel"];
    for r in 0..71 {
        let w = &t["regions"][r];
        let names: Vec<String> = w["names"].as_array().unwrap().iter().map(|n| n.as_str().unwrap().into()).collect();
        assert_eq!(region_map_names(r as i32), names);
        assert_eq!(has_region_page(r as i32), w["page"].as_bool().unwrap(), "page {r}");
        assert_eq!(region_map_scale(r as i32), f(&w["scale"]));
    }
    let mut k = 0;
    for ty in 0..17u32 {
        for c in 0..16 {
            let fl = Filters { dungeons: c & 1 != 0, temples: c & 2 != 0, homes: c & 4 != 0, towns: c & 8 != 0 };
            let want = t["colorIndex"][k].as_i64().unwrap();
            assert_eq!(pixel_color_index(ty, fl).map_or(-1, |i| i as i64), want, "type {ty} filters {c}");
            k += 1;
        }
    }
    for (name, xy) in t["offsets"].as_object().unwrap() {
        assert_eq!(page_origin(name), Some((f(&xy[0]) as i32, f(&xy[1]) as i32)));
    }
    let b = &t["buttons"];
    for (r, n) in [(tr::EXIT, "exit"), (tr::FIND, "find"), (tr::TOWNS, "towns"), (tr::VERTICAL_ARROW, "verticalArrow")]
    {
        assert_eq!(r, rect4(&b[n]));
    }
}

#[test]
fn find_box_matches_the_js() {
    let Some((arena2, fx)) = fixture() else { return };
    let (m, c, p) =
        (read(&arena2, None, "MAPS.BSA"), read(&arena2, None, "CLIMATE.PAK"), read(&arena2, None, "POLITIC.PAK"));
    let maps = MapsFile::new(&m, &c, &p).unwrap();
    let queries = ["daggerfall", "Dagerfal", "castle", "the", "wayrest", "Glenpoint Foundry", "xyz", "old", "st", " "];
    for w in fx["find"].as_array().unwrap() {
        let region = maps.region(w["region"].as_u64().unwrap() as usize).unwrap();
        let d = DaggerfallDistance::new(&region.map_names);
        for (q, wq) in queries.iter().zip(w["queries"].as_array().unwrap()) {
            let got = d.find_best_matches(q, 1000);
            assert_eq!(got.len() as u64, wq["count"].as_u64().unwrap(), "{q}");
            for (g, x) in got.iter().zip(wq["top"].as_array().unwrap()) {
                assert_eq!(fnv(g.text.as_bytes()), x[0].as_str().unwrap(), "{q}");
                assert!((g.relevance - f(&x[1])).abs() < 1e-12, "{q}: {} vs {}", g.relevance, x[1]);
            }
        }
    }
}

#[test]
fn books_lay_out_and_scroll_as_the_js() {
    let Some((arena2, fx)) = fixture() else { return };
    let font = |n: &str| Font { fnt: FntFile::load(&read(&arena2, None, &format!("{n}.FNT"))).unwrap(), tex: TexId(0) };
    let def = font("FONT0003");
    let faces: Vec<Font> =
        ["FONT0000", "FONT0001", "FONT0002", "FONT0003", "FONT0004"].iter().map(|n| font(n)).collect();
    let font_for = |x: i32| if (1..=5).contains(&x) { &faces[x as usize - 1] } else { &def };
    let books = fx["books"].as_object().unwrap();
    assert!(books.len() > 50);
    let amounts: Vec<f64> = [24.0, -24.0, -24.0, -24.0, 24.0]
        .into_iter()
        .chain(std::iter::repeat_n(-24.0, 40))
        .chain([24.0, 24.0])
        .collect();
    for (name, w) in books {
        let bytes = read(&arena2, Some("BOOKS"), name);
        let b = BookFile::load(&bytes).unwrap();
        let lines = layout_book_lines(&b);
        assert_eq!(lines.len() as u64, w["lines"].as_u64().unwrap(), "{name}");
        let s: Vec<String> =
            lines.iter().map(|l| format!("{}\u{1}{}\u{1}{}", l.text, if l.center { 1 } else { 0 }, l.font)).collect();
        assert_eq!(fnv(s.join("\u{2}").as_bytes()), w["linesHash"].as_str().unwrap(), "{name} lines");
        let (placed, max_h) = place_book_labels(&lines, &font_for);
        assert_eq!(max_h, f(&w["maxHeight"]), "{name}");
        let s: Vec<String> =
            placed.iter().map(|p| format!("{}|{}|{}|{}", p.y, p.h, p.row_h, p.rows.join("\u{3}"))).collect();
        assert_eq!(fnv(s.join("\u{2}").as_bytes()), w["placedHash"].as_str().unwrap(), "{name} placed");
        let mut r = BookReader::new(lines, &font_for);
        for (a, st) in amounts.iter().zip(w["steps"].as_array().unwrap()) {
            r.scroll_book(*a);
            assert_eq!((r.scroll, r.current_page as f64), (f(&st[0]), f(&st[1])), "{name}");
        }
    }
    let br = &fx["bookRects"];
    assert_eq!(
        (NEXT_PAGE, PREVIOUS_PAGE, EXIT),
        (rect4(&br["nextPage"]), rect4(&br["previousPage"]), rect4(&br["exit"]))
    );
}

#[test]
fn journal_pages_match_the_js() {
    let Some((_, fx)) = fixture() else { return };
    let j = &fx["journal"];
    for (r, n) in [(jr::DIALOG, "dialog"), (jr::UP_ARROW, "upArrow"), (jr::EXIT, "exit"), (jr::LOG, "log")] {
        assert_eq!(r, rect4(&j["rects"][n]));
    }
    let t = |kind, s: &str| JournalToken { kind, text: s.into() };
    let entries: Vec<Vec<JournalToken>> = (0..9)
        .map(|i| {
            let mut e = vec![t(TokenKind::Highlight, &format!("Head {i}"))];
            for k in 0..i % 5 {
                e.push(t(if k % 2 == 1 { TokenKind::Text } else { TokenKind::NewLine }, &format!("row {i}.{k}")));
            }
            e.extend([t(TokenKind::Question, "Q?"), t(TokenKind::Answer, "A."), t(TokenKind::Other, "x")]);
            e
        })
        .collect();
    for w in j["pages"].as_array().unwrap() {
        let mode = match w["mode"].as_str().unwrap() {
            "activeQuests" => JournalMode::ActiveQuests,
            "finishedQuests" => JournalMode::FinishedQuests,
            "notebook" => JournalMode::Notebook,
            _ => JournalMode::Messages,
        };
        let list = if mode == JournalMode::Messages { &entries[..3] } else { &entries[..] };
        let (lines, map) = page_lines(list, mode, w["current"].as_u64().unwrap() as usize);
        let want = w["lines"].as_array().unwrap();
        assert_eq!(lines.len(), want.len(), "{mode:?}");
        for (l, x) in lines.iter().zip(want) {
            assert_eq!(l.text, x[0].as_str().unwrap());
            let c = x[1].as_array().unwrap();
            assert!(l.color.iter().zip(c).all(|(a, b)| (a - f(b)).abs() < 1e-12), "{mode:?} {}", l.text);
        }
        let wm: Vec<i32> = w["map"].as_array().unwrap().iter().map(|v| v.as_i64().unwrap() as i32).collect();
        assert_eq!(map, wm, "{mode:?}");
    }
}

#[test]
fn doll_backdrops_dyes_and_spellbook_rects_match_the_js() {
    let Some((_, fx)) = fixture() else { return };
    let mut k = 0;
    for region in [-1, 0, 5, 17, 23, 61, 62, 63, 66, 70, 71] {
        for (en, town, dun, grave) in [
            (false, true, false, false),
            (true, false, false, false),
            (true, true, false, false),
            (true, false, true, false),
            (true, false, false, true),
        ] {
            let got = paper_doll_background("SCBG09I0.IMG", en, region, town, dun, grave);
            assert_eq!(got, fx["backgrounds"][k].as_str().unwrap(), "region {region}");
            k += 1;
        }
    }
    let mut dye = Vec::new();
    for target in [DyeTarget::Clothing, DyeTarget::WeaponsAndArmor] {
        for d in 0..26u8 {
            for i in 0..=255u8 {
                dye.push(apply_dye_to_index(i, d, target));
            }
        }
    }
    assert_eq!(fnv(&dye), fx["dyeHash"].as_str().unwrap());
    let s = &fx["spellbook"];
    for (r, n) in [
        (sr::MAIN, "main"),
        (sr::LIST, "list"),
        (sr::EXIT, "exit"),
        (sr::SCROLL_BAR, "scrollBar"),
        (sr::SPELL_ICON, "spellIcon"),
        (sr::TARGET_ICON, "targetIcon"),
        (sr::DELETE_OR_BUY, "deleteOrBuy"),
    ] {
        assert_eq!(r, rect4(&s["rects"][n]), "{n}");
    }
    for (i, e) in sr::EFFECT.iter().enumerate() {
        assert_eq!(*e, rect4(&s["rects"]["effect"][i]));
    }
    assert_eq!(
        (PANEL_X, PANEL_Y, ROWS_DISPLAYED as f64),
        (f(&s["layout"]["x"]), f(&s["layout"]["y"]), f(&s["layout"]["rowsDisplayed"]))
    );
}
