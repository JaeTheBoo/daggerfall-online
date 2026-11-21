//! The Sky-Ketch's made level on the dungeon host, drawn (src/scenes/ketch/ketchDeckHost.js createKetchDeck's stand and
//! ketchArtUp, and the draws its pose moves): her art up once, the ship, its lamps and the land below at their own
//! place, and each moving part - the hammers, the lift's cage and its gates, the hatches' grates, the cabin's doors, the
//! bridge's sections, the resonators true or false, the cells in their cradles, sockets and hands, the forks, the arcs
//! by their frame, the bosun's line, the lodestone - where the deck's pose (dfo-hosts `ketch::deck`, posed by the fight
//! host) has it; and her lamps at the gain of the zone the eye stands in with the lit things, nearest first.
//!
//! Her art goes up through the player's palette (ART_PAL.COL). The colliders' buckets (the motor's), the clouds' and
//! the steam's billboards and the parts' culling by the eye's zone are not stood here: see the report's flagged list.

use dfo_hosts::ketch::deck::{lamp_color, lights_near, DeckPose, FrameLook, Light, M4};
use dfo_render::movers::{MeshView, ViewOf};
use dfo_render::{Gpu, Lighting, MeshData, MeshDraw, PointLight, Renderer, TexKey};
use dfo_scene::ketch::art::{ketch_art, resolve_ketch_art, KT_ARCHIVE};
use dfo_scene::ketch::model::{build_ketch_ground, build_ketch_parts, build_ketch_ship, Deck};
use dfo_scene::makers::meshkit::Model;

/// The ketch's mesh keys, beside the boats' and the Abyss's.
const KEY_BASE: u64 = 0x6B40_0000_0000;
/// lightsNear's cap.
const LIGHTS_CAP: usize = 16;

fn mesh_of(m: Model) -> MeshData {
    let draws = (m.sub_meshes.iter())
        .map(|s| MeshDraw {
            first_index: s.start_index,
            index_count: s.primitive_count * 3,
            texture: TexKey::new(s.tex[0] as u16, s.tex[1] as u16, 0),
        })
        .collect();
    MeshData {
        positions: m.positions,
        normals: m.normals,
        uvs: m.uvs,
        indices: m.indices,
        draws,
        model: dfo_render::IDENTITY,
    }
}

/// The meshes stood: the still ones (ship, lamps, ground) and each moving part's.
struct Stood {
    still: Vec<u64>,
    hammer: u64,
    cage: u64,
    gate_hold: u64,
    gate_top: u64,
    grate_w: [u64; 2],
    grate_h: [u64; 2],
    doors: [u64; 2],
    sections: Vec<u64>,
    res: [u64; 2],
    cell: u64,
    fork: u64,
    arcs: Vec<u64>,
    line: u64,
    lodestone: u64,
    lamps: Vec<dfo_scene::ketch::model::Light>,
}

/// src/scenes/ketch/ketchDeckHost.js ketchPaletteRgb: ART_PAL.COL's 768 colour bytes, past its header; None without
/// the game's files (her art keeps its fallback colours).
fn ketch_palette_rgb() -> Option<Vec<u8>> {
    let a = dfo_assets::arena2_path()?;
    let bytes = dfo_scene::build::read_arena2(&a, "ART_PAL.COL").ok()?;
    let pal = dfo_assets::palette::DfPalette::from_file(&bytes, "ART_PAL.COL").ok()?;
    let h = pal.header_length();
    pal.buffer().get(h..h + 768).map(<[u8]>::to_vec)
}

/// The deck drawn while she is shown.
#[derive(Default)]
pub struct KetchDeckHost {
    next: u64,
    stood: Option<Stood>,
    lights: Vec<PointLight>,
}

impl KetchDeckHost {
    fn put(&mut self, gpu: &Gpu, r: &mut Renderer, m: Model) -> Result<u64, String> {
        let key = KEY_BASE + self.next;
        self.next += 1;
        r.put_mesh(gpu, key, &mesh_of(m))?;
        Ok(key)
    }

    fn stand(&mut self, gpu: &Gpu, r: &mut Renderer, d: &Deck) -> Result<(), String> {
        // ketchArtUp: her art through the player's palette, or in its fallback colours without one
        let rgb = ketch_palette_rgb();
        for (rec, a) in ketch_art() {
            let a = resolve_ketch_art(&a, rgb.as_deref());
            let key = TexKey::new(KT_ARCHIVE as u16, rec as u16, 0);
            r.add_texture(gpu, key, a.albedo.width, a.albedo.height, &a.albedo.rgba, Some(&a.emission.rgba));
        }
        let ship = build_ketch_ship(d);
        let p = build_ketch_parts(d);
        let still = vec![
            self.put(gpu, r, ship.model)?,
            self.put(gpu, r, ship.lamps)?,
            self.put(gpu, r, build_ketch_ground(d))?,
        ];
        let mut two = |l: dfo_scene::ketch::model::Leaves| -> Result<[u64; 2], String> {
            Ok([self.put(gpu, r, l.left.model)?, self.put(gpu, r, l.right.model)?])
        };
        let (grate_w, grate_h, doors) = (two(p.grate_watch)?, two(p.grate_hold)?, two(p.doors)?);
        let mut sections = Vec::new();
        for s in p.sections {
            sections.push(self.put(gpu, r, s.model)?);
        }
        let mut arcs = Vec::new();
        for a in p.arc {
            arcs.push(self.put(gpu, r, a.model)?);
        }
        let [rt, rf] = p.resonator;
        self.stood = Some(Stood {
            still,
            hammer: self.put(gpu, r, p.hammer.model)?,
            cage: self.put(gpu, r, p.cage.model)?,
            gate_hold: self.put(gpu, r, p.gate_hold.model)?,
            gate_top: self.put(gpu, r, p.gate_top.model)?,
            grate_w,
            grate_h,
            doors,
            sections,
            res: [self.put(gpu, r, rt.model)?, self.put(gpu, r, rf.model)?],
            cell: self.put(gpu, r, p.cell.model)?,
            fork: self.put(gpu, r, p.fork.model)?,
            arcs,
            line: self.put(gpu, r, p.line.model)?,
            lodestone: self.put(gpu, r, p.lodestone.model)?,
            lamps: ship.lights,
        });
        Ok(())
    }

    /// The deck's views at `pose` (stood once), and the lights nearest `eye` at the look's lamp gain. None: she is not
    /// shown, and her meshes go.
    pub fn views(
        &mut self,
        gpu: &Gpu,
        r: &mut Renderer,
        shown: Option<(&DeckPose, Option<&FrameLook>)>,
        eye: [f64; 3],
    ) -> Result<Vec<MeshView>, String> {
        let Some((pose, look)) = shown else {
            self.leave(r);
            return Ok(Vec::new());
        };
        if self.stood.is_none() {
            let Some(d) = crate::hosts::combat::fight::ketch_deck() else { return Ok(Vec::new()) };
            self.stand(gpu, r, &d)?;
        }
        let st = self.stood.as_ref().expect("stood above");
        let v = |k: u64, m: &M4| MeshView {
            mesh: ViewOf::Keyed(k),
            model: Some(m.map(|x| x as f32)),
            ranges: None,
            keep: 1.0,
        };
        let mut out: Vec<MeshView> = st
            .still
            .iter()
            .map(|&k| MeshView { mesh: ViewOf::Keyed(k), model: None, ranges: None, keep: 1.0 })
            .collect();
        out.extend(pose.hammers.iter().map(|m| v(st.hammer, m)));
        out.extend([v(st.cage, &pose.cage), v(st.gate_hold, &pose.gate_hold), v(st.gate_top, &pose.gate_top)]);
        for (keys, ms) in [(st.grate_w, &pose.grate_w), (st.grate_h, &pose.grate_h), (st.doors, &pose.doors)] {
            out.extend(keys.iter().zip(ms).map(|(&k, m)| v(k, m)));
        }
        out.extend(st.sections.iter().zip(&pose.sections).filter_map(|(&k, m)| m.as_ref().map(|m| v(k, m))));
        out.extend(pose.res_true.iter().flatten().map(|m| v(st.res[0], m)));
        out.extend(pose.res_false.iter().flatten().map(|m| v(st.res[1], m)));
        let cells = [&pose.cradles, &pose.bridge_cradles, &pose.sockets, &pose.loose, &pose.carried];
        out.extend(cells.into_iter().flatten().flatten().map(|m| v(st.cell, m)));
        out.extend(pose.forks.iter().flatten().map(|m| v(st.fork, m)));
        let arc = |i: usize| st.arcs.get(i % st.arcs.len().max(1)).copied();
        out.extend(pose.arcs.iter().flatten().filter_map(|(i, m)| arc(*i).map(|k| v(k, m))));
        out.extend(pose.line.as_ref().map(|m| v(st.line, m)));
        out.push(v(st.lodestone, &pose.lodestone));
        // lampGain and lightsNear: her lamps at the zone's gain (the other zones' at their own rest), the lit things first
        let (zone, gain) = look.map_or(("deck", 1.0), |l| (zone_name(l), l.light.lamps));
        let lamps: Vec<Light> = (st.lamps.iter())
            .map(|l| Light {
                at: l.p,
                range: l.range,
                color: if l.zone == zone { lamp_color(zone, gain) } else { l.color },
                carried: false,
                zone: Some(l.zone),
            })
            .collect();
        self.lights = (lights_near(&pose.glows, &lamps, Some(eye), LIGHTS_CAP).iter())
            .map(|l| PointLight {
                pos: l.at.map(|x| x as f32),
                range: l.range as f32,
                color: l.color.map(|x| x as f32),
            })
            .collect();
        Ok(out)
    }

    /// Her lights joined to the frame's (the carried torch kept first, the rest the nearest to the eye).
    pub fn light(&self, lighting: &mut Lighting, carried: bool, eye: [f32; 3]) {
        if self.lights.is_empty() {
            return;
        }
        let keep = (carried as usize).min(lighting.points.len());
        let mut rest = lighting.points.split_off(keep);
        rest.extend_from_slice(&self.lights);
        let room = dfo_render::renderer::MAX_POINT_LIGHTS - keep;
        lighting.points.extend(dfo_render::lights::nearest_lights(&rest, eye, room, 0.0));
    }

    /// She is gone: her meshes off the renderer.
    pub fn leave(&mut self, r: &mut Renderer) {
        if let Some(st) = self.stood.take() {
            let mut keys = st.still.clone();
            keys.extend([st.hammer, st.cage, st.gate_hold, st.gate_top, st.cell, st.fork, st.line, st.lodestone]);
            keys.extend(st.grate_w.iter().chain(&st.grate_h).chain(&st.doors).chain(&st.res));
            keys.extend(st.sections.iter().chain(&st.arcs));
            for k in keys {
                r.drop_mesh(k);
            }
        }
        self.lights.clear();
        self.next = 0;
    }
}

/// The look's zone as the lamps name it.
fn zone_name(l: &FrameLook) -> &'static str {
    use dfo_scene::ketch::atmos::Zone;
    match l.zone {
        Zone::Deck => "deck",
        Zone::Below => "below",
        Zone::Cabin => "cabin",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_hosts::ketch::deck::{ketch_frame_look, KetchDeck};

    #[test]
    fn every_part_the_pose_names_has_its_mesh() {
        let d = crate::hosts::combat::fight::ketch_deck().expect("the deck law reads");
        let p = build_ketch_parts(&d);
        let pose = KetchDeck::new(p.arc.len()).pose(None, 0.0, 0.0, &[]);
        assert_eq!(pose.sections.len(), p.sections.len());
        assert!(pose.arcs.iter().flatten().all(|(i, _)| *i < p.arc.len()));
        assert_eq!(zone_name(&ketch_frame_look(None, 720.0, false, None)), "deck");
    }
}
