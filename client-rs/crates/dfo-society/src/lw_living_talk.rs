//! What the living town says and remembers (livingTown.js `speech`, `greetingFor`, `lineCtx`, `deedNews` and the
//! player's acts): a circle's line, an incident's, a small voice, a word to the player passing close; the town's
//! news of its road, its deeds, its chapters and its trade; and the deeds the player does among its people.
//!
//! CLIENT-DECIDES: the player's deeds are noted on the client's own word, and no server checks them: a crime
//! (`caught`, livingTown.js:1859), a resident cut down and kept dead (`slain`, :1911, through `slay`), a watchman
//! dead by another hand (`killed`, :1930), a blow at the watch (`struck`, :1941), the witnesses of each
//! (`witnesses`, :1874), a word's regard (`talked`, :1850; `toned`, :1954) and a keepsake handed home (`moment`,
//! :2018, its `saved` and `helped` notes and the town's tale).

use crate::lw_carried::{carried_news, heard_of, regard_with_repute, repute_kind, repute_of};
use crate::lw_census::Resident;
use crate::lw_day_plan::DAY_MIN;
use crate::lw_keepsake::keepsake_for;
use crate::lw_lines::fill_line;
use crate::lw_lines::{
    first_name_of, keyed, watch_band, NewsItem, CHAPTER_EVENT_NEWS, CHAPTER_NEWS, CHAPTER_NEWS_DAYS, HEARD_GREETINGS,
    LIVING_GREETINGS, LIVING_KEEPSAKE, TOWN_ECON_NEWS, TOWN_ECON_NEWS_DAYS, WATCH_GREETINGS,
};
use crate::lw_lives::place_key_of;
use crate::lw_living_town::*;
use crate::lw_meetups::{circle_line, line_minutes, LineCtx};
use crate::lw_relations_full::TurnAt;
use crate::lw_seed::{lw_seed, text_seed};
use crate::lw_stir::{small_voice, stir_line, StirCtx, VoiceCtx, VoiceEntry};
use crate::lw_trips::NEWS_DAYS;
use crate::town_js::{hypot, u32_of};
use crate::town_tables::building as bt;
use serde_json::{json, Value};
use std::collections::HashSet;

/// What the town's talk knows at a minute (`lineCtx`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TownCtx {
    pub town: Option<String>,
    pub region: Option<String>,
    pub weather: Option<String>,
    pub hour: f64,
    pub news: Option<Vec<Value>>,
    pub places: Option<Vec<String>>,
    pub player: String,
}

impl TownCtx {
    /// The meetings' own reading of it.
    pub fn line_ctx(&self) -> LineCtx {
        LineCtx {
            town: self.town.clone(),
            region: self.region.clone(),
            places: self.places.clone().unwrap_or_default(),
            weather: self.weather.clone(),
            news: self.news.iter().flatten().map(news_item).collect(),
            player: Some(self.player.clone()),
            ..LineCtx::default()
        }
    }
}

/// A news record as the talk's scripts read it.
pub fn news_item(v: &Value) -> NewsItem {
    let b = |k: &str| {
        v.get(k).is_some_and(|x| match x {
            Value::Bool(b) => *b,
            Value::Null => false,
            Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0),
            Value::String(s) => !s.is_empty(),
            _ => true,
        })
    };
    let s = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    let o = |k: &str| v.get(k).and_then(Value::as_str).map(String::from);
    NewsItem {
        kind: s("kind"),
        dive: b("dive"),
        helped: b("helped"),
        seen: b("seen"),
        sea: b("sea"),
        watch: b("watch"),
        kin: b("kin"),
        chapter: b("chapter"),
        econ: b("econ"),
        carried: b("carried"),
        who: s("who"),
        foe: s("foe"),
        place: s("place"),
        house: o("house"),
        guild: o("guild"),
        from: o("from"),
    }
}

/// A line said on the street: the row whose body says it, its words, and whether talked, shouted or sung.
#[derive(Clone, Debug, PartialEq)]
pub struct Said {
    pub row: usize,
    pub text: String,
    pub kind: &'static str,
}

fn vstr(v: &Value, k: &str) -> String {
    v.get(k).and_then(Value::as_str).unwrap_or("").to_string()
}

impl LivingTown {
    /// `chapterNews(t)`: a news item for each chapter of its guild halls and temples not Steady, on its days.
    pub fn chapter_news(&self, t: f64) -> Vec<Value> {
        if !self.host.has_chapters() {
            return Vec::new();
        }
        let mut out = Vec::new();
        for f in town_chapters(&self.places, &self.buildings, true) {
            let w = lw_seed(&[self.town.map_id, f, f64::from(0x63686170_u32)]) % 7;
            if !self.told_today(t, w, CHAPTER_NEWS_DAYS) {
                continue;
            }
            let Some(c) = self.host.chapter_of(f) else { continue };
            let event = c.event.clone().filter(|e| keyed(CHAPTER_EVENT_NEWS, e).is_some());
            let kind = if c.shut { Some("shut".to_string()) } else { event.or(c.band.clone()) };
            let Some(kind) = kind.filter(|k| !k.is_empty()) else { continue };
            if keyed(CHAPTER_EVENT_NEWS, &kind).is_some() || keyed(CHAPTER_NEWS, &kind).is_some() {
                out.push(json!({ "kind": kind, "chapter": true, "guild": c.name, "who": "", "foe": "", "place": "" }));
            }
        }
        out
    }

    /// `econNews(t)`: the town's band's news on its days; none for a band the talk has no words for.
    pub fn econ_news(&self, t: f64) -> Vec<Value> {
        let Some(kind) = self.host.econ_band_of().map(|b| b.to_lowercase()) else { return Vec::new() };
        if kind.is_empty() || keyed(TOWN_ECON_NEWS, &kind).is_none() {
            return Vec::new();
        }
        let w = lw_seed(&[self.town.map_id, f64::from(0x65636f6e_u32)]) % 7;
        if !self.told_today(t, w, TOWN_ECON_NEWS_DAYS) {
            return Vec::new();
        }
        vec![json!({ "kind": kind, "econ": true, "who": "", "foe": "", "place": "" })]
    }

    /// A word to the player passing close, at most once in GREET_REST_MIN of the clock.
    pub(crate) fn greet(&mut self, res: &Res, row: usize, dist: f64, stopped: bool) {
        if dist > GREET_RANGE || self.in_circle.contains_key(&res.id) || self.stirring(&res.id) {
            return;
        }
        if let Some(&(t, said)) = self.greeted.get(&res.id) {
            if self.now >= t && self.now - t < GREET_REST_MIN && (said || !stopped) {
                return;
            }
        }
        let text = self.greeting_for(res, self.now, stopped);
        self.greeted.insert(res.id.clone(), (self.now, text.is_some()));
        let Some(text) = text else { return };
        let now = self.real_now;
        self.greetings.retain(|g| g.row != row && g.until > now);
        self.greetings.push(Greeting { row, text, until: now + GREET_S });
    }

    /// `greetingFor(res, t, stopped)`: a friend's word by name, an enemy's cold one, a known face's plain, a
    /// stranger's now and then (always when the player stops) - else none. A word said notes them seen.
    pub fn greeting_for(&mut self, res: &Res, t: f64, stopped: bool) -> Option<String> {
        let day = self.day_of(t);
        let standing = self.host.relations().map_or("neutral", |r| r.standing(&res.id, day));
        let cold = standing == "enemy" || standing == "hostile";
        let law = if !cold && res.guard && self.entry_of(res, t).is_some_and(|a| a.e.duty()) {
            self.host.legal_standing(self.town.region)
        } else {
            None
        };
        let known = self.host.relations().is_some_and(|r| r.known(&res.id));
        let (table, key) = match law {
            Some((rep, k)) => (WATCH_GREETINGS, watch_band(rep, k)),
            None if standing == "friend" => (LIVING_GREETINGS, "friend"),
            None if cold => (LIVING_GREETINGS, "enemy"),
            None if known => (LIVING_GREETINGS, "known"),
            None => (LIVING_GREETINGS, "stranger"),
        };
        let stranger = law.is_none() && key == "stranger";
        let seldom = stranger || (law.is_some() && key == "citizen");
        let id = f64::from(text_seed(&res.id));
        if seldom && !stopped && !lw_seed(&[id, t.floor()]).is_multiple_of(4) {
            return None;
        }
        if let Some(rel) = self.host.relations_mut() {
            rel.seen(&res.id, day);
        }
        let deeds = if stranger { self.repute_at(t).1 } else { Vec::new() };
        let deed = if stranger {
            heard_of(&deeds, f64::from(lw_seed(&[id, (t / 7.0).floor(), f64::from(0x68656172_u32)])))
        } else {
            None
        };
        let said = match deed.and_then(repute_kind) {
            Some(k) => keyed(HEARD_GREETINGS, k).unwrap_or(&[]),
            None => keyed(table, key).unwrap_or(&[]),
        };
        if said.is_empty() {
            return None;
        }
        let line = said[lw_seed(&[id, (t / 7.0).floor()]) as usize % said.len()];
        let player = self.host.player_name().unwrap_or_default();
        let town = self.town_name.clone().unwrap_or_default();
        let mut ctx: Vec<(&str, String)> = vec![("player", player), ("town", town)];
        if let Some(d) = deed {
            let who = vstr(d, "who");
            let who = if vstr(d, "kind") == "routed" { who } else { first_name_of(&who).to_string() };
            ctx.push(("who", who));
            ctx.push(("foe", vstr(d, "foe")));
            ctx.push(("place", vstr(d, "place")));
        }
        let pairs: Vec<(&str, &str)> = ctx.iter().map(|(k, v)| (*k, v.as_str())).collect();
        Some(fill_line(line, &pairs))
    }

    /// `speech(eye, range)`: what is being said on the street this moment - each talking circle's line, an
    /// incident's, the words to the player, a small voice - of those standing within `range` of `eye`.
    pub fn speech(&mut self, eye: [f64; 3], range: f64) -> Vec<Said> {
        let mut out = Vec::new();
        let rate = self.base_rate();
        let line_min = line_minutes(rate);
        let tctx = self.line_ctx(self.now);
        let lctx = tctx.line_ctx();
        let places: Vec<&str> = tctx.places.iter().flatten().map(String::as_str).collect();
        let now = self.now;
        let real_now = self.real_now;
        self.greetings.retain(|g| g.until > real_now);
        if self.scripts.len() > 4096 {
            self.scripts.clear();
        }
        let standing: HashSet<String> = self
            .pool
            .iter()
            .filter(|r| r.visible && !r.body.moving && r.flee.is_none())
            .filter_map(|r| r.res.as_ref().map(|x| x.id.clone()))
            .collect();
        let on_street: HashSet<String> = self
            .pool
            .iter()
            .filter(|r| r.visible && r.flee.is_none())
            .filter_map(|r| r.res.as_ref().map(|x| x.id.clone()))
            .collect();
        for i in 0..self.pool.len() {
            let row = &self.pool[i];
            if !row.visible || row.flee.is_some() {
                continue;
            }
            let Some(res) = row.res.clone() else { continue };
            let p = row.body.pos;
            let moving = row.body.moving;
            if hypot(p[0] - eye[0], p[2] - eye[2]) > range {
                continue;
            }
            let id = res.id.clone();
            let own = self.in_stir(&id).map(|x| x.inc.clone());
            let inc = own.clone().or_else(|| self.stir_voice.get(&id).cloned());
            if let Some(inc) = inc {
                let gate = inc.inc.kind == "gate" || inc.inc.kind == "challenge";
                let home = if gate { inc.inc.members.get(1).and_then(|m| self.home_of(&m.id)) } else { None };
                let sctx = StirCtx {
                    town: tctx.town.as_deref(),
                    region: tctx.region.as_deref(),
                    places: &places,
                    home: home.as_deref(),
                };
                let line = stir_line(&inc.inc, now, line_min, &sctx);
                let by = if inc.inc.kind == "cutpurse" && now >= inc.inc.loud_from { &on_street } else { &standing };
                if let Some(line) = line {
                    if line.who.id == id && inc.inc.members.iter().all(|m| by.contains(&m.id)) && by.contains(&id) {
                        out.push(Said { row: i, text: line.text, kind: if line.loud { "shout" } else { "talk" } });
                        continue;
                    }
                }
                if own.is_some() && self.stirring(&id) {
                    continue;
                }
            }
            if let Some(c) = self.in_circle.get(&id).cloned() {
                if self.stir_at.contains_key(&self.spot(c.spot).key) {
                    continue;
                }
                let line = circle_line(&c.circle, now, line_min, &lctx, Some(&mut self.scripts));
                if let Some(line) = line {
                    if line.who.id == id && c.circle.members.iter().all(|m| standing.contains(&m.id)) {
                        out.push(Said { row: i, text: line.text, kind: "talk" });
                    }
                }
                continue;
            }
            if let Some(g) = self.greetings.iter().find(|g| g.row == i) {
                out.push(Said { row: i, text: g.text.clone(), kind: "talk" });
                continue;
            }
            let lag = self.lag.get(&id).copied().unwrap_or(0.0);
            let Some(at) = self.entry_of(&res, now - lag) else { continue };
            let e = at.e;
            let from_tavern = || {
                e.from.is_some_and(|g| {
                    self.spot(g).kind == "door" && self.spot(g).building.is_some_and(|b| self.type_of(b) == bt::TAVERN)
                })
            };
            let vctx = VoiceCtx { town: tctx.town.as_deref(), weather: tctx.weather.as_deref(), places: &places };
            let ve = VoiceEntry { kind: e.kind, duty: e.duty(), pair: e.pair_num() };
            let v = small_voice(&crate::lw_living_street::stir_who(&res), Some(&ve), now, rate, &vctx, from_tavern);
            if let Some(v) = v {
                if v.kind == "sing" || !moving {
                    out.push(Said { row: i, text: v.text, kind: v.kind });
                }
            }
        }
        out
    }

    /// `lineCtx(t)`: the town, the region, the weather, the hour, and its news - the road's, the deeds', the
    /// house's, the chapters', the trade's and the word carried in.
    pub fn line_ctx(&self, t: f64) -> TownCtx {
        let hour = ((((t % DAY_MIN) + DAY_MIN) % DAY_MIN) / 60.0).floor();
        let roads = self.roads_now();
        let mut news = roads.as_ref().and_then(|r| r.word.news.clone());
        let mut add = |more: Vec<Value>| {
            if !more.is_empty() {
                news.get_or_insert_with(Vec::new).extend(more);
            }
        };
        add(self.deed_news(t, None));
        add(self.host.family_news(t));
        add(self.chapter_news(t));
        add(self.econ_news(t));
        add(self.carried_at(t));
        TownCtx {
            town: self.town_name.clone(),
            region: self.region_name.clone(),
            weather: self.host.weather(),
            hour,
            news,
            places: roads.as_ref().and_then(|r| r.word.places.clone()),
            player: self.host.player_name().unwrap_or_default(),
        }
    }

    /// `carriedAt(t)`: the word carried in from the towns about, at minute `t`.
    pub fn carried_at(&self, t: f64) -> Vec<Value> {
        let Some(roads) = self.roads_now() else { return Vec::new() };
        let Some(visits) = self.host.carried_of(roads.day).filter(|v| !v.is_empty()) else { return Vec::new() };
        let mut own = self.road_news_at(t);
        own.extend(self.deed_news(t, None));
        let region = self.town.area.or(self.town.region);
        let deeds_at = |from: Option<&crate::lw_carried::FromTown>, minute: f64| -> Vec<Value> {
            let Some(map_id) = from.and_then(|f| f.map_id) else { return Vec::new() };
            let place = self.host.town_place(map_id);
            let town = DeedTown { map_id, ..place };
            let theirs = town.area.or(town.region);
            self.deed_news(minute, Some(town))
                .into_iter()
                .filter(|x| {
                    let k = vstr(x, "kind");
                    !((k == "routed" || k == "held") && region.is_some() && theirs == region)
                })
                .collect()
        };
        carried_news(&visits, t, &own, &deeds_at, Some(self.town.map_id))
    }

    /// The road's news the town knows by minute `t`.
    pub(crate) fn road_news_at(&self, t: f64) -> Vec<Value> {
        let Some(roads) = self.roads_now() else { return Vec::new() };
        let news = roads.word.news.clone().unwrap_or_default();
        news.into_iter().filter(|n| n.get("t").and_then(Value::as_f64).is_some_and(|x| x <= t)).collect()
    }

    /// `reputeAt(t)`: the town's repute of the character - its strangers' regard and the deeds it knows of.
    pub fn repute_at(&self, t: f64) -> (f64, Vec<Value>) {
        let mut all = self.road_news_at(t);
        all.extend(self.deed_news(t, None));
        all.extend(self.carried_at(t));
        repute_of(&all)
    }

    /// `regardOf(res, t)`: a resident's regard of the character - their own where they have one, else the town's
    /// repute.
    pub fn regard_of(&self, res: &Resident, t: f64) -> f64 {
        let rel = self.host.relations();
        let known = rel.is_some_and(|r| r.known(&res.id));
        let own = rel.map_or(0.0, |r| r.regard(&res.id, self.day_of(t)));
        regard_with_repute(known, own, self.repute_at(t).0)
    }

    fn row_res(&self, row: usize) -> Option<Res> {
        self.pool.get(row).and_then(|r| r.res.clone())
    }

    /// `talked(person)`: the player spoke with this body - a word noted in its resident's regard.
    pub fn talked(&mut self, row: usize) -> Option<String> {
        let res = self.row_res(row)?;
        let day = self.day_of(self.live_minute());
        if let Some(rel) = self.host.relations_mut() {
            rel.note(&res.id, "talk", day, None);
        }
        Some(res.id.clone())
    }

    /// `caught(person)`: a hand caught in a resident's purse - a crime they and every witness saw.
    pub fn caught(&mut self, row: usize) -> Option<String> {
        let res = self.row_res(row)?;
        let day = self.day_of(self.now);
        let seen = self.witnesses(Some(self.pool[row].body.pos), Some(&res.id));
        if let Some(rel) = self.host.relations_mut() {
            rel.note(&res.id, "crime", day, None);
            for w in &seen {
                rel.note(&w.id, "crime", day, None);
            }
        }
        Some(res.id.clone())
    }

    /// `witnesses(at, exceptId)`: every one on the street within WITNESS_M with a clear line to `at`.
    pub fn witnesses(&self, at: Option<[f64; 3]>, except: Option<&str>) -> Vec<Res> {
        let Some(at) = at else { return Vec::new() };
        let mut out = Vec::new();
        for row in &self.pool {
            let Some(res) = row.res.as_ref().filter(|r| row.visible && Some(r.id.as_str()) != except) else {
                continue;
            };
            let p = row.body.pos;
            if hypot(p[0] - at[0], p[2] - at[2]) > WITNESS_M {
                continue;
            }
            if !self.host.sees([p[0], p[1] + 1.6, p[2]], [at[0], at[1] + 1.0, at[2]]) {
                continue;
            }
            out.push(res.clone());
        }
        out
    }

    /// `kinOf(res)`: who takes a resident's death as their own - their household, their party, their crew.
    pub fn kin_of(&mut self, res: &Resident) -> Vec<Res> {
        let day = self.day_of(self.now);
        if let Some(roads) = self.roads_now() {
            if let Some(v) = roads.visitor(&res.id) {
                return v
                    .trip
                    .as_ref()
                    .map_or(Vec::new(), |t| t.party.iter().filter(|m| m.id != res.id).cloned().collect());
            }
        }
        if let Some(crew) = self.crew(&res.id).cloned() {
            return self
                .crew_of
                .iter()
                .filter(|c| c.res.id != res.id && c.berth == crew.berth)
                .map(|c| c.res.clone())
                .collect();
        }
        let Some(hh) = household_key_of(res, self.host.household_of(res)) else { return Vec::new() };
        let people = self.people_of(day);
        people
            .iter()
            .filter(|r| r.id != res.id && household_key_of(r, self.host.household_of(r)).as_deref() == Some(&hh))
            .cloned()
            .collect()
    }

    /// `slain(person)`: a body's resident struck down by the player - dead for good, their own turned against the
    /// player and every witness noting the crime.
    pub fn slain(&mut self, row: usize) -> Option<String> {
        let res = self.row_res(row)?;
        let day = self.day_of(self.now);
        let seen = self.witnesses(Some(self.pool[row].body.pos), Some(&res.id));
        let now = self.now;
        self.host.slay(&res, now, !seen.is_empty());
        let kin = self.kin_of(&res);
        if let Some(rel) = self.host.relations_mut() {
            for k in &kin {
                rel.note(&k.id, "slain", day, None);
            }
            for w in &seen {
                rel.note(&w.id, "crime", day, None);
            }
        }
        self.lent.remove(&res.id);
        self.take(&res);
        Some(res.id.clone())
    }

    /// `killed(person)`: a body's resident killed by another hand - dead for good, nobody's regard moved.
    pub fn killed(&mut self, row: usize) -> Option<String> {
        let res = self.row_res(row)?;
        let now = self.now;
        self.host.killed(&res, now);
        self.lent.remove(&res.id);
        self.take(&res);
        Some(res.id.clone())
    }

    /// `struck(person)`: one of the watch struck by the player - the blow in their regard, the crime in every
    /// witness's.
    pub fn struck(&mut self, row: usize) -> Option<String> {
        let res = self.row_res(row)?;
        let day = self.day_of(self.now);
        let seen = self.witnesses(Some(self.pool[row].body.pos), Some(&res.id));
        if let Some(rel) = self.host.relations_mut() {
            rel.note(&res.id, "struck", day, None);
            for w in &seen {
                rel.note(&w.id, "crime", day, None);
            }
        }
        Some(res.id.clone())
    }

    /// `toned(person, taste)`: a word asked in the talk's tone, taken kindly or ill.
    pub fn toned(&mut self, row: usize, taste: f64) -> Option<String> {
        let res = self.row_res(row)?;
        let kind = if taste > 0.0 {
            "polite"
        } else if taste < 0.0 {
            "insulted"
        } else {
            return None;
        };
        let day = self.day_of(self.live_minute());
        if let Some(rel) = self.host.relations_mut() {
            rel.note(&res.id, kind, day, None);
        }
        Some(res.id.clone())
    }

    /// `deedNews(t, town)`: what a town says of the character's deeds - its own struck down, died at their side or
    /// killed by another hand, a keepsake carried home, a band of its region routed, a party of it robbed.
    pub fn deed_news(&self, t: f64, town: Option<DeedTown>) -> Vec<Value> {
        let town =
            town.unwrap_or(DeedTown { map_id: self.town.map_id, region: self.town.region, area: self.town.area });
        let Some(rel) = self.host.relations() else { return Vec::new() };
        let kinds = ["slain", "died", "killed", "home", "routed", "held"];
        if kinds.iter().all(|k| rel.hand_list(k).is_empty()) {
            return Vec::new();
        }
        let prefix = format!("L{}.", u32_of(town.map_id));
        let window = NEWS_DAYS * DAY_MIN;
        let mut out: Vec<(f64, Value)> = Vec::new();
        for kind in ["slain", "died", "killed"] {
            for (key, h) in rel.hand_list(kind) {
                let known = h.t + DEED_KNOWN_MIN;
                if !key.starts_with(&prefix) || !(known <= t && t - known < window) {
                    continue;
                }
                let place = match key.rfind('@') {
                    Some(i) => &key[..i],
                    None => &key[..key.len().saturating_sub(1)],
                };
                let res = self.residents.iter().find(|r| place_key_of(&r.id) == place);
                let who =
                    if !h.who.is_empty() { h.who.clone() } else { res.map(|r| r.name.clone()).unwrap_or_default() };
                if !who.is_empty() {
                    let watch = res.is_some_and(|r| r.guard);
                    out.push((known, json!({ "kind": kind, "who": who, "foe": "", "place": "", "t": known, "seen": h.seen, "watch": watch })));
                }
            }
        }
        let told = |kind: &str, prefix: &str, out: &mut Vec<(f64, Value)>| {
            for (key, h) in rel.hand_list(kind) {
                let known = h.t + DEED_KNOWN_MIN;
                if !key.starts_with(prefix) || known > t || t - known >= window || h.who.is_empty() {
                    continue;
                }
                out.push((
                    known,
                    json!({ "kind": kind, "who": h.who, "foe": "", "place": "", "t": known, "seen": true }),
                ));
            }
        };
        told("home", &prefix, &mut out);
        told("routed", &format!("O{}.", u32_of(town.area.or(town.region).unwrap_or(-1.0))), &mut out);
        told("held", &format!("R{}.", u32_of(town.region.unwrap_or(-1.0))), &mut out);
        out.sort_by(|a, b| crate::town_js::order(b.0 - a.0));
        out.into_iter().map(|(_, v)| v).collect()
    }

    /// `moment(person)`: carried home - a keepsake of one of a household's own handed over; the moment's words.
    pub fn moment(&mut self, row: usize) -> Option<Vec<String>> {
        let res = self.row_res(row)?;
        if self.host.household_of(&res).is_some() {
            return None;
        }
        let items = self.host.keepsakes();
        let residents = &self.residents;
        let home_of = |id: &str| {
            let place = id.split('~').next().unwrap_or_default();
            residents.iter().find(|r| r.id == place).and_then(|r| r.home)
        };
        let i = keepsake_for(&items, f64::from(res.town), res.home, &res.id, Some(&home_of))?;
        let k = items.get(i)?.living_keepsake.clone()?;
        self.host.take_keepsake(i);
        let now = self.host.clock();
        let day = self.day_of(now);
        let kin = self.kin_of(&res);
        if let Some(rel) = self.host.relations_mut() {
            rel.note(&res.id, "saved", day, None);
            for m in &kin {
                if m.town == res.town {
                    rel.note(&m.id, "helped", day, None);
                }
            }
            rel.turn(
                "home",
                &format!("{}@home", k.id),
                Some(&TurnAt { t: now, seen: false, who: Some(k.name.clone()) }),
            );
        }
        let words = LIVING_KEEPSAKE.get(
            lw_seed(&[f64::from(text_seed(&res.id)), f64::from(text_seed(&k.id))]) as usize % LIVING_KEEPSAKE.len(),
        )?;
        let player = self.host.player_name().unwrap_or_default();
        let who = first_name_of(&k.name).to_string();
        Some(words.iter().map(|w| fill_line(w, &[("who", &who), ("player", &player)])).collect())
    }

    /// `regardCard(person)`: a body's resident's regard and standing as the talk panel shows them.
    pub fn regard_card(&self, row: usize) -> Option<(f64, &'static str)> {
        let res = self.row_res(row)?;
        let rel = self.host.relations()?;
        let day = self.day_of(self.live_minute());
        Some((rel.regard(&res.id, day), rel.standing(&res.id, day)))
    }

    /// `refuses(person)`: what a resident who counts the player an enemy says instead of talking.
    pub fn refuses(&self, row: usize) -> Option<String> {
        let res = self.row_res(row)?;
        let rel = self.host.relations()?;
        let s = rel.standing(&res.id, self.day_of(self.live_minute()));
        if s != "enemy" && s != "hostile" {
            return None;
        }
        let name = self.pool.get(row).map(|r| r.body.name.clone()).unwrap_or_default();
        Some(fill_line(LIVING_REFUSAL, &[("a", first_name_of(&name))]))
    }

    /// `householdKeyOf` with the host's word on a household beyond the census.
    pub fn household_key(&self, res: &Resident) -> Option<String> {
        household_key_of(res, self.host.household_of(res))
    }
}
