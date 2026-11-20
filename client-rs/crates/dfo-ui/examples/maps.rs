//! `cargo run -p dfo-ui --example maps -- <out-dir> <prefix>`: the map and book screens over real ARENA2 data, drawn
//! offscreen and written as `<prefix>-<screen>.png`: the dungeon automap (a dungeon's block plan and micro-map), the
//! town map (Daggerfall's layout), the travel map (the province map, then a region page with its dots), the journal,
//! the notebook, the spellbook, a book and the composed paper doll. Needs ARENA2 (`sh tools/fetch-data.sh`).
use std::collections::HashMap;

/// A region's shown names, each with its Bay pixel.
type Places = Vec<(String, (i32, i32))>;

use dfo_assets::blocks::{block_auto_map, BlocksFile};
use dfo_assets::cifrci::CifRciFile;
use dfo_assets::fnt::FntFile;
use dfo_assets::img::ImgFile;
use dfo_assets::maps::{longitude_latitude_to_map_pixel, MapsFile};
use dfo_assets::palette::DfPalette;
use dfo_render::{Gpu, OFFSCREEN_FORMAT};
use dfo_ui::automap::{
    build_exterior_layout, build_micro_map, draw_window, rasterize_plan, AutomapArt, LayoutBlock, MicroBlock, PlanTri,
    PlanView, ViewMode, CLASSIC_COLOURS, MICRO_BORDER, MICRO_INNER, RDB_SIDE,
};
use dfo_ui::book::{layout_book_lines, BookReader};
use dfo_ui::gpu::{offscreen_target, read_rgba, UiRenderer};
use dfo_ui::hud::Art;
use dfo_ui::image::{load_cif_arts, load_img_art, UiImage};
use dfo_ui::journal::{JournalMode, JournalState, JournalToken, QuestJournal, TokenKind};
use dfo_ui::msgbox::MsgBoxArt;
use dfo_ui::native::{draw_backdrop, native_metrics, BLACK};
use dfo_ui::paperdoll::{compose, Body, Layer};
use dfo_ui::spellbook::{SpellIcons, SpellRow, Spellbook};
use dfo_ui::text::{build_font_atlas, Font};
use dfo_ui::travelmap::{
    page_origin, Filters, Place, TravelMap, TravelMapArt, TravelMapState, LOCATION_PIXEL_COLOR_INDICES,
};
use dfo_ui::{Quad, Quads, TexId, FULL_UV, WHITE};

const W: u32 = 960;
const H: u32 = 600;

struct World<'a> {
    maps: &'a MapsFile<'a>,
    places: HashMap<(i32, i32), Place>,
    names: HashMap<i32, Places>,
    player: (i32, i32),
}

impl TravelMapState for World<'_> {
    fn politic(&self, x: i32, y: i32) -> i32 {
        self.maps.politic_index(x, y)
    }
    fn place_at(&self, x: i32, y: i32) -> Option<Place> {
        self.places.get(&(x, y)).cloned()
    }
    fn player_pixel(&self) -> Option<(i32, i32)> {
        Some(self.player)
    }
    fn region_places(&self, region: i32) -> Vec<(String, (i32, i32))> {
        self.names.get(&region).cloned().unwrap_or_default()
    }
}

struct Log;

impl JournalState for Log {
    fn entries(&self, mode: JournalMode) -> Vec<Vec<JournalToken>> {
        let t = |k, s: &str| JournalToken { kind: k, text: s.into() };
        match mode {
            JournalMode::ActiveQuests => vec![
                vec![
                    t(TokenKind::Text, "Lady Brisienna asked me to meet her"),
                    t(TokenKind::Text, "at the Rusty Relic in Daggerfall."),
                ],
                vec![
                    t(TokenKind::Text, "The Fighters Guild wants the rats in"),
                    t(TokenKind::Text, "Privateer's Hold cleared out within"),
                    t(TokenKind::Text, "twelve days."),
                ],
            ],
            _ => vec![
                vec![t(TokenKind::Highlight, "13 Morning Star, 3E 405"), t(TokenKind::Text, "Buy a better shield.")],
                vec![t(TokenKind::Highlight, "14 Morning Star, 3E 405"), t(TokenKind::Text, "Ask about Lysandus.")],
            ],
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let dir = args.next().ok_or("usage: maps <out-dir> <prefix>")?;
    let prefix = args.next().unwrap_or_else(|| "maps".into());
    let arena2 = dfo_assets::arena2_path().ok_or("no ARENA2 (sh tools/fetch-data.sh, or set ARENA2_PATH)")?;
    let find = |dir: &std::path::Path, name: &str| -> Option<std::path::PathBuf> {
        std::fs::read_dir(dir)
            .ok()?
            .flatten()
            .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(name))
            .map(|e| e.path())
    };
    let read = |name: &str| -> Option<Vec<u8>> { std::fs::read(find(&arena2, name)?).ok() };
    let gpu = Gpu::headless()?;
    let mut ui = UiRenderer::new(&gpu, OFFSCREEN_FORMAT);
    let mut up = |p: &UiImage| ui.upload(&gpu, p.width, p.height, &p.rgba);
    let pal = DfPalette::from_file(&read("ART_PAL.COL").ok_or("no ART_PAL.COL")?, "ART_PAL.COL")?;
    let fmap = DfPalette::from_file(&read("FMAP_PAL.COL").ok_or("no FMAP_PAL.COL")?, "FMAP_PAL.COL")?;
    let font = |name: &str, up: &mut dyn FnMut(&UiImage) -> TexId| -> Result<Font, String> {
        let fnt = FntFile::load(&read(name).ok_or(name.to_string())?).map_err(|e| e.to_string())?;
        let (w, h, rgba) = build_font_atlas(&fnt);
        Ok(Font { tex: up(&UiImage { width: w, height: h, rgba }), fnt })
    };
    let faces: Vec<Font> = (0..5).map(|i| font(&format!("FONT000{i}.FNT"), &mut up)).collect::<Result<_, _>>()?;
    let f3 = &faces[3];
    let img = |name: &str, p: &DfPalette, up: &mut dyn FnMut(&UiImage) -> TexId| load_img_art(&read, p, name, up);
    let boxes = MsgBoxArt {
        slices: load_cif_arts(&read, &pal, "SPOP.RCI", &mut up)?,
        buttons: load_cif_arts(&read, &pal, "BUTTONS.RCI", &mut up)?,
    };
    let (w, h) = (W as f64, H as f64);
    let m = native_metrics(w, h);
    let mut shots: Vec<(&str, Quads)> = Vec::new();

    let (mb, cb, pb) = (
        read("MAPS.BSA").ok_or("MAPS.BSA")?,
        read("CLIMATE.PAK").ok_or("CLIMATE")?,
        read("POLITIC.PAK").ok_or("POLITIC")?,
    );
    let maps = MapsFile::new(&mb, &cb, &pb)?;
    let bay = maps.region(17)?;
    let city = bay.location_by_name("Daggerfall").ok_or("no Daggerfall")?;

    // the dungeon automap: the largest dungeon of the region, half its blocks visited this run
    let dungeon = (0..bay.map_names.len())
        .filter_map(|l| maps.location(17, l).ok())
        .filter_map(|loc| loc.dungeon.blocks.clone())
        .max_by_key(|b| b.len())
        .ok_or("no dungeon")?;
    let blocks: Vec<MicroBlock> =
        dungeon.iter().map(|b| MicroBlock { x: b.x as i64, z: b.z as i64, name: b.block_name.clone() }).collect();
    let start = dungeon.iter().find(|b| b.is_starting_block).unwrap_or(&dungeon[0]);
    let at = |b: &dfo_assets::maps::DungeonBlock| ((b.x as f64 + 0.5) * RDB_SIDE, (b.z as f64 + 0.5) * RDB_SIDE);
    let micro = build_micro_map(
        &blocks,
        Some(at(start)),
        Some(at(&dungeon[dungeon.len() / 2])),
        true,
        MICRO_INNER,
        MICRO_BORDER,
    )
    .ok_or("micro")?;
    let mut tris = Vec::new();
    for (i, b) in dungeon.iter().enumerate() {
        let (x0, z0) = (b.x as f64 * RDB_SIDE + 4.0, b.z as f64 * RDB_SIDE + 4.0);
        let (x1, z1) = (x0 + RDB_SIDE - 8.0, z0 + RDB_SIDE - 8.0);
        let rgb = if b.block_name.starts_with('B') { [120, 96, 70] } else { [176, 150, 110] };
        let visited = i % 2 == 0;
        tris.push(PlanTri { xz: [(x0, z0), (x1, z0), (x1, z1)], y: 0.0, rgb, visited });
        tris.push(PlanTri { xz: [(x0, z0), (x1, z1), (x0, z1)], y: 0.0, rgb, visited });
    }
    let (cx, cz) = dungeon.iter().fold((0.0, 0.0), |(a, b), d| (a + at(d).0, b + at(d).1));
    let n = dungeon.len() as f64;
    let plan = rasterize_plan(
        &tris,
        PlanView { centre: (cx / n, cz / n), scale: 0.8, yaw_deg: 0.0, slice_y: 10.0 },
        318 * 3,
        169 * 3,
    );
    let art = AutomapArt {
        background: img("AMAP00I0.IMG", &pal, &mut up)?,
        compass: img("COMPASS.IMG", &pal, &mut up)?,
        compass_box: img("COMPBOX.IMG", &pal, &mut up)?,
    };
    let (plan_t, micro_t) = (up(&plan), up(&micro));
    let mut q = Quads::new();
    draw_backdrop(&mut q, w, h, BLACK);
    draw_window(&mut q, &art, m, None, Some(plan_t), Some(micro_t), 30.0, "Forward", f3);
    shots.push(("automap", q));

    // the town map: Daggerfall's RMB automaps
    let loc = maps.location(17, city)?;
    let ext = &loc.exterior.exterior_data;
    let bsa = read("BLOCKS.BSA").ok_or("BLOCKS.BSA")?;
    let bf = BlocksFile::new(&bsa)?;
    let (gw, gh) = (ext.width as usize, ext.height as usize);
    let autos: Vec<Vec<u8>> = ext
        .block_names
        .iter()
        .map(|n| bf.block_by_name(n).ok().and_then(|b| block_auto_map(&b, false)).unwrap_or_default())
        .collect();
    let lb: Vec<LayoutBlock> =
        autos.iter().enumerate().map(|(i, a)| LayoutBlock { x: i % gw, y: i / gw, auto_map: a }).collect();
    let layout = build_exterior_layout(gw, gh, &lb, ViewMode::Original, CLASSIC_COLOURS);
    let lt = up(&layout);
    let mut q = Quads::new();
    draw_backdrop(&mut q, w, h, BLACK);
    let town = img("TOWN00I0.IMG", &pal, &mut up)?;
    draw_window(&mut q, &art, m, None, None, None, 0.0, "", f3);
    let k = (166.0 / layout.height as f64).min(316.0 / layout.width as f64);
    let (lw, lh) = (layout.width as f64 * k, layout.height as f64 * k);
    let (lx, ly) = (1.0 + (318.0 - lw) / 2.0, 1.0 + (169.0 - lh) / 2.0);
    q.push(Quad {
        tex: Some(lt),
        x: m.ox + lx * m.s,
        y: m.oy + ly * m.s,
        w: lw * m.s,
        h: lh * m.s,
        uv: FULL_UV,
        color: WHITE,
    });
    dfo_ui::native::draw_img(&mut q, town, m, 0.0, 190.0);
    shots.push(("townmap", q));

    // the travel map
    let mut places = HashMap::new();
    let mut names: HashMap<i32, Places> = HashMap::new();
    for r in 0..62 {
        let Ok(reg) = maps.region(r) else { continue };
        for (i, e) in reg.map_table.iter().enumerate() {
            let px = longitude_latitude_to_map_pixel(e.longitude as i32, e.latitude as i32);
            let name = reg.map_names[i].clone();
            places.insert(
                px,
                Place { map_index: i, location_type: e.location_type, discovered: true, name: name.clone() },
            );
            names.entry(r as i32).or_default().push((name, px));
        }
    }
    let e = bay.map_table[city];
    let player = longitude_latitude_to_map_pixel(e.longitude as i32, e.latitude as i32);
    let world = World { maps: &maps, places, names, player };
    let picker = ImgFile::load(&read("TRAV0I01.IMG").ok_or("TRAV0I01")?, "TRAV0I01.IMG", Some(pal.clone()))?;
    let c = |i: u8| fmap.get(i);
    let tart = TravelMapArt {
        overworld: img("TRAV0I00.IMG", &pal, &mut up)?,
        find_at: img("TRAV0I03.IMG", &pal, &mut up)?,
        filter_on: img("TRAV01I0.IMG", &pal, &mut up)?,
        filter_off: img("TRAV01I1.IMG", &pal, &mut up)?,
        down: img("TRAVAI05.IMG", &pal, &mut up)?,
        up: img("TRAVBI05.IMG", &pal, &mut up)?,
        right: img("TRAVCI05.IMG", &pal, &mut up)?,
        left: img("TRAVDI05.IMG", &pal, &mut up)?,
        border: img("MBRD00I0.IMG", &pal, &mut up)?,
        picker: picker.bitmap(0, 0).cloned().ok_or("picker")?,
        dot_colors: LOCATION_PIXEL_COLOR_INDICES.map(c),
        flash: c(244),
        confirm_rows: Vec::new(),
        not_found_rows: Vec::new(),
    };
    let p17 = tart.picker.data.iter().position(|&v| v == 128 + 17).ok_or("no region 17 on the picker")?;
    let pw = tart.picker.width as usize;
    let (rx, ry) = ((p17 % pw) as f64 + 1.0, (p17 / pw) as f64 + 1.0);
    let mut tm = TravelMap::new(Filters::default());
    tm.hover(&world, &tart, rx, ry, false);
    let mut q = Quads::new();
    tm.draw(&mut q, &world, &tart, None, true, f3, Some(&boxes), m, &mut up);
    shots.push(("travel", q));
    tm.click(&world, &tart, rx, ry, false);
    tm.tick(0.6);
    let page = tm.page_name().ok_or("no page")?;
    let page_art = img(&page, &fmap, &mut up)?;
    let o = page_origin(&page).ok_or("origin")?;
    tm.hover(&world, &tart, (player.0 - o.0) as f64 + 0.5, (player.1 - o.1) as f64 + 12.5, false);
    let mut q = Quads::new();
    tm.draw(&mut q, &world, &tart, Some(page_art), true, f3, Some(&boxes), m, &mut up);
    shots.push(("travel-region", q));
    tm.find(&world, "Daggerfall");
    for _ in 0..12 {
        tm.tick(0.3);
    }
    let mut q = Quads::new();
    tm.draw(&mut q, &world, &tart, Some(page_art), true, f3, Some(&boxes), m, &mut up);
    shots.push(("travel-find", q));

    // the journal and the notebook
    let lgbk = img("LGBK00I0.IMG", &pal, &mut up)?;
    let mut j = QuestJournal::new(JournalMode::ActiveQuests);
    let mut q = Quads::new();
    draw_backdrop(&mut q, w, h, BLACK);
    j.draw(&mut q, &Log, Some(lgbk), f3, &faces[0], Some(&boxes), m);
    shots.push(("journal", q));
    let mut j = QuestJournal::new(JournalMode::Notebook);
    let mut q = Quads::new();
    draw_backdrop(&mut q, w, h, BLACK);
    j.draw(&mut q, &Log, Some(lgbk), f3, &faces[0], Some(&boxes), m);
    shots.push(("notebook", q));

    // the spellbook
    let fx = |a: &str, b: &str| (a.to_string(), b.to_string());
    let none = || (String::new(), String::new());
    let rows: Vec<SpellRow> =
        [("Fireball", 18, false), ("Heal", 9, false), ("Levitate", 30, true), ("Light", 5, false)]
            .iter()
            .chain([("Shock", 12, false), ("Water Walking", 8, false), ("Open", 22, true)].iter())
            .map(|(n, c, dim)| SpellRow {
                name: n.to_string(),
                cost: *c,
                dim: *dim,
                effects: [fx("Damage", "Health"), fx("Continuous Damage", "Health"), none()],
                undeletable: None,
            })
            .collect();
    let mut book = Spellbook::new(false, &rows);
    book.hover(rows.len(), 30.5 + 10.0, 18.0 + 13.0 + 7.0 * 2.0 + 2.0);
    let mut q = Quads::new();
    draw_backdrop(&mut q, w, h, BLACK);
    let spbk = img("SPBK00I0.IMG", &pal, &mut up)?;
    book.draw(&mut q, &rows, Some(spbk), SpellIcons::default(), (25, 40), f3, Some(&boxes), m);
    shots.push(("spellbook", q));

    // a book
    let bok = std::fs::read(find(&find(&arena2, "BOOKS").ok_or("no BOOKS")?, "BOK00000.TXT").ok_or("no BOK00000")?)?;
    let bf = dfo_assets::book::BookFile::load(&bok)?;
    let font_for = |x: i32| if (1..=5).contains(&x) { &faces[x as usize - 1] } else { f3 };
    let mut reader = BookReader::new(layout_book_lines(&bf), &font_for);
    reader.scroll_book(-24.0);
    reader.scroll_book(-24.0);
    let mut q = Quads::new();
    reader.draw(&mut q, img("BOOK00I0.IMG", &pal, &mut up)?, &font_for, w, h, m);
    shots.push(("book", q));

    // the paper doll: a Breton with a dyed tunic layer over the body
    let layer = |name: &str, slot: Option<u32>| -> Result<Layer, String> {
        let f =
            ImgFile::load(&read(name).ok_or(name.to_string())?, name, Some(pal.clone())).map_err(|e| e.to_string())?;
        let (x, y) = f.image_offset();
        Ok(Layer { bmp: f.bitmap(0, 0).cloned().unwrap_or_default(), off: (x as i32, y as i32), dye: None, slot })
    };
    let bg = ImgFile::load(&read("SCBG00I0.IMG").ok_or("SCBG")?, "SCBG00I0.IMG", Some(pal.clone()))?;
    let (nude, clothed) = (layer("BODY00I0.IMG", None)?, layer("BODY00I1.IMG", None)?);
    let face_bytes = read("FACE00I0.CIF").ok_or("FACE00I0.CIF")?;
    let face = CifRciFile::load(&face_bytes, "FACE00I0.CIF", Some(pal.clone()))?;
    let (fx0, fy0) = face.offset(0);
    let head =
        Layer { bmp: face.bitmap(0, 0)?.unwrap_or_default(), off: (fx0 as i32, fy0 as i32), dye: None, slot: None };
    let body = Body { background: bg.bitmap(0, 0), nude: &nude, clothed: &clothed, head: &head };
    let doll = compose(&pal, &body, None, &[], false, false, false);
    let dt = up(&doll.image);
    let mut q = Quads::new();
    draw_backdrop(&mut q, w, h, BLACK);
    let dw = Art { tex: dt, w: 110.0, h: 184.0 };
    dfo_ui::native::draw_img(&mut q, dw, m, 105.0, 8.0);
    shots.push(("doll", q));

    for (name, quads) in shots {
        let target = offscreen_target(&gpu, W, H);
        let view = target.create_view(&Default::default());
        ui.draw(&gpu, &view, W, H, &quads, Some(dfo_render::wgpu::Color::BLACK));
        let rgba = read_rgba(&gpu, &target);
        let path = format!("{dir}/{prefix}-{name}.png");
        let mut enc = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(&path)?), W, H);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header()?.write_image_data(&rgba)?;
        println!("wrote {path} ({} quads)", quads.len());
    }
    Ok(())
}
