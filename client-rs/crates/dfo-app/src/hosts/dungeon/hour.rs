//! The Shattered Hour as a place (src/world/superDungeon/sdRealm.js buildRealmModel and realmLights, the realm's arm
//! of dungeonContext.js): its islands, walk, pillars and lamps, the Orrery's hall, the Steps' checkpoints and what
//! hangs under the islands, each standing still. What moves on it is the Hour's hosts' (hour_hosts.rs).

use std::path::Path;

use dfo_intent::Pose;
use dfo_render::TexKey;
use dfo_scene::build::{load_models, EYE_HEIGHT};
use dfo_scene::mesh::ModelMesh;
use dfo_scene::rdb::Light;
use dfo_scene::sd::hall::build_hall_model;
use dfo_scene::sd::hall_art::{hall_art, hall_glow_art, SD_GLOW_COLORS, SD_HALL_GLOW_RECORD};
use dfo_scene::sd::hang_art::hang_art;
use dfo_scene::sd::island::{build_hang_model, sd_hang_islands, SD_HANG_STAGES};
use dfo_scene::sd::pillar::{pillar_visual, PillarRecs};
use dfo_scene::sd::realm_art::realm_art;
use dfo_scene::sd::remnant_art::{remnant_art, SD_REMNANT_ARCHIVE};
use dfo_scene::sd::steps::build_checks_model;
use dfo_scene::sd::steps_art::steps_art;
use dfo_scene::sd::steps_law::sd_course;
use dfo_scene::sd::{
    quad_facing, realm_island, realm_to_dungeon, tile_uv, Disc, Faces, IslandOpts, SD_ARENA, SD_ORRERY,
    SD_REALM_ARCHIVE, SD_REALM_ARENA_RECORD, SD_REALM_BRASS_RECORD, SD_REALM_COBBLE_RECORD, SD_REALM_DIAL_RECORD,
    SD_REALM_FLOOR_RECORD, SD_REALM_PILLAR_RECORD, SD_THRESHOLD, SD_WALK,
};

use crate::places::{Kind, Loaded};
use crate::world::TextureData;

/// sdRealm.js SD_ARENA_BANDS: the arena's face, in rings.
const SD_ARENA_BANDS: u32 = 8;
/// sdRealm.js SD_LAMP_H, SD_LAMP_POST_W, SD_LAMP_HEAD, SD_LAMP_RANGE and SD_LAMP_COLOR.
const SD_LAMP_H: f64 = 2.4;
const SD_LAMP_POST_W: f64 = 0.05;
const SD_LAMP_HEAD: f64 = 0.09;
const SD_LAMP_RANGE: f64 = 12.0;
const SD_LAMP_COLOR: [f32; 3] = [1.0, 0.78, 0.4];
/// sdRealm.js SD_ARRIVE_Z: where a soul arrives on the Threshold, facing the Orrery (+z).
const SD_ARRIVE_Z: f64 = 1.0;
/// The realm's trilight's equator (sdRealm.js), the place's ambient.
const SD_AMBIENT: [f32; 3] = [0.16, 0.12, 0.08];

/// Where a soul arrives in the Hour: the Threshold, its eye at a body's height, looking along the walk.
pub fn hour_entry() -> Pose {
    let eye = realm_to_dungeon(0.0, EYE_HEIGHT, SD_ARRIVE_Z).map(|v| v as f32);
    Pose { eye, yaw: 0.0, pitch: 0.0 }
}

/// realmLampFeet: the lamps round each stage's rim (the realm's frame, on its floor).
pub fn lamp_feet() -> Vec<[f64; 3]> {
    let ring = |d: Disc, n: usize, from: f64| {
        (0..n).map(move |i| {
            let a = from + (i as f64 / n as f64) * std::f64::consts::TAU;
            [d.x + a.cos() * (d.r - 1.0), 0.0, d.z + a.sin() * (d.r - 1.0)]
        })
    };
    use std::f64::consts::PI;
    ring(SD_THRESHOLD, 4, PI / 4.0).chain(ring(SD_ORRERY, 8, PI / 8.0)).chain(ring(SD_ARENA, 8, PI / 8.0)).collect()
}

/// realmLights: a light over each lamp's head (the dungeon's frame).
pub fn lamp_lights() -> Vec<Light> {
    let at = |p: [f64; 3]| realm_to_dungeon(p[0], SD_LAMP_H, p[2]);
    lamp_feet().into_iter().map(|p| Light { pos: at(p), range: SD_LAMP_RANGE, color: SD_LAMP_COLOR }).collect()
}

/// A box about a lamp's foot from `y0` to `y1`, `w` its half width: its four sides and its top.
fn lamp_box(f: &mut Faces, rec: u32, p: [f64; 3], w: f64, y0: f64, y1: f64) {
    let c = |dx: f64, y: f64, dz: f64| realm_to_dungeon(p[0] + dx, y, p[2] + dz);
    let uv = [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]];
    for (dx, dz) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
        let (sx, sz) = (dz * w, dx * w);
        let (ox, oz) = (dx * w, dz * w);
        let (a, b) = (c(ox - sx, y0, oz - sz), c(ox - sx, y1, oz - sz));
        let (cc, d) = (c(ox + sx, y1, oz + sz), c(ox + sx, y0, oz + sz));
        quad_facing(f, rec, a, b, cc, d, uv[0], uv[1], uv[2], uv[3], [dx, 0.0, dz]);
    }
    let t = |dx: f64, dz: f64| c(dx, y1, dz);
    quad_facing(f, rec, t(-w, -w), t(-w, w), t(w, w), t(w, -w), uv[0], uv[1], uv[2], uv[3], [0.0, 1.0, 0.0]);
}

/// buildRealmModel: the three islands, the walk between the Threshold and the Orrery, the arena's four pillars and
/// the lamps.
// shortcut: no compass rose, dial inlay, kerbs, tie-plates or walk sides; port them with sdRealm.js when the shot
// needs them.
pub fn build_realm_model() -> ModelMesh {
    let mut f = Faces::new();
    realm_island(&mut f, SD_THRESHOLD.x, SD_THRESHOLD.z, SD_THRESHOLD.r, SD_REALM_COBBLE_RECORD, &Default::default());
    // the walk from the Threshold's rim to the Orrery's, over neither island
    let (x, _, _, h) = SD_WALK;
    let near = |x: f64| (SD_THRESHOLD.r * SD_THRESHOLD.r - x * x).sqrt();
    let far = |x: f64| SD_ORRERY.z - (SD_ORRERY.r * SD_ORRERY.r - x * x).sqrt();
    let c = |x: f64, z: f64| realm_to_dungeon(x, 0.0, z);
    let (xa, xb) = (x - h, x + h);
    let corners = [c(xa, near(xa)), c(xa, far(xa)), c(xb, far(xb)), c(xb, near(xb))];
    let uv = |p: [f64; 3]| tile_uv(p[0], p[2]);
    let [a, b, cc, d] = corners;
    quad_facing(&mut f, SD_REALM_FLOOR_RECORD, a, b, cc, d, uv(a), uv(b), uv(cc), uv(d), [0.0, 1.0, 0.0]);
    let r = SD_ORRERY.r;
    let dial = move |x: f64, z: f64| [0.5 + (x - SD_ORRERY.x) / (2.0 * r), 0.5 + (z - SD_ORRERY.z) / (2.0 * r)];
    let o = IslandOpts { uv_of: &dial, ..Default::default() };
    realm_island(&mut f, SD_ORRERY.x, SD_ORRERY.z, r, SD_REALM_DIAL_RECORD, &o);
    let o = IslandOpts { bands: SD_ARENA_BANDS, ..Default::default() };
    realm_island(&mut f, SD_ARENA.x, SD_ARENA.z, SD_ARENA.r, SD_REALM_ARENA_RECORD, &o);
    for k in 0..4 {
        pillar_visual(&mut f, k, PillarRecs { stone: SD_REALM_PILLAR_RECORD, brass: SD_REALM_BRASS_RECORD });
    }
    for p in lamp_feet() {
        let head = SD_LAMP_HEAD;
        lamp_box(&mut f, SD_REALM_BRASS_RECORD, p, SD_LAMP_POST_W, 0.0, SD_LAMP_H - head);
        lamp_box(&mut f, SD_HALL_GLOW_RECORD.brass, p, head, SD_LAMP_H - head, SD_LAMP_H + head);
        lamp_box(&mut f, SD_REALM_BRASS_RECORD, p, head, SD_LAMP_H + head, SD_LAMP_H + head + 0.03);
    }
    f.pack()
}

/// The Hour's still models: the realm, the Orrery's hall, the Steps' checkpoints and the hang under each stage.
pub fn hour_models() -> Vec<ModelMesh> {
    let islands = sd_hang_islands();
    let mut models = vec![build_realm_model(), build_hall_model(), build_checks_model(&sd_course())];
    models.extend(SD_HANG_STAGES.iter().map(|s| build_hang_model(s, false, &islands)));
    models
}

/// The Hour, staged: its still models lit by its lamps, the realm's pictures and the Remnant's under their own
/// archives, the eye on the Threshold.
pub fn hour_hall(arena2: &Path) -> Result<Loaded, String> {
    let built = load_models(arena2, hour_models(), hour_entry().eye, 0.0, lamp_lights(), SD_AMBIENT)?;
    let mut loaded = Loaded::from_built(built, Kind::Dungeon);
    let mut art: Vec<(u32, u32, _)> = Vec::new();
    for (rec, a) in realm_art().into_iter().chain(hall_art()).chain(steps_art()).chain(hang_art()) {
        art.push((SD_REALM_ARCHIVE, rec, a));
    }
    art.push((SD_REALM_ARCHIVE, SD_HALL_GLOW_RECORD.brass, hall_glow_art(SD_GLOW_COLORS.brass)));
    art.extend(remnant_art().into_iter().map(|(rec, a)| (SD_REMNANT_ARCHIVE, rec, a)));
    for (archive, rec, a) in art {
        let key = TexKey::new(archive as u16, rec as u16, 0);
        loaded.textures.retain(|t| t.key != key);
        let mut t = TextureData::plain(key, a.albedo.width as u32, a.albedo.height as u32, a.albedo.colors);
        t.glow = Some(a.emission.colors);
        loaded.textures.push(t);
    }
    Ok(loaded)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hour_has_its_lamps_and_models() {
        assert_eq!(lamp_feet().len(), 20, "4 on the Threshold, 8 on the Orrery, 8 on the arena");
        let models = hour_models();
        assert_eq!(models.len(), 3 + SD_HANG_STAGES.len());
        assert!(models.iter().all(|m| !m.indices.is_empty()));
        let e = hour_entry().eye;
        assert!((e[2] - 26.6).abs() < 1e-4, "arrives a metre in on the Threshold");
    }
}
