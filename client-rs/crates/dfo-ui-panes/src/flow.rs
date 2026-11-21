//! A top-down flow over a dfo-ui-enhanced [`Sheet`] for the JS's DOM panels (block boxes stacked down a column, flex
//! rows that wrap): each window states its boxes from its CSS numbers and the kit paints them. A panel laid out from
//! y = 0 is moved to its place afterwards ([`shift`]), so a panel anchored at its bottom (the card tables') can be
//! measured first.

use dfo_ui_enhanced::kit::{Ink, Look, Rect, Role};
use dfo_ui_enhanced::sheet::{Align, Face, Item, Sheet, View};

/// The sheet moved by `(dx, dy)`.
pub fn shift<R>(sheet: Sheet<R>, dx: f64, dy: f64) -> Sheet<R> {
    let s = |r: Rect| r.shift(dx, dy);
    Sheet {
        items: sheet
            .items
            .into_iter()
            .map(|i| match i {
                Item::Box { r, role, look } => Item::Box { r: s(r), role, look },
                Item::Fill { r, color } => Item::Fill { r: s(r), color },
                Item::Meter { r, frac, color } => Item::Meter { r: s(r), frac, color },
                Item::Text { x, y, text, face, ink, align } => {
                    Item::Text { x: x + dx, y: y + dy, text, face, ink, align }
                }
                Item::Image { r, tex, uv, tint } => Item::Image { r: s(r), tex, uv, tint },
                Item::Backdrop { r } => Item::Backdrop { r: s(r) },
                Item::Hit { r, req } => Item::Hit { r: s(r), req },
                Item::Clip { r } => Item::Clip { r: r.map(s) },
            })
            .collect(),
    }
}

/// The face a CSS font size stands for: 17px and up the title face, 14-16px the body, smaller the small print.
pub fn face_of(px: f64) -> Face {
    if px >= 17.0 {
        Face::Title
    } else if px >= 14.0 {
        Face::Body
    } else {
        Face::Small
    }
}

/// A column being filled from `y` down, `w` wide from `x`.
pub struct Flow<'a, 'v, R> {
    pub sheet: &'a mut Sheet<R>,
    pub v: &'a View<'v>,
    pub x: f64,
    pub w: f64,
    pub y: f64,
}

impl<'a, 'v, R: Clone> Flow<'a, 'v, R> {
    pub fn new(sheet: &'a mut Sheet<R>, v: &'a View<'v>, x: f64, w: f64, y: f64) -> Self {
        Flow { sheet, v, x, w, y }
    }

    /// Words wrapped to the column at a CSS line height `lh` (the face's own when 0), indented by `indent`.
    pub fn para(&mut self, text: &str, face: Face, ink: Ink, lh: f64, indent: f64) {
        let own = self.v.measure.line_h(face);
        let lh = if lh > 0.0 { lh } else { own };
        let lead = ((lh - own) / 2.0).max(0.0).floor();
        for line in self.v.measure.wrap(face, text, self.w - indent) {
            self.sheet.text(self.x + indent, self.y + lead, line, face, ink, Align::Left);
            self.y += lh;
        }
    }

    /// One line cut to the column with an ellipsis (`white-space: nowrap; text-overflow: ellipsis`).
    pub fn line(&mut self, text: &str, face: Face, ink: Ink, lh: f64) {
        let own = self.v.measure.line_h(face);
        let lead = ((lh - own) / 2.0).max(0.0).floor();
        let t = ellipsis(self.v, face, text, self.w);
        self.sheet.text(self.x, self.y + lead, t, face, ink, Align::Left);
        self.y += lh;
    }

    pub fn gap(&mut self, d: f64) {
        self.y += d;
    }

    /// A bordered section (`padding: pad_y pad_x pad_b; border 2px`) holding what `body` lays inside; answers its box.
    pub fn section(&mut self, role: Role, pad: [f64; 3], body: impl FnOnce(&mut Flow<'_, 'v, R>)) -> Rect {
        let top = self.y;
        let at = self.sheet.items.len();
        let mut inner = Flow {
            sheet: &mut *self.sheet,
            v: self.v,
            x: self.x + 2.0 + pad[1],
            w: self.w - 4.0 - 2.0 * pad[1],
            y: top + 2.0 + pad[0],
        };
        body(&mut inner);
        let bottom = inner.y + pad[2] + 2.0;
        let r = Rect::new(self.x, top, self.w, bottom - top);
        self.sheet.items.insert(at, Item::Box { r, role, look: Look::REST });
        self.y = bottom;
        r
    }

    /// Boxes of the given sizes laid left to right, wrapping (`display: flex; flex-wrap: wrap; gap`); each is drawn by
    /// `cell(sheet, rect, index)`. Answers the rows' total height.
    pub fn wrap_row(
        &mut self,
        sizes: &[(f64, f64)],
        gap: (f64, f64),
        mut cell: impl FnMut(&mut Sheet<R>, Rect, usize),
    ) {
        let (mut cx, mut row_h, mut y) = (self.x, 0.0f64, self.y);
        for (i, &(w, h)) in sizes.iter().enumerate() {
            if cx > self.x && cx + w > self.x + self.w {
                y += row_h + gap.1;
                cx = self.x;
                row_h = 0.0;
            }
            cell(self.sheet, Rect::new(cx, y, w, h), i);
            cx += w + gap.0;
            row_h = row_h.max(h);
        }
        if !sizes.is_empty() {
            self.y = y + row_h;
        }
    }
}

/// `text` cut to `w` with an ellipsis.
pub fn ellipsis(v: &View, face: Face, text: &str, w: f64) -> String {
    if v.measure.width(face, text) <= w {
        return text.to_string();
    }
    let mut s: String = text.to_string();
    while !s.is_empty() && v.measure.width(face, &format!("{s}...")) > w {
        s.pop();
    }
    format!("{}...", s.trim_end())
}

/// A press's box width for its label: `padding` each side plus a 2px border.
pub fn button_w(v: &View, face: Face, label: &str, padding: f64) -> f64 {
    (v.measure.width(face, label) + 2.0 * padding + 4.0).ceil()
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_ui_enhanced::sheet::MonoMeasure;
    use dfo_ui_enhanced::skin::{Dress, Skin};

    #[test]
    fn wrap_row_wraps_and_shift_moves_hits() {
        let m = MonoMeasure { glyph: 6.0 };
        let v = View::new(200.0, 200.0, Dress::new(Skin::EnhancedPlus, None), &m);
        let mut s: Sheet<usize> = Sheet::new();
        let mut f = Flow::new(&mut s, &v, 0.0, 100.0, 10.0);
        f.wrap_row(&[(40.0, 10.0), (40.0, 12.0), (40.0, 10.0)], (8.0, 4.0), |sh, r, i| sh.hit(r, i));
        assert_eq!(f.y, 10.0 + 12.0 + 4.0 + 10.0);
        let s = shift(s, 5.0, 100.0);
        assert_eq!(s.hit_at(5.0 + 1.0, 110.0 + 1.0), Some(0));
        assert_eq!(s.hit_at(5.0 + 1.0, 110.0 + 16.0 + 1.0), Some(2), "the third box wrapped to the second row");
    }
}
