//! `src/systems/revenant/revenantArts.js`: a revenant's art, drawn on its id, and what it does for the player once sworn. The hostile
//! half (`revenantArtFrame`: the channels, the thrown marks and their timers) drives the foe's AI each frame and stays
//! in the runtime; its numbers are here. The sworn half's clocks (`_sworn`, `_sideMendReady`) are [`SwornArts`],
//! which the caller owns; its scene door is [`ArtDoor`].
//!
//! Full paths of the JS this module ports: `src/systems/revenant/revenantArts.js`.

use serde_json::{json, Value};

use super::feud::{pyre_spell, signature_family, SIG_PYRE_BASE, SIG_PYRE_PER};
use super::js::{self, get, i32_of, id_stream, obj, round, str_of, t, to_number, truthy, Arg};
use super::stars::{awakened, stats_of};

/// `ARTS`.
pub const ARTS: [&str; 6] = ["mending", "warding", "warcry", "siphon", "barrage", "nova"];
/// `ARTS_CHANCE`: how many revenants are born with an art.
pub const ARTS_CHANCE: f64 = 0.35;
/// `ART_RANK`: a hunting revenant shows its art from this rank.
pub const ART_RANK: i32 = 2;
/// `ART_CHANNELS`: the three that channel.
pub const ART_CHANNELS: [&str; 3] = ["mending", "warding", "warcry"];

/// `ART_POOL[family]`: each family's pool (the casters' for the rest).
pub fn art_pool(family: Option<&str>) -> &'static [&'static str] {
    match family {
        Some("blade") => &["warding", "warcry", "siphon", "mending"],
        Some("beast") => &["warcry", "mending", "nova"],
        Some("brute") => &["warcry", "nova", "warding"],
        _ => &["mending", "warding", "barrage", "siphon", "nova"],
    }
}

/// `ART_NAMES[art]`.
pub fn art_name(art: &str) -> Option<&'static str> {
    Some(match art {
        "mending" => "Mending",
        "warding" => "Ward",
        "warcry" => "War Cry",
        "siphon" => "Siphon",
        "barrage" => "Barrage",
        "nova" => "Nova",
        _ => return None,
    })
}

/// `ART_COLORS[art]`.
pub fn art_color(art: &str) -> Option<[f64; 3]> {
    Some(match art {
        "mending" => [0.3, 0.9, 0.5],
        "warding" => [0.35, 0.6, 1.0],
        "warcry" => [1.0, 0.82, 0.25],
        "siphon" => [0.85, 0.15, 0.45],
        "barrage" => [0.7, 0.35, 1.0],
        "nova" => [0.6, 0.9, 1.0],
        _ => return None,
    })
}

/// `ART_LAW`, hostile then sworn.
pub mod law {
    pub const MEND_AT: f64 = 0.5;
    pub const MEND_CHANNEL: f64 = 2.0;
    pub const MEND_HEAL: f64 = 0.2;
    pub const WARD_AT: f64 = 0.75;
    pub const WARD_CHANNEL: f64 = 1.5;
    pub const WARD_TAKEN: f64 = 0.65;
    pub const WARD_SECONDS: f64 = 10.0;
    pub const CRY_REACH: f64 = 20.0;
    pub const CRY_CHANNEL: f64 = 1.0;
    pub const CRY_BLOWS: f64 = 1.2;
    pub const CRY_SECONDS: f64 = 12.0;
    pub const SIPHON_REACH: f64 = 8.5;
    pub const SIPHON_WINDUP: f64 = 1.3;
    pub const SIPHON_MULT: f64 = 1.0;
    pub const BARRAGE_REACH: f64 = 12.0;
    pub const BARRAGE_WINDUP: f64 = 1.1;
    pub const BARRAGE_STEP: f64 = 0.45;
    pub const BARRAGE_COUNT: f64 = 3.0;
    pub const BARRAGE_MULT: f64 = 0.6;
    pub const NOVA_REACH: f64 = 3.8;
    pub const NOVA_WINDUP: f64 = 1.4;
    pub const NOVA_MULT: f64 = 1.2;
    pub const COOLDOWN: [f64; 2] = [14.0, 20.0];
    pub const FIRST: [f64; 2] = [3.0, 6.0];
    pub const SWORN_MEND_AT: f64 = 0.4;
    pub const SWORN_MEND_SHARE: f64 = 0.12;
    pub const SWORN_MEND_PER_RANK: f64 = 0.02;
    pub const SWORN_MEND_COOLDOWN: f64 = 120.0;
    pub const SWORN_MEND_SIDE: f64 = 0.5;
    pub const SWORN_TAUGHT: f64 = 0.75;
    pub const SWORN_WARD_BASE: f64 = 6.0;
    pub const SWORN_WARD_PER_RANK: f64 = 3.0;
    pub const SWORN_WARD_ROUNDS: f64 = 6.0;
    pub const SWORN_WARD_COOLDOWN: f64 = 90.0;
    pub const SWORN_CRY_BASE: f64 = 4.0;
    pub const SWORN_CRY_PER_RANK: f64 = 2.0;
    pub const SWORN_CRY_ROUNDS: f64 = 6.0;
    pub const SWORN_CRY_COOLDOWN: f64 = 90.0;
    pub const STRIKE_COOLDOWN: [f64; 2] = [16.0, 22.0];
    pub const STRIKE_SIPHON: f64 = 1.0;
    pub const STRIKE_SIPHON_HEAL: f64 = 0.25;
    pub const STRIKE_BARRAGE: f64 = 1.5;
    pub const STRIKE_NOVA: f64 = 0.8;
    pub const STRIKE_NOVA_REACH: f64 = 5.0;
    pub const STRIKE_REACH: f64 = 12.0;
    pub const STRIKE_RANK: [f64; 2] = [0.5, 0.1];
}

/// The blow classes a ward takes less of.
const WARD_CLASSES: [&str; 5] = ["blade", "blunt", "axe", "h2h", "arrow"];

/// `Number.isInteger(mobileType)`'s kind, or `None`.
fn kind(t: Option<&Value>) -> Option<i64> {
    let x = t?.as_f64()?;
    (x.is_finite() && x.trunc() == x).then_some(x as i64)
}

fn pool_of(t: i64) -> &'static [&'static str] {
    art_pool(signature_family(t))
}

/// `drawArt(id, mobileType)`: one in `ARTS_CHANCE`, from its family's pool, drawn on its id.
pub fn draw_art(id: Option<&Value>, mobile_type: Option<&Value>) -> Option<&'static str> {
    let id = str_of(id).filter(|s| !s.is_empty())?;
    let t = kind(mobile_type)?;
    let mut rolls = id_stream(id, "art");
    if rolls() >= ARTS_CHANCE {
        return None;
    }
    let pool = pool_of(t);
    Some(pool[js::pick_index(rolls(), pool.len())])
}

/// `taughtArt(id, mobileType)`: the art Awakened Art teaches one born without.
pub fn taught_art(id: Option<&Value>, mobile_type: Option<&Value>) -> Option<&'static str> {
    let id = str_of(id).filter(|s| !s.is_empty())?;
    let pool = pool_of(kind(mobile_type)?);
    Some(pool[js::pick_index(id_stream(id, "art:taught")(), pool.len())])
}

/// `artOf(r)`: the art it was born with, else the one Awakened Art taught it.
pub fn art_of(r: Option<&Value>) -> Option<&'static str> {
    let (id, t) = (get(r, "id"), get(r, "mobileType"));
    draw_art(id, t).or_else(|| if awakened(r) { taught_art(id, t) } else { None })
}

/// `swornArtNumbers(r)`.
#[derive(Clone, Debug, PartialEq)]
pub struct SwornArtNumbers {
    pub mend_share: f64,
    pub mend_cooldown: f64,
    pub ward_points: f64,
    pub ward_cooldown: f64,
    pub cry_points: f64,
    pub cry_cooldown: f64,
    pub weight: f64,
    pub strike_cooldown: [f64; 2],
}

impl SwornArtNumbers {
    pub fn to_value(&self) -> Value {
        obj(vec![
            ("mendShare", js::num(self.mend_share)),
            ("mendCooldown", js::num(self.mend_cooldown)),
            ("wardPoints", js::num(self.ward_points)),
            ("wardCooldown", js::num(self.ward_cooldown)),
            ("cryPoints", js::num(self.cry_points)),
            ("cryCooldown", js::num(self.cry_cooldown)),
            ("weight", js::num(self.weight)),
            ("strikeCooldown", json!([js::num(self.strike_cooldown[0]), js::num(self.strike_cooldown[1])])),
        ])
    }
}

/// `swornArtNumbers(r)`: its rank's and its Grave's numbers; a taught art the lesser.
pub fn sworn_art_numbers(r: Option<&Value>) -> SwornArtNumbers {
    use law::*;
    let rank = f64::from(i32_of(get(r, "rank")).clamp(1, 5));
    let st = stats_of(r);
    let quick = 1.0 - st.get("haste");
    let born = draw_art(get(r, "id"), get(r, "mobileType")).is_some();
    let more = (1.0 + st.get("art")) * if born { 1.0 } else { SWORN_TAUGHT };
    SwornArtNumbers {
        mend_share: (SWORN_MEND_SHARE + SWORN_MEND_PER_RANK * rank) * more,
        mend_cooldown: SWORN_MEND_COOLDOWN * quick,
        ward_points: round((SWORN_WARD_BASE + SWORN_WARD_PER_RANK * rank) * more),
        ward_cooldown: SWORN_WARD_COOLDOWN * quick,
        cry_points: round((SWORN_CRY_BASE + SWORN_CRY_PER_RANK * rank) * more),
        cry_cooldown: SWORN_CRY_COOLDOWN * quick,
        weight: (STRIKE_RANK[0] + STRIKE_RANK[1] * rank) * more,
        strike_cooldown: [STRIKE_COOLDOWN[0] * quick, STRIKE_COOLDOWN[1] * quick],
    }
}

/// `level | 0` floored at 1, as the arts read a level.
fn level_of(level: f64) -> f64 {
    f64::from(js::to_int32(level).max(1))
}

/// `artMagnitude(level, mult)`: the pyre's mean blast at `level`, times `mult`.
pub fn art_magnitude(level: f64, mult: f64) -> f64 {
    ((SIG_PYRE_BASE[0] + SIG_PYRE_BASE[1]) / 2.0 + SIG_PYRE_PER * level_of(level)) * mult
}

/// `artSpell(name, element, level, mult)`: the pyre's spell with its magnitude whole at `level`.
pub fn art_spell(name: Option<&str>, element: Option<f64>, level: f64, mult: f64) -> Value {
    let lv = level_of(level);
    let mut base = pyre_spell(name, element, 1.0);
    let lo = round((SIG_PYRE_BASE[0] + SIG_PYRE_PER * lv) * mult);
    let hi = round((SIG_PYRE_BASE[1] + SIG_PYRE_PER * lv) * mult);
    if let Some(e) = base.get_mut("effects").and_then(|e| e.get_mut(0)) {
        e["magnitudeBaseLow"] = js::num(lo);
        e["magnitudeBaseHigh"] = js::num(hi);
        e["magnitudeLevelBase"] = json!(0);
        e["magnitudeLevelHigh"] = json!(0);
    }
    base
}

fn pct(x: f64) -> String {
    format!("{}%", js::num_string(round(x * 100.0)))
}

const ROMAN: [&str; 6] = ["", "I", "II", "III", "IV", "V"];

/// `artWords(r, { sworn })`: what its art does, by its side. `sworn` is the option (`None` reads `r.sworn`);
/// `tactics_on` is whether the Enhanced AI switch is on.
pub fn art_words(r: Option<&Value>, sworn: Option<bool>, tactics_on: bool) -> Option<String> {
    let art = art_of(r)?;
    let n = || ("n", Arg::from(art_name(art).unwrap_or("")));
    if sworn.unwrap_or_else(|| truthy(get(r, "sworn"))) {
        let a = sworn_art_numbers(r);
        let secs = |x: f64| Arg::N(round(x));
        return Some(match art {
            "mending" => t(
                "Art: {n} - when you fall under {at} of your health it heals {share} of it (every {s} seconds).",
                &[
                    n(),
                    ("at", pct(law::SWORN_MEND_AT).into()),
                    ("share", pct(a.mend_share).into()),
                    ("s", secs(a.mend_cooldown)),
                ],
            ),
            "warding" => t(
                "Art: {n} - as it goes into a fight it shields you for {points} (every {s} seconds).",
                &[n(), ("points", Arg::N(a.ward_points)), ("s", secs(a.ward_cooldown))],
            ),
            "warcry" => t(
                "Art: {n} - as it goes into a fight your Strength rises by {points} (every {s} seconds).",
                &[n(), ("points", Arg::N(a.cry_points)), ("s", secs(a.cry_cooldown))],
            ),
            "siphon" => t(
                "Art: {n} - now and then it draws its foe's life and gives you {share} of it.",
                &[n(), ("share", pct(law::STRIKE_SIPHON_HEAL).into())],
            ),
            "barrage" => t("Art: {n} - now and then it looses a barrage on its foe.", &[n()]),
            _ => t("Art: {n} - now and then it strikes every foe about it.", &[n()]),
        });
    }
    let young = i32_of(get(r, "rank")) < ART_RANK;
    let from = || ("rank", Arg::from(ROMAN[ART_RANK as usize]));
    let below = match (young, tactics_on) {
        (true, true) => t(" (from Rank {rank})", &[from()]),
        (true, false) => t(" (from Rank {rank}, with Enhanced AI)", &[from()]),
        (false, true) => String::new(),
        (false, false) => " (with Enhanced AI)".into(),
    };
    let b = || ("below", Arg::from(below.clone()));
    Some(match art {
        "mending" => t("Art: {n} - when hurt, it gathers itself to heal. Strike it to break the spell{below}.", &[n(), b()]),
        "warding" => t(
            "Art: {n} - when hurt, it raises a ward against your blows. Strike it to break the spell{below}.",
            &[n(), b()],
        ),
        "warcry" => t(
            "Art: {n} - it roars as the fight begins, and it and its band strike harder. Strike it to cut the roar short{below}.",
            &[n(), b()],
        ),
        "siphon" => t("Art: {n} - a beam that drains your life. Step out of its line{below}.", &[n(), b()]),
        "barrage" => t(
            "Art: {n} - {count} blasts at your feet, one after another. Keep moving{below}.",
            &[n(), ("count", Arg::N(law::BARRAGE_COUNT)), b()],
        ),
        _ => t(
            "Art: {n} - a ring bursts where it stands. Step out of it, or into its center{below}.",
            &[n(), b()],
        ),
    })
}

/// `wardEdge(edge)`: every blow class at `WARD_TAKEN` or its adaptation's own less, never its weakness.
pub fn ward_edge(edge: Option<&Value>) -> Value {
    let mut taken = get(edge, "taken").filter(|v| v.is_object()).cloned().unwrap_or_else(|| json!({}));
    let weak = get(edge, "weak");
    for cls in WARD_CLASSES {
        if weak.and_then(Value::as_str) == Some(cls) {
            continue;
        }
        let was = match taken.get(cls) {
            None | Some(Value::Null) => 1.0,
            v => to_number(v),
        };
        taken[cls] = js::num(dfo_motor::jsmath::min(was, law::WARD_TAKEN));
    }
    let mut out = edge.filter(|v| v.is_object()).cloned().unwrap_or_else(|| json!({}));
    out["taken"] = taken;
    out
}

fn bundle(name: &str, ty: i64, sub: i64, points: f64, rounds: f64) -> Value {
    json!({
        "name": name, "rangeType": 0, "element": 4, "icon": 0,
        "effects": [{
            "type": ty, "subType": sub, "durationBase": js::num(rounds + 1.0), "durationMod": 0, "durationPerLevel": 1,
            "chanceBase": 0, "chanceMod": 0, "chancePerLevel": 1, "magnitudeBaseLow": js::num(points),
            "magnitudeBaseHigh": js::num(points), "magnitudeLevelBase": 0, "magnitudeLevelHigh": 0, "magnitudePerLevel": 1,
        }],
    })
}

/// `shieldBundle(points, rounds)`: a Shield for `rounds` magic rounds, one more.
pub fn shield_bundle(points: f64, rounds: f64) -> Value {
    bundle("Ward", 35, 255, points, rounds)
}

/// `mightBundle(points, rounds)`: Fortify Strength by `points` for `rounds` magic rounds, one more.
pub fn might_bundle(points: f64, rounds: f64) -> Value {
    bundle("War Cry", 9, 0, points, rounds)
}

/// A sworn one's art clock (`_sworn`'s entry).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SwornClock {
    pub ready: f64,
    pub fighting: bool,
    pub mend_ready: f64,
}

/// The sworn half's module state: each sworn one's clock by its id, and when the side may mend again.
#[derive(Clone, Debug, Default)]
pub struct SwornArts {
    pub clocks: Vec<(String, SwornClock)>,
    pub side_mend_ready: f64,
}

/// What the scene door shows a sworn one's art: the foes the player's harm may reach (`door.foes()`, each
/// `{ dead, entity: { health, team }, ai: { feet, isHostile } }`), which of them is the body itself, its target,
/// the player's level and the door's line of sight (`clear`).
pub struct ArtDoor<'a> {
    pub foes: &'a [Value],
    pub me: Option<usize>,
    pub level: f64,
    pub clear: &'a dyn Fn(&Value, &Value) -> bool,
}

/// A sworn one's target, as `rec.ai.target` stands: none, one of the door's foes, or a foe out of the door's reach.
pub enum ArtTarget<'a> {
    None,
    Foe(usize),
    Other(&'a Value),
}

/// What a sworn one's art did in a frame: its art, the bundle cast on the player, the foes hurt (door index and
/// amount, in order), the health given the player, and its words.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ArtAct {
    pub art: &'static str,
    pub cast: Option<Value>,
    pub hurt: Vec<(usize, f64)>,
    pub heal: f64,
    pub say: Option<String>,
}

fn alive(x: &Value) -> bool {
    get(Some(x), "entity").is_some_and(|e| truthy(Some(e)))
        && !truthy(x.get("dead"))
        && to_number(x.pointer("/entity/health")) > 0.0
}

fn flat(a: &Value, b: &Value) -> f64 {
    let c = |v: &Value, i: usize| to_number(v.get(i));
    dfo_motor::jsmath::hypot2(c(a, 0) - c(b, 0), c(a, 2) - c(b, 2))
}

fn feet(x: &Value) -> Option<&Value> {
    x.pointer("/ai/feet").filter(|v| truthy(Some(v)))
}

impl SwornArts {
    fn clock(&mut self, id: &str) -> &mut SwornClock {
        let i = match self.clocks.iter().position(|(k, _)| k == id) {
            Some(i) => i,
            None => {
                self.clocks.push((id.to_string(), SwornClock::default()));
                self.clocks.len() - 1
            }
        };
        &mut self.clocks[i].1
    }

    /// `forgetSwornArt(id)`: one clock forgotten, or (`None`) every one and the side's.
    pub fn forget(&mut self, id: Option<&str>) {
        match id {
            None => *self = SwornArts::default(),
            Some(id) => self.clocks.retain(|(k, _)| k != id),
        }
    }

    /// `swornArtStep(rec, r, door, { rolls })` at `now` (`tacticsNow()`): `rec` is the companion body
    /// (`{ entity, dead, _knockedOut, ai: { feet } }`), `r` its record.
    pub fn step(
        &mut self,
        rec: &Value,
        r: &Value,
        door: Option<&ArtDoor>,
        target: ArtTarget,
        now: f64,
        rolls: &mut dyn FnMut() -> f64,
    ) -> Option<ArtAct> {
        let art = art_of(Some(r))?;
        let door = door?;
        if !truthy(r.get("sworn"))
            || !truthy(rec.get("entity"))
            || truthy(rec.get("dead"))
            || truthy(rec.get("_knockedOut"))
            || to_number(rec.pointer("/entity/health")).partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater)
        {
            return None;
        }
        let id = str_of(r.get("id")).unwrap_or("").to_string();
        let tgt = match target {
            ArtTarget::Foe(i) => door.foes.get(i).filter(|x| alive(x)).map(|x| (Some(i), x)),
            ArtTarget::Other(x) => alive(x).then_some((None, x)),
            ArtTarget::None => None,
        };
        let s = self.clock(&id);
        let began = tgt.is_some() && !s.fighting;
        s.fighting = tgt.is_some();
        let a = sworn_art_numbers(Some(r));
        let given = || ("given", Arg::from(js::js_string(r.get("given"))));
        if art == "warding" || art == "warcry" {
            if !began || now < s.ready {
                return None;
            }
            let ward = art == "warding";
            let cast = if ward {
                shield_bundle(a.ward_points, law::SWORN_WARD_ROUNDS)
            } else {
                might_bundle(a.cry_points, law::SWORN_CRY_ROUNDS)
            };
            s.ready = now + if ward { a.ward_cooldown } else { a.cry_cooldown };
            let say = if ward {
                t("{given} wards you.", &[given()])
            } else {
                t("{given} roars, and your arm grows stronger.", &[given()])
            };
            return Some(ArtAct { art, cast: Some(cast), say: Some(say), ..Default::default() });
        }
        let (ti, tv) = tgt.filter(|_| art != "mending")?;
        if began && s.ready < now {
            s.ready = now + law::FIRST[0] + rolls() * (law::FIRST[1] - law::FIRST[0]);
        }
        if now < s.ready {
            return None;
        }
        let at = feet(rec)?;
        let fair = |i: Option<usize>, x: &Value| {
            feet(x).is_some()
                && (i.is_none() || i != door.me)
                && !truthy(x.get("dead"))
                && x.pointer("/ai/isHostile") != Some(&Value::Bool(false))
                && x.pointer("/entity/team").and_then(Value::as_str) != Some("PlayerAlly")
        };
        let sees = |x: &Value| feet(x).is_none_or(|f| (door.clear)(at, f));
        let mut act = ArtAct { art, ..Default::default() };
        if art == "nova" {
            let near: Vec<usize> = (0..door.foes.len())
                .filter(|&i| {
                    let x = &door.foes[i];
                    fair(Some(i), x) && feet(x).is_some_and(|f| flat(f, at) <= law::STRIKE_NOVA_REACH) && sees(x)
                })
                .collect();
            if near.is_empty() {
                return None;
            }
            let n = round(art_magnitude(door.level, law::STRIKE_NOVA) * a.weight);
            act.hurt = near.into_iter().map(|i| (i, n)).collect();
        } else {
            let ti = ti?;
            if !fair(Some(ti), tv) || feet(tv).is_none_or(|f| flat(f, at) > law::STRIKE_REACH) || !sees(tv) {
                return None;
            }
            let mult = if art == "siphon" { law::STRIKE_SIPHON } else { law::STRIKE_BARRAGE };
            let n = round(art_magnitude(door.level, mult) * a.weight);
            act.hurt.push((ti, n));
            if art == "siphon" {
                act.heal = n * law::STRIKE_SIPHON_HEAL;
            }
        }
        let s = self.clock(&id);
        s.ready = now + a.strike_cooldown[0] + rolls() * (a.strike_cooldown[1] - a.strike_cooldown[0]);
        Some(act)
    }

    /// `swornMendStep(entity, after, sworn, standing)` at `now`: the first sworn one whose art is Mending, whose
    /// body stands here and whose clock allows heals the player. Answers its index in `sworn`, the health given
    /// and its words.
    pub fn mend_step(
        &mut self,
        entity: &Value,
        after: f64,
        sworn: &[Value],
        standing: &dyn Fn(&str) -> bool,
        now: f64,
    ) -> Option<(usize, f64, String)> {
        let max = to_number(entity.get("maxHealth"));
        let max1 = if max != 0.0 && !max.is_nan() { max } else { 1.0 };
        if !truthy(entity.get("isPlayer"))
            || truthy(entity.get("peer"))
            || after.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater)
            || after >= max1 * law::SWORN_MEND_AT
        {
            return None;
        }
        if now < self.side_mend_ready {
            return None;
        }
        for (i, r) in sworn.iter().enumerate() {
            let id = js::js_string(r.get("id"));
            if art_of(Some(r)) != Some("mending") || !standing(&id) {
                continue;
            }
            if now < self.clock(&id).mend_ready {
                continue;
            }
            let a = sworn_art_numbers(Some(r));
            let heal = (if max != 0.0 && !max.is_nan() { max } else { 0.0 }) * a.mend_share;
            self.clock(&id).mend_ready = now + a.mend_cooldown;
            self.side_mend_ready = now + a.mend_cooldown * law::SWORN_MEND_SIDE;
            let say = t("{given} mends your wounds.", &[("given", js::js_string(r.get("given")).into())]);
            return Some((i, heal, say));
        }
        None
    }
}
