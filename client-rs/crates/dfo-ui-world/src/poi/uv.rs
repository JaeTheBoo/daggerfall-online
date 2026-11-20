//! The UV editor (`src/ui/poi/poiUvPanel.js`): its tool bars as a page and its square as a canvas.
//!
//! The mesh, the selection and the unwrap are the caller's (`poi/uv`); this module draws what [`UvState`] holds and
//! answers with a [`UvRequest`]. [`UvView`] is `uvView` ported: the square's zoom and pan.

use super::{fill, Built};
use crate::canvas::{hex, Canvas, Pt};
use dfo_ui::page::{Cell, Row};

/// UV (0..1) to canvas pixels and back, zoomed about a point and panned (`uvView`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UvView {
    pub zoom: f64,
    pub cu: f64,
    pub cv: f64,
    pub w: f64,
    pub h: f64,
}

impl UvView {
    pub fn new(w: f64, h: f64) -> UvView {
        UvView { zoom: 0.8, cu: 0.5, cv: 0.5, w, h }
    }

    fn k(&self) -> f64 {
        self.w.min(self.h) * self.zoom
    }

    pub fn to_px(&self, u: f64, v: f64) -> Pt {
        (self.w / 2.0 + (u - self.cu) * self.k(), self.h / 2.0 + (v - self.cv) * self.k())
    }

    pub fn to_uv(&self, x: f64, y: f64) -> Pt {
        (self.cu + (x - self.w / 2.0) / self.k(), self.cv + (y - self.h / 2.0) / self.k())
    }

    /// Zoom by `f` keeping the UV point under (x, y) where it is.
    pub fn zoom_at(&mut self, x: f64, y: f64, f: f64) {
        let before = self.to_uv(x, y);
        self.zoom = (self.zoom * f).clamp(0.05, 64.0);
        self.cu = before.0 - (x - self.w / 2.0) / self.k();
        self.cv = before.1 - (y - self.h / 2.0) / self.k();
    }

    pub fn pan_px(&mut self, dx: f64, dy: f64) {
        self.cu -= dx / self.k();
        self.cv -= dy / self.k();
    }

    /// A length of `px` canvas pixels in UV.
    pub fn uv_of_px(&self, px: f64) -> f64 {
        px / self.k()
    }
}

/// The square's size in the JS (`canvas.width`).
pub const UV_CANVAS: u32 = 640;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UvMode {
    Vertex,
    Edge,
    Face,
    Island,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UvTool {
    Move,
    Turn,
    Size,
}

pub const MODES: [(UvMode, &str, &str); 4] = [
    (UvMode::Vertex, "1", "Vertex"),
    (UvMode::Edge, "2", "Edge"),
    (UvMode::Face, "3", "Face"),
    (UvMode::Island, "4", "Island"),
];
pub const UV_TOOLS: [(UvTool, &str, &str); 3] =
    [(UvTool::Move, "M", "Move"), (UvTool::Turn, "T", "Turn"), (UvTool::Size, "S", "Size")];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Projection {
    X,
    Y,
    Z,
    Box,
    /// About Y, as the JS asks.
    Cylinder,
    Sphere,
}

pub const PROJECTIONS: [(Projection, &str); 6] = [
    (Projection::X, "along X"),
    (Projection::Y, "along Y"),
    (Projection::Z, "along Z"),
    (Projection::Box, "Box"),
    (Projection::Cylinder, "Cylinder"),
    (Projection::Sphere, "Sphere"),
];

/// A triangle in the square: its three corners' UVs and which of its edges are seams or lit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UvFace {
    pub uv: [Pt; 3],
    pub seam: [bool; 3],
    pub lit_edge: [bool; 3],
    pub lit: bool,
}

pub trait UvState {
    fn title(&self) -> &str;
    fn mode(&self) -> UvMode;
    fn tool(&self) -> UvTool;
    fn materials(&self) -> usize;
    fn material(&self) -> usize;
    fn can_undo(&self) -> bool;
    fn can_redo(&self) -> bool;
    /// The unwrap or an apply is out.
    fn busy(&self) -> bool;
    fn margin(&self) -> f64;
    fn turn_islands(&self) -> bool;
    /// `Some(px per m)` when the material has a picture.
    fn density(&self) -> Option<f64>;
    fn density_goal(&self) -> u32;
    fn said(&self) -> &str;
    fn faces(&self) -> &[UvFace];
    /// The lit corners in vertex mode.
    fn lit_corners(&self) -> &[Pt];
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum UvRequest {
    Mode(UvMode),
    Tool(UvTool),
    /// Step the material picker.
    Material(usize),
    /// Degrees; left is +90.
    Turn(f64),
    FlipU,
    FlipV,
    Fit,
    MarkSeam,
    ClearSeam,
    Unwrap,
    Undo,
    Redo,
    Project(Projection),
    Pack,
    EditMargin,
    ToggleTurnIslands,
    EditDensity,
    SetDensity,
    Apply,
    Cancel,
}

/// The tool bars' page.
pub fn uv_page(s: &dyn UvState) -> Built<UvRequest> {
    type B = Built<UvRequest>;
    let mut b = B::new(s.title(), vec![], 0);
    for (m, key, word) in MODES {
        b.row(
            Row { label: format!("{word} ({key})"), selected: s.mode() == m, ..Row::default() },
            Some(UvRequest::Mode(m)),
            vec![],
        );
    }
    let tools = UV_TOOLS.iter().map(|&(t, key, word)| {
        let label = format!("{word} ({key})");
        if s.tool() == t {
            (Cell::Text(format!("[{label}]")), None)
        } else {
            B::button(label, UvRequest::Tool(t))
        }
    });
    b.row(Row::plain("", vec![]), None, tools.collect());
    let n = s.materials().max(1);
    let mat = fill("material {n}", &[("n", &(s.material() + 1).to_string())]);
    b.row(
        Row::plain("", vec![]),
        Some(UvRequest::Material((s.material() + 1) % n)),
        vec![(Cell::Step(mat), Some(UvRequest::Material((s.material() + 1) % n)))],
    );
    b.row(
        Row::plain("", vec![]),
        None,
        vec![B::button("Turn left 90", UvRequest::Turn(90.0)), B::button("Turn right 90", UvRequest::Turn(-90.0))],
    );
    b.row(
        Row::plain("", vec![]),
        None,
        vec![B::button("Flip across", UvRequest::FlipU), B::button("Flip up and down", UvRequest::FlipV)],
    );
    b.row(
        Row::plain("", vec![]),
        None,
        vec![
            B::button("Fit to the square", UvRequest::Fit),
            B::button("Mark seam", UvRequest::MarkSeam),
            B::button("Clear seam", UvRequest::ClearSeam),
        ],
    );
    let unwrap = if s.busy() { B::off("Unwrap") } else { B::button("Unwrap", UvRequest::Unwrap) };
    let undo = if s.can_undo() { B::button("Undo", UvRequest::Undo) } else { B::off("Undo") };
    let redo = if s.can_redo() { B::button("Redo", UvRequest::Redo) } else { B::off("Redo") };
    b.row(Row::plain("", vec![]), None, vec![unwrap, undo, redo]);
    b.note("Lays the selection flat, keeping its angles. Marked seams are cut open.");
    b.row(
        Row::plain("Project:", vec![]),
        None,
        PROJECTIONS[..3].iter().map(|&(p, w)| B::button(w, UvRequest::Project(p))).collect(),
    );
    b.row(
        Row::plain("", vec![]),
        None,
        PROJECTIONS[3..].iter().map(|&(p, w)| B::button(w, UvRequest::Project(p))).collect(),
    );
    b.row(
        Row::plain("", vec![]),
        None,
        vec![
            B::button("Pack", UvRequest::Pack),
            B::text(s.margin().to_string()),
            B::button("Edit", UvRequest::EditMargin),
        ],
    );
    b.row(
        Row::plain("turn islands", vec![]),
        Some(UvRequest::ToggleTurnIslands),
        vec![(Cell::Toggle(s.turn_islands()), Some(UvRequest::ToggleTurnIslands))],
    );
    let density = s.density().map(|px| format!("{} px/m", px.round())).unwrap_or_default();
    b.row(
        Row::plain(density, vec![]),
        None,
        vec![
            B::text(s.density_goal().to_string()),
            B::button("Edit", UvRequest::EditDensity),
            B::button("Set density", UvRequest::SetDensity),
        ],
    );
    let apply = if s.busy() { B::off("Apply to the part") } else { B::button("Apply to the part", UvRequest::Apply) };
    b.row(Row::plain("", vec![]), None, vec![apply, B::button("Cancel", UvRequest::Cancel)]);
    b.view.foot = s.said().to_string();
    b
}

/// The keys the JS takes in the square: 1-4 the modes, M/T/S the tools, Ctrl+Z/Y the steps.
pub fn uv_key(code: &str, ctrl: bool) -> Option<UvRequest> {
    Some(match (code, ctrl) {
        ("KeyZ", true) => UvRequest::Undo,
        ("KeyY", true) => UvRequest::Redo,
        ("Digit1", false) => UvRequest::Mode(UvMode::Vertex),
        ("Digit2", false) => UvRequest::Mode(UvMode::Edge),
        ("Digit3", false) => UvRequest::Mode(UvMode::Face),
        ("Digit4", false) => UvRequest::Mode(UvMode::Island),
        ("KeyM", false) => UvRequest::Tool(UvTool::Move),
        ("KeyT", false) => UvRequest::Tool(UvTool::Turn),
        ("KeyS", false) => UvRequest::Tool(UvTool::Size),
        _ => return None,
    })
}

/// Paint the square (`draw`): the dark ground, the 0..1 square (or its picture, laid by the caller after), the
/// eighths, the faces and their edges, the lit corners.
pub fn paint_uv(c: &mut Canvas, view: &UvView, s: &dyn UvState, has_picture: bool) {
    c.clear(hex(0x121212, 1.0));
    let (x0, y0) = view.to_px(0.0, 0.0);
    let (x1, y1) = view.to_px(1.0, 1.0);
    if !has_picture {
        c.fill_rect(x0, y0, x1 - x0, y1 - y0, hex(0x2a2620, 1.0));
    }
    let grid = [216.0 / 255.0, 183.0 / 255.0, 122.0 / 255.0, 0.35];
    for i in 0..=8 {
        let f = i as f64 / 8.0;
        c.stroke(&[view.to_px(f, 0.0), view.to_px(f, 1.0)], 1.0, grid);
        c.stroke(&[view.to_px(0.0, f), view.to_px(1.0, f)], 1.0, grid);
    }
    let lit_faces = matches!(s.mode(), UvMode::Face | UvMode::Island);
    for f in s.faces() {
        let p = f.uv.map(|(u, v)| view.to_px(u, v));
        if lit_faces && f.lit {
            c.fill_poly(&p, [1.0, 170.0 / 255.0, 60.0 / 255.0, 0.35]);
        }
        for i in 0..3 {
            let lit = s.mode() == UvMode::Edge && f.lit_edge[i];
            let (pen, col) = if lit {
                (2.0, hex(0xffb43c, 1.0))
            } else if f.seam[i] {
                (2.0, hex(0xe0483c, 1.0))
            } else {
                (1.0, [240.0 / 255.0, 240.0 / 255.0, 240.0 / 255.0, 0.8])
            };
            c.stroke(&[p[i], p[(i + 1) % 3]], pen, col);
        }
    }
    if s.mode() == UvMode::Vertex {
        for &(u, v) in s.lit_corners() {
            let (x, y) = view.to_px(u, v);
            c.fill_rect(x - 2.5, y - 2.5, 5.0, 5.0, hex(0xffb43c, 1.0));
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub struct Uv {
        pub faces: Vec<UvFace>,
    }

    impl UvState for Uv {
        fn title(&self) -> &str {
            "UVs: the well's roof"
        }
        fn mode(&self) -> UvMode {
            UvMode::Face
        }
        fn tool(&self) -> UvTool {
            UvTool::Move
        }
        fn materials(&self) -> usize {
            2
        }
        fn material(&self) -> usize {
            0
        }
        fn can_undo(&self) -> bool {
            true
        }
        fn can_redo(&self) -> bool {
            false
        }
        fn busy(&self) -> bool {
            false
        }
        fn margin(&self) -> f64 {
            0.01
        }
        fn turn_islands(&self) -> bool {
            true
        }
        fn density(&self) -> Option<f64> {
            Some(255.6)
        }
        fn density_goal(&self) -> u32 {
            256
        }
        fn said(&self) -> &str {
            "Unwrapped 2 islands."
        }
        fn faces(&self) -> &[UvFace] {
            &self.faces
        }
        fn lit_corners(&self) -> &[Pt] {
            &[]
        }
    }

    pub fn uv() -> Uv {
        let f = |uv: [Pt; 3], lit: bool| UvFace { uv, seam: [false, true, false], lit_edge: [false; 3], lit };
        Uv {
            faces: vec![
                f([(0.1, 0.1), (0.45, 0.1), (0.1, 0.45)], true),
                f([(0.45, 0.1), (0.45, 0.45), (0.1, 0.45)], false),
                f([(0.55, 0.55), (0.9, 0.6), (0.6, 0.9)], false),
            ],
        }
    }

    #[test]
    fn view_round_trip_and_zoom_holds_point() {
        let mut v = UvView::new(640.0, 640.0);
        assert_eq!(v.to_px(0.5, 0.5), (320.0, 320.0));
        let (x, y) = (100.0, 200.0);
        let before = v.to_uv(x, y);
        v.zoom_at(x, y, 3.0);
        let after = v.to_uv(x, y);
        assert!((before.0 - after.0).abs() < 1e-12 && (before.1 - after.1).abs() < 1e-12);
        v.zoom_at(0.0, 0.0, 1e9);
        assert_eq!(v.zoom, 64.0);
        let b = uv_page(&uv());
        assert!(b.view.rows.iter().any(|r| r.label == "256 px/m"));
        assert_eq!(uv_key("Digit3", false), Some(UvRequest::Mode(UvMode::Face)));
        let mut c = Canvas::new(64, 64);
        paint_uv(&mut c, &UvView::new(64.0, 64.0), &uv(), false);
        assert_eq!(c.get(0, 0)[3], 1.0);
    }
}
