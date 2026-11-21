//! `src/net/remotePlayers.js` RemotePlayers on the page: the other players of my relay room, drawn where the relay's
//! play-out shows them (`peer.play.shown`, smoothed with the JS's own buffer in dfo-net `smooth::Play`).
//! - The 'Other players' card's sprite side (the JS default): each peer stands as its class's enemy sprite
//!   (`classMobileType`), a beast as the Werewolf or Wereboar, puppeted off its pose through the mobiles' path
//!   (crate::sprites): `mv` walks it, a change of `an` swings it.
//! - The doll side (the card's sprite side off, or a peer with no look yet): its rows go to crate::sprites's dolls,
//!   each look's paper doll dressed with the game server's kit (gsWearHost.js `dressedLook`, `GsDisplay::dressed`).
//! - The names over them (`namePoints`): a head within NAME_RANGE, projected, sized by its depth (`nameScaleFor`).

use std::collections::HashMap;

use dfo_audio::cues::Cue;
use dfo_hosts::foes::conceal::{peer_draw, Draw};
use dfo_intent::{Mobile, MobileAnim, MobileKind};
use dfo_render::FlatBlend;
use dfo_sysa::footsteps::FootstepMachine;
use dfo_ui_social::names::NamePoint;
use serde_json::Value;

pub mod gather_sounds;
#[cfg(test)]
mod local;

/// `PEER_HEIGHT`: a doll stands the player's capsule tall (its name over it).
pub const PEER_HEIGHT: f64 = 1.8;
/// `NAME_RANGE`: a name past this many metres (on the ground) is not drawn.
pub const NAME_RANGE: f64 = 60.0;
/// `NAME_SCALE_REF`, `NAME_SCALE_MIN`, `NAME_SCALE_MAX`: the size law's reference depth and bounds.
pub const NAME_SCALE_REF: f64 = 18.0;
pub const NAME_SCALE_MIN: f64 = 0.55;
pub const NAME_SCALE_MAX: f64 = 1.5;
/// DFU's Thief class-enemy, `classMobileType`'s answer for a class it does not know.
const THIEF_MOBILE_TYPE: u16 = 138;
/// MobileTypes' Werewolf and Wereboar: a peer in beast form is the beast.
const WEREWOLF: u16 = 9;
const WEREBOAR: u16 = 14;
/// A peer's mobile id carries this bit: the server's foes never do.
const PEER_ID_BIT: u64 = 1 << 63;
/// `POSE_RIDE.Dragon`.
const RIDE_DRAGON: u8 = 3;
/// `LOOK_GLOW_SLOTS`: the hands a weapon's glow rides the look from (RightHand, LeftHand).
const GLOW_SLOTS: [usize; 2] = [19, 21];
use dfo_sysa::cape_shown::CAPE_SLOTS;

/// `classMobileType(name)`: a career's class-enemy MobileType (128 Mage .. 145 Knight); Thief for no class or one
/// this build does not know.
pub fn class_mobile_type(class: Option<&str>) -> u16 {
    let t = class.filter(|c| !c.is_empty()).map_or(-1, dfo_realm::dex::enums::mobile_type);
    if (128..=145).contains(&t) {
        t as u16
    } else {
        THIEF_MOBILE_TYPE
    }
}

/// `nameScaleFor(depth)`: REF / depth, clamped; a point on the lens is as near as a point can be.
pub fn name_scale_for(depth: f64) -> f64 {
    if !depth.is_finite() || depth <= 0.0 {
        return NAME_SCALE_MAX;
    }
    (NAME_SCALE_REF / depth).clamp(NAME_SCALE_MIN, NAME_SCALE_MAX)
}

/// `NAME_REF_FOCAL`: the reference lens's focal term (a 60 degree vertical field), where the name is drawn at scale 1.
pub fn name_ref_focal() -> f64 {
    1.0 / (std::f64::consts::FRAC_PI_3 / 2.0).tan()
}

/// `nameLensScale(proj)` off the camera's vertical field (`proj[5]` is its focal term): a wide lens shrinks the name
/// as it shrank the body.
pub fn name_lens_scale(fov_y: f64) -> f64 {
    let f = 1.0 / (fov_y / 2.0).tan();
    if !f.is_finite() || f <= 0.0 {
        return 1.0;
    }
    f / name_ref_focal()
}

/// `NAME_SIGHT_SKIN`: a head this close to the eye is behind nothing.
pub const NAME_SIGHT_SKIN: f64 = 0.2;

/// `sightBlockedBy(collider, eye, head)`: a wall on the line from the eye to the head, short of it by the skin.
/// `raycast(origin, dir, max)` is the collider's (Infinity for no hit).
pub fn sight_blocked_by(raycast: &dyn Fn([f64; 3], [f64; 3], f64) -> f64, eye: [f64; 3], head: [f64; 3]) -> bool {
    let d3 = [head[0] - eye[0], head[1] - eye[1], head[2] - eye[2]];
    let d = (d3[0] * d3[0] + d3[1] * d3[1] + d3[2] * d3[2]).sqrt();
    let reach = d - NAME_SIGHT_SKIN;
    if reach.is_nan() || reach <= 0.0 {
        return false;
    }
    let hit = raycast(eye, d3.map(|v| v / d), reach);
    hit.is_finite() && hit < reach
}

/// `POSE_RIDE.Dragon`: a person (never a beast) riding their dragon.
fn rides_dragon(r: &PeerRow) -> bool {
    r.beast == 0 && r.rd == RIDE_DRAGON
}

/// Whether a mobile id is a peer's (the server's foes never carry PEER_ID_BIT).
pub fn is_peer_mobile(id: u64) -> bool {
    id & PEER_ID_BIT != 0
}

/// The mobile id a peer stands under in the mobiles' path (FNV-1a of its relay id, the peer bit set).
pub fn mobile_id(peer: &str) -> u64 {
    let h = peer.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3));
    h | PEER_ID_BIT
}

/// One peer as this frame draws it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PeerRow {
    pub id: String,
    pub name: String,
    /// Its feet in the scene.
    pub feet: [f64; 3],
    pub yaw: f64,
    pub moving: bool,
    /// The pose's swing counter (`an`).
    pub an: i64,
    /// `wb`: 1 werewolf, 2 wereboar, 0 a person.
    pub beast: u8,
    /// `cv`: the pose's concealment bits (1 invisible, 2 blending, 4 a shade).
    pub cv: u32,
    /// `rd`: what it rides (POSE_RIDE: 0 on foot, 1 a horse, 2 a cart, 3 its dragon).
    pub rd: u8,
    /// `fk`: the ground kind under its feet (its footsteps' clip set); `lh` it swings the left hand; `wd` its weapon is
    /// drawn.
    pub fk: usize,
    pub lh: bool,
    pub wd: bool,
    /// `ga`, `gb`, `gm`: its gathering act, beat and net's throw (PEER-ACTS).
    pub gather: gather_sounds::GatherPose,
    /// Its look, dressed with the server's kit; Null before an introduction says it.
    pub look: Value,
    /// Renown (`lv`) and guild tag (`gt`), the relay's stamps.
    pub renown: Option<u32>,
    pub guild_tag: Option<String>,
}

/// The peers of the relay with a shown pose, as rows. `dressed` is GsDisplay::dressed (the looks worn, by relay id);
/// a peer missing from it takes its own look. `origin` is the open air's scene origin pixel (a cell room's pose is
/// the wire's native frame, world.js onlineToScene); None indoors, where the pose is the scene's.
pub fn peer_rows<'a>(
    peers: impl Iterator<Item = &'a dfo_net::relay::Peer>,
    dressed: &[(String, Value)],
    origin: Option<(i32, i32)>,
) -> Vec<PeerRow> {
    peers
        .filter_map(|p| {
            let s = &p.play.shown;
            let n = |k: &str| s.get(k).and_then(Value::as_f64);
            let at = [n("x")?, n("y")?, n("z")?];
            let look = dressed.iter().find(|(id, _)| *id == p.id).map_or_else(|| p.look.clone(), |(_, l)| l.clone());
            Some(PeerRow {
                id: p.id.clone(),
                name: p.name.as_str().unwrap_or("").to_owned(),
                feet: origin.map_or(at, |o| crate::world::online::camp_to_scene(at, o)),
                yaw: n("yaw").unwrap_or(0.0),
                moving: dfo_netrest::peer::climb::peer_moving(Some(s)),
                an: n("an").unwrap_or(0.0) as i64,
                beast: n("wb").map_or(0, |b| b as u8),
                cv: n("cv").map_or(0, |c| c as u32),
                rd: n("rd").map_or(0, |r| r as u8),
                fk: n("fk").map_or(0, |k| k as usize),
                lh: n("lh").is_some_and(|v| v != 0.0),
                wd: n("wd").is_some_and(|v| v != 0.0),
                gather: gather_sounds::GatherPose {
                    ga: n("ga").map_or(0, |v| v as i32),
                    gb: n("gb").map_or(0, |v| v as i32),
                    gm: n("gm").map_or(0, |v| v as i32),
                },
                look,
                renown: p.lv.as_f64().filter(|v| *v >= 0.0).map(|v| v as u32),
                guild_tag: p.gt.as_str().map(str::to_owned),
            })
        })
        .collect()
}

/// `composeLook(entity)` for the relay hello: the realm row's race, gender and face, the save's class, `hc` while my
/// capes are hidden, and each worn piece (an `equipSlot`, in slot order) with the doll's fields (`LOOK_ITEM_FIELDS`),
/// a hand's weapon's `glow` and the look it wears over its own (`ap`), each left out when none.
pub fn compose_look(summary: &Value, save: &Value, capes_shown: bool) -> Value {
    const FIELDS: [&str; 6] = ["templateIndex", "group", "material", "dye", "variant", "equipSlot"];
    let slot = |it: &Value| it["equipSlot"].as_f64().map(|s| s as usize);
    // the equip table as the body is drawn (drawnEquipTable): a hidden cloak is left out, so a peer draws none
    let hidden = |s: usize| !capes_shown && CAPE_SLOTS.contains(&s);
    let mut worn: Vec<&Value> =
        save["items"].as_array().into_iter().flatten().filter(|it| slot(it).is_some_and(|s| !hidden(s))).collect();
    worn.sort_by_key(|it| slot(it));
    let item = |it: &&Value| {
        let mut o: serde_json::Map<String, Value> =
            FIELDS.iter().filter(|k| !it[**k].is_null()).map(|k| ((*k).to_owned(), it[*k].clone())).collect();
        if it["group"] == "Weapons" && slot(it).is_some_and(|s| GLOW_SLOTS.contains(&s)) {
            if let Some(g) = look_glow(it) {
                o.insert("glow".into(), Value::String(g));
            }
        }
        if let Some(a) = dfo_sysa::appearances::appearance_of(it) {
            o.insert("ap".into(), serde_json::json!([a.t, a.m, a.v]));
        }
        Value::Object(o)
    };
    let mut look = serde_json::json!({
        "race": summary["race"].as_str().unwrap_or("Breton"),
        "gender": if summary["gender"] == "female" { "female" } else { "male" },
        "faceIndex": summary["face"].as_i64().unwrap_or(0),
    });
    if let Some(c) = career_name(save) {
        look["class"] = Value::String(c);
    }
    if !capes_shown {
        look["hc"] = 1.into();
    }
    look["items"] = Value::Array(worn.iter().map(item).collect());
    look
}

/// `careerName(entity)`: a custom class's own name, else the stock career at `careerIndex`; None for neither (the
/// look then carries no `class`, so its bytes stay those of a class-less look).
fn career_name(save: &Value) -> Option<String> {
    let custom = save["career"]["name"].as_str().filter(|n| !n.is_empty());
    let stock = || {
        let i = save["careerIndex"].as_u64()?;
        dfo_tail::legacy::tables::CLASS_CAREERS.get(i as usize).map(|c| (*c).to_owned())
    };
    custom.map(str::to_owned).or_else(stock)
}

/// `glowWord(meshGlow(it, { on: true }))` for a weapon in my hand: what its owner's card knows, whatever the owner's
/// own switch says (each viewer's switch is theirs).
// shortcut: the loot ladder is read as on (its default) and the Aura Armory's weapon piece is not fed; read both
// once the client keeps the lootRarity pref and the own armory kit.
fn look_glow(it: &Value) -> Option<String> {
    let item = dfo_items::Item::from_value(it)?;
    let lines = dfo_loot::rarity::show::read_lines(&item);
    let piece = dfo_powers::weapon_glow::GlowPiece {
        glow_set: it["glowSet"].as_str(),
        hand_wraps: dfo_sysa::hand_wraps::is_hand_wraps(it),
        gilded: it["rarity"] == "gilded",
        enchanted: dfo_items::inventory::is_enchanted(&item),
        lines_known: it["affixes"].is_array() && dfo_loot::rarity::identified(&item),
        elemental: lines
            .iter()
            .filter(|a| a["id"] == "elemental" && dfo_loot::rarity::affix::valid_affix(a))
            .filter_map(|a| Some((a["param"].as_str()?, a["value"].as_f64()?)))
            .collect(),
    };
    dfo_powers::weapon_glow::mesh_glow(&piece, true, true, None).map(|g| g.word())
}

/// The peers' host: this frame's rows and each peer's last swing counter.
pub struct Peers {
    /// The 'Other players' card's sprite side (`peerClassSprites`, on unless the player turned it off).
    pub sprites_on: bool,
    pub rows: Vec<PeerRow>,
    last_an: HashMap<String, i64>,
    /// Each sprite peer's drawn height (m) at the last rebuild, by mobile id (`entry.height`, the frame's own).
    heights: HashMap<u64, f64>,
    /// The concealed peers' look (`combatVisualsOn`: the Enhanced skin and its combat visuals) and their shimmer's
    /// clock (s).
    pub veil_on: bool,
    veil_t: f64,
    /// Each peer's stride (PEER-FS1) and the last swing counter heard (PEER-FS2), for its sounds.
    strides: HashMap<String, FootstepMachine>,
    heard_an: HashMap<String, i64>,
    /// Each peer's gathering as last heard (PEER-ACTS).
    gathers: gather_sounds::PeerGatherSounds,
    /// The local run's stand-in for a pose field the Rust peer does not send yet (a dragon), and the steps it heard.
    #[cfg(test)]
    pub tweak: Option<fn(&mut PeerRow)>,
    #[cfg(test)]
    pub steps_heard: usize,
}

impl Default for Peers {
    fn default() -> Self {
        Peers {
            sprites_on: true,
            rows: Vec::new(),
            last_an: HashMap::new(),
            heights: HashMap::new(),
            veil_on: false,
            veil_t: 0.0,
            strides: HashMap::new(),
            heard_an: HashMap::new(),
            gathers: Default::default(),
            #[cfg(test)]
            tweak: None,
            #[cfg(test)]
            steps_heard: 0,
        }
    }
}

impl Peers {
    /// This frame's rows; a peer gone takes its swing counter with it.
    pub fn set_rows(&mut self, rows: Vec<PeerRow>) {
        #[cfg(test)]
        let rows = match self.tweak {
            Some(t) => rows
                .into_iter()
                .map(|mut r| {
                    t(&mut r);
                    r
                })
                .collect(),
            None => rows,
        };
        self.last_an.retain(|id, _| rows.iter().any(|r| r.id == *id));
        self.rows = rows;
    }

    /// The peers' sounds this frame, played at them within earshot of `eye`: each stride's step on the ground its
    /// pose names (`steps`, the 'peerFootsteps' switch), and each new swing with the weapon in the hand it uses
    /// (`swings`, 'peerAttackSounds'). A concealed peer is heard: DFU hides a body, not its sounds.
    // shortcut: a scene origin's move is not rebased (rebaseFootsteps), so a peer's stride can count one step at a
    // cell crossing; the climb's and the hooves' sounds are not ported (no climb clips, no named 3D loop yet).
    pub fn sounds(&mut self, eye: [f64; 3], steps: bool, swings: bool) -> Vec<Cue> {
        use dfo_audio::clips::{sound, swing_sound_for, Swinger};
        use dfo_audio::cues::{peer_in_earshot, peer_sound};
        use dfo_sysa::footsteps::{StepMotion, FOOTSTEP_CLIP_SETS};
        let mut out = Vec::new();
        let rows = &self.rows;
        self.strides.retain(|id, _| rows.iter().any(|r| r.id == *id));
        self.heard_an.retain(|id, _| rows.iter().any(|r| r.id == *id));
        for r in rows {
            if steps {
                let m = self.strides.entry(r.id.clone()).or_default();
                let set = FOOTSTEP_CLIP_SETS.get(r.fk).copied().unwrap_or(FOOTSTEP_CLIP_SETS[0]);
                let motion =
                    StepMotion { grounded: true, standing_still: !r.moving, on_foot: r.rd == 0, ..Default::default() };
                if let Some((clip, volume)) = m.update(r.feet, &motion, set).filter(|_| peer_in_earshot(r.feet, eye)) {
                    out.push(peer_sound(clip, r.feet, volume));
                    #[cfg(test)]
                    {
                        self.steps_heard += 1;
                    }
                }
            }
            let last = self.heard_an.insert(r.id.clone(), r.an);
            if !swings || last.is_none_or(|a| a == r.an) || !peer_in_earshot(r.feet, eye) {
                continue;
            }
            let hand = if r.lh { 21 } else { 19 };
            let items = r.look["items"].as_array().filter(|_| r.wd && r.beast == 0);
            let weapon = items.into_iter().flatten().find(|it| it["group"] == "Weapons" && it["equipSlot"] == hand);
            let clip = match weapon.filter(|w| !dfo_sysa::hand_wraps::is_hand_wraps(w)) {
                Some(w) => swing_sound_for(Swinger::Weapon {
                    template: w["templateIndex"].as_u64().unwrap_or(0) as u32,
                    custom: None,
                }),
                None => sound::SWING_HIGH_PITCH,
            };
            if clip >= 0 {
                out.push(peer_sound(clip as u32, r.feet, 1.1));
            }
        }
        out
    }

    /// DRAGON1: the peers riding their dragon, each standing as the Dwarven Dragon's own picture, its rider in the
    /// art, whatever the 'Other players' card says.
    // shortcut: every rider's dragon is the brass (an Aetherbright's `rc` 1 pictures are not loaded), it idles on the
    // ground rather than hovering (dragonHoverFrame), is drawn unveiled, and its name rides at a person's height.
    /// The peers' gathering heard at them (remotePlayers.js `_syncGatherSound`): every peer's act is followed, and
    /// heard within earshot while the swings' switch (`swings`) is on; `own` the port's own sounds, `t` the clock (ms).
    pub fn gather_sounds(&mut self, eye: [f64; 3], swings: bool, own: bool, t: f64) -> Vec<Cue> {
        let mut out = Vec::new();
        let rows = &self.rows;
        self.gathers.keep(|id| rows.iter().any(|r| r.id == id));
        for r in rows {
            let heard = swings && dfo_audio::cues::peer_in_earshot(r.feet, eye);
            self.gathers.update(&r.id, r.gather, r.yaw, r.feet, heard, own, t, &mut out);
        }
        out
    }

    pub fn riders(&self) -> Vec<crate::world::sections::DragonRow> {
        let ride = |r: &&PeerRow| rides_dragon(r) && self.draw(r) != Draw::Hidden;
        let row = |r: &PeerRow| crate::world::sections::DragonRow {
            feet: r.feet,
            yaw: r.yaw,
            moving: r.moving,
            blow: None,
            hurt_at: f64::NEG_INFINITY,
        };
        self.rows.iter().filter(ride).map(row).collect()
    }

    /// The concealed peers' clock carried `dt` seconds, and their look switched (world.js `_veilT`, `veilOn`).
    pub fn step_veils(&mut self, dt: f64, on: bool) {
        self.veil_t += dt.max(0.0);
        self.veil_on = on;
    }

    /// `peerDraw`: how a peer is drawn this frame by its `cv` (INVIS-LOOK): plain, veiled, or standing nowhere (the
    /// classic lane, or all three bits).
    pub fn draw(&self, r: &PeerRow) -> Draw {
        peer_draw(r.cv, self.veil_on, self.veil_t, &r.id)
    }

    /// The veiled peers this frame: mobile id, feet and the blend their picture takes in the blended phase.
    pub fn veils(&self) -> Vec<(u64, [f64; 3], FlatBlend)> {
        let veil = |r: &PeerRow| match self.draw(r) {
            Draw::Conceal(v) => Some((mobile_id(&r.id), r.feet, v.blend())),
            _ => None,
        };
        self.rows.iter().filter_map(veil).collect()
    }

    /// `openPeers(peersNear(), isPartyMate)`: the peers a pick may land on (name, feet). A concealed one only when
    /// in my party (`mates` their relay ids, `party_peers`).
    pub fn open_peers(&self, mates: &[String]) -> Vec<(String, [f64; 3])> {
        let open = |r: &&PeerRow| r.cv == 0 || mates.contains(&r.id);
        self.rows.iter().filter(open).map(|r| (r.name.clone(), r.feet)).collect()
    }

    /// The rebuild's batches each peer sprite stands in alone (mobile id, the batch's height): the head its name
    /// rides over. A peer with no batch this rebuild (a doll, or gone) loses its height.
    pub fn note_heights(&mut self, owned: impl Iterator<Item = (u64, f64)>) {
        self.heights = owned.filter(|(id, _)| is_peer_mobile(*id)).collect();
    }

    /// The name's height over the feet: the sprite's own drawn height, else the doll's (PEER_HEIGHT).
    fn head_height(&self, r: &PeerRow) -> f64 {
        self.heights.get(&mobile_id(&r.id)).copied().filter(|h| *h > 0.0).unwrap_or(PEER_HEIGHT)
    }

    /// The peer standing as a class or beast sprite (`_syncMobilePeer`'s choice), or None for the doll.
    fn mobile_type(&self, r: &PeerRow) -> Option<u16> {
        if rides_dragon(r) {
            return None;
        }
        match r.beast {
            1 => Some(WEREWOLF),
            2 => Some(WEREBOAR),
            // a peer with no look yet keeps the doll until its look lands (AUDIT CONTRIB S1)
            _ if self.sprites_on && r.look.is_object() => Some(class_mobile_type(r.look["class"].as_str())),
            _ => None,
        }
    }

    /// The sprite peers as mobiles, for the mobiles' rebuild: `mv` walks, a change of `an` since the last rebuild
    /// swings (first sight is no swing). Call once a rebuild.
    pub fn mobiles(&mut self) -> Vec<Mobile> {
        let mut out = Vec::new();
        for r in &self.rows {
            if self.draw(r) == Draw::Hidden {
                continue;
            }
            let Some(mobile_type) = self.mobile_type(r) else { continue };
            let struck = self.last_an.insert(r.id.clone(), r.an).is_some_and(|was| was != r.an);
            let anim = match (struck, r.moving) {
                // the attack sequence's d100: the JS rolls it, a display pick either way
                (true, _) => MobileAnim::Attack { roll: (r.an.rem_euclid(100) + 1) as i32 },
                (_, true) => MobileAnim::Move,
                _ => MobileAnim::Idle,
            };
            let female = r.look["gender"].as_str() == Some("female");
            out.push(Mobile {
                id: mobile_id(&r.id),
                kind: MobileKind::Monster { mobile_type, female },
                anim,
                feet: r.feet.map(|v| v as f32),
                yaw: r.yaw as f32,
            });
        }
        out
    }

    /// The doll peers for crate::sprites's dolls: id, dressed look and feet. A beast never stands as the person
    /// (BEAST-PEER): with no sprite it draws nothing.
    pub fn doll_peers(&self) -> Vec<(String, Value, [f64; 3])> {
        let doll = |r: &&PeerRow| {
            r.beast == 0 && !rides_dragon(r) && self.mobile_type(r).is_none() && self.draw(r) != Draw::Hidden
        };
        self.rows.iter().filter(doll).map(|r| (r.id.clone(), r.look.clone(), r.feet)).collect()
    }

    /// `namePoints`: each peer's head within NAME_RANGE of the eye on the ground, on the screen in window pixels
    /// (`project` a scene point's share of a `w` x `h` window, None behind the eye), sized by its depth along `fwd`
    /// and the frame's `lens` (nameLensScale). `blocked(head)` is the wall test (sightBlockedBy): a head behind a wall
    /// has no name.
    // shortcut: the wall test is asked each frame, with no hold (createSightCache's 150 ms hysteresis); a name on a
    // wall's very edge can flicker. Add the cache if that shows.
    #[allow(clippy::too_many_arguments)]
    pub fn name_points(
        &self,
        eye: [f64; 3],
        fwd: [f64; 3],
        w: f64,
        h: f64,
        lens: f64,
        project: &dyn Fn([f64; 3]) -> Option<[f64; 2]>,
        blocked: &dyn Fn([f64; 3]) -> bool,
    ) -> Vec<NamePoint> {
        let mut out = Vec::new();
        // a concealed peer carries no name: a name over an invisible player is the player, found
        for r in self.rows.iter().filter(|r| self.draw(r) == Draw::Plain) {
            let f = r.feet;
            let (dx, dz) = (f[0] - eye[0], f[2] - eye[2]);
            if dx * dx + dz * dz > NAME_RANGE * NAME_RANGE {
                continue;
            }
            let head = [f[0], f[1] + self.head_height(r), f[2]];
            let Some([sx, sy]) = project(head) else { continue };
            let (x, y) = (sx * w, sy * h);
            if x < -200.0 || x > w + 200.0 || y < -50.0 || y > h + 50.0 || blocked(head) {
                continue;
            }
            let depth = (0..3).map(|k| (head[k] - eye[k]) * fwd[k]).sum::<f64>();
            out.push(NamePoint {
                id: r.id.clone(),
                name: r.name.clone(),
                x,
                y,
                scale: name_scale_for(depth) * lens,
                renown: r.renown,
                guild_tag: r.guild_tag.clone(),
                ..NamePoint::default()
            });
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_class_names_its_sprite_and_anything_else_is_the_thief() {
        assert_eq!(class_mobile_type(Some("Mage")), 128);
        assert_eq!(class_mobile_type(Some("Knight")), 145);
        assert_eq!(class_mobile_type(Some("Rat")), THIEF_MOBILE_TYPE);
        assert_eq!(class_mobile_type(Some("Knight_CityWatch")), THIEF_MOBILE_TYPE);
        assert_eq!(class_mobile_type(None), THIEF_MOBILE_TYPE);
    }

    #[test]
    fn the_name_size_halves_with_twice_the_depth_inside_its_band() {
        assert_eq!(name_scale_for(18.0), 1.0);
        assert_eq!(name_scale_for(36.0), 0.5_f64.max(NAME_SCALE_MIN));
        assert_eq!(name_scale_for(0.0), NAME_SCALE_MAX);
        assert_eq!(name_scale_for(1000.0), NAME_SCALE_MIN);
    }

    #[test]
    fn a_swing_is_a_change_of_an_never_its_first_sight() {
        let mut p = Peers::default();
        let row = |an: i64, mv: bool| PeerRow {
            id: "p1".into(),
            an,
            moving: mv,
            look: json!({ "class": "Warrior", "gender": "female" }),
            ..PeerRow::default()
        };
        p.set_rows(vec![row(4, false)]);
        let m = p.mobiles();
        assert_eq!(m[0].anim, MobileAnim::Idle, "first sight");
        assert_eq!(m[0].kind, MobileKind::Monster { mobile_type: 144, female: true });
        assert_ne!(m[0].id & PEER_ID_BIT, 0);
        p.set_rows(vec![row(5, true)]);
        assert_eq!(p.mobiles()[0].anim, MobileAnim::Attack { roll: 6 });
        p.set_rows(vec![row(5, true)]);
        assert_eq!(p.mobiles()[0].anim, MobileAnim::Move);
    }

    #[test]
    fn the_doll_side_takes_a_peer_without_a_look_or_with_sprites_off_and_a_beast_never() {
        let mut p = Peers::default();
        let row = |id: &str, look: Value, beast: u8| PeerRow { id: id.into(), look, beast, ..PeerRow::default() };
        p.set_rows(vec![row("a", Value::Null, 0), row("b", json!({ "class": "Bard" }), 0), row("c", Value::Null, 1)]);
        let ids: Vec<u64> = p.mobiles().iter().map(|m| m.id).collect();
        assert_eq!(ids, vec![mobile_id("b"), mobile_id("c")]);
        assert_eq!(p.doll_peers().len(), 1, "the look-less peer");
        p.sprites_on = false;
        assert_eq!(p.mobiles().len(), 1, "the beast stays the beast");
        let dolls: Vec<String> = p.doll_peers().into_iter().map(|d| d.0).collect();
        assert_eq!(dolls, vec!["a", "b"], "never the beast");
    }

    #[test]
    fn the_hellos_look_carries_the_worn_pieces_doll_fields() {
        let save = json!({ "careerIndex": 2, "items": [
            { "id": 1, "group": "Armor", "templateIndex": 102, "material": 513, "equipSlot": 18, "stackCount": 1 },
            { "id": 2, "group": "Weapons", "templateIndex": 120 }
        ]});
        let summary = json!({ "race": "Nord", "gender": "female", "face": 3 });
        let want = json!({ "race": "Nord", "gender": "female", "faceIndex": 3, "class": "Battlemage",
            "items": [{ "group": "Armor", "templateIndex": 102, "material": 513, "equipSlot": 18 }] });
        assert_eq!(compose_look(&summary, &save, true), want);
        let bare = json!({ "race": "Breton", "gender": "male", "faceIndex": 0, "items": [] });
        assert_eq!(compose_look(&Value::Null, &Value::Null, true), bare, "no class, no hc: the bytes it always had");
    }

    #[test]
    fn a_custom_class_names_itself_and_a_hidden_cloak_is_left_out() {
        let save = json!({ "careerIndex": 2, "career": { "name": "Duelist" }, "items": [
            { "group": "MensClothing", "templateIndex": 159, "equipSlot": 16 },
            { "group": "MensClothing", "templateIndex": 141, "equipSlot": 4 }
        ]});
        let shown = compose_look(&Value::Null, &save, true);
        assert_eq!(shown["class"], "Duelist");
        assert_eq!(shown["items"].as_array().map(Vec::len), Some(2));
        assert_eq!(shown["items"][0]["equipSlot"], 4, "slot order");
        assert!(shown.get("hc").is_none());
        let hid = compose_look(&Value::Null, &save, false);
        assert_eq!(hid["hc"], 1);
        assert_eq!(hid["items"], json!([{ "group": "MensClothing", "templateIndex": 141, "equipSlot": 4 }]));
    }

    #[test]
    fn a_weapon_in_hand_says_its_glow_and_a_worn_look_its_ap() {
        let save = json!({ "items": [
            { "group": "Weapons", "templateIndex": 120, "equipSlot": 19, "rarity": "gilded" },
            { "group": "Weapons", "templateIndex": 120, "equipSlot": 21, "enchantments": [{ "type": 1 }] },
            { "group": "Weapons", "templateIndex": 120, "equipSlot": 5, "rarity": "gilded" }
        ]});
        let items = compose_look(&Value::Null, &save, true)["items"].clone();
        assert!(items[0].get("glow").is_none(), "a weapon off the hands says none");
        assert!(items[1]["glow"].as_str().is_some_and(|g| g.starts_with("gilded")), "{items}");
        assert!(items[2]["glow"].as_str().is_some_and(|g| g.starts_with("arcane")), "{items}");
        let l = dfo_sysa::appearances::all_looks()[0];
        let group = dfo_sysa::appearances::group_of_template(l.t).unwrap();
        let worn = json!({ "items": [
            { "group": group, "templateIndex": l.t, "equipSlot": 2, "appearance": l.to_field() },
            { "group": group, "templateIndex": l.t, "equipSlot": 3 }
        ]});
        let items = compose_look(&Value::Null, &worn, true)["items"].clone();
        assert_eq!(items[0]["ap"], json!([l.t, l.m, l.v]));
        assert!(items[1].get("ap").is_none());
    }

    #[test]
    fn a_name_is_a_projected_head_inside_the_range() {
        let mut p = Peers::default();
        let row =
            |id: &str, z: f64| PeerRow { id: id.into(), name: id.into(), feet: [0.0, 0.0, z], ..PeerRow::default() };
        p.set_rows(vec![row("near", 18.0), row("far", 70.0)]);
        let project = |q: [f64; 3]| Some([0.5, 0.5 - q[1] / 100.0]);
        let pts = p.name_points([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 800.0, 600.0, 1.0, &project, &|_| false);
        assert_eq!(pts.len(), 1);
        assert_eq!((pts[0].id.as_str(), pts[0].x), ("near", 400.0));
        assert!((pts[0].y - (0.5 - PEER_HEIGHT / 100.0) * 600.0).abs() < 1e-9);
        assert!((pts[0].scale - NAME_SCALE_REF / 18.0).abs() < 1e-9);
        // a sprite's own height lifts its name; a wall hides it; a wide lens shrinks it
        p.note_heights([(mobile_id("near"), 2.5), (7, 9.0)].into_iter());
        let pts = p.name_points([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 800.0, 600.0, 0.5, &project, &|_| false);
        assert!((pts[0].y - (0.5 - 2.5 / 100.0) * 600.0).abs() < 1e-9);
        assert!((pts[0].scale - 0.5).abs() < 1e-9);
        assert!(p.name_points([0.0; 3], [0.0, 0.0, 1.0], 800.0, 600.0, 1.0, &project, &|_| true).is_empty());
    }

    #[test]
    fn a_concealed_peer_is_veiled_nameless_and_open_only_to_a_mate() {
        let mut p = Peers::default();
        let row = |id: &str, cv: u32| PeerRow {
            id: id.into(),
            name: id.into(),
            cv,
            look: json!({ "class": "Bard" }),
            feet: [0.0, 0.0, 10.0],
            ..PeerRow::default()
        };
        p.set_rows(vec![row("plain", 0), row("blend", 2), row("staff", 7)]);
        // the classic lane: the concealed stand nowhere
        assert_eq!(p.mobiles().len(), 1);
        assert!(p.veils().is_empty());
        p.step_veils(0.5, true);
        let ids: Vec<u64> = p.mobiles().iter().map(|m| m.id).collect();
        assert_eq!(ids, vec![mobile_id("plain"), mobile_id("blend")], "all three bits: nowhere still");
        let v = p.veils();
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].0, mobile_id("blend"));
        assert!(matches!(v[0].2, FlatBlend::Conceal { .. }));
        let project = |_: [f64; 3]| Some([0.5, 0.5]);
        let names = p.name_points([0.0; 3], [0.0, 0.0, 1.0], 800.0, 600.0, 1.0, &project, &|_| false);
        assert_eq!(names.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), vec!["plain"]);
        let open = |m: &[String]| p.open_peers(m).into_iter().map(|o| o.0).collect::<Vec<_>>();
        assert_eq!(open(&[]), vec!["plain"]);
        assert_eq!(open(&["blend".into()]), vec!["plain", "blend"], "a concealed mate stays pickable");
    }

    #[test]
    fn a_peer_is_heard_stepping_and_swinging_within_earshot() {
        use dfo_audio::clips::sound;
        let mut p = Peers::default();
        let sword = json!({ "items": [{ "group": "Weapons", "templateIndex": 120, "equipSlot": 19 }] });
        let row = |z: f64, an: i64, wd: bool| PeerRow {
            id: "a".into(),
            feet: [0.0, 0.0, z],
            moving: true,
            an,
            wd,
            look: sword.clone(),
            ..PeerRow::default()
        };
        let lines = |c: &[Cue]| -> Vec<String> { c.iter().map(Cue::line).collect() };
        p.set_rows(vec![row(5.0, 1, true)]);
        assert!(p.sounds([0.0; 3], true, true).is_empty(), "first sight: no stride, no swing");
        let mut steps = 0;
        for i in 1..=20 {
            p.set_rows(vec![row(5.0 + f64::from(i) * 0.5, 1, true)]);
            steps += p.sounds([0.0; 3], true, true).len();
        }
        assert!(steps > 0, "a walk is heard");
        p.set_rows(vec![row(15.0, 2, true)]);
        let swing = lines(&p.sounds([0.0; 3], false, true));
        assert_eq!(swing.len(), 1);
        assert!(swing[0].contains(&format!(" {} ", sound::SWING_MEDIUM_PITCH)), "{swing:?}");
        p.set_rows(vec![row(15.0, 3, false)]);
        let fist = lines(&p.sounds([0.0; 3], false, true));
        assert!(fist[0].contains(&format!(" {} ", sound::SWING_HIGH_PITCH)), "sheathed swings as a fist: {fist:?}");
        p.set_rows(vec![row(40.0, 4, true)]);
        assert!(p.sounds([0.0; 3], true, true).is_empty(), "past 30 m nothing is made");
    }

    #[test]
    fn a_dragon_rider_stands_as_the_dragon_never_the_person() {
        let mut p = Peers::default();
        let row = |id: &str, rd: u8, beast: u8| PeerRow {
            id: id.into(),
            rd,
            beast,
            look: json!({ "class": "Bard" }),
            ..PeerRow::default()
        };
        p.set_rows(vec![row("rider", 3, 0), row("horse", 1, 0), row("wolf", 3, 1)]);
        assert_eq!(p.riders().len(), 1);
        let ids: Vec<u64> = p.mobiles().iter().map(|m| m.id).collect();
        assert_eq!(ids, vec![mobile_id("horse"), mobile_id("wolf")], "a beast stays the beast");
        p.sprites_on = false;
        assert_eq!(p.doll_peers().into_iter().map(|d| d.0).collect::<Vec<_>>(), vec!["horse"]);
    }

    #[test]
    fn the_lens_and_the_wall_read_as_the_js() {
        assert!((name_lens_scale(std::f64::consts::FRAC_PI_3) - 1.0).abs() < 1e-12);
        assert!(name_lens_scale(std::f64::consts::FRAC_PI_2) < 1.0, "a wider field draws smaller names");
        let wall_at = |at: f64| move |_: [f64; 3], _: [f64; 3], max: f64| if at <= max { at } else { f64::INFINITY };
        let (eye, head) = ([0.0; 3], [0.0, 0.0, 10.0]);
        assert!(sight_blocked_by(&wall_at(5.0), eye, head));
        assert!(!sight_blocked_by(&wall_at(9.9), eye, head), "inside the skin");
        assert!(!sight_blocked_by(&wall_at(5.0), eye, [0.0, 0.0, 0.1]), "a head inside the skin");
    }
}
