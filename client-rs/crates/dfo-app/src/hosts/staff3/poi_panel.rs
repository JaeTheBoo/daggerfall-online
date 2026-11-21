//! The POI editor panel's feed (poiEditorMount.js mountPoiEditor `panel.setOn` and the panel's reads): a snapshot of
//! the editor host's bar, its open documents and its selection, made each frame while the editor is open.

use dfo_ui_world::poi::editor::{
    Bar, LightFields, OpenPoi, PartFields, PoiEditorState, PoiFields, PoiStatus, Selection, StorePoi, Tool,
};
use serde_json::Value;

use super::poi_editor::{Mode, PoiEditorHost};

pub struct PoiPanelFeed {
    bar: Bar,
    open: Vec<OpenPoi>,
    sel: Selection,
    docs: Vec<(String, Value)>,
}

fn status(s: &str) -> PoiStatus {
    match s {
        "new" => PoiStatus::New,
        "draft" => PoiStatus::Draft,
        "submitted" => PoiStatus::Submitted,
        "live" => PoiStatus::Live,
        "rejected" => PoiStatus::Rejected,
        o => PoiStatus::Other(o.into()),
    }
}

fn s(v: &Value, k: &str) -> String {
    v.get(k).and_then(Value::as_str).unwrap_or("").to_owned()
}

fn n(v: &Value, k: &str) -> f64 {
    v.get(k).and_then(Value::as_f64).unwrap_or(0.0)
}

fn v3(v: &Value, k: &str, or: f64) -> [f64; 3] {
    let a = v.get(k).and_then(Value::as_array);
    std::array::from_fn(|i| a.and_then(|a| a.get(i)).and_then(Value::as_f64).unwrap_or(or))
}

impl PoiPanelFeed {
    pub fn of(h: &PoiEditorHost) -> PoiPanelFeed {
        let e = &h.edit;
        let bar = Bar {
            tool: match h.mode {
                Mode::Select => Tool::Select,
                Mode::Move => Tool::Move,
                Mode::Turn => Tool::Turn,
                Mode::Size => Tool::Size,
            },
            world_space: !h.local,
            snap: h.snap_on,
            snap_steps: [h.snap.mv, h.snap.turn, h.snap.size],
            undo: e.undo_label().map(str::to_owned),
            redo: e.redo_label().map(str::to_owned),
            speed: h.speed,
        };
        let docs: Vec<(String, Value)> =
            e.ids().into_iter().filter_map(|id| e.doc_of(&id).cloned().map(|d| (id, d))).collect();
        let open = docs
            .iter()
            .map(|(id, d)| {
                let parts = d.get("parts").and_then(Value::as_array).map_or(&[][..], Vec::as_slice);
                OpenPoi {
                    id: id.clone(),
                    name: s(d, "name"),
                    state: status(e.entry_of(id).map_or("new", |x| x.state.as_str())),
                    dirty: e.dirty(id),
                    parts: parts.iter().map(|p| (s(p, "key"), s(p, "name"))).collect(),
                    lights: d.get("lights").and_then(Value::as_array).map_or(0, Vec::len),
                }
            })
            .collect();
        let sel = match e.selection() {
            None => Selection::None,
            Some(x) => match (&x.part, x.light) {
                (Some(p), _) => Selection::Part(x.id.clone(), p.clone()),
                (None, Some(l)) => Selection::Light(x.id.clone(), l),
                _ => Selection::Poi(x.id.clone()),
            },
        };
        PoiPanelFeed { bar, open, sel, docs }
    }

    fn doc(&self, id: &str) -> Option<&Value> {
        self.docs.iter().find(|(i, _)| i == id).map(|(_, d)| d)
    }
}

impl PoiEditorState for PoiPanelFeed {
    fn bar(&self) -> Bar {
        self.bar.clone()
    }
    fn open(&self) -> Vec<OpenPoi> {
        self.open.clone()
    }
    // shortcut: the store's list is the service's (poiStore list); empty until the editor asks it offline.
    fn store(&self) -> Vec<StorePoi> {
        Vec::new()
    }
    fn search(&self) -> String {
        String::new()
    }
    fn selection(&self) -> Selection {
        self.sel.clone()
    }
    fn poi_fields(&self, id: &str) -> Option<PoiFields> {
        let d = self.doc(id)?;
        let p = d.get("place").unwrap_or(&Value::Null);
        let m = d.get("marker").unwrap_or(&Value::Null);
        Some(PoiFields {
            name: s(d, "name"),
            about: s(d, "description"),
            tags: d
                .get("tags")
                .and_then(Value::as_array)
                .map_or_else(String::new, |t| t.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", ")),
            map_pixel: (n(p, "px") as i32, n(p, "py") as i32),
            spot: [n(p, "x"), n(p, "y"), n(p, "z")],
            on_ground: p.get("ground").and_then(Value::as_bool).unwrap_or(true),
            lift: n(p, "y"),
            turn: v3(p, "rot", 0.0),
            size: p.get("scale").and_then(Value::as_f64).unwrap_or(1.0),
            mark_show: m.get("show").and_then(Value::as_bool).unwrap_or(false),
            mark_label: s(m, "label"),
        })
    }
    fn part_fields(&self, id: &str, key: &str) -> Option<PartFields> {
        let d = self.doc(id)?;
        let parts = d.get("parts")?.as_array()?;
        let p = parts.iter().find(|p| p.get("key").and_then(Value::as_str) == Some(key))?;
        Some(PartFields {
            name: s(p, "name"),
            key: key.into(),
            offset: v3(p, "pos", 0.0),
            turn: v3(p, "rot", 0.0),
            scale: v3(p, "scale", 1.0),
            solid: p.get("collide").and_then(Value::as_bool).unwrap_or(true),
            shadow: p.get("shadow").and_then(Value::as_bool).unwrap_or(true),
            // shortcut: the materials' fields are not read back into the inspector; upgrade with poiDoc's material law.
            materials: Vec::new(),
        })
    }
    fn light_fields(&self, id: &str, index: usize) -> Option<LightFields> {
        let l = self.doc(id)?.get("lights")?.as_array()?.get(index)?;
        Some(LightFields {
            offset: v3(l, "pos", 0.0),
            colour: s(l, "color"),
            reach: n(l, "range"),
            strength: n(l, "intensity"),
            flicker: l.get("flicker").and_then(Value::as_bool).unwrap_or(false),
        })
    }
    fn problems(&self, _: &str) -> Option<Vec<String>> {
        None
    }
    fn message(&self) -> String {
        String::new()
    }
}
