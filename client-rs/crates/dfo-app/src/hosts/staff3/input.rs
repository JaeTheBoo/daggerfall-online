//! The staff tools' inputs (pkg-staff part b): the chat command table's `/dragon` and `/tpa`, the Staff tab's line,
//! Shift+N's flat map and its pick, the tag menu's rows, the panel's pilot word, and the POI editor's keys and wheel.
//! Every one becomes a request the server checks; the glyph checks below are the JS's own courtesy lines, never the
//! gate (the relay refuses a non-staff `staff pull`, `staff-chat send`, `staff-act` ... on its own).

use dfo_intent::Intent;
use dfo_powers::staff::commands::{parse_staff_command, StaffCommand};
use serde_json::Value;

use crate::hosts::combat::staff::{StaffFeed, StaffHosts};
use crate::hosts::combat::Out;
use crate::hosts::staff3::poi_editor::{PoiEditorHost, Ray};
use dfo_scene::poi::edit::V3;

/// The intents the staff tools' input claims: `chat Send` lines (the Staff tab, `/tpa`, `/dragon`), and the presses the
/// staff draw's hit regions push (`staff-view pick <id>`, `staff-flat pick <id>`, `staff-menu act <row>`,
/// `staff-pilot word <json>`). The rest pass on unchanged.
pub fn claim(
    staff: &mut StaffHosts,
    feed: &StaffFeed,
    intents: Vec<Intent>,
    now: f64,
    fly_was: bool,
    out: &mut Out,
) -> Vec<Intent> {
    intents.into_iter().filter(|i| !claim_one(staff, feed, i, now, fly_was, out)).collect()
}

fn claim_one(staff: &mut StaffHosts, feed: &StaffFeed, i: &Intent, now: f64, fly_was: bool, out: &mut Out) -> bool {
    let Intent::Ui(a) = i else { return false };
    let arg = |n: usize| a.args.get(n).map_or("", String::as_str);
    match (a.screen.as_str(), a.verb.as_str()) {
        ("chat", "Send") => chat_line(staff, feed, arg(0), arg(1), now, fly_was, out),
        // src/scenes/staffViewHost.js pick: a tag's click
        ("staff-view", "pick") => {
            staff.pick(now, arg(0), feed, out);
            true
        }
        // src/scenes/staffFlatMapHost.js choose: a dot's or a row's press
        ("staff-flat", "pick") => {
            staff.flat_pick(now, arg(0), feed, out);
            true
        }
        // src/scenes/staffFollowHost.js menu: a row of the tag menu
        ("staff-menu", "act") => {
            staff.menu_act(arg(0), feed, out);
            true
        }
        // src/scenes/staffFollowHost.js pilot -> staffPilotHost.js word
        ("staff-pilot", "word") => {
            let m: Value = serde_json::from_str(arg(0)).unwrap_or(Value::Null);
            staff.pilot_word(&m, now, out);
            true
        }
        _ => false,
    }
}

/// A typed line (src/scenes/world.js onSend): the Staff tab's (and a freeze's refusal) first, as
/// `staffHost.claims(tabId) -> staffHost.send`; then the command table's `/tpa` (net/staffCommands.js
/// parseStaffCommand -> staffPullHost.js command) and `/dragon` (systems/staffDragon.js parseDragonCommand ->
/// staffDragonHost.js command). True when claimed.
fn chat_line(
    staff: &mut StaffHosts,
    feed: &StaffFeed,
    tab: &str,
    text: &str,
    now: f64,
    fly_was: bool,
    out: &mut Out,
) -> bool {
    if staff.send(tab, text, now, out) {
        return true;
    }
    let t = text.trim();
    let word: String = t.strip_prefix('/').unwrap_or("").chars().take_while(|c| c.is_ascii_alphabetic()).collect();
    if word.eq_ignore_ascii_case("tpa") {
        match parse_staff_command(t, false, false) {
            Some(StaffCommand::Tpa(player)) => staff.pull_command(&player, &feed.glyphs, out),
            Some(StaffCommand::Error(e)) => out.talk.push(e),
            _ => return false,
        }
        return true;
    }
    if let Some(c) = dfo_events::dragon::staff_dragon::parse_dragon_command(t) {
        if let Some(e) = c.get("error").and_then(Value::as_str) {
            out.talk.push(e.to_owned());
            return true;
        }
        let on = c.get("on").and_then(Value::as_bool);
        let look = c.get("look").and_then(Value::as_f64);
        let glyphs = Value::from(feed.glyphs.clone());
        // CLIENT-DECIDES: the ride is the page's own pose (staffDragonHost.js command); the relay keeps the `rd` it is
        // sent and its cannons' casts are checked as any cast.
        let line = staff.dragon_command(on, look, &glyphs, fly_was);
        out.talk.push(line);
        return true;
    }
    false
}

/// A key for the staff tools, before the windows and the game: Shift+N (src/scenes/staffViewHost.js key, the flat map
/// toggled and its answer asked), then the POI editor's keys while it is open (src/scenes/poiEditorHost.js
/// keyDown/keyUp). True when taken.
#[allow(clippy::too_many_arguments)]
pub fn key(
    staff: &mut StaffHosts,
    feed: &StaffFeed,
    poi: &mut PoiEditorHost,
    code: &str,
    action: Option<&str>,
    (down, repeat, shift, ctrl): (bool, bool, bool, bool),
    out: &mut Out,
) -> bool {
    if code == "KeyN" && shift && !ctrl && down {
        // shortcut: the toggle's `ask()` of the flat answer rides the flat host's own toggle request.
        return repeat || staff.toggle_flat_map(feed, out);
    }
    if down {
        poi.key_down(code, action, ctrl, shift, &mut out.intents)
    } else {
        poi.key_up(code, action)
    }
}

/// The wheel over the world while the POI editor is open (poiEditorHost.js wheel).
pub fn wheel(poi: &mut PoiEditorHost, dy: f64) -> bool {
    poi.wheel(dy)
}

/// `rayAt` (poiEditorHost.js): the cursor's ray through the frame the world drew, None off it. `size` the drawn
/// surface in the pointer's pixels.
pub fn ray_at(cam: &dfo_render::camera::Camera, size: (f64, f64), (x, y): (f64, f64)) -> Option<Ray> {
    let eye = cam.eye.map(f64::from);
    let d = dfo_actors::player::tap::ray_dir_from_screen(x, y, size.0, size.1, &cam.proj(), &cam.view(), eye, None)?;
    Some((eye, d))
}

/// `host.pick` (poiHost.js pick): the nearest standing POI whose triangles the ray meets within `reach`, and the part
/// (its `key`) the hit mesh stands for (PoiStand keeps one mesh a part, in the document's order).
pub fn pick_stood<'a>(
    stood: impl Iterator<Item = (&'a str, &'a Value, &'a [dfo_render::scene::MeshData])>,
    o: V3,
    d: V3,
    reach: f64,
) -> Option<(String, Option<String>)> {
    nearest(stood, o, d, reach).map(|(_, id, key)| (id.to_owned(), key))
}

/// The nearest standing triangle a ray meets: its distance, its POI and its part's key.
fn nearest<'a>(
    stood: impl Iterator<Item = (&'a str, &'a Value, &'a [dfo_render::scene::MeshData])>,
    o: V3,
    d: V3,
    reach: f64,
) -> Option<(f64, &'a str, Option<String>)> {
    let mut best: Option<(f64, &str, Option<String>)> = None;
    for (id, doc, meshes) in stood {
        for (i, m) in meshes.iter().enumerate() {
            let at = |i: u32| {
                let p = &m.positions[i as usize * 3..i as usize * 3 + 3];
                let mm = &m.model;
                std::array::from_fn(|r| (mm[r] * p[0] + mm[4 + r] * p[1] + mm[8 + r] * p[2] + mm[12 + r]) as f64)
            };
            for t in m.indices.chunks_exact(3) {
                let Some(k) = ray_tri(o, d, at(t[0]), at(t[1]), at(t[2])) else { continue };
                if k <= reach && best.as_ref().is_none_or(|b| k < b.0) {
                    let key = doc.pointer(&format!("/parts/{i}/key")).and_then(Value::as_str).map(str::to_owned);
                    best = Some((k, id, key));
                }
            }
        }
    }
    best
}

/// The world the editor reads (poiEditorMount.js mountPoiEditor's host): the stood POIs' pick, a pixel's corner, the
/// drawn ground and the ground a ray meets, and the frame the camera drew. `f` runs with them.
pub fn with_world<R>(
    ground: Option<&crate::exterior::Ground>,
    stand: &crate::world::stream::poi::PoiStand,
    cam: &dfo_render::camera::Camera,
    screen: (f64, f64),
    f: impl FnOnce(&super::poi_editor::PoiWorld, &super::poi_editor::View) -> R,
) -> R {
    let height = |x: f64, z: f64| ground.and_then(|g| g.height_at(x, z));
    let origin = ground.map_or((0, 0), |g| g.origin());
    let size = dfo_terrain::TERRAIN_SIZE;
    let pick = |o, d, reach| pick_stood(stand.stood(), o, d, reach);
    // a pixel's corner is at ((x - ox) * size, -(y - oy) * size), the pixel running +x, +z from it
    let translation =
        |px: i64, py: i64| [(px - origin.0 as i64) as f64 * size, 0.0, (origin.1 as i64 - py) as f64 * size];
    let to_pixel = |p: V3| {
        let (fx, fz) = ((p[0] / size).floor(), (p[2] / size).floor());
        Some((origin.0 as i64 + fx as i64, origin.1 as i64 - fz as i64, p[0] - fx * size, p[2] - fz * size))
    };
    // poiEditorHost.js groundHit: the nearer of the drawn ground and a standing POI's triangles
    let hit = |o: V3, d: V3| {
        let reach = dfo_scene::poi::editor_eye::POI_PICK_REACH;
        let g = ground_hit(&height, o, d, reach);
        let m = nearest(stand.stood(), o, d, reach).map(|(k, ..)| [o[0] + d[0] * k, o[1] + d[1] * k, o[2] + d[2] * k]);
        let dist = |p: &V3| (p[0] - o[0]).powi(2) + (p[1] - o[1]).powi(2) + (p[2] - o[2]).powi(2);
        match (g, m) {
            (Some(g), Some(m)) => Some(if dist(&m) < dist(&g) { m } else { g }),
            (g, m) => g.or(m),
        }
    };
    // poiHost.js partOf(id, key).box: the standing part's mesh boxed in the world
    let part_box = |id: &str, key: &str| {
        let (_, doc, meshes) = stand.stood().find(|(i, ..)| *i == id)?;
        let i = doc["parts"].as_array()?.iter().position(|p| p["key"].as_str() == Some(key))?;
        mesh_box(meshes.get(i)?)
    };
    let w = super::poi_editor::PoiWorld {
        part_box: &part_box,
        pick: &pick,
        translation: &translation,
        surface_at: &height,
        scene_to_pixel: &to_pixel,
        ground_hit: &hit,
    };
    let v = super::poi_editor::View { eye: cam.eye.map(f64::from), fov_y: f64::from(cam.fov_y_rad), h: screen.1 };
    f(&w, &v)
}

/// The gizmo's lines on the screen (world.js drawLines): each segment projected through the frame's camera, one
/// behind the eye left out.
// shortcut: a segment half behind the eye is dropped, not clipped; upgrade if a handle near the eye goes missing.
pub fn gizmo_quads(
    lines: &[dfo_scene::poi::editor_eye::Line],
    cam: &dfo_render::camera::Camera,
    (w, h): (f64, f64),
) -> dfo_ui::Quads {
    let m = dfo_motor::movers::multiply(&cam.proj(), &cam.view());
    let at = |p: V3| {
        let c: [f64; 4] = std::array::from_fn(|r| {
            f64::from(m[r]) * p[0] + f64::from(m[4 + r]) * p[1] + f64::from(m[8 + r]) * p[2] + f64::from(m[12 + r])
        });
        (c[3] > 1e-6).then(|| ((c[0] / c[3] + 1.0) * w / 2.0, (1.0 - c[1] / c[3]) * h / 2.0))
    };
    let mut q = dfo_ui::Quads::new();
    for l in lines {
        if let (Some(a), Some(b)) = (at(l.a), at(l.b)) {
            dfo_ui_hud::kit::line(&mut q, a, b, 2.0, l.color.map(f64::from));
        }
    }
    q
}

/// The editor panel's own words for the host (ui/poi/poiEditorPanel.js -> poiEditorMount.js): its tools, the space and
/// the snap, undo and redo, and its two ways out. The rest pass on to the service.
pub fn claim_editor(
    poi: &mut PoiEditorHost,
    uv: &mut super::poi_uv::PoiUvHost,
    stand: &crate::world::stream::poi::PoiStand,
    intents: Vec<Intent>,
) -> Vec<Intent> {
    use super::poi_editor::Mode;
    intents
        .into_iter()
        .filter(|i| {
            let Intent::Ui(a) = i else { return true };
            if a.screen == "poiuv" && poi.on {
                return !uv.word(&a.verb, a.args.first().map(String::as_str));
            }
            if a.screen != "poieditor" || !poi.on {
                return true;
            }
            match (a.verb.as_str(), a.args.first().map(String::as_str)) {
                ("Tool", Some(t)) => poi.set_mode(match t {
                    "Select" => Mode::Select,
                    "Turn" => Mode::Turn,
                    "Size" => Mode::Size,
                    _ => Mode::Move,
                }),
                ("ToggleSpace", _) => poi.local = !poi.local,
                ("ToggleSnap", _) => poi.snap_on = !poi.snap_on,
                ("Undo", _) => drop(poi.edit.undo()),
                // the panel's New POI (placeNew): it stands where the next click is
                ("NewPoi", _) => poi.place_new("New POI"),
                // the inspector's Edit UVs on a material of the part held (poiUvPanel.js open)
                ("EditUvs", Some(n)) => {
                    let sel = poi.edit.selection();
                    let doc = sel.and_then(|s| poi.edit.doc_of(&s.id));
                    let key = sel.and_then(|s| s.part.as_deref());
                    let parts = doc.and_then(|d| d["parts"].as_array());
                    let part = parts.and_then(|ps| ps.iter().find(|p| p["key"].as_str() == key));
                    if let Some(p) = part {
                        let bytes = p["mesh"].as_str().and_then(|sha| stand.assets.get(sha));
                        let pic = |sha: &str| stand.assets.get(sha).and_then(super::poi_uv::png_size);
                        uv.open(p, n.parse().unwrap_or(0), bytes, &pic);
                    }
                }
                ("Redo", _) => drop(poi.edit.redo()),
                // shortcut: 'here' stands the eye where it is but the body stays put (no landing teleport yet);
                // upgrade with poiEditorMount.js exit's floorLanding once the app teleports the body.
                ("ExitBack" | "ExitHere", _) => poi.exit(),
                // `setEyeSpeed`: the speed field's value (m/s)
                ("EyeSpeed", Some(v)) => poi.set_speed(v.parse().unwrap_or(dfo_scene::poi::editor_eye::EYE_SPEED)),
                _ => return true,
            }
            false
        })
        .collect()
}

/// A mesh's vertices placed by its model, boxed `[x0, y0, z0, x1, y1, z1]`.
fn mesh_box(m: &dfo_render::scene::MeshData) -> Option<[f64; 6]> {
    let mm = &m.model;
    let mut b: Option<[f64; 6]> = None;
    for p in m.positions.chunks_exact(3) {
        let w: V3 = std::array::from_fn(|r| (mm[r] * p[0] + mm[4 + r] * p[1] + mm[8 + r] * p[2] + mm[12 + r]) as f64);
        b = Some(match b {
            None => [w[0], w[1], w[2], w[0], w[1], w[2]],
            Some(b) => std::array::from_fn(|i| if i < 3 { b[i].min(w[i]) } else { b[i].max(w[i - 3]) }),
        });
    }
    b
}

/// Möller-Trumbore: the ray's distance to a two-sided triangle.
fn ray_tri(o: V3, d: V3, a: V3, b: V3, c: V3) -> Option<f64> {
    let sub = |p: V3, q: V3| [p[0] - q[0], p[1] - q[1], p[2] - q[2]];
    let cross = |p: V3, q: V3| [p[1] * q[2] - p[2] * q[1], p[2] * q[0] - p[0] * q[2], p[0] * q[1] - p[1] * q[0]];
    let dot = |p: V3, q: V3| p[0] * q[0] + p[1] * q[1] + p[2] * q[2];
    let (e1, e2) = (sub(b, a), sub(c, a));
    let p = cross(d, e2);
    let det = dot(e1, p);
    if det.abs() < 1e-12 {
        return None;
    }
    let t = sub(o, a);
    let u = dot(t, p) / det;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = cross(t, e1);
    let v = dot(d, q) / det;
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let k = dot(e2, q) / det;
    (k > 0.0).then_some(k)
}

/// The ground a ray meets (poiEditorHost.js `groundHit`): stepped along the ray to `reach`, then halved to the
/// crossing. `height` the drawn ground's height at a scene point.
// shortcut: models are not met, only the ground; upgrade with a mesh cast when PoiStand's pick keeps parts.
pub fn ground_hit(height: &dyn Fn(f64, f64) -> Option<f64>, o: V3, d: V3, reach: f64) -> Option<V3> {
    let at = |k: f64| [o[0] + d[0] * k, o[1] + d[1] * k, o[2] + d[2] * k];
    let above = |k: f64| {
        let p = at(k);
        height(p[0], p[2]).map(|g| p[1] - g)
    };
    let step = 1.0;
    let mut k0 = 0.0;
    let mut k = step;
    while k <= reach {
        if above(k).is_some_and(|h| h <= 0.0) {
            let (mut lo, mut hi) = (k0, k);
            for _ in 0..24 {
                let mid = (lo + hi) / 2.0;
                if above(mid).is_some_and(|h| h <= 0.0) {
                    hi = mid;
                } else {
                    lo = mid;
                }
            }
            return Some(at(hi));
        }
        k0 = k;
        k += step;
    }
    None
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_ray_meets_a_triangle_and_the_ground() {
        let hit =
            super::ray_tri([0.0, 0.0, -5.0], [0.0, 0.0, 1.0], [-1.0, -1.0, 0.0], [1.0, -1.0, 0.0], [0.0, 1.0, 0.0]);
        assert!((hit.unwrap() - 5.0).abs() < 1e-9);
        let g = super::ground_hit(&|_, _| Some(0.0), [0.0, 10.0, 0.0], [0.0, -1.0, 0.0], 100.0).unwrap();
        assert!(g[1].abs() < 1e-3);
    }

    use super::*;
    use crate::hosts::combat::ask;

    fn line(tab: &str, t: &str) -> Intent {
        ask("chat", "Send", vec![tab.into(), t.into()])
    }

    #[test]
    fn tpa_asks_the_relay_and_dragon_says_its_line() {
        let (mut h, mut out) = (StaffHosts::default(), Out::default());
        let feed = StaffFeed { glyphs: vec!["dev".into()], ..Default::default() };
        let left =
            claim(&mut h, &feed, vec![line("local", "/tpa  someone"), line("local", "hi")], 0.0, false, &mut out);
        assert_eq!(left, vec![line("local", "hi")]);
        assert_eq!(out.intents, vec![ask("staff", "pull", vec!["someone".into()])]);
        let left = claim(&mut h, &feed, vec![line("local", "/tpa")], 0.0, false, &mut out);
        assert!(left.is_empty());
        assert_eq!(out.talk.last().map(String::as_str), Some("Usage: /tpa <player>."));
        claim(&mut h, &feed, vec![line("local", "/dragon")], 0.0, false, &mut out);
        assert!(out.talk.last().unwrap().starts_with("You mount"));
    }

    #[test]
    fn a_player_gets_the_courtesy_line_and_no_gate_hides_the_request_path() {
        let (mut h, mut out) = (StaffHosts::default(), Out::default());
        let feed = StaffFeed::default();
        claim(&mut h, &feed, vec![line("local", "/tpa x")], 0.0, false, &mut out);
        assert!(out.intents.is_empty());
        assert!(out.talk[0].starts_with("Only an admin"));
    }

    #[test]
    fn staff_tab_line_goes_to_the_staff_chat() {
        let (mut h, mut out) = (StaffHosts::default(), Out::default());
        let tab = dfo_ui_social::staff_hosts::STAFF_TAB;
        let left = claim(&mut h, &StaffFeed::default(), vec![line(tab, "hello")], 0.0, false, &mut out);
        assert!(left.is_empty());
    }

    #[test]
    fn shift_n_is_staffs_alone_and_poi_keys_wait_for_the_editor() {
        let (mut h, mut out, mut poi) = (StaffHosts::default(), Out::default(), PoiEditorHost::default());
        let feed = StaffFeed::default();
        assert!(!key(&mut h, &feed, &mut poi, "KeyN", None, (true, false, true, false), &mut out));
        assert!(!key(&mut h, &feed, &mut poi, "KeyW", None, (true, false, false, false), &mut out));
        assert!(!wheel(&mut poi, 1.0));
    }
}
