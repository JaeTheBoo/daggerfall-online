//! The Elite Breach's fight on this screen, its display side (`src/scenes/eliteGates/egFight.js`): the colours of the
//! struck and stood-on objects, zones and tethers; a told blow's place; the numerals over an errand; the beats' words;
//! a Gauntlet plate's height; the telegraph shapes filled from the law's stamps and dressed in the danger palette; what
//! a body is doing as a mobile's animation; a lord's look, presence and hover; a phase card; the Eclipse's dark and
//! the Bound Colossus's rails. The blows, the census, the shields and the chains are the law's (dfo-events).

use dfo_events::elite::law::{eg_lord, EG_CHAMPIONS};
use dfo_events::elite::lords::{
    eg_boss_look, eg_boss_name, eg_kind_look, eg_lord_phase, EG_BOSS_KEYS, EG_FL, EG_ROLE_ADD, EG_ROLE_LORD,
};
use dfo_events::elite::shape::cone_inscribed;

pub type Rgb = [f64; 3];

/// The struck objects' colours (EG_OBJ_COLORS).
pub fn eg_obj_color(key: &str) -> Option<Rgb> {
    Some(match key {
        "rift" => [1.0, 0.18, 0.34],
        "anchor" => [0.95, 0.3, 0.2],
        "banner" => [0.9, 0.22, 0.18],
        "heart" => [0.4, 0.75, 1.0],
        "seal" => [0.75, 0.5, 1.0],
        "brazier" => [1.0, 0.5, 0.12],
        "standard" => [0.85, 0.3, 0.2],
        "chain" => [0.75, 0.7, 0.6],
        "pillar" => [1.0, 0.45, 0.1],
        "spark" => [1.0, 0.9, 0.4],
        "fwall" => GOLD,
        _ => return None,
    })
}

/// Which objects are struck (drawn as crystals); the rest are stood on.
pub fn eg_obj_struck(key: &str) -> bool {
    eg_obj_color(key).is_some()
}

/// The way and the havens' gold (THE FIVE LIGHTS).
pub const GOLD: Rgb = [1.0, 0.82, 0.38];

/// The stood-on objects' colours (GROUND_COLORS).
pub fn eg_ground_color(key: &str) -> Option<Rgb> {
    Some(match key {
        "gem" => [0.65, 0.5, 1.0],
        "engine" => [0.7, 0.8, 1.0],
        "umbra" => [0.25, 0.15, 0.35],
        "isle" => [1.0, 0.3, 0.1],
        "rune" | "haven" | "relic" | "stone" | "vault" | "plate" => GOLD,
        _ => return None,
    })
}

/// A zone's colour (ZONE_COLORS).
pub fn eg_zone_color(key: &str) -> Option<Rgb> {
    Some(match key {
        "burn" => [1.0, 0.42, 0.12],
        "void" => [0.35, 0.02, 0.04],
        "soul" => [0.6, 0.35, 0.9],
        "haven" => GOLD,
        _ => return None,
    })
}

/// A tether's colour, the place's own timed hazard's white, a soul-wisp's violet, the Eclipse's line, a Drop's dust.
pub const TETHER_COLOR: Rgb = [1.0, 0.24, 0.28];
pub const PEND_COLOR: Rgb = [0.95, 0.95, 1.0];
pub const HAZ_SOUL: Rgb = [0.6, 0.35, 0.9];
pub const DARK_EDGE: Rgb = [0.0, 0.0, 0.0];
pub const DUST_COLOR: Rgb = [0.62, 0.58, 0.52];

/// An element's blow colour and telegraph style (COLOR_OF, STYLE_OF); None is the plain blow's.
pub fn eg_element_look(el: Option<&str>) -> (Rgb, u8) {
    match el {
        Some("fire") => ([1.0, 0.45, 0.1], TELEGRAPH_STYLE_FIRE),
        Some("frost") => ([0.62, 0.78, 0.82], 2),
        Some("shock") => ([0.6, 0.7, 1.0], 3),
        Some("poison") => ([0.55, 0.85, 0.3], 4),
        _ => ([1.0, 0.3, 0.2], TELEGRAPH_STYLE_WEIGHT),
    }
}

/// src/net/eliteGates/egDurable.js EG_BEAT_TRIAL_MS: the relay's beat in a trial.
pub const EG_BEAT_TRIAL_MS: f64 = 250.0;
/// A blow's WIND grace: the beat and the way here for a Spellmaster's image (its blows feint), the way alone else.
pub const EG_WIND_GRACE_MS: f64 = EG_BEAT_TRIAL_MS + 150.0;
pub const EG_WIND_WAY_MS: f64 = 150.0;

fn fl(name: &str) -> u32 {
    EG_FL.iter().find(|f| f.0 == name).map_or(0, |f| f.1)
}

/// egWindGraceMs: a body's WIND grace (ms) by its flags.
pub fn eg_wind_grace_ms(flags: u32) -> f64 {
    if flags & fl("mirror") != 0 {
        EG_WIND_GRACE_MS
    } else {
        EG_WIND_WAY_MS
    }
}

/// Watchfire's early outline's pulse (ms); a chained shape's dim outline (alpha); a cut feint's fade (ms).
pub const TOLD_PULSE_MS: f64 = 180.0;
pub const EG_OUTLINE_DIM: f64 = 0.4;
pub const EG_FEINT_FADE_MS: f64 = 150.0;

/// A blow's stamp as the law sends it: its letter and its numbers.
#[derive(Clone, Debug, PartialEq)]
pub struct Stamp {
    pub kind: char,
    pub n: Vec<f64>,
}

/// egToldAt: where Watchfire's tell is heard - the told blow's first stamp with an origin (a disc's, a lane's, a
/// cone's, a ring's), else `feet`.
pub fn eg_told_at(stamps: &[Stamp], feet: Option<[f64; 2]>) -> Option<[f64; 2]> {
    stamps
        .iter()
        .find(|s| matches!(s.kind, 'd' | 'l' | 'c' | 'r') && s.n.len() >= 2 && s.n[0].is_finite() && s.n[1].is_finite())
        .map(|s| [s.n[0], s.n[1]])
        .or(feet)
}

/// THE RING OF FIRE's band either side of its rim (m); a zone's tick (ms); how high an errand's numerals stand (m).
pub const EG_DUEL_RING_HALF_M: f64 = 0.5;
pub const EG_TICK_MS: f64 = 1000.0;
pub const FALL_MS: f64 = 1200.0;
pub const LINGER_MS: f64 = 350.0;
pub const EG_GIVEN_UP_M: f64 = 2.4;
pub const EG_GIVEN_UP_LORD_M: f64 = 5.0;

/// src/ui/eliteGates/egParty.js EG_NUMERALS.
pub const EG_NUMERALS: [&str; 9] = ["", "I", "II", "III", "IV", "V", "VI", "VII", "VIII"];

fn numeral(n: i64) -> String {
    usize::try_from(n).ok().and_then(|i| EG_NUMERALS.get(i)).map_or(n.to_string(), |s| s.to_string())
}

/// egGivenWords: an errand's words - one member's numeral and name, several members' numerals. `co` the company's
/// `(name, number)`.
pub fn eg_given_words(ns: &[i64], co: &[(String, i64)]) -> String {
    if ns.len() == 1 {
        let name = co.iter().find(|c| c.1 == ns[0]).map_or("", |c| c.0.as_str());
        let s = format!("{} - {}", numeral(ns[0]), name);
        s.strip_suffix(" - ").map(str::to_string).unwrap_or(s)
    } else {
        ns.iter().map(|&n| numeral(n)).collect::<Vec<_>>().join(" ")
    }
}

/// src/net/eliteGates/egLords.js EG_DUEL_OPEN: the open duel's word.
pub const EG_DUEL_OPEN: &str = "open";

/// EG_SAY: a beat's words by key (`n` a name, `t` a word the room adds); None for a key it does not know.
pub fn eg_say(key: &str, n: &str, t: &str) -> Option<String> {
    let or = |s: &str, d: &str| if s.is_empty() { d.to_string() } else { s.to_string() };
    Some(match key {
        "wake" => String::new(),
        "fury" => format!("{} rages!", or(n, "The lord")),
        "covenant" => "The Covenant presses.".into(),
        "covenantrest" => "The Covenant has spoken. This Redoubt is the last.".into(),
        "stunned" => format!("{} is laid bare!", or(n, "The lord")),
        "scent" => "Hunted. Run!".into(),
        "scorched" => "Grath is scorched!".into(),
        "phase" => t.into(),
        "images" => "Mirror images! Only one is true.".into(),
        "examination" => "The Examination: stand on the runes in order!".into(),
        "cage" => "The Final Examination: break the seals!".into(),
        "passed" => "The Examination is passed.".into(),
        "failed" => "The Examination is failed.".into(),
        "challenge" if t == EG_DUEL_OPEN => {
            "A challenge in the open! Deal him a tenth of his health within 15 s.".into()
        }
        "challenge" => "A challenge! The ring of fire rises.".into(),
        "challengewon" => "The challenge is met.".into(),
        "challengeend" if t == EG_DUEL_OPEN => "The challenge goes unmet.".into(),
        "challengeend" => "The ring falls.".into(),
        "conquest" => "Banners claim the floor, and it burns. Two standing ward the lord. Break them!".into(),
        "muster" => "The Muster-Call! The balconies fill.".into(),
        "tithe" => "The Soul Tithe: lay your soul in a gem!".into(),
        "bare" => "The gems are full. The Cairn-Keeper is laid bare!".into(),
        "twinfell" => format!("{n} falls. Bring down the other within 15 seconds!"),
        "twinraised" => format!("{n} rises again."),
        "crossing" => "The Twins cross the walkway!".into(),
        "chaining" => "Soul-chains bind you. Stay close!".into(),
        "grounded" => "The Mother of Dusk is dragged down!".into(),
        "anchors" => "The anchors rise again.".into(),
        "vanish" => "The Night-Stalker vanishes.".into(),
        "tether" => "Blood Tether! Stand apart.".into(),
        "tetherbroken" => "The tether snaps.".into(),
        "eclipse" => "The Eclipse comes. Stand in the light!".into(),
        "mirrors" => "Mirror lords rise. Only the true lord casts a mark.".into(),
        "relit" => "A heart relights!".into(),
        "landed" => "The Wyrm lands!".into(),
        "perches" => "The perches rise again, molten!".into(),
        "broken" => format!("{} breaks a {}.", or(n, "Someone"), or(t, "ward")),
        "stirs" => "Something stirs.".into(),
        "raised" => "A Binder raises the fallen.".into(),
        "raisebroken" => "The raising is broken.".into(),
        "door" => "The way down opens.".into(),
        "recalled" => format!("{n} is called back."),
        "home" => format!("{n} walks home."),
        "goldrun" => "Gold run. +1:00".into(),
        "mimic" => "The cache is a Kyn Mimic!".into(),
        "memento" => format!("{n} carries {t}'s Memento."),
        "relicbroken" => "The relic breaks! The hold falls back.".into(),
        "silenced" => "A caster is silenced.".into(),
        "orrerytrue" => "The Orrery turns true. A Vestige waits.".into(),
        "chamberdone" => "The chamber is cleared. Find the way down.".into(),
        "freed" => "The Battlemage is freed. Each of you gains a Cantrip.".into(),
        "desertertook" => "The Deserter takes the cache.".into(),
        "sapperfed" => "A Sapper reaches its lord and heals it.".into(),
        "reopened" => "A Sapper tears a rift open again!".into(),
        "cantrip" => format!("{n} uses {t}."),
        "bargain" => format!("Dagon's Bargain is struck: {t}."),
        "respite" => format!("A respite: {t} seconds."),
        "ready" => "The company is ready.".into(),
        "gateheld" => "The march holds the gate. Break it, or the Ward-Bearers stay warded.".into(),
        "seam" => format!("{} breaks a false wall. An alcove opens.", or(n, "Someone")),
        "engine" => format!("{} works the {}!", or(n, "Someone"), or(t, "engine")),
        "horn" => format!("The Honor Horn calls {} into the ring. Answer alone!", or(n, "one of you")),
        "hornwon" => format!("{} fought with honor. The crowd throws Reliquaries!", or(n, "The challenger")),
        "hornfoul" => "Another steps into the ring. The crowd throws fire! Ash falls in the Pit.".into(),
        "niche" => format!("{} rests at the Battlemage's niche.", or(n, "Someone")),
        "hcache" => format!("{} takes a Reliquary from the High Road's cache.", or(n, "Someone")),
        "lowroad" => "Something stirs on the Low Road.".into(),
        _ => return None,
    })
}

/// egNoFooting: what a blow from off the fight ground says where its number pops.
pub const EG_NO_FOOTING: &str = "No footing";

/// A pillar disc of a hall (`role` pillar), a stair's run, as egPlateY reads them.
pub struct PlateGround<'a> {
    /// `(x, z, r, y)` of each pillar disc.
    pub pillars: &'a [[f64; 4]],
    /// `(ax, az, bx, bz, hw, y0, y1)` of each ramp.
    pub ramps: &'a [[f64; 7]],
}

/// egPlateY: the height of the ground under a Gauntlet's plate `[x, z]`: its pillar's top, else its stair's height
/// under it, else the walkway's floor.
pub fn eg_plate_y(g: &PlateGround, plate: [f64; 2]) -> f64 {
    let [x, z] = plate;
    let h = |a: f64, b: f64| dfo_motor::jsmath::hypot(&[a, b]);
    if let Some(d) = g.pillars.iter().find(|d| h(x - d[0], z - d[1]) <= d[2]) {
        return if d[3].is_nan() { 0.0 } else { d[3] };
    }
    for &[ax, az, bx, bz, hw, y0, y1] in g.ramps {
        let (dx, dz) = (bx - ax, bz - az);
        let l2 = dx * dx + dz * dz;
        let u = ((x - ax) * dx + (z - az) * dz) / if l2 == 0.0 || l2.is_nan() { 1.0 } else { l2 };
        if (0.0..=1.0).contains(&u) && h(x - ax - u * dx, z - az - u * dz) <= hw {
            return y0 + (y1 - y0) * u;
        }
    }
    0.0
}

/// src/render/gate/gateTelegraph.js TELEGRAPH_KIND.
pub mod kind {
    pub const CONE: u8 = 0;
    pub const DISC: u8 = 1;
    pub const LANE: u8 = 3;
    pub const RING: u8 = 4;
    pub const ALL: u8 = 5;
}
/// TELEGRAPH_STYLE's weight and fire; TELEGRAPH_POOL's blow and the haven grammar's pool.
pub const TELEGRAPH_STYLE_WEIGHT: u8 = 0;
pub const TELEGRAPH_STYLE_FIRE: u8 = 1;
pub const TELEGRAPH_POOL_BLOW: u8 = 0;
pub const TELEGRAPH_POOL_HAVEN: u8 = 3;
/// TELEGRAPH_EDGE_DAGON and TELEGRAPH_EDGE_SAFE: the two edges a shape is laid with before the palette.
pub const TELEGRAPH_EDGE_DAGON: Rgb = [1.0, 0.24, 0.28];
pub const TELEGRAPH_EDGE_SAFE: Rgb = [0.72, 0.95, 1.0];
/// src/world/eliteGates/egLook.js EG_LOOK_BIT and EG_FOG_FLOOR.
pub const EG_LOOK_KEYLINE2: u32 = 1;
pub const EG_LOOK_HATCH: u32 = 2;
pub const EG_LOOK_DASH: u32 = 4;
pub const EG_FOG_FLOOR: [f64; 3] = [0.85, 30.0, 4.0];

/// A telegraph shape slot (the telegraph pass's shape), the numbers egFight fills and dresses.
#[derive(Clone, Debug, PartialEq)]
pub struct Shape {
    pub kind: u8,
    pub origin: [f64; 2],
    pub yaw: f64,
    pub r: f64,
    pub half_arc: f64,
    pub body: f64,
    pub end: [f64; 2],
    pub half_w: f64,
    pub r0: f64,
    pub r1: f64,
    pub color: Rgb,
    pub edge: Rgb,
    pub style: u8,
    pub pool: u8,
    pub mine: bool,
    pub cut: bool,
    pub fill_k: f64,
    pub look: u32,
    pub fog_floor: [f64; 3],
}

impl Default for Shape {
    fn default() -> Self {
        Shape {
            kind: 0,
            origin: [0.0; 2],
            yaw: 0.0,
            r: 0.0,
            half_arc: 0.0,
            body: 0.0,
            end: [0.0; 2],
            half_w: 0.0,
            r0: 0.0,
            r1: 0.0,
            color: GOLD,
            edge: TELEGRAPH_EDGE_DAGON,
            style: TELEGRAPH_STYLE_WEIGHT,
            pool: TELEGRAPH_POOL_BLOW,
            mine: false,
            cut: false,
            fill_k: 1.0,
            look: 0,
            fog_floor: EG_FOG_FLOOR,
        }
    }
}

/// fillStamp: a slot filled from a stamp; false for a stamp the pass does not draw alone.
pub fn fill_stamp(sh: &mut Shape, s: &Stamp) -> bool {
    let n = |i: usize| s.n.get(i).copied().unwrap_or(f64::NAN);
    match s.kind {
        'd' => {
            sh.kind = kind::DISC;
            sh.origin = [n(0), n(1)];
            sh.r = n(2);
        }
        'l' => {
            sh.kind = kind::LANE;
            sh.origin = [n(0), n(1)];
            sh.end = [n(2), n(3)];
            sh.half_w = n(4) / 2.0;
        }
        'c' => {
            sh.kind = kind::CONE;
            sh.origin = [n(0), n(1)];
            sh.yaw = n(2);
            sh.r = n(3);
            sh.half_arc = ((n(4) / 2.0) * std::f64::consts::PI) / 180.0;
            sh.body = cone_inscribed(n(3), n(4)).min(1.0);
        }
        'r' => {
            sh.kind = kind::RING;
            sh.origin = [n(0), n(1)];
            sh.r0 = n(2);
            sh.r1 = n(3);
        }
        'a' | 'h' => sh.kind = kind::ALL,
        _ => return false,
    }
    true
}

/// The danger palette as the shelf reads it (src/ui/eliteGates/egAccess.js): its key, danger, safety and hazard colours,
/// its keyline and hatch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    pub key: &'static str,
    pub danger: Rgb,
    pub safety: Rgb,
    pub hazard: Rgb,
    pub keyline: u8,
    pub hatch: bool,
}

/// egPaletteBits: the style bits a shelf palette lays on.
pub fn eg_palette_bits(p: &Palette) -> u32 {
    (if p.keyline >= 2 { EG_LOOK_KEYLINE2 } else { 0 }) | (if p.hatch { EG_LOOK_HATCH } else { 0 })
}

/// egQuietCompany(stage).aimedOther: a shape aimed at another member's fill share during a trial.
pub fn eg_aimed_other(stage: &str) -> f64 {
    if stage == "trial" {
        0.55
    } else {
        1.0
    }
}

/// brighter: a rim brightened for the shape aimed at me.
pub fn brighter(c: Rgb) -> Rgb {
    c.map(|x| x + (1.0 - x) * 0.3)
}

/// egLookShapes: the look laid on a frame's shapes - the danger edge in the palette's danger (mine brighter), its fill
/// at the shelf's light (another member's at the quiet company's share in a trial), a cut feint dashed; a haven in the
/// palette's safety and the haven grammar; the place's white in its hazard colour; every one keeping the fog floor.
pub fn eg_look_shapes(shapes: &mut [Shape], pal: &Palette, fill: f64, stage: &str) {
    let bits = eg_palette_bits(pal);
    let quiet = eg_aimed_other(stage);
    for sh in shapes {
        sh.fog_floor = EG_FOG_FLOOR;
        if sh.edge == TELEGRAPH_EDGE_DAGON {
            sh.edge = if sh.mine { brighter(pal.danger) } else { pal.danger };
            sh.look = bits | if sh.cut { EG_LOOK_DASH } else { 0 };
            sh.fill_k = fill * if sh.pool == TELEGRAPH_POOL_BLOW && !sh.mine { quiet } else { 1.0 };
        } else if sh.edge == TELEGRAPH_EDGE_SAFE {
            sh.edge = pal.safety;
            sh.look = 0;
            sh.fill_k = 1.0;
            sh.pool = TELEGRAPH_POOL_HAVEN;
            if sh.color == GOLD {
                sh.color = pal.safety;
            }
        }
        if sh.color == PEND_COLOR {
            sh.color = pal.hazard;
        }
    }
}

/// src/characters/mobile/mobileUnit.js FLY_ANIM_SPEED, PRIMARY_ATTACK_ANIM_SPEED and HURT_ANIM_SPEED.
pub const FLY_ANIM_SPEED: f64 = 10.0;
pub const PRIMARY_ATTACK_ANIM_SPEED: f64 = 10.0;
pub const HURT_ANIM_SPEED: f64 = 4.0;

/// What a body is doing, as egBodyAct reads it: the act (its state's table the caller picks: idle, attack, hurt, move),
/// the frame, whether it loops, how far it is sunk. `LordFall` hands the fall to egLordFall's look (its ms since).
#[derive(Clone, Debug, PartialEq)]
pub enum BodyAct {
    Act { act: &'static str, table: &'static str, frame: i64, looped: bool, sink: f64 },
    LordFall { since: f64 },
}

/// A body as egBodyAct reads it (ms on the relay's clock; NaN for a time it has not).
pub struct ActBody {
    pub gone_at: f64,
    pub fell_at: f64,
    pub born: f64,
    pub hurt_at: f64,
    pub role: f64,
    /// 2 for a body that sinks as it falls (the law's `w`).
    pub w: f64,
    /// Whether it still walks toward its mark (the law's move, more than 0.05 m off).
    pub walking: bool,
}

/// egBodyAct: rising, winding up, striking, flinching, walking, idling, falling - `blow` the body's blow `(at, wind
/// up)`, `fps` the state table's own frame rate (idle 4 and move 6 by default), `hover` how high it is drawn flying.
pub fn eg_body_act(
    b: &ActBody,
    now: f64,
    mobile: u32,
    blow: Option<(f64, f64)>,
    hover: f64,
    fps: impl Fn(&str) -> Option<f64>,
) -> BodyAct {
    let winged = mobile == 29 && hover > 0.0;
    let act = |act, table, frame: f64, looped, sink| BodyAct::Act { act, table, frame: frame as i64, looped, sink };
    if b.gone_at.is_finite() && b.gone_at != 0.0 {
        let since = now - b.gone_at;
        return if since >= FALL_MS {
            act("gone", "hurt", 0.0, false, 0.0)
        } else {
            let sink = if b.w == 2.0 { (since / FALL_MS) * 2.0 } else { 0.0 };
            act("fall", "hurt", ((since / FALL_MS) * 4.0).floor(), false, sink)
        };
    }
    if b.fell_at.is_finite() && b.fell_at != 0.0 && now >= b.fell_at {
        return BodyAct::LordFall { since: now - b.fell_at };
    }
    let since = now - if b.born.is_finite() { b.born } else { 0.0 };
    if (0.0..900.0).contains(&since) && b.role == EG_ROLE_ADD {
        return act("rise", "idle", 0.0, true, 2.0 * (1.0 - since / 900.0));
    }
    if let Some((at, wu)) = blow {
        if now < at {
            let t = (now - (at - wu)) / wu.max(1.0);
            return act("windup", "attack", if t >= 0.5 { 1.0 } else { 0.0 }, false, 0.0);
        }
        if now - at < 600.0 {
            let f = 2.0 + (((now - at) / 1000.0) * PRIMARY_ATTACK_ANIM_SPEED).floor();
            return act("strike", "attack", f, winged, 0.0);
        }
    }
    if b.hurt_at.is_finite() && b.hurt_at != 0.0 && now - b.hurt_at < 350.0 {
        return act("flinch", "hurt", (((now - b.hurt_at) / 1000.0) * HURT_ANIM_SPEED).floor(), false, 0.0);
    }
    let rate = |t: &str, d: f64| if hover > 0.0 { FLY_ANIM_SPEED } else { fps(t).unwrap_or(d) };
    if b.walking {
        return act("walk", "move", ((now / 1000.0) * rate("move", 6.0)).floor(), true, 0.0);
    }
    act("idle", "idle", ((now / 1000.0) * rate("idle", 4.0)).floor(), true, 0.0)
}

/// egKit.js EG_LORD_PRESENCE: how many times its body's scale a boss's sprite is drawn.
pub const PRESENCE_LORD: f64 = 1.6;
pub const PRESENCE_VALKYNAZ: f64 = 1.8;
pub const PRESENCE_CHAMPION: f64 = 1.4;

/// egPresenceOf: a champion's, a Valkynaz's, else a Court lord's presence.
pub fn eg_presence_of(key: &str) -> f64 {
    if EG_CHAMPIONS.iter().any(|c| c.key == key) {
        PRESENCE_CHAMPION
    } else if eg_lord(key).is_some_and(|l| l.valk) {
        PRESENCE_VALKYNAZ
    } else {
        PRESENCE_LORD
    }
}

/// A flying lord's hover at its body's size (m); the bob about it; how far over a drawn head an errand's numerals
/// stand (m).
pub const EG_LORD_HOVER_M: f64 = 6.0;
pub const HOVER_BOB_M: f64 = 0.15;
pub const EG_GIVEN_OVER_HEAD_M: f64 = 0.6;

/// egGivenAt: where an errand's numerals stand over a body at `(x, z)` with its height `height` in the hall at
/// `centre`: over its drawn head (`top`) when it stands on this screen, else the law's height over its feet.
pub fn eg_given_at(xz: [f64; 2], height: f64, lord: bool, centre: [f64; 3], top: Option<f64>) -> [f64; 3] {
    let y = match top.filter(|t| t.is_finite()) {
        Some(t) => t + EG_GIVEN_OVER_HEAD_M,
        None => centre[1] + height + if lord { EG_GIVEN_UP_LORD_M } else { EG_GIVEN_UP_M },
    };
    [centre[0] + xz[0], y, centre[2] + xz[1]]
}

/// A body's look: its mobile, the body's scale, its presence, the sprite's drawn scale, its hover, its name, whether it
/// is a lord, its epithet.
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    pub mobile: u32,
    pub scale: f64,
    pub presence: f64,
    pub drawn: f64,
    pub hover: f64,
    pub name: &'static str,
    pub lord: bool,
    pub epithet: &'static str,
}

/// egLookOf: a body's look (`role`, its kind `k`, its part `pt`, its flags, the room's size `sz`) in band `band`; an
/// object's is None.
pub fn eg_look_of(role: f64, k: f64, pt: f64, flags: u32, sz: Option<f64>, band: f64) -> Option<Look> {
    if role == EG_ROLE_LORD {
        let key = usize::try_from(k as i64).ok().and_then(|i| EG_BOSS_KEYS.get(i)).copied().unwrap_or("kynreeve");
        let (mobile, base) = eg_boss_look(key, pt);
        let flying = flags & fl("fly") != 0 && flags & fl("grounded") == 0;
        let scale = base * sz.unwrap_or(1.0) * if flags & fl("mirror") != 0 { 0.95 } else { 1.0 };
        let presence = eg_presence_of(key);
        return Some(Look {
            mobile,
            scale,
            presence,
            drawn: scale * presence,
            hover: if flying { EG_LORD_HOVER_M * presence } else { 0.0 },
            name: eg_boss_name(key, pt),
            lord: true,
            epithet: eg_lord(key).map_or("", |l| l.epithet),
        });
    }
    if role == EG_ROLE_ADD {
        let l = eg_kind_look(k, band);
        return Some(Look {
            mobile: l.mobile,
            scale: l.scale,
            presence: 1.0,
            drawn: l.scale,
            hover: if flags & fl("fly") != 0 { l.hover } else { l.hover.min(0.9) },
            name: l.name,
            lord: false,
            epithet: "",
        });
    }
    None
}

/// src/scenes/gate/gateCourt.js PHASE_NUMERALS.
pub const PHASE_NUMERALS: [&str; 3] = ["I", "II", "III"];

/// A phase card: its numeral, the phase's name and its one order.
#[derive(Clone, Debug, PartialEq)]
pub struct PhaseCard {
    pub kicker: &'static str,
    pub main: &'static str,
    pub sub: &'static str,
}

/// egPhaseCard: a lord's phase card, or None (a first phase, a champion).
pub fn eg_phase_card(key: &str, ph: f64, c: f64) -> Option<PhaseCard> {
    let (main, sub) = eg_lord_phase(key, ph, c)?;
    let kicker = usize::try_from(ph as i64 - 1).ok().and_then(|i| PHASE_NUMERALS.get(i)).copied().unwrap_or("");
    Some(PhaseCard { kicker, main, sub })
}

/// src/world/eliteGates/egTelegraph.js EG_ECLIPSE_LOOK.deep; the dark's ease (ms).
pub const EG_ECLIPSE_DEEP: f64 = 0.62;
pub const EG_DARK_EASE_MS: f64 = 600.0;

/// egDarkAt: how deep the place's dark lies at `t` (until `until`, since `from`), eased in and out.
pub fn eg_dark_at(until: f64, t: f64, from: f64) -> f64 {
    let k = ((until - t) / EG_DARK_EASE_MS).min((t - from) / EG_DARK_EASE_MS).clamp(0.0, 1.0);
    EG_ECLIPSE_DEEP * k
}

/// THE RAILS of the Bound Colossus: two gold lanes `[ax, az, bx, bz]` along its flanks about its feet.
pub const EG_RAIL_SIDE_M: f64 = 3.6;
pub const EG_RAIL_HALF_M: f64 = 5.0;
pub fn eg_rails_at(x: f64, z: f64) -> [[f64; 4]; 2] {
    [-1.0, 1.0].map(|k| [x + k * EG_RAIL_SIDE_M, z - EG_RAIL_HALF_M, x + k * EG_RAIL_SIDE_M, z + EG_RAIL_HALF_M])
}
