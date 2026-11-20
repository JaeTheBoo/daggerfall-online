//! A centred DOM-style panel on the 320x200 screen for the JS's small DOM dialogs (the journal page, the chat item
//! link card): a title, a sub-line, wrapped body lines, a note and a row of buttons. It lays out and hit-tests.

use dfo_ui::native::{draw_rect, Metrics, DEFAULT_TEXT_COLOR};
use dfo_ui::page::{fit, BAR_BG, CELL_BG, CELL_OFF_BG, DIM_COLOR, PANEL_BG, TITLE_COLOR};
use dfo_ui::text::{measure_text, shadow_text, wrap_text, Font, Label};
use dfo_ui::Quads;

pub const PANEL_W: f64 = 220.0;
pub const LINE_H: f64 = 9.0;
pub const BUTTON_H: f64 = 13.0;
pub const PAD: f64 = 6.0;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct PanelButton {
    pub label: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Panel {
    pub title: String,
    pub sub: Option<String>,
    pub lines: Vec<String>,
    pub note: Option<String>,
    pub buttons: Vec<PanelButton>,
}

/// Where everything stands, in virtual pixels.
#[derive(Debug, Clone, PartialEq)]
pub struct PanelLayout {
    pub rect: [f64; 4],
    pub lines: Vec<String>,
    pub buttons: Vec<[f64; 4]>,
}

pub fn panel_layout(p: &Panel, font: &Font) -> PanelLayout {
    let inner = PANEL_W - PAD * 2.0;
    let mut lines = Vec::new();
    for l in &p.lines {
        if l.is_empty() {
            lines.push(String::new());
        } else {
            lines.extend(wrap_text(&font.fnt, l, inner - 4.0));
        }
    }
    let lines: Vec<String> = lines.into_iter().take(14).collect();
    let mut h = PAD + LINE_H + if p.sub.is_some() { LINE_H } else { 0.0 } + 4.0;
    h += lines.len() as f64 * LINE_H + 6.0;
    if p.note.is_some() {
        h += LINE_H;
    }
    h += BUTTON_H + PAD + 2.0;
    let rect = [((320.0 - PANEL_W) / 2.0).floor(), ((200.0 - h) / 2.0).floor().max(0.0), PANEL_W, h];
    let n = p.buttons.len() as f64;
    let bw = if n > 0.0 { ((inner - (n - 1.0) * 4.0) / n).min(90.0) } else { 0.0 };
    let total = n * bw + (n - 1.0).max(0.0) * 4.0;
    let by = rect[1] + h - PAD - BUTTON_H;
    let buttons = (0..p.buttons.len())
        .map(|i| [rect[0] + (PANEL_W - total) / 2.0 + i as f64 * (bw + 4.0), by, bw, BUTTON_H])
        .collect();
    PanelLayout { rect, lines, buttons }
}

/// The enabled button under `(vx, vy)`.
pub fn panel_hit(p: &Panel, l: &PanelLayout, vx: f64, vy: f64) -> Option<usize> {
    l.buttons
        .iter()
        .zip(&p.buttons)
        .position(|(b, pb)| pb.enabled && vx >= b[0] && vy >= b[1] && vx < b[0] + b[2] && vy < b[1] + b[3])
}

pub fn draw_panel(out: &mut Quads, m: Metrics, font: &Font, p: &Panel, l: &PanelLayout) {
    let [x, y, w, h] = l.rect;
    draw_rect(out, m, x - 1.0, y - 1.0, w + 2.0, h + 2.0, BAR_BG);
    draw_rect(out, m, x, y, w, h, PANEL_BG);
    let mut ly = y + PAD;
    let title = fit(font, &p.title, w - PAD * 2.0);
    shadow_text(out, font, &title, m, x, ly, Label { color: TITLE_COLOR, center_in: Some(w), ..Label::default() });
    ly += LINE_H;
    if let Some(s) = &p.sub {
        let s = fit(font, s, w - PAD * 2.0);
        shadow_text(out, font, &s, m, x, ly, Label { color: DIM_COLOR, center_in: Some(w), ..Label::default() });
        ly += LINE_H;
    }
    ly += 4.0;
    let leaf_h = l.lines.len() as f64 * LINE_H + 4.0;
    draw_rect(out, m, x + PAD, ly - 2.0, w - PAD * 2.0, leaf_h, CELL_OFF_BG);
    for t in &l.lines {
        shadow_text(out, font, t, m, x + PAD + 2.0, ly, Label::default());
        ly += LINE_H;
    }
    ly += 6.0;
    if let Some(n) = &p.note {
        let n = fit(font, n, w - PAD * 2.0);
        shadow_text(out, font, &n, m, x, ly - 2.0, Label { color: DIM_COLOR, center_in: Some(w), ..Label::default() });
    }
    for (b, pb) in l.buttons.iter().zip(&p.buttons) {
        draw_rect(out, m, b[0], b[1], b[2], b[3], if pb.enabled { CELL_BG } else { CELL_OFF_BG });
        let t = fit(font, &pb.label, b[2] - 4.0);
        let color = if pb.enabled { DEFAULT_TEXT_COLOR } else { DIM_COLOR };
        let tx = b[0] + ((b[2] - measure_text(&font.fnt, &t)) / 2.0).floor();
        shadow_text(out, font, &t, m, tx, b[1] + 3.0, Label { color, ..Label::default() });
    }
}
