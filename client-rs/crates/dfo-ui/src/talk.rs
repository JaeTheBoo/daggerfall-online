//! The talk and message windows of `src/ui/talkWindow.js`: `TalkWindow` (one wrapped message and its goodbye line)
//! and `ChoiceWindow` (wrapped lines over keyed options, or with no options a click-anywhere notice drawn as DFU's
//! message box). Both draw in window pixels, centred, on a flat dark panel, at the host's text scale `s`.
//!
//! Departures: the enhanced skin's notice and dialog arms are not ported (the classic skin is).

use crate::msgbox::{draw_message_box, layout_message_box, BoxRow, MsgBoxArt, DEFAULT_HIGHLIGHT_COLOR};
use crate::native::native_metrics;
use crate::text::{draw_text, measure_text, wrap_text, Font};
use crate::{Quad, Quads, FULL_UV};

pub const PANEL: [f64; 4] = [0.05, 0.05, 0.09, 0.92];
pub const TEXT: [f64; 4] = [0.86, 0.82, 0.68, 1.0];
pub const DIM: [f64; 4] = [0.55, 0.52, 0.45, 1.0];
/// A clickable row's band starts this many native pixels above its glyphs.
pub const ROW_LEAD: f64 = 2.0;
/// The wrap width, in font pixels.
pub const WRAP_W: f64 = 280.0;

/// Lays `lines` out on the flat panel; answers the panel `[x, y, w, h]` and each line's top y.
fn panel(
    out: &mut Quads,
    font: &Font,
    lines: &[String],
    width: f64,
    height: f64,
    s: f64,
    dim: impl Fn(&str) -> bool,
) -> ([f64; 4], Vec<f64>) {
    let widest = lines.iter().map(|l| measure_text(&font.fnt, l)).fold(f64::NEG_INFINITY, f64::max);
    let (w, line_h) = (widest * s + 24.0 * s, 12.0 * s);
    let h = lines.len() as f64 * line_h + 20.0 * s;
    let (x, y) = ((width - w) / 2.0, (height - h) / 2.0);
    out.push(Quad { tex: None, x, y, w, h, uv: FULL_UV, color: PANEL });
    let mut ys = Vec::with_capacity(lines.len());
    let mut ty = y + 12.0 * s;
    for l in lines {
        draw_text(out, font, l, x + 12.0 * s, ty, s, if dim(l) { DIM } else { TEXT });
        ys.push(ty);
        ty += line_h;
    }
    ([x, y, w, h], ys)
}

/// One NPC message; any click or confirm/back closes it.
pub struct TalkWindow {
    pub text: String,
}

impl TalkWindow {
    /// Any click closes it (ActionTextBox's click-anywhere rule): answers true.
    pub fn click(&self) -> bool {
        true
    }

    /// confirm or back (the overlay actions) close it.
    pub fn key(&self, action: &str) -> bool {
        matches!(action, "confirm" | "back")
    }

    pub fn draw(&self, out: &mut Quads, font: &Font, width: f64, height: f64, s: f64) {
        let mut lines = wrap_text(&font.fnt, &self.text, WRAP_W);
        lines.extend(["".to_string(), "Esc - goodbye".to_string()]);
        panel(out, font, &lines, width, height, s, |l| l.starts_with("Esc"));
    }
}

/// One keyed option: `code` is the key (`e.code` or an action name) that picks it.
#[derive(Debug, Clone, PartialEq)]
pub struct ChoiceOption {
    pub code: String,
    pub label: String,
}

/// Lines over keyed options. With no options it is a notice: any key in confirm/back/Escape/Enter/KeyE or any click
/// closes it.
pub struct ChoiceWindow {
    pub lines: Vec<String>,
    pub options: Vec<ChoiceOption>,
    hit_box: Option<[f64; 4]>,
    hit_rows: Vec<(Option<String>, f64, f64)>,
    m: Option<crate::native::Metrics>,
}

/// What a press on a ChoiceWindow answered.
#[derive(Debug, Clone, PartialEq)]
pub enum ChoiceIntent {
    /// The option with this code was picked: run it and close.
    Pick(String),
    /// A notice was dismissed: close.
    Close,
    /// Swallowed.
    None,
}

impl ChoiceWindow {
    pub fn new(lines: Vec<String>, options: Vec<ChoiceOption>) -> ChoiceWindow {
        ChoiceWindow { lines, options, hit_box: None, hit_rows: Vec::new(), m: None }
    }

    pub fn key(&self, code: &str) -> ChoiceIntent {
        if self.options.is_empty() && matches!(code, "back" | "confirm" | "Escape" | "Enter" | "KeyE") {
            return ChoiceIntent::Close;
        }
        match self.options.iter().find(|o| o.code == code) {
            Some(o) => ChoiceIntent::Pick(o.code.clone()),
            None => ChoiceIntent::None,
        }
    }

    /// A press at virtual `(vx, vy)`, converted back through the last draw's metrics to the panel's window pixels.
    pub fn click(&self, vx: f64, vy: f64) -> ChoiceIntent {
        if self.options.is_empty() {
            return ChoiceIntent::Close;
        }
        if let (Some(m), Some([x, _, w, _])) = (self.m, self.hit_box) {
            let (px, py) = (vx * m.s + m.ox, vy * m.s + m.oy);
            if px >= x && px < x + w {
                if let Some((code, ..)) = self.hit_rows.iter().find(|(_, y0, y1)| py >= *y0 && py < *y1) {
                    return self.key(code.as_deref().unwrap_or("confirm"));
                }
            }
        }
        ChoiceIntent::None
    }

    /// `boxes`: with the message-box art a notice draws as the parchment.
    pub fn draw(&mut self, out: &mut Quads, font: &Font, width: f64, height: f64, s: f64, boxes: Option<&MsgBoxArt>) {
        if self.options.is_empty() {
            if let Some(art) = boxes {
                let m = native_metrics(width, height);
                let b = layout_message_box(font, self.lines.iter().map(BoxRow::centred).collect(), &[]);
                draw_message_box(out, art, m, font, &b, None, DEFAULT_HIGHLIGHT_COLOR);
                return;
            }
        }
        let mut lines: Vec<String> = Vec::new();
        for l in &self.lines {
            if l.is_empty() {
                lines.push(String::new());
            } else {
                lines.extend(wrap_text(&font.fnt, l, WRAP_W));
            }
        }
        let labelled: Vec<&ChoiceOption> = self.options.iter().filter(|o| !o.label.is_empty()).collect();
        let body = lines.len() + 1;
        lines.push(String::new());
        lines.extend(labelled.iter().map(|o| o.label.clone()));
        if self.options.is_empty() {
            lines.push("(continue)".to_string());
        }
        let opts = &self.options;
        let (rect, ys) =
            panel(out, font, &lines, width, height, s, |l| l == "(continue)" || opts.iter().any(|o| o.label == l));
        self.m = Some(native_metrics(width, height));
        self.hit_box = Some(rect);
        self.hit_rows = ys
            .iter()
            .enumerate()
            .skip(body)
            .map(|(i, ty)| {
                (labelled.get(i - body).map(|o| o.code.clone()), ty - ROW_LEAD * s, ty - ROW_LEAD * s + 12.0 * s)
            })
            .collect();
    }
}
