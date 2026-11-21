//! The POI editor's UV dialog (ui/poi/poiUvPanel.js over dfo-scene `poi::uv_edit`): opened on a part's material from
//! the editor's inspector (`EditUvs`), its mesh read from the held assets, its state the panel's feed.

use dfo_scene::poi::uv_edit::{UvEdit, UvMode as SceneMode};
use dfo_ui_world::canvas::Pt;
use dfo_ui_world::poi::uv::{UvFace, UvMode, UvState, UvTool};
use serde_json::Value;

/// The undo's byte budget (poiUvPanel.js UNDO_BYTES).
const UV_UNDO_BYTES: usize = 8 * 1024 * 1024;

#[derive(Default)]
pub struct PoiUvHost {
    pub edit: Option<UvEdit>,
    title: String,
    materials: usize,
    tool: Option<UvTool>,
    said: String,
    /// poiUvPanel.js's own fields: the pack's margin and island turn, the density's goal.
    margin: f64,
    turn_islands: bool,
    density_goal: u32,
    /// Each material's picture size (px), None without one.
    pictures: Vec<Option<(f64, f64)>>,
    /// The dialog was asked for and waits for its window.
    pub open_asked: bool,
}

fn scene_mode(m: UvMode) -> SceneMode {
    match m {
        UvMode::Vertex => SceneMode::Vertex,
        UvMode::Edge => SceneMode::Edge,
        UvMode::Face => SceneMode::Face,
        UvMode::Island => SceneMode::Island,
    }
}

impl PoiUvHost {
    /// `EditUvs(material)` on the selected part: its mesh decoded from the held bytes (`part.mesh`'s sha).
    pub fn open(
        &mut self,
        part: &Value,
        material: usize,
        bytes: Option<&[u8]>,
        picture: &dyn Fn(&str) -> Option<(f64, f64)>,
    ) -> bool {
        let Some(m) = bytes.and_then(|b| dfo_scene::poi_mesh::decode_poi_mesh(b).ok()) else {
            self.said = "The model is not loaded yet.".into();
            return false;
        };
        let mesh = dfo_scene::poi::PoiMesh {
            positions: m.positions,
            normals: m.normals,
            uvs: m.uvs,
            indices: m.indices,
            submeshes: m
                .submeshes
                .iter()
                .map(|&(s, c)| dfo_scene::poi::Submesh { start: s as usize, count: c as usize })
                .collect(),
        };
        self.materials = mesh.submeshes.len().max(1);
        self.edit = Some(UvEdit::new(&mesh, material.min(self.materials - 1), UV_UNDO_BYTES));
        self.title = format!("UVs: {}", part["name"].as_str().unwrap_or(""));
        self.tool = Some(UvTool::Move);
        self.said.clear();
        (self.margin, self.turn_islands, self.density_goal) = (0.01, true, 256);
        let mats = part["materials"].as_array().map_or(&[][..], Vec::as_slice);
        self.pictures =
            (0..self.materials).map(|i| mats.get(i).and_then(|m| m["texture"].as_str()).and_then(picture)).collect();
        self.open_asked = true;
        true
    }

    /// A `poiuv` word from the dialog; true when it was the host's.
    pub fn word(&mut self, verb: &str, arg: Option<&str>) -> bool {
        let Some(e) = self.edit.as_mut() else { return false };
        match (verb, arg) {
            ("Mode", Some(m)) => e.set_mode(scene_mode(match m {
                "Vertex" => UvMode::Vertex,
                "Edge" => UvMode::Edge,
                "Island" => UvMode::Island,
                _ => UvMode::Face,
            })),
            ("Tool", Some(t)) => {
                self.tool = Some(match t {
                    "Turn" => UvTool::Turn,
                    "Size" => UvTool::Size,
                    _ => UvTool::Move,
                })
            }
            ("Material", Some(n)) => {
                let n: usize = n.parse().unwrap_or(0);
                e.set_submesh(n % self.materials.max(1));
            }
            ("FlipU", _) => drop(e.flip(true)),
            ("FlipV", _) => drop(e.flip(false)),
            ("MarkSeam", _) => drop(e.seams(true)),
            ("ClearSeam", _) => drop(e.seams(false)),
            ("Unwrap", _) => drop(e.unwrap()),
            ("Fit", _) => drop(e.fit()),
            // poiUvPanel.js pack: refused, nothing moved, when the islands do not fit at that margin
            ("Pack", _) => {
                if e.pack(self.margin, self.turn_islands) == 0.0 {
                    self.said =
                        "The islands do not fit in the square at that margin. Nothing was moved. Try a smaller margin."
                            .into();
                }
            }
            // CLIENT-DECIDES: the JS's typed fields (margin 0..0.2, density >= 1) are steps here, as the page kit has
            // no number field
            ("EditMargin", _) => {
                const STEPS: [f64; 5] = [0.0, 0.005, 0.01, 0.02, 0.05];
                let i = STEPS.iter().position(|m| *m >= self.margin).map_or(0, |i| (i + 1) % STEPS.len());
                self.margin = STEPS[i];
            }
            ("ToggleTurnIslands", _) => self.turn_islands = !self.turn_islands,
            ("EditDensity", _) => {
                self.density_goal = if self.density_goal >= 2048 { 64 } else { self.density_goal * 2 };
            }
            ("SetDensity", _) => match self.pictures.get(e.submesh()).copied().flatten() {
                Some((w, h)) => drop(e.set_density(f64::from(self.density_goal), w, h)),
                None => self.said = "This material has no picture, so there are no pixels to set a density by.".into(),
            },
            ("Undo", _) => drop(e.undo()),
            ("Redo", _) => drop(e.redo()),
            // shortcut: Apply writes the UVs back as a new mesh asset in the JS (poiUvPanel.js apply: an upload);
            // upgrade with the editor's asset upload. Until then the dialog closes and keeps nothing.
            ("Apply" | "Cancel", _) => self.edit = None,
            _ => return false,
        }
        true
    }

    /// The dialog's feed, None with no dialog open.
    pub fn feed(&self) -> Option<UvFeed> {
        let e = self.edit.as_ref()?;
        let s = &e.session;
        let sel = e.selection();
        let vertex = e.mode() == SceneMode::Vertex;
        let uv = |c: usize| (s.corner_uv[c * 2], s.corner_uv[c * 2 + 1]);
        let faces = e
            .faces()
            .into_iter()
            .map(|f| {
                let edge = |k: usize| {
                    let (a, b) = (s.tris[f * 3 + k], s.tris[f * 3 + (k + 1) % 3]);
                    let (a, b) = (s.weld[a as usize], s.weld[b as usize]);
                    s.seams.contains(&dfo_scene::poi::uv_mesh::edge_key(a, b))
                };
                UvFace {
                    uv: [uv(f * 3), uv(f * 3 + 1), uv(f * 3 + 2)],
                    seam: [edge(0), edge(1), edge(2)],
                    lit_edge: [false; 3],
                    lit: !vertex && sel.contains(&f),
                }
            })
            .collect();
        Some(UvFeed {
            title: self.title.clone(),
            mode: match e.mode() {
                SceneMode::Vertex => UvMode::Vertex,
                SceneMode::Edge => UvMode::Edge,
                SceneMode::Face => UvMode::Face,
                SceneMode::Island => UvMode::Island,
            },
            tool: self.tool.unwrap_or(UvTool::Move),
            materials: self.materials,
            material: e.submesh(),
            undo: e.can_undo(),
            redo: e.can_redo(),
            busy: e.busy(),
            said: self.said.clone(),
            margin: self.margin,
            turn_islands: self.turn_islands,
            density: self.pictures.get(e.submesh()).copied().flatten().map(|(w, h)| e.density(w, h)),
            density_goal: self.density_goal,
            // in vertex mode the selection is its corners, lit where they stand
            lit: if vertex { sel.iter().map(|&c| uv(c)).collect() } else { Vec::new() },
            faces,
        })
    }
}

pub struct UvFeed {
    title: String,
    mode: UvMode,
    tool: UvTool,
    materials: usize,
    material: usize,
    undo: bool,
    redo: bool,
    busy: bool,
    said: String,
    margin: f64,
    turn_islands: bool,
    density: Option<f64>,
    density_goal: u32,
    lit: Vec<Pt>,
    faces: Vec<UvFace>,
}

impl UvState for UvFeed {
    fn title(&self) -> &str {
        &self.title
    }
    fn mode(&self) -> UvMode {
        self.mode
    }
    fn tool(&self) -> UvTool {
        self.tool
    }
    fn materials(&self) -> usize {
        self.materials
    }
    fn material(&self) -> usize {
        self.material
    }
    fn can_undo(&self) -> bool {
        self.undo
    }
    fn can_redo(&self) -> bool {
        self.redo
    }
    fn busy(&self) -> bool {
        self.busy
    }
    fn margin(&self) -> f64 {
        self.margin
    }
    fn turn_islands(&self) -> bool {
        self.turn_islands
    }
    fn density(&self) -> Option<f64> {
        self.density
    }
    fn density_goal(&self) -> u32 {
        self.density_goal
    }
    fn said(&self) -> &str {
        &self.said
    }
    fn faces(&self) -> &[UvFace] {
        &self.faces
    }
    fn lit_corners(&self) -> &[Pt] {
        &self.lit
    }
}

// shortcut: a PNG's header alone; a JPEG or WebP picture reads as none (no density) until poiImage.js decode is ported.
/// A held picture's size from its PNG header (poiImage.js decode's width and height), None when it is not a PNG.
pub fn png_size(b: &[u8]) -> Option<(f64, f64)> {
    if b.len() < 24 || &b[..8] != b"\x89PNG\r\n\x1a\n" {
        return None;
    }
    let be = |i: usize| u32::from_be_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
    Some((f64::from(be(16)), f64::from(be(20))))
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_png_header_gives_its_size() {
        let mut b = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
        b.extend_from_slice(&256u32.to_be_bytes());
        b.extend_from_slice(&128u32.to_be_bytes());
        assert_eq!(super::png_size(&b), Some((256.0, 128.0)));
        assert_eq!(super::png_size(b"nope"), None);
    }
}
