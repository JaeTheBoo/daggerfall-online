//! The siege's HUD (`src/ui/siegeHud.js`): a bar across the top with the battle's line and the banners' line, each
//! side's shield at its ends, the Gatehouse/Ram/Walls line when there are works, the sides' counts under it, the
//! player's own lines in the lower right, Leave under the bar, and the result's card with Claim and Close once the
//! battle ends.
//!
//! The lines are the siege's model (src/net/siege/siegeLink.js `siegeHudModel`, the rules crate's); the host hands them in
//! as a [`SiegeModel`] and the shields' textures. Claim and Leave go out as [`SiegeOut`].

use dfo_ui::{Quad, Quads, TexId, FULL_UV};
use dfo_ui_enhanced::tones::c;
use dfo_ui_enhanced::webfont::WebFace;

pub const LEAVE: &str = "Leave";
pub const CLOSE: &str = "Close";
pub const CLAIM: &str = "Claim";

#[derive(Debug, Clone, PartialEq, Default)]
pub struct SiegeCard {
    pub title: String,
    pub line: String,
    pub honour: String,
    pub claim: bool,
}

/// `siegeHudModel`'s answer.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SiegeModel {
    /// The battle's line and the banners' line.
    pub bar: [String; 2],
    pub sides: String,
    pub own: Vec<String>,
    pub works: Option<String>,
    pub card: Option<SiegeCard>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SiegeOut {
    Claim,
    Leave,
}

/// The faces: 13px for the bar, 12px for the small lines, 15px for the card's title.
pub struct SiegeFaces<'a> {
    pub body: &'a WebFace,
    pub small: &'a WebFace,
    pub title: &'a WebFace,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SiegeHud {
    /// The open zone's readout has nothing to leave.
    pub can_leave: bool,
    leave: Option<[f64; 4]>,
    claim: Option<[f64; 4]>,
    close: Option<[f64; 4]>,
}

fn fill(out: &mut Quads, r: [f64; 4], col: [f64; 4]) {
    out.push(Quad { tex: None, x: r[0], y: r[1], w: r[2], h: r[3], uv: FULL_UV, color: col });
}

fn frame(out: &mut Quads, r: [f64; 4], edge: [f64; 4], ground: [f64; 4]) {
    fill(out, r, edge);
    fill(out, [r[0] + 1.0, r[1] + 1.0, r[2] - 2.0, r[3] - 2.0], ground);
}

/// A word with the CSS's dark halo (`0 0 3px #000`), drawn as four offset shadows.
fn haloed(out: &mut Quads, f: &WebFace, t: &str, x: f64, y: f64, col: [f64; 4]) {
    for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
        f.draw(out, t, x + dx, y + dy, [0.0, 0.0, 0.0, 0.8]);
    }
    f.draw(out, t, x, y, col);
}

fn inside(r: Option<[f64; 4]>, x: f64, y: f64) -> bool {
    r.is_some_and(|r| x >= r[0] && y >= r[1] && x < r[0] + r[2] && y < r[1] + r[3])
}

impl SiegeHud {
    pub fn new(can_leave: bool) -> Self {
        SiegeHud { can_leave, ..Default::default() }
    }

    pub fn click(&self, x: f64, y: f64) -> Option<SiegeOut> {
        if inside(self.claim, x, y) {
            Some(SiegeOut::Claim)
        } else if inside(self.close, x, y) || inside(self.leave, x, y) {
            Some(SiegeOut::Leave)
        } else {
            None
        }
    }

    /// The HUD for `m` on a `width` x `height` window; `arms` the defenders' and attackers' shields.
    pub fn draw(
        &mut self,
        out: &mut Quads,
        f: &SiegeFaces,
        m: &SiegeModel,
        arms: [Option<TexId>; 2],
        width: f64,
        height: f64,
    ) {
        let ink = c("#efe2c8");
        let w = 760f64.min(width * 0.94);
        let x = ((width - w) / 2.0).round();
        let mut y = 58.0;
        let mut lines: Vec<(&WebFace, &str, [f64; 4])> = vec![(f.body, &m.bar[0], ink), (f.body, &m.bar[1], ink)];
        if let Some(wk) = m.works.as_deref().filter(|s| !s.is_empty()) {
            lines.push((f.small, wk, c("#e8c890")));
        }
        let bar_h = 6.0 + dfo_js::sum(lines.iter().map(|l| l.0.line_h)) + 2.0 * (lines.len() - 1) as f64;
        frame(out, [x, y, w, bar_h], c("rgba(220,190,120,0.55)"), c("rgba(10,8,6,0.55)"));
        for (i, tex) in arms.iter().enumerate() {
            if let Some(t) = tex {
                let ax = if i == 0 { x + 6.0 } else { x + w - 28.0 };
                out.push(Quad { tex: Some(*t), x: ax, y: y + 4.0, w: 22.0, h: 26.0, uv: FULL_UV, color: [1.0; 4] });
            }
        }
        let mut ly = y + 3.0;
        for (face, t, col) in &lines {
            haloed(out, face, t, x + (w - face.width(t)) / 2.0, ly, *col);
            ly += face.line_h + 2.0;
        }
        y += bar_h;
        self.leave = None;
        if m.card.is_none() && self.can_leave {
            let lw = f.small.width(LEAVE) + 16.0;
            let r = [x + (w - lw) / 2.0, y + 3.0, lw, f.small.line_h + 4.0];
            frame(out, r, c("#767676"), c("#efefef"));
            f.small.draw(out, LEAVE, r[0] + 8.0, r[1] + 2.0, c("#000000"));
            self.leave = Some(r);
            y = r[1] + r[3];
        }
        if !m.sides.is_empty() {
            haloed(
                out,
                f.small,
                &m.sides,
                x + (w - f.small.width(&m.sides)) / 2.0,
                y + 3.0,
                [ink[0], ink[1], ink[2], 0.9],
            );
            y += 3.0 + f.small.line_h;
        }
        let own_h = f.body.line_h * m.own.len() as f64;
        for (i, l) in m.own.iter().enumerate() {
            let ox = width - 24.0 - f.body.width(l);
            haloed(out, f.body, l, ox, height - 120.0 - own_h + i as f64 * f.body.line_h, ink);
        }
        self.claim = None;
        self.close = None;
        if let Some(card) = &m.card {
            let cw = 520f64.min(width * 0.9);
            let cx = ((width - cw) / 2.0).round();
            let cy = y + 18.0;
            let btn_h = f.body.line_h + 6.0;
            let ch = 20.0 + f.title.line_h + 2.0 * f.body.line_h + 8.0 + btn_h;
            frame(out, [cx, cy, cw, ch], c("rgba(240,210,140,0.8)"), c("rgba(14,10,6,0.85)"));
            let mut ty = cy + 10.0;
            haloed(out, f.title, &card.title, cx + 14.0, ty, ink);
            ty += f.title.line_h;
            for l in [&card.line, &card.honour] {
                haloed(out, f.body, l, cx + 14.0, ty, ink);
                ty += f.body.line_h;
            }
            let mut bx = cx + cw - 14.0;
            for (word, claim) in [(CLOSE, false), (CLAIM, true)] {
                if claim && !card.claim {
                    continue;
                }
                let bw = f.body.width(word) + 16.0;
                bx -= bw;
                let r = [bx, ty + 8.0, bw, btn_h];
                frame(out, r, c("#767676"), c("#efefef"));
                f.body.draw(out, word, r[0] + 8.0, r[1] + 3.0, c("#000000"));
                if claim {
                    self.claim = Some(r);
                } else {
                    self.close = Some(r);
                }
                bx -= 6.0;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_ui_enhanced::webfont::rasterise;

    #[test]
    fn leave_shows_only_without_a_card() {
        let face = rasterise(13.0, 400).face(TexId(1), 0.0);
        let f = SiegeFaces { body: &face, small: &face, title: &face };
        let m = SiegeModel { bar: ["Siege of Wayrest".into(), "10:00".into()], ..Default::default() };
        let mut hud = SiegeHud::new(true);
        let mut q = Vec::new();
        hud.draw(&mut q, &f, &m, [None, None], 960.0, 600.0);
        let [x, y, w, h] = hud.leave.unwrap();
        assert_eq!(hud.click(x + w / 2.0, y + h / 2.0), Some(SiegeOut::Leave));
        let mut zone = SiegeHud::new(false);
        zone.draw(&mut q, &f, &m, [None, None], 960.0, 600.0);
        assert!(zone.leave.is_none());
    }
}
