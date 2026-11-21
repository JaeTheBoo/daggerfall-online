//! The sea serpent's fight as this screen shows it (src/scenes/serpentHost.js `frame`, `bar`): the attack's sound as it
//! is begun and its spray and sound as it lands, the turn of the fight said once, and the boss bar's attack row. The
//! display rules are dfo-hosts `sea::serpent`; the fight (its body, blows, coil, venom and wrecks) is dfo-events'
//! serpent law and the relay's cell, whose word the online driver hands in as a [`SerpentWord`].
//!
//! CLIENT-DECIDES in the JS: the blows judged against my ship and feet, the coil's hold and the maelstrom's pull. Here
//! none is judged; the server's word decides them.
//! The cell's words come in through [`SerpentHost::heard`] (world.js `online.onSerpent`), folded by dfo-events'
//! link; [`word_of`] places the fold's state in the scene (world.js `toScene`). The landings' sprays are the sea's
//! splashes (navalHost.js `serpentFx` over dfo-hosts `naval_fx`), drawn by the world particles pass.
//! The body, the telegraphs, the maelstrom, the venom and the glob are the renderer's frame ([`SerpentHost::draw_frame`],
//! drawn by dfo-render `serpent_pass`).

use std::collections::BTreeMap;

use dfo_audio::cues::{Clip, Cue, Opts3d};
use dfo_events::serpent::brain::{attack_by_id, SERPENT_PHASE_NAMES};
use dfo_events::serpent::law::{serpent_boss_by_id, serpent_day_at, SERPENT_NATIVE_PER_M};
use dfo_events::serpent::link::{LinkWorld, SerpentLink};
use dfo_events::serpent::strike::{shape_meets, Boat};
use dfo_hosts::naval_fx::NavalFx;
use dfo_hosts::sea::serpent::{bar_attack, begun_cue, landed_cue, phase_line, BarAttack, Spray};
use dfo_render::particles_pass::{quad, ParticleBlend, ParticleEffect};
use serde_json::Value;

use super::{HostFrame, HostOut};

/// The cell's word of the fight (net/serpent/serpentLink.js `state`), scene points already placed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SerpentWord {
    pub day: f64,
    pub boss: String,
    /// The fight's turn (1..) and its name.
    pub phase: u32,
    pub phase_name: String,
    /// The attack in flight: its table id, its own number, when it lands (the fight's clock, ms) and where (scene x, z).
    pub attack: Option<(f64, f64, f64, [f64; 2])>,
    /// The head (scene x, z) and the sea's top.
    pub head: [f64; 2],
    pub sea_y: f64,
    /// Whether the attack is laid on my ship (its shape over her at the frame's clock, a coil on the ship it names).
    pub aimed: bool,
}

/// xorshift64*: the sprays' scatter only, never a game outcome.
struct Scatter(u64);

impl Scatter {
    fn next(&mut self) -> f64 {
        let x = &mut self.0;
        *x ^= *x >> 12;
        *x ^= *x << 25;
        *x ^= *x >> 27;
        (x.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// The sea's spray (navalEffects.js): its own random source, no wind on a splash.
type SeaFx = NavalFx<Box<dyn FnMut() -> f64>, fn() -> [f64; 3]>;

fn sea_fx() -> SeaFx {
    let mut r = Scatter(0x9E37_79B9_7F4A_7C15);
    NavalFx::new(Box::new(move || r.next()), || [0.0; 3])
}

/// world.js `toScene` for the serpent: a point of the site's frame (metres about its native point `site`) in the
/// scene whose origin is pixel `origin`'s corner.
pub fn site_to_scene(site: [f64; 2], x: f64, z: f64, origin: (i32, i32)) -> [f64; 2] {
    let native = [site[0] + x * SERPENT_NATIVE_PER_M, 0.0, site[1] + z * SERPENT_NATIVE_PER_M];
    let p = crate::world::online::camp_to_scene(native, origin);
    [p[0], p[2]]
}

/// The link's fold (`link.state()`) as the frame reads it: its points in the scene of `origin`, `sea_y` the sea's
/// top. None before the cell's first word and once the serpent is gone. `aimed` is the frame's ([`SerpentHost::frame`]).
pub fn word_of(s: &Value, origin: (i32, i32), sea_y: f64) -> Option<SerpentWord> {
    let num = |v: &Value, k: &str| v.get(k).and_then(Value::as_f64);
    let day = num(s, "day")?;
    if s.get("gone").is_some_and(|g| !g.is_null()) {
        return None;
    }
    let site = [num(s, "sx").unwrap_or(0.0), num(s, "sz").unwrap_or(0.0)];
    let scene = |x: f64, z: f64| site_to_scene(site, x, z, origin);
    let phase = num(s, "ph").unwrap_or(1.0).max(1.0) as u32;
    let atk = s.get("atk").filter(|a| a.is_object());
    let head = atk.map(|a| scene(num(a, "x").unwrap_or(0.0), num(a, "z").unwrap_or(0.0)));
    let attack = atk.and_then(|a| {
        let tg = a.get("tg").and_then(|t| t.get(0)).and_then(Value::as_array);
        let target = match tg.map(|t| t.iter().map(Value::as_f64).collect::<Vec<_>>()).as_deref() {
            Some([Some(x), Some(z), ..]) => scene(*x, *z),
            _ => head?,
        };
        Some((num(a, "a")?, num(a, "i")?, num(a, "at")?, target))
    });
    Some(SerpentWord {
        day,
        boss: serpent_boss_by_id(s.get("boss").and_then(Value::as_str).unwrap_or("")).name.to_owned(),
        phase,
        phase_name: SERPENT_PHASE_NAMES.get(phase as usize - 1).copied().unwrap_or("").to_owned(),
        attack,
        head: head.unwrap_or_default(),
        sea_y,
        aimed: false,
    })
}

/// The link's world: the day's site and the HUD its refusals are said on.
struct Says<'a>(Option<(f64, f64, f64)>, &'a mut Vec<String>);

impl LinkWorld for Says<'_> {
    fn site(&self) -> Option<(f64, f64, f64)> {
        self.0
    }
    fn say(&mut self, line: String) {
        self.1.push(line);
    }
}

pub struct SerpentHost {
    /// The cell's words folded (serpentLink.js).
    pub link: SerpentLink,
    /// The fold placed for this frame, None while no serpent swims.
    pub word: Option<SerpentWord>,
    /// Each attack's first sight (the fight's clock), by its number.
    seen: BTreeMap<u64, f64>,
    landed: Vec<u64>,
    said_phase: Option<(f64, u32)>,
    /// This frame's sprays on the sea, handed to `fx`.
    pub sprays: Vec<(Spray, [f64; 3])>,
    fx: SeaFx,
    scatter: Scatter,
    /// The scene this frame's fold was placed in (its origin pixel and the sea's top), and the venom on the water.
    placed: Option<((i32, i32), f64)>,
    pools: Vec<dfo_events::serpent::strike::Pool>,
    /// My account (world.js `_accountSerpents.me()`, the relay's fighter key): an attack it names is mine.
    pub me: Option<String>,
    /// My ship (serpentHost.js `myShip`: her helm, heading and half sizes in the site's frame), None with none.
    // shortcut: nothing sets it: my own boat is Come Sail Away's runtime (navalHost.js serpentBoat), not in dfo-app.
    pub ship: Option<Boat>,
}

/// The fold's attack in flight as the strike law reads it (`a`, `at`, `x`, `z`, `yw`, `tg`), in the site's frame.
fn atk_of(s: &Value) -> Option<dfo_events::serpent::strike::Atk> {
    let a = s.get("atk").filter(|a| a.is_object())?;
    let n = |k: &str| a.get(k).and_then(Value::as_f64);
    let tg = (a.get("tg").and_then(Value::as_array).into_iter().flatten())
        .filter_map(|p| Some([p.get(0)?.as_f64()?, p.get(1)?.as_f64()?]))
        .collect();
    Some(dfo_events::serpent::strike::Atk {
        a: n("a")?,
        at: n("at")?,
        x: n("x")?,
        z: n("z")?,
        yw: n("yw").unwrap_or(0.0),
        tg,
    })
}

/// serpentBody.js `bodyAt`'s input from the fold: its legs, its modes and its coil.
fn body_of(s: &Value) -> dfo_events::serpent::body::Body {
    use dfo_events::serpent::body::{Body, Coil, Leg, Mode};
    let n = |v: &Value, k: &str| v.get(k).and_then(Value::as_f64);
    let list = |k: &str| s.get(k).and_then(Value::as_array).cloned().unwrap_or_default();
    let legs = (list("legs").iter())
        .filter_map(|l| {
            Some(Leg {
                k: n(l, "k").unwrap_or(0.0),
                at: n(l, "at")?,
                x: n(l, "x")?,
                z: n(l, "z")?,
                yw: n(l, "yw").unwrap_or(0.0),
                v: n(l, "v").unwrap_or(0.0),
                r: n(l, "r").unwrap_or(0.0),
                sd: n(l, "sd").unwrap_or(0.0),
                j: l.get("j").is_some_and(|j| j.as_bool() == Some(true) || j.as_f64().is_some_and(|v| v != 0.0)),
            })
        })
        .collect();
    let modes = list("modes").iter().filter_map(|m| Some(Mode { at: n(m, "at")?, m: n(m, "m")? })).collect();
    let coil = s.get("coil").filter(|c| c.is_object()).and_then(|c| {
        Some(Coil {
            x: n(c, "x")?,
            z: n(c, "z")?,
            th: n(c, "th").unwrap_or(0.0),
            at: n(c, "at")?,
            off: n(c, "off"),
            w: n(c, "w"),
        })
    });
    Body { legs, modes, coil }
}

impl Default for SerpentHost {
    fn default() -> Self {
        SerpentHost {
            link: SerpentLink::new(),
            word: None,
            seen: BTreeMap::new(),
            landed: Vec::new(),
            said_phase: None,
            sprays: Vec::new(),
            fx: sea_fx(),
            scatter: Scatter(0xD1B5_4A32_D192_ED03),
            placed: None,
            pools: Vec::new(),
            me: None,
            ship: None,
        }
    }
}

fn play(c: dfo_hosts::sea::serpent::Cue) -> Cue {
    Cue::Play3d { clip: Clip::Key(format!("serpent:{}", c.sound)), pos: c.at, volume: c.vol, opts: Opts3d::default() }
}

impl SerpentHost {
    /// world.js `online.onSerpent`: a cell's word of the fight at the shared clock `now` (ms); a wreck's word is the
    /// naval host's (not in the app). The day's site is the hub's told one (serpentSite.js `worldSerpentSite` on a
    /// game that does not stand the world's lanes whole).
    // shortcut: the lanes' own site (findSerpentSite over every lane) needs the world's packet lanes, not in the app.
    pub fn heard(&mut self, w: &Value, now: f64, out: &mut HostOut) {
        if w.get("k").and_then(Value::as_str) == Some("bd") {
            return;
        }
        let day = serpent_day_at(now);
        let site = self.link.told_at(day).map(|t| (day, t.sx, t.sz));
        self.link.word(w, now, &mut Says(site, &mut out.says));
    }

    /// The fold placed in this frame's scene: `origin` the scene's origin pixel and `sea` the sea's top, None off
    /// the sea's world.
    pub fn place(&mut self, origin: Option<(i32, i32)>, sea: Option<f32>) {
        self.word = origin.zip(sea).and_then(|(o, y)| word_of(self.link.state(), o, f64::from(y)));
        self.placed = origin.zip(sea).map(|(o, y)| (o, f64::from(y))).filter(|_| self.word.is_some());
    }

    /// navalHost.js `serpentFx`: a landing's splashes, scattered by its kind and scale.
    fn spray(&mut self, s: Spray, p: [f64; 3]) {
        let (n, r, big) = match s.kind {
            "breach" => (5, 14.0, true),
            "lash" => (4, 24.0, true),
            "wake" | "venom" | "roar" => (1, 4.0, s.kind == "roar"),
            _ => return,
        };
        for _ in 0..n {
            let dx = (self.scatter.next() - 0.5) * r * s.scale;
            let dz = (self.scatter.next() - 0.5) * r * s.scale;
            self.fx.splash([p[0] + dx, p[1], p[2] + dz], big, 1.0);
        }
    }

    /// The sea's spray as the world particles pass takes it: one effect a blend.
    pub fn particles(&self) -> Vec<ParticleEffect> {
        let mut over = ParticleEffect { verts: Vec::new(), blend: ParticleBlend::Over, alpha_cut: 0.0 };
        let mut added = ParticleEffect { verts: Vec::new(), blend: ParticleBlend::Added, alpha_cut: 0.0 };
        for d in self.fx.draw_list() {
            let c = d.color.map(|v| v as f32);
            let q = quad(d.pos.map(|v| v as f32), c, d.size as f32);
            if d.add { &mut added } else { &mut over }.verts.extend(q);
        }
        [over, added].into_iter().filter(|e| !e.verts.is_empty()).collect()
    }

    /// The attack in flight names my account (`a.s === mine()`).
    fn mine_attack(&self) -> bool {
        let s = self.link.state().pointer("/atk/s").and_then(Value::as_str);
        s.is_some_and(|s| !s.is_empty() && self.me.as_deref() == Some(s))
    }

    /// `bar()`'s `aimed` at `t`: the attack's shape over my ship (the ram's lane laid whole, so a ship anywhere down
    /// its run), a coil's ring on the ship it names; never with no ship of mine.
    fn aimed_at(&self, t: f64) -> bool {
        let (Some(ship), Some(k)) = (self.ship.as_ref(), atk_of(self.link.state())) else { return false };
        let Some(a) = attack_by_id(k.a) else { return false };
        match a.key {
            "coil" => self.mine_attack(),
            "ram" => shape_meets(&k, ship, k.at + a.active),
            _ => shape_meets(&k, ship, t.max(k.at)),
        }
    }

    /// `frame()` at the fight's clock (the shared clock).
    pub fn frame(&mut self, f: &HostFrame, out: &mut HostOut) {
        self.sprays.clear();
        self.fx.step(f.dt);
        let aimed = self.aimed_at(f.wall_ms);
        if let Some(w) = self.word.as_mut() {
            w.aimed = aimed;
        }
        let Some(w) = &self.word else {
            self.seen.clear();
            self.landed.clear();
            self.pools.clear();
            return;
        };
        let t = f.wall_ms;
        if w.phase > 1 && self.said_phase != Some((w.day, w.phase)) {
            self.said_phase = Some((w.day, w.phase));
            out.says.push(phase_line(&w.boss, &w.phase_name));
        }
        let Some((id, n, at, target)) = w.attack else { return };
        let Some(a) = attack_by_id(id) else { return };
        let k = n as u64;
        if let std::collections::btree_map::Entry::Vacant(e) = self.seen.entry(k) {
            e.insert(t);
            out.cues.extend(begun_cue(a, w.head, target, w.sea_y).map(play));
        }
        if t >= at && !self.landed.contains(&k) {
            self.landed.push(k);
            let p = [target[0], w.sea_y, target[1]];
            // its venom lies on the water (serpentHost.js `pools`)
            if a.key == "spit" {
                let pool = atk_of(self.link.state()).as_ref().and_then(dfo_events::serpent::strike::pool_of);
                self.pools.extend(pool);
            }
            let (spray, cue) = landed_cue(a, p);
            self.sprays.extend(spray.map(|s| (s, p)));
            out.cues.extend(cue.map(play));
        }
        for (s, p) in self.sprays.clone() {
            self.spray(s, p);
        }
        // the fight's last attacks remembered, no more
        while self.seen.len() > 16 {
            self.seen.pop_first();
        }
        if self.landed.len() > 16 {
            self.landed.remove(0);
        }
    }

    /// serpentHost.js `drawFrame` at `t` (the fight's clock): the body over the sea, the attack's shape as it winds up
    /// (or the maelstrom's waters as they gather), the maelstrom, the glob in flight and the venom; None while no
    /// serpent swims here.
    // shortcut: the body is gone with the cell's `gone` word rather than diving SERPENT_DIVE_MS (word_of drops the
    // fold at once).
    pub fn draw_frame(&self, t: f64) -> Option<dfo_render::serpent_pass::SerpentFrame> {
        use dfo_events::serpent::brain::MAEL_R;
        use dfo_events::serpent::law::SERPENT_DIVE_MS;
        use dfo_render::serpent_pass::{Mael, SerpentFrame, SpinePoint, Tele};
        let (origin, sea_y) = self.placed?;
        let s = self.link.state();
        let num = |v: &Value, k: &str| v.get(k).and_then(Value::as_f64);
        let fell = s.get("fell").filter(|f| f.is_object()).and_then(|f| num(f, "at"));
        if fell.is_some_and(|at| t > at + SERPENT_DIVE_MS) {
            return None;
        }
        let site = [num(s, "sx").unwrap_or(0.0), num(s, "sz").unwrap_or(0.0)];
        let scene = |x: f64, z: f64| site_to_scene(site, x, z, origin);
        let points = (dfo_events::serpent::body::body_at(&body_of(s), t).into_iter())
            .map(|q| {
                let [x, z] = scene(q.x, q.z);
                SpinePoint { p: [x, sea_y + q.y, z], r: q.r }
            })
            .collect();
        let atk = atk_of(s);
        let a = atk.as_ref().and_then(|k| attack_by_id(k.a).map(|a| (k, a)));
        let mut tele = Vec::new();
        let at_scene = |p: Option<&[f64; 2]>| p.map(|p| scene(p[0], p[1]));
        if let Some((k, a)) = a {
            let n = s.pointer("/atk/i").and_then(Value::as_f64).unwrap_or(0.0) as u64;
            let from = self.seen.get(&n).copied().unwrap_or(k.at - a.windup);
            let wind = ((t - from) / (k.at - from).max(1.0)).clamp(0.0, 1.0);
            let mael_forming = a.key == "mael" && t < k.at && s.get("mael").is_none_or(Value::is_null);
            if a.shape != "none" && t <= k.at + a.active.max(400.0) {
                tele.push(Tele {
                    shape: a.shape.into(),
                    key: a.key.into(),
                    c: at_scene(k.tg.first()).unwrap_or_else(|| scene(k.x, k.z)),
                    e: at_scene(k.tg.get(1)),
                    r: a.r.unwrap_or(0.0),
                    r0: a.r0.unwrap_or(0.0),
                    r1: a.r1.unwrap_or(0.0),
                    width: a.width.unwrap_or(0.0),
                    arc: a.arc.unwrap_or(0.0),
                    yw: k.yw,
                    k: wind,
                    landed: t >= k.at,
                    mine: self.mine_attack(),
                });
            } else if mael_forming {
                // the maelstrom's waters laid on the sea as it winds up, its eye where its word says it forms
                let c = at_scene(k.tg.first()).unwrap_or_else(|| scene(0.0, 0.0));
                tele.push(Tele { shape: "disc".into(), key: a.key.into(), c, r: MAEL_R, k: wind, ..Tele::default() });
            }
        }
        let gone = s.get("gone").is_some_and(|g| !g.is_null());
        let mael = s.get("mael").filter(|m| m.is_object() && !gone).map(|m| Mael {
            c: scene(num(m, "x").unwrap_or(0.0), num(m, "z").unwrap_or(0.0)),
            r: MAEL_R,
            at: num(m, "at").unwrap_or(t),
            fade: fell.map_or(1.0, |at| (1.0 - (t - at) / SERPENT_DIVE_MS).max(0.0)),
        });
        let glob = atk.as_ref().and_then(|k| dfo_events::serpent::strike::glob_at(k, t, 14.0)).map(|g| {
            let [x, z] = scene(g[0], g[2]);
            [x, sea_y + g[1], z]
        });
        let venom = (self.pools.iter().filter(|q| t < q.until))
            .map(|q| (scene(q.x, q.z), q.r, ((q.until - t) / 2000.0).min(1.0)))
            .collect();
        Some(SerpentFrame {
            t,
            sea_y,
            points,
            tele,
            mael,
            glob,
            venom,
            stunned: num(s, "su").is_some_and(|su| t < su),
            dying: fell.is_some(),
        })
    }

    /// `bar().atk`: the attack row of the boss bar at `t`.
    pub fn bar_attack(&self, t: f64) -> Option<BarAttack> {
        let w = self.word.as_ref()?;
        let (id, n, at, _) = w.attack?;
        bar_attack(attack_by_id(id)?, at, self.seen.get(&(n as u64)).copied(), t, w.aimed)
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::frame_at;
    use super::*;

    #[test]
    fn an_attack_sounds_once_begun_and_once_landed_and_a_turn_is_said_once() {
        let mut h = SerpentHost::default();
        let mut out = HostOut::default();
        let breach = dfo_events::serpent::brain::SERPENT_ATTACK_BY_ID.iter().position(|a| a.key == "breach").unwrap();
        h.word = Some(SerpentWord {
            day: 3.0,
            boss: "Sethrakul".into(),
            phase: 2,
            phase_name: "Wrath".into(),
            attack: Some((breach as f64, 7.0, 5000.0, [10.0, 20.0])),
            head: [0.0, 0.0],
            sea_y: 1.0,
            aimed: false,
        });
        h.frame(&frame_at(1000.0), &mut out);
        h.frame(&frame_at(2000.0), &mut out);
        assert_eq!(out.says, vec![phase_line("Sethrakul", "Wrath")]);
        assert_eq!(out.cues.len(), 1, "the bubbles once");
        assert!(h.bar_attack(2000.0).is_some_and(|b| !b.aimed && b.t > 0.0), "no ship of mine");
        h.frame(&frame_at(5000.0), &mut out);
        h.frame(&frame_at(5100.0), &mut out);
        assert_eq!(out.cues.len(), 2, "the breach's landing once");
    }

    #[test]
    fn the_cells_words_fold_into_a_placed_word_and_a_landing_sprays_the_sea() {
        let mut h = SerpentHost::default();
        let mut out = HostOut::default();
        let breach = dfo_events::serpent::brain::SERPENT_ATTACK_BY_ID.iter().position(|a| a.key == "breach").unwrap();
        let day = serpent_day_at(100.0);
        let told = serde_json::json!({ "k": "at", "d": day, "sx": 8000, "sz": 4000, "pl": "the Abecean" });
        h.heard(&told, 100.0, &mut out);
        let st = serde_json::json!({ "k": "st", "d": day, "b": "", "sx": 8000, "sz": 4000, "ph": 2, "h": 9, "m": 9 });
        h.heard(&st, 100.0, &mut out);
        let atk = serde_json::json!({ "k": "atk", "sx": 8000, "sz": 4000, "i": 3, "a": breach, "at": 1500, "x": 1, "z": 2, "tg": [[3, 4]] });
        h.heard(&atk, 200.0, &mut out);
        // past the Bay as well as on it: a site point lands where its native point does
        for origin in [(207, 213), (1210, -40)] {
            let (cx, cz) = dfo_terrain::stream::map_pixel_to_world_coords(origin.0, origin.1);
            let ratio = dfo_terrain::stream::SCENE_MAP_RATIO;
            let p = site_to_scene([8000.0, 4000.0], 3.0, 4.0, origin);
            assert_eq!(
                p,
                [
                    (8000.0 + 3.0 * SERPENT_NATIVE_PER_M - cx) / ratio,
                    (4000.0 + 4.0 * SERPENT_NATIVE_PER_M - cz) / ratio
                ]
            );
        }
        h.place(Some((207, 213)), Some(1.0));
        let w = h.word.clone().expect("a serpent swims");
        assert_eq!((w.day, w.phase, w.phase_name.as_str()), (day, 2, "The Coil"));
        let (id, n, at, target) = w.attack.expect("an attack in flight");
        assert_eq!((id, n, at), (breach as f64, 3.0, 1500.0));
        assert_eq!(target, site_to_scene([8000.0, 4000.0], 3.0, 4.0, (207, 213)));
        assert!(h.particles().is_empty());
        h.frame(&frame_at(1000.0), &mut out);
        h.frame(&frame_at(1600.0), &mut out);
        assert!(!h.particles().is_empty(), "the breach's splashes on the sea");
        h.place(None, Some(1.0));
        assert!(h.word.is_none(), "off the world's ground");
    }

    #[test]
    fn the_renderers_frame_lays_the_body_the_attack_and_the_venom_in_the_scene() {
        use dfo_events::serpent::brain::SERPENT_ATTACK_BY_ID;
        let mut h = SerpentHost::default();
        let mut out = HostOut::default();
        assert!(h.draw_frame(0.0).is_none(), "no serpent");
        let spit = SERPENT_ATTACK_BY_ID.iter().position(|a| a.key == "spit").unwrap();
        let day = serpent_day_at(100.0);
        let told = serde_json::json!({ "k": "at", "d": day, "sx": 8000, "sz": 4000, "pl": "the Abecean" });
        h.heard(&told, 100.0, &mut out);
        let legs = serde_json::json!([{ "k": 0, "at": 0, "x": 0, "z": 0, "yw": 0, "v": 4 }]);
        let st = serde_json::json!({ "k": "st", "d": day, "b": "", "sx": 8000, "sz": 4000, "ph": 1, "h": 9, "m": 9, "legs": legs });
        h.heard(&st, 100.0, &mut out);
        let atk = serde_json::json!({ "k": "atk", "sx": 8000, "sz": 4000, "i": 4, "a": spit, "at": 3000, "x": 0, "z": 0, "tg": [[30, 40]] });
        h.heard(&atk, 200.0, &mut out);
        h.place(Some((207, 213)), Some(1.0));
        h.frame(&frame_at(2500.0), &mut out);
        let f = h.draw_frame(2500.0).expect("a serpent swims");
        assert_eq!(f.points.len(), dfo_events::serpent::body::SEG_N + 1);
        assert_eq!(f.tele.len(), 1);
        assert_eq!(f.tele[0].key, "spit");
        assert_eq!(f.tele[0].c, site_to_scene([8000.0, 4000.0], 30.0, 40.0, (207, 213)));
        assert!(f.glob.is_some(), "the glob in flight before it lands");
        h.frame(&frame_at(3100.0), &mut out);
        let f = h.draw_frame(3100.0).expect("a serpent swims");
        assert_eq!(f.venom.len(), 1, "its venom on the water once it landed");
        assert!(!dfo_render::serpent_pass::body_mesh(&f, 7.0).is_empty());
    }

    #[test]
    fn an_attack_is_aimed_at_my_ship_under_its_shape_and_mine_when_it_names_me() {
        use dfo_events::serpent::brain::SERPENT_ATTACK_BY_ID;
        let mut h = SerpentHost::default();
        let mut out = HostOut::default();
        let breach = SERPENT_ATTACK_BY_ID.iter().position(|a| a.key == "breach").unwrap();
        let day = serpent_day_at(100.0);
        let told = serde_json::json!({ "k": "at", "d": day, "sx": 8000, "sz": 4000, "pl": "the Abecean" });
        h.heard(&told, 100.0, &mut out);
        let st = serde_json::json!({ "k": "st", "d": day, "b": "", "sx": 8000, "sz": 4000, "ph": 1, "h": 9, "m": 9 });
        h.heard(&st, 100.0, &mut out);
        let atk = serde_json::json!({ "k": "atk", "sx": 8000, "sz": 4000, "i": 5, "a": breach, "at": 3000, "x": 0,
            "z": 0, "tg": [[3, 4]], "s": "acct-1" });
        h.heard(&atk, 200.0, &mut out);
        h.place(Some((207, 213)), Some(1.0));
        h.frame(&frame_at(1000.0), &mut out);
        assert!(h.bar_attack(1000.0).is_some_and(|b| !b.aimed), "no ship of mine");
        h.ship = Some(Boat { x: 3.0, z: 4.0, yw: 0.0, hl: 10.0, hw: 3.0 });
        h.frame(&frame_at(1100.0), &mut out);
        assert!(h.bar_attack(1100.0).is_some_and(|b| b.aimed), "her helm under the maw");
        h.ship = Some(Boat { x: 3000.0, z: 4000.0, yw: 0.0, hl: 10.0, hw: 3.0 });
        h.frame(&frame_at(1200.0), &mut out);
        assert!(h.bar_attack(1200.0).is_some_and(|b| !b.aimed), "far off its shape");
        assert!(!h.draw_frame(1200.0).expect("a serpent swims").tele[0].mine);
        h.me = Some("acct-1".into());
        assert!(h.draw_frame(1200.0).expect("a serpent swims").tele[0].mine, "the attack names my account");
    }
}
