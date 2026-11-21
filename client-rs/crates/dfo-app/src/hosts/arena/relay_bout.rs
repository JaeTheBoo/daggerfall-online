//! A bout the relay runs, mirrored on this screen (src/scenes/arena/arenaBouts.js startRelay, relayWord, cheer): the
//! relay's words move a mirror of its bout (dfo-arena `arena_link`), which the crowd and the HUD read. Nothing here
//! decides anything: my health is the relay's share of my whole, a blow is the relay's, a cheer is a request.

use std::collections::HashMap;

use dfo_arena::arena::bout::{Bout, BoutEvent, BoutFighter, BoutResult, Ring};
use dfo_arena::arena::crowd::Cue;
use dfo_arena::arena::crowd::{crowd_shout, new_crowd, Crowd, CrowdFighter};
use dfo_arena::arena::scenes::{arena_hud_model, HudIn, HudModel};
use dfo_arena::duel::arena_law::{ArenaEv, ArenaOut, Walk};
use dfo_arena::duel::arena_link::{mirror_events, mirror_health, mirror_of, FighterIdentity, Mirror, MirrorBout};

use dfo_arena::arena::scenes::CHEER_GAP_MS;
use dfo_arena::duel::arena_law::ARENA_CHEER_MS;

/// What `startRelay` stands: the bout's id and whether beasts are billed (the crowd's).
#[derive(Clone, Debug, Default)]
pub struct RelayAsk {
    pub o: String,
    pub beasts: bool,
    /// A casual bout (the casual queue's, a private session's): never called "rated".
    pub casual: bool,
    /// A ladder bout's step (`next`).
    pub next: Option<dfo_arena::arena::ladder::NextBout>,
    /// My name, for a won title's line (`P?.name || 'You'`).
    pub name: String,
    /// The hour's exhibition watched (startExhibitionRelay's `ex`): its hour.
    pub ex: Option<f64>,
    /// Each fighter's banner as the hall billed it (`p.banners`), and my realm's (`R.banner`).
    pub banners: serde_json::Map<String, serde_json::Value>,
    pub mine: Option<String>,
}

/// arenaBouts.js BARK_SHOWN_MS: how long the crowd's bark stays under the plate.
pub const BARK_SHOWN_MS: f64 = 2400.0;

/// What the bout's events said: the crowd's cues and the Herald's lines (setMidScreenText).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Said {
    pub cues: Vec<Cue>,
    pub lines: Vec<String>,
    /// The verdict's notice to me (deps.notice: the town talk).
    pub notice: Vec<String>,
    /// The verdict's throws: winners, losers, and how many flowers and how much refuse.
    pub throws: Option<(Vec<String>, Vec<String>, dfo_arena::arena::crowd::Throws)>,
}

/// What a word does on this screen.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Heard {
    /// My health as the relay set it (on my own scale), and what I was struck for.
    pub my_health: Option<(f64, f64)>,
    pub struck: Option<f64>,
    /// The bout's events, on this screen's clock (the Herald's and the crowd's).
    pub events: Vec<ArenaEv>,
    /// The stands' sounds.
    pub cues: Vec<Cue>,
    /// A fighter's blow told (`atk`), for its puppet.
    pub atk: Option<ArenaOut>,
}

/// A relay's bout on this screen.
pub struct RelayBout {
    pub ask: RelayAsk,
    pub mirror: Option<Mirror>,
    pub crowd: Option<Crowd>,
    /// Each fighter's newest walk, by id.
    pub walks: HashMap<String, Walk>,
    /// The relay's clock less this screen's, once heard.
    clock: Option<f64>,
    cheer_at: f64,
    own_shout: Option<(i64, f64)>,
    bark: String,
    bark_at: f64,
}

impl RelayBout {
    /// `startRelay(p)`.
    pub fn start(ask: RelayAsk) -> Self {
        RelayBout {
            ask,
            mirror: None,
            crowd: None,
            walks: HashMap::new(),
            clock: None,
            cheer_at: f64::NEG_INFINITY,
            own_shout: None,
            bark: String::new(),
            bark_at: f64::NEG_INFINITY,
        }
    }

    /// I fight in it (not from the stands).
    pub fn you(&self) -> Option<&str> {
        self.mirror.as_ref().map(|m| m.me.as_str()).filter(|m| !m.is_empty())
    }

    /// `relayWord(w)`: a relay's word at `now`; `me` my health and whole, `names` the relay fighters' billing. None
    /// when the word is not this bout's.
    pub fn word(
        &mut self,
        w: &ArenaOut,
        now: f64,
        me: Option<(f64, f64)>,
        names: &dyn Fn(i64, i64) -> Option<FighterIdentity>,
    ) -> Option<Heard> {
        let mut out = Heard::default();
        if let ArenaOut::St(st) = w {
            if st.o != self.ask.o {
                return None;
            }
            let first = self.mirror.is_none();
            let m = mirror_of(st, now, self.mirror.take(), self.clock.unwrap_or(0.0), names)?;
            if first {
                let fighters: Vec<CrowdFighter> =
                    m.b.fighters
                        .iter()
                        .map(|f| CrowdFighter { id: f.id.clone(), home: Some(f.home.clone()), ai: Some(f.ai) })
                        .collect();
                self.crowd = Some(new_crowd(&fighters, self.ask.beasts, now));
            }
            self.mirror = Some(m);
            return Some(out);
        }
        if self.mirror.is_none() {
            if let ArenaOut::Mv(mv) = w {
                self.walks.insert(mv.i.clone(), mv.clone());
                return Some(out);
            }
            return None;
        }
        match w {
            ArenaOut::Ev { e } => out.events = mirror_events(self.mirror.as_mut(), e, now, &mut self.clock),
            ArenaOut::Hp { h } => {
                let mine = mirror_health(self.mirror.as_mut(), h);
                if let (Some([hp, max]), Some((health, whole))) = (mine, me) {
                    // my health is the relay's share of my whole, never under 1; a heal's word never brings it down
                    let h = ((hp as f64 / (max.max(1)) as f64) * whole.max(1.0)).round().max(1.0);
                    let phase = self.mirror.as_ref().map_or("", |m| m.b.phase.as_str());
                    let healed = phase == "heal" || phase == "done";
                    if !(healed && h < health) {
                        if h < health {
                            out.struck = Some((health - h).round());
                        }
                        out.my_health = Some((h, whole));
                    }
                }
            }
            ArenaOut::Mv(mv) => {
                self.walks.insert(mv.i.clone(), mv.clone());
            }
            ArenaOut::Atk { .. } => out.atk = Some(w.clone()),
            ArenaOut::Blow { .. } => {}
            ArenaOut::Crowd { c, n } => {
                // my own shout come back: my crowd heard my voice at the press, so only the others are heard now
                let own = self.own_shout.is_some_and(|(d, at)| d == *c && now - at <= ARENA_CHEER_MS);
                if own {
                    self.own_shout = None;
                }
                let n = if own { n - 1 } else { *n };
                if let (true, Some(cr)) = (n > 0, self.crowd.as_mut()) {
                    out.cues = crowd_shout(cr, *c, n as f64, now);
                }
            }
            _ => return None,
        }
        Some(out)
    }

    /// The relay's clock less this screen's (`C.clock.off ?? 0`).
    pub fn off(&self) -> f64 {
        self.clock.unwrap_or(0.0)
    }

    /// `cheer(dir)`: my cheer (1) or boo (-1) from the stands; `send` asks the relay. The cues my own crowd hears.
    pub fn cheer(&mut self, dir: i64, now: f64, send: &mut dyn FnMut(i64) -> bool) -> Option<Vec<Cue>> {
        let over = self.mirror.as_ref().is_none_or(|m| m.b.phase == "done" || m.b.result.is_some());
        if self.you().is_some() || over || self.crowd.is_none() || (dir != 1 && dir != -1) {
            return None;
        }
        if now - self.cheer_at < CHEER_GAP_MS || !send(dir) {
            return None;
        }
        self.cheer_at = now;
        self.own_shout = Some((dir, now));
        self.crowd.as_mut().map(|c| crowd_shout(c, dir, 1.0, now))
    }

    /// `hear(C, e, t, near)` for a relay's bout, the floor's level near (1): the crowd hears each event and may bark, and
    /// the Herald calls it. `rng` is the bout screen's Math.random.
    pub fn hear(&mut self, events: &[ArenaEv], now: f64, rng: &mut dyn FnMut() -> f64) -> Said {
        use dfo_arena::arena::bout::{bout_fighter, fighter_share};
        use dfo_arena::arena::crowd::{crowd_bark, crowd_hear};
        use dfo_arena::arena::text;
        let mut out = Said::default();
        let Some(m) = self.mirror.as_ref() else { return out };
        let b = bout_of(&m.b);
        for ev in events {
            let e = BoutEvent {
                k: ev.k.clone(),
                at: ev.at,
                a: ev.a.clone(),
                b: ev.b.clone(),
                dmg: ev.dmg,
                n: ev.n,
                side: ev.side,
                how: ev.how.clone(),
            };
            // startRelay's C.ladder is `!!p.me`: a fighter's bout cheers a won champion's title
            let mine = self.you().and_then(|y| bout_fighter(&b, y)).map(|f| f.side);
            let title = mine.is_some()
                && self.ask.next.as_ref().is_some_and(|n| n.champion)
                && b.result.as_ref().is_some_and(|r| r.side == mine);
            if let Some(c) = self.crowd.as_mut() {
                let share = |id: &str| bout_fighter(&b, id).map_or(1.0, fighter_share);
                out.cues.extend(crowd_hear(c, &e, &share, title, now));
                if let Some(line) = crowd_bark(c, &e, now, rng) {
                    (self.bark, self.bark_at) = (line, now);
                }
            }
            let line = match e.k.as_str() {
                "call" => Some(match b.kind.as_str() {
                    "pvp" if self.ask.casual => text::call::CASUAL.to_string(),
                    "pvp" => text::call::PLAYERS.to_string(),
                    _ => match &self.ask.next {
                        Some(n) if n.grand => text::call::GRAND.to_string(),
                        Some(n) if n.champion => text::call::champion(&n.tier_name),
                        Some(n) if n.free => text::call::MELEE.to_string(),
                        Some(n) => text::call::ladder(&n.tier_name, &n.label),
                        None => text::call::EXHIBITION.to_string(),
                    },
                }),
                "crier" => e.a.as_deref().and_then(|a| bout_fighter(&b, a)).map(|f| {
                    let name = format!("{}, {}", f.name, f.epithet);
                    let name = name.strip_suffix(", ").unwrap_or(&name);
                    text::call::fighter(name, if f.ai { &f.home } else { "" })
                }),
                "walk" => Some(text::call::MARKS.to_string()),
                "count" => text::COUNT.get((3 - e.n.unwrap_or(3)).clamp(0, 3) as usize).map(|s| s.to_string()),
                "fight" => Some(text::COUNT[3].to_string()),
                "verdict" => {
                    if let (Some(r), Some(c)) = (b.result.as_ref(), self.crowd.as_ref()) {
                        let t = dfo_arena::arena::crowd::verdict_throws(c, &r.winners, &r.losers);
                        out.throws = Some((r.winners.clone(), r.losers.clone(), t));
                    }
                    self.verdict(&b, now, &mut out.notice)
                }
                _ => None,
            };
            out.lines.extend(line);
        }
        out
    }

    /// `relayVerdict(C, t)`: the Herald's line; to a fighter of it, the purse's, the ladder's and the title's lines;
    /// a watched exhibition's purse barked.
    fn verdict(&mut self, b: &Bout, now: f64, notice: &mut Vec<String>) -> Option<String> {
        use dfo_arena::arena::bout::{bout_fighter, bout_purse, other_names, side_names};
        use dfo_arena::arena::text;
        let r = b.result.as_ref()?;
        let line = {
            use text::verdict as v;
            let (w, l) = (side_names(b, r.side), other_names(b, r.side));
            match (r.side, r.how.as_str()) {
                (None, _) => v::DRAW.to_string(),
                (_, "judges") => v::judges(&w),
                (_, "yield") => v::yield_(&w, &l),
                (_, "ringout") => v::ringout(&w, &l),
                (_, "forfeit") => v::forfeit(&w, &l),
                _ => v::fall(&w, &l),
            }
        };
        if self.ask.ex.is_some() && r.side.is_some() {
            // startExhibitionRelay's onEnd: the hour's purse barked
            (self.bark, self.bark_at) = (text::purse::won(dfo_arena::arena::ladder::EXHIBITION_PURSE), now);
        }
        let mine = self.you().and_then(|y| bout_fighter(b, y));
        let won = mine.is_some_and(|m| r.side == Some(m.side));
        let mut lines = vec![line.clone()];
        if let (Some(m), "pve") = (mine, b.kind.as_str()) {
            let n = self.ask.next.as_ref();
            let favour = self.crowd.as_ref().and_then(|c| c.favour.get(&m.id).copied()).unwrap_or(0.0);
            let purse = if won { bout_purse(n.map_or(0, |n| n.purse) as f64, favour) as i64 } else { 0 };
            lines.push(match (won, n.and_then(|n| n.repeat).unwrap_or(false)) {
                (false, _) => text::purse::LOST.to_string(),
                (true, true) => text::purse::REPEAT.to_string(),
                (true, false) => text::purse::won(purse),
            });
            let me = if self.ask.name.is_empty() { "You" } else { self.ask.name.as_str() };
            match n {
                Some(n) if won && n.grand => lines.push(text::verdict::grand(me)),
                Some(n) if won && n.champion => {
                    lines.push(text::verdict::tier(me, text::TIERS.get(n.tier as usize).copied().unwrap_or("")))
                }
                _ => {}
            }
        }
        if mine.is_some() {
            notice.extend(lines);
        }
        Some(line)
    }

    /// relayBanners' `C.teams`: an exhibition's Red against its Blue, else the hall's billing with mine over my fighter.
    pub fn teams(&self) -> serde_json::Map<String, serde_json::Value> {
        use serde_json::Value;
        if self.ask.ex.is_some() {
            return [("a0", "red"), ("a1", "blue")].iter().map(|(k, v)| (k.to_string(), Value::from(*v))).collect();
        }
        let ok = |b: &Value| matches!(b.as_str(), Some("red" | "blue"));
        let mut out: serde_json::Map<String, Value> =
            self.ask.banners.iter().filter(|(_, b)| ok(b)).map(|(k, b)| (k.clone(), b.clone())).collect();
        if let (Some(y), Some(m)) = (self.you(), self.ask.mine.as_deref().filter(|m| *m == "red" || *m == "blue")) {
            out.insert(y.to_string(), Value::from(m));
        }
        out
    }

    /// crowdHalves over the bout's fighters and its teams: each half's banner, `[west, east]`.
    pub fn halves(&self) -> [Option<String>; 2] {
        use dfo_arena::arena::crowd::{crowd_halves, SideOf};
        let Some(m) = self.mirror.as_ref() else { return [None, None] };
        let teams = self.teams();
        let f: Vec<SideOf> = m.b.fighters.iter().map(|f| SideOf { id: f.id.clone(), side: f.side as f64 }).collect();
        crowd_halves(&f, &|id| teams.get(id).and_then(|v| v.as_str()).map(str::to_string))
    }

    /// `arenaHudModel` over the mirror: what the bout's HUD says now.
    pub fn hud(&self, now: f64, stamina: Option<f64>) -> Option<HudModel> {
        let b = bout_of(&self.mirror.as_ref()?.b);
        let you = self.you();
        let bark = if now - self.bark_at < BARK_SHOWN_MS { self.bark.as_str() } else { "" };
        let teams = self.teams();
        let o = HudIn {
            you,
            stamina,
            stands: you.is_none().then_some(true),
            bark,
            teams: Some(&teams),
            ..HudIn::default()
        };
        arena_hud_model(Some(&b), self.crowd.as_ref(), now, &o)
    }
}

fn phase(p: &str) -> &'static str {
    ["call", "walk", "fight", "count", "verdict", "end", "heal", "done"].into_iter().find(|q| *q == p).unwrap_or("call")
}

fn out_how(p: Option<&str>) -> Option<&'static str> {
    ["yield", "fall", "ringout", "flee"].into_iter().find(|q| Some(*q) == p)
}

/// The mirror's bout in the bout law's own shape, for the HUD and the crowd's readers.
pub fn bout_of(m: &MirrorBout) -> Bout {
    Bout {
        id: m.id.clone(),
        kind: m.kind.clone(),
        tier: m.tier as f64,
        label: m.label.clone(),
        limit_ms: m.limit_ms,
        phase: phase(&m.phase),
        phase_at: m.phase_at,
        start_at: m.start_at,
        fight_at: m.fight_at,
        end_at: m.end_at,
        judges_floor: m.judges_floor,
        ring: Ring { centre: m.ring.centre, radius: m.ring.radius },
        fighters: m
            .fighters
            .iter()
            .map(|f| BoutFighter {
                id: f.id.clone(),
                name: f.name.clone(),
                side: f.side,
                max_health: f.max_health,
                health: f.health,
                temper: f.temper,
                ai: f.ai,
                home: f.home.clone(),
                epithet: f.epithet.clone(),
                out: out_how(f.out.as_deref()),
                out_at: f.out_at,
                dealt: f.dealt,
                hits: f.hits,
                misses: f.misses,
                crits: f.crits,
                low: f.low,
                comeback: f.comeback,
                outside_at: f.outside_at,
                fleeing: f.fleeing,
                at_mark: f.at_mark,
                temper_at: f.temper_at,
                pos: f.pos,
            })
            .collect(),
        last_blow_at: m.last_blow_at,
        stall_said: m.stall_said,
        criers: m.criers.max(0) as usize,
        count_n: m.count_n,
        result: m.result.as_ref().map(|r| BoutResult {
            side: r.side,
            how: r.how.clone(),
            winners: r.winners.clone(),
            losers: r.losers.clone(),
            judges: None,
        }),
        events: m
            .events
            .iter()
            .map(|e| BoutEvent {
                k: e.k.clone(),
                at: e.at,
                a: e.a.clone(),
                b: e.b.clone(),
                dmg: e.dmg,
                n: e.n,
                side: e.side,
                how: e.how.clone(),
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_arena::duel::arena_law::ArenaSt;

    fn st(ph: &str) -> ArenaOut {
        let f = |id: &str, side, hp| {
            (id.to_string(), id.to_string(), side, hp, 100, String::new(), 0, 0, 50, String::new(), String::new())
        };
        ArenaOut::St(ArenaSt {
            o: "b1".into(),
            kind: "pvp".into(),
            ph: ph.into(),
            pa: 0.0,
            fa: Some(0.0),
            lim: 180_000.0,
            f: vec![f("p1", 0, 100), f("p2", 1, 100)],
            me: "p1".into(),
            sp: 0,
            h: None,
            u: None,
            tier: None,
            bout: None,
            res: None,
        })
    }

    #[test]
    fn the_relays_health_is_my_share_and_a_heal_never_brings_it_down() {
        let mut b = RelayBout::start(RelayAsk { o: "b1".into(), ..RelayAsk::default() });
        let none = |_: i64, _: i64| None;
        let hp = ArenaOut::Hp { h: vec![("p1".into(), 50, 100)] };
        assert!(b.word(&hp, 0.0, Some((40.0, 40.0)), &none).is_none(), "nothing before the bout's state");
        assert!(b.word(&st("fight"), 0.0, Some((40.0, 40.0)), &none).is_some());
        assert_eq!(b.you(), Some("p1"));
        let h = b.word(&hp, 10.0, Some((40.0, 40.0)), &none).unwrap();
        assert_eq!((h.my_health, h.struck), (Some((20.0, 40.0)), Some(20.0)));
        b.word(&st("heal"), 20.0, Some((20.0, 40.0)), &none);
        let low = ArenaOut::Hp { h: vec![("p1".into(), 10, 100)] };
        assert_eq!(b.word(&low, 30.0, Some((20.0, 40.0)), &none).unwrap().my_health, None, "healed: held");
    }

    #[test]
    fn a_fighter_cannot_cheer_and_the_stands_wait_their_gap() {
        let none = |_: i64, _: i64| None;
        let mut b = RelayBout::start(RelayAsk { o: "b1".into(), ..RelayAsk::default() });
        b.word(&st("fight"), 0.0, None, &none);
        assert!(b.cheer(1, 0.0, &mut |_| true).is_none(), "I fight in it");
        if let Some(m) = b.mirror.as_mut() {
            m.me.clear();
        }
        assert!(b.cheer(1, 0.0, &mut |_| true).is_some());
        assert!(b.cheer(-1, 100.0, &mut |_| true).is_none(), "within the gap");
        assert!(b.cheer(-1, CHEER_GAP_MS, &mut |_| true).is_some());
    }
}
