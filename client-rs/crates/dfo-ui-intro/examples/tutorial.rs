//! A tutorial page on the classic skin, the same rows as `conformance/shots/uia/intro-tutorial.js`: SPOP.RCI's
//! parchment, every row centred. Writes `<dir>/uia-rs-intro-tutorial-<v>.png`. The JS renderer's clear colour (the
//! sky, rgb 135,179,235) is painted under it so the two shots share a ground.
mod common;

use common::{read_arena2, Shots};
use dfo_assets::palette::DfPalette;
use dfo_ui::image::load_cif_arts;
use dfo_ui::msgbox::{draw_message_box, layout_message_box, BoxRow, MsgBoxArt, DEFAULT_HIGHLIGHT_COLOR};
use dfo_ui::native::native_metrics;
use dfo_ui::{Quad, Quads, FULL_UV};
use dfo_ui_intro::tutorial::TutorialBox;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let v = std::env::args().nth(2).unwrap_or_else(|| "v1".into());
    let mut shots = Shots::new()?;
    let pal = DfPalette::from_file(&read_arena2("ART_PAL.COL").ok_or("no ART_PAL.COL")?, "ART_PAL.COL")
        .map_err(|e| e.to_string())?;
    let read = |n: &str| read_arena2(n);
    let (gpu, ui) = (&shots.gpu, &mut shots.ui);
    let mut upload = |p: &dfo_ui::image::UiImage| ui.upload(gpu, p.width, p.height, &p.rgba);
    let art = MsgBoxArt {
        slices: load_cif_arts(&read, &pal, "SPOP.RCI", &mut upload)?,
        buttons: load_cif_arts(&read, &pal, "BUTTONS.RCI", &mut upload)?,
    };
    let page = TutorialBox {
        page: 0,
        shown_at: None,
        done: false,
        pages: vec![vec![
            "Travelling  (1 of 3)".into(),
            String::new(),
            "Press M to open the travel map.".into(),
            "Pick a place and choose how to go.".into(),
            String::new(),
            "- Inns cost gold but keep you safe.".into(),
        ]],
    };
    let rows: Vec<BoxRow> = page.rows().iter().map(|r| BoxRow::centred(r.clone())).collect();
    let (w, h) = (common::W as f64, common::H as f64);
    let mut q = Quads::new();
    q.push(Quad {
        tex: None,
        x: 0.0,
        y: 0.0,
        w,
        h,
        uv: FULL_UV,
        color: [135.0 / 255.0, 179.0 / 255.0, 235.0 / 255.0, 1.0],
    });
    let layout = layout_message_box(&shots.f3, rows, &[]);
    draw_message_box(&mut q, &art, native_metrics(w, h), &shots.f3, &layout, None, DEFAULT_HIGHLIGHT_COLOR);
    shots.save(&format!("uia-rs-intro-tutorial-{v}"), &q)
}
