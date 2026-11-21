//! The movable HUD (`src/ui/hud/hudLayout.js`) over the Enhanced HUD: the player's layout moved onto each piece the
//! sheet drew (`dfo_ui_enhanced::play::hud::sheet_pieces`), and the editor (Alt+U, Enhanced Plus only) that moves
//! them. The layout and the editor's switches are the player's own preferences, kept in the store; nothing here
//! reaches the game.

use dfo_ui::Quads;
use dfo_ui_hud::layout::{hidden, HudEditor, HudLayout, HudPrefs, PieceLayout, Seen};
use serde_json::{json, Map, Value};

use super::PEv;
use crate::store::Store;

pub const LOCKED: &str = "UI/hudLocked";
pub const LAYOUT: &str = "UI/hudLayout";
pub const SPLIT: &str = "UI/hudBarsSplit";
pub const SNAP: &str = "UI/hudSnap";

/// The editor, its switches, the layout, and where the last frame's pieces stood on their own (the sheet's rects).
#[derive(Debug)]
pub struct HudArrange {
    pub editor: HudEditor,
    pub prefs: HudPrefs,
    pub layout: HudLayout,
    pub seen: Vec<Seen>,
    /// An Alt key is down.
    pub alt: bool,
}

impl Default for HudArrange {
    fn default() -> Self {
        HudArrange {
            editor: HudEditor::new(),
            prefs: HudPrefs::default(),
            layout: HudLayout::default(),
            seen: Vec::new(),
            alt: false,
        }
    }
}

/// `hudLayout`'s stored form: `{id: {x, y, s, l, off, t}}`, each field only where it is not the sheet's own.
pub fn layout_json(l: &HudLayout) -> String {
    let mut m = Map::new();
    for (id, o) in &l.pieces {
        let mut v = Map::new();
        for (k, x, plain) in [("x", o.x, 0.0), ("y", o.y, 0.0), ("s", o.s, 1.0), ("l", o.l, 1.0)] {
            if x != plain {
                v.insert(k.into(), json!(x));
            }
        }
        if o.off {
            v.insert("off".into(), json!(true));
        }
        if o.t {
            v.insert("t".into(), json!(true));
        }
        m.insert(id.clone(), Value::Object(v));
    }
    Value::Object(m).to_string()
}

/// The stored layout read back; a broken or missing one is the sheet's own.
pub fn layout_of(text: &str) -> HudLayout {
    let mut out = HudLayout::default();
    let Ok(Value::Object(m)) = serde_json::from_str::<Value>(text) else { return out };
    for (id, v) in m {
        let n = |k: &str, d: f64| v.get(k).and_then(Value::as_f64).filter(|x| x.is_finite()).unwrap_or(d);
        let b = |k: &str| v.get(k).and_then(Value::as_bool).unwrap_or(false);
        let o =
            PieceLayout { x: n("x", 0.0), y: n("y", 0.0), s: n("s", 1.0), l: n("l", 1.0), off: b("off"), t: b("t") };
        out.save(&id, Some(o));
    }
    out
}

/// `(x, y)` carried from box `a` onto box `b`.
fn carry(a: [f64; 4], b: [f64; 4], (x, y): (f64, f64)) -> (f64, f64) {
    let sx = if a[2] > 0.0 { b[2] / a[2] } else { 1.0 };
    let sy = if a[3] > 0.0 { b[3] / a[3] } else { 1.0 };
    (b[0] + (x - a[0]) * sx, b[1] + (y - a[1]) * sy)
}

/// The box `quads` cover.
fn bounds(quads: &[dfo_ui::Quad]) -> Option<[f64; 4]> {
    let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for d in quads {
        (x0, y0, x1, y1) = (x0.min(d.x), y0.min(d.y), x1.max(d.x + d.w), y1.max(d.y + d.h));
    }
    (x1 > x0 && y1 > y0).then_some([x0, y0, x1 - x0, y1 - y0])
}

impl HudArrange {
    /// The stored switches and layout, read each frame (a settings page or another window may change them).
    pub fn sync(&mut self, store: &Store, plus: bool, grimoire: bool) {
        let on = |k: &str, d: &str| store.get(k, d) == "True";
        self.prefs = HudPrefs {
            locked: on(LOCKED, "True"),
            bars_split: on(SPLIT, "False"),
            snap: on(SNAP, "True"),
            enhanced: plus,
            grimoire,
        };
        // the live drag holds its own layout until it is let go
        if self.editor.dragging().is_none() {
            self.layout = layout_of(store.get(LAYOUT, "{}"));
        }
    }

    /// What the editor changed, for the store.
    pub fn stored(&self) -> Vec<(&'static str, String)> {
        let b = |v: bool| if v { "True" } else { "False" }.to_string();
        vec![
            (LOCKED, b(self.prefs.locked)),
            (SPLIT, b(self.prefs.bars_split)),
            (SNAP, b(self.prefs.snap)),
            (LAYOUT, layout_json(&self.layout)),
        ]
    }

    /// A key while no window is up: Alt+U opens or shuts the editor. Answers whether it took the key.
    pub fn key(&mut self, code: &str, down: bool, repeat: bool, other_mods: bool) -> bool {
        if code.starts_with("Alt") {
            self.alt = down;
        }
        down && self.editor.key(&mut self.prefs, &mut self.layout, code, self.alt, other_mods, false, repeat)
    }

    /// A pointer event over the world while the editor is up. Answers whether it took it.
    pub fn pointer(&mut self, ev: PEv, font: &dfo_ui::text::Font, view: (f64, f64)) -> bool {
        if !self.prefs.arranging() {
            return false;
        }
        let seen = std::mem::take(&mut self.seen);
        let took = match ev {
            PEv::Down { x, y, right: false, .. } => {
                self.editor.down(&mut self.prefs, &mut self.layout, &seen, font, view, x, y, self.alt)
            }
            PEv::Move { x, y, .. } => {
                self.editor.moved(&self.prefs, &self.layout, &seen, view, x, y);
                self.editor.dragging().is_some()
            }
            PEv::Up { .. } | PEv::Lost => {
                self.editor.up(&mut self.layout);
                true
            }
            _ => false,
        };
        self.seen = seen;
        took
    }

    /// Moves each piece's quads (the runs `pieces` name in `q`, from item runs `spans`) to its layout's place, and
    /// keeps where each stood on its own for the editor (the frame clears [`HudArrange::seen`] first). An inner piece (a bar in the three) moves first, then rides
    /// its outer piece. A piece switched off is not drawn in play, and drawn faint while the editor is up.
    pub fn apply(
        &mut self,
        q: &mut [dfo_ui::Quad],
        spans: &[std::ops::Range<usize>],
        pieces: &[(&'static str, std::ops::Range<usize>)],
    ) {
        let runs: Vec<(&'static str, std::ops::Range<usize>, [f64; 4])> = pieces
            .iter()
            .filter_map(|(id, items)| {
                let run = spans.get(items.start)?.start..spans.get(items.end.checked_sub(1)?)?.end;
                Some((*id, run.clone(), bounds(&q[run])?))
            })
            .collect();
        let mut order: Vec<usize> = (0..runs.len()).collect();
        order.sort_by_key(|&i| runs[i].1.len());
        for &i in &order {
            let (id, run, base) = &runs[i];
            let o = self.editor.placed(&self.layout, &[(*id, *base)])[0].1;
            // the editor reads an inner piece where its outer piece put it
            let outer = runs.iter().find(|(oid, r, _)| oid != id && r.start <= run.start && r.end >= run.end);
            let at = outer.map_or(*base, |(oid, _, ob)| {
                let to = self.editor.placed(&self.layout, &[(*oid, *ob)])[0].1;
                let (x, y) = carry(*ob, to, (base[0], base[1]));
                let (x1, y1) = carry(*ob, to, (base[0] + base[2], base[1] + base[3]));
                [x, y, x1 - x, y1 - y]
            });
            self.seen.push((*id, at));
            // Enhanced Plus only: under another skin every piece stands where its sheet put it
            if !self.prefs.enhanced {
                continue;
            }
            let off = hidden(&self.prefs, &self.layout, id);
            for d in &mut q[run.clone()] {
                let (x, y) = carry(*base, o, (d.x, d.y));
                let (x1, y1) = carry(*base, o, (d.x + d.w, d.y + d.h));
                // A length (`l`) stretches the bar's fills; a picture or a glyph keeps its shape at the size's scale,
                // held to the nearer end (the label stays left, the number rides the right edge).
                let (x, w) = if d.tex.is_some() {
                    let sy = if base[3] > 0.0 { o[3] / base[3] } else { 1.0 };
                    let left = d.x + d.w / 2.0 < base[0] + base[2] / 2.0;
                    let x =
                        if left { o[0] + (d.x - base[0]) * sy } else { o[0] + o[2] - (base[0] + base[2] - d.x) * sy };
                    (x, d.w * sy)
                } else {
                    (x, x1 - x)
                };
                (d.x, d.y, d.w, d.h) = (x, y, w, y1 - y);
                if off {
                    d.color[3] *= if self.prefs.arranging() { 0.35 } else { 0.0 };
                }
            }
        }
    }

    /// The editor over the HUD while it is up.
    pub fn draw(&self, q: &mut Quads, font: &dfo_ui::text::Font, view: (f64, f64)) {
        self.editor.draw(q, &self.prefs, &self.layout, &self.seen, font, view);
    }

    /// HUD-PREVIEW's ghosts (hudLayout.js `syncGhosts`): while the editor is up, each dummy piece with nothing of its
    /// own on screen this frame stands as its stand-in at the place its sheet gives the real one, takes the drags under
    /// the same id, and is gone at the lock. Call it after the frame's pieces, before [`HudArrange::draw`].
    // shortcut: the stand-ins are their words on the editor's plate; the boss bar's track, and the revenant, loot,
    // event board, riding and helm previews (built by their own hosts' builders in the JS) are not stood yet.
    pub fn ghosts(&mut self, (w, h): (f64, f64)) {
        self.editor.ghosts.clear();
        if !self.prefs.arranging() {
            return;
        }
        let rows = |id: &str| dfo_ui_hud::layout::ghost_lines(id).len() as f64 * 18.0 + 6.0;
        let track = 92.0 + rows("tracker");
        let places: [(&'static str, [f64; 4]); 6] = [
            // `.qtrack`: 260 px, 8 px off the right, 92 down; `.dfparty` under it (`--dfquest-h`)
            ("tracker", [w - 268.0, 92.0, 260.0, rows("tracker")]),
            ("party", [w - 208.0, track, 200.0, rows("party")]),
            // `.notice-stack`: at the right edge, centred down the window
            ("notices", [w - 260.0, (h - rows("notices")) / 2.0, 260.0, rows("notices")]),
            // `.wb-boss-bar`: BOSS_BAR_WIDTH 460, centred, BOSS_BAR_TOP 58 px
            ("boss", [w / 2.0 - 230.0, 58.0, 460.0, rows("boss")]),
            // `.hudmid`: centred, 73% down; `.hudstatus`: 8 px from the top left
            ("midtext", [w / 2.0 - 130.0, h * 0.73, 260.0, rows("midtext")]),
            ("netstatus", [8.0, 8.0, 220.0, rows("netstatus")]),
        ];
        for (id, r) in places {
            if !self.seen.iter().any(|(s, _)| *s == id) {
                self.seen.push((id, r));
                self.editor.ghosts.push(id);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_layout_keeps_through_the_store() {
        let mut l = HudLayout::default();
        l.save("compass", Some(PieceLayout { x: 12.0, s: 1.5, off: true, ..PieceLayout::default() }));
        let text = layout_json(&l);
        assert_eq!(text, r#"{"compass":{"x":12.0,"s":1.5,"off":true}}"#);
        assert_eq!(layout_of(&text), l);
        assert_eq!(layout_of("not json"), HudLayout::default());
    }

    #[test]
    fn a_moved_piece_carries_its_quads_and_the_bars_ride_the_three() {
        let quad = |x, y| dfo_ui::Quad { tex: None, x, y, w: 10.0, h: 10.0, uv: dfo_ui::FULL_UV, color: [1.0; 4] };
        // items 0 and 1 are two bars, both inside the three (items 0..2)
        let mut q: Quads = vec![quad(0.0, 0.0), quad(20.0, 0.0)];
        let spans = vec![0..1, 1..2];
        let pieces = vec![("health", 0..1), ("magicka", 1..2), ("vitals", 0..2)];
        let mut a = HudArrange::default();
        a.layout.save("vitals", Some(PieceLayout { y: 5.0, ..PieceLayout::default() }));
        a.layout.save("health", Some(PieceLayout { x: 3.0, ..PieceLayout::default() }));
        a.apply(&mut q, &spans, &pieces);
        assert_eq!((q[0].x, q[0].y), (3.0, 5.0));
        assert_eq!((q[1].x, q[1].y), (20.0, 5.0));
        // the editor reads the bar where the three put it, and the three where they stood
        assert!(a.seen.contains(&("health", [0.0, 5.0, 10.0, 10.0])));
        assert!(a.seen.contains(&("vitals", [0.0, 0.0, 30.0, 10.0])));
        // switched off: gone in play
        a.layout.save("magicka", Some(PieceLayout { off: true, ..PieceLayout::default() }));
        let mut q: Quads = vec![quad(0.0, 0.0), quad(20.0, 0.0)];
        a.apply(&mut q, &spans, &pieces);
        assert_eq!(q[1].color[3], 0.0);
    }

    #[test]
    fn a_piece_with_nothing_on_screen_stands_as_its_ghost_while_arranging() {
        let mut a = HudArrange::default();
        a.ghosts((960.0, 600.0));
        assert!(a.editor.ghosts.is_empty() && a.seen.is_empty(), "locked: no ghosts");
        a.prefs = HudPrefs { locked: false, enhanced: true, ..HudPrefs::default() };
        a.seen.push(("tracker", [1.0, 2.0, 3.0, 4.0]));
        a.ghosts((960.0, 600.0));
        assert!(!a.editor.ghosts.contains(&"tracker"), "the real card stands");
        assert!(a.editor.ghosts.contains(&"notices") && a.editor.ghosts.contains(&"boss"));
        assert!(a.seen.contains(&("boss", [250.0, 58.0, 460.0, 24.0])));
    }

    #[test]
    fn a_length_stretches_the_fill_and_keeps_the_words() {
        let fill = dfo_ui::Quad { tex: None, x: 0.0, y: 0.0, w: 100.0, h: 10.0, uv: dfo_ui::FULL_UV, color: [1.0; 4] };
        let glyph = |x| dfo_ui::Quad { tex: Some(dfo_ui::TexId(1)), w: 6.0, x, ..fill };
        let mut q: Quads = vec![fill, glyph(2.0), glyph(92.0)];
        let mut a = HudArrange::default();
        a.prefs.enhanced = true;
        a.layout.save("health", Some(PieceLayout { l: 2.0, ..PieceLayout::default() }));
        a.apply(&mut q, std::slice::from_ref(&(0..3)), &[("health", 0..1)]);
        let right = q[0].x + q[0].w;
        assert!(q[0].w > 150.0, "the fill stretched: {}", q[0].w);
        assert_eq!((q[1].x, q[1].w), (q[0].x + 2.0, 6.0), "the label stays left, its shape kept");
        assert_eq!((q[2].x, q[2].w), (right - 8.0, 6.0), "the number rides the right end");
    }
}
