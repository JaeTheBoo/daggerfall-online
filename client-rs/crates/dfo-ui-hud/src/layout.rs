//! The movable HUD, ported from `src/ui/hud/hudLayout.js`: the pieces, each piece's saved place, size and length, and
//! the editor (Alt+U) that moves them. The app hands in where each visible piece stands on its own (its sheet rect);
//! [`place`] says where it stands with the player's layout on it. Enhanced Plus only: under another skin nothing is
//! placed and the editor never opens.
//!
//! The layout is the player's own interface preference, kept by the app with the other preferences. Nothing here
//! reaches the game.

use std::collections::BTreeMap;

use dfo_ui::text::Font;
use dfo_ui::Quads;

use crate::kit::{border, dashed, fill, in_rect, rgb, text, text_w};

pub const HUD_LOCK_PREF: &str = "hudLocked";
pub const HUD_LAYOUT_PREF: &str = "hudLayout";
pub const HUD_BARS_SPLIT_PREF: &str = "hudBarsSplit";
pub const HUD_SNAP_PREF: &str = "hudSnap";
/// How near (screen px) an edge or centre must come to another's to catch on it.
pub const SNAP_PX: f64 = 8.0;
/// How much of a piece must stay on screen (px).
pub const KEEP_PX: f64 = 32.0;
pub const SCALE_MIN: f64 = 0.5;
pub const SCALE_MAX: f64 = 2.5;
pub const LEN_MIN: f64 = 0.4;
pub const LEN_MAX: f64 = 3.0;
/// Alt+U opens and shuts the editor.
pub const HUD_EDITOR_KEY: &str = "KeyU";

/// Which bar mode a piece takes a drag in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edit {
    Joined,
    Split,
}

/// One movable piece of the HUD.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Piece {
    pub id: &'static str,
    pub name: &'static str,
    /// It has a length handle.
    pub len: bool,
    /// It can be turned over (the compass).
    pub turn: bool,
    /// Shown as a preview while the editor is open, when it has nothing to show.
    pub dummy: bool,
    pub edit: Option<Edit>,
    /// The outer piece it stands inside, whose move and size are undone on it.
    pub inside: Option<&'static str>,
}

const fn piece(id: &'static str, name: &'static str) -> Piece {
    Piece { id, name, len: false, turn: false, dummy: false, edit: None, inside: None }
}
const fn len(p: Piece) -> Piece {
    Piece { len: true, ..p }
}
const fn dummy(p: Piece) -> Piece {
    Piece { dummy: true, ..p }
}

/// `HUD_PIECES`, in the order the banner would name them.
pub const HUD_PIECES: [Piece; 32] = [
    Piece { turn: true, ..len(piece("compass", "Compass")) },
    Piece { inside: Some("quick"), ..piece("temp", "Temperature") },
    dummy(len(piece("foe", "Target bar"))),
    piece("hotbar", "Hotbar"),
    dummy(len(piece("breath", "Breath bar"))),
    Piece { edit: Some(Edit::Joined), ..len(piece("vitals", "Health, magicka and fatigue")) },
    Piece { edit: Some(Edit::Split), ..len(piece("magicka", "Magicka bar")) },
    Piece { edit: Some(Edit::Split), ..len(piece("health", "Health bar")) },
    Piece { edit: Some(Edit::Split), ..len(piece("fatigue", "Fatigue bar")) },
    dummy(len(piece("renown", "Renown bar"))),
    dummy(piece("skillsReady", "Skills ready")),
    dummy(piece("starsUnspent", "Firmament stars")),
    piece("quick", "Quick slots"),
    Piece { inside: Some("quick"), ..dummy(piece("status", "Buffs, debuffs, hunger & thirst")) },
    piece("chat", "Chat"),
    dummy(piece("tracker", "Quest tracker")),
    dummy(piece("party", "Party")),
    dummy(piece("notices", "Notifications")),
    dummy(len(piece("boss", "Boss bar"))),
    dummy(piece("revenant", "Revenant taunts")),
    dummy(piece("loot", "Loot banners")),
    dummy(piece("events", "Event board")),
    dummy(piece("town", "Town panel")),
    piece("saddle", "Riding panel"),
    piece("helm", "Helm panel"),
    piece("fps", "FPS counter"),
    dummy(piece("midtext", "Screen messages")),
    dummy(piece("netstatus", "Online status")),
    piece("overworld", "Overworld panel"),
    piece("overworldFilters", "Overworld filters"),
    piece("travel", "Travel controls"),
    piece("junction", "Junction map"),
];

/// The piece named `id`.
pub fn piece_of(id: &str) -> Option<&'static Piece> {
    HUD_PIECES.iter().find(|p| p.id == id)
}

/// A piece's layout: offset `(x, y)` in local px, scale `s`, length `l` (a multiple of its sheet width), hidden in
/// play (`off`), turned over (`t`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PieceLayout {
    pub x: f64,
    pub y: f64,
    pub s: f64,
    pub l: f64,
    pub off: bool,
    pub t: bool,
}

impl Default for PieceLayout {
    fn default() -> Self {
        PieceLayout { x: 0.0, y: 0.0, s: 1.0, l: 1.0, off: false, t: false }
    }
}

impl PieceLayout {
    /// `saveLayout`'s form: offsets rounded to the pixel, scale and length to hundredths; `None` when nothing differs
    /// from the sheet's own.
    pub fn saved(self) -> Option<PieceLayout> {
        let v = PieceLayout {
            x: self.x.round(),
            y: self.y.round(),
            s: if (self.s - 1.0).abs() > 0.005 { (self.s * 100.0).round() / 100.0 } else { 1.0 },
            l: if (self.l - 1.0).abs() > 0.005 { (self.l * 100.0).round() / 100.0 } else { 1.0 },
            off: self.off,
            t: self.t,
        };
        (v != PieceLayout::default()).then_some(v)
    }
}

/// The editor's preferences (uiPrefs).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HudPrefs {
    /// `hudLocked`, on by default.
    pub locked: bool,
    pub bars_split: bool,
    /// `hudSnap`, on by default.
    pub snap: bool,
    /// The Enhanced Plus skin is chosen: no other skin is customisable.
    pub enhanced: bool,
    /// The Grimoire dress is on: its compass has a top and a bottom, so the turn-over press shows.
    pub grimoire: bool,
}

impl Default for HudPrefs {
    fn default() -> Self {
        HudPrefs { locked: true, bars_split: false, snap: true, enhanced: true, grimoire: false }
    }
}

impl HudPrefs {
    /// `hudArranging`: the editor is up.
    pub fn arranging(&self) -> bool {
        self.enhanced && !self.locked
    }
    /// `editable`: the piece takes a drag in the bars' current mode.
    pub fn editable(&self, p: &Piece) -> bool {
        p.edit.is_none_or(|e| (e == Edit::Split) == self.bars_split)
    }
}

/// `hudLayout`: every piece's saved layout.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HudLayout {
    pub pieces: BTreeMap<String, PieceLayout>,
}

impl HudLayout {
    pub fn layout_of(&self, id: &str) -> PieceLayout {
        self.pieces.get(id).copied().unwrap_or_default()
    }
    /// `saveLayout`.
    pub fn save(&mut self, id: &str, o: Option<PieceLayout>) {
        match o.and_then(PieceLayout::saved) {
            Some(v) => {
                self.pieces.insert(id.to_string(), v);
            }
            None => {
                self.pieces.remove(id);
            }
        }
    }
    /// `resetHudLayout`.
    pub fn reset(&mut self) {
        self.pieces.clear();
    }
}

/// Where a piece whose sheet puts it at `base` stands under layout `o` (window px; the HUD scale is 1 here).
/// shortcut: scale and length grow about the piece's centre and length runs across; the JS measures each piece's own
/// growth from the DOM (a corner piece grows one way, a dress's upright bars grow up). Upgrade when a piece needs it.
pub fn place(base: [f64; 4], o: &PieceLayout) -> [f64; 4] {
    let [x, y, w, h] = base;
    let (cx, cy) = (x + w / 2.0 + o.x, y + h / 2.0 + o.y);
    let (nw, nh) = (w * o.s * o.l, h * o.s);
    [cx - nw / 2.0, cy - nh / 2.0, nw, nh]
}

/// `insideTransform`: the layout a piece standing inside `outer` (laid out by `q`) is drawn with, so that through the
/// outer piece's own move and size it lands at its own place and size. `cs` is the inner piece's centre and `cq` the
/// outer box's, both in the outer box's local px.
pub fn inside_transform(own: PieceLayout, q: PieceLayout, cs: (f64, f64), cq: (f64, f64)) -> PieceLayout {
    let s = if q.s == 0.0 { 1.0 } else { q.s };
    if q.x == 0.0 && q.y == 0.0 && s == 1.0 {
        return own;
    }
    PieceLayout {
        x: (own.x - q.x + (1.0 - s) * (cs.0 - cq.0)) / s,
        y: (own.y - q.y + (1.0 - s) * (cs.1 - cq.1)) / s,
        s: own.s / s,
        ..own
    }
}

/// A handle beside an outlined piece.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Handle {
    Move,
    Scale,
    Len,
    Off,
    Turn,
}

/// `syncHandles`' places for a piece standing at `r`.
pub fn handle_rects(p: &Piece, r: [f64; 4], turn_shown: bool) -> Vec<(Handle, [f64; 4])> {
    // the sheet's sizes with their 1 px borders: X 18, corner 14, edge bar 8 x 22
    let [x, y, w, h] = r;
    let top = (y - 18.0).max(2.0);
    let mut v =
        vec![(Handle::Off, [x + w - 14.0, top, 18.0, 18.0]), (Handle::Scale, [x + w - 2.0, y + h - 2.0, 14.0, 14.0])];
    if p.len {
        v.push((Handle::Len, [x + w + 2.0, y + h / 2.0 - 11.0, 8.0, 22.0]));
    }
    if p.turn && turn_shown {
        v.push((Handle::Turn, [x + w - 34.0, top, 18.0, 18.0]));
    }
    v
}

/// `ghostOf`: the words of a dummy piece's stand-in while the editor shows it with nothing of its own to show.
pub fn ghost_lines(id: &str) -> &'static [&'static str] {
    match id {
        "tracker" => &["Quest tracker (preview)", "Find the lost amulet", "Daggerfall"],
        "notices" => &["Notification (preview)", "Quest updated (preview)"],
        "midtext" => &["Screen message (preview)"],
        "netstatus" => &["Online status (preview)"],
        "party" => &["Party (preview)", "Companion", "Companion"],
        "boss" => &["Boss (preview)"],
        _ => &[],
    }
}

/// The banner's box, its wrapped words and its buttons.
pub type BannerLayout = ([f64; 4], Vec<String>, Vec<(BannerButton, [f64; 4], String)>);

/// A banner button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BannerButton {
    Bars,
    Snap,
    Reset,
    Lock,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Drag {
    id: &'static str,
    mode: Handle,
    free: bool,
    sx: f64,
    sy: f64,
    o0: PieceLayout,
    cur: PieceLayout,
    base: [f64; 4],
    c: (f64, f64),
    d0: f64,
    per: f64,
    in_view: bool,
}

/// A visible piece: its id and where its sheet stands it (window px).
pub type Seen = (&'static str, [f64; 4]);

/// The editor: the drag in hand, the snap guides and the banner's place.
#[derive(Debug, Clone, Default)]
pub struct HudEditor {
    drag: Option<Drag>,
    /// The snap guides: a vertical line at x, a horizontal one at y.
    pub guides: (Option<f64>, Option<f64>),
    /// The banner, moved by its words (for the session).
    pub banner_at: Option<(f64, f64)>,
    banner_grab: Option<(f64, f64)>,
    /// The FreeMouse key's name, for the banner.
    pub free_key: String,
    /// The dummy pieces in `seen` that stand as previews: the editor writes their stand-in words.
    pub ghosts: Vec<&'static str>,
}

/// The banner's words: the sheet sets 13 px sans; the FNT's advance is about 1.4 times wider, so its words take
/// 9 px to keep the sheet's box and its 17 px rows.
const BANNER_SIZE: f64 = 9.0;

impl HudEditor {
    pub fn new() -> HudEditor {
        HudEditor { free_key: "Y".into(), ..HudEditor::default() }
    }

    /// The piece being dragged, if any.
    pub fn dragging(&self) -> Option<&'static str> {
        self.drag.map(|d| d.id)
    }

    /// `onKey`: Alt+U (no Ctrl, Meta or Shift, not while typing) locks or unlocks. Answers whether the key was taken.
    #[allow(clippy::too_many_arguments)]
    pub fn key(
        &mut self,
        prefs: &mut HudPrefs,
        layout: &mut HudLayout,
        code: &str,
        alt: bool,
        other_mods: bool,
        typing: bool,
        repeat: bool,
    ) -> bool {
        if code != HUD_EDITOR_KEY || !alt || other_mods || !prefs.enhanced || typing {
            return false;
        }
        if !repeat {
            self.set_locked(prefs, layout, !prefs.locked);
        }
        true
    }

    /// `setHudLocked`.
    pub fn set_locked(&mut self, prefs: &mut HudPrefs, layout: &mut HudLayout, on: bool) {
        prefs.locked = on;
        if on {
            self.end_drag(layout);
        }
    }

    /// Where the pieces stand now, with the live drag on its piece.
    pub fn placed(&self, layout: &HudLayout, seen: &[Seen]) -> Vec<(&'static str, [f64; 4])> {
        seen.iter().map(|&(id, base)| (id, place(base, &self.live_layout(layout, id)))).collect()
    }

    fn live_layout(&self, layout: &HudLayout, id: &str) -> PieceLayout {
        match self.drag {
            Some(d) if d.id == id => d.cur,
            _ => layout.layout_of(id),
        }
    }

    fn piece_at(
        &self,
        prefs: &HudPrefs,
        layout: &HudLayout,
        seen: &[Seen],
        px: f64,
        py: f64,
    ) -> Option<(&'static str, Handle, [f64; 4])> {
        let placed = self.placed(layout, seen);
        for &(id, r) in placed.iter().rev() {
            let Some(p) = piece_of(id) else { continue };
            if !prefs.editable(p) {
                continue;
            }
            if let Some((h, _)) = handle_rects(p, r, prefs.grimoire).into_iter().find(|(_, hr)| in_rect(*hr, px, py)) {
                return Some((id, h, r));
            }
        }
        placed.iter().rev().find_map(|&(id, r)| {
            let p = piece_of(id)?;
            (prefs.editable(p) && in_rect(r, px, py)).then_some((id, Handle::Move, r))
        })
    }

    /// `onDown` on the banner or a piece. Answers whether the press was the editor's.
    #[allow(clippy::too_many_arguments)]
    pub fn down(
        &mut self,
        prefs: &mut HudPrefs,
        layout: &mut HudLayout,
        seen: &[Seen],
        font: &Font,
        view: (f64, f64),
        px: f64,
        py: f64,
        alt: bool,
    ) -> bool {
        if !prefs.arranging() {
            return false;
        }
        if let Some(b) = self.banner_hit(prefs, font, view, px, py) {
            match b {
                None => {
                    let [bx, by, ..] = self.banner_rect(prefs, font, view);
                    self.banner_grab = Some((px - bx, py - by));
                }
                Some(BannerButton::Bars) => {
                    prefs.bars_split = !prefs.bars_split;
                    self.end_drag(layout);
                }
                Some(BannerButton::Snap) => prefs.snap = !prefs.snap,
                Some(BannerButton::Reset) => layout.reset(),
                Some(BannerButton::Lock) => self.set_locked(prefs, layout, true),
            }
            return true;
        }
        let Some((id, mode, r0)) = self.piece_at(prefs, layout, seen, px, py) else { return false };
        let o = layout.layout_of(id);
        match mode {
            Handle::Off => {
                layout.save(id, Some(PieceLayout { off: !o.off, ..o }));
                return true;
            }
            Handle::Turn => {
                layout.save(id, Some(PieceLayout { t: !o.t, ..o }));
                return true;
            }
            _ => {}
        }
        let base = seen.iter().find(|s| s.0 == id).map_or(r0, |s| s.1);
        let c = (r0[0] + r0[2] / 2.0, r0[1] + r0[3] / 2.0);
        // with growth about the centre, the right edge moves half the base width per unit of length
        let per = (base[2] * o.s / 2.0).max(4.0);
        let in_view = r0[0] >= -1.0 && r0[1] >= -1.0 && r0[0] + r0[2] <= view.0 + 1.0 && r0[1] + r0[3] <= view.1 + 1.0;
        self.drag = Some(Drag {
            id,
            mode,
            free: alt,
            sx: px,
            sy: py,
            o0: o,
            cur: o,
            base,
            c,
            d0: (px - c.0).hypot(py - c.1).max(8.0),
            per,
            in_view,
        });
        true
    }

    /// `onMove`.
    pub fn moved(&mut self, prefs: &HudPrefs, layout: &HudLayout, seen: &[Seen], view: (f64, f64), px: f64, py: f64) {
        if let Some((gx, gy)) = self.banner_grab {
            self.banner_at = Some((px - gx, py - gy));
            return;
        }
        let Some(d) = self.drag else { return };
        let mut want = match d.mode {
            Handle::Scale => {
                let dist = (px - d.c.0).hypot(py - d.c.1);
                PieceLayout { s: (d.o0.s * dist / d.d0).clamp(SCALE_MIN, SCALE_MAX), ..d.o0 }
            }
            Handle::Len => PieceLayout { l: (d.o0.l + (px - d.sx) / d.per).clamp(LEN_MIN, LEN_MAX), ..d.o0 },
            _ => PieceLayout { x: d.o0.x + px - d.sx, y: d.o0.y + py - d.sy, ..d.o0 },
        };
        if d.mode == Handle::Move {
            want = self.snap_move(prefs, layout, seen, view, d, want);
        } else {
            want = keep_on_screen(d, want, view);
        }
        let r = place(d.base, &want);
        let on_screen =
            r[0] + r[2] > KEEP_PX && r[0] < view.0 - KEEP_PX && r[1] + r[3] > KEEP_PX && r[1] < view.1 - KEEP_PX;
        if on_screen {
            if let Some(dm) = self.drag.as_mut() {
                dm.cur = want;
            }
        }
    }

    fn snap_move(
        &mut self,
        prefs: &HudPrefs,
        layout: &HudLayout,
        seen: &[Seen],
        view: (f64, f64),
        d: Drag,
        want: PieceLayout,
    ) -> PieceLayout {
        self.guides = (None, None);
        if !prefs.snap || d.free {
            return want;
        }
        let r = place(d.base, &want);
        let (mut xs, mut ys) = (vec![0.0, view.0 / 2.0, view.0], vec![0.0, view.1 / 2.0, view.1]);
        for &(id, base) in seen {
            if id == d.id {
                continue;
            }
            let o = place(base, &layout.layout_of(id));
            if o[2] < 2.0 || o[3] < 2.0 {
                continue;
            }
            xs.extend([o[0], o[0] + o[2] / 2.0, o[0] + o[2]]);
            ys.extend([o[1], o[1] + o[3] / 2.0, o[1] + o[3]]);
        }
        let (bx, by) =
            (best([r[0], r[0] + r[2] / 2.0, r[0] + r[2]], &xs), best([r[1], r[1] + r[3] / 2.0, r[1] + r[3]], &ys));
        self.guides = (bx.map(|b| b.1), by.map(|b| b.1));
        PieceLayout { x: want.x + bx.map_or(0.0, |b| b.0), y: want.y + by.map_or(0.0, |b| b.0), ..want }
    }

    /// `onUp`: the drag ends and is saved.
    pub fn up(&mut self, layout: &mut HudLayout) {
        self.banner_grab = None;
        self.end_drag(layout);
    }

    fn end_drag(&mut self, layout: &mut HudLayout) {
        self.guides = (None, None);
        if let Some(d) = self.drag.take() {
            layout.save(d.id, Some(d.cur));
        }
    }

    /// `onDouble`: the piece back where its sheet stands it.
    pub fn double(&mut self, prefs: &HudPrefs, layout: &mut HudLayout, seen: &[Seen], px: f64, py: f64) -> bool {
        if !prefs.arranging() {
            return false;
        }
        let Some((id, ..)) = self.piece_at(prefs, layout, seen, px, py) else { return false };
        layout.save(id, None);
        true
    }

    /// The banner's words.
    pub fn banner_text(&self) -> String {
        format!(
            "HUD unlocked. Free the mouse ({}) and drag any outlined piece. Drag this text to move this box. Corner square: size. Edge bar: length. X: hide or show. Double-click: reset. Alt+U: lock.",
            self.free_key
        )
    }

    fn buttons(prefs: &HudPrefs) -> [(BannerButton, &'static str); 4] {
        [
            (BannerButton::Bars, if prefs.bars_split { "Bars: separate" } else { "Bars: together" }),
            (BannerButton::Snap, if prefs.snap { "Snap: on" } else { "Snap: off" }),
            (BannerButton::Reset, "Reset"),
            (BannerButton::Lock, "Lock"),
        ]
    }

    fn banner_layout(&self, prefs: &HudPrefs, font: &Font, view: (f64, f64)) -> BannerLayout {
        // the sheet stands it at left 50%, so it shrinks to fit half the view; a tight banner breaks its buttons'
        // labels at their words, as the flex row does
        let max_w = (view.0 - 24.0).min(view.0 / 2.0).max(200.0).round();
        let labels = Self::buttons(prefs);
        let one_line: f64 = dfo_js::sum(labels.iter().map(|(_, l)| text_w(font, l, BANNER_SIZE) + 30.0));
        let words_full = text_w(font, &self.banner_text(), BANNER_SIZE);
        let tight = 28.0 + one_line + words_full.min(200.0) > max_w;
        let labels: Vec<(BannerButton, String)> =
            labels.iter().map(|&(b, l)| (b, if tight { l.replace(": ", ":\n") } else { l.to_string() })).collect();
        let bw: Vec<f64> = labels
            .iter()
            .map(|(_, l)| (l.lines().map(|x| text_w(font, x, BANNER_SIZE)).fold(0.0, f64::max) + 22.0).round())
            .collect();
        let buttons_w = dfo_js::sum(bw.iter().map(|w| w + 10.0));
        let words_w = (max_w - 28.0 - buttons_w).max(80.0);
        let lines = crate::kit::wrap(font, &self.banner_text(), BANNER_SIZE, words_w.max(80.0));
        let h = (lines.len() as f64 * 17.0).max(24.0) + 17.0;
        let h = h.round();
        let (x, y) = self.banner_at.unwrap_or(((view.0 - max_w) / 2.0, (view.1 * 0.3).round()));
        let mut bx = x + 14.0 + words_w + 10.0;
        let buttons = labels
            .into_iter()
            .zip(&bw)
            .map(|((b, l), &w)| {
                let bh = l.lines().count() as f64 * 17.0 + 10.0;
                let r = [bx, (y + (h - bh) / 2.0).round(), w, bh];
                bx += w + 10.0;
                (b, r, l)
            })
            .collect();
        ([x, y, max_w, h], lines, buttons)
    }

    fn banner_rect(&self, prefs: &HudPrefs, font: &Font, view: (f64, f64)) -> [f64; 4] {
        self.banner_layout(prefs, font, view).0
    }

    /// A press on the banner: `Some(None)` on its words (a grab), `Some(Some(b))` on a button.
    fn banner_hit(
        &self,
        prefs: &HudPrefs,
        font: &Font,
        view: (f64, f64),
        px: f64,
        py: f64,
    ) -> Option<Option<BannerButton>> {
        let (r, _, buttons) = self.banner_layout(prefs, font, view);
        if !in_rect(r, px, py) {
            return None;
        }
        Some(buttons.iter().find(|(_, br, _)| in_rect(*br, px, py)).map(|b| b.0))
    }

    /// Draws the editor over the HUD: each editable piece's outline, name and handles, the snap guides and the banner.
    pub fn draw(
        &self,
        out: &mut Quads,
        prefs: &HudPrefs,
        layout: &HudLayout,
        seen: &[Seen],
        font: &Font,
        view: (f64, f64),
    ) {
        if !prefs.arranging() {
            return;
        }
        for (id, r) in self.placed(layout, seen) {
            if self.ghosts.contains(&id) {
                for (i, l) in ghost_lines(id).iter().enumerate() {
                    text(out, font, l, r[0], r[1] + 3.0 + i as f64 * 18.0, 13.0, rgb(0xd8cfae, 1.0));
                }
            }
        }
        for (id, r) in self.placed(layout, seen) {
            let Some(p) = piece_of(id) else { continue };
            if !prefs.editable(p) || r[2] <= 2.0 || r[3] <= 2.0 {
                continue;
            }
            let o = self.live_layout(layout, id);
            let ink = if o.off { rgb(0x8b8578, 1.0) } else { rgb(0xe0b070, 0.95) };
            if self.dragging() == Some(id) {
                border(out, [r[0] - 5.0, r[1] - 5.0, r[2] + 10.0, r[3] + 10.0], 2.0, ink);
            } else {
                dashed(out, r, 2.0, 3.0, ink);
            }
            // the name over the top-left corner
            let nw = text_w(font, p.name, 11.0) + 15.0;
            let tag = [r[0].max(2.0), (r[1] - 19.0).max(2.0), nw, 19.0];
            fill(out, [tag[0] - 1.0, tag[1] - 1.0, tag[2] + 2.0, tag[3] + 3.0], [0.0, 0.0, 0.0, 0.25]);
            fill(out, tag, rgb(0xe0b070, 1.0));
            border(out, tag, 1.0, rgb(0x3a2a14, 1.0));
            // the sheet sets the name at weight 600: struck twice, a pixel apart
            for dx in [0.0, 1.0] {
                text(out, font, p.name, tag[0] + 7.0 + dx, tag[1] + 5.0, 11.0, rgb(0x0e1013, 1.0));
            }
            for (h, hr) in handle_rects(p, r, prefs.grimoire) {
                let (bg, glyph) = match h {
                    Handle::Off if o.off => (rgb(0x4f7a3a, 1.0), "+"),
                    Handle::Off => (rgb(0xb8402e, 1.0), "x"),
                    _ => (rgb(0xe0b070, 1.0), ""),
                };
                fill(out, hr, bg);
                border(out, hr, 1.0, rgb(0x3a2a14, 1.0));
                if !glyph.is_empty() {
                    let gw = text_w(font, glyph, 10.0);
                    text(out, font, glyph, hr[0] + (hr[2] - gw) / 2.0, hr[1] + 3.0, 10.0, rgb(0xffffff, 1.0));
                }
            }
        }
        let guide = rgb(0x5ec8ff, 1.0);
        if let Some(x) = self.guides.0 {
            fill(out, [x, 0.0, 1.0, view.1], guide);
        }
        if let Some(y) = self.guides.1 {
            fill(out, [0.0, y, view.0, 1.0], guide);
        }
        let (r, lines, buttons) = self.banner_layout(prefs, font, view);
        // box-shadow 0 4px 14px rgba(0,0,0,0.5), as rings that fade outward
        for i in (1..=7).rev() {
            let k = f64::from(i) * 2.0;
            border(out, [r[0] - k, r[1] + 4.0 - k, r[2] + 2.0 * k, r[3] + 2.0 * k], 2.0, [0.0, 0.0, 0.0, 0.035]);
        }
        fill(out, r, rgb(0x0e1013, 0.92));
        border(out, r, 2.0, rgb(0xc08a3e, 1.0));
        let ty = r[1] + (r[3] - lines.len() as f64 * 17.0) / 2.0 + 2.0;
        for (i, l) in lines.iter().enumerate() {
            text(out, font, l, r[0] + 16.0, ty + i as f64 * 17.0, BANNER_SIZE, rgb(0xd8cfae, 1.0));
        }
        for (b, br, l) in buttons {
            if b == BannerButton::Lock {
                fill(out, br, rgb(0xc08a3e, 1.0));
            } else {
                border(out, br, 1.0, rgb(0x8b8578, 1.0));
            }
            let c = if b == BannerButton::Lock { rgb(0x0e1013, 1.0) } else { rgb(0xd8cfae, 1.0) };
            for (i, part) in l.lines().enumerate() {
                let pw = text_w(font, part, BANNER_SIZE);
                text(out, font, part, br[0] + (br[2] - pw) / 2.0, br[1] + 8.0 + i as f64 * 17.0, BANNER_SIZE, c);
            }
        }
    }
}

/// `keepOnScreen`: a size or a length taken from a piece that stood wholly on the screen keeps it there.
fn keep_on_screen(d: Drag, want: PieceLayout, view: (f64, f64)) -> PieceLayout {
    if !d.in_view {
        return want;
    }
    let r = place(d.base, &want);
    let (mut dx, mut dy) = (0.0, 0.0);
    if r[2] <= view.0 {
        if r[0] < 0.0 {
            dx = -r[0];
        } else if r[0] + r[2] > view.0 {
            dx = view.0 - r[0] - r[2];
        }
    }
    if r[3] <= view.1 {
        if r[1] < 0.0 {
            dy = -r[1];
        } else if r[1] + r[3] > view.1 {
            dy = view.1 - r[1] - r[3];
        }
    }
    PieceLayout { x: want.x + dx, y: want.y + dy, ..want }
}

/// `snapMove`'s nearest catch: the shift and the line it caught on, within [`SNAP_PX`].
fn best(mine: [f64; 3], targets: &[f64]) -> Option<(f64, f64)> {
    let mut out: Option<(f64, f64)> = None;
    for m in mine {
        for &t in targets {
            let v = t - m;
            if v.abs() <= SNAP_PX && out.is_none_or(|(d, _)| v.abs() < d.abs()) {
                out = Some((v, t));
            }
        }
    }
    out
}

/// Whether a piece is hidden in play (its X turned it off) - drawn greyed while the editor is open.
pub fn hidden(prefs: &HudPrefs, layout: &HudLayout, id: &str) -> bool {
    prefs.enhanced && layout.layout_of(id).off
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_rounds_and_drops_the_plain() {
        let o = PieceLayout { x: 10.4, y: -3.6, s: 1.234, l: 1.004, ..PieceLayout::default() };
        assert_eq!(o.saved(), Some(PieceLayout { x: 10.0, y: -4.0, s: 1.23, l: 1.0, ..PieceLayout::default() }));
        assert_eq!(PieceLayout { x: 0.3, s: 1.003, ..PieceLayout::default() }.saved(), None);
    }

    #[test]
    fn bars_take_a_drag_in_their_mode() {
        let mut p = HudPrefs::default();
        assert!(p.editable(piece_of("vitals").unwrap()) && !p.editable(piece_of("health").unwrap()));
        p.bars_split = true;
        assert!(!p.editable(piece_of("vitals").unwrap()) && p.editable(piece_of("health").unwrap()));
        assert!(p.editable(piece_of("chat").unwrap()));
    }

    #[test]
    fn snap_catches_within_eight_px() {
        assert_eq!(best([100.0, 150.0, 200.0], &[0.0, 480.0, 960.0, 206.0]), Some((6.0, 206.0)));
        assert_eq!(best([100.0, 150.0, 200.0], &[0.0, 480.0, 960.0, 209.0]), None);
    }

    #[test]
    fn alt_u_toggles_and_a_drag_saves() {
        let (mut prefs, mut layout, mut ed) = (HudPrefs::default(), HudLayout::default(), HudEditor::new());
        assert!(ed.key(&mut prefs, &mut layout, "KeyU", true, false, false, false));
        assert!(prefs.arranging());
        assert!(!ed.key(&mut prefs, &mut layout, "KeyU", true, false, true, false), "typing passes the key on");
        let seen: [Seen; 2] = [("chat", [20.0, 400.0, 300.0, 150.0]), ("fps", [900.0, 10.0, 50.0, 20.0])];
        ed.drag = Some(Drag {
            id: "chat",
            mode: Handle::Move,
            free: false,
            sx: 100.0,
            sy: 450.0,
            o0: PieceLayout::default(),
            cur: PieceLayout::default(),
            base: seen[0].1,
            c: (170.0, 475.0),
            d0: 70.0,
            per: 150.0,
            in_view: true,
        });
        ed.moved(&prefs, &layout, &seen, (960.0, 600.0), 141.3, 400.0);
        ed.up(&mut layout);
        assert_eq!(layout.layout_of("chat"), PieceLayout { x: 41.0, y: -50.0, ..PieceLayout::default() });
    }

    #[test]
    fn place_grows_about_the_centre() {
        let o = PieceLayout { x: 5.0, s: 2.0, l: 1.5, ..PieceLayout::default() };
        assert_eq!(place([0.0, 0.0, 10.0, 10.0], &o), [-5.0, -5.0, 30.0, 20.0]);
    }
}
