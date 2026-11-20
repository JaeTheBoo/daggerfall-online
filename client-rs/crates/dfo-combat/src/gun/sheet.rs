//! The guns' sprite geometry: the contact sheet's cells and their shared box (`src/combat/gun/gunSheet.js`), the strips
//! (`src/combat/gun/pistolStrip.js`, `src/combat/gun/thunderlockStrip.js`) and the classic weapon rect (`src/combat/gun/gunPlacement.js` placeSprite). Pixel work
//! (the background key, the content box, the alpha cut) needs the image and stays with the render thread.
//!
//! Full paths of the JS this module ports: `src/combat/gun/gunPlacement.js`.
use dfo_sheet::js::round as js_round;

/// A rectangle: left, top, width, height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    /// Left edge.
    pub x: f64,
    /// Top edge.
    pub y: f64,
    /// Width.
    pub w: f64,
    /// Height.
    pub h: f64,
}

/// The contact sheet's layout: columns, rows and the share of a cell's width the frame number's badge takes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SheetGrid {
    /// Columns.
    pub cols: f64,
    /// Rows.
    pub rows: f64,
    /// The badge gutter, a share of a cell's width.
    pub badge_gutter: f64,
}

/// `SHEET_GRID`.
pub const SHEET_GRID: SheetGrid = SheetGrid { cols: 3.0, rows: 2.0, badge_gutter: 0.12 };
/// `FIRE_FRAMES`: the fire cycle's length, the sheet's frame count.
pub const FIRE_FRAMES: f64 = SHEET_GRID.cols * SHEET_GRID.rows;

/// `cellRect`: cell `i` of the sheet, rows first, with the badge gutter cut off.
pub fn cell_rect(i: f64, sheet_w: f64, sheet_h: f64, grid: SheetGrid) -> Rect {
    let cw = (sheet_w / grid.cols).floor();
    let ch = (sheet_h / grid.rows).floor();
    let gut = js_round(cw * grid.badge_gutter);
    let col = i % grid.cols;
    let row = (i / grid.cols).floor();
    Rect { x: col * cw + gut, y: row * ch, w: cw - gut, h: ch }
}

/// `unionBox`: the one box every given box fits in, or None when none is given.
pub fn union_box(boxes: &[Option<Rect>]) -> Option<Rect> {
    let live: Vec<&Rect> = boxes.iter().flatten().collect();
    if live.is_empty() {
        return None;
    }
    let x0 = live.iter().map(|b| b.x).fold(f64::INFINITY, dfo_motor::jsmath::min);
    let y0 = live.iter().map(|b| b.y).fold(f64::INFINITY, dfo_motor::jsmath::min);
    let x1 = live.iter().map(|b| b.x + b.w).fold(f64::NEG_INFINITY, dfo_motor::jsmath::max);
    let y1 = live.iter().map(|b| b.y + b.h).fold(f64::NEG_INFINITY, dfo_motor::jsmath::max);
    Some(Rect { x: x0, y: y0, w: x1 - x0, h: y1 - y0 })
}

/// `unionDrawRect`: the rect the union-sized image is drawn at, for the anchor frame laid out at `anchor_rect`.
pub fn union_draw_rect(anchor_rect: Rect, anchor: Rect, union: Rect) -> Rect {
    let scale = anchor_rect.w / anchor.w;
    Rect {
        x: anchor_rect.x - (anchor.x - union.x) * scale,
        y: anchor_rect.y - (anchor.y - union.y) * scale,
        w: union.w * scale,
        h: union.h * scale,
    }
}

/// A strip of frames side by side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Strip {
    /// Frames in the strip.
    pub frames: f64,
    /// One cell's width.
    pub cell_w: f64,
    /// One cell's height.
    pub cell_h: f64,
    /// The art's file name.
    pub file: &'static str,
}

/// `PISTOL_STRIP`: the Dwarven Pistolet's six frames.
pub const PISTOL_STRIP: Strip = Strip { frames: 6.0, cell_w: 88.0, cell_h: 113.0, file: "pistol-frames.png" };
/// `THUNDERLOCK_STRIP`: the Dwarven Thunderlock's seven frames.
pub const THUNDERLOCK_STRIP: Strip = Strip { frames: 7.0, cell_w: 160.0, cell_h: 98.0, file: "thunderlock-frames.png" };

/// `stripCellRect`: cell `i` of a strip.
pub fn strip_cell_rect(i: f64, strip: Strip) -> Rect {
    Rect { x: i * strip.cell_w, y: 0.0, w: strip.cell_w, h: strip.cell_h }
}

/// `ALIGN` (`src/combat/weapon/weaponAlign.js`): where a weapon image sits on the surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    /// AlignLeft (0).
    Left,
    /// AlignCenter (1).
    Center,
    /// AlignRight (2).
    Right,
}

impl Align {
    /// The JS number (0, 1, 2); None for anything else.
    pub fn from_index(i: i64) -> Option<Align> {
        match i {
            0 => Some(Align::Left),
            1 => Some(Align::Center),
            2 => Some(Align::Right),
            _ => None,
        }
    }
}

/// placeSprite's inputs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    /// The canvas width.
    pub canvas_w: f64,
    /// The canvas height.
    pub canvas_h: f64,
    /// The frame's width.
    pub frame_w: f64,
    /// The frame's height.
    pub frame_h: f64,
    /// The width as a share of the canvas (0.62 in the JS default).
    pub width_pct: f64,
    /// The alignment.
    pub align: Align,
    /// The alignment's offset, a share of the canvas width.
    pub offset: f64,
    /// The handedness mirror: Right becomes Left.
    pub flip: bool,
    /// Lifts the rect off the bottom.
    pub offset_height: f64,
}

/// `placeSprite`: FPSWeapon's bottom-anchored rect, the width a share of the screen.
pub fn place_sprite(p: Placement) -> Rect {
    let w = p.canvas_w * p.width_pct;
    let h = w * (p.frame_h / p.frame_w);
    let a = if p.flip && p.align == Align::Right { Align::Left } else { p.align };
    let x = match a {
        Align::Left => p.canvas_w * p.offset,
        Align::Center => p.canvas_w / 2.0 - w / 2.0,
        Align::Right => p.canvas_w * (1.0 - p.offset) - w,
    };
    Rect { x, y: p.canvas_h - h - p.offset_height, w, h }
}
