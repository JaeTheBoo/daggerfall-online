//! An Elite Breach's circle on this screen (src/scenes/eliteGates/egCircleHost.js `createEgCircleHost`): the circle
//! the relay rows stood once per build key (`standEgHall`), its Ramparts' portcullises raised or set as their halls'
//! doors stand (`egGatesFrame`), its lamps, and the names the activation ray shows (the way home, a spoil). What the
//! circle keeps is dfo-hosts' `CircleHost`; the portcullises' meshes are built here (egHall.js egGateParts) and drawn
//! with the dungeon's views; the circle's own mesh and lamps are the world frame's (world::frame EliteCircle).

use dfo_hosts::elite::circle::{eg_circle_name, CircleHost};
use dfo_hosts::events::eg_look_draw::eg_to_dungeon;
use dfo_render::movers::{MeshView, ViewOf};
use dfo_render::{Gpu, Renderer, TexKey};
use dfo_scene::elite::band_archive;
use dfo_scene::elite::band_art::eg_band_art_of;
use dfo_scene::mesh::ModelMesh;
use dfo_scene::sd::{quad_facing, Faces, SD_REALM_BRASS_RECORD, SD_REALM_PILLAR_RECORD};
use serde_json::Value;

use super::abyss::mesh_of;
use crate::world::frame::EliteCircle;

/// The portcullises' mesh keys on the renderer.
const KEY_BASE: u64 = 0xE6A7_0000_0000;

/// The circle host.
#[derive(Default)]
pub struct EgCircle {
    pub host: CircleHost,
    /// The stood circle's portcullis meshes not yet on the renderer (hall, mesh, band); None: nothing new.
    made: Option<Vec<(i64, ModelMesh, i32)>>,
    /// The portcullis meshes on the renderer (hall, key).
    drawn: Vec<(i64, u64)>,
    next: u64,
}

type V3 = [f64; 3];

/// egHall.js boxD: a box's top, its underside when `under`, and its four sides, uv `s` a metre.
fn box_d(f: &mut Faces, rec: u32, a: V3, c: V3, under: bool, s: f64) {
    let ([x0, y0, z0], [x1, y1, z1]) = (a, c);
    let u = |a: f64, b: f64| [[0.0, 0.0], [a * s, 0.0], [a * s, b * s], [0.0, b * s]];
    let mut q = |p: [V3; 4], want: V3, uv: [[f64; 2]; 4]| {
        quad_facing(f, rec, p[0], p[1], p[2], p[3], uv[0], uv[1], uv[2], uv[3], want);
    };
    let (dx, dy, dz) = (x1 - x0, y1 - y0, z1 - z0);
    q([[x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1]], [0.0, 1.0, 0.0], u(dx, dz));
    if under {
        q([[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]], [0.0, -1.0, 0.0], u(dx, dz));
    }
    q([[x0, y0, z0], [x1, y0, z0], [x1, y1, z0], [x0, y1, z0]], [0.0, 0.0, -1.0], u(dx, dy));
    q([[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]], [0.0, 0.0, 1.0], u(dx, dy));
    q([[x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]], [-1.0, 0.0, 0.0], u(dz, dy));
    q([[x1, y0, z0], [x1, y0, z1], [x1, y1, z1], [x1, y1, z0]], [1.0, 0.0, 0.0], u(dz, dy));
}

/// egHall.js egGateParts' model: a Rampart's portcullis, brass bars across its walkway's end and three pillar rails,
/// in its hall's band dress. None for a hall with no gate.
// shortcut: the gate's own collider triangles (egGateParts tris) are not added; the motor's dungeon collider is the
// place's alone, so a closed portcullis does not stop the walk until the collider takes moving buckets.
pub fn gate_model(spec: &Value) -> Option<(ModelMesh, i32)> {
    let g = spec.get("gate").filter(|g| !g.is_null())?;
    let (hw, gz) = (g.get("halfW")?.as_f64()?, g.get("z")?.as_f64()?);
    let d = |x: f64, y: f64, z: f64| eg_to_dungeon(spec, x, y, z);
    let mut f = Faces::default();
    let n = ((hw * 2.0) / 0.55).round().max(4.0);
    for k in 0..=n as usize {
        let x = -hw + (k as f64 / n) * hw * 2.0;
        box_d(&mut f, SD_REALM_BRASS_RECORD, d(x - 0.07, 0.0, gz - 0.07), d(x + 0.07, 4.2, gz + 0.07), false, 0.5);
    }
    for yb in [1.2, 2.6, 4.0] {
        box_d(&mut f, SD_REALM_PILLAR_RECORD, d(-hw, yb, gz - 0.09), d(hw, yb + 0.16, gz + 0.09), true, 0.5);
    }
    let band = spec.get("band").and_then(Value::as_i64).unwrap_or(0) as i32;
    Some((f.pack_in(band_archive(band)), band))
}

/// The circle's build key (egCircleHost.js standEgHall's `${seed}:${c}:${geo}`).
pub fn circle_key(c: &EliteCircle) -> String {
    format!("{}:{}:{}", c.seed, c.c, c.geo)
}

impl EgCircle {
    /// One frame: the circle shown (None: no breach here), each portcullis raised where `open(h)` says its hall's door
    /// stands open. Answers whether a new circle was stood this frame.
    pub fn frame(&mut self, circle: Option<&EliteCircle>, open: impl Fn(i64) -> bool) -> bool {
        let Some(c) = circle else {
            if self.host.key.is_some() {
                self.host.down();
                self.made = Some(Vec::new());
            }
            return false;
        };
        let key = circle_key(c);
        let new = self.host.key.as_deref() != Some(key.as_str());
        if new {
            self.host.stand(&key);
            self.made = Some(
                c.specs
                    .iter()
                    .filter_map(|s| Some((s.get("h")?.as_i64()?, gate_model(s)?)))
                    .map(|(h, (m, b))| (h, m, b))
                    .collect(),
            );
            // egGateParts: a hall whose spec carries a gate stands its portcullis
            for s in c.specs.iter().filter(|s| s.get("gate").is_some_and(|g| !g.is_null())) {
                if let Some(h) = s.get("h").and_then(serde_json::Value::as_i64) {
                    self.host.gate_stand(h);
                }
            }
        }
        self.host.gates_frame(open);
        new
    }

    /// The portcullises as they stand (each hall's, its offset and whether its draw is hidden).
    #[cfg(test)]
    pub fn gates(&self) -> &[dfo_hosts::elite::circle::Gate] {
        &self.host.gates
    }

    /// The portcullises on the renderer and this frame's views: a new circle's meshes put up (the last one's taken
    /// down), each moved by its gate's offset; a sunk (hidden) gate is not drawn.
    pub fn views(&mut self, gpu: &Gpu, r: &mut Renderer) -> Result<Vec<MeshView>, String> {
        if let Some(made) = self.made.take() {
            for (_, key) in self.drawn.drain(..) {
                r.drop_mesh(key);
            }
            for (h, m, band) in made {
                let archive = band_archive(band) as u16;
                for rec in [SD_REALM_BRASS_RECORD, SD_REALM_PILLAR_RECORD] {
                    let key = TexKey::new(archive, rec as u16, 0);
                    if let (false, Some(a)) = (r.has_texture(key), eg_band_art_of(band, rec)) {
                        let (w, hh) = (a.albedo.width as u32, a.albedo.height as u32);
                        r.add_texture(gpu, key, w, hh, &a.albedo.colors, Some(&a.emission.colors));
                    }
                }
                let key = KEY_BASE + self.next;
                self.next += 1;
                r.put_mesh(gpu, key, &mesh_of(m))?;
                self.drawn.push((h, key));
            }
        }
        let gates = &self.host.gates;
        Ok((self.drawn.iter())
            .filter_map(|&(h, key)| {
                let g = gates.iter().find(|g| g.h == h && !g.hidden)?;
                let t = g.t.map(|v| v as f32);
                let model = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, t[0], t[1], t[2], 1.0];
                Some(MeshView { mesh: ViewOf::Keyed(key), model: Some(model), ranges: None, keep: 1.0 })
            })
            .collect())
    }

    // shortcut: no activation plaque stands in dfo-app; drop the allow when it asks the hosts for names.
    #[allow(dead_code)]
    /// The activation ray's name for `key`: the way home on the Redoubt's exit (a spoil's is the breach host's).
    pub fn name(&self, key: &str) -> Option<&'static str> {
        self.host.key.as_ref().and_then(|_| eg_circle_name(key))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn circle(c: f64) -> EliteCircle {
        let specs = vec![json!({ "h": 1, "gate": { "halfW": 2, "z": 5 } }), json!({ "h": 2 })];
        EliteCircle { seed: 7, c, geo: 0, specs, lamps: Vec::new() }
    }

    #[test]
    fn a_circle_stands_once_its_gates_follow_their_doors() {
        let mut e = EgCircle::default();
        assert!(e.frame(Some(&circle(1.0)), |_| false));
        assert!(!e.frame(Some(&circle(1.0)), |h| h == 1), "the same key is not stood again");
        assert_eq!(e.gates().len(), 1, "only a hall with a gate stands one");
        assert!(e.gates()[0].hidden && e.gates()[0].t[1] == -400.0, "an open door's portcullis sinks");
        assert_eq!(e.name("exit:0"), Some("The way home"));
        assert!(e.frame(Some(&circle(2.0)), |_| false), "a new circle");
        e.frame(None, |_| false);
        assert!(e.gates().is_empty() && e.name("exit:0").is_none());
    }

    #[test]
    fn a_gate_is_bars_and_rails_in_its_band() {
        let spec = json!({ "x0": 0, "h": 1, "band": 2, "gate": { "halfW": 2, "z": 5 } });
        let (m, band) = gate_model(&spec).expect("a hall with a gate");
        assert_eq!(band, 2);
        // round(4 / 0.55) = 7 gaps, 8 bars of 5 faces; 3 rails of 6 faces; 2 triangles a face
        assert_eq!(m.indices.len(), (8 * 5 + 3 * 6) * 6);
        assert!(m.draws.iter().all(|d| d.archive == band_archive(2)));
        assert!(gate_model(&json!({ "h": 2 })).is_none());
        let mut e = EgCircle::default();
        e.frame(Some(&circle(1.0)), |_| false);
        assert_eq!(e.made.as_ref().map(Vec::len), Some(1), "one hall's gate to put up");
    }
}
