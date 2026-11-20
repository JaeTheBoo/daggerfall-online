//! Helpers the talk group's screens share: the modal shell (`.dlg-shell`), the key cap (`.dlg-key`), a press with a
//! key cap and a word (`.dlg-btn`), and a few inks the CSS writes outright. The kit has no key cap and no
//! fixed-colour word, so they live here.

use crate::kit::{Ink, Look, Rect, Role};
use crate::sheet::{Align, Face, Sheet, View};
use crate::tones::{c, Rgba};

/// `.dlg-shell`'s scrim: `rgba(5,6,8,0.5)` over the whole view.
pub const SCRIM: &str = "rgba(5,6,8,0.5)";
/// DFU's lit yellow (`rgb(243,239,44)`) and its drop.
pub const GOLD: &str = "rgb(243,239,44)";
/// The quiet word (`#9c937d`).
pub const QUIET: &str = "#9c937d";
/// The question blue (`#b2cfff`).
pub const QUESTION: &str = "#b2cfff";

/// A word in a fixed colour, with the dress's own shadow or outline.
pub fn ink_of(v: &View, color: &str) -> Ink {
    v.kit().tinted(c(color))
}

/// A word in a fixed colour with no shadow (on a light ground).
pub fn flat_ink(color: Rgba) -> Ink {
    Ink { color, shadow: None, outline: false }
}

/// The scrim and a window of `w` x `h` centred in the view, kept inside a 92% box (`min(560px, 92vw)`).
pub fn modal<R: Clone>(v: &View, s: &mut Sheet<R>, w: f64, h: f64) -> Rect {
    s.fill(v.screen(), c(SCRIM));
    let w = w.min((v.w * 0.92).floor());
    let h = h.min((v.h * 0.92).floor());
    let win = v.screen().centre(w, h);
    s.boxed(win, Role::Window, Look::REST);
    win
}

/// `.dlg-key`'s width for `key` in Small.
pub fn key_cap_w(v: &View, key: &str) -> f64 {
    (v.measure.width(Face::Small, key) + 8.0).max(20.0)
}

/// `.dlg-key`: a light cap with an inset bevel and a dark ring, its key in ink. Brass when `primary`.
pub fn key_cap<R: Clone>(v: &View, s: &mut Sheet<R>, r: Rect, key: &str, primary: bool) {
    let (ground, lo, hi) = if primary { ("#e2b064", "#7a5424", "#f3cf86") } else { ("#c9bfa4", "#7a7260", "#efe8d6") };
    s.fill(r.grow(1.0), c("#050608"));
    s.fill(r, c(ground));
    s.fill(Rect::new(r.x, r.y, r.w, 2.0), c(hi));
    s.fill(Rect::new(r.x, r.y, 2.0, r.h), c(hi));
    s.fill(Rect::new(r.x, r.bottom() - 2.0, r.w, 2.0), c(lo));
    s.fill(Rect::new(r.right() - 2.0, r.y, 2.0, r.h), c(lo));
    s.label(v, r, key, Face::Small, flat_ink(c("#0e1013")));
}

/// The width a `.dlg-btn` wants: its padding, the cap and its gap, and the word (uppercase, as the CSS sets it).
pub fn act_w(v: &View, key: Option<&str>, label: &str) -> f64 {
    let cap = key.map_or(0.0, |k| key_cap_w(v, k) + 10.0);
    (36.0 + cap + v.measure.width(Face::Body, &label.to_uppercase())).max(112.0)
}

/// `.dlg-btn`: a press with an optional key cap before its word. The word is lit on a primary press (the CSS's
/// `.primary` colour); no hit while disabled.
#[allow(clippy::too_many_arguments)]
pub fn act<R: Clone>(
    v: &View,
    s: &mut Sheet<R>,
    r: Rect,
    key: Option<&str>,
    label: &str,
    primary: bool,
    base: Look,
    req: R,
) {
    let role = if primary { Role::Primary } else { Role::Button };
    let look = Look { on: base.on, disabled: base.disabled, focus: base.focus, ..v.look_at(r) };
    let look = if base.disabled { Look { hover: false, pressed: false, ..look } } else { look };
    s.boxed(r, role, look);
    let r = if look.pressed && !look.disabled { r.shift(1.0, 1.0) } else { r };
    let word = label.to_uppercase();
    let ww = v.measure.width(Face::Body, &word);
    let cw = key.map_or(0.0, |k| key_cap_w(v, k) + 10.0);
    let x0 = (r.x + (r.w - cw - ww) / 2.0).floor();
    if let Some(k) = key {
        let kh = 20.0;
        key_cap(v, s, Rect::new(x0, (r.y + (r.h - kh) / 2.0).floor(), key_cap_w(v, k), kh), k, primary);
    }
    let ink = v.kit().ink(role, look);
    let y = (r.y + (r.h - v.measure.line_h(Face::Body)) / 2.0 + 2.0).floor();
    s.text(x0 + cw, y, word, Face::Body, ink, Align::Left);
    if !base.disabled {
        s.hit(r, req);
    }
}

/// Lay `widths` out in rows no wider than `max_w`, `gap` apart, each row centred on `cx` (flex-wrap, centred).
/// Answers each box's top-left, and the height used for rows `row_h` tall.
pub fn wrap_centred(widths: &[f64], max_w: f64, gap: f64, row_h: f64, cx: f64, y: f64) -> (Vec<(f64, f64)>, f64) {
    let mut rows: Vec<Vec<usize>> = vec![Vec::new()];
    let mut used = 0.0;
    for (i, w) in widths.iter().enumerate() {
        let last = rows.last_mut().expect("a row");
        let need = if last.is_empty() { *w } else { used + gap + w };
        if !last.is_empty() && need > max_w {
            rows.push(vec![i]);
            used = *w;
        } else {
            last.push(i);
            used = need;
        }
    }
    let mut out = vec![(0.0, 0.0); widths.len()];
    for (ri, row) in rows.iter().enumerate() {
        let total: f64 = row.iter().map(|&i| widths[i]).sum::<f64>() + gap * row.len().saturating_sub(1) as f64;
        let mut x = (cx - total / 2.0).floor();
        for &i in row {
            out[i] = (x, y + ri as f64 * (row_h + gap));
            x += widths[i] + gap;
        }
    }
    let n = rows.iter().filter(|r| !r.is_empty()).count() as f64;
    (out, n * row_h + (n - 1.0).max(0.0) * gap)
}

/// Whether every box lies inside the view (tests).
#[cfg(test)]
pub fn inside<R: Clone>(v: &View, s: &Sheet<R>) -> bool {
    use crate::sheet::Item;
    let ok = |r: &Rect| r.x >= -0.5 && r.y >= -0.5 && r.right() <= v.w + 0.5 && r.bottom() <= v.h + 0.5;
    // under a clip only the clip itself must lie in the view
    let mut clip: Option<Rect> = None;
    s.items.iter().all(|i| match i {
        Item::Clip { r } => {
            clip = *r;
            r.as_ref().is_none_or(ok)
        }
        Item::Box { r, .. } | Item::Hit { r, .. } => clip.is_some() || ok(r),
        _ => true,
    })
}

/// A scroll window over `r` for content `content_h` tall: the wheel's hit (`req(max)`, under the rows drawn after
/// it), a thumb when the content overflows, and the clip. Answers the offset to draw the content at (`scroll`
/// held to 0..max); the caller draws, then `unclip`s. The app scrolls by `(scroll + dy).clamp(0, max)` on a wheel
/// over a hit whose request is the scroll one (find it with `Sheet::hits`, not `hit_at`).
pub fn scroll_window<R: Clone>(s: &mut Sheet<R>, r: Rect, content_h: f64, scroll: f64, req: impl Fn(f64) -> R) -> f64 {
    let max = (content_h - r.h).max(0.0);
    let at = scroll.clamp(0.0, max);
    s.hit(r, req(max));
    if max > 0.0 {
        let th = (r.h * r.h / content_h).max(16.0);
        s.fill(Rect::new(r.right() - 3.0, r.y + (r.h - th) * at / max, 3.0, th), c("rgba(176,141,74,0.55)"));
    }
    s.clip(r);
    at
}

/// A straight stroke from `(x0, y0)` to `(x1, y1)`, `w` pixels thick, as square steps (the sheet has no line).
#[allow(clippy::too_many_arguments)]
pub fn stroke<R: Clone>(s: &mut Sheet<R>, x0: f64, y0: f64, x1: f64, y1: f64, w: f64, color: Rgba) {
    let (dx, dy) = (x1 - x0, y1 - y0);
    let n = (dx.abs().max(dy.abs()) / w.max(1.0)).ceil().max(1.0) as usize;
    for i in 0..=n {
        let t = i as f64 / n as f64;
        s.fill(Rect::new((x0 + dx * t - w / 2.0).round(), (y0 + dy * t - w / 2.0).round(), w, w), color);
    }
}

/// A diamond (`◆`, `✦`) `size` pixels across centred on `(x, y)`, in 2px steps.
pub fn diamond<R: Clone>(s: &mut Sheet<R>, x: f64, y: f64, size: f64, color: Rgba) {
    let half = (size / 2.0).max(2.0);
    let mut dy = -half;
    while dy < half {
        let w = (2.0 * (half - (dy + 1.0).abs())).max(2.0);
        s.fill(Rect::new((x - w / 2.0).round(), (y + dy).round(), w, 2.0), color);
        dy += 2.0;
    }
}

#[cfg(test)]
pub mod test_view {
    use crate::sheet::{MonoMeasure, View};
    use crate::skin::{Dress, Skin};

    pub static MONO: MonoMeasure = MonoMeasure { glyph: 6.0 };

    /// The two sizes every screen is checked at, in both dresses.
    pub fn views() -> Vec<View<'static>> {
        let mut out = Vec::new();
        for skin in [Skin::Enhanced, Skin::EnhancedPlus] {
            for (w, h) in [(960.0, 600.0), (640.0, 480.0)] {
                out.push(View::new(w, h, Dress::new(skin, None), &MONO));
            }
        }
        out
    }
}
