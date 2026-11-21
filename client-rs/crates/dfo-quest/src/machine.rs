//! The quest machine (`src/systems/quest/machine.js`): parses scripts, starts quests, ticks them and ends them.

use std::collections::HashMap;

use crate::action::Kind;
use crate::bind::{NpcData, SiteKey};
use crate::message::Message;
use crate::parser::Seat;
use crate::quest::Globals;
use crate::quest::{Ctx, Host, NoHost, Quest};
use crate::resource::Resource;
use crate::table::QuestTables;
use crate::text::{err, QResult, QuestError, Symbol};
use crate::{parser, Dice, ReadySpell, World};

/// A tombstoned quest stays this long (game seconds) before it is removed.
pub const SECONDS_PER_WEEK: f64 = 604_800.0;

/// The main story's quests: an error in one never removes it.
pub const PROTECTED_QUESTS: [&str; 12] = [
    "S0000999", "S0000977", "_BRISIEN", "_STARTIB", "_STARTSK", "_STARTMW", "_STARTIC", "_STARTBM", "_STARTEL",
    "_STARTVW", "_STARTSU", "_STARTHD",
];

/// Makes the dice of a quest the machine starts on its own (`start quest`, `run quest`), by the quest's name.
pub type DiceMaker = Box<dyn FnMut(&str) -> Box<dyn Dice>>;

/// The main spine's record (`spine`): this game's opener begun, its backbone begun.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Spine {
    /// The opener (`_BRISIEN`) began.
    pub opened: bool,
    /// The backbone (`S0000999`) began.
    pub ran: bool,
}

/// The quests a game runs.
pub struct Machine {
    /// The data tables every script reads.
    pub tables: QuestTables,
    /// The global variables every quest shares (Quests-GlobalVars ids).
    pub globals: Globals,
    /// Each quest that failed and why, oldest first, for the host to log (the JS engine's warnings).
    pub faults: Vec<(String, QuestError)>,
    /// The main story's steps begun (`storyStarted`), upper case, first begun first.
    pub story_started: Vec<String>,
    /// The main story's steps that have ended (`storyEnded`).
    pub story_ended: Vec<String>,
    /// A load of a save from before the story's record (`storyLegacy`): `seed_story` reads the journal once.
    pub story_legacy: bool,
    /// The main spine's record.
    pub spine: Spine,
    /// The `start quest`s owed (`startsOwed`): name and faction.
    pub starts_owed: Vec<(String, i32)>,
    /// The shared quests kept in step with the party (`sharedQuestNames`).
    pub shared_names: Vec<String>,
    /// The shared quests finished, by name (`finishedSharedQuestNames`).
    pub finished_shared_names: Vec<String>,
    /// The shared copies finished, by identity (`finishedShareIds`).
    pub finished_share_ids: Vec<String>,
    /// The finished shared copies' final envelopes still to be sent to the party (`_finishedShares`).
    pub(crate) finished_shares: Vec<serde_json::Value>,
    /// The factions a `when ... is available` listens on, first claim first, with its quest (`factionListeners`).
    pub(crate) faction_listeners: Vec<(i32, u64)>,
    pub(crate) quests: Vec<Quest>,
    pub(crate) to_invoke: Vec<Quest>,
    pub(crate) next_uid: u64,
    pub(crate) beat: u64,
    pub(crate) new_dice: DiceMaker,
    pub(crate) last_npc: Option<NpcData>,
    /// Each owed start's failed tries and the beat its next is due at (`_startsTried`).
    pub(crate) starts_tried: HashMap<String, (u32, u64)>,
    pub(crate) spine_tries: u32,
    /// The questlines layer over this machine (`createQuestlines`), `None` for a host with none.
    pub questlines: Option<crate::questlines::layer::Layer>,
}

impl std::fmt::Debug for Machine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Machine").field("quests", &self.quests).field("beat", &self.beat).finish_non_exhaustive()
    }
}

/// The rest of the machine while one quest runs.
struct Others<'a> {
    before: &'a mut [Quest],
    after: &'a mut [Quest],
    to_invoke: &'a mut Vec<Quest>,
    starts_owed: &'a mut Vec<(String, i32)>,
    ended: &'a mut Vec<u64>,
    tables: &'a QuestTables,
    next_uid: &'a mut u64,
    new_dice: &'a mut DiceMaker,
    last_npc: Option<&'a NpcData>,
    faction_listeners: &'a mut Vec<(i32, u64)>,
    /// The running quest is the live copy of a name kept in step with the party (`sharedCopy`).
    shared_copy: bool,
    /// The shares its gold reward is paid in (`rewardShares`).
    reward_shares: i32,
    questlines: Option<&'a mut crate::questlines::layer::Layer>,
}

impl Host for Others<'_> {
    fn add_faction_listener(&mut self, faction_id: i32, uid: u64) {
        if !self.faction_listeners.iter().any(|(f, _)| *f == faction_id) {
            self.faction_listeners.push((faction_id, uid));
        }
    }

    fn remove_faction_listener(&mut self, faction_id: i32) {
        self.faction_listeners.retain(|(f, _)| *f != faction_id);
    }

    fn shared_copy(&self) -> bool {
        self.shared_copy
    }

    fn reward_shares(&self) -> i32 {
        self.reward_shares
    }

    fn questlines(&mut self) -> Option<(&mut crate::questlines::layer::Layer, &QuestTables)> {
        Some((self.questlines.as_deref_mut()?, self.tables))
    }

    fn start_quest(&mut self, name: &str, world: &mut dyn World) -> Option<u64> {
        // `startQuestOwed`: a script that will not parse where the player stands is owed, and asked again
        let lines = world.quest_source(name)?;
        let dice = (self.new_dice)(name);
        let active = active_sites(self.before.iter().chain(self.after.iter()));
        let seat = Seat { active_sites: &active, last_npc: self.last_npc, headless: false };
        match parser::parse_seated(&lines, 0, self.tables, world, dice, self.next_uid, seat) {
            Ok(quest) => {
                let uid = quest.uid;
                self.to_invoke.push(quest);
                Some(uid)
            }
            Err(_) => {
                owe_start(self.starts_owed, name, 0);
                None
            }
        }
    }

    fn quest_outcome(&self, uid: u64) -> Option<(bool, bool)> {
        self.before
            .iter()
            .chain(self.after.iter())
            .chain(self.to_invoke.iter())
            .find(|q| q.uid == uid)
            .map(|q| (q.complete, q.success))
    }

    fn tombstone(&mut self, uid: u64, world: &mut dyn World) {
        // The quest's own `run quest` children end with it, down every level (NoHost cannot reach them).
        let mut children = Vec::new();
        if let Some(q) =
            self.before.iter_mut().chain(self.after.iter_mut()).chain(self.to_invoke.iter_mut()).find(|q| q.uid == uid)
        {
            children.extend(q.tasks.iter().flat_map(|t| &t.actions).filter_map(|a| match &a.kind {
                Kind::RunQuest(r) if r.live => r.quest_uid,
                _ => None,
            }));
            if !q.tombstoned {
                self.ended.push(uid);
            }
            tombstone(q, &mut NoHost, world);
        }
        for child in children {
            if self.quest_outcome(child).is_some_and(|(complete, _)| !complete) {
                self.tombstone(child, world);
            }
        }
    }
}

/// `tombstoneQuest`: the quest's items, actions and site links go, then the quest itself.
fn tombstone(q: &mut Quest, host: &mut dyn Host, world: &mut dyn World) {
    for r in &q.resources {
        if r.item().is_some_and(|i| i.quest_linked && !i.made_permanent) {
            world.remove_item_from_player(q.uid, &r.symbol.name);
        }
    }
    let mut globals = Globals::default();
    let mut ctx = Ctx { world, globals: &mut globals, host };
    for t in &mut q.tasks {
        for a in &mut t.actions {
            a.dispose(&mut ctx);
        }
    }
    q.site_links.clear();
    q.tombstone(ctx.world);
}

impl Machine {
    /// A machine over the tables; `new_dice` makes the dice of the quests it starts by itself.
    pub fn new(tables: QuestTables, new_dice: DiceMaker) -> Machine {
        Machine {
            tables,
            globals: Globals::default(),
            faults: Vec::new(),
            story_started: Vec::new(),
            story_ended: Vec::new(),
            story_legacy: false,
            spine: Spine::default(),
            starts_owed: Vec::new(),
            shared_names: Vec::new(),
            finished_shared_names: Vec::new(),
            finished_share_ids: Vec::new(),
            finished_shares: Vec::new(),
            faction_listeners: Vec::new(),
            quests: Vec::new(),
            to_invoke: Vec::new(),
            next_uid: 0,
            beat: 0,
            new_dice,
            last_npc: None,
            starts_tried: HashMap::new(),
            spine_tries: 0,
            questlines: None,
        }
    }

    /// Reads a script into a quest without starting it (`parseQuestForLists`).
    pub fn parse(
        &mut self,
        lines: &[String],
        faction_id: i32,
        world: &mut dyn World,
        dice: Box<dyn Dice>,
    ) -> QResult<Quest> {
        let active = active_sites(self.quests.iter());
        let seat = Seat { active_sites: &active, last_npc: self.last_npc.as_ref(), headless: false };
        parser::parse_seated(lines, faction_id, &self.tables, world, dice, &mut self.next_uid, seat)
    }

    /// Starts a parsed quest now (`startQuestImmediate`); a uid already running is refused.
    pub fn start(&mut self, mut quest: Quest, world: &mut dyn World) -> QResult<u64> {
        if self.quests.iter().any(|q| q.uid == quest.uid) {
            return err("An item with the same key has already been added.");
        }
        quest.start_time = world.world_seconds();
        quest.smaller_dungeons_state = world.smaller_dungeons_state();
        if !world.is_online() {
            self.adopt_linked_dungeon_size(&mut quest);
        }
        if quest.ql.is_none() {
            quest.ql = self.questlines_stamp(&quest, world);
        }
        let uid = quest.uid;
        let name = quest.name.to_uppercase();
        self.quests.push(quest);
        if crate::lifecycle::is_main_story_quest(&name) {
            push_once(&mut self.story_started, &name);
            self.story_ended.retain(|n| *n != name);
        }
        if name == crate::lifecycle::SPINE {
            self.spine.ran = true;
        } else if name == crate::lifecycle::SPINE_OPENER {
            self.spine.opened = true;
        }
        world.quest_started(uid, &name);
        world.quest_took(uid);
        if let Some(q) = self.quests.last() {
            crate::lifecycle::reveal_near_sites(q, world);
        }
        Ok(uid)
    }

    /// `adoptLinkedDungeonSize` (offline): a dungeon another quest already links keeps the size its markers were
    /// chosen on, where a port size (medium or online) is on either side.
    /// shortcut: links are read in quest start order, not the JS's global link order; exact once links are global.
    fn adopt_linked_dungeon_size(&self, quest: &mut Quest) {
        let port = |s: i32| s == 3 || s == 4;
        for r in &quest.resources {
            let Some(map_id) = r.place().and_then(|p| p.site.as_ref()).filter(|s| s.site_type == 2).map(|s| s.map_id)
            else {
                continue;
            };
            let Some((other, _)) = self.site_links(2, map_id, 0, 0).into_iter().next() else {
                continue;
            };
            let Some(held) = self.quest(other).map(|q| q.smaller_dungeons_state) else {
                continue;
            };
            if other == quest.uid || !(1..=4).contains(&held) || held == quest.smaller_dungeons_state {
                continue;
            }
            if port(held) || port(quest.smaller_dungeons_state) {
                quest.smaller_dungeons_state = held;
                return;
            }
        }
    }

    /// The uid count (`src/systems/quest/quest.js nextUid`'s counter): the JS keeps one per page, so two machines of one page share it.
    pub fn uid_counter(&self) -> u64 {
        self.next_uid
    }

    /// Sets the uid count (see `uid_counter`).
    pub fn set_uid_counter(&mut self, n: u64) {
        self.next_uid = n;
    }

    /// Starts a parsed quest on the next tick (`scheduleQuest`).
    pub fn schedule(&mut self, quest: Quest) {
        self.to_invoke.push(quest);
    }

    /// The running and ended quests, in the order they started.
    pub fn quests(&self) -> &[Quest] {
        &self.quests
    }

    /// The quest of this uid.
    pub fn quest(&self, uid: u64) -> Option<&Quest> {
        self.quests.iter().find(|q| q.uid == uid)
    }

    /// The quest of this uid, mutably (a host sets clicks, kills and the world's bindings on its resources).
    pub fn quest_mut(&mut self, uid: u64) -> Option<&mut Quest> {
        self.quests.iter_mut().find(|q| q.uid == uid)
    }

    /// `getAllQuestLogMessages` (QuestMachine.cs:616-635): the journal's active page, every running quest's log
    /// entries as their messages, in the order the quests started and the entries were written. A quest set aside
    /// (`isShelved`) is the Abandoned list's, and an ended quest's log is gone.
    pub fn all_quest_log_messages(&self) -> Vec<&Message> {
        let running = self.quests.iter().filter(|q| q.shelved_at.is_none());
        running.flat_map(|q| q.log_messages().unwrap_or_default().iter().filter_map(|e| q.message(e.message))).collect()
    }

    /// Runs `f` on one quest with the rest of the machine as its host.
    fn with_quest<R>(&mut self, index: usize, world: &mut dyn World, f: impl FnOnce(&mut Quest, &mut Ctx) -> R) -> R {
        let mut ended = Vec::new();
        let (shared_copy, reward_shares) = self.share_standing(index, world);
        let Machine {
            tables,
            globals,
            quests,
            to_invoke,
            next_uid,
            new_dice,
            last_npc,
            starts_owed,
            faction_listeners,
            questlines,
            ..
        } = self;
        let (before, rest) = quests.split_at_mut(index);
        let (quest, after) = rest.split_at_mut(1);
        let mut others = Others {
            before,
            after,
            to_invoke,
            starts_owed,
            ended: &mut ended,
            tables,
            next_uid,
            new_dice,
            last_npc: last_npc.as_ref(),
            faction_listeners,
            shared_copy,
            reward_shares,
            questlines: questlines.as_mut(),
        };
        let mut ctx = Ctx { world, globals, host: &mut others };
        let result = f(&mut quest[0], &mut ctx);
        for uid in ended {
            self.note_ended(uid, world);
        }
        result
    }

    /// One tick (`QuestMachine.tick`): scheduled quests start, every quest runs, ended quests are tombstoned and old
    /// or failed ones removed. Answers the quests removed.
    pub fn tick(&mut self, world: &mut dyn World) -> Vec<Quest> {
        self.beat += 1;
        if self.beat.is_multiple_of(crate::lifecycle::SPINE_CHECK_TICKS) {
            self.keep_spine(world);
            self.keep_starts(world);
            for q in &mut self.quests {
                world.quest_adopted(q);
            }
        }
        for quest in std::mem::take(&mut self.to_invoke) {
            let name = quest.name.clone();
            match self.start(quest, world) {
                // `onQuestStarted` again: Tick raises it after StartQuest did (QuestMachine.cs:450-451)
                Ok(uid) => world.quest_started(uid, &name.to_uppercase()),
                Err(e) => self.faults.push((name, e)),
            }
        }
        let (mut tomb, mut remove) = (Vec::new(), Vec::new());
        for i in 0..self.quests.len() {
            if !self.quests[i].complete && self.quests[i].shelved_at.is_none() {
                if let Err(e) = self.with_quest(i, world, |q, ctx| q.update(ctx)) {
                    let q = &self.quests[i];
                    if !PROTECTED_QUESTS.contains(&q.name.as_str()) {
                        remove.push(q.uid);
                    }
                    self.faults.push((q.name.clone(), e));
                }
            }
            let q = &self.quests[i];
            if q.complete && !q.tombstoned {
                tomb.push(q.uid);
            }
            if q.tombstoned && world.now_seconds() - q.tombstone_time > SECONDS_PER_WEEK {
                remove.push(q.uid);
            }
        }
        for uid in tomb {
            self.tombstone_quest(uid, world);
        }
        remove.into_iter().filter_map(|uid| self.remove_quest(uid, world)).collect()
    }

    /// Ends a quest now (`tombstoneQuest`).
    pub fn tombstone_quest(&mut self, uid: u64, world: &mut dyn World) {
        self.tombstone_quest_ended(uid, false, world);
    }

    /// `tombstoneQuest(quest, { ended })`: `ended`, a quest a system ends in its own place (the werewolf's cure),
    /// settles its questlines outcome first, as its own `end quest` would.
    pub fn tombstone_quest_ended(&mut self, uid: u64, ended: bool, world: &mut dyn World) {
        let Some(i) = self.quests.iter().position(|q| q.uid == uid) else {
            return;
        };
        if ended && !self.quests[i].complete && !self.quests[i].tombstoned {
            if let Some(mut layer) = self.questlines.take() {
                layer.ending(&mut self.quests[i], world, &self.globals, &self.tables);
                self.questlines = Some(layer);
            }
            world.quest_ending(uid);
        }
        if !self.quests[i].tombstoned {
            self.leave_finished_share(uid, world);
            self.note_ended(uid, world);
        }
        self.with_quest(i, world, |q, ctx| tombstone(q, ctx.host, ctx.world));
        let name = self.quests.get(i).map(|q| q.name.to_uppercase()).unwrap_or_default();
        if let (Some(layer), Some(q)) = (self.questlines.as_mut(), self.quests.get(i)) {
            layer.dropped(q, world);
        }
        world.quest_ended(uid, &name);
    }

    /// The machine's record of a quest that is being tombstoned: the party's step and the story's (`tombstoneQuest`).
    fn note_ended(&mut self, uid: u64, _world: &mut dyn World) {
        let Some(q) = self.quests.iter().find(|q| q.uid == uid) else {
            return;
        };
        let (name, share_id) = (q.name.clone(), q.share_id.clone());
        if self.shared_names.contains(&name) {
            self.shared_names.retain(|n| *n != name);
            push_once(&mut self.finished_shared_names, &name);
        }
        if let Some(id) = share_id {
            push_once(&mut self.finished_share_ids, &id);
        }
        if crate::lifecycle::is_main_story_quest(&name) {
            push_once(&mut self.story_ended, &name.to_uppercase());
        }
    }

    /// Takes a quest away, ending it first if it has not ended (`removeQuest`); answers it.
    pub fn remove_quest(&mut self, uid: u64, world: &mut dyn World) -> Option<Quest> {
        let i = self.quests.iter().position(|q| q.uid == uid)?;
        if !self.quests[i].tombstoned {
            self.tombstone_quest(uid, world);
        }
        let quest = self.quests.remove(i);
        world.remove_progress_rumors(uid);
        Some(quest)
    }

    /// A prompt's answer (see [`World::show_prompt`]): 1 yes, 0 no, or the button pressed.
    pub fn answer_prompt(&mut self, uid: u64, task: &str, index: usize, button: i32, world: &mut dyn World) {
        if let Some(i) = self.quests.iter().position(|q| q.uid == uid) {
            self.with_quest(i, world, |q, ctx| q.answer_prompt(task, index, button, ctx));
        }
    }

    /// Sets a quest's task by name from the host (`quest.startTask`), as a script's `start task` would.
    pub fn set_task(&mut self, uid: u64, name: &str, world: &mut dyn World) {
        if let Some(i) = self.quests.iter().position(|q| q.uid == uid) {
            let sym = Symbol::new(name);
            self.with_quest(i, world, |q, ctx| q.start_task(&sym, ctx));
        }
    }

    /// The questlines' `ask` answered (see [`World::show_choice`]): the index among the choices shown, `None` closed
    /// with no pick (asked again later).
    pub fn answer_choice(&mut self, uid: u64, task: &str, index: usize, pick: Option<usize>, world: &mut dyn World) {
        if let Some(i) = self.quests.iter().position(|q| q.uid == uid) {
            self.with_quest(i, world, |q, ctx| q.answer_choice(task, index, pick, ctx));
        }
    }

    /// The player readied a spell (`Some`) or cast it (`None`): `cast ... do` conditions watch for it.
    pub fn ready_spell(&mut self, spell: Option<&ReadySpell>) {
        for a in self.quests.iter_mut().flat_map(|q| q.tasks.iter_mut()).flat_map(|t| t.actions.iter_mut()) {
            a.ready_spell(spell);
        }
    }
}

/// Adds a name to an ordered set (a JS `Set`).
pub(crate) fn push_once(list: &mut Vec<String>, name: &str) {
    if !list.iter().any(|n| n == name) {
        list.push(name.to_string());
    }
}

/// `oweStart`: one start owed by name, once, to the bound. Answers whether it was added.
pub(crate) fn owe_start(owed: &mut Vec<(String, i32)>, name: &str, faction_id: i32) -> bool {
    if name.is_empty() || owed.len() >= crate::lifecycle::STARTS_OWED_MAX || owed.iter().any(|(n, _)| n == name) {
        return false;
    }
    owed.push((name.to_string(), faction_id));
    true
}

/// `getAllActiveQuestSites`: every Place's site of the incomplete quests.
fn active_sites<'q>(quests: impl Iterator<Item = &'q Quest>) -> Vec<SiteKey> {
    quests
        .filter(|q| !q.complete)
        .flat_map(|q| q.resources.iter())
        .filter_map(|r| r.place()?.site.as_ref())
        .map(|s| SiteKey {
            site_type: s.site_type,
            map_id: s.map_id,
            building_key: s.building_key,
            layout: s.layout.clone(),
        })
        .collect()
}

/// `isNPCDataEqual`: the four fields a click is matched on.
fn same_npc(a: &NpcData, b: &NpcData) -> bool {
    a.hash == b.hash && a.map_id == b.map_id && a.name_seed == b.name_seed && a.building_key == b.building_key
}

/// What a layout builder does with an individual NPC it stands (`setupIndividualStaticNPC`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IndividualSetup {
    /// Not an individual: nothing to attach.
    NotIndividual,
    /// A quest placed the individual elsewhere: the home copy is put away.
    PlacedElsewhere,
    /// The home copy stands; it speaks for the first active Person of its faction (quest uid, Person), if any.
    Home(Option<(u64, String)>),
}

impl Machine {
    /// The player clicked an NPC (`setLastNPCClicked`): every quest's Person whose questor data it is is clicked.
    pub fn set_last_npc_clicked(&mut self, npc: Option<NpcData>) {
        if let Some(n) = &npc {
            for r in self.quests.iter_mut().flat_map(|q| q.resources.iter_mut()) {
                if r.person().is_some_and(|p| same_npc(&p.questor_data, n)) {
                    r.set_player_clicked();
                }
            }
        }
        self.last_npc = npc;
    }

    /// A quest listens on the faction's NPC (`factionListeners.has`): the NPC's own click is shut down.
    pub fn has_faction_listener(&self, faction_id: i32) -> bool {
        self.faction_listeners.iter().any(|(f, _)| *f == faction_id)
    }

    /// `addFactionListener`: the first claim on a faction stands.
    pub fn add_faction_listener(&mut self, faction_id: i32, uid: u64) {
        if !self.has_faction_listener(faction_id) {
            self.faction_listeners.push((faction_id, uid));
        }
    }

    /// `removeFactionListener`.
    pub fn remove_faction_listener(&mut self, faction_id: i32) {
        self.faction_listeners.retain(|(f, _)| *f != faction_id);
    }

    /// The running quest's standing with the party: the live copy of a name kept in step (`sharedCopy`), and the
    /// shares its gold reward is paid in - itself and each partner heard holding it, never more than the party
    /// (`rewardShares`).
    fn share_standing(&self, index: usize, world: &dyn World) -> (bool, i32) {
        let Some(q) = self.quests.get(index) else {
            return (false, 1);
        };
        if !self.shared_names.contains(&q.name) {
            return (false, 1);
        }
        let party = world.party_size().max(1);
        let shares = party.min(1 + q.holders_heard.len() as i32).max(1);
        (self.shared_candidate_named(&q.name) == Some(q.uid), shares)
    }

    /// The NPC the player last clicked.
    pub fn last_npc_clicked(&self) -> Option<&NpcData> {
        self.last_npc.as_ref()
    }

    /// `activeQuestor`: the questor Person a clicked NPC is, over the live quests (a later quest's wins, C#'s quirk).
    pub fn active_questor(&self, npc: &NpcData) -> Option<(u64, &Resource)> {
        let mut found = None;
        for q in &self.quests {
            for questor in &q.questors {
                let Some(r) = q.resource(&questor.symbol.name) else {
                    continue;
                };
                if r.person().is_some_and(|p| same_npc(npc, &p.questor_data)) {
                    found = Some((q.uid, r));
                    break;
                }
            }
        }
        found
    }

    /// `lastNPCClickedQuestorOf`: the first open quest whose questor Person the last click was.
    pub fn last_npc_clicked_questor_of(&self) -> Option<(u64, &Resource)> {
        let clicked = self.last_npc.clone().unwrap_or_default();
        self.quests.iter().filter(|q| !q.complete).find_map(|q| {
            q.resources
                .iter()
                .find(|r| r.person().is_some_and(|p| p.is_questor && same_npc(&p.questor_data, &clicked)))
                .map(|r| (q.uid, r))
        })
    }

    /// `getSiteLinks`: the quests' Places linked at a site, as (quest uid, Place). A building key or magic number of 0
    /// matches any.
    pub fn site_links(&self, site_type: i32, map_id: i64, building_key: i64, magic: i64) -> Vec<(u64, &Symbol)> {
        self.quests
            .iter()
            .flat_map(|q| q.site_links.iter().map(move |l| (q.uid, l)))
            .filter(|(_, l)| {
                l.site.is_some_and(|(t, m, k, n)| {
                    t == site_type
                        && m == map_id
                        && (building_key == 0 || k == building_key)
                        && (magic == 0 || n == magic)
                })
            })
            .map(|(uid, l)| (uid, &l.place))
            .collect()
    }

    /// `getAllActiveQuestSites`.
    pub fn all_active_quest_sites(&self) -> Vec<SiteKey> {
        active_sites(self.quests.iter())
    }

    /// `isActiveQuestBuilding`: a Place of an incomplete quest is the building (a residence only, unless
    /// `residences_only` is off).
    pub fn is_active_quest_building(
        &self,
        map_id: i64,
        building_key: i64,
        building_type: i64,
        residences_only: bool,
    ) -> bool {
        if residences_only && !(17..=22).contains(&building_type) {
            return false;
        }
        self.all_active_quest_sites().iter().any(|s| s.building_key == building_key && s.map_id == map_id)
    }

    /// `activeFactionPersons`: the Persons of a faction in the incomplete quests, as (quest uid, Person).
    pub fn active_faction_persons(&self, faction_id: i32) -> Vec<(u64, &Resource)> {
        self.quests
            .iter()
            .filter(|q| !q.complete && q.shelved_at.is_none())
            .flat_map(|q| q.resources.iter().map(move |r| (q.uid, r)))
            .filter(|(_, r)| r.person().is_some_and(|p| p.faction_id.unwrap_or(0) == faction_id))
            .collect()
    }

    /// `isIndividualQuestNPCAtSiteLink`: an individual of the faction is placed away from home at a linked site.
    /// `is_individual` is the world's answer for the faction (its record is an Individual).
    pub fn is_individual_quest_npc_at_site_link(&self, faction_id: i32, is_individual: bool) -> bool {
        if !is_individual {
            return false;
        }
        for q in &self.quests {
            for link in &q.site_links {
                let Some(handle) = q
                    .resource(&link.place.name)
                    .and_then(Resource::place)
                    .and_then(|p| p.site.as_ref())
                    .and_then(|s| s.selected.targets)
                else {
                    continue;
                };
                for target in q.marker_lists.get(handle).into_iter().flatten() {
                    let Some(p) = q.resource(&target.name).and_then(Resource::person) else {
                        continue;
                    };
                    if p.is_individual && !p.individual_at_home && p.faction_id == Some(faction_id) {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// `setupIndividualStaticNPC`: what a layout builder does with an individual NPC of `faction_id` it stands.
    pub fn setup_individual_static_npc(&self, faction_id: i32, is_individual: bool) -> IndividualSetup {
        if !is_individual {
            return IndividualSetup::NotIndividual;
        }
        if self.is_individual_quest_npc_at_site_link(faction_id, true) {
            return IndividualSetup::PlacedElsewhere;
        }
        IndividualSetup::Home(
            self.active_faction_persons(faction_id).first().map(|(uid, r)| (*uid, r.symbol.name.clone())),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quest(uid: u64, log: &[i32], ids: &[i32]) -> Quest {
        let mut q = Quest::new(uid, Box::new(parser::NoDice));
        q.messages = ids.iter().map(|&id| Message::new(id, &[format!("m{id}")])).collect();
        for (step, &m) in log.iter().enumerate() {
            q.add_log_step(step as i32, m, 0.0);
        }
        q
    }

    #[test]
    fn the_journal_reads_each_running_quests_log_in_order() {
        let mut m = Machine::new(QuestTables::default(), Box::new(|_| Box::new(parser::NoDice)));
        let mut ended = quest(2, &[1011], &[1011]);
        ended.complete = true;
        let mut shelved = quest(3, &[1011], &[1011]);
        shelved.shelved_at = Some(5);
        // a log entry whose message the script lacks is skipped
        m.quests = vec![quest(1, &[1012, 1011, 1099], &[1011, 1012]), ended, shelved, quest(4, &[1000], &[1000])];
        let ids: Vec<i32> = m.all_quest_log_messages().iter().map(|x| x.id).collect();
        assert_eq!(ids, vec![1012, 1011, 1000]);
    }
}
