//! `src/systems/revenant/revenantCompanions.js`: the sworn, as the player's retinue - called and sent away, knocked out and rested,
//! released, abroad on errands, given gear and stars, and their loyalty moved by what happens at the player's side.
//! The module's own memory (`_heldUntil`, `_errandWords`, `_wonLevel`, `_levelLines`, `_errandClock`, `_errandOwed`
//! and the arts' clocks) is [`Retinue`]; the list is the caller's [`Registry`]. What the JS reads from the rest of the
//! game comes in as arguments ([`Ground`], a body's `standing`, the haul the home answered) and what it does to the
//! rest (the pack, the purse, the portal's words, the home's booking, `applySwornGear`) is the caller's, with the
//! values these return. `swornFightStep` follows live entity references each frame and stays in the runtime; it
//! leaves the foe's level in `won_level`.
//!
//! Full paths of the JS this module ports: `src/systems/revenant/revenantCompanions.js`.

use dfo_items::ItemRules;
use serde_json::{json, Value};

use super::arts::SwornArts;
use super::errands::{
    errand_haul_words, errand_left_words, errand_on_world, errand_place, errand_step, errand_until, errand_words,
    new_errand, Haul, ERRAND_MAX, WON_LOYALTY,
};
use super::events::{revenant_event, revenant_moment_event, Words};
use super::feud::{
    is_devoted, may_betray, moved_loyalty, same_kin, BETRAY_HEALTH, DEVOTED_BLOWS, LOYALTY_CALLED,
    LOYALTY_KIN_EXECUTED, LOYALTY_KNOCKED, LOYALTY_SENT_TWICE, LOYALTY_WON,
};
use super::gear::{gear_items, gear_key_of, gear_refusal, is_gear_key};
use super::js::{self, get, i32_of, str_of, t, to_number, truthy, Arg};
use super::record::PAID_KEEP;
use super::registry::{PackRules, Registry};
use super::stars::{
    held_stars, ids_value, loyalty_move, rest_minutes, stars_of, stat_scale, stats_of, xp_errand, xp_of, xp_won,
    XP_ERRAND_LEVEL_MOST,
};

/// `REVENANT_RETINUE_MAX`: how many may be sworn at once.
pub const REVENANT_RETINUE_MAX: usize = 6;
/// `REVENANT_REST_MIN`: a knocked-out one's rest (minutes).
pub const REVENANT_REST_MIN: f64 = 480.0;
/// `SWORN_HEALTH_PER_RANK`, `SWORN_DAMAGE_PER_RANK`.
pub const SWORN_HEALTH_PER_RANK: f64 = 0.25;
pub const SWORN_DAMAGE_PER_RANK: f64 = 0.1;
/// `WILD_REVENANTS_MAX` (`src/systems/wild/wildLeaf.js`): how many stand at the player's side in the open zone.
pub const WILD_REVENANTS_MAX: usize = 1;
/// `MINUTES_PER_DAY`.
const DAY: f64 = 1440.0;

/// `revenantCompanionKey(id)`.
pub fn companion_key(id: &str) -> String {
    format!("rv:{id}")
}

/// `revenantIdOfKey(k)`.
pub fn id_of_key(k: Option<&str>) -> Option<&str> {
    k.and_then(|k| k.strip_prefix("rv:"))
}

/// What the rest of the game says the retinue stands in: the open zone's word for its one-revenant rule (`None`
/// out of the zone), `companionsWithYou()`, `COMPANION_SLOTS`, and whether the shared clock is on.
#[derive(Clone, Debug)]
pub struct Ground<'a> {
    pub wild: Option<&'a str>,
    pub used: f64,
    pub slots: f64,
    pub shared: bool,
}

/// The module's memory.
#[derive(Clone, Debug, Default)]
pub struct Retinue {
    /// `_player`: its `name` and `level` are read.
    pub player: Option<Value>,
    /// `_heldUntil`: a body held back to a wall-clock ms.
    pub held_until: Vec<(String, f64)>,
    /// `_errandWords`: the cards an errand owes.
    pub errand_words: Vec<Value>,
    /// `_wonLevel`: the level of the foe each sworn one last beat.
    pub won_level: Vec<(String, f64)>,
    /// `_levelLines`: an errand's level words.
    pub level_lines: Vec<String>,
    /// `_errandClock`: the own clock's and the raises' readings at the last wake.
    pub errand_clock: Option<(f64, f64)>,
    /// `_errandOwed`.
    pub errand_owed: f64,
    /// The arts' clocks (`src/systems/revenant/revenantArts.js`).
    pub arts: SwornArts,
}

/// `stateOf(r)`.
pub fn state_of(r: Option<&Value>) -> String {
    match get(get(r, "companion"), "state") {
        None | Some(Value::Null) => "with".into(),
        v => js::js_string(v),
    }
}

fn is_state(g: &Registry, i: usize, s: &str) -> bool {
    state_of(Some(&g.list[i])) == s
}

fn loyalty(c: &Value) -> Option<f64> {
    c.get("loyalty").and_then(Value::as_f64)
}

/// The record's sworn indices.
fn sworn(g: &Registry) -> Vec<usize> {
    (0..g.list.len())
        .filter(|&i| {
            let r = &g.list[i];
            truthy(r.get("sworn")) && !truthy(r.get("defeated")) && !truthy(r.get("gone"))
        })
        .collect()
}

/// `retinue()`: the sworn, the strongest first.
pub fn retinue(g: &Registry) -> Vec<usize> {
    let mut l = sworn(g);
    let key = |i: usize, k: &str| match g.list[i].get(k) {
        None | Some(Value::Null) if k == "swornAt" => 0.0,
        v => to_number(v),
    };
    dfo_js::sort_by(&mut l, |&a, &b| {
        let d = key(b, "rank") - key(a, "rank");
        if d != 0.0 && !d.is_nan() {
            d
        } else {
            key(a, "swornAt") - key(b, "swornAt")
        }
    });
    l
}

/// `revenantsWithYou()`.
pub fn with_you(g: &Registry) -> Vec<usize> {
    sworn(g).into_iter().filter(|&i| is_state(g, i, "with")).collect()
}

/// `revenantsAway()`.
pub fn away(g: &Registry) -> Vec<usize> {
    sworn(g).into_iter().filter(|&i| !is_state(g, i, "with")).collect()
}

/// `revenantsAbroad()`.
pub fn abroad(g: &Registry) -> Vec<usize> {
    sworn(g).into_iter().filter(|&i| is_state(g, i, "errand")).collect()
}

/// `swornAtYourSide()`: in the open zone, the first `WILD_REVENANTS_MAX`.
pub fn at_your_side(g: &Registry, wild: bool) -> Vec<usize> {
    let mut l = with_you(g);
    if wild {
        l.truncate(WILD_REVENANTS_MAX);
    }
    l
}

/// `retinueHasRoom()`.
pub fn has_room(g: &Registry) -> bool {
    sworn(g).len() < REVENANT_RETINUE_MAX
}

/// `swornPlace()`.
pub fn sworn_place(w: &Ground) -> &'static str {
    if w.used < w.slots {
        "with"
    } else {
        "away"
    }
}

/// `abroadWords(r, now)`.
pub fn abroad_words(r: Option<&Value>, now: f64, shared: bool) -> Option<String> {
    (state_of(r) == "errand").then(|| errand_words(get(get(r, "companion"), "errand"), now, shared))
}

/// `swornStarsRefusal(r)`.
pub fn stars_refusal(r: Option<&Value>) -> Option<String> {
    if !truthy(get(r, "sworn")) {
        return Some("It is no longer sworn to you.".into());
    }
    (state_of(r) == "errand").then(|| "It's away on a mission. Set its stars when it returns.".into())
}

/// A sworn one's loss of `d` as its oath bears it, its carry written to the companion.
fn loss(r: &Value, c: &mut Value, d: f64) {
    let (whole, carry) = loyalty_move(Some(r), d, Some(c));
    if let Some(x) = carry {
        c["lossCarry"] = js::num(x);
    }
    c["loyalty"] = js::num(moved_loyalty(loyalty(c), whole));
}

fn health_of(v: Option<&Value>) -> f64 {
    match v {
        Some(Value::Number(_)) => to_number(v),
        _ => f64::NAN,
    }
}

/// `rescaleBody(e, k)`: a standing body's whole by `k`, its health with it.
pub fn rescale_body(e: &mut Value, k: f64) {
    use dfo_motor::jsmath::{max, min};
    let mh = to_number(e.get("maxHealth"));
    let most = max(1.0, js::round((if mh != 0.0 && !mh.is_nan() { mh } else { 1.0 }) * k));
    let h = to_number(e.get("health"));
    let floor = if h > 0.0 { 1.0 } else { 0.0 };
    e["health"] = js::num(min(most, max(floor, (if h != 0.0 && !h.is_nan() { h } else { 0.0 }) * k)));
    e["maxHealth"] = js::num(most);
    for key in ["healthMult", "_swornWhole"] {
        if let Some(x) = e.get(key).and_then(Value::as_f64).filter(|x| x.is_finite()) {
            e[key] = js::num(x * k);
        }
    }
}

/// `applySwornStrength(entity, r, { fresh })` without its last step (`applySwornGear`, the caller's).
pub fn apply_strength(entity: &mut Value, r: &Value, fresh: bool) {
    let rank = f64::from(i32_of(r.get("rank")).max(1));
    let stars = stats_of(Some(r));
    let star_health = stat_scale(&stars, "health");
    let whole = (1.0 + SWORN_HEALTH_PER_RANK * rank) * star_health;
    let was = match entity.get("healthMult") {
        None | Some(Value::Null) => 1.0,
        v => to_number(v),
    };
    let mult = || was;
    if fresh {
        let mh = to_number(entity.get("maxHealth"));
        let mh = if mh != 0.0 && !mh.is_nan() { mh } else { 1.0 };
        let most = dfo_motor::jsmath::max(1.0, js::round(mh * (1.0 + SWORN_HEALTH_PER_RANK * rank) * star_health));
        entity["maxHealth"] = js::num(most);
        entity["healthMult"] = js::num(mult() * whole);
        entity["health"] = js::num(most);
    } else if !entity.get("_swornWhole").and_then(Value::as_f64).is_some_and(f64::is_finite) {
        entity["healthMult"] = js::num(mult() * whole);
    }
    entity["_swornWhole"] = js::num(whole);
    let devoted = if is_devoted(r.pointer("/companion/loyalty")) { DEVOTED_BLOWS } else { 1.0 };
    entity["damageScale"] = js::num((1.0 + SWORN_DAMAGE_PER_RANK * rank) * devoted * stat_scale(&stars, "blows"));
    entity["revenant"] = json!({ "id": r.get("id"), "name": r.get("name"), "rank": js::num(rank), "sworn": true });
}

impl Retinue {
    fn player_name(&self) -> Option<String> {
        self.player.as_ref().and_then(|p| str_of(p.get("name"))).map(str::to_string)
    }

    /// `holdSworn(id, ms)` at the wall clock `wall`.
    pub fn hold(&mut self, id: &str, ms: f64, wall: f64) {
        if id.is_empty() {
            return;
        }
        self.held_until.retain(|(k, _)| k != id);
        self.held_until.push((id.into(), wall + ms));
    }

    /// `held(id)` at the wall clock `wall`: a held body, forgotten once its time is past.
    pub fn held(&mut self, id: &str, wall: f64) -> bool {
        let Some(k) = self.held_until.iter().position(|(x, _)| x == id) else { return false };
        if wall < self.held_until[k].1 {
            return true;
        }
        self.held_until.remove(k);
        false
    }

    /// `forgetSwornMember(id)`: every one (`None`, a load) forgets the words owed, the clock's reading and the arts'
    /// clocks. A single member is the companion layer's own.
    pub fn forget(&mut self, id: Option<&str>) {
        if id.is_none() {
            let player = self.player.take();
            *self = Retinue { player, ..Default::default() };
        }
    }

    /// `restUntil(r, now)`: when a resting one is fit, never more than a rest away (written back when it was).
    pub fn rest_until(&self, g: &mut Registry, i: usize, now: f64) -> f64 {
        let r = &g.list[i];
        let mut until = match r.pointer("/companion/until") {
            None | Some(Value::Null) => 0.0,
            v => to_number(v),
        };
        let most = rest_minutes(Some(r), REVENANT_REST_MIN);
        if state_of(Some(r)) == "resting" && now.is_finite() && until - now > most {
            until = now + most;
            g.list[i]["companion"]["until"] = js::num(until);
            if self.player.is_some() {
                if let Some(id) = str_of(g.list[i].get("id")).filter(|s| !s.is_empty()).map(str::to_string) {
                    g.companion_update(&id, now, &mut |c| {
                        c["until"] = js::num(until);
                        false
                    });
                }
            }
        }
        until
    }

    /// `callRefusal(r, now)`: why it cannot come to the player's side now, or `None`.
    pub fn call_refusal(&self, g: &mut Registry, id: &str, now: f64, w: &Ground) -> Option<String> {
        let Some(i) = g.index_of(id).filter(|&i| truthy(g.list[i].get("sworn"))) else {
            return Some("It is no longer sworn to you.".into());
        };
        let st = state_of(Some(&g.list[i]));
        if st == "with" {
            return None;
        }
        if st == "resting" && now < self.rest_until(g, i, now) {
            return Some("Still recovering.".into());
        }
        if st == "errand" {
            let e = g.list[i].pointer("/companion/errand");
            let left = errand_left_words(errand_until(e, now), now, w.shared);
            return Some(t("Abroad, {left}.", &[("left", left.into())]));
        }
        if let Some(word) = w.wild.filter(|_| with_you(g).len() >= WILD_REVENANTS_MAX) {
            return Some(word.to_string());
        }
        (w.used >= w.slots).then(|| format!("Your companions are full ({}).", js::num_string(w.slots)))
    }

    /// `callRevenant(id, now)`: `Err` the refusal's words; `Ok` it comes (the JS then tells the host `arrive`).
    pub fn call(&self, g: &mut Registry, id: &str, now: f64, w: &Ground) -> Result<(), String> {
        if let Some(why) = self.call_refusal(g, id, now, w) {
            return Err(why);
        }
        let rest = g.by_id(id).map_or(0.0, |r| stats_of(Some(r)).get("rest"));
        g.companion_update(id, now, &mut |c| {
            c["state"] = json!("with");
            c["until"] = Value::Null;
            if truthy(c.get("rested")) {
                c["rested"] = json!(false);
                c["loyalty"] = js::num(moved_loyalty(loyalty(c), js::round(LOYALTY_CALLED * (1.0 - rest))));
            }
            false
        });
        Ok(())
    }

    /// `sendRevenantAway(id, { now, byYou })`: a second sending by the player in a day costs it.
    pub fn send_away(&mut self, g: &mut Registry, id: &str, now: f64, by_you: bool) -> bool {
        let Some(r) = g.by_id(id).filter(|r| truthy(r.get("sworn")) && state_of(Some(r)) == "with").cloned() else {
            return false;
        };
        g.companion_update(id, now, &mut |c| {
            c["state"] = json!("away");
            if !by_you {
                return false;
            }
            let day = (now / DAY).floor();
            if c.get("sentDay").and_then(Value::as_f64) == Some(day) {
                loss(&r, c, LOYALTY_SENT_TWICE);
            }
            c["sentDay"] = js::num(day);
            false
        });
        true
    }

    /// `releaseRevenant(id)`: its oath given back. Answers its pack and kit, for the player's pack (gold to the
    /// purse); `None` when it may not be released (not sworn, or abroad).
    pub fn release(&mut self, g: &mut Registry, id: &str, now: f64) -> Option<Vec<Value>> {
        let r = g.by_id(id).filter(|r| truthy(r.get("sworn")))?;
        if state_of(Some(r)) == "errand" {
            return None;
        }
        let mut items: Vec<Value> =
            r.pointer("/companion/items").and_then(Value::as_array).cloned().unwrap_or_default();
        items.extend(gear_items(r.pointer("/companion/gear")));
        g.companion_update(id, now, &mut |_| true);
        self.arts.forget(Some(id));
        Some(if self.player.is_some() { items } else { vec![] })
    }

    /// `errandRefusal(r, now)`.
    pub fn errand_refusal(&self, g: &mut Registry, id: &str, now: f64) -> Option<String> {
        let Some(i) = g.index_of(id).filter(|&i| truthy(g.list[i].get("sworn"))) else {
            return Some("It is no longer sworn to you.".into());
        };
        let st = state_of(Some(&g.list[i]));
        if st == "errand" {
            return Some("It is already abroad.".into());
        }
        if st == "resting" && now < self.rest_until(g, i, now) {
            return Some("Still recovering.".into());
        }
        (abroad(g).len() >= ERRAND_MAX).then(|| {
            t("{n} of your sworn are abroad already, the most allowed at once.", &[("n", Arg::N(ERRAND_MAX as f64))])
        })
    }

    /// `sendOnErrand(id, place, venture, { now, seed, world })`: `Err` the refusal's words. `own` and `raised` are
    /// the clocks' readings (`ownMinutes()`, `raisedMinutes()`). The JS then books it with the home (`errandBook`).
    #[allow(clippy::too_many_arguments)]
    pub fn send_on_errand(
        &mut self,
        g: &mut Registry,
        id: &str,
        place: Option<&str>,
        venture: Option<&str>,
        now: f64,
        seed: Option<&Value>,
        world: f64,
        clocks: (f64, f64),
        shared: bool,
        rolls: &mut dyn FnMut() -> f64,
    ) -> Result<(), String> {
        if let Some(why) = self.errand_refusal(g, id, now) {
            return Err(why);
        }
        let e = new_errand(g.by_id(id), place, venture, now, seed, world)
            .ok_or_else(|| "It knows no such errand.".to_string())?;
        let set = e.clone();
        let i = g
            .companion_update(id, now, &mut |c| {
                c["state"] = json!("errand");
                c["errand"] = set.clone();
                c["until"] = Value::Null;
                c["rested"] = json!(false);
                false
            })
            .ok_or_else(|| "It is no longer sworn to you.".to_string())?;
        self.errand_clock.get_or_insert(clocks);
        let pname = errand_place(place).map(|p| p.name);
        let city = e.get("city").filter(|c| truthy(Some(c)));
        let where_ = match city {
            Some(c) => t(
                "{city}, in {province}",
                &[("city", js::js_string(Some(c)).into()), ("province", pname.unwrap_or("").into())],
            ),
            None => pname.unwrap_or("").to_string(),
        };
        let left = errand_left_words(to_number(e.get("until")), now, shared);
        let body = t("It sets out for {where}, {left}.", &[("where", where_.into()), ("left", left.into())]);
        let ev = revenant_moment_event(
            "dismiss",
            &g.list[i],
            self.player_name().as_deref(),
            Some(&body),
            None,
            rolls,
            None,
            Some("errand"),
        );
        self.errand_words.push(ev);
        Ok(())
    }

    /// `recallFromErrand(id, now)`: back at once with nothing, worn from the road. The JS then calls the home's
    /// booking off (`errandCall`).
    pub fn recall(&self, g: &mut Registry, id: &str, now: f64) -> bool {
        let Some(r) = g.by_id(id).filter(|r| truthy(r.get("sworn")) && state_of(Some(r)) == "errand") else {
            return false;
        };
        let rest = rest_minutes(Some(r), REVENANT_REST_MIN);
        g.companion_update(id, now, &mut |c| {
            c["state"] = json!("resting");
            c["errand"] = Value::Null;
            c["until"] = js::num(now + rest);
            c["worn"] = json!(true);
            false
        });
        true
    }

    /// `levelWords(r, was)`: the level it reached, or `None`.
    fn level_words(g: &Registry, id: &str, given: Option<&Value>, was: f64) -> Option<String> {
        let s = stars_of(Some(g.by_id(id)?));
        let level = to_number(s.get("level"));
        if level <= was {
            return None;
        }
        let n = (to_number(s.get("points")) - to_number(s.get("set"))).max(1.0);
        Some(t(
            "{given} reaches level {level}. Set its new {n, plural, one {star} other {# stars}} on the Companions page.",
            &[("given", js::js_string(given).into()), ("level", Arg::N(level)), ("n", Arg::N(n))],
        ))
    }

    /// `returnFromErrand(id, now)` with the haul the home answered (`None`: not yet - it stays abroad).
    /// `count_label` is `materialCountLabel`. Answers the haul; the JS then delivers it (`deliverHaul`).
    pub fn return_from_errand<'h>(
        &mut self,
        g: &mut Registry,
        id: &str,
        now: f64,
        haul: Option<&'h Haul>,
        count_label: &dyn Fn(&str, f64) -> String,
    ) -> Option<&'h Haul> {
        let r = g.by_id(id)?.clone();
        let e = r.pointer("/companion/errand").filter(|e| truthy(Some(e)))?.clone();
        if self.player.is_none() || !truthy(r.get("sworn")) || state_of(Some(&r)) != "errand" {
            return None;
        }
        let haul = haul?;
        let was = to_number(stars_of(Some(&r)).get("level"));
        let rest = rest_minutes(Some(&r), REVENANT_REST_MIN);
        let p = errand_place(str_of(e.get("place")));
        let seed = e.get("seed").cloned().unwrap_or(Value::Null);
        let road = match e.pointer("/sky/road") {
            None | Some(Value::Null) => 0.0,
            v => to_number(v),
        };
        g.companion_update(id, now, &mut |c| {
            c["errand"] = Value::Null;
            let list = c.get("paid").and_then(Value::as_array).cloned();
            let paid = list.as_ref().is_some_and(|l| l.iter().any(|x| same_value_zero(x, &seed)));
            if haul.won {
                c["state"] = json!("away");
                c["worn"] = json!(false);
                if !paid {
                    c["loyalty"] = js::num(moved_loyalty(loyalty(c), WON_LOYALTY));
                }
            } else {
                c["state"] = json!("resting");
                c["until"] = js::num(now + rest);
                c["health"] = Value::Null;
                c["worn"] = json!(true);
            }
            if !paid && was < f64::from(XP_ERRAND_LEVEL_MOST) {
                let x = xp_errand(p.map(|p| p.days), p.map(|p| p.danger), haul.won, road);
                c["xp"] = js::num(xp_of(Some(&js::num(xp_of(c.get("xp")) + x))));
            }
            if !paid {
                let mut l = list.clone().unwrap_or_default();
                l.push(seed.clone());
                let skip = l.len().saturating_sub(PAID_KEEP);
                c["paid"] = Value::Array(l.split_off(skip));
            }
            false
        });
        if let Some(line) = Self::level_words(g, id, r.get("given"), was) {
            self.level_lines.push(line);
        }
        let place = p.map_or("", |p| p.name);
        let words = errand_haul_words(haul, count_label);
        let args = [("place", Arg::from(place)), ("haul", Arg::from(words))];
        let body = if haul.won {
            t("Back from {place} with {haul}.", &args)
        } else {
            t("Back, hurt, from {place} with {haul}. It must recover.", &args)
        };
        let line = t("{name}: {body}", &[("name", js::js_string(r.get("name")).into()), ("body", body.clone().into())]);
        let src = g.by_id(id).cloned().unwrap_or(r);
        self.errand_words.push(revenant_event(
            "errand_back",
            Some(&src),
            &Words { speech: None, body: Some(body), line },
            None,
        ));
        Some(haul)
    }

    /// `chargeErrands(now, { own, raised, online, world })`: each errand abroad carried on by one wake.
    pub fn charge_errands(&mut self, g: &mut Registry, now: f64, own: f64, raised: f64, online: bool, world: f64) {
        let mut push = 0.0;
        match self.errand_clock.as_mut() {
            None => self.errand_clock = Some((own, raised)),
            Some(clock) => {
                if own.is_finite() && clock.0.is_finite() {
                    let up = if raised >= clock.1 { raised - clock.1 } else { 0.0 };
                    self.errand_owed += errand_step(own - clock.0, up, online);
                    push = self.errand_owed.floor();
                    self.errand_owed -= push;
                }
                *clock = (own, raised);
            }
        }
        let on_world = online && world.is_finite();
        for i in sworn(g) {
            if !is_state(g, i, "errand") || !truthy(g.list[i].pointer("/companion/errand")) {
                continue;
            }
            let e = &mut g.list[i]["companion"]["errand"];
            if on_world {
                let due_int = e.get("due").and_then(Value::as_f64).is_some_and(|d| d.is_finite() && d.trunc() == d);
                let (due, until) = if due_int {
                    errand_on_world(Some(e), now, world)
                } else {
                    let mut x = e.clone();
                    x["until"] = js::num(errand_until(Some(e), now - push) + push);
                    errand_on_world(Some(&x), now, world)
                };
                e["due"] = js::num(due);
                if !js::strict_eq(Some(&js::num(until)), e.get("until")) {
                    e["until"] = js::num(until);
                }
                continue;
            }
            let until = errand_until(Some(e), now - push) + push;
            if !js::strict_eq(Some(&js::num(until)), e.get("until")) && until.is_finite() && until.trunc() == until {
                e["until"] = js::num(until);
            }
        }
    }

    /// `revenantParty().wake(now)`: errands carried on and brought home (`haul_for(r)` the home's answer for one
    /// due back), then each one rested enough woken. Answers the cards and lines it owes, in order, and the ids
    /// woken (the JS's `onWake`).
    #[allow(clippy::too_many_arguments)]
    #[allow(clippy::type_complexity)]
    pub fn wake(
        &mut self,
        g: &mut Registry,
        now: f64,
        clocks: (f64, f64),
        online: bool,
        world: f64,
        haul_for: &mut dyn FnMut(&Value) -> Option<Haul>,
        count_label: &dyn Fn(&str, f64) -> String,
    ) -> (Vec<Value>, Vec<String>, Vec<String>) {
        self.charge_errands(g, now, clocks.0, clocks.1, online, world);
        for i in sworn(g) {
            let r = &g.list[i];
            let e = r.pointer("/companion/errand");
            if state_of(Some(r)) == "errand" && truthy(e) && now >= to_number(e.and_then(|e| e.get("until"))) {
                let id = js::js_string(r.get("id"));
                let haul = haul_for(r);
                self.return_from_errand(g, &id, now, haul.as_ref(), count_label);
            }
        }
        let words = std::mem::take(&mut self.errand_words);
        let lines = std::mem::take(&mut self.level_lines);
        let mut woke = Vec::new();
        for i in sworn(g) {
            if is_state(g, i, "resting") && now >= self.rest_until(g, i, now) {
                let id = js::js_string(g.list[i].get("id"));
                g.companion_update(&id, now, &mut |c| {
                    c["state"] = json!("away");
                    c["until"] = Value::Null;
                    c["health"] = Value::Null;
                    c["rested"] = json!(!truthy(c.get("worn")));
                    c["worn"] = json!(false);
                    false
                });
                woke.push(id);
            }
        }
        (words, lines, woke)
    }

    /// `revenantParty().knock(boat, id, now)`: knocked out at the player's side, resting a rest's length.
    pub fn knock(&self, g: &mut Registry, id: &str, now: f64) -> bool {
        let Some(r) = g.by_id(id).filter(|r| truthy(r.get("sworn")) && state_of(Some(r)) == "with").cloned() else {
            return false;
        };
        let rest = rest_minutes(Some(&r), REVENANT_REST_MIN);
        g.companion_update(id, now, &mut |c| {
            c["state"] = json!("resting");
            c["until"] = js::num(now + rest);
            c["health"] = Value::Null;
            loss(&r, c, LOYALTY_KNOCKED);
            false
        });
        true
    }

    /// `revenantParty().hurt(boat, id, health, maxHealth)`: the body's numbers kept, without a revision.
    pub fn hurt(g: &mut Registry, id: &str, health: f64, max_health: f64) {
        let Some(i) = g.index_of(id) else { return };
        let Some(c) = g.list[i].get_mut("companion").filter(|c| truthy(Some(c))) else { return };
        if health_of(c.get("health")) == health && health_of(c.get("maxHealth")) == max_health {
            return;
        }
        let m = if max_health != 0.0 && !max_health.is_nan() { max_health } else { health };
        c["health"] = if health.is_finite() && health > 0.0 { js::num(health.min(m)) } else { Value::Null };
        c["maxHealth"] = if max_health.is_finite() && max_health > 0.0 { js::num(max_health) } else { Value::Null };
    }

    /// `revenantParty().isAshore(boat, id)`.
    pub fn is_ashore(g: &Registry, id: &str) -> bool {
        g.by_id(id).is_some_and(|r| truthy(r.get("sworn")) && state_of(Some(r)) == "with")
    }

    /// `swornFightWon(id)`: +3 and its XP by the foe's level (`won_level`). Answers the record and its level words.
    pub fn fight_won(&mut self, g: &mut Registry, id: &str, now: f64) -> (Option<usize>, Option<String>) {
        let was = to_number(stars_of(g.by_id(id)).get("level"));
        let at = self.won_level.iter().position(|(k, _)| k == id);
        let xp = xp_won(at.map_or(1.0, |k| self.won_level.remove(k).1));
        let out = g.companion_update(id, now, &mut |c| {
            c["loyalty"] = js::num(moved_loyalty(loyalty(c), LOYALTY_WON));
            c["xp"] = js::num(xp_of(Some(&js::num(xp_of(c.get("xp")) + xp))));
            false
        });
        let lifted = out.and_then(|i| Self::level_words(g, id, g.list[i].get("given").cloned().as_ref(), was));
        (out, lifted)
    }

    /// `swornWitness(mobileType)`: each one of the same kin at the player's side whose body stands here loses
    /// loyalty. Answers those it cost.
    pub fn witness(
        g: &mut Registry,
        mobile_type: Option<&Value>,
        standing: &dyn Fn(&str) -> bool,
        now: f64,
    ) -> Vec<String> {
        let mut out = Vec::new();
        for i in with_you(g) {
            let r = g.list[i].clone();
            let id = js::js_string(r.get("id"));
            if !same_kin(r.get("mobileType"), mobile_type) || !standing(&id) {
                continue;
            }
            if g.companion_update(&id, now, &mut |c| {
                loss(&r, c, LOYALTY_KIN_EXECUTED);
                false
            })
            .is_some()
            {
                out.push(id);
            }
        }
        out
    }

    /// `devotedWithYou()`.
    pub fn devoted_with_you(g: &Registry, standing: &dyn Fn(&str) -> bool) -> Option<usize> {
        with_you(g).into_iter().find(|&i| {
            let r = &g.list[i];
            is_devoted(r.pointer("/companion/loyalty")) && standing(&js::js_string(r.get("id")))
        })
    }

    /// `betrayalStep(entity, after)`: a hurt that leaves the player under `BETRAY_HEALTH` turns the first one at
    /// their side that may betray. Answers its index; the JS then tells the host `betray`.
    #[allow(clippy::too_many_arguments)]
    pub fn betrayal_step(
        g: &mut Registry,
        entity: &Value,
        after: f64,
        standing: &dyn Fn(&str) -> bool,
        held: bool,
        now: f64,
        rolls: &mut dyn FnMut() -> f64,
        p: &PackRules,
    ) -> Option<usize> {
        let max = to_number(entity.get("maxHealth"));
        let max = if max != 0.0 && !max.is_nan() { max } else { 1.0 };
        if !truthy(entity.get("isPlayer"))
            || truthy(entity.get("peer"))
            || after.is_nan()
            || after <= 0.0
            || after >= max * BETRAY_HEALTH
        {
            return None;
        }
        let i = with_you(g)
            .into_iter()
            .find(|&i| may_betray(Some(&g.list[i])) && standing(&js::js_string(g.list[i].get("id"))))?;
        g.betrays(i, held, now, rolls, p).map(|_| i)
    }

    /// `setSwornStars(id, ids)`: its sky set; the companion's carried whole rescaled by its health's new share.
    /// `body` is its standing body, rescaled and its strength laid on (the caller lays its gear after). `Err` the
    /// refusal's words.
    pub fn set_stars(
        &self,
        g: &mut Registry,
        id: &str,
        ids: Option<&Value>,
        body: Option<&mut Value>,
        now: f64,
    ) -> Result<Vec<&'static str>, String> {
        let r = g.by_id(id).cloned();
        if let Some(why) = stars_refusal(r.as_ref()) {
            return Err(why);
        }
        let r = r.unwrap_or(Value::Null);
        let before = stat_scale(&stats_of(Some(&r)), "health");
        let set = held_stars(ids, to_number(stars_of(Some(&r)).get("points")));
        let mut after = r.clone();
        after["companion"]["stars"] = ids_value(&set);
        let k = stat_scale(&stats_of(Some(&after)), "health") / before;
        g.companion_update(id, now, &mut |c| {
            c["stars"] = ids_value(&set);
            let mh = to_number(c.get("maxHealth"));
            if k != 1.0 && mh > 0.0 {
                let most = dfo_motor::jsmath::max(1.0, js::round(mh * k));
                c["maxHealth"] = js::num(most);
                let h = to_number(c.get("health"));
                if h > 0.0 {
                    c["health"] = js::num(dfo_motor::jsmath::min(most, dfo_motor::jsmath::max(1.0, h * k)));
                }
            }
            false
        });
        if let Some(b) = body {
            if k != 1.0 {
                rescale_body(b, k);
            }
            if let Some(r) = g.by_id(id) {
                apply_strength(b, r, false);
            }
        }
        Ok(set)
    }

    /// `giveSwornGear(id, item, { kindName })`'s record part: `Ok` the piece it wore there before (for the pack).
    /// `store_refusal` is `wildStoreRefusal()`; `worn` whether the player wears the piece, `in_pack` whether it is in
    /// their pack (the caller takes it out on `Ok`).
    #[allow(clippy::too_many_arguments)]
    pub fn give_gear(
        &self,
        g: &mut Registry,
        rules: &ItemRules,
        id: &str,
        item: &Value,
        kind_name: Option<&str>,
        store_refusal: Option<String>,
        worn: bool,
        in_pack: bool,
        now: f64,
    ) -> Result<Option<Value>, String> {
        let Some(r) = g.by_id(id).filter(|_| self.player.is_some()) else {
            return Err("It is no longer sworn to you.".into());
        };
        let key = gear_key_of(rules, Some(item)).map(str::to_string);
        if let Some(why) = gear_refusal(rules, Some(r), Some(item), None, kind_name).or(store_refusal) {
            return Err(why);
        }
        if worn {
            return Err("You are wearing it.".into());
        }
        if !in_pack {
            return Err("It is not in your pack.".into());
        }
        let key = key.unwrap_or_else(|| "undefined".into());
        let mut was = None;
        g.companion_update(id, now, &mut |c| {
            if c.get("gear").is_none_or(Value::is_null) {
                c["gear"] = json!({});
            }
            was = c["gear"].get(&key).filter(|v| !v.is_null()).cloned();
            c["gear"][key.as_str()] = item.clone();
            false
        });
        Ok(was)
    }

    /// `takeSwornGear(id, key)`'s record part: the pieces handed back (a shield first when its weapon goes).
    pub fn take_gear(&self, g: &mut Registry, id: &str, key: &str, now: f64) -> Vec<Value> {
        let Some(r) = g.by_id(id) else { return vec![] };
        let gear = r.pointer("/companion/gear");
        if self.player.is_none()
            || !truthy(r.get("sworn"))
            || state_of(Some(r)) == "errand"
            || !is_gear_key(key)
            || !truthy(get(gear, key))
        {
            return vec![];
        }
        let keys: &[&str] = if key == "weapon" && truthy(get(gear, "shield")) { &["shield", "weapon"] } else { &[key] };
        let mut back = Vec::new();
        g.companion_update(id, now, &mut |c| {
            for k in keys {
                if let Some(x) = c.get("gear").and_then(|g| g.get(*k)).filter(|x| truthy(Some(x))) {
                    back.push(x.clone());
                }
                if let Some(o) = c.get_mut("gear").and_then(Value::as_object_mut) {
                    o.remove(*k);
                }
            }
            false
        });
        back
    }
}

/// `Array.prototype.includes`' SameValueZero on JSON values.
fn same_value_zero(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Value::Array(_), _) | (Value::Object(_), _) => false,
        _ => a == b,
    }
}
