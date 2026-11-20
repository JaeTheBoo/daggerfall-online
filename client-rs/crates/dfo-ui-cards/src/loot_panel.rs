//! The classic skin's loot list beside the crosshair (src/ui/classicLootPanel.js): a tooltip box, or the grimoire pack's
//! parchment cut at its two rules and stretched to the rows. The rows are the server's loot frame; nothing is decided.

use dfo_ui::hud::Art;
use dfo_ui::native::{draw_img_crop, draw_rect, Metrics, NATIVE_H, NATIVE_W};
use dfo_ui::text::{draw_text, measure_text, Font};
use dfo_ui::Quads;

pub const PARCHMENT_FILE: &str = "grimoire-loot-parchment.png";
pub const P_W: f64 = 106.0;
pub const P_H: f64 = 180.0;
pub const P_CUT_TOP: f64 = 40.0;
pub const P_CUT_BOTTOM: f64 = 140.0;
pub const P_TITLE_Y: f64 = 24.0;
pub const P_TEXT_X: f64 = 16.0;
pub const P_TEXT_W: f64 = 74.0;
pub const P_FOOT_Y: f64 = 146.0;
pub const PARCHMENT_INK: [f64; 4] = [0.23, 0.13, 0.05, 1.0];
pub const PARCHMENT_LIT: [f64; 4] = [0.42, 0.24, 0.08, 0.35];
pub const PANEL_OFFSET_X: f64 = 24.0;
pub const TOOLTIP_MARGIN: f64 = 2.0;
pub const TOOLTIP_BG: [f64; 4] = [64.0 / 255.0, 64.0 / 255.0, 64.0 / 255.0, 210.0 / 255.0];
pub const TOOLTIP_FG: [f64; 4] = [230.0 / 255.0, 230.0 / 255.0, 200.0 / 255.0, 1.0];
/// `PLAQUE_MINE_TAG`: a row of this player's own bonus says so.
pub const MINE_TAG: &str = "yours";

#[derive(Debug, Clone, PartialEq, Default)]
pub struct LootRow {
    pub name: String,
    pub stack: u32,
    pub mine: bool,
}

/// The server's loot frame for the pile under the crosshair.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LootFrame {
    pub title: String,
    pub rows: Vec<LootRow>,
    /// Rows scrolled off above, and left below.
    pub above: u32,
    pub rest: u32,
}

/// `lootPanelLines`: the rows' words and the "more" foot.
pub fn loot_panel_lines(f: &LootFrame) -> (Vec<String>, Option<String>) {
    let rows = f
        .rows
        .iter()
        .map(|r| {
            let base = if r.stack > 1 { format!("{} ({})", r.name, r.stack) } else { r.name.clone() };
            if r.mine {
                format!("{base} - {MINE_TAG}")
            } else {
                base
            }
        })
        .collect();
    let more = match (f.above, f.rest) {
        (0, 0) => None,
        (0, r) => Some(format!("and {r} more")),
        (a, 0) => Some(format!("{a} more above")),
        (a, r) => Some(format!("{a} above, {r} more")),
    };
    (rows, more)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LootLayout {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub parchment: bool,
    pub row_h: f64,
    pub rows_y: f64,
    pub middle: f64,
    pub title_y: f64,
    pub foot_y: f64,
}

/// `lootPanelLayout`: beside the crosshair (`centre_y`), never under `bottom` (the HUD's floor), in virtual pixels.
pub fn loot_panel_layout(f: &LootFrame, glyph_h: f64, parchment: bool, centre_y: f64, bottom: f64) -> LootLayout {
    let (rows, more) = loot_panel_lines(f);
    let n = rows.len() as f64;
    let top = |h: f64| ((bottom.floor() - h - 2.0).min((centre_y - h / 2.0 + 0.5).floor())).max(2.0);
    if parchment {
        let row_h = glyph_h + 1.0;
        let middle = row_h.max(n * row_h) + 6.0;
        let h = P_CUT_TOP + middle + (P_H - P_CUT_BOTTOM);
        let x = (NATIVE_W - P_W - 2.0).min(NATIVE_W / 2.0 + PANEL_OFFSET_X);
        let y = top(h);
        return LootLayout {
            x,
            y,
            w: P_W,
            h,
            parchment,
            row_h,
            rows_y: y + P_CUT_TOP + 3.0,
            middle,
            title_y: y + P_TITLE_Y,
            foot_y: y + P_CUT_TOP + middle + (P_FOOT_Y - P_CUT_BOTTOM),
        };
    }
    let lines = 1.0 + n + if more.is_some() { 1.0 } else { 0.0 };
    let w = 120.0;
    let h = lines * glyph_h + 2.0 * TOOLTIP_MARGIN + 2.0;
    let x = (NATIVE_W - w - 2.0).min(NATIVE_W / 2.0 + PANEL_OFFSET_X);
    let y = top(h);
    LootLayout {
        x,
        y,
        w,
        h,
        parchment,
        row_h: glyph_h,
        rows_y: y + TOOLTIP_MARGIN + glyph_h + 2.0,
        middle: 0.0,
        title_y: y + TOOLTIP_MARGIN,
        foot_y: y + TOOLTIP_MARGIN + (1.0 + n) * glyph_h + 2.0,
    }
}

/// `lootPanelBounds`: the reticle's and the HUD floor's window y in virtual pixels.
pub fn loot_panel_bounds(m: Metrics, reticle_y: Option<f64>, floor_y: Option<f64>) -> (f64, f64) {
    (
        reticle_y.map_or(NATIVE_H / 2.0, |y| (y - m.oy) / m.s),
        floor_y.map_or(NATIVE_H, |y| NATIVE_H.min((y - m.oy) / m.s)),
    )
}

/// A row too wide is cut and ends in an ellipsis.
pub fn fit(font: &Font, text: &str, w: f64) -> String {
    if measure_text(&font.fnt, text) <= w {
        return text.into();
    }
    let mut t: Vec<char> = text.chars().collect();
    while t.len() > 1 && measure_text(&font.fnt, &format!("{}\u{2026}", t.iter().collect::<String>())) > w {
        t.pop();
    }
    format!("{}\u{2026}", t.into_iter().collect::<String>())
}

/// `drawLootPanel`: `lit` is the row under the pointer; `parchment` is the grimoire pack's picture when it is on.
#[allow(clippy::too_many_arguments)]
pub fn draw_loot_panel(
    out: &mut Quads,
    m: Metrics,
    font: &Font,
    f: &LootFrame,
    lit: Option<usize>,
    parchment: Option<Art>,
    reticle_y: Option<f64>,
    floor_y: Option<f64>,
) -> Option<LootLayout> {
    if f.rows.is_empty() {
        return None;
    }
    let glyph = font.fnt.fixed_height as f64;
    let (centre_y, bottom) = loot_panel_bounds(m, reticle_y, floor_y);
    let l = loot_panel_layout(f, glyph, parchment.is_some(), centre_y, bottom);
    let (rows, more) = loot_panel_lines(f);
    let text = |out: &mut Quads, s: &str, x: f64, y: f64, c: [f64; 4]| {
        draw_text(out, font, s, m.ox + x * m.s, m.oy + y * m.s, m.s, c);
    };
    if let Some(sheet) = parchment {
        draw_img_crop(out, sheet, m, [0.0, 0.0, P_W, P_CUT_TOP], [l.x, l.y, P_W, P_CUT_TOP]);
        draw_img_crop(
            out,
            sheet,
            m,
            [0.0, P_CUT_TOP, P_W, P_CUT_BOTTOM - P_CUT_TOP],
            [l.x, l.y + P_CUT_TOP, P_W, l.middle],
        );
        let bot = [l.x, l.y + P_CUT_TOP + l.middle, P_W, P_H - P_CUT_BOTTOM];
        draw_img_crop(out, sheet, m, [0.0, P_CUT_BOTTOM, P_W, P_H - P_CUT_BOTTOM], bot);
        let t = fit(font, &f.title, P_TEXT_W);
        text(out, &t, l.x + (P_W - measure_text(&font.fnt, &t)) / 2.0, l.title_y, PARCHMENT_INK);
        for (i, r) in rows.iter().enumerate() {
            let y = l.rows_y + i as f64 * l.row_h;
            if lit == Some(i) {
                draw_rect(out, m, l.x + P_TEXT_X - 2.0, y - 1.0, P_TEXT_W + 4.0, l.row_h, PARCHMENT_LIT);
            }
            text(out, &fit(font, r, P_TEXT_W), l.x + P_TEXT_X, y, PARCHMENT_INK);
        }
        if let Some(mo) = more {
            let x = l.x + (P_W - measure_text(&font.fnt, &mo)) / 2.0;
            text(out, &fit(font, &mo, P_TEXT_W), x, l.foot_y, PARCHMENT_INK);
        }
        return Some(l);
    }
    draw_rect(out, m, l.x, l.y, l.w, l.h, TOOLTIP_BG);
    let inner = l.w - 2.0 * TOOLTIP_MARGIN;
    text(out, &fit(font, &f.title, inner), l.x + TOOLTIP_MARGIN, l.title_y, TOOLTIP_FG);
    for (i, r) in rows.iter().enumerate() {
        let y = l.rows_y + i as f64 * l.row_h;
        if lit == Some(i) {
            let [r0, g, b, _] = TOOLTIP_FG;
            draw_rect(out, m, l.x + 1.0, y - 1.0, l.w - 2.0, l.row_h, [r0, g, b, 0.25]);
        }
        text(out, &fit(font, r, inner), l.x + TOOLTIP_MARGIN, y, TOOLTIP_FG);
    }
    if let Some(mo) = more {
        text(out, &fit(font, &mo, inner), l.x + TOOLTIP_MARGIN, l.foot_y, TOOLTIP_FG);
    }
    Some(l)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame() -> LootFrame {
        LootFrame {
            title: "Corpse".into(),
            rows: vec![
                LootRow { name: "Gold".into(), stack: 12, mine: false },
                LootRow { name: "Ruby".into(), stack: 1, mine: true },
            ],
            above: 0,
            rest: 3,
        }
    }

    #[test]
    fn words_and_layout() {
        let (rows, more) = loot_panel_lines(&frame());
        assert_eq!(rows, ["Gold (12)", "Ruby - yours"]);
        assert_eq!(more.as_deref(), Some("and 3 more"));
        let l = loot_panel_layout(&frame(), 7.0, false, 100.0, 200.0);
        // 4 lines of 7, margins 2+2, plus 2: 34 high, centred on 100
        assert_eq!((l.x, l.y, l.w, l.h), (184.0, 83.0, 120.0, 34.0));
        let p = loot_panel_layout(&frame(), 7.0, true, 100.0, 120.0);
        // the body is 2 rows of 8 + 6 = 22; 40 + 22 + 40 = 102; kept 2 over the floor at 120
        assert_eq!((p.x, p.y, p.h, p.middle), (184.0, 16.0, 102.0, 22.0));
    }
}
