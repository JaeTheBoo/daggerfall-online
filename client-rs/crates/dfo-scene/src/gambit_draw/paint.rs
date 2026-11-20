//! The game's pictures (src/render/gambitTableDraw.js paintGambitAtlas, tintGambitAtlas, paintGambitMat,
//! paintGambitFx): the mat painted from the law's board and the table's marks, the effects' atlas, the card atlas laid
//! from its cells and its hurt and healed tints. No ARENA2 pixel.

use super::canvas::Ctx;
use super::inks as I;
use super::{
    gambit_atlas_cell, gambit_atlas_h, gambit_atlas_keys, gambit_fx_cell, stand_key, GAMBIT_ATLAS_W, GAMBIT_CELL_H,
    GAMBIT_CELL_W, GAMBIT_FX_COLS, GAMBIT_FX_PX, GAMBIT_FX_ROWS, GAMBIT_GLYPHS, GAMBIT_MAT_CELL_PX,
};
use crate::gambit::{KG_COLS, KG_ROWS};
use crate::makers::js::{cos, round, sin, PI};
use crate::makers::paint::Picture;
use dfo_arena::gambit::law::{KG_LAYOUTS, KG_OPEN_FIELD, TILE_PILLAR, TILE_WALL, TILE_WATER};

/// A hazard on the board: its cell, its kind ('fire', 'spikes', 'poison'), and whether it bites now (else a warning).
#[derive(Clone, Debug, PartialEq)]
pub struct Hazard {
    pub col: i32,
    pub row: i32,
    pub kind: String,
    pub active: bool,
}

/// A piece as the law sends it.
#[derive(Clone, Debug, PartialEq)]
pub struct LookPiece {
    pub id: i64,
    pub side: u32,
    pub col: i32,
    pub row: i32,
    pub king: bool,
    pub unit: i64,
    pub hp: Option<f64>,
    pub max_hp: Option<f64>,
}

/// paintGambitMat's `look`: the law's board and the table's marks (cells as [col, row]).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MatLook {
    pub layout: String,
    /// Row-major, KG_COLS a row; None for a board with no tiles yet.
    pub tiles: Option<Vec<i64>>,
    pub hazards: Vec<Hazard>,
    pub pieces: Vec<LookPiece>,
    pub selected: Option<i64>,
    pub lit: Vec<[i32; 2]>,
    pub range: Vec<[i32; 2]>,
    pub targets: Vec<i64>,
    pub cursor: Option<[i32; 2]>,
    pub staged: Option<[i32; 2]>,
}

/// The mat's canvas size.
pub const GAMBIT_MAT_W: u32 = KG_COLS as u32 * GAMBIT_MAT_CELL_PX;
pub const GAMBIT_MAT_H: u32 = KG_ROWS as u32 * GAMBIT_MAT_CELL_PX;
/// The effects' atlas's size.
pub const GAMBIT_FX_W: u32 = GAMBIT_FX_PX * GAMBIT_FX_COLS;
pub const GAMBIT_FX_H: u32 = GAMBIT_FX_PX * GAMBIT_FX_ROWS;

fn rgb(c: [f64; 3]) -> String {
    format!("rgb({},{},{})", round(c[0] * 255.0), round(c[1] * 255.0), round(c[2] * 255.0))
}

/// paintGambitMat: row 0 (the board's head) at the canvas's top, column 0 at its left.
pub fn paint_gambit_mat(ctx: &mut Ctx, look: &MatLook) {
    let s = GAMBIT_MAT_CELL_PX as f64;
    let l = KG_LAYOUTS.iter().find(|x| x.key == look.layout).unwrap_or(&KG_OPEN_FIELD);
    let bx = |c: i32, r: i32| (c as f64 * s, r as f64 * s);
    for r in 0..KG_ROWS {
        for c in 0..KG_COLS {
            let (x, y) = bx(c, r);
            ctx.fill_style(&rgb(l.floor[((c + r) % 2) as usize]));
            ctx.fill_rect(x, y, s, s);
        }
    }
    for r in 0..KG_ROWS {
        for c in 0..KG_COLS {
            let t = look.tiles.as_ref().and_then(|t| t.get((r * KG_COLS + c) as usize)).copied();
            let (x, y) = bx(c, r);
            if t == Some(TILE_WALL) {
                ctx.fill_style("#4a4640");
                ctx.fill_rect(x, y, s, s);
                ctx.fill_style("#6e6960");
                ctx.fill_rect(x, y, s, 3.0);
                ctx.stroke_style("#2e2b27");
                ctx.line_width(1.0);
                for yy in [s / 3.0, (2.0 * s) / 3.0] {
                    ctx.begin_path();
                    ctx.move_to(x, y + yy);
                    ctx.line_to(x + s, y + yy);
                    ctx.stroke();
                }
            } else if t == Some(TILE_PILLAR) {
                for (ink, k) in [("#3a3733", 0.42), ("#5c5850", 0.32)] {
                    ctx.fill_style(ink);
                    ctx.begin_path();
                    ctx.arc(x + s / 2.0, y + s / 2.0, s * k, 0.0, PI * 2.0);
                    ctx.fill();
                }
            } else if t == Some(TILE_WATER) {
                ctx.fill_style("#1f3d5c");
                ctx.fill_rect(x, y, s, s);
                ctx.stroke_style("#4f7aa5");
                ctx.line_width(1.5);
                for yy in [s * 0.35, s * 0.68] {
                    ctx.begin_path();
                    ctx.move_to(x + 3.0, y + yy);
                    ctx.quad_to(x + s / 2.0, y + yy - 4.0, x + s - 3.0, y + yy);
                    ctx.stroke();
                }
            }
        }
    }
    for h in &look.hazards {
        let (x, y) = bx(h.col, h.row);
        let (cx, cy) = (x + s / 2.0, y + s / 2.0);
        let tone = match h.kind.as_str() {
            "fire" => "#e2702a",
            "spikes" => "#b9b4a8",
            _ => "#5fae4a",
        };
        if h.active {
            ctx.fill_style(tone);
            if h.kind == "fire" {
                for (dx, hh) in [(-7.0, 13.0), (0.0, 18.0), (7.0, 12.0)] {
                    ctx.begin_path();
                    ctx.move_to(cx + dx - 5.0, cy + 10.0);
                    ctx.quad_to(cx + dx - 6.0, cy + 10.0 - hh * 0.6, cx + dx, cy + 10.0 - hh);
                    ctx.quad_to(cx + dx + 6.0, cy + 10.0 - hh * 0.6, cx + dx + 5.0, cy + 10.0);
                    ctx.close_path();
                    ctx.fill();
                }
            } else if h.kind == "spikes" {
                for k in 0..6 {
                    let sx = x + 4.0 + (k % 3) as f64 * 9.0;
                    let sy = y + 6.0 + (k / 3) as f64 * 12.0;
                    ctx.begin_path();
                    ctx.move_to(sx, sy + 10.0);
                    ctx.line_to(sx + 4.0, sy);
                    ctx.line_to(sx + 8.0, sy + 10.0);
                    ctx.close_path();
                    ctx.fill();
                }
            } else {
                for (dx, dy, rr) in [(-6.0, 4.0, 5.0), (5.0, 2.0, 4.0), (0.0, -6.0, 3.5)] {
                    ctx.begin_path();
                    ctx.arc(cx + dx, cy + dy, rr, 0.0, PI * 2.0);
                    ctx.fill();
                }
            }
            ctx.stroke_style(I::OUTLINE);
            ctx.line_width(2.0);
            ctx.stroke_rect(x + 1.0, y + 1.0, s - 2.0, s - 2.0);
        } else {
            ctx.set_line_dash(&[4.0, 3.0]);
            ctx.stroke_style(I::OUTLINE);
            ctx.line_width(3.0);
            ctx.stroke_rect(x + 3.0, y + 3.0, s - 6.0, s - 6.0);
            ctx.stroke_style(tone);
            ctx.line_width(1.5);
            ctx.stroke_rect(x + 3.0, y + 3.0, s - 6.0, s - 6.0);
            ctx.set_line_dash(&[]);
            ctx.fill_style(I::OUTLINE);
            ctx.fill_rect(cx - 3.0, cy - 10.0, 6.0, 13.0);
            ctx.fill_rect(cx - 3.0, cy + 6.0, 6.0, 5.0);
            ctx.fill_style(tone);
            ctx.fill_rect(cx - 1.5, cy - 9.0, 3.0, 11.0);
            ctx.fill_rect(cx - 1.5, cy + 7.0, 3.0, 3.0);
        }
    }
    // a ring round a cell, edged in the outline and drawn in `ink`; `notch` its corners cut
    let ring = |ctx: &mut Ctx, c: i32, r: i32, ink: &str, inset: f64, w: f64, notch: bool, dash: bool| {
        let (x, y) = bx(c, r);
        let (a, b, sz) = (x + inset, y + inset, s - 2.0 * inset);
        let path = |ctx: &mut Ctx| {
            ctx.begin_path();
            if notch {
                let n = sz * 0.22;
                ctx.move_to(a + n, b);
                ctx.line_to(a + sz - n, b);
                ctx.move_to(a + sz, b + n);
                ctx.line_to(a + sz, b + sz - n);
                ctx.move_to(a + sz - n, b + sz);
                ctx.line_to(a + n, b + sz);
                ctx.move_to(a, b + sz - n);
                ctx.line_to(a, b + n);
            } else {
                ctx.rect(a, b, sz, sz);
            }
        };
        if dash {
            ctx.set_line_dash(&[5.0, 3.0]);
        }
        ctx.stroke_style(I::OUTLINE);
        ctx.line_width(w + 2.0);
        path(ctx);
        ctx.stroke();
        ctx.stroke_style(ink);
        ctx.line_width(w);
        path(ctx);
        ctx.stroke();
        if dash {
            ctx.set_line_dash(&[]);
        }
    };
    let wash = |ctx: &mut Ctx, c: i32, r: i32, ink: &str, alpha: f64| {
        let (x, y) = bx(c, r);
        ctx.global_alpha(alpha);
        ctx.fill_style(ink);
        ctx.fill_rect(x + 2.0, y + 2.0, s - 4.0, s - 4.0);
        ctx.global_alpha(1.0);
    };
    for &[c, r] in &look.range {
        ring(ctx, c, r, I::BONE, 5.0, 1.5, false, false);
    }
    for &[c, r] in &look.lit {
        wash(ctx, c, r, I::BONE, 0.32);
        ring(ctx, c, r, I::BONE, 2.0, 1.0, false, false);
    }
    for p in &look.pieces {
        ring(ctx, p.col, p.row, if p.side == 0 { I::BONE } else { I::STONE }, 1.5, 2.0, p.side == 1, false);
    }
    for p in look.pieces.iter().filter(|p| look.targets.contains(&p.id)) {
        ring(ctx, p.col, p.row, I::BLOOD, 1.0, 3.0, false, false);
        let (x, y) = bx(p.col, p.row);
        ctx.fill_style(I::OUTLINE);
        ctx.fill_rect(x + s - 9.0, y + 3.0, 6.0, 14.0);
        ctx.fill_style(I::BLOOD);
        ctx.fill_rect(x + s - 7.5, y + 4.0, 3.0, 10.0);
        ctx.fill_rect(x + s - 9.5, y + 12.0, 7.0, 2.0);
    }
    if let Some(sel) = look.pieces.iter().find(|p| Some(p.id) == look.selected) {
        ring(ctx, sel.col, sel.row, I::BRASS, 0.5, 3.0, false, false);
    }
    if let Some([c, r]) = look.staged {
        wash(ctx, c, r, I::BRASS, 0.4);
        ring(ctx, c, r, I::BRASS, 1.0, 3.0, false, false);
    }
    if let Some([c, r]) = look.cursor {
        ring(ctx, c, r, I::BRASS_LO, 3.0, 2.0, false, true);
    }
}

/// paintGambitFx: the effects' atlas (cutout: a texel left clear is no texel).
pub fn paint_gambit_fx(ctx: &mut Ctx) {
    let p = GAMBIT_FX_PX as f64;
    ctx.clear_rect(0.0, 0.0, p * GAMBIT_FX_COLS as f64, p * GAMBIT_FX_ROWS as f64);
    let cell = |ctx: &mut Ctx, key: &str, paint: &mut dyn FnMut(&mut Ctx)| {
        let [c, r] = gambit_fx_cell(key);
        ctx.save();
        ctx.translate(c as f64 * p, r as f64 * p);
        paint(ctx);
        ctx.restore();
    };
    for (ch, rows) in GAMBIT_GLYPHS {
        cell(ctx, &ch.to_string(), &mut |ctx| {
            let px = 5.0;
            let (ox, oy) = ((p - 3.0 * px) / 2.0, (p - 5.0 * px) / 2.0);
            let lit = |x: usize, y: usize| rows[y].as_bytes()[x] == b'1';
            ctx.fill_style(I::OUTLINE);
            for y in 0..5 {
                for x in 0..3 {
                    if lit(x, y) {
                        ctx.fill_rect(ox + x as f64 * px - 2.0, oy + y as f64 * px - 2.0, px + 4.0, px + 4.0);
                    }
                }
            }
            ctx.fill_style(I::BONE);
            for y in 0..5 {
                for x in 0..3 {
                    if lit(x, y) {
                        ctx.fill_rect(ox + x as f64 * px, oy + y as f64 * px, px, px);
                    }
                }
            }
        });
    }
    cell(ctx, "flame", &mut |ctx| {
        for (ink, s) in [("#c2401c", 1.0), ("#e2702a", 0.78), ("#f6c65a", 0.5)] {
            ctx.fill_style(ink);
            ctx.begin_path();
            ctx.move_to(p / 2.0 - 12.0 * s, p);
            ctx.quad_to(p / 2.0 - 14.0 * s, p - 18.0 * s, p / 2.0, p - 31.0 * s);
            ctx.quad_to(p / 2.0 + 14.0 * s, p - 18.0 * s, p / 2.0 + 12.0 * s, p);
            ctx.close_path();
            ctx.fill();
        }
    });
    cell(ctx, "bubble", &mut |ctx| {
        for (ink, dx, r) in [(I::OUTLINE, 0.0, 13.0), ("#5fae4a", 0.0, 11.0), ("#b6e39c", -4.0, 3.5)] {
            ctx.fill_style(ink);
            ctx.begin_path();
            ctx.arc(p / 2.0 + dx, p / 2.0 + dx, r, 0.0, PI * 2.0);
            ctx.fill();
        }
    });
    cell(ctx, "bang", &mut |ctx| {
        ctx.fill_style(I::OUTLINE);
        ctx.fill_rect(p / 2.0 - 5.0, 2.0, 10.0, 20.0);
        ctx.fill_rect(p / 2.0 - 5.0, 24.0, 10.0, 7.0);
        ctx.fill_style(I::BRASS);
        ctx.fill_rect(p / 2.0 - 3.0, 4.0, 6.0, 16.0);
        ctx.fill_rect(p / 2.0 - 3.0, 26.0, 6.0, 3.0);
    });
    cell(ctx, "shot", &mut |ctx| {
        ctx.fill_style(I::OUTLINE);
        ctx.fill_rect(4.0, 4.0, p - 8.0, p - 8.0);
        ctx.fill_style("#fff6d8");
        ctx.fill_rect(8.0, 8.0, p - 16.0, p - 16.0);
    });
    cell(ctx, "ripple", &mut |ctx| {
        ctx.stroke_style("#8fb6d9");
        ctx.line_width(3.0);
        ctx.begin_path();
        ctx.move_to(2.0, p * 0.7);
        ctx.quad_to(p / 2.0, p * 0.3, p - 2.0, p * 0.7);
        ctx.stroke();
    });
    cell(ctx, "steel", &mut |ctx| {
        ctx.fill_style("#b9b4a8");
        ctx.fill_rect(0.0, 0.0, p, p);
        ctx.fill_style("#e4e0d4");
        ctx.fill_rect(0.0, 0.0, p / 2.0, p);
    });
    cell(ctx, "ring", &mut |ctx| {
        for (r, w, ink) in [(13.0, 6.0, I::OUTLINE), (13.0, 3.0, I::BRASS)] {
            ctx.stroke_style(ink);
            ctx.line_width(w);
            ctx.begin_path();
            ctx.arc(p / 2.0, p / 2.0, r, 0.0, PI * 2.0);
            ctx.stroke();
        }
    });
    cell(ctx, "well", &mut |ctx| {
        ctx.fill_style(I::OUTLINE);
        ctx.fill_rect(0.0, 0.0, p, p);
        ctx.fill_style("#1b1a1d");
        ctx.fill_rect(2.0, 2.0, p - 4.0, p - 4.0);
    });
    cell(ctx, "fill", &mut |ctx| {
        ctx.fill_style("#d8cfae");
        ctx.fill_rect(0.0, 0.0, p, p);
        ctx.fill_style("#f4ecd2");
        ctx.fill_rect(0.0, 0.0, p, 7.0);
        ctx.fill_style("#8f8670");
        ctx.fill_rect(0.0, p - 7.0, p, 7.0);
        ctx.fill_style("#fbf6e6");
        ctx.fill_rect(p - 4.0, 0.0, 4.0, p);
    });
    cell(ctx, "stone-top", &mut |ctx| {
        ctx.fill_style("#6e6960");
        ctx.fill_rect(0.0, 0.0, p, p);
        ctx.fill_style("#8a857a");
        ctx.fill_rect(0.0, 0.0, p, 4.0);
        ctx.fill_rect(0.0, 0.0, 4.0, p);
        ctx.fill_style("#4a4640");
        ctx.fill_rect(0.0, p - 3.0, p, 3.0);
        ctx.fill_rect(p - 3.0, 0.0, 3.0, p);
    });
    cell(ctx, "stone-side", &mut |ctx| {
        ctx.fill_style("#4a4640");
        ctx.fill_rect(0.0, 0.0, p, p);
        ctx.fill_style("#6e6960");
        ctx.fill_rect(0.0, 0.0, p, 3.0);
        ctx.fill_style("#2e2b27");
        for y in [p / 3.0, (2.0 * p) / 3.0] {
            ctx.fill_rect(0.0, y - 1.0, p, 2.0);
        }
        for (x, y0, y1) in [
            (p / 2.0, 0.0, p / 3.0),
            (p / 4.0, p / 3.0, (2.0 * p) / 3.0),
            ((3.0 * p) / 4.0, p / 3.0, (2.0 * p) / 3.0),
            (p / 2.0, (2.0 * p) / 3.0, p),
        ] {
            ctx.fill_rect(x - 1.0, y0, 2.0, y1 - y0);
        }
    });
    cell(ctx, "brass", &mut |ctx| {
        ctx.fill_style(I::BRASS);
        ctx.fill_rect(0.0, 0.0, p, p);
        ctx.fill_style(I::BRASS_LO);
        ctx.fill_rect(0.0, p / 2.0, p, p / 2.0);
    });
    for king in [false, true] {
        for side in [0u32, 1] {
            for on in [false, true] {
                cell(ctx, &stand_key(side, king, on), &mut |ctx| {
                    let tone = if side == 0 { I::BONE } else { I::STONE };
                    let c = p / 2.0;
                    ctx.fill_style(tone);
                    ctx.fill_rect(0.0, 0.0, p, p);
                    ctx.fill_style(I::OUTLINE);
                    ctx.fill_rect(0.0, 0.0, p, 2.0);
                    ctx.fill_rect(0.0, p - 2.0, p, 2.0);
                    let discs = [
                        (I::OUTLINE, 15.0),
                        (if on { I::BRASS } else { I::BONE }, 13.5),
                        (I::OUTLINE, if on { 10.5 } else { 12.0 }),
                        (if king { I::BRASS } else { tone }, if on { 9.5 } else { 11.0 }),
                    ];
                    for (ink, r) in discs {
                        ctx.fill_style(ink);
                        ctx.begin_path();
                        ctx.arc(c, c, r, 0.0, PI * 2.0);
                        ctx.fill();
                    }
                    if king {
                        ctx.stroke_style(tone);
                        ctx.line_width(2.5);
                        ctx.begin_path();
                        ctx.arc(c, c, 6.5, 0.0, PI * 2.0);
                        ctx.stroke();
                    }
                    if side == 1 {
                        ctx.fill_style(I::OUTLINE);
                        for k in 0..8 {
                            let a = (k as f64 * PI) / 4.0;
                            ctx.save();
                            ctx.translate(c + cos(a) * 13.0, c + sin(a) * 13.0);
                            ctx.rotate(a);
                            ctx.fill_rect(-2.5, -1.5, 5.0, 3.0);
                            ctx.restore();
                        }
                    }
                });
            }
        }
    }
}

/// The effects' atlas as RGBA, top row first.
pub fn gambit_fx_picture() -> Picture {
    let mut ctx = Ctx::new();
    paint_gambit_fx(&mut ctx);
    Picture { width: GAMBIT_FX_W, height: GAMBIT_FX_H, rgba: ctx.raster(GAMBIT_FX_W, GAMBIT_FX_H) }
}

/// The mat for `look` as RGBA, top row first.
pub fn gambit_mat_picture(look: &MatLook) -> Picture {
    let mut ctx = Ctx::new();
    paint_gambit_mat(&mut ctx, look);
    Picture { width: GAMBIT_MAT_W, height: GAMBIT_MAT_H, rgba: ctx.raster(GAMBIT_MAT_W, GAMBIT_MAT_H) }
}

/// paintGambitAtlas, its layout: each key's picture (GAMBIT_CELL_W x GAMBIT_CELL_H RGBA, top row first) laid in its
/// cell, a key `cell` answers None for left clear. The pictures are the host's (the card painters are not ported).
pub fn gambit_atlas(cell: &mut dyn FnMut(&str) -> Option<Picture>) -> Picture {
    let (w, h) = (GAMBIT_ATLAS_W, gambit_atlas_h());
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    for key in gambit_atlas_keys() {
        let Some(pic) = cell(key) else { continue };
        let [c, r] = gambit_atlas_cell(key);
        let (ox, oy) = (c * GAMBIT_CELL_W, r * GAMBIT_CELL_H);
        for y in 0..pic.height.min(GAMBIT_CELL_H) {
            for x in 0..pic.width.min(GAMBIT_CELL_W) {
                let s = ((y * pic.width + x) * 4) as usize;
                let d = (((oy + y) * w + ox + x) * 4) as usize;
                rgba[d..d + 4].copy_from_slice(&pic.rgba[s..s + 4]);
            }
        }
    }
    Picture { width: w, height: h, rgba }
}

/// tintGambitAtlas: `ink` laid at `share` over every painted texel (`source-atop`: the picture's own shape).
pub fn tint_gambit_atlas(pic: &Picture, (ink, share): (&str, f64)) -> Picture {
    let c = super::canvas::css_rgb(ink);
    let mut rgba = pic.rgba.clone();
    for px in rgba.chunks_exact_mut(4) {
        if px[3] == 0 {
            continue;
        }
        for i in 0..3 {
            px[i] = round(c[i] as f64 * share + px[i] as f64 * (1.0 - share)).clamp(0.0, 255.0) as u8;
        }
    }
    Picture { width: pic.width, height: pic.height, rgba }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(p: &Picture, x: u32, y: u32) -> [u8; 4] {
        let i = ((y * p.width + x) * 4) as usize;
        [p.rgba[i], p.rgba[i + 1], p.rgba[i + 2], p.rgba[i + 3]]
    }

    #[test]
    fn the_fx_atlas_paints_its_cells() {
        let p = gambit_fx_picture();
        let [c, r] = gambit_fx_cell("shot");
        assert_eq!(at(&p, c * 32 + 16, r * 32 + 16), [0xff, 0xf6, 0xd8, 255]);
        let [c, r] = gambit_fx_cell("ring");
        assert_eq!(at(&p, c * 32 + 16, r * 32 + 16)[3], 0, "the ring's middle clear");
        assert_eq!(at(&p, 0, 0)[3], 0, "a glyph's corner clear");
    }

    #[test]
    fn the_mat_floors_and_marks() {
        let mut tiles = vec![0; (KG_COLS * KG_ROWS) as usize];
        tiles[0] = TILE_WATER;
        let look = MatLook { layout: "pillared-hall".into(), tiles: Some(tiles), ..MatLook::default() };
        let p = gambit_mat_picture(&look);
        assert_eq!(at(&p, 16 + 32, 16), [92, 92, 102, 255], "the hall's second tone (0.36, 0.36, 0.4)");
        assert_eq!(at(&p, 16, 4), [0x1f, 0x3d, 0x5c, 255], "water");
    }

    #[test]
    fn the_tint_keeps_the_clear() {
        let pic = Picture { width: 2, height: 1, rgba: vec![0, 0, 0, 255, 9, 9, 9, 0] };
        let t = tint_gambit_atlas(&pic, ("#ffffff", 0.5));
        assert_eq!(t.rgba, [128, 128, 128, 255, 9, 9, 9, 0]);
    }
}
