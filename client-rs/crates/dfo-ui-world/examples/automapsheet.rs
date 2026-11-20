//! `cargo run -p dfo-ui-world --example automapsheet -- <out-dir> <version>`: the dungeon automap sheet's flat plan
//! on a 960x600 paper, as `<out-dir>/uia-rs-world-automapsheet-<version>.png`. The level is the JS twin's
//! (conformance/shots/uia/world-automapsheet.js): square floors on two storeys, two rooms revealed, one walked, a
//! note, the way in, a walked teleporter pair and the player. Needs ARENA2 (the font).
mod common;

use common::{Shots, H, W};
use dfo_society::automap_floors::FloorRow;
use dfo_ui::Quads;
use dfo_ui_world::automapsheet::{
    draw_labels, draw_strip_words, AutomapRecord, AutomapSheet, Note, Portal, SheetRow, SheetWorld,
};
use dfo_ui_world::canvas::Canvas;
use dfo_ui_world::ink::Limits;
use dfo_ui_world::kit::{draw_art, upload_image};
use dfo_ui_world::mapui::font_measure;

const LEVEL: [(&str, f64, f64, f64, f64); 4] = [
    ("a", 0.0, 0.0, 0.0, 20.0),
    ("b", 22.0, 4.0, 0.0, 14.0),
    ("c", 22.0, -14.0, 0.0, 10.0),
    ("d", 0.0, 0.0, 8.0, 16.0),
];

fn slab((key, cx, cz, y, s): (&str, f64, f64, f64, f64)) -> SheetRow {
    let h = s / 2.0;
    SheetRow {
        key: key.into(),
        geom: FloorRow {
            positions: Some(vec![cx - h, y, cz - h, cx + h, y, cz - h, cx + h, y, cz + h, cx - h, y, cz + h]),
            indices: Some(vec![0, 2, 1, 0, 3, 2]),
            normals: Some(vec![0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0]),
            matrix: None,
        },
        aabb: Some(([cx - h, y - 0.1, cz - h], [cx + h, y + 3.0, cz + h])),
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut shots = Shots::new()?;
    let dir = std::env::args().nth(1).ok_or("usage: automapsheet <out-dir> <version>")?;
    let version = std::env::args().nth(2).unwrap_or_else(|| "v1".into());
    let font = shots.font("FONT0003.FNT")?;
    let feet = [4.0, 0.0, -3.0];
    let world = SheetWorld {
        record: AutomapRecord {
            revealed: ["a", "b"].iter().map(|s| s.to_string()).collect(),
            visited_this_run: ["a"].iter().map(|s| s.to_string()).collect(),
            entrance_discovered: true,
            notes: [(1, Note { position: [3.0, 0.7, 4.0], note: "loot".into() })].into(),
            teleporters: [(
                "t".to_string(),
                Portal { entrance: Some([-6.0, 0.0, -6.0]), exit: Some([24.0, 0.0, 6.0]) },
            )]
            .into(),
            ..Default::default()
        },
        player: Some((feet, 0.7)),
        start_marker: Some([-6.0, 0.0, 6.0]),
        title: "Test Keep".into(),
        ..Default::default()
    };
    let mut sheet = AutomapSheet::new(LEVEL.iter().copied().map(slab).collect(), Some(feet[1]));
    let (mw, mh) = sheet.size();
    let limits = Limits { map_w: mw, map_h: mh, paper_w: W as f64, paper_h: H as f64, map_x0: 0.0, map_y0: 0.0 };
    let view = sheet.home_view(&world, &limits);
    let mut c = Canvas::new(W, H);
    let measure = font_measure(&font);
    let mut labels = sheet.paint_static(&mut c, &world, view, 0.0, &[], Some(&measure));
    labels.extend(sheet.paint_overlay(&mut c, &world, view, 0.0));
    let art = upload_image(&c.image(), &mut |img| shots.upload(img));
    // paper pixels are window pixels here: a 960x600 "native" frame drawn 1:1
    let m = dfo_ui::native::Metrics { s: 1.0, ox: 0.0, oy: 0.0 };
    let mut out = Quads::new();
    draw_art(&mut out, art, m, [0.0, 0.0, W as f64, H as f64]);
    draw_labels(&mut out, &font, &labels, m);
    if let Some(st) = sheet.strip() {
        draw_strip_words(&mut out, &font, st, m);
    }
    let path = format!("{dir}/uia-rs-world-automapsheet-{version}.png");
    if std::path::Path::new(&path).exists() {
        return Err(format!("{path} exists: pick a new version").into());
    }
    shots.save(&path, &out)
}
