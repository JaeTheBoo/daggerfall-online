//! The Screenshots pane (src/ui/shotsPane.js): the gallery the PrintScreen key keeps, newest first, each tile its
//! picture, where and when, its loading-screen switch, Save and Delete (asked once). A picture opens large with Newer
//! and Older. Above them, Add pictures and the key's own switch.
//!
//! The menu's boot shell and pause System page both draw this pane into their body (`area`). The gallery itself (the
//! store, the pictures, the cap) is the host's: it hands the list in [`ShotsData`] and the thumbnails as textures, and
//! every change goes out as a [`ShotsRequest`].

use dfo_intent::UiAsk;
use dfo_ui::TexId;
use dfo_ui_enhanced::kit::{Ink, Rect};
use dfo_ui_enhanced::sheet::{Align, Face, Sheet, View};
use dfo_ui_enhanced::tones::c;

/// One kept shot (`listShots`' record, without its pictures).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Shot {
    pub id: u64,
    pub place: String,
    /// When it was taken: the day, month (1-12) and year, local (`shotCaption`'s date).
    pub day: (u32, u32, i32),
    pub w: u32,
    pub h: u32,
    /// On the loading screens' turn.
    pub loading: bool,
}

/// `shotCaption`: where and the day, " · " between, either left out when none.
pub fn shot_caption(s: &Shot) -> String {
    const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let (d, m, y) = s.day;
    let day = MONTHS.get(m.wrapping_sub(1) as usize).map(|mo| format!("{d} {mo} {y}")).unwrap_or_default();
    [s.place.as_str(), day.as_str()].iter().filter(|x| !x.is_empty()).copied().collect::<Vec<_>>().join(" · ")
}

/// Which loading-screen line stands (`loadingWordsKey`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LoadingWords {
    #[default]
    Shots,
    Art,
    Off,
    Classic,
}

/// What the pane shows: the gallery as the host read it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ShotsData {
    pub shots: Vec<Shot>,
    /// `GALLERY_MAX`.
    pub max: usize,
    /// The PrintScreen key as the Controls page names it, none when nothing a keyboard has is bound.
    pub key: Option<String>,
    pub loading: LoadingWords,
    /// Where the loading screen's row is (`optionPath('feat:loading-screen')`).
    pub loading_path: String,
    /// `SHOT_DOWNLOAD_PREF`: also save each shot as a file.
    pub download: bool,
    /// The host's word after Add pictures (what could not be kept).
    pub said: Option<String>,
}

impl ShotsData {
    fn loading_line(&self) -> String {
        let p = &self.loading_path;
        match self.loading {
            LoadingWords::Shots => "Loading screens show the screenshots marked for them below.".into(),
            LoadingWords::Art => format!(
                "Loading screens show the night sky. Choose Your screenshots under Loading screens ({p}) to show these."
            ),
            LoadingWords::Off => format!("Loading screens are off. Turn them on in {p}."),
            LoadingWords::Classic => {
                "Loading screens only appear with the enhanced UI. The classic UI keeps the original loading screens."
                    .into()
            }
        }
    }
}

/// What the pane asks of the host.
#[derive(Debug, Clone, PartialEq)]
pub enum ShotsRequest {
    /// Add pictures: the host opens the player's file picker.
    Add,
    /// The key's switch: also save each shot as a file.
    Download(bool),
    /// A shot on (or off) the loading screens' turn.
    Loading(u64, bool),
    /// Save the kept picture to the player's files.
    Save(u64),
    /// Delete, pressed twice.
    Delete(u64),
}

impl ShotsRequest {
    pub fn ask(&self) -> UiAsk {
        let (verb, args) = match self {
            ShotsRequest::Add => ("add", vec![]),
            ShotsRequest::Download(on) => ("download", vec![on.to_string()]),
            ShotsRequest::Loading(id, on) => ("loading", vec![id.to_string(), on.to_string()]),
            ShotsRequest::Save(id) => ("save", vec![id.to_string()]),
            ShotsRequest::Delete(id) => ("delete", vec![id.to_string()]),
        };
        UiAsk { screen: "shots".into(), verb: verb.into(), args }
    }
}

/// A press in the pane.
#[derive(Debug, Clone, PartialEq)]
pub enum ShotsHit {
    Ask(ShotsRequest),
    Open(u64),
    Grid,
    /// Delete pressed once: armed.
    Arm(u64),
}

/// The pane's own state: the shot opened large, the Delete armed, the scroll.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ShotsPane {
    pub viewing: Option<u64>,
    pub armed: Option<u64>,
    pub scroll: f64,
}

/// A picture: its texture and its size in pixels.
pub type Picture = (TexId, f64, f64);

const IRON: &str = "#2b323b";
const DIM: &str = "#9a9486";
const BRASS: &str = "#c08a3e";
const CARD: &str = "#12161b";

fn ink(css: &str) -> Ink {
    Ink { color: c(css), shadow: None, outline: false }
}

fn border<R: Clone>(s: &mut Sheet<R>, r: Rect, col: &str) {
    let k = c(col);
    s.fill(Rect::new(r.x, r.y, r.w, 1.0), k);
    s.fill(Rect::new(r.x, r.bottom() - 1.0, r.w, 1.0), k);
    s.fill(Rect::new(r.x, r.y + 1.0, 1.0, r.h - 2.0), k);
    s.fill(Rect::new(r.right() - 1.0, r.y + 1.0, 1.0, r.h - 2.0), k);
}

/// A `.act`: a 1px iron box, its words dim (brass when on or primary), `pad` across and `min_h` tall; the words wrap.
struct Act<'a> {
    label: &'a str,
    lit: bool,
    disabled: bool,
    hit: ShotsHit,
}

impl ShotsPane {
    /// A press: the pane's own (open, back, arm) kept here, the gallery's handed back.
    pub fn press(&mut self, h: &ShotsHit) -> Option<ShotsRequest> {
        match h {
            ShotsHit::Open(id) => {
                self.viewing = Some(*id);
                self.armed = None;
            }
            ShotsHit::Grid => {
                self.viewing = None;
                self.armed = None;
            }
            ShotsHit::Arm(id) => self.armed = Some(*id),
            ShotsHit::Ask(r) => {
                if let ShotsRequest::Delete(id) = r {
                    self.armed = None;
                    if self.viewing == Some(*id) {
                        self.viewing = None;
                    }
                } else if matches!(r, ShotsRequest::Loading(..)) {
                    self.armed = None;
                }
                return Some(r.clone());
            }
        }
        None
    }

    /// The pane in `area` (the menu's body column). `thumb` gives a shot's thumbnail, `full` its kept picture.
    pub fn sheet(
        &mut self,
        v: &View,
        area: Rect,
        d: &ShotsData,
        thumb: &dyn Fn(u64) -> Option<Picture>,
        full: &dyn Fn(u64) -> Option<Picture>,
    ) -> Sheet<ShotsHit> {
        if self.viewing.is_some_and(|id| !d.shots.iter().any(|s| s.id == id)) {
            self.viewing = None; // deleted from under the view
        }
        let mut s = Sheet::new();
        let mut y = area.y;
        y = top_card(&mut s, v, area.x, area.w, y, d) + 16.0;
        let open = self.viewing.and_then(|id| d.shots.iter().position(|s| s.id == id));
        if let Some(at) = open {
            y = self.view_card(&mut s, v, area, y, d, at, full);
        } else if d.shots.is_empty() {
            y = empty_card(&mut s, v, area.x, area.w, y, d);
        } else {
            y = self.grid(&mut s, v, area.x, area.w, y, d, thumb);
        }
        let most = (y - area.bottom()).max(0.0);
        self.scroll = self.scroll.clamp(0.0, most);
        let mut out = Sheet::new();
        out.clip(area);
        out.extend(crate::flow::shift(s, 0.0, -self.scroll));
        out.unclip();
        out
    }

    #[allow(clippy::too_many_arguments)]
    fn grid(
        &self,
        s: &mut Sheet<ShotsHit>,
        v: &View,
        x: f64,
        w: f64,
        y: f64,
        d: &ShotsData,
        thumb: &dyn Fn(u64) -> Option<Picture>,
    ) -> f64 {
        // repeat(auto-fill, minmax(220px, 1fr)), 12px gaps; a row as tall as its tallest tile
        let cols = ((w + 12.0) / 232.0).floor().max(1.0) as usize;
        let tw = (w - 12.0 * (cols - 1) as f64) / cols as f64;
        let mut top = y;
        for row in d.shots.chunks(cols) {
            let mut bottom = top;
            let mut tiles = Vec::new();
            for (i, shot) in row.iter().enumerate() {
                let at = s.items.len();
                let tx = x + i as f64 * (tw + 12.0);
                let b = self.tile(s, v, tx, tw, top, shot, thumb);
                bottom = bottom.max(b);
                tiles.push((at, tx));
            }
            for (at, tx) in tiles.into_iter().rev() {
                let r = Rect::new(tx, top, tw, bottom - top);
                s.items.insert(at, dfo_ui_enhanced::sheet::Item::Fill { r, color: c(CARD) });
                let mut edge = Sheet::new();
                border(&mut edge, r, IRON);
                for (k, item) in edge.items.into_iter().enumerate() {
                    s.items.insert(at + 1 + k, item);
                }
            }
            top = bottom + 12.0;
        }
        top - 12.0 + 16.0
    }

    #[allow(clippy::too_many_arguments)]
    fn tile(
        &self,
        s: &mut Sheet<ShotsHit>,
        v: &View,
        x: f64,
        w: f64,
        y: f64,
        shot: &Shot,
        thumb: &dyn Fn(u64) -> Option<Picture>,
    ) -> f64 {
        let inner = Rect::new(x + 1.0, y + 1.0, w - 2.0, ((w - 2.0) * 9.0 / 16.0).round());
        s.fill(inner, c("#000"));
        if let Some(p) = thumb(shot.id) {
            cover(s, inner, p, if shot.loading { 1.0 } else { 0.45 });
        }
        s.hit(inner, ShotsHit::Open(shot.id));
        let mut y = inner.bottom() + 8.0;
        let cap = {
            let c0 = shot_caption(shot);
            if c0.is_empty() {
                "A picture".to_string()
            } else {
                c0
            }
        };
        let lh = v.measure.line_h(Face::Small).max(19.5);
        for line in v.measure.wrap(Face::Small, &cap, w - 2.0 - 20.0) {
            s.text(x + 11.0, y, line, Face::Small, ink(DIM), Align::Left);
            y += lh;
        }
        y += 8.0;
        y = self.tile_acts(s, v, x + 11.0, w - 2.0 - 20.0, y, shot);
        y + 10.0 + 1.0
    }

    /// The tile's switch (a row of its own), Save and Delete.
    fn tile_acts(&self, s: &mut Sheet<ShotsHit>, v: &View, x: f64, w: f64, y: f64, shot: &Shot) -> f64 {
        let on = shot.loading;
        let armed = self.armed == Some(shot.id);
        let turn = Act {
            label: if on { "On loading screens" } else { "Not on loading screens" },
            lit: on,
            disabled: false,
            hit: ShotsHit::Ask(ShotsRequest::Loading(shot.id, !on)),
        };
        let y = act_row(s, v, x, w, y, &[turn], 12.0, 44.0, true) + 6.0;
        let del = Act {
            label: if armed { "Delete it?" } else { "Delete" },
            lit: armed,
            disabled: false,
            hit: if armed { ShotsHit::Ask(ShotsRequest::Delete(shot.id)) } else { ShotsHit::Arm(shot.id) },
        };
        let save = Act { label: "Save", lit: false, disabled: false, hit: ShotsHit::Ask(ShotsRequest::Save(shot.id)) };
        act_row(s, v, x, w, y, &[save, del], 12.0, 44.0, false)
    }

    #[allow(clippy::too_many_arguments)]
    fn view_card(
        &self,
        s: &mut Sheet<ShotsHit>,
        v: &View,
        area: Rect,
        y: f64,
        d: &ShotsData,
        at: usize,
        full: &dyn Fn(u64) -> Option<Picture>,
    ) -> f64 {
        let shot = &d.shots[at];
        let (x, w) = (area.x + 21.0, area.w - 42.0);
        let top = y;
        let mut y = y + 21.0;
        // max-width 100%, max-height 62vh, centred
        if let Some(p) = full(shot.id) {
            let k = (w / p.1).min(v.h * 0.62 / p.2).min(1.0);
            let (iw, ih) = (p.1 * k, p.2 * k);
            let r = Rect::new(x + (w - iw) / 2.0, y, iw, ih);
            s.fill(r, c("#000"));
            s.image(r, p.0);
            y += ih + 10.0;
        }
        let cap = shot_caption(shot);
        for line in v.measure.wrap(Face::Small, if cap.is_empty() { "A picture" } else { &cap }, w) {
            s.text(x, y, line, Face::Small, ink(DIM), Align::Left);
            y += v.measure.line_h(Face::Small);
        }
        y += 16.0;
        let id_at = |i: Option<usize>| i.and_then(|i| d.shots.get(i)).map(|s| s.id);
        let newer = id_at(at.checked_sub(1));
        let older = id_at(Some(at + 1));
        let nav = [
            Act { label: "All screenshots", lit: true, disabled: false, hit: ShotsHit::Grid },
            Act { label: "Newer", lit: false, disabled: newer.is_none(), hit: ShotsHit::Open(newer.unwrap_or(0)) },
            Act { label: "Older", lit: false, disabled: older.is_none(), hit: ShotsHit::Open(older.unwrap_or(0)) },
        ];
        y = act_row(s, v, x, w, y, &nav, 12.0, 44.0, false) + 8.0;
        y = self.tile_acts(s, v, x, w, y, shot) + 21.0;
        let r = Rect::new(area.x, top, area.w, y - top);
        s.items.insert(0, dfo_ui_enhanced::sheet::Item::Fill { r, color: c(CARD) });
        let mut edge = Sheet::new();
        border(&mut edge, r, IRON);
        for (k, item) in edge.items.into_iter().enumerate() {
            s.items.insert(1 + k, item);
        }
        y + 16.0
    }
}

/// A picture laid over `r` cut to its shape (`object-fit: cover`), dimmed to `alpha` over the thumb's black.
fn cover<R: Clone>(s: &mut Sheet<R>, r: Rect, p: Picture, alpha: f64) {
    let (_, pw, ph) = p;
    let (ra, pa) = (r.w / r.h, pw / ph);
    let uv = if pa > ra {
        let u = ra / pa;
        [(1.0 - u) / 2.0, 0.0, (1.0 + u) / 2.0, 1.0]
    } else {
        let t = pa / ra;
        [0.0, (1.0 - t) / 2.0, 1.0, (1.0 + t) / 2.0]
    };
    s.items.push(dfo_ui_enhanced::sheet::Item::Image { r, tex: p.0, uv, tint: [alpha, alpha, alpha, 1.0] });
}

/// A wrapping row of `.act`s, `gap` 6 (8 for the card's own row); `full` stretches a lone one across. Returns its
/// bottom.
#[allow(clippy::too_many_arguments)]
fn act_row(
    s: &mut Sheet<ShotsHit>,
    v: &View,
    x: f64,
    w: f64,
    y: f64,
    acts: &[Act],
    pad: f64,
    min_h: f64,
    full: bool,
) -> f64 {
    let face = Face::Small;
    let lh = v.measure.line_h(face);
    let gap = if pad > 12.0 { 8.0 } else { 6.0 };
    let (mut cx, mut cy, mut row_h) = (x, y, 0f64);
    for a in acts {
        let tw = v.measure.width(face, a.label) + 2.0 * pad + 2.0;
        let bw = if full { w } else { tw.min(w) };
        if cx > x && cx + bw > x + w {
            cx = x;
            cy += row_h + gap;
            row_h = 0.0;
        }
        let lines = v.measure.wrap(face, a.label, bw - 2.0 * pad - 2.0);
        let bh = (lines.len() as f64 * lh + 16.0).max(min_h);
        let r = Rect::new(cx, cy, bw, bh);
        let col = if a.disabled {
            "rgba(154,148,134,0.4)"
        } else if a.lit {
            BRASS
        } else {
            DIM
        };
        border(s, r, if a.lit && !a.disabled { BRASS } else { IRON });
        let mut ty = r.y + (bh - lines.len() as f64 * lh) / 2.0;
        for line in lines {
            s.text(r.x + pad + 1.0, ty, line, face, ink(col), Align::Left);
            ty += lh;
        }
        if !a.disabled {
            s.hit(r, a.hit.clone());
        }
        cx += bw + gap;
        row_h = row_h.max(bh);
    }
    cy + row_h
}

/// The top card: the count and the key, the loading screens' line, Add pictures and the file switch.
fn top_card(s: &mut Sheet<ShotsHit>, v: &View, x: f64, w: f64, y: f64, d: &ShotsData) -> f64 {
    let at = s.items.len();
    let (ix, iw) = (x + 21.0, w - 42.0);
    let mut cy = y + 21.0;
    let key = match &d.key {
        Some(k) => format!("Press {k} in the world to take one."),
        None => "The Screenshot action has no key. Bind one under Settings, Controls.".into(),
    };
    let mut lines =
        vec![format!("{} of {} saved in this browser, never uploaded. {key}", d.shots.len(), d.max), d.loading_line()];
    let lh = v.measure.line_h(Face::Small);
    for line in lines.drain(..) {
        for l in v.measure.wrap(Face::Small, &line, iw) {
            s.text(ix, cy, l, Face::Small, ink(DIM), Align::Left);
            cy += lh;
        }
        cy += 16.0;
    }
    let sw = format!("Also save each shot as a file: {}", if d.download { "On" } else { "Off" });
    let acts = [
        Act { label: "Add pictures\u{2026}", lit: false, disabled: false, hit: ShotsHit::Ask(ShotsRequest::Add) },
        Act { label: &sw, lit: d.download, disabled: false, hit: ShotsHit::Ask(ShotsRequest::Download(!d.download)) },
    ];
    cy = act_row(s, v, ix, iw, cy, &acts, 20.0, 46.0, false);
    if let Some(said) = &d.said {
        cy += 16.0;
        for l in v.measure.wrap(Face::Small, said, iw) {
            s.text(ix, cy, l, Face::Small, ink(DIM), Align::Left);
            cy += lh;
        }
    }
    let bottom = cy + 21.0;
    let r = Rect::new(x, y, w, bottom - y);
    s.items.insert(at, dfo_ui_enhanced::sheet::Item::Fill { r, color: c(CARD) });
    let mut edge = Sheet::new();
    border(&mut edge, r, IRON);
    for (k, item) in edge.items.into_iter().enumerate() {
        s.items.insert(at + 1 + k, item);
    }
    bottom
}

/// `.empty`: none kept yet.
fn empty_card(s: &mut Sheet<ShotsHit>, v: &View, x: f64, w: f64, y: f64, d: &ShotsData) -> f64 {
    let (ix, iw) = (x + 23.0, w - 46.0);
    let mut cy = y + 27.0;
    s.text(ix, cy, "No screenshots yet", Face::Title, ink(DIM), Align::Left);
    cy += v.measure.line_h(Face::Title) + 8.0;
    let p = match &d.key {
        Some(k) => format!(
            "Press {k} anywhere in the world. Up to {} shots are kept here and can be shown on loading screens.",
            d.max
        ),
        None => "Bind the Screenshot action under Settings, Controls, then take one anywhere in the world.".into(),
    };
    for l in v.measure.wrap(Face::Body, &p, iw) {
        s.text(ix, cy, l, Face::Body, ink("#d8d2c4"), Align::Left);
        cy += v.measure.line_h(Face::Body);
    }
    let r = Rect::new(x, y, w, cy + 27.0 - y);
    // dashed in the JS; a solid iron edge here
    border(s, r, IRON);
    r.bottom() + 16.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_ui_enhanced::sheet::MonoMeasure;
    use dfo_ui_enhanced::skin::{Dress, Skin};

    fn data() -> ShotsData {
        let shot =
            |id, place: &str, loading| Shot { id, place: place.into(), day: (14, 10, 2026), w: 320, h: 180, loading };
        ShotsData {
            shots: vec![shot(3, "Daggerfall", true), shot(2, "", false)],
            max: 120,
            key: Some("F8".into()),
            loading_path: "Settings".into(),
            download: true,
            ..ShotsData::default()
        }
    }

    #[test]
    fn caption_and_delete_asked_once() {
        assert_eq!(shot_caption(&data().shots[0]), "Daggerfall · 14 Oct 2026");
        assert_eq!(shot_caption(&data().shots[1]), "14 Oct 2026");
        let mm = MonoMeasure { glyph: 7.0 };
        let v = View::new(960.0, 600.0, Dress::new(Skin::EnhancedPlus, None), &mm);
        let d = data();
        let mut p = ShotsPane::default();
        let area = Rect::new(30.0, 24.0, 720.0, 560.0);
        let s = p.sheet(&v, area, &d, &|_| None, &|_| None);
        assert!(s.hits().iter().any(|(_, h)| *h == ShotsHit::Arm(2)));
        assert_eq!(p.press(&ShotsHit::Arm(2)), None);
        let s = p.sheet(&v, area, &d, &|_| None, &|_| None);
        assert!(s.words().contains(&"Delete it?"));
        assert_eq!(p.press(&ShotsHit::Ask(ShotsRequest::Delete(2))), Some(ShotsRequest::Delete(2)));
        assert_eq!(p.armed, None);
        p.press(&ShotsHit::Open(3));
        let s = p.sheet(&v, area, &d, &|_| None, &|_| None);
        assert!(s.hits().iter().any(|(_, h)| *h == ShotsHit::Open(2)), "Older opens the next");
        assert!(!s.hits().iter().any(|(_, h)| *h == ShotsHit::Open(0)), "no Newer past the newest");
        assert_eq!(ShotsRequest::Loading(2, true).ask().args, vec!["2".to_string(), "true".into()]);
    }
}
