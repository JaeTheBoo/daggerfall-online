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
    pub fn open(&mut self, part: &Value, material: usize, bytes: Option<&[u8]>) -> bool {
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
                    lit: sel.contains(&f),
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
    // shortcut: the pack's margin, its island turn and the texel density are poiUvPanel.js's own fields, shown at
    // their defaults; upgrade with the pack and density acts.
    fn margin(&self) -> f64 {
        0.01
    }
    fn turn_islands(&self) -> bool {
        true
    }
    fn density(&self) -> Option<f64> {
        None
    }
    fn density_goal(&self) -> u32 {
        512
    }
    fn said(&self) -> &str {
        &self.said
    }
    fn faces(&self) -> &[UvFace] {
        &self.faces
    }
    fn lit_corners(&self) -> &[Pt] {
        &[]
    }
}
