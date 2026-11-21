//! Project Legacy's host in the world (src/scenes/legacyHost.js `createLegacyHost`, the Succession's window as
//! src/scenes/world.js `openLegacySuccession` stands it). The rules are dfo_tail::legacy::host's (the merge, the
//! fall's Succession, the estate, the remains, the words); this is the wiring: the line adopted from the store and the
//! save (`adopt` / `mergeFamily`), the slow tick's estate and remains (`tick`), the waiting fall's window, and its
//! presses sent as intents. The line's record, the death and the birth are the realm's: the client asks, it never
//! writes the record (CLIENT-DECIDES only where marked).

use dfo_tail::legacy::family::{current_of, full_name_of, is_alive};
use dfo_tail::legacy::host::{estate_due, fall_outcome, mark_estate_paid, merge_family, remains_to_stand, text};
use dfo_tail::legacy::jsv::{self, g};
use dfo_tail::legacy::leaf::house_word;
use dfo_ui_systems::legacy::{Heir, Succession};
use serde_json::{json, Value};
use std::collections::HashSet;

use super::feed::{LegacyClock, LegacyLine, WindowRows};
use super::{ask, WinOut};
use crate::panels::PanelId;

/// The screen the line's own asks go out on.
pub const SCREEN: &str = "legacy";
/// The Succession window's screen (panels::systems `Succession`'s presses).
pub const SUCCESSION: &str = "succession";

pub const UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct LegacyHost {
    /// The line played on (`family`), as merged at the load.
    pub family: Option<Value>,
    /// The character this page plays (`cid`), whose grants the save holds.
    pub cid: Option<String>,
    /// The waiting fall's window, for the panels' feed (`feed.succession`).
    pub succession: Option<Succession>,
    /// The remains the world stands this tick: (row id, feet) (src/scenes/legacyRemainsStand.js `frame`).
    pub stand: Vec<(Value, [f64; 3])>,
    // pkg-winrows-legacy2
    /// What the last frame read, for the presses.
    pub ctx: LegacyCtx,
    /// `unstored` / `unstoredSaid`: a write the store refused, tried again every tick, said once.
    unstored: bool,
    unstored_said: bool,
    /// `elderSaid`.
    elder_said: bool,
    /// `deedsSaid`, and the deeds asked of the world and not yet answered.
    deeds_said: HashSet<String>,
    deeds_asked: HashSet<String>,
    /// `openedThisVisit`, `restAskedThisVisit`, `weddingAsked`, `remainsSig`.
    opened_visit: HashSet<String>,
    rest_asked: HashSet<String>,
    wedding_asked: bool,
    remains_sig: String,
    /// `deps.residentNow(rid)` as read when the wedding was asked.
    wed_census: Option<Value>,
    // pkg-winrows-rulesp
    /// dfo-rulesp's whole host (legacyHost.js `createLegacyHost`): the death, the Resurrect, the tombstone, the birth,
    /// the Succession, the children and the talk, over this host's line (synced in and out at each call).
    law: Option<dfo_rulesp::legacy::LegacyHost>,
    /// The page's storage the law reads and writes (the store's line, the tab's).
    page: LegacyPage,
    /// The one played was alive at the last frame (for the death's moment).
    was_alive: bool,
}

impl LegacyHost {
    /// `adopt(rec)` at a load: the store's copy and the save's as one (`mergeFamily(stored, saved, cid)`).
    pub fn adopt(&mut self, l: &LegacyLine) {
        let f = merge_family(l.stored.as_ref(), l.saved.as_ref(), l.cid.as_deref());
        self.family = (!f.is_null()).then_some(f);
        self.cid = l.cid.clone();
        self.succession = None;
        self.stand.clear();
        self.elder_said = false;
    }

    /// `tick()`'s wiring: the line heard from the load, then the waiting fall's window, or the one played's estate and
    /// the remains to stand.
    pub fn frame(&mut self, rows: &dyn WindowRows) -> WinOut {
        if let Some(l) = rows.legacy_line() {
            self.adopt(&l);
        }
        let mut out = WinOut::default();
        self.heard(rows, &mut out);
        if !rows.legacy_on() || self.family.is_none() {
            return out;
        }
        // pkg-winrows-legacy2: AUDIT LEGACY II P1 - a refused write, tried again first
        if self.unstored {
            self.store(&mut out);
        }
        let Some(family) = self.family.as_mut() else { return out };
        // `if (family.pending) return { fall: fallOutcome() }`: the Succession stands until it is answered
        if jsv::truthy(g(Some(family), "pending")) {
            if self.succession.is_none() {
                let fall = fall_outcome(family, rows.legacy_settings().as_ref());
                if !fall.is_null() {
                    self.succession = Some(succession_of(family, &fall));
                    out.opens.push(PanelId::Succession);
                }
            }
            return out;
        }
        self.succession = None;
        let Some(p) = current_of(family) else { return out };
        // `playedHere(p)`: the member is the character this page plays
        let played = self.cid.is_some() && jsv::str_of(g(Some(p), "characterId")) == self.cid.as_deref();
        if !is_alive(Some(p)) || !played {
            return out;
        }
        // `payEstateOf(p)`
        let (due, pieces) = estate_due(p);
        if due > 0.0 || !pieces.is_empty() {
            let ix = jsv::person_ix(family, g(Some(family), "currentId")).expect("current");
            mark_estate_paid(jsv::person_mut(family, ix));
            dfo_tail::legacy::family::touch(family);
            if due > 0.0 {
                out.says.push(text::estate(due));
                // CLIENT-DECIDES: the due is read from the line the page holds; the realm pays it out of its own copy.
                out.intents.push(ask(SCREEN, "payEstate", &[&due.to_string()]));
            }
            if !pieces.is_empty() {
                for it in &pieces {
                    let name = jsv::str_of(g(g(Some(it), "heirloom"), "base"))
                        .or(jsv::str_of(g(Some(it), "name")))
                        .unwrap_or("an heirloom");
                    out.says.push(text::bequest(name));
                }
                out.intents.push(ask(SCREEN, "giveItems", &[&Value::Array(pieces).to_string()]));
            }
        }
        // src/scenes/legacyRemainsStand.js `frame`: the rows lying where the world can stand them
        let rem = jsv::list(Some(family), "remains").to_vec();
        self.stand = remains_to_stand(&rem, &|place| place.and_then(|pl| rows.legacy_feet(pl)).map(|f| f.to_vec()));
        // pkg-winrows-legacy2: the rest of `tick()`'s steps
        self.tick_rest(rows, &mut out);
        out
    }

    /// The Succession window's press: src/scenes/world.js `openLegacySuccession`'s `choose(key)` -> `succeed(choice)`,
    /// and its end -> `endLine()`. Asked of the realm; the window shuts on the next frame's line.
    pub fn press(&mut self, verb: &str, key: &str) -> WinOut {
        if self.family.is_none() {
            return WinOut::default();
        }
        let valid = |k: &str| self.succession.as_ref().is_some_and(|s| s.choices.iter().any(|c| c.key == k));
        match verb {
            "Choose" if valid(key) => {
                // pkg-winrows-rulesp: legacyHost.js `succeed(choice)` on the page's line, then asked of the realm.
                let mut out = self.law_call(|l, d| {
                    l.succeed(&json!({ "key": key }), d);
                });
                out.intents.push(ask(SCREEN, "succeed", &[key]));
                out
            }
            "Choose" => WinOut { says: vec!["That one cannot take up the name now.".into()], ..Default::default() },
            "End" => WinOut { intents: vec![ask(SCREEN, "endLine", &[])], ..Default::default() },
            // pkg-winrows-legacy2
            "Rest" => self.lay_to_rest(key),
            "Wed" => self.wedding_now(key, Some(false)),
            "WedName" => self.wedding_now(key, Some(true)),
            "Mantle" => self.pass_mantle(),
            // pkg-winrows-rulesp: a party's Resurrect (`raise(rez)`), the rez as JSON
            "Raise" => self.raise(&serde_json::from_str(key).unwrap_or(Value::Null)),
            _ => WinOut::default(),
        }
    }
}

// pkg-winrows-legacy2: the rest of src/scenes/legacyHost.js's wiring - the store and its refused retry, the seat, the
// news, the deeds, the remains' quest and its rest, the wedding, the elder, the mantle, the talk's rows, the founding.

/// What a frame read of the world that a press (which has no rows) needs after it.
#[derive(Default, Clone)]
pub struct LegacyCtx {
    pub clock: LegacyClock,
    pub entity: Option<Value>,
    pub carried: Vec<Value>,
    pub fight: bool,
    pub online: bool,
    // pkg-winrows-econroute: world.js legacyDeps `here`, `town(here)`, `gold`, `killer` as the rows give them
    pub here: Option<Value>,
    pub town: Option<Value>,
    pub gold: Option<f64>,
    pub killer: Option<String>,
}

/// One of `topicRows(res, ctx)`'s rows: which topic, and its label (src/scenes/legacyHost.js `topicRows`).
#[derive(Clone, Debug, PartialEq)]
pub struct TopicRow {
    pub topic: String,
    pub label: String,
}

fn bones_of<'a>(line: &'a Value, of: &'a Value) -> impl Fn(&Value) -> bool + 'a {
    move |it| {
        dfo_tail::legacy::heirloom::is_remains_item(Some(it))
            && jsv::strict_eq(g(g(Some(it), "legacyRemains"), "line"), Some(line))
            && jsv::i(g(g(Some(it), "legacyRemains"), "of")) == jsv::i(Some(of))
    }
}

impl LegacyHost {
    /// `store(f)`: the line written - asked of the store/realm (`storeLine`), its refusal heard in [`Self::heard`].
    // CLIENT-DECIDES: the page's copy is offered; the realm merges it (realmLine.js mergeLines) and is the authority.
    fn store(&mut self, out: &mut WinOut) {
        if let Some(f) = self.family.as_ref() {
            out.intents.push(ask(SCREEN, "storeLine", &[&f.to_string()]));
        }
    }

    fn touch_store(&mut self, out: &mut WinOut) {
        if let Some(f) = self.family.as_mut() {
            dfo_tail::legacy::family::touch(f);
        }
        self.store(out);
    }

    /// The world's answers to this host's asks: `storeLine`'s ok (AUDIT LEGACY II P1's retry, said once) and
    /// `inheritHouse`'s 'given' / 'waits' / 'gone' (`takeDeeds`).
    fn heard(&mut self, rows: &dyn WindowRows, out: &mut WinOut) {
        for a in rows.answers().into_iter().filter(|a| a.screen == SCREEN) {
            match a.verb.as_str() {
                "storeLine" => {
                    let ok = a.reply.get("ok").and_then(Value::as_bool).unwrap_or(false);
                    self.unstored = !ok;
                    if !ok && !self.unstored_said {
                        self.unstored_said = true;
                        out.says.push(text::NOT_STORED.into());
                    }
                    if ok {
                        self.unstored_said = false;
                    }
                }
                // pkg-winrows-rulesp: the realm's answers to the law's asks, in the order asked
                "tombstone" => {
                    let ok = a.reply.get("ok").and_then(Value::as_bool).unwrap_or(false);
                    out.take(self.law_call(|l, d| l.tomb_answered(ok, d)));
                }
                "raiseDeath" => {
                    let r = (!a.reply.is_null()).then(|| a.reply.clone());
                    out.take(self.law_call(|l, d| l.raise_answered(r.as_ref(), d)));
                }
                "inheritHouse" => {
                    let (Some(h), Some(fallen)) = (a.args.first(), a.args.get(1)) else { continue };
                    let h: Value = serde_json::from_str(h).unwrap_or_default();
                    let fallen: Value = serde_json::from_str(fallen).unwrap_or_default();
                    let r = a.reply.get("data").and_then(Value::as_str).unwrap_or("").to_string();
                    self.deed_answered(&h, &fallen, &r, out);
                }
                _ => {}
            }
        }
    }

    fn current_ix(&self) -> Option<usize> {
        let f = self.family.as_ref()?;
        jsv::person_ix(f, g(Some(f), "currentId"))
    }

    /// `tick()` past the estate (src/scenes/legacyHost.js `tick`): the seat noted and named, the news heard, the
    /// deeds, the remains, the wedding, the elder's line. Runs only for the one played, alive, on this page.
    pub fn tick_rest(&mut self, rows: &dyn WindowRows, out: &mut WinOut) {
        let clock = rows.legacy_clock().unwrap_or_default();
        self.ctx = LegacyCtx {
            clock,
            entity: rows.legacy_entity(),
            carried: rows.legacy_carried(),
            fight: rows.fighting(),
            online: rows.online(),
            // pkg-winrows-econroute
            here: rows.legacy_here(),
            town: rows.legacy_town(),
            gold: rows.legacy_gold(),
            killer: rows.legacy_killer(),
        };
        let Some(ix) = self.current_ix() else { return };
        self.seat_step(rows, out);
        // AUDIT LEGACY III A8: the house's news heard on the one played's own clock
        let heard = {
            let f = self.family.as_mut().expect("family");
            let fam = f.clone();
            dfo_tail::legacy::influence::hear_news(&fam, jsv::person_mut(f, ix), clock.sky)
        };
        if heard {
            self.store(out);
        }
        self.take_deeds(out);
        self.remains_step(rows, out);
        self.wedding_step(rows, out);
        // shortcut: childrenStep rolls a child's name off the race's name banks (dfo_tail NameBanks) which dfo-app has
        // no source of; upgrade when a NameBanks reader stands in dfo-app.
        let f = self.family.as_ref().expect("family");
        let p = &jsv::list(Some(f), "people")[ix];
        let lived = json!(self.lived(p));
        if jsv::str_of(g(Some(f), "model")) == Some(dfo_tail::legacy::family::MODEL_ENDURING)
            && !self.elder_said
            && dfo_tail::legacy::age::is_elder(Some(p), Some(&lived))
        {
            self.elder_said = true;
            out.says.push(text::elder(
                &jsv::s_raw(g(Some(p), "given")),
                dfo_tail::legacy::age::age_of(Some(p), Some(&lived)),
            ));
        }
    }

    /// `lived()`: the one played's own minutes since their birth.
    fn lived(&self, p: &Value) -> f64 {
        (self.ctx.clock.own - jsv::n0(g(Some(p), "bornOwn"))).floor().max(0.0)
    }

    /// `tick()`'s seat: a house with none takes the town stood in; a nameless one its seat's name; a seat with no map id
    /// learns it standing there (LEGACY-NAME, AUDIT LEGACY III A6, LEGACY-HOME).
    fn seat_step(&mut self, rows: &dyn WindowRows, out: &mut WinOut) {
        let f = self.family.as_mut().expect("family");
        let seat = g(Some(f), "seat").filter(|s| jsv::truthy(Some(s))).cloned();
        match seat {
            None => {
                let Some(t) = rows.legacy_town().filter(|t| jsv::truthy(Some(t))) else { return };
                jsv::set(f, "seat", t.clone());
                let named = dfo_tail::legacy::family::name_at_seat(f);
                let sur = g(Some(f), "surname").cloned();
                out.says.push(text::seat(&jsv::s_raw(g(Some(&t), "loc"))));
                if named {
                    out.says.push(text::named(sur.as_ref()));
                }
                self.touch_store(out);
            }
            Some(_) if dfo_tail::legacy::family::name_at_seat(f) => {
                out.says.push(text::named(g(Some(f), "surname")));
                self.touch_store(out);
            }
            Some(s) if jsv::nullish(g(Some(&s), "mapId")) => {
                let Some(t) = rows.legacy_town() else { return };
                if !jsv::nullish(g(Some(&t), "mapId"))
                    && jsv::str_of(g(Some(&t), "loc")) == jsv::str_of(g(Some(&s), "loc"))
                    && g(Some(&t), "region") == g(Some(&s), "region")
                {
                    jsv::set(&mut f["seat"], "mapId", t["mapId"].clone());
                    self.touch_store(out);
                }
            }
            Some(_) => {}
        }
    }

    /// `takeDeeds(p)` (PERMADEATH-HOUSES): each dead holder's house the one played has not taken up, asked of the world
    /// (`deps.inheritHouse`); the answer lands in [`Self::deed_answered`]. Asked once until answered.
    fn take_deeds(&mut self, out: &mut WinOut) {
        let Some(ix) = self.current_ix() else { return };
        let f = self.family.as_ref().expect("family");
        let p = &jsv::list(Some(f), "people")[ix];
        for h in dfo_tail::legacy::household::deeds_due(f, Some(p)) {
            let key = dfo_tail::legacy::household::house_key_of(Some(&h));
            if !self.deeds_asked.insert(key) {
                continue;
            }
            let fallen = dfo_tail::legacy::family::person_of(f, g(Some(&h), "by")).cloned().unwrap_or_default();
            out.intents.push(ask(SCREEN, "inheritHouse", &[&h.to_string(), &fallen.to_string()]));
        }
    }

    /// `takeDeeds`'s answer: 'given' the save's (`deedsTaken`), 'gone' the row goes, 'waits' said once; anything else
    /// asked again next tick.
    fn deed_answered(&mut self, h: &Value, fallen: &Value, r: &str, out: &mut WinOut) {
        let key = dfo_tail::legacy::household::house_key_of(Some(h));
        self.deeds_asked.remove(&key);
        let Some(ix) = self.current_ix() else { return };
        let f = self.family.as_mut().expect("family");
        let loc = jsv::s_raw(g(Some(h), "location"));
        let given = jsv::s_raw(g(Some(fallen), "given"));
        match r {
            "given" => {
                let p = jsv::person_mut(f, ix);
                let taken = jsv::ensure(p, "deedsTaken", json!([]));
                if let Some(a) = taken.as_array_mut() {
                    a.push(json!(key));
                }
                out.says.push(text::deed(&loc, &given));
                self.touch_store(out);
            }
            "gone" => {
                let keep: Vec<Value> = jsv::list(Some(f), "houses")
                    .iter()
                    .filter(|x| !dfo_tail::legacy::household::same_house(Some(x), Some(h)))
                    .cloned()
                    .collect();
                jsv::set(f, "houses", Value::Array(keep));
                self.touch_store(out);
            }
            "waits" if self.deeds_said.insert(key) => out.says.push(text::deed_waits(&loc, &given)),
            _ => {}
        }
    }

    /// `remainsStep()`: the bones say where the death quest stands - in the list (lying), in the heir's keeping (taken),
    /// or gone from both (they lie again); a lying list is opened where it lies, a taken one's rest asked at a temple.
    // shortcut: no lapsed claim is reset (`openRemains`'s lapse), no list is marked or repaired (`readyList`), and no
    // change to an open list claims it (`claimTouched`) - the realm's container holds the list; upgrade when the
    // remains container's contents reach this host.
    fn remains_step(&mut self, rows: &dyn WindowRows, out: &mut WinOut) {
        let Some(ix) = self.current_ix() else { return };
        let carried = self.ctx.carried.clone();
        let fight = self.ctx.fight;
        let f = self.family.as_mut().expect("family");
        let me = g(Some(&f["people"][ix]), "id").cloned().unwrap_or_default();
        let line = g(Some(f), "id").cloned().unwrap_or_default();
        let n = jsv::list(Some(f), "remains").len();
        let mut changed = false;
        for i in 0..n {
            let r = &f["remains"][i];
            let state = jsv::s_raw(g(Some(r), "state"));
            let by = g(Some(r), "by").cloned().unwrap_or_default();
            if !(state == "lying" || state == "taken") || !(by.is_null() || jsv::strict_eq(Some(&by), Some(&me))) {
                continue;
            }
            let of = g(Some(r), "of").cloned().unwrap_or_default();
            let id = jsv::s_raw(g(Some(r), "id"));
            let name = jsv::s_raw(g(Some(r), "name"));
            let bones = bones_of(&line, &of);
            let in_list = jsv::list(Some(r), "items").iter().any(&bones);
            let kept = carried.iter().any(&bones);
            let r = &mut f["remains"][i];
            if state == "lying" && !in_list && kept {
                jsv::set(r, "state", json!("taken"));
                jsv::set(r, "by", me.clone());
                changed = true;
                out.says.push(text::remains_taken(&name));
            } else if !in_list && !kept {
                let bone =
                    dfo_tail::legacy::heirloom::mint_remains_item(crate::itemart::rules(), &line, &of, &json!(name));
                if let Some(a) = jsv::ensure(r, "items", json!([])).as_array_mut() {
                    a.insert(0, bone);
                }
                jsv::set(r, "state", json!("lying"));
                changed = true;
                if state == "taken" {
                    out.says.push(text::remains_returned(&name));
                }
            } else if state == "taken" && in_list && !kept {
                jsv::set(r, "state", json!("lying"));
                changed = true;
                out.says.push(text::remains_returned(&name));
            }
            let r = &mut f["remains"][i];
            if jsv::str_of(g(Some(r), "state")) == Some("lying") {
                let here = g(Some(r), "place").is_some_and(|pl| rows.legacy_at_place(pl));
                if !here {
                    self.opened_visit.remove(&id);
                    continue;
                }
                if self.opened_visit.contains(&id) || fight {
                    continue;
                }
                // `deps.openRemains(r, r.items)`: the world opens the list where it lies
                out.intents.push(ask(SCREEN, "openRemains", &[&id]));
                self.opened_visit.insert(id);
                if !jsv::truthy(g(Some(r), "found")) {
                    jsv::set(r, "found", json!(true));
                    changed = true;
                    out.says.push(text::remains_found(&name));
                }
            } else if !self.rest_asked.contains(&id) && rows.legacy_at_rest() {
                // `deps.askRest(name, () => layToRest(r))`: the rest's ask, answered by the press "Rest" <id>
                out.intents.push(ask(SCREEN, "askRest", &[&id, &name]));
                self.rest_asked.insert(id);
            }
        }
        if !rows.legacy_at_rest() {
            self.rest_asked.clear();
        }
        let sig = jsv::list(Some(f), "remains")
            .iter()
            .map(|r| {
                format!(
                    "{}:{}:{}",
                    jsv::s_raw(g(Some(r), "id")),
                    jsv::list(Some(r), "items").len(),
                    jsv::s_raw(g(Some(r), "state"))
                )
            })
            .collect::<Vec<_>>()
            .join("|");
        if sig != self.remains_sig {
            changed |= !self.remains_sig.is_empty();
            self.remains_sig = sig;
        }
        if changed {
            self.touch_store(out);
        }
    }

    /// `layToRest(r)` (the press "Rest" <remains id>): the bones given up, the blessing on the one who laid them, the
    /// heirloom attuned, the towns told. The item moves are the world's (`takeItem`, `bless`, `attune` asks).
    pub fn lay_to_rest(&mut self, id: &str) -> WinOut {
        let mut out = WinOut::default();
        let ctx = self.ctx.clone();
        let Some(f) = self.family.as_mut() else { return out };
        let line = g(Some(f), "id").cloned().unwrap_or_default();
        let Some(i) = jsv::list(Some(f), "remains").iter().position(|r| jsv::s_raw(g(Some(r), "id")) == id) else {
            return out;
        };
        let r = f["remains"][i].clone();
        let of = g(Some(&r), "of").cloned().unwrap_or_default();
        let Some(bones) = ctx.carried.iter().find(|it| bones_of(&line, &of)(it)) else { return out };
        if jsv::str_of(g(Some(&r), "state")) != Some("taken") {
            return out;
        }
        out.intents.push(ask(SCREEN, "takeItem", &[&bones.to_string()]));
        let name = jsv::s_raw(g(Some(&r), "name"));
        if let Some(fallen) = dfo_tail::legacy::family::person_of(f, Some(&of)) {
            let b = dfo_tail::legacy::heirloom::blessing_of(fallen, &json!(name));
            let skill = b["skill"].clone();
            let before = dfo_tail::legacy::heirloom::blessed_in(ctx.entity.as_ref(), &skill);
            let mut after_e = ctx.entity.clone().unwrap_or_else(|| json!({}));
            if let Some(a) = jsv::ensure(&mut after_e, "legacyBlessings", json!([])).as_array_mut() {
                a.push(b.clone());
            }
            let gain = dfo_tail::legacy::heirloom::blessed_in(Some(&after_e), &skill) - before;
            let sk = dfo_sheet::skills::SKILL_NAMES_EN.get(jsv::i(Some(&skill)) as usize).copied().unwrap_or("skill");
            out.intents.push(ask(SCREEN, "bless", &[&b.to_string()]));
            out.says.push(text::rested(&name, sk, Some(gain)));
        }
        if let Some(h) = ctx.carried.iter().find(|it| {
            dfo_tail::legacy::heirloom::is_heirloom(Some(it))
                && jsv::strict_eq(g(g(Some(it), "heirloom"), "line"), Some(&line))
                && jsv::i(g(g(Some(it), "heirloom"), "of")) == jsv::i(Some(&of))
        }) {
            let mut a = h.clone();
            dfo_tail::legacy::heirloom::attune_heirloom(&mut a);
            out.intents.push(ask(SCREEN, "attune", &[&a.to_string()]));
            out.says.push(text::attuned(
                &jsv::s_raw(g(g(Some(&a), "heirloom"), "base")),
                jsv::n(g(g(Some(&a), "heirloom"), "gen")),
            ));
        }
        let r = &mut f["remains"][i];
        jsv::set(r, "state", json!("rested"));
        jsv::set(r, "restedAt", jsv::num(ctx.clock.now));
        jsv::set(r, "items", json!([]));
        jsv::del(r, "first");
        // `tellNews('rested', r.name, deps.here()?.mapId)`
        // shortcut: the news is told in the seat alone (no map id of the town stood in reaches a press); upgrade with
        // a here-map row on the ctx.
        dfo_tail::legacy::influence::note_news(f, "rested", &name, ctx.clock.sky, None);
        self.touch_store(&mut out);
        out
    }

    /// `weddingStep(p)`: at the temple of the betrothed's town, the wedding asked once a visit (`deps.askWed`),
    /// answered by the press "Wed" <resident id> (the name kept) or "WedName" (the house's name taken).
    fn wedding_step(&mut self, rows: &dyn WindowRows, out: &mut WinOut) {
        let Some(ix) = self.current_ix() else { return };
        let Some(temple) = rows.legacy_temple() else {
            self.wedding_asked = false;
            return;
        };
        let f = self.family.as_ref().expect("family");
        let Some((rid, c)) = dfo_tail::legacy::marriage::betrothal_of(&f["people"][ix]) else { return };
        if self.wedding_asked || (temple as i64 as u32) != jsv::u(g(Some(&c), "mapId")) {
            return;
        }
        let sur = jsv::s_raw(g(Some(f), "surname"));
        out.intents.push(ask(SCREEN, "askWed", &[&rid, &jsv::s_raw(g(Some(&c), "name")), &sur]));
        self.wedding_asked = true;
        self.wed_census = rows.legacy_resident_now(&rid);
    }

    /// `weddingNow(p, rid, c, takeName)`.
    pub fn wedding_now(&mut self, rid: &str, take_name: Option<bool>) -> WinOut {
        let mut out = WinOut::default();
        let ctx = self.ctx.clone();
        let Some(ix) = self.current_ix() else { return out };
        let census = self.wed_census.take();
        let f = self.family.as_mut().expect("family");
        use dfo_tail::legacy::marriage as m;
        if m::spouse_of(f, ix).is_some() {
            return out;
        }
        let Some((brid, c)) = m::betrothal_of(&f["people"][ix]) else { return out };
        if brid != rid {
            return out;
        }
        let first = m::split_name(g(Some(&c), "name")).0;
        if m::resident_in_house(f, Some(&json!(rid))) {
            m::forget_courtship(jsv::person_mut(f, ix), rid);
            out.says.push(text::wed_elsewhere(&first));
            self.touch_store(&mut out);
            return out;
        }
        let (race, face) = match census.as_ref().filter(|n| jsv::truthy(g(Some(n), "race"))) {
            Some(n) => (n["race"].clone(), g(Some(n), "face").cloned().unwrap_or_default()),
            None => {
                (g(Some(&c), "race").cloned().unwrap_or_default(), g(Some(&c), "face").cloned().unwrap_or_default())
            }
        };
        let res =
            json!({ "id": rid, "name": c["name"], "sex": c["sex"], "race": race, "face": face, "mapId": c["mapId"] });
        let Some(s) = m::wed(f, ix, &res, jsv::num(ctx.clock.now), take_name.unwrap_or(false)) else { return out };
        jsv::set(jsv::person_mut(f, ix), "childDay", jsv::num(m::day_of(Some(&json!(ctx.clock.own)))));
        let sp = &f["people"][s];
        let full = dfo_tail::legacy::family::full_name_of(
            &jsv::s_raw(g(Some(sp), "given")),
            &jsv::s_raw(g(Some(sp), "surname")),
        );
        dfo_tail::legacy::influence::note_news(f, "wed", &full, ctx.clock.sky, g(Some(&c), "mapId"));
        out.says.push(m::text::wed(&full, g(Some(f), "surname")));
        self.touch_store(&mut out);
        out
    }

    /// `mantleRefusal()` / `passMantle()` (the press "Mantle"): an Enduring elder retires to the seat. The retirement,
    /// its heirloom, the save that holds it and the tombstone are the realm's (`passMantle` asked); the Succession
    /// opens on the line it answers with.
    pub fn pass_mantle(&mut self) -> WinOut {
        let why = self.mantle_refusal();
        let mut out = WinOut::default();
        match why {
            Some(w) => out.says.push(w),
            None => out.intents.push(ask(SCREEN, "passMantle", &[])),
        }
        out
    }

    fn mantle_refusal(&self) -> Option<String> {
        let f = self.family.as_ref();
        let p = f.and_then(current_of);
        let (Some(f), Some(p)) = (f, p) else { return Some("Only an Enduring house passes its mantle.".into()) };
        if jsv::str_of(g(Some(f), "model")) != Some(dfo_tail::legacy::family::MODEL_ENDURING) {
            return Some("Only an Enduring house passes its mantle.".into());
        }
        if jsv::truthy(g(Some(f), "pending")) {
            return Some(text::PENDING.into());
        }
        if !dfo_tail::legacy::age::is_elder(Some(p), Some(&json!(self.lived(p)))) {
            return Some(format!("{} is not yet an elder of the house.", jsv::s_raw(g(Some(p), "given"))));
        }
        if self.ctx.fight {
            return Some(text::FIGHT.into());
        }
        None
    }

    /// `topicRows(res, ctx)`: the talk's legacy rows for a Living World resident - the courtship's topics, then the
    /// courting deeds (COURT-DEEDS) while the regards are kept. Their answers are flagged (answerTopic, answerDeed).
    pub fn topic_rows(&self, res: &Value, regard: f64, regards_on: bool) -> Vec<TopicRow> {
        let Some(f) = self.family.as_ref() else { return Vec::new() };
        let Some(ix) = self.current_ix() else { return Vec::new() };
        let me = &f["people"][ix];
        let played = self.cid.is_none() || jsv::str_of(g(Some(me), "characterId")) == self.cid.as_deref();
        if jsv::truthy(g(Some(f), "pending")) || !played || !jsv::truthy(g(Some(res), "id")) {
            return Vec::new();
        }
        use dfo_tail::legacy::{deeds, marriage as m};
        let mut rows: Vec<TopicRow> = m::topics_for(f, Some(ix), res, regard.trunc())
            .into_iter()
            .map(|t| TopicRow { topic: t.into(), label: m::topic_label(t).into() })
            .collect();
        if regards_on {
            rows.extend(
                deeds::deeds_for(f, Some(ix), res)
                    .into_iter()
                    .map(|k| TopicRow { topic: format!("deed:{k}"), label: deeds::deed_label(k) }),
            );
        }
        rows
    }

    /// `newsFor(mapId, t)`: what a town says of the house at its minute `t`, heard first on the one played's clock.
    pub fn news_for(&mut self, map_id: f64, t: f64, out: &mut WinOut) -> Vec<Value> {
        let Some(ix) = self.current_ix() else { return Vec::new() };
        let cid = self.cid.clone();
        let f = self.family.as_mut().expect("family");
        if jsv::truthy(g(Some(f), "pending")) {
            return Vec::new();
        }
        let me = &f["people"][ix];
        let played = cid.is_none() || jsv::str_of(g(Some(me), "characterId")) == cid.as_deref();
        if is_alive(Some(me)) && played {
            let fam = f.clone();
            if dfo_tail::legacy::influence::hear_news(&fam, jsv::person_mut(f, ix), t) {
                self.store(out);
            }
        }
        let f = self.family.as_ref().expect("family");
        dfo_tail::legacy::influence::news_for(f, &jsv::num(map_id), t, g(Some(&f["people"][ix]), "heard"))
    }

    /// `found(model, { atLoad })`: a house founded around the one played. The store's known house is adopted by the
    /// load ([`Self::adopt`]); one who answered no lineage founds none; online a load founds none (LEGACY-CHOICE).
    /// The founding itself (the dice, the siblings' names) is the realm's: asked as `found` <model>.
    pub fn found(&mut self, model: Option<&str>, at_load: bool) -> WinOut {
        let mut out = WinOut::default();
        let e = self.ctx.entity.clone().unwrap_or_default();
        if self.family.is_some() || !jsv::truthy(g(Some(&e), "chargenDone")) {
            return out;
        }
        let chose = model.map(|m| json!(m)).or_else(|| g(Some(&e), "legacyChoice").cloned());
        if jsv::str_of(chose.as_ref()) == Some(dfo_tail::legacy::leaf::NO_LINEAGE) {
            return out;
        }
        if at_load && self.ctx.online {
            return out;
        }
        // CLIENT-DECIDES: none asked names the realm's safe answer online; offline the Features tile's, the realm's to read
        let asked = if dfo_tail::legacy::family::is_model(chose.as_ref()) {
            jsv::s_raw(chose.as_ref())
        } else if self.ctx.online {
            dfo_tail::legacy::family::MODEL_ENDURING.into()
        } else {
            String::new()
        };
        out.intents.push(ask(SCREEN, "found", &[&asked]));
        out
    }
}

/// `legacyFullName(p)` (src/scenes/world.js).
fn full_name(p: &Value) -> String {
    full_name_of(&jsv::s_raw(g(Some(p), "given")), jsv::str_of(g(Some(p), "surname")).unwrap_or(""))
}

/// `legacyHouse(fam, the)` (src/scenes/world.js).
fn house(fam: &Value, the: &str) -> String {
    let w = house_word(g(Some(fam), "surname"));
    if w.is_empty() {
        format!("{the} house")
    } else {
        format!("{the} house of {w}")
    }
}

/// src/scenes/world.js `openLegacySuccession(out)`'s window, of the waiting fall `fall` (`fallOutcome()`).
// shortcut: each heir's sub line names no identity (world.js `legacyIdentity`, the Family tab's identityLine), and no
// past save's line is said; upgrade when the Family tab's identity line is ported.
pub fn succession_of(fam: &Value, fall: &Value) -> Succession {
    let fallen = g(Some(fall), "fallen").cloned().unwrap_or_default();
    let given = jsv::s_raw(g(Some(&fallen), "given"));
    let mut choices: Vec<Heir> = jsv::list(Some(fall), "choices")
        .iter()
        .map(|p| Heir {
            key: format!("p{}", jsv::s_raw(g(Some(p), "id"))),
            name: full_name(p),
            sub: if jsv::truthy(g(Some(p), "characterId")) {
                "They pick up where they left off".into()
            } else {
                "Sets out from the family seat".into()
            },
            act: format!("Carry on as {}", jsv::s_raw(g(Some(p), "given"))),
            why: None,
            confirm: None,
        })
        .collect();
    let newborn = jsv::truthy(g(Some(fall), "newborn"));
    if newborn {
        choices.push(Heir {
            key: "newborn".into(),
            name: format!("A child of {given}"),
            sub: format!("Born of the blood and raised in {}, a new heir comes of age", house(fam, "the")),
            act: "Raise an heir".into(),
            why: None,
            confirm: None,
        });
    }
    let died = g(Some(&fallen), "died").filter(|d| jsv::truthy(Some(d)));
    let title = match died {
        None => format!("{} retires to keep the house", full_name(&fallen)),
        Some(d) if jsv::str_of(g(Some(d), "cause")) == Some("years") => {
            format!("{} has died of their years", full_name(&fallen))
        }
        Some(_) => format!("{} has fallen", full_name(&fallen)),
    };
    let mut lines = vec![
        if died.is_none() {
            format!("{given} has carried the house long enough. The mantle passes on.")
        } else if newborn {
            "You died. Your descendant will take your place.".into()
        } else if !choices.is_empty() {
            "You died. One of your house will take your place.".into()
        } else {
            "You died without a descendant.".into()
        },
        if choices.is_empty() {
            format!(
                "There is no one left of {}. The line ends here, and its tree is kept in the Hall of Ancestors.",
                house(fam, "the")
            )
        } else {
            format!("{} goes on. Who carries the line now?", house(fam, "The"))
        },
    ];
    let estate = jsv::n(g(Some(fall), "estate"));
    if estate > 0.0 && !choices.is_empty() {
        lines.push(format!("The estate of {estate} gold passes to whoever takes up the name."));
    }
    let end_label = if choices.is_empty() { "The line ends" } else { "Let the line end" };
    Succession {
        title,
        lines,
        choices,
        end: Some((end_label.into(), "Yes, let the line end".into())),
        acts: Vec::new(),
        kin: false,
    }
}

// pkg-winrows-rulesp: dfo-rulesp's legacy host wired at the JS host's moments.

/// The page's storages for the law (`localStorage`, `sessionStorage`).
// shortcut: both live for the page; upgrade when the app's storage is fed to the window hosts.
#[derive(Default)]
struct LegacyPage {
    store: Mem,
    tab: Mem,
    die: u64,
}

#[derive(Default)]
struct Mem(Vec<(String, String)>);

impl dfo_tail::legacy::store::Storage for Mem {
    fn get_item(&self, key: &str) -> Result<Option<String>, ()> {
        Ok(self.0.iter().find(|(k, _)| k == key).map(|(_, v)| v.clone()))
    }
    fn set_item(&mut self, key: &str, value: &str) -> Result<(), ()> {
        match self.0.iter_mut().find(|(k, _)| k == key) {
            Some(slot) => slot.1 = value.to_string(),
            None => self.0.push((key.to_string(), value.to_string())),
        }
        Ok(())
    }
    fn remove_item(&mut self, key: &str) -> Result<(), ()> {
        self.0.retain(|(k, _)| k != key);
        Ok(())
    }
    fn keys(&self) -> Result<Vec<String>, ()> {
        Ok(self.0.iter().map(|(k, _)| k.clone()).collect())
    }
}

/// The law's `deps` over the last frame's read (`LegacyCtx`): what it says and asks is gathered as the frame's out.
struct Deps<'a> {
    ctx: &'a LegacyCtx,
    entity: Value,
    page: &'a mut LegacyPage,
    out: WinOut,
}

impl dfo_rulesp::legacy::LegacyDeps for Deps<'_> {
    fn on(&self) -> bool {
        true
    }
    fn online(&self) -> bool {
        self.ctx.online
    }
    fn now(&self) -> f64 {
        self.ctx.clock.now
    }
    fn own(&self) -> f64 {
        self.ctx.clock.own
    }
    // shortcut: the wall and the birth's handoff read the game's minute in ms; upgrade when the frame's wall reaches it.
    fn wall(&self) -> f64 {
        self.ctx.clock.now * 60_000.0
    }
    fn date_now(&self) -> f64 {
        self.ctx.clock.now * 60_000.0
    }
    fn sky(&self) -> Option<f64> {
        Some(self.ctx.clock.sky)
    }
    // pkg-winrows-econroute: world.js legacyDeps, off the frame's rows.
    // shortcut: `height` is not read (no ground lift online); upgrade when the rows carry the height stood at.
    fn here(&mut self, _height: bool) -> Value {
        self.ctx.here.clone().unwrap_or(Value::Null)
    }
    /// world.js `town(h)`: a town stood on outside a dungeon, `{ region, loc, mapId }`.
    fn town(&mut self, here: &Value) -> Value {
        if here.is_null() || here.get("mode").and_then(Value::as_str) == Some("dungeon") {
            return Value::Null;
        }
        self.ctx.town.clone().unwrap_or(Value::Null)
    }
    // shortcut: the town stood in, not places.js nearestTown's search; upgrade when the rows read the region's towns.
    fn nearest_town(&mut self, here: &Value) -> Value {
        self.town(here)
    }
    fn gold(&mut self) -> Value {
        self.ctx.gold.map_or(Value::Null, Value::from)
    }
    fn killer(&mut self) -> Value {
        self.ctx.killer.clone().map_or(Value::Null, Value::from)
    }
    fn say(&mut self, line: String) {
        self.out.says.push(line);
    }
    fn boot(&mut self, search: String) {
        self.out.intents.push(ask(SCREEN, "boot", &[&search]));
    }
    fn search(&mut self) -> String {
        String::new()
    }
    fn load_character(&mut self, cid: &str) -> bool {
        self.out.intents.push(ask(SCREEN, "loadCharacter", &[cid]));
        true
    }
    fn has_save(&mut self, _cid: &str) -> Option<bool> {
        None
    }
    fn save_now(&mut self) -> bool {
        self.out.intents.push(ask(SCREEN, "saveNow", &[]));
        true
    }
    fn in_fight(&mut self) -> bool {
        self.ctx.fight
    }
    fn pay_estate(&mut self, gold: f64) {
        self.out.intents.push(ask(SCREEN, "payEstate", &[&gold.to_string()]));
    }
    fn give_items(&mut self, items: Vec<Value>) {
        self.out.intents.push(ask(SCREEN, "giveItems", &[&Value::Array(items).to_string()]));
    }
    // CLIENT-DECIDES: the death's and the birth's dice (legacyHost.js :764, :961, :964, :1286, :1329) are the page's.
    fn rng(&mut self) -> f64 {
        self.page.die = self.page.die.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (self.page.die >> 11) as f64 / (1u64 << 53) as f64
    }
    fn entity(&mut self) -> &mut Value {
        &mut self.entity
    }
    fn storage(&mut self) -> &mut dyn dfo_tail::legacy::store::Storage {
        &mut self.page.store
    }
    fn tab(&mut self) -> &mut dyn dfo_tail::legacy::store::Storage {
        &mut self.page.tab
    }
    fn realm(&self) -> bool {
        self.ctx.online
    }
    fn tombstone(&mut self, why: &str, keepalive: bool, hold: bool) {
        let (k, h) = (keepalive.to_string(), hold.to_string());
        self.out.intents.push(ask(SCREEN, "tombstone", &[why, &k, &h]));
    }
    fn raise_death(&mut self, at: f64) {
        self.out.intents.push(ask(SCREEN, "raiseDeath", &[&at.to_string()]));
    }
}

impl LegacyHost {
    /// One call into the law over this host's line: the line synced in, the call made, the line taken back.
    fn law_call<R>(&mut self, f: impl FnOnce(&mut dfo_rulesp::legacy::LegacyHost, &mut Deps) -> R) -> WinOut {
        let fam = self.family.clone().unwrap_or(Value::Null);
        let law = self.law.get_or_insert_with(|| dfo_rulesp::legacy::LegacyHost::new(fam.clone(), Value::Null));
        law.family = fam;
        let ctx = self.ctx.clone();
        let entity = ctx.entity.clone().unwrap_or_else(|| json!({}));
        let mut d = Deps { ctx: &ctx, entity, page: &mut self.page, out: WinOut::default() };
        f(law, &mut d);
        let out = d.out;
        self.family = (!law.family.is_null()).then(|| law.family.clone());
        out
    }

    /// legacyHost.js `onDeath()` at the one played's death (decideDeath, writeDeath and the entomb within).
    pub fn on_death(&mut self) -> WinOut {
        self.law_call(|l, d| {
            l.on_death(d);
        })
    }

    /// The frame's health read: the death's moment is the fall from alive (world.js's death hook).
    pub fn health(&mut self, hp: f32) -> WinOut {
        let alive = hp > 0.0;
        let fell = self.was_alive && !alive;
        self.was_alive = alive;
        if fell && self.family.is_some() {
            return self.on_death();
        }
        WinOut::default()
    }

    /// legacyHost.js `raise(rez)`: a party's Resurrect taken for the held death.
    pub fn raise(&mut self, rez: &Value) -> WinOut {
        self.law_call(|l, d| {
            l.raise(rez, d);
        })
    }

    /// legacyHost.js `onBorn()` at a newborn's chargen done, then the law's slow `tick` (its `childrenStep`); lines
    /// this host's own tick said already are not said twice.
    pub fn law_tick(&mut self, said: &[String]) -> WinOut {
        let mut out = self.law_call(|l, d| {
            l.on_born(d);
            l.tick(d);
        });
        out.says.retain(|s| !said.contains(s));
        out
    }

    /// legacyHost.js `answerTopic(t, res, taste, ctx)` and `answerDeed(kind, res, taste, heard)` (a `deed:` topic).
    pub fn answer(&mut self, topic: &str, res: &Value, taste: f64, talk: &Value) -> (String, WinOut) {
        let mut line = String::new();
        let out = self.law_call(|l, d| {
            line = match topic.strip_prefix("deed:") {
                Some(k) => l.answer_deed(k, res, taste, &mut || {}, d),
                None => l.answer_topic(topic, res, taste, talk, d),
            };
        });
        (line, out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_law_runs_over_the_line_and_says_nothing_with_none() {
        let mut h = LegacyHost::default();
        assert!(h.health(10.0).says.is_empty());
        assert!(h.health(0.0).says.is_empty(), "no line: no death written");
        let (line, _) = h.answer("family", &json!({}), 0.0, &json!({}));
        assert!(line.is_empty());
        assert!(h.raise(&json!({})).intents.is_empty());
        let _ = h.law_tick(&[]);
    }
    use serde_json::json;
    use std::cell::RefCell;

    struct Rows {
        line: RefCell<Option<LegacyLine>>,
    }
    impl WindowRows for Rows {
        fn legacy_on(&self) -> bool {
            true
        }
        fn legacy_line(&self) -> Option<LegacyLine> {
            self.line.borrow_mut().take()
        }
        fn legacy_feet(&self, place: &Value) -> Option<[f64; 3]> {
            Some([jsv::n(g(Some(place), "x")), 0.0, 1.0])
        }
    }

    // pkg-winrows-legacy2
    struct Rows2 {
        inner: Rows,
        answers: RefCell<Vec<super::super::feed::Answer>>,
    }
    impl WindowRows for Rows2 {
        fn legacy_on(&self) -> bool {
            true
        }
        fn legacy_line(&self) -> Option<LegacyLine> {
            self.inner.legacy_line()
        }
        fn answers(&self) -> Vec<super::super::feed::Answer> {
            self.answers.borrow_mut().drain(..).collect()
        }
        fn legacy_town(&self) -> Option<Value> {
            Some(json!({ "loc": "Daggerfall", "region": 17, "mapId": 9 }))
        }
        fn legacy_clock(&self) -> Option<LegacyClock> {
            Some(LegacyClock { own: 0.0, now: 10.0, sky: 10.0 })
        }
    }

    #[test]
    fn the_seat_is_noted_and_named_and_a_refused_write_is_said_once_and_tried_again() {
        let f = json!({ "id": "L1", "rev": 1, "model": "bloodline", "surname": "", "currentId": 1,
            "people": [{ "id": 1, "kind": "member", "given": "Ada", "surname": "", "characterId": "c1" }] });
        let rows = Rows2 { inner: line(f), answers: RefCell::new(Vec::new()) };
        let mut h = LegacyHost::default();
        let out = h.frame(&rows);
        assert_eq!(out.says[0], "Daggerfall is your family's seat.");
        assert!(out.says[1].contains("of Daggerfall"));
        assert!(out.intents.iter().any(|i| matches!(i, dfo_intent::Intent::Ui(a) if a.verb == "storeLine")));
        let refused = || super::super::feed::Answer {
            screen: SCREEN.into(),
            verb: "storeLine".into(),
            args: vec![],
            reply: json!({ "ok": false }),
        };
        rows.answers.borrow_mut().push(refused());
        let out = h.frame(&rows);
        assert_eq!(out.says, vec![text::NOT_STORED.to_string()]);
        assert!(
            out.intents.iter().any(|i| matches!(i, dfo_intent::Intent::Ui(a) if a.verb == "storeLine")),
            "tried again"
        );
        rows.answers.borrow_mut().push(refused());
        assert!(h.frame(&rows).says.is_empty(), "said once");
    }

    #[test]
    fn a_dead_holders_deed_is_asked_once_and_given() {
        let f = json!({ "id": "L1", "rev": 1, "model": "bloodline", "surname": "Sentinel", "currentId": 2,
            "seat": { "loc": "Daggerfall", "region": 17, "mapId": 9 },
            "houses": [{ "mapId": 9, "buildingKey": 4, "location": "Daggerfall", "by": 1 }],
            "people": [{ "id": 1, "kind": "member", "given": "Ada", "surname": "Sentinel", "died": { "at": 1 } },
                       { "id": 2, "kind": "member", "given": "Bren", "surname": "Sentinel", "characterId": "c1" }] });
        let rows = Rows2 { inner: line(f), answers: RefCell::new(Vec::new()) };
        let mut h = LegacyHost::default();
        let out = h.frame(&rows);
        let asked: Vec<_> = out
            .intents
            .iter()
            .filter_map(|i| match i {
                dfo_intent::Intent::Ui(a) if a.verb == "inheritHouse" => Some(a.args.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(asked.len(), 1);
        assert!(!h
            .frame(&rows)
            .intents
            .iter()
            .any(|i| matches!(i, dfo_intent::Intent::Ui(a) if a.verb == "inheritHouse")));
        rows.answers.borrow_mut().push(super::super::feed::Answer {
            screen: SCREEN.into(),
            verb: "inheritHouse".into(),
            args: asked[0].clone(),
            reply: json!({ "ok": true, "data": "given" }),
        });
        let out = h.frame(&rows);
        assert_eq!(out.says, vec![text::deed("Daggerfall", "Ada")]);
        let fam = h.family.as_ref().unwrap();
        assert_eq!(fam["people"][1]["deedsTaken"], json!(["9:4"]));
    }

    fn line(f: Value) -> Rows {
        Rows { line: RefCell::new(Some(LegacyLine { stored: Some(f), saved: None, cid: Some("c1".into()) })) }
    }

    fn person(id: i64, given: &str, cid: Option<&str>) -> Value {
        json!({ "id": id, "kind": "member", "given": given, "surname": "Sentinel", "characterId": cid })
    }

    #[test]
    fn the_estate_and_the_bequest_are_paid_once_as_legacy_host_says() {
        let mut a = person(1, "Ada", Some("c1"));
        a["estate"] = json!(120);
        a["bequest"] = json!([{ "name": "Ring", "heirloom": { "base": "Silver Ring" } }]);
        let f = json!({ "id": "L1", "rev": 3, "model": "bloodline", "surname": "Sentinel", "currentId": 1,
            "people": [a], "remains": [{ "id": "r9", "state": "lying", "items": [{}], "place": { "x": 4 } }] });
        let mut h = LegacyHost::default();
        let rows = line(f);
        let out = h.frame(&rows);
        assert_eq!(
            out.says,
            vec![
                "The estate left you a letter of credit for 120 gold.".to_string(),
                "Your elder's bequest is yours: Silver Ring.".to_string(),
            ]
        );
        assert_eq!(out.intents[0], ask(SCREEN, "payEstate", &["120"]));
        assert_eq!(h.stand, vec![(json!("r9"), [4.0, 0.0, 1.0])]);
        assert!(h.frame(&rows).says.is_empty(), "paid once");
    }

    #[test]
    fn a_waiting_fall_stands_the_succession_and_its_choice_is_asked() {
        let mut fallen = person(1, "Ada", Some("c1"));
        fallen["died"] = json!({ "at": 5, "cause": "fell" });
        let f = json!({ "id": "L1", "rev": 1, "model": "bloodline", "surname": "Sentinel", "currentId": 1,
            "pending": { "fallenId": 1, "estate": 40 }, "people": [fallen, person(2, "Bren", None)] });
        let mut h = LegacyHost::default();
        let out = h.frame(&line(f));
        assert_eq!(out.opens, vec![PanelId::Succession]);
        let s = h.succession.clone().expect("window");
        assert_eq!(s.title, "Ada Sentinel has fallen");
        assert_eq!(s.choices[0].key, "p2");
        assert_eq!(s.choices[0].act, "Carry on as Bren");
        assert!(s.lines.contains(&"The estate of 40 gold passes to whoever takes up the name.".to_string()));
        assert_eq!(h.press("Choose", "p2").intents, vec![ask(SCREEN, "succeed", &["p2"])]);
        assert!(h.press("Choose", "p7").intents.is_empty());
        assert_eq!(h.press("End", "").intents, vec![ask(SCREEN, "endLine", &[])]);
    }
}
