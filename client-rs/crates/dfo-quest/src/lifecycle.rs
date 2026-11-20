//! The machine's lifecycle the JS client runs (`machine.js`, `mainSpine.js`): the save envelope and its load, owed
//! starts and the main spine, a quest set aside and reclaimed, a quest restarted, a failed main story step taken up
//! again.

use serde_json::{json, Value};

use crate::action::Kind;
use crate::machine::{owe_start, push_once, Machine, Spine};
use crate::quest::{Globals, SiteLink};
use crate::regexes::compile;
use crate::resource::Resource;
use crate::save::{is_gold_pieces, shift_quest_stamps};
use crate::text::QResult;
use crate::{Quest, QuestTables, World};

/// The backbone (`SPINE`).
pub const SPINE: &str = "S0000999";
/// The quest that starts it (`SPINE_OPENER`).
pub const SPINE_OPENER: &str = "_BRISIEN";
/// The Curse of Daggerfall, begun beside the opener (`SPINE_CURSE`).
pub const SPINE_CURSE: &str = "S0000977";
/// Quest ticks between the spine's and the owed starts' checks (`SPINE_CHECK_TICKS`).
pub const SPINE_CHECK_TICKS: u64 = 30;
/// The most `start quest`s owed at once (`STARTS_OWED_MAX`).
pub const STARTS_OWED_MAX: usize = 16;
/// The longest an owed start waits between two tries, in quest ticks (`STARTS_WAIT_MAX_TICKS`).
pub const STARTS_WAIT_MAX_TICKS: u64 = 5 * 60 * 10;

/// `isMainStoryQuest`: Daggerfall's S group by number, its aftermath (S00001xx), the guilds' S00005xx and the world's
/// own quests apart.
pub fn is_main_story_quest(name: &str) -> bool {
    compile!(r"^(?i)S\d{7}$").is_match(name)
        && !compile!(r"^(?i)S0000[15]\d\d$").is_match(name)
        && !crate::machine::PROTECTED_QUESTS
            .iter()
            .any(|p| p.eq_ignore_ascii_case(name))
}

fn is_protected(name: &str) -> bool {
    crate::machine::PROTECTED_QUESTS
        .iter()
        .any(|p| p.eq_ignore_ascii_case(name))
}

/// `questPaidOut`: the quest has paid what a restart cannot take back - a lesson, or an item handed over that is the
/// player's for good.
pub fn quest_paid_out(q: &Quest) -> bool {
    for a in q.tasks.iter().flat_map(|t| &t.actions) {
        if !a.is_complete {
            continue;
        }
        let symbol = match &a.kind {
            Kind::TrainPc(_) => return true,
            Kind::GivePc(g) if !g.is_nothing => &g.item_symbol,
            Kind::GetItem(g) => &g.item_symbol,
            _ => continue,
        };
        let Some(it) = q.resource(&symbol.name).and_then(Resource::item) else {
            continue;
        };
        let df = it.data.as_ref();
        if !df.is_some_and(is_gold_pieces)
            && (it.made_permanent
                || df.is_some_and(|d| {
                    !d.get("questItem")
                        .is_some_and(|x| x.as_bool() == Some(true))
                }))
        {
            return true;
        }
    }
    false
}

/// `holdsQuestorDoor`: a Person is its questor by the player's click.
pub fn holds_questor_door(q: &Quest) -> bool {
    q.resources.iter().filter_map(Resource::person).any(|p| {
        let d = &p.questor_data;
        p.is_questor && (d.hash != 0 || d.name_seed != 0 || d.map_id != 0 || d.building_key != 0)
    })
}

fn end_quest_ran(q: &Quest) -> bool {
    q.tasks
        .iter()
        .flat_map(|t| &t.actions)
        .any(|a| matches!(a.kind, Kind::EndQuest(_)) && a.is_complete)
}

/// `storySuccessors`: the quests a script's `start quest` lines start, upper case.
pub fn story_successors(lines: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for line in lines {
        if let Some(c) = compile!(r"^(?i)\s*start quest (?:(\d+) \d+|(\w+))").captures(line) {
            let name = match (c.get(1), c.get(2)) {
                (Some(n), _) => format!("S{:0>7}", n.as_str()),
                (None, Some(w)) => w.as_str().to_uppercase(),
                _ => continue,
            };
            push_once(&mut out, &name);
        }
    }
    out
}

/// `storyShape`: what a step's script says of the story.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StoryShape {
    /// The story steps its `start quest` lines start.
    pub next: Vec<String>,
    /// The global variables it sets itself.
    pub sets: Vec<i32>,
    /// The globals whose link task would do the step's work again.
    pub replays: Vec<i32>,
}

/// `storyShape(lines)`.
pub fn story_shape(lines: &[String], tables: &QuestTables) -> StoryShape {
    let start = lines
        .iter()
        .position(|l| compile!(r"^(?i)\s*QBN:").is_match(l));
    let qbn: &[String] = start.map_or(&[], |i| lines.get(i + 1..).unwrap_or(&[]));
    let table = tables.global_vars().ok();
    let (mut sets, mut replays, mut links) = (Vec::new(), Vec::new(), Vec::new());
    for (i, line) in qbn.iter().enumerate() {
        let Some(c) = compile!(r"^([A-Za-z][A-Za-z0-9_]*) (_[A-Za-z0-9_.]+_)\s*$").captures(line)
        else {
            continue;
        };
        let (Some(name), Some(symbol)) = (c.get(1), c.get(2)) else {
            continue;
        };
        let Some(table) = table.filter(|t| t.has_value(name.as_str())) else {
            continue;
        };
        let Some(id) = table
            .value("id", name.as_str())
            .ok()
            .and_then(crate::text::int_try_parse)
        else {
            continue;
        };
        let body: Vec<&str> = qbn[i + 1..]
            .iter()
            .take_while(|l| compile!(r"^\s+\S").is_match(l))
            .map(|l| crate::text::js_trim(l))
            .collect();
        links.push((id, symbol.as_str().to_string()));
        let trigger = compile!(
            r"^(?i)(when|toting|clicked|have|pc at|repute with|killed|injured|daily from|level)\b"
        );
        if body.first().is_some_and(|b| trigger.is_match(b)) && !sets.contains(&id) {
            sets.push(id);
        }
        let work = compile!(
            r"^(?i)(start quest|give pc|get item|train pc|end quest|make \S+ permanent|change repute with \S+ by \+?\d)"
        );
        if body.iter().any(|b| work.is_match(b)) && !replays.contains(&id) {
            replays.push(id);
        }
    }
    let started: Vec<&str> = qbn
        .iter()
        .filter_map(|l| {
            compile!(r"^(?i)\s*(?:start task|setvar) (\S+)\s*$")
                .captures(l)
                .and_then(|c| c.get(1))
                .map(|m| m.as_str())
        })
        .collect();
    for (id, symbol) in links {
        if started.contains(&symbol.as_str()) && !sets.contains(&id) {
            sets.push(id);
        }
    }
    StoryShape {
        next: story_successors(qbn)
            .into_iter()
            .filter(|n| is_main_story_quest(n))
            .collect(),
        sets,
        replays,
    }
}

/// `revealNearSites`: each Place taken in a town other than the one asked (`nearSite`) is put on the travel map.
pub fn reveal_near_sites(q: &Quest, world: &mut dyn World) -> usize {
    q.resources
        .iter()
        .filter_map(|r| r.place()?.site.as_ref())
        .filter(|s| s.near_site)
        .filter(|s| world.discover_named_location(&s.region_name, &s.location_name))
        .count()
}

/// `spineRecord`: the record as saved, and what the saved table says of it.
pub fn spine_record(saved: Option<&Value>, names: &[String]) -> Spine {
    let has = |n: &str| names.iter().any(|x| x.eq_ignore_ascii_case(n));
    let flag = |k: &str| saved.and_then(|s| s.get(k)) == Some(&json!(true));
    Spine {
        opened: flag("opened") || has(SPINE_OPENER) || has(SPINE_CURSE),
        ran: flag("ran") || has(SPINE),
    }
}

fn opener_started_spine(q: &Quest) -> bool {
    q.tasks.iter().flat_map(|t| &t.actions).any(|a| {
        a.is_complete
            && matches!(&a.kind, Kind::StartQuest(s) if s.quest_name.eq_ignore_ascii_case(SPINE) || s.quest_index1 == 999)
    })
}

/// `owedStarts`: a save's owed starts as written, the first STARTS_OWED_MAX.
pub fn owed_starts(v: Option<&Value>) -> Vec<(String, i32)> {
    let mut out: Vec<(String, i32)> = Vec::new();
    for o in v.and_then(Value::as_array).into_iter().flatten() {
        if out.len() >= STARTS_OWED_MAX {
            break;
        }
        let Some(name) = o.get("name").and_then(Value::as_str) else {
            continue;
        };
        if !compile!(r"^[\w$]{1,32}$").is_match(name) || out.iter().any(|(n, _)| n == name) {
            continue;
        }
        let faction = o
            .get("factionId")
            .and_then(Value::as_i64)
            .filter(|f| f.abs() < (1 << 53))
            .unwrap_or(0) as i32;
        out.push((name.to_string(), faction));
    }
    out
}

/// Why a quest may not be set aside, restarted or taken up again (`{ ok: false, reason }`).
pub type Refusal = String;

/// A check that may refuse a quest a lifecycle step.
pub type RefuseFn = dyn Fn(&Quest) -> Option<Refusal>;

impl Machine {
    // ---- owed starts and the spine ----

    /// `spineOwed`: the game is owed its backbone.
    pub fn spine_owed(&self) -> bool {
        if self.spine.ran || !self.story_started.is_empty() {
            return false;
        }
        if self
            .to_invoke
            .iter()
            .any(|q| q.name.eq_ignore_ascii_case(SPINE))
        {
            return false;
        }
        if let Some(q) = self
            .quests
            .iter()
            .find(|q| q.name.eq_ignore_ascii_case(SPINE_OPENER))
        {
            return opener_started_spine(q);
        }
        self.spine.opened
    }

    /// `keepSpine`: an owed backbone is scheduled; one that will not parse is asked again at the next check.
    pub fn keep_spine(&mut self, world: &mut dyn World) -> bool {
        if !self.spine_owed() {
            return false;
        }
        let quest = world.quest_source(SPINE).and_then(|lines| {
            {
                let dice = (self.new_dice)(SPINE);
                self.parse(&lines, 0, world, dice)
            }
            .ok()
        });
        self.spine_tries += 1;
        match quest {
            Some(q) => {
                self.to_invoke.push(q);
                true
            }
            None => false,
        }
    }

    /// `seedSpine`: an opener the journal's archive files began in this game (`names`, its filed quests).
    pub fn seed_spine(&mut self, names: &[&str]) {
        if names.iter().any(|n| n.eq_ignore_ascii_case(SPINE_OPENER)) {
            self.spine.opened = true;
        }
    }

    /// `_runsNamed`: a quest of this name runs or waits to start.
    pub fn runs_named(&self, name: &str) -> bool {
        self.to_invoke
            .iter()
            .any(|q| q.name.eq_ignore_ascii_case(name))
            || self
                .quests
                .iter()
                .any(|q| !q.tombstoned && q.name.eq_ignore_ascii_case(name))
    }

    /// `oweStart`.
    pub fn owe_start(&mut self, name: &str, faction_id: i32) -> bool {
        owe_start(&mut self.starts_owed, name, faction_id)
    }

    /// `scheduleQuestByName`: parsed now, started on the next tick; `None` with no script or no parse.
    pub fn schedule_by_name(
        &mut self,
        name: &str,
        faction_id: i32,
        world: &mut dyn World,
    ) -> Option<u64> {
        let lines = world.quest_source(name)?;
        let dice = (self.new_dice)(name);
        let quest = self.parse(&lines, faction_id, world, dice).ok()?;
        let uid = quest.uid;
        self.to_invoke.push(quest);
        Some(uid)
    }

    /// `startQuestOwed`: scheduled, or owed where a script will not parse here.
    pub fn start_quest_owed(&mut self, name: &str, world: &mut dyn World) -> Option<u64> {
        let lines = world.quest_source(name)?;
        let dice = (self.new_dice)(name);
        match self.parse(&lines, 0, world, dice) {
            Ok(q) => {
                let uid = q.uid;
                self.to_invoke.push(q);
                Some(uid)
            }
            Err(_) => {
                self.owe_start(name, 0);
                None
            }
        }
    }

    /// `startQuestByName`: parsed and started at once.
    pub fn start_by_name(
        &mut self,
        name: &str,
        faction_id: i32,
        world: &mut dyn World,
    ) -> Option<u64> {
        let lines = world.quest_source(name)?;
        let dice = (self.new_dice)(name);
        let quest = self.parse(&lines, faction_id, world, dice).ok()?;
        self.start(quest, world).ok()
    }

    /// `startByNameOwed`: started at once, owed where it will not parse here.
    pub fn start_by_name_owed(
        &mut self,
        name: &str,
        faction_id: i32,
        world: &mut dyn World,
    ) -> Option<u64> {
        let lines = world.quest_source(name)?;
        let parsed = {
            let dice = (self.new_dice)(name);
            self.parse(&lines, faction_id, world, dice)
        };
        match parsed {
            Ok(q) => self.start(q, world).ok(),
            Err(_) => {
                self.owe_start(name, faction_id);
                None
            }
        }
    }

    /// `keepStarts`: each owed start asked again; a failed try waits twice as long as the last. Answers how many it
    /// scheduled.
    pub fn keep_starts(&mut self, world: &mut dyn World) -> usize {
        let mut still = Vec::new();
        let mut scheduled = 0;
        for (name, faction) in std::mem::take(&mut self.starts_owed) {
            if self.runs_named(&name) {
                continue;
            }
            let (n, due) = self.starts_tried.get(&name).copied().unwrap_or((0, 0));
            if self.beat < due {
                still.push((name, faction));
                continue;
            }
            let quest = world.quest_source(&name).and_then(|lines| {
                {
                    let dice = (self.new_dice)(&name);
                    self.parse(&lines, faction, world, dice)
                }
                .ok()
            });
            match quest {
                Some(q) => {
                    self.to_invoke.push(q);
                    self.starts_tried.remove(&name);
                    scheduled += 1;
                }
                None => {
                    let wait = STARTS_WAIT_MAX_TICKS.min(SPINE_CHECK_TICKS << n.min(16));
                    self.starts_tried
                        .insert(name.clone(), (n + 1, self.beat + wait));
                    still.push((name, faction));
                }
            }
        }
        self.starts_owed = still;
        scheduled
    }

    /// The machine's tick count (`beat`).
    pub fn beat(&self) -> u64 {
        self.beat
    }

    /// The quests waiting for the next tick to start.
    pub fn scheduled(&self) -> &[Quest] {
        &self.to_invoke
    }

    // ---- the save envelope ----

    /// `getSaveData`: the site links, every quest, the globals, the story's and the spine's record, the scheduled
    /// quests, the owed starts and the share memory.
    pub fn save_data(&self, world: &dyn World) -> Value {
        let mut links: Vec<(u64, &SiteLink)> = self
            .quests
            .iter()
            .flat_map(|q| q.site_links.iter().map(move |l| (q.uid, l)))
            .collect();
        links.sort_by_key(|(_, l)| l.seq);
        let mut v = json!({
            "siteLinks": links.iter().map(|(uid, l)| l.save_value(*uid)).collect::<Vec<_>>(),
            "quests": self.quests.iter().map(|q| q.save_data(world)).collect::<Vec<_>>(),
            "globalVars": self.globals.0.iter().map(|(k, b)| json!([k, b])).collect::<Vec<_>>(),
            "storyStarted": self.story_started,
            "storyEnded": self.story_ended,
        });
        if !self.to_invoke.is_empty() {
            v["toInvoke"] =
                Value::Array(self.to_invoke.iter().map(|q| q.save_data(world)).collect());
        }
        let names: Vec<String> = self.quests.iter().map(|q| q.name.clone()).collect();
        let spine = spine_record(
            Some(&json!({ "opened": self.spine.opened, "ran": self.spine.ran })),
            &names,
        );
        if spine.opened || spine.ran {
            v["spine"] = json!({ "opened": spine.opened, "ran": spine.ran });
        }
        if !self.starts_owed.is_empty() {
            v["startsOwed"] = Value::Array(
                self.starts_owed
                    .iter()
                    .map(|(n, f)| json!({ "name": n, "factionId": f }))
                    .collect(),
            );
        }
        if let Some(m) = self.share_memory() {
            v["shareMemory"] = m;
        }
        v
    }

    fn share_memory(&self) -> Option<Value> {
        let holders: Vec<Value> = self
            .quests
            .iter()
            .filter(|q| !q.holders_heard.is_empty())
            .map(|q| json!([q.uid, q.holders_heard]))
            .collect();
        let sharers: Vec<Value> = self
            .quests
            .iter()
            .filter_map(|q| q.sent_by.as_ref().map(|s| json!([q.uid, s])))
            .collect();
        let any_id = self.quests.iter().any(|q| q.share_id.is_some());
        if self.shared_names.is_empty()
            && self.finished_share_ids.is_empty()
            && self.finished_shared_names.is_empty()
            && holders.is_empty()
            && sharers.is_empty()
            && !any_id
        {
            return None;
        }
        Some(json!({
            "inStep": self.shared_names,
            "finishedIds": self.finished_share_ids,
            "finishedNames": self.finished_shared_names,
            "holders": holders,
            "sharers": sharers,
        }))
    }

    /// `clearState`: a load wipes the machine's own state first (the globals are replaced by the restore).
    pub fn clear_state(&mut self) {
        self.quests.clear();
        self.shared_names.clear();
        self.finished_shared_names.clear();
        self.finished_share_ids.clear();
        self.finished_shares.clear();
        self.story_started.clear();
        self.story_ended.clear();
        self.to_invoke.clear();
        self.starts_owed.clear();
        self.starts_tried.clear();
        self.last_npc = None;
    }

    /// `sharedCandidateNamed`: the quest a share by this name speaks to - the first not tombstoned and running, else
    /// the first set aside.
    pub fn shared_candidate_named(&self, name: &str) -> Option<u64> {
        let mut away = None;
        for q in self
            .quests
            .iter()
            .filter(|q| q.name == name && !q.tombstoned)
        {
            if q.shelved_at.is_none() {
                return Some(q.uid);
            }
            away = away.or(Some(q.uid));
        }
        away
    }

    fn is_shelved(&self, uid: Option<u64>) -> bool {
        uid.and_then(|u| self.quest(u))
            .is_some_and(|q| q.shelved_at.is_some())
    }

    /// `restoreSaveData`: each quest restored on its own (one that will not restore is skipped and logged, the load
    /// goes on), the scheduled quests, the stale site links dropped, the share memory and the story's record.
    pub fn restore(&mut self, data: &Value, world: &mut dyn World) {
        let links: Vec<(u64, SiteLink)> = data
            .get("siteLinks")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(SiteLink::from_save)
            .collect();
        self.starts_owed = owed_starts(data.get("startsOwed"));
        self.starts_tried.clear();
        if let Some(g) = data.get("globalVars").and_then(Value::as_array) {
            let mut globals = Globals::default();
            for e in g {
                if let (Some(k), Some(v)) = (e.get(0).and_then(Value::as_i64), e.get(1)) {
                    globals.insert(k as i32, v.as_bool().unwrap_or(false));
                }
            }
            self.globals = globals;
        }
        let quests: &[Value] = data
            .get("quests")
            .and_then(Value::as_array)
            .map_or(&[], Vec::as_slice);
        let names: Vec<String> = quests
            .iter()
            .filter_map(|q| {
                q.get("questName")
                    .and_then(Value::as_str)
                    .map(str::to_string)
            })
            .collect();
        self.spine = spine_record(data.get("spine"), &names);
        for qd in quests {
            match self.restore_one(qd, world) {
                Ok(mut q) => {
                    if !q.complete && end_quest_ran(&q) {
                        q.ticks_to_end = 2;
                    }
                    if self.quests.iter().any(|x| x.uid == q.uid) {
                        self.fault_load(
                            qd,
                            "An item with the same key has already been added.",
                            world,
                        );
                    } else {
                        self.quests.push(q);
                    }
                }
                Err(e) => self.fault_load(qd, &e.0, world),
            }
        }
        for qd in data
            .get("toInvoke")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            if let Ok(q) = self.restore_one(qd, world) {
                let uid = q.uid;
                if !self.quests.iter().any(|x| x.uid == uid)
                    && !self.to_invoke.iter().any(|x| x.uid == uid)
                {
                    self.to_invoke.push(q);
                }
            }
        }
        // `removeStaleSiteLinks`: a link whose quest did not come back goes
        for (uid, link) in links {
            if let Some(q) = self.quests.iter_mut().find(|q| q.uid == uid) {
                q.site_links.push(link);
            }
        }
        self.restore_share_memory(data.get("shareMemory").filter(|m| m.is_object()));
        self.restore_story(data);
    }

    fn restore_one(&mut self, qd: &Value, world: &mut dyn World) -> QResult<Quest> {
        let name = qd
            .get("questName")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        // the bare quest a restore builds takes a uid of the count before the save's own is set (`new Quest`)
        self.next_uid += 1;
        let q = Quest::from_save(qd, (self.new_dice)(&name), world)?;
        self.next_uid = self.next_uid.max(q.uid);
        Ok(q)
    }

    fn fault_load(&mut self, qd: &Value, why: &str, world: &mut dyn World) {
        let dn = qd.get("displayName").and_then(Value::as_str).unwrap_or("");
        let name = qd.get("questName").and_then(Value::as_str).unwrap_or("");
        world.add_hud_text(&format!(
            "Failed to load quest '{dn} [{name}]'. This is expected if quest mod removed."
        ));
        self.faults
            .push((name.to_string(), crate::text::QuestError(why.to_string())));
    }

    fn restore_share_memory(&mut self, memory: Option<&Value>) {
        let strs = |m: &Value, k: &str| -> Vec<String> {
            m.get(k)
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect()
        };
        let Some(m) = memory else {
            for i in 0..self.quests.len() {
                let q = &self.quests[i];
                let Some(id) = q.share_id.clone() else {
                    continue;
                };
                if q.complete || q.tombstoned {
                    push_once(&mut self.finished_share_ids, &id);
                } else if q.shelved_at.is_none() {
                    let name = q.name.clone();
                    push_once(&mut self.shared_names, &name);
                }
                // shortcut: an older save's received copy (`ql.received`) is the questlines layer's to clear
            }
            return;
        };
        for id in strs(m, "finishedIds").into_iter().filter(|x| !x.is_empty()) {
            push_once(&mut self.finished_share_ids, &id);
        }
        for n in strs(m, "finishedNames") {
            push_once(&mut self.finished_shared_names, &n);
        }
        for n in strs(m, "inStep") {
            let c = self.shared_candidate_named(&n);
            if c.is_some() && !self.is_shelved(c) {
                push_once(&mut self.shared_names, &n);
            }
        }
        for e in m
            .get("holders")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let uid = e.get(0).and_then(Value::as_u64);
            if let (Some(q), Some(accts)) = (
                uid.and_then(|u| self.quests.iter_mut().find(|q| q.uid == u)),
                e.get(1).and_then(Value::as_array),
            ) {
                q.holders_heard = Vec::new();
                for a in accts {
                    let a = a.as_str().map_or_else(|| a.to_string(), str::to_string);
                    push_once(&mut q.holders_heard, &a);
                }
            }
        }
        for e in m
            .get("sharers")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let uid = e.get(0).and_then(Value::as_u64);
            if let (Some(q), Some(a)) = (
                uid.and_then(|u| self.quests.iter_mut().find(|q| q.uid == u)),
                e.get(1).filter(|a| !a.is_null()),
            ) {
                q.sent_by = Some(a.as_str().map_or_else(|| a.to_string(), str::to_string));
            }
        }
    }

    fn restore_story(&mut self, data: &Value) {
        for (key, list) in [("storyStarted", 0), ("storyEnded", 1)] {
            for n in data
                .get(key)
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                let Some(n) = n.as_str().filter(|n| is_main_story_quest(n)) else {
                    continue;
                };
                let n = n.to_uppercase();
                push_once(
                    if list == 0 {
                        &mut self.story_started
                    } else {
                        &mut self.story_ended
                    },
                    &n,
                );
            }
        }
        self.story_legacy = !data.get("storyStarted").is_some_and(Value::is_array);
        if !self.story_legacy {
            return;
        }
        for q in &self.quests {
            if !is_main_story_quest(&q.name) {
                continue;
            }
            let n = q.name.to_uppercase();
            push_once(&mut self.story_started, &n);
            if q.tombstoned {
                push_once(&mut self.story_ended, &n);
            }
        }
        for q in &self.quests {
            if !q.tombstoned && is_main_story_quest(&q.name) {
                let n = q.name.to_uppercase();
                self.story_ended.retain(|x| *x != n);
            }
        }
    }

    // ---- set aside, reclaimed ----

    /// `shelveRefusal`: why the quest may not be set aside now, or `None`. `refuse` is the host's own rung.
    pub fn shelve_refusal(&self, uid: u64, refuse: Option<&RefuseFn>) -> Option<Refusal> {
        let Some(q) = self.quest(uid).filter(|q| !q.complete && !q.tombstoned) else {
            return Some("gone".into());
        };
        if q.shelved_at.is_some() {
            return Some("shelved".into());
        }
        if q.ticks_to_end > 0 {
            return Some("ending".into());
        }
        if is_protected(&q.name) {
            return Some("protected".into());
        }
        refuse.and_then(|f| f(q))
    }

    /// `shelveQuest`: ABANDON, the quest set aside and kept whole - it stops running, its site links are set aside by
    /// Place, a wave in flight is let go.
    pub fn shelve_quest(
        &mut self,
        uid: u64,
        refuse: Option<&RefuseFn>,
        world: &mut dyn World,
    ) -> Result<(), Refusal> {
        if let Some(why) = self.shelve_refusal(uid, refuse) {
            return Err(why);
        }
        let name = self.quest(uid).map(|q| q.name.clone()).unwrap_or_default();
        if self.shared_candidate_named(&name) == Some(uid) {
            self.shared_names.retain(|n| *n != name);
        }
        self.faction_listeners.retain(|(_, u)| *u != uid);
        let now = world.now_seconds().floor() as i64;
        let Some(q) = self.quests.iter_mut().find(|q| q.uid == uid) else {
            return Err("gone".into());
        };
        q.shelved_at = Some(if now != 0 { now } else { 1 });
        let mut sites = Vec::new();
        for l in &q.site_links {
            push_once(&mut sites, &l.place.name);
        }
        sites.retain(|s| !s.is_empty());
        q.shelved_sites = Some(sites);
        q.shelved_items = Some(
            q.resources
                .iter()
                .filter(|r| r.item().is_some_and(|i| !i.made_permanent))
                .filter(|r| world.carries_quest_item(uid, &r.symbol.name))
                .map(|r| r.symbol.name.clone())
                .collect(),
        );
        q.site_links.clear();
        for a in q.tasks.iter_mut().flat_map(|t| t.actions.iter_mut()) {
            if let Kind::CreateFoe(c) = &mut a.kind {
                c.pending_foes = 0;
                c.spawn_in_progress = false;
            }
        }
        world.force_topic_lists_update();
        Ok(())
    }

    /// `reclaimQuest`: the quest set aside, back as it was - its own stamps moved on by the time it was away, its site
    /// links standing again, an item thrown away meanwhile handed back. Answers how many items were handed back.
    pub fn reclaim_quest(&mut self, uid: u64, world: &mut dyn World) -> Result<usize, Refusal> {
        let Some(i) = self
            .quests
            .iter()
            .position(|q| q.uid == uid && !q.tombstoned)
        else {
            return Err("gone".into());
        };
        let Some(shelved_at) = self.quests[i].shelved_at else {
            return Err("running".into());
        };
        let name = self.quests[i].name.clone();
        if !self.is_shelved(self.shared_candidate_named(&name)) {
            return Err("twin".into());
        }
        let now = world.now_seconds().floor() as i64;
        let away = (now - shelved_at).max(0);
        let sites = self.quests[i].shelved_sites.clone().unwrap_or_default();
        let carried = self.quests[i].shelved_items.clone().unwrap_or_default();
        let mut data = self.quests[i].save_data(world);
        data["shelvedAt"] = Value::Null;
        data["shelvedSites"] = Value::Null;
        data["shelvedItems"] = Value::Null;
        shift_quest_stamps(&mut data, away as f64, true, false);
        let dice = std::mem::replace(&mut self.quests[i].dice, Box::new(crate::parser::NoDice));
        let restored = match Quest::from_save(&data, dice, world) {
            Ok(q) => q,
            Err(e) => return Err(e.0),
        };
        let old = std::mem::replace(&mut self.quests[i], restored);
        let q = &mut self.quests[i];
        q.holders_heard = old.holders_heard;
        q.sent_by = old.sent_by;
        for name in &sites {
            let has_site = q
                .resource(name)
                .and_then(Resource::place)
                .is_some_and(|p| p.site.is_some());
            if has_site && !q.site_links.iter().any(|l| l.place.name == *name) {
                let symbol = q
                    .resource(name)
                    .map(|r| r.symbol.clone())
                    .unwrap_or_default();
                let _ = q.create_site_link(&symbol);
            }
        }
        world.relink_quest_topics(uid);
        let mut returned = 0;
        for name in &carried {
            let held = q
                .resource(name)
                .and_then(Resource::item)
                .is_some_and(|it| it.data.is_some());
            if !held || world.keeps_quest_item(uid, name) {
                continue;
            }
            world.give_item_to_player(uid, name, false);
            returned += 1;
        }
        world.force_topic_lists_update();
        Ok(returned)
    }

    // ---- restart ----

    /// `restartRefusal`: why the quest may not be restarted now, or `None`.
    pub fn restart_refusal(&self, uid: u64, refuse: Option<&RefuseFn>) -> Option<Refusal> {
        if let Some(why) = self.shelve_refusal(uid, None) {
            return Some(why);
        }
        let q = self.quest(uid)?;
        if holds_questor_door(q) {
            return Some("questor".into());
        }
        if quest_paid_out(q) {
            return Some("paid".into());
        }
        if q.tasks
            .iter()
            .flat_map(|t| &t.actions)
            .any(|a| a.is_complete && matches!(a.kind, Kind::StartQuest(_)))
        {
            return Some("started".into());
        }
        for parent in self
            .quests
            .iter()
            .filter(|p| p.uid != uid && !p.complete && !p.tombstoned)
        {
            if parent.tasks.iter().flat_map(|t| &t.actions).any(|a| {
                !a.is_complete && matches!(&a.kind, Kind::RunQuest(r) if r.quest_uid == Some(uid))
            }) {
                return Some("child".into());
            }
        }
        refuse.and_then(|f| f(q))
    }

    /// `restartQuest`: the quest thrown away and started again from its own script, the new copy parsed first while
    /// the old still holds its sites. Answers the new copy's uid.
    pub fn restart_quest(
        &mut self,
        uid: u64,
        refuse: Option<&RefuseFn>,
        world: &mut dyn World,
    ) -> Result<u64, Refusal> {
        if let Some(why) = self.restart_refusal(uid, refuse) {
            return Err(why);
        }
        let (name, faction, old_ql) = match self.quest(uid) {
            Some(q) => (q.name.clone(), q.faction_id, q.ql.clone()),
            None => return Err("gone".into()),
        };
        // a stamped quest is read with its branch and restarts stamped, whatever the switch says now
        let source = match old_ql {
            Some(_) => world.quest_source_for_share(&name, Some(true)),
            None => world.quest_source(&name),
        };
        let fresh = source.and_then(|lines| {
            {
                let dice = (self.new_dice)(&name);
                self.parse(&lines, faction, world, dice)
            }
            .ok()
        });
        let Some(mut fresh) = fresh else {
            return Err("unparsed".into());
        };
        if let Some(old) = old_ql {
            fresh.ql = Some(self.questlines_stamp(&fresh, world).unwrap_or(
                crate::questlines::state::QlState {
                    tier: old.tier,
                    ..Default::default()
                },
            ));
        }
        if let Some(old) = self.quest(uid) {
            for r in &old.resources {
                if r.item().is_some_and(|i| i.gold_paid) {
                    if let Some(it) = fresh
                        .resource_mut(&r.symbol.name)
                        .and_then(Resource::item_mut)
                    {
                        it.gold_paid = true;
                    }
                }
            }
        }
        if self.shared_candidate_named(&name) == Some(uid) {
            self.shared_names.retain(|n| *n != name);
        }
        self.remove_quest(uid, world);
        let new_uid = self
            .start(fresh, world)
            .map_err(|_| Refusal::from("failed"))?;
        world.force_topic_lists_update();
        Ok(new_uid)
    }

    // ---- the main story taken up again ----

    fn live_named(&self, n: &str) -> bool {
        self.quests
            .iter()
            .any(|q| !q.tombstoned && q.name.eq_ignore_ascii_case(n))
            || self
                .to_invoke
                .iter()
                .any(|q| q.name.eq_ignore_ascii_case(n))
    }

    /// `storyAgainRefusal`: why a failed step of the main story may not be started again, or `None`.
    pub fn story_again_refusal(&self, name: &str, world: &mut dyn World) -> Option<Refusal> {
        let name = name.to_uppercase();
        if !is_main_story_quest(&name) {
            return Some("protected".into());
        }
        if self.live_named(&name) {
            return Some("running".into());
        }
        if !self.story_ended.contains(&name) {
            return Some("gone".into());
        }
        let mut shapes: std::collections::HashMap<String, Option<StoryShape>> = Default::default();
        let mut shape_of = |n: &str, world: &mut dyn World| -> Option<StoryShape> {
            shapes
                .entry(n.to_string())
                .or_insert_with(|| world.quest_source(n).map(|l| story_shape(&l, &self.tables)))
                .clone()
        };
        let Some(own) = shape_of(&name, world) else {
            return Some("unparsed".into());
        };
        fn needs(
            n: &str,
            seen: &mut Vec<String>,
            shape_of: &mut dyn FnMut(&str) -> Option<StoryShape>,
        ) -> bool {
            let Some(sh) = shape_of(n) else { return false };
            if seen.iter().any(|s| s == n) {
                return false;
            }
            seen.push(n.to_string());
            !sh.sets.is_empty() || sh.next.iter().any(|x| needs(x, seen, shape_of))
        }
        let mut lookup = |n: &str| shape_of(n, world);
        if !needs(&name, &mut Vec::new(), &mut lookup) {
            return Some("needless".into());
        }
        fn began(
            m: &Machine,
            n: &str,
            seen: &mut Vec<String>,
            shape_of: &mut dyn FnMut(&str) -> Option<StoryShape>,
        ) -> bool {
            if seen.iter().any(|s| s == n) {
                return false;
            }
            seen.push(n.to_string());
            if m.story_started.iter().any(|s| s == n) || m.live_named(n) {
                return true;
            }
            let next = shape_of(n).map(|s| s.next).unwrap_or_default();
            next.iter()
                .any(|x| needs(x, &mut Vec::new(), shape_of) && began(m, x, seen, shape_of))
        }
        let next: Vec<String> = own
            .next
            .iter()
            .filter(|n| **n != name)
            .filter(|n| needs(n, &mut Vec::new(), &mut lookup))
            .cloned()
            .collect();
        let set = |id: &i32| self.globals.get(id).copied().unwrap_or(false);
        let carried = if next.is_empty() {
            own.sets.iter().any(set)
        } else {
            next.iter()
                .any(|n| began(self, n, &mut Vec::new(), &mut lookup))
        };
        if carried || own.replays.iter().any(set) {
            return Some("carried".into());
        }
        None
    }

    /// `storyAgainQuests`: the ended steps that may be started again, oldest first.
    pub fn story_again_quests(&self, world: &mut dyn World) -> Vec<String> {
        self.story_ended
            .iter()
            .filter(|n| self.story_again_refusal(n, world).is_none())
            .cloned()
            .collect()
    }

    /// `startStoryAgain`: the failed step started again, running now. Answers its uid.
    pub fn start_story_again(&mut self, name: &str, world: &mut dyn World) -> Result<u64, Refusal> {
        if let Some(why) = self.story_again_refusal(name, world) {
            return Err(why);
        }
        let uid = self
            .start_by_name(&name.to_uppercase(), 0, world)
            .ok_or_else(|| Refusal::from("unparsed"))?;
        world.force_topic_lists_update();
        Ok(uid)
    }

    /// `seedStory`: a save from before the story's record learns it from the journal's archive (`names`, its filed
    /// quests: each began and ended).
    pub fn seed_story(&mut self, names: &[&str]) {
        if !self.story_legacy {
            return;
        }
        for n in names {
            let n = n.to_uppercase();
            if !is_main_story_quest(&n) {
                continue;
            }
            push_once(&mut self.story_started, &n);
            if !self
                .quests
                .iter()
                .any(|q| q.name.eq_ignore_ascii_case(&n) && !q.tombstoned)
            {
                push_once(&mut self.story_ended, &n);
            }
        }
        self.story_legacy = false;
    }

    /// `noteSiteReached`: the player stands inside town `map_id`'s building `building_key` - every incomplete quest's
    /// site there is reached for good. Answers how many were new.
    pub fn note_site_reached(&mut self, map_id: i64, building_key: i64) -> usize {
        if building_key <= 0 {
            return 0;
        }
        let mut n = 0;
        for q in self.quests.iter_mut().filter(|q| !q.complete) {
            for site in q
                .resources
                .iter_mut()
                .filter_map(|r| r.place_mut()?.site.as_mut())
            {
                if site.site_type == crate::bind::SITE_BUILDING
                    && site.map_id == map_id
                    && site.building_key == building_key
                    && !site.reached
                {
                    site.reached = true;
                    n += 1;
                }
            }
        }
        n
    }
}
