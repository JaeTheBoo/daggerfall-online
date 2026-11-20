//! `cargo run -p dfo-ui-world --example held -- <out-dir> <version>`: the held map over real data, drawn offscreen as
//! `<out-dir>/worldui-heldmap-<shot>-<version>.png`. The Bay's sheet is inked from MAPS.BSA, CLIMATE.PAK, POLITIC.PAK
//! and WOODS.WLD (ARENA2) on the repo's own painting (public/art/held-map.png); the dungeon sheet's plan is the
//! block grid of the Bay's largest dungeon. The player's pixel, the Find query and the trip lines are sample state.
mod common;

use common::{Shots, H, W};
use dfo_assets::maps::{longitude_latitude_to_map_pixel, MapsFile};
use dfo_assets::woods::WoodsFile;
use dfo_ui::image::UiImage;
use dfo_ui::travelmap::{pixel_color_index, Filters};
use dfo_ui::Quads;
use dfo_ui_world::canvas::{Canvas, Pt};
use dfo_ui_world::heldmap::{
    extend_cuffs, key_thumb_pixels, FindEntry, HeldMap, HeldMapState, HeldPick, TravelOpts, CUFF_BAND, HAND_CHROMA,
    PAPER, THUMB_GROW, THUMB_ZONES,
};
use dfo_ui_world::ink::{
    build_ink_model, ink_names, mark_kind, paint_caret, paint_ink_static, pen, to_paper, InkMark, InkModel, InkOpts,
    InkSource,
};
use dfo_ui_world::inkplan::{
    draw_floor_strip, floor_strip_layout, orbit_buttons_layout, paint_orbit_buttons, paint_orbit_glyphs, paint_plan,
    Floor, FloorMarks, Plan,
};
use dfo_ui_world::kit::upload_image;
use dfo_ui_world::mapui::{draw_strip, font_measure, strip_layout, MapContext, MapScale, SheetSlot};

struct Bay {
    model: InkModel,
    player: (f64, f64, f64),
    rows: Vec<FindEntry>,
}

impl HeldMapState for Bay {
    fn frame(&self) -> [f64; 4] {
        [0.0, 0.0, 1000.0, 500.0]
    }
    fn player(&self) -> Option<(f64, f64, f64)> {
        Some(self.player)
    }
    fn pick_at(&self, x: f64, y: f64, reach: f64) -> Option<HeldPick> {
        let d = |m: &&InkMark| (m.x - x).hypot(m.y - y);
        let m = self.model.marks.iter().filter(|m| d(m) < reach).min_by(|a, b| d(a).total_cmp(&d(b)))?;
        Some(HeldPick {
            name: m.name.clone(),
            region_name: "Daggerfall".into(),
            pixel: (m.x as i32, m.y as i32),
            coords: false,
            past_bay: false,
        })
    }
    fn hover_at(&self, x: f64, y: f64, reach: f64) -> Option<String> {
        self.pick_at(x, y, reach).map(|p| p.name)
    }
    fn find_rows(&self) -> Vec<FindEntry> {
        self.rows.clone()
    }
    fn trip_words(&self, _: &HeldPick, _: TravelOpts) -> Vec<String> {
        vec!["Trip time: 3 days".into(), "Cost: 120 gold".into()]
    }
    fn teleporting(&self) -> bool {
        false
    }
}

fn decode_png(path: &std::path::Path) -> Result<UiImage, Box<dyn std::error::Error>> {
    let mut dec = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(path)?));
    dec.set_transformations(png::Transformations::EXPAND | png::Transformations::ALPHA);
    let mut r = dec.read_info()?;
    let mut buf = vec![0; r.output_buffer_size().ok_or("png size")?];
    let info = r.next_frame(&mut buf)?;
    let rgba = match info.color_type {
        png::ColorType::Rgba => buf[..info.buffer_size()].to_vec(),
        png::ColorType::Rgb => {
            buf[..info.buffer_size()].chunks_exact(3).flat_map(|p| [p[0], p[1], p[2], 255]).collect()
        }
        _ => return Err("unexpected png colour type".into()),
    };
    Ok(UiImage { width: info.width, height: info.height, rgba })
}

/// A sub-rect of a picture scaled to `w x h` (nearest).
fn crop_scaled(img: &UiImage, r: [f64; 4], w: u32, h: u32) -> UiImage {
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let sx = ((r[0] + (x as f64 + 0.5) / w as f64 * r[2]) as u32).min(img.width - 1);
            let sy = ((r[1] + (y as f64 + 0.5) / h as f64 * r[3]) as u32).min(img.height - 1);
            let i = ((sy * img.width + sx) * 4) as usize;
            rgba.extend_from_slice(&img.rgba[i..i + 4]);
        }
    }
    UiImage { width: w, height: h, rgba }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let dir = args.next().ok_or("usage: held <out-dir> <version>")?;
    let ver = args.next().unwrap_or_else(|| "v1".into());
    let mut shots = Shots::new()?;
    let font = shots.font("FONT0003.FNT")?;
    let (mb, cb, pb, wb) = (
        shots.read("MAPS.BSA").ok_or("MAPS.BSA")?,
        shots.read("CLIMATE.PAK").ok_or("CLIMATE.PAK")?,
        shots.read("POLITIC.PAK").ok_or("POLITIC.PAK")?,
        shots.read("WOODS.WLD").ok_or("WOODS.WLD")?,
    );
    let maps = MapsFile::new(&mb, &cb, &pb)?;
    let woods = WoodsFile::new(&wb)?;

    // BAY-OWN: the Bay's own 1000x500 grid, read through MAPS and WOODS.
    let land = |x: i32, y: i32| maps.climate_index(x, y) != 223 && woods.height_map_value(x, y) as f64 * 8.0 > 27.2;
    let mut marks = Vec::new();
    let mut rows = Vec::new();
    for r in 0..maps.region_count() {
        let Ok(reg) = maps.region(r) else { continue };
        for (name, row) in reg.map_names.iter().zip(&reg.map_table) {
            let (px, py) = longitude_latitude_to_map_pixel(row.longitude as i32, row.latitude as i32);
            let Some(ci) = pixel_color_index(row.location_type, Filters::default()) else { continue };
            marks.push(InkMark {
                x: px as f64 + 0.5,
                y: py as f64 + 0.5,
                color_index: ci as u8,
                kind: mark_kind(ci as u8),
                name: name.clone(),
                port: false,
                carriage: false,
                hub: false,
                seat: false,
            });
            rows.push(FindEntry {
                name: name.clone(),
                region_name: maps.region_name(r as i32).to_string(),
                pixel: (px, py),
                past_bay: false,
                port: false,
                discovered: true,
            });
        }
    }
    // A sample place past the Bay sharing a Bay name, so the Find box shows its way (TAMRIEL-WIDE).
    rows.push(FindEntry {
        name: "Daggerfall".into(),
        region_name: "Hammerfell".into(),
        pixel: (-180, 640),
        past_bay: true,
        port: false,
        discovered: true,
    });
    let model = build_ink_model(InkSource {
        width: 1000,
        height: 500,
        is_land: &land,
        height_byte: &|x, y| woods.height_map_value(x, y),
        region_at: &|x, y| {
            let p = maps.politic_index(x, y);
            if p >= 128 {
                p - 128
            } else {
                -1
            }
        },
        region_count: 62,
        roads: vec![],
        tracks: vec![],
        marks,
    });
    let daggerfall =
        model.marks.iter().find(|m| m.name == "Daggerfall" && m.color_index == 11).ok_or("no Daggerfall")?;
    let bay = Bay { player: (daggerfall.x + 6.0, daggerfall.y + 3.0, 0.8), model: model.clone(), rows };

    let mut art =
        decode_png(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../public/art/held-map.png"))?;
    let (aw, ah) = (art.width as usize, art.height as usize);
    extend_cuffs(&mut art.rgba, aw, ah, CUFF_BAND, 128);
    let sprite = upload_image(&art, &mut |i| shots.upload(i));
    let mut thumbs = Vec::new();
    for (i, z) in THUMB_ZONES.iter().enumerate() {
        let (x0, y0) = ((z[0] * aw as f64) as usize, (z[2] * ah as f64) as usize);
        let (zw, zh) = (((z[1] - z[0]) * aw as f64) as usize, ((z[3] - z[2]) * ah as f64) as usize);
        let mut px = Vec::with_capacity(zw * zh * 4);
        for y in y0..y0 + zh {
            px.extend_from_slice(&art.rgba[(y * aw + x0) * 4..(y * aw + x0 + zw) * 4]);
        }
        key_thumb_pixels(&mut px, zw, zh, i == 1, HAND_CHROMA, THUMB_GROW);
        thumbs.push(upload_image(&UiImage { width: zw as u32, height: zh as u32, rgba: px }, &mut |i| shots.upload(i)));
    }
    let paper_src = [
        PAPER[0] * aw as f64,
        PAPER[2] * ah as f64,
        (PAPER[1] - PAPER[0]) * aw as f64,
        (PAPER[3] - PAPER[2]) * ah as f64,
    ];
    let name_scale = HeldMap::new(W as f64, H as f64, MapScale::Auto).name_scale();
    let measure = |t: &str, _size: f64, _city: bool| dfo_ui::text::measure_text(&font.fnt, t) * name_scale;

    let mut out: Vec<(&str, Quads)> = Vec::new();
    for (shot, zoom, find, travel) in [("bay", 4.0, Some("dagger"), false), ("far", 0.0, None, true)] {
        let mut win = HeldMap::new(W as f64, H as f64, MapScale::Auto);
        for _ in 0..40 {
            win.tick(0.05, &bay);
        }
        if zoom > 0.0 {
            win.focus_on(daggerfall.x, daggerfall.y, zoom, &bay);
            for _ in 0..80 {
                win.tick(0.05, &bay);
            }
        }
        if let Some(q) = find {
            let f = win.find_rect();
            win.press(f[0] + 4.0, f[1] + 4.0, &bay);
            for ch in q.chars() {
                win.text(ch, &bay);
            }
        } else {
            win.find_focus = false;
        }
        if travel {
            let p = win.stage().paper();
            let (sx, sy) = to_paper(win.view, daggerfall.x, daggerfall.y);
            win.press(p.x + sx, p.y + sy, &bay);
            win.release(p.x + sx, p.y + sy, &bay);
            let [cx, cy, _, ch] = win.card_rect();
            win.press(cx + 8.0, cy + ch - 20.0, &bay);
        } else {
            win.selected = bay.pick_at(daggerfall.x, daggerfall.y, 1.0);
        }
        let p = win.stage().paper();
        let (pw, ph) = (p.w.round() as u32, p.h.round() as u32);
        let mut c = Canvas::from_image(&crop_scaled(&art, paper_src, pw, ph));
        paint_ink_static(&mut c, &bay.model, win.view, InkOpts { keep_ground: true, ..InkOpts::default() });
        let (px, py) = to_paper(win.view, bay.player.0, bay.player.1);
        paint_caret(&mut c, px, py, bay.player.2, pen::PLAYER);
        if let Some(sel) = &win.selected {
            let (sx, sy) = to_paper(win.view, sel.pixel.0 as f64 + 0.5, sel.pixel.1 as f64 + 0.5);
            c.stroke_circle((sx, sy), 9.0, 1.6, pen::SELECT);
        }
        let paper = upload_image(&c.image(), &mut |i| shots.upload(i));
        let n = ink_names(&bay.model, win.view, (pw as f64, ph as f64), false, &measure, &|r| {
            Some(maps.region_name(r).to_string()).filter(|s| !s.is_empty())
        });
        let mut names: Vec<(String, Pt)> = n.names;
        names.extend(n.regions.into_iter().map(|(t, (x, y))| (t.clone(), (x - measure(&t, 0.0, false) / 2.0, y))));
        let mut q = Quads::new();
        win.draw(&mut q, Some(sprite), paper, &thumbs, &names, &font, &bay);
        let slot: SheetSlot = SheetSlot::new(MapContext::Town, None, None);
        let strip = strip_layout(&slot, pw as f64, Some(&font_measure(&font)), false);
        draw_strip(&mut q, &font, &strip, dfo_ui::native::Metrics { s: 1.0, ox: p.x, oy: p.y });
        out.push((shot, q));
    }

    // The dungeon sheet: the Bay's largest dungeon's blocks as the revealed plan, eight cells to a block.
    let bay_region = maps.region(17)?;
    let blocks = (0..bay_region.map_names.len())
        .filter_map(|l| maps.location(17, l).ok())
        .filter_map(|loc| loc.dungeon.blocks.clone())
        .max_by_key(|b| b.len())
        .ok_or("no dungeon")?;
    let (minx, minz) = blocks.iter().fold((i32::MAX, i32::MAX), |(a, b), d| (a.min(d.x as i32), b.min(d.z as i32)));
    let inside = |x: i32, y: i32| {
        blocks.iter().any(|b| {
            (b.x as i32 - minx) * 8 < x
                && x < (b.x as i32 - minx) * 8 + 7
                && (b.z as i32 - minz) * 8 < y
                && y < (b.z as i32 - minz) * 8 + 7
        }) || blocks.iter().any(|b| {
            let (bx, bz) = ((b.x as i32 - minx) * 8, (b.z as i32 - minz) * 8);
            (y == bz + 4 && (bx..bx + 8).contains(&x)) || (x == bx + 4 && (bz..bz + 8).contains(&y))
        })
    };
    let gw = blocks.iter().map(|b| (b.x as i32 - minx) * 8 + 8).max().unwrap_or(8);
    let gh = blocks.iter().map(|b| (b.z as i32 - minz) * 8 + 8).max().unwrap_or(8);
    let chains = dfo_ui_world::ink::link_segments(&dfo_ui_world::ink::boundary_segments(&inside, gw, gh));
    let plan = Plan { chains, open_chains: vec![], marks: vec![(4.5, 4.5)], entrance: Some((4.5, 4.5)), walked: None };
    let mut win = HeldMap::new(W as f64, H as f64, MapScale::Auto);
    let p = win.stage().paper();
    let (pw, ph) = (p.w.round() as u32, p.h.round() as u32);
    let scale = (pw as f64 / gw as f64).min(ph as f64 / gh as f64) * 0.8;
    let view = dfo_ui_world::ink::View {
        ox: gw as f64 / 2.0 - pw as f64 / (2.0 * scale),
        oy: gh as f64 / 2.0 - ph as f64 / (2.0 * scale),
        scale,
    };
    win.view = view;
    let mut c = Canvas::from_image(&crop_scaled(&art, paper_src, pw, ph));
    paint_plan(&mut c, &plan, view, Some((5.5, 6.0, 1.2)), false);
    let floors: Vec<Floor> = (0..3).map(|i| Floor { index: i, label: format!("Floor {}", i + 1) }).collect();
    let fs = floor_strip_layout(
        &floors,
        1,
        pw as f64,
        Some(&font_measure(&font)),
        &FloorMarks { you: Some(1), reserve_top: 30.0, ..FloorMarks::default() },
    );
    let buttons = orbit_buttons_layout(pw as f64, ph as f64, &[]);
    paint_orbit_buttons(&mut c, &buttons, None);
    paint_orbit_glyphs(&mut c, &buttons);
    let paper = upload_image(&c.image(), &mut |i| shots.upload(i));
    let slot: SheetSlot = SheetSlot::new(MapContext::Dungeon, None, None);
    for _ in 0..20 {
        win.tick(0.05, &bay);
    }
    win.view = view;
    // The sheet rises while it ticks: place the strips on where the paper ends up.
    let p = win.stage().paper();
    let mut q = Quads::new();
    win.draw(&mut q, Some(sprite), paper, &thumbs, &[], &font, &bay);
    draw_floor_strip(&mut q, &font, &fs, dfo_ui::native::Metrics { s: 1.0, ox: p.x, oy: p.y });
    let strip = strip_layout(&slot, pw as f64, Some(&font_measure(&font)), false);
    draw_strip(&mut q, &font, &strip, dfo_ui::native::Metrics { s: 1.0, ox: p.x, oy: p.y });
    out.push(("dungeon", q));

    for (shot, q) in out {
        shots.save(&format!("{dir}/worldui-heldmap-{shot}-{ver}.png"), &q)?;
    }
    Ok(())
}
