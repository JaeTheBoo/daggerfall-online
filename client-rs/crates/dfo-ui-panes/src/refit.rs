//! Two panels under a ship's Fleet card (dfo-ui-world's fleet page, the page kit):
//!
//! - The figurehead panel (src/ui/figureheadPanel.js): a button a carving and None, then Carve, Remove or Close, and
//!   the carving drawn as it will stand in her trim paint ([`carving_picture`], the JS's `carvingSvg` painted on the
//!   CPU canvas).
//! - The sailcloth's rows in the paint panel (src/ui/sailClothPanel.js): a button a pattern, the second paint's
//!   stepper, and the guild's arms on the sails; shut with the ware's name until the Guild Sailcloth is held. The
//!   cloth's cells over the panel's sail are [`cloth_cells`].
//!
//! Every choice goes out as a request; the carving's and the cloth's laws are the host's.

use dfo_intent::UiAsk;
use dfo_scene::naval::sail_cloth::{sail_second, SailCloth, SAIL_PATTERNS};
use dfo_scene::ships::figurehead::{painted_carving, CARVING_IDS};
use dfo_scene::ships::figurehead_art::record_rgb;
use dfo_ui::page::{Cell, Row, Tone};
use dfo_ui_world::canvas::{Canvas, Pt};

/// A carving's name (0: None).
pub fn carving_name(n: usize) -> &'static str {
    match n.checked_sub(1).and_then(|i| CARVING_IDS.get(i)) {
        Some(&"dragon") => "Dragon",
        Some(&"serpent") => "Sea serpent",
        Some(&"lion") => "Lion",
        Some(&"eagle") => "Eagle",
        Some(&"wolf") => "Wolf",
        Some(&"maiden") => "Crowned maiden",
        Some(&"horse") => "Horse",
        Some(&"dreugh") => "Dreugh",
        _ => "None",
    }
}

/// A face of the picture: its corners, its depth toward the eye, its colour.
type Tri = ([(f64, f64); 3], f64, [f64; 3]);

/// The light the picture is shaded by, from her starboard bow and above.
fn light() -> [f64; 3] {
    let l: [f64; 3] = [0.55, 0.62, 0.56];
    let n = (l[0] * l[0] + l[1] * l[1] + l[2] * l[2]).sqrt();
    l.map(|v| v / n)
}

/// `carvingSvg`: carving `n`'s mesh seen from her starboard bow, each face its record's colour (`paints`, the
/// livery's, for a painted one) shaded by the light, far to near, `width` pixels wide. None for no carving.
pub fn carving_picture(n: usize, paint: i64, paints: &[[f64; 3]], width: u32) -> Option<Canvas> {
    let id = CARVING_IDS.get(n.checked_sub(1)?)?;
    let (m, _) = painted_carving(id, paint, paints.len() as u32)?;
    let mesh = &m.mesh;
    let (cy, sy) = ((-0.6f64).cos(), (-0.6f64).sin());
    let view = |x: f64, z: f64| (x * cy - z * sy, x * sy + z * cy);
    let lt = light();
    let mut tris: Vec<Tri> = Vec::new();
    for d in &mesh.draws {
        let rgb = record_rgb(d.record, paints);
        for i in (d.start_index..d.start_index + d.index_count).step_by(3) {
            let at = |k: u32| {
                let v = mesh.indices[(i + k) as usize] as usize * 3;
                [mesh.positions[v] as f64, mesh.positions[v + 1] as f64, mesh.positions[v + 2] as f64]
            };
            let nv = mesh.indices[i as usize] as usize * 3;
            let (nx, ny, nz) = (mesh.normals[nv] as f64, mesh.normals[nv + 1] as f64, mesh.normals[nv + 2] as f64);
            if view(nx, nz).0 <= 0.0 {
                continue; // facing away
            }
            let lit = 0.4 + 0.6 * (nx * lt[0] + ny * lt[1] + nz * lt[2]).max(0.0);
            let mut depth = 0.0;
            let pts = [0, 1, 2].map(|k| {
                let p = at(k);
                let (d, a) = view(p[0], p[2]);
                depth += d / 3.0;
                (a, -p[1])
            });
            let fill = rgb.map(|c| ((c * lit).round().clamp(0.0, 255.0)) / 255.0);
            tris.push((pts, depth, fill));
        }
    }
    dfo_js::sort_by(&mut tris, |a, b| a.1 - b.1);
    let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for (pts, _, _) in &tris {
        for (x, y) in pts {
            x0 = x0.min(*x);
            y0 = y0.min(*y);
            x1 = x1.max(*x);
            y1 = y1.max(*y);
        }
    }
    let (x0, y0) = (x0 - 0.04, y0 - 0.04);
    let (w, h) = (x1 + 0.04 - x0, y1 + 0.04 - y0);
    let k = width as f64 / w;
    let height = (width as f64 * h / w).round().max(1.0) as u32;
    let mut cv = Canvas::new(width, height);
    for (pts, _, fill) in &tris {
        let ring: Vec<Pt> = pts.iter().map(|(x, y)| ((x - x0) * k, (y - y0) * k)).collect();
        let c = [fill[0], fill[1], fill[2], 1.0];
        cv.fill_poly(&ring, c);
        cv.stroke_ring(&ring, 0.004 * k, c);
    }
    Some(cv)
}

/// What the panels ask of the host.
#[derive(Debug, Clone, PartialEq)]
pub enum RefitRequest {
    /// Carve carving `n` on ship `uid` (0 takes it down).
    Figurehead { uid: String, n: usize },
    /// The cloth chosen in the paint panel (its Apply is the paint panel's).
    Cloth(SailCloth),
}

impl RefitRequest {
    pub fn ask(&self) -> UiAsk {
        let (verb, args) = match self {
            RefitRequest::Figurehead { uid, n } => ("figurehead", vec![uid.clone(), n.to_string()]),
            RefitRequest::Cloth(c) => ("cloth", vec![c.pattern.into(), c.second.to_string(), c.arms.to_string()]),
        };
        UiAsk { screen: "fleet".into(), verb: verb.into(), args }
    }
}

/// A press on a panel's rows: the row and the cell.
#[derive(Debug, Clone, PartialEq)]
enum Press {
    Pick(usize),
    Carve,
    Remove,
    Close,
    Pattern(&'static str),
    Second(i32),
    Arms,
}

/// Rows and the press each cell answers.
pub struct Rows {
    pub rows: Vec<Row>,
    acts: Vec<Vec<Option<Press>>>,
}

impl Rows {
    fn new() -> Self {
        Rows { rows: Vec::new(), acts: Vec::new() }
    }
    fn note(&mut self, text: &str) {
        self.rows.push(Row::note(text));
        self.acts.push(vec![]);
    }
    fn buttons(&mut self, label: &str, list: Vec<(String, bool, Option<Press>)>) {
        let cells =
            list.iter().map(|(l, on, p)| Cell::Button { label: on_word(l, *on), enabled: p.is_some() }).collect();
        self.rows.push(Row::plain(label, cells));
        self.acts.push(list.into_iter().map(|(_, _, p)| p).collect());
    }
    fn press(&self, row: usize, cell: usize) -> Option<&Press> {
        self.acts.get(row)?.get(cell)?.as_ref()
    }
}

/// The page kit has no lit button: a chosen one is marked.
fn on_word(label: &str, on: bool) -> String {
    if on {
        format!("[{label}]")
    } else {
        label.to_string()
    }
}

/// The figurehead panel's own state: the ship whose panel is open and the carving chosen while it is.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FigureheadPanel {
    pub open: Option<String>,
    pub pick: Option<usize>,
}

impl FigureheadPanel {
    pub fn is_open(&self, uid: &str) -> bool {
        self.open.as_deref() == Some(uid)
    }
    /// Opened (shut if it was open), its choice as she wears it.
    pub fn toggle(&mut self, uid: &str) {
        self.open = if self.is_open(uid) { None } else { Some(uid.to_string()) };
        self.pick = None;
    }
    /// Shut: another panel opened, or the page mounted again.
    pub fn shut(&mut self) {
        self.open = None;
        self.pick = None;
    }
    pub fn chosen(&self, worn: usize) -> usize {
        self.pick.unwrap_or(worn)
    }

    /// The panel's rows for a ship wearing carving `worn`: the carvings three a row, the note, the acts.
    pub fn rows(&self, worn: usize) -> Rows {
        let chosen = self.chosen(worn);
        let mut r = Rows::new();
        let all: Vec<usize> = (0..=CARVING_IDS.len()).collect();
        for (i, three) in all.chunks(3).enumerate() {
            let label = if i == 0 { "Figurehead" } else { "" };
            r.buttons(
                label,
                three.iter().map(|&n| (carving_name(n).to_string(), n == chosen, Some(Press::Pick(n)))).collect(),
            );
        }
        r.note("Free. It takes the ship's trim paint, or gilt. Other players see it.");
        let mut acts = vec![("Carve figurehead".to_string(), true, Some(Press::Carve))];
        if worn > 0 {
            acts.push(("Remove figurehead".into(), false, Some(Press::Remove)));
        }
        acts.push(("Close".into(), false, Some(Press::Close)));
        r.buttons("", acts);
        r
    }

    /// A press on cell `cell` of row `row` of [`rows`](Self::rows).
    pub fn press(&mut self, uid: &str, worn: usize, row: usize, cell: usize) -> Option<RefitRequest> {
        let r = self.rows(worn);
        match r.press(row, cell)? {
            Press::Pick(n) => {
                self.pick = Some(*n);
                None
            }
            Press::Carve => {
                let n = self.chosen(worn);
                self.shut();
                Some(RefitRequest::Figurehead { uid: uid.into(), n })
            }
            Press::Remove => {
                self.shut();
                Some(RefitRequest::Figurehead { uid: uid.into(), n: 0 })
            }
            _ => {
                self.shut();
                None
            }
        }
    }
}

/// `SAILCLOTH_SHUT`.
pub const SAILCLOTH_SHUT: &str =
    "Buy the Guild Sailcloth on your guild's Shop page to use sail patterns and your guild's arms.";

/// A pattern's name.
pub fn sail_pattern_name(p: &str) -> &'static str {
    match p {
        "plain" => "Plain",
        "stripes" => "Stripes",
        "bands" => "Bands",
        "quartered" => "Quartered",
        "chevron" => "Chevron",
        "cross" => "Cross",
        "border" => "Border",
        "saltire" => "Saltire",
        _ => "",
    }
}

/// `sailClothRows`: `held` (None while the wares are read), the cloth chosen, the guild has `armed` arms; the second
/// paint as its stepper (`paint_name` the paint's word).
pub fn cloth_rows(
    held: Option<bool>,
    cloth: Option<&SailCloth>,
    armed: bool,
    paint_name: &dyn Fn(i64) -> String,
) -> Rows {
    let mut r = Rows::new();
    r.rows.push(Row { label: "Guild Sailcloth".into(), tone: Tone::Title, ..Row::default() });
    r.acts.push(vec![]);
    if held != Some(true) {
        r.note(if held.is_none() { "Reading your guild wares." } else { SAILCLOTH_SHUT });
        return r;
    }
    let c = cloth.cloned().unwrap_or(SailCloth { pattern: "plain", second: 0, arms: false });
    for (i, four) in SAIL_PATTERNS.chunks(4).enumerate() {
        let label = if i == 0 { "Pattern" } else { "" };
        r.buttons(
            label,
            four.iter().map(|&p| (sail_pattern_name(p).to_string(), p == c.pattern, Some(Press::Pattern(p)))).collect(),
        );
    }
    if c.pattern != "plain" {
        r.rows.push(Row::plain("Second color", vec![Cell::Step(paint_name(c.second))]));
        r.acts.push(vec![Some(Press::Second(0))]);
    }
    let arms_ok = armed || c.arms;
    let label = if c.arms { "Your guild's arms on the sails" } else { "Put my guild's arms on the sails" };
    r.buttons("", vec![(label.into(), c.arms, arms_ok.then_some(Press::Arms))]);
    if !arms_ok {
        r.note("Your guild has no arms, or you're not in a guild.");
    }
    r
}

/// A press on the cloth's rows: the cloth chosen next, or none. `dir` is a stepper's half (-1 or 1).
pub fn cloth_press(rows: &Rows, cloth: Option<&SailCloth>, row: usize, cell: usize, dir: i32) -> Option<RefitRequest> {
    let c = cloth.cloned().unwrap_or(SailCloth { pattern: "plain", second: 0, arms: false });
    let next = match rows.press(row, cell)? {
        Press::Pattern(p) => SailCloth { pattern: p, ..c },
        Press::Second(_) => SailCloth { second: (c.second + dir as i64).rem_euclid(15), ..c },
        Press::Arms => SailCloth { arms: !c.arms, ..c },
        _ => return None,
    };
    Some(RefitRequest::Cloth(next))
}

/// The panel's sail (`M78 14 L118 20 L114 62 L78 64 Z`).
const SAIL: (f64, f64, f64, f64) = (78.0, 14.0, 40.0, 50.0);

fn on_sail(x: f64, y: f64) -> bool {
    x >= 78.0
        && y >= 14.0 + ((x - 78.0) * 6.0) / 40.0
        && y <= 64.0 - ((x - 78.0) * 2.0) / 36.0
        && x <= 118.0 - ((y - 20.0) * 4.0) / 42.0
}

/// `clothSvg`'s cells: the second paint's rectangles (x, y, w, h) over the panel's sail, in its 0..136 frame. The arms'
/// shield is the heraldry's, not drawn here.
pub fn cloth_cells(c: &SailCloth) -> Vec<(f64, f64, f64, f64)> {
    let (cols, rows) = (10, 12);
    let (cw, ch) = (SAIL.2 / cols as f64, SAIL.3 / rows as f64);
    let mut out = Vec::new();
    for j in 0..rows {
        for i in 0..cols {
            let (x, y) = (SAIL.0 + i as f64 * cw, SAIL.1 + j as f64 * ch);
            let (u, v) = ((i as f64 + 0.5) / cols as f64, (j as f64 + 0.5) / rows as f64);
            if sail_second(c.pattern, u, v) && on_sail(x + cw / 2.0, y + ch / 2.0) {
                out.push((x, y, cw + 0.2, ch + 0.2));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn figurehead_panel() {
        let mut p = FigureheadPanel::default();
        p.toggle("s1");
        assert!(p.is_open("s1"));
        let r = p.rows(0);
        assert_eq!(r.rows[0].cells[0], Cell::Button { label: "[None]".into(), enabled: true });
        assert!(!r
            .rows
            .iter()
            .any(|x| x.cells.iter().any(|c| matches!(c, Cell::Button { label, .. } if label == "Remove figurehead"))));
        assert_eq!(p.press("s1", 0, 0, 2), None); // Serpent
        assert_eq!(p.chosen(0), 2);
        let acts = p.rows(0).rows.len() - 1;
        assert_eq!(p.press("s1", 0, acts, 0), Some(RefitRequest::Figurehead { uid: "s1".into(), n: 2 }));
        assert!(!p.is_open("s1"));
        assert_eq!(carving_name(6), "Crowned maiden");
        let pic = carving_picture(1, 0, &[], 120).expect("a dragon");
        assert_eq!(pic.width, 120);
        assert!(carving_picture(0, 0, &[], 120).is_none());
    }

    #[test]
    fn cloth_rows_shut_and_open() {
        let name = |n: i64| format!("Paint {n}");
        assert_eq!(cloth_rows(Some(false), None, true, &name).rows[1].label, SAILCLOTH_SHUT);
        let c = SailCloth { pattern: "stripes", second: 3, arms: false };
        let r = cloth_rows(Some(true), Some(&c), false, &name);
        assert!(r.rows.iter().any(|x| x.label == "Second color"));
        let second = r.rows.iter().position(|x| x.label == "Second color").unwrap();
        assert_eq!(
            cloth_press(&r, Some(&c), second, 0, -1),
            Some(RefitRequest::Cloth(SailCloth { second: 2, ..c.clone() }))
        );
        assert!(!cloth_cells(&c).is_empty());
        assert!(cloth_cells(&SailCloth { pattern: "plain", second: 0, arms: true }).is_empty());
    }
}
