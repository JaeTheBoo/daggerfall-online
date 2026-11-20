//! A running quest and its tasks (`src/systems/quest/quest.js`, `task.js`).

use std::collections::HashSet;

use crate::action::Action;
use crate::message::{chunk_tokens, Message, Token};
use crate::resource::{Marker, Resource, ResourceKind};
use crate::text::{err, QResult, Symbol};
use crate::{Dice, World};

/// Reputation for a quest that ends well, and for one that fails (Quest.cs).
pub const QUEST_SUCCESS_REP: i32 = 5;
/// See [`QUEST_SUCCESS_REP`].
pub const QUEST_FAILURE_REP: i32 = -2;
/// The static message the reward offer shows.
pub const QUEST_COMPLETE_MESSAGE: i32 = 1004;

/// What kind of task (`TaskType`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaskType {
    /// The block before the first header: on from the start.
    Headless,
    /// `_name_ task:`.
    Standard,
    /// `until _task_ performed:`: runs until the task is set.
    PersistUntil,
    /// `variable _name_`: a flag.
    Variable,
    /// A Quests-GlobalVars name: a flag every quest shares.
    GlobalVarLink,
}

impl TaskType {
    /// The name a save writes.
    pub fn name(self) -> &'static str {
        match self {
            TaskType::Headless => "headless",
            TaskType::Standard => "standard",
            TaskType::PersistUntil => "persistUntil",
            TaskType::Variable => "variable",
            TaskType::GlobalVarLink => "globalVarLink",
        }
    }
}

/// A task: a flag and the actions it runs while set.
#[derive(Debug)]
pub struct Task {
    /// Its name (a headless or `until` task has a number).
    pub symbol: Symbol,
    /// The task a `PersistUntil` task waits on.
    pub target: Option<Symbol>,
    /// Set.
    pub triggered: bool,
    /// Set at the end of the last tick it ran.
    pub prev_triggered: bool,
    /// What kind of task.
    pub kind: TaskType,
    /// `unset`: never runs again.
    pub dropped: bool,
    /// The Quests-GlobalVars name of a `GlobalVarLink` task.
    pub global_var_name: String,
    /// The global variable's id, or -1.
    pub global_var_link: i32,
    /// It has a trigger action.
    pub has_trigger_conditions: bool,
    /// Its actions, in script order.
    pub actions: Vec<Action>,
    /// Lines no action read.
    pub pending_lines: Vec<String>,
}

/// A journal step.
#[derive(Clone, Debug, PartialEq)]
pub struct LogEntry {
    /// The step number.
    pub step: i32,
    /// Its message.
    pub message: i32,
    /// When it was written (the event clock).
    pub time: f64,
}

/// A questor: an NPC who gives or takes the quest.
#[derive(Clone, Debug, PartialEq)]
pub struct Questor {
    /// The Person.
    pub symbol: Symbol,
    /// The NPC's name when it became a questor.
    pub name: String,
}

/// A Place the quest uses at its site (`SiteLink`): the layout stands the quest's people and things there.
#[derive(Clone, Debug, PartialEq)]
pub struct SiteLink {
    /// The Place.
    pub place: Symbol,
    /// Its site type, map id, building key and magic number index when linked (`None`: no site yet).
    pub site: Option<(i32, i64, i64, i64)>,
    /// When it was made, over every quest: the machine's save lists the links in this order.
    pub seq: u64,
}

/// What the machine does for a quest's actions: other quests.
pub(crate) trait Host {
    /// Schedules a quest by name; its uid, or `None` where it has no script or will not parse.
    fn start_quest(&mut self, name: &str, world: &mut dyn World) -> Option<u64>;
    /// A quest's `(complete, success)`, `None` where the machine has none of that uid.
    fn quest_outcome(&self, uid: u64) -> Option<(bool, bool)>;
    /// Ends a quest at once.
    fn tombstone(&mut self, uid: u64, world: &mut dyn World);
    /// A `when ... is available` listens on the faction (`addFactionListener`).
    fn add_faction_listener(&mut self, _faction_id: i32, _uid: u64) {}
    /// It stops (`removeFactionListener`).
    fn remove_faction_listener(&mut self, _faction_id: i32) {}
    /// The quest is the live copy of a name kept in step with the party (`hooks.sharedCopy`).
    fn shared_copy(&self) -> bool {
        false
    }
    /// The shares a gold reward is paid in (`hooks.rewardShares`).
    fn reward_shares(&self) -> i32 {
        1
    }
    /// The questlines layer and the tables it reads (`hooks.questReward`, `hooks.questEnding`).
    fn questlines(
        &mut self,
    ) -> Option<(
        &mut crate::questlines::layer::Layer,
        &crate::table::QuestTables,
    )> {
        None
    }
}

/// A host with no other quests.
pub(crate) struct NoHost;

impl Host for NoHost {
    fn start_quest(&mut self, _: &str, _: &mut dyn World) -> Option<u64> {
        None
    }
    fn quest_outcome(&self, _: u64) -> Option<(bool, bool)> {
        None
    }
    fn tombstone(&mut self, _: u64, _: &mut dyn World) {}
}

/// The global variables every quest shares (`globalVars`, a Map keyed by Quests-GlobalVars id): first set first.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Globals(pub Vec<(i32, bool)>);

impl Globals {
    /// The variable's value, `None` where none was ever set.
    pub fn get(&self, id: &i32) -> Option<&bool> {
        self.0.iter().find(|(k, _)| k == id).map(|(_, v)| v)
    }
    /// Sets a variable; a variable already set keeps its place.
    pub fn insert(&mut self, id: i32, value: bool) {
        match self.0.iter_mut().find(|(k, _)| *k == id) {
            Some(e) => e.1 = value,
            None => self.0.push((id, value)),
        }
    }
}

/// What a quest's update reaches past itself.
pub(crate) struct Ctx<'a> {
    pub world: &'a mut dyn World,
    pub globals: &'a mut Globals,
    pub host: &'a mut dyn Host,
}

/// A quest: its script, read, and where it stands.
pub struct Quest {
    /// The quest's id in the machine.
    pub uid: u64,
    /// The script's name (`S0000001`).
    pub name: String,
    /// `DisplayName:`, if it has one.
    pub display_name: Option<String>,
    /// The guild or faction that gave it, or 0.
    pub faction_id: i32,
    /// The QRC messages, in script order.
    pub messages: Vec<Message>,
    /// The tasks, in script order (a repeated name adds to the first).
    pub tasks: Vec<Task>,
    /// The resources, in script order.
    pub resources: Vec<Resource>,
    /// Over.
    pub complete: bool,
    /// Over well.
    pub success: bool,
    /// Ended and cleared away.
    pub tombstoned: bool,
    /// When it was tombstoned (the character's clock).
    pub tombstone_time: f64,
    /// When it started (the event clock).
    pub start_time: f64,
    /// Ticks left after `end quest` before it is over.
    pub ticks_to_end: i32,
    /// The journal's steps, in the order first written.
    pub log: Vec<LogEntry>,
    /// The questors, in the order added.
    pub questors: Vec<Questor>,
    /// The quest's places in the world.
    pub site_links: Vec<SiteLink>,
    /// The lists of resources pinned to markers ([`Marker::targets`] indexes it).
    pub marker_lists: Vec<Vec<Symbol>>,
    /// The Person or Foe a macro named last (the pronouns read its gender).
    pub last_resource_referenced: Option<String>,
    /// The Place a macro named last (`%di`).
    pub last_place_referenced: Option<String>,
    /// The message being expanded, while it is (`%qdt` reads the date its journal step was written); -1 otherwise.
    pub current_log_message_id: i32,
    /// A window's own macro source, asked where the quest's has no answer (the offer and talk windows set it).
    pub external_mcp: Option<Box<dyn crate::macros::MacroSource>>,
    /// The SmallerDungeons state frozen at its start (`smallerDungeonsState`).
    pub smaller_dungeons_state: i32,
    /// A shared copy's identity (`shareId`).
    pub share_id: Option<String>,
    /// Its instance's epoch once one opened (`instanceEpoch`), null before.
    pub instance_epoch: serde_json::Value,
    /// When it was set aside (`shelvedAt`, the character's clock); `None` while it runs.
    pub shelved_at: Option<i64>,
    /// The Places whose site links it held when set aside.
    pub shelved_sites: Option<Vec<String>>,
    /// The items the pack held when set aside.
    pub shelved_items: Option<Vec<String>>,
    /// The roll its character's home took it on (`questRoll`).
    pub quest_roll: Option<i64>,
    /// The questlines layer's stamp and state (`ql`), `None` for a DFU quest.
    pub ql: Option<crate::questlines::state::QlState>,
    /// The party members heard to hold this shared copy (`_holdersHeard`).
    pub holders_heard: Vec<String>,
    /// Who shared it to this player (`_sentBy`).
    pub sent_by: Option<String>,
    /// A received copy's signature at its arrival (`_heldSig`): its first sync, unchanged, answers "held".
    pub held_sig: Option<String>,
    /// How many of its own deeds the last resync kept over the partner's (`_keptLocal`).
    pub kept_local: usize,
    /// A partner's final ended it (`_finishedBySync`): its end is not sent back.
    pub finished_by_sync: bool,
    pub(crate) quest_break: bool,
    pub(crate) one_time_shown: Vec<i32>,
    pending_popups: Vec<Vec<Token>>,
    pending_click_rearms: Vec<String>,
    pub(crate) prompts_up: HashSet<(String, usize)>,
    /// The questlines' questions up or waiting to be asked again, by place (`held`): not saved.
    pub(crate) asks_held: std::collections::HashMap<(String, usize), i32>,
    running: Option<usize>,
    rearms_owed: Vec<bool>,
    pub(crate) dice: Box<dyn Dice>,
}

impl std::fmt::Debug for Quest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Quest")
            .field("uid", &self.uid)
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

fn whole(seconds: f64) -> i64 {
    seconds.floor() as i64
}

impl Quest {
    pub(crate) fn new(uid: u64, dice: Box<dyn Dice>) -> Quest {
        Quest {
            uid,
            name: String::new(),
            display_name: None,
            faction_id: 0,
            messages: Vec::new(),
            tasks: Vec::new(),
            resources: Vec::new(),
            complete: false,
            success: false,
            tombstoned: false,
            tombstone_time: 0.0,
            start_time: 0.0,
            ticks_to_end: 0,
            log: Vec::new(),
            questors: Vec::new(),
            site_links: Vec::new(),
            marker_lists: Vec::new(),
            last_resource_referenced: None,
            last_place_referenced: None,
            current_log_message_id: -1,
            external_mcp: None,
            smaller_dungeons_state: 0,
            share_id: None,
            instance_epoch: serde_json::Value::Null,
            shelved_at: None,
            shelved_sites: None,
            shelved_items: None,
            quest_roll: None,
            ql: None,
            holders_heard: Vec::new(),
            sent_by: None,
            held_sig: None,
            kept_local: 0,
            finished_by_sync: false,
            quest_break: false,
            one_time_shown: Vec::new(),
            pending_popups: Vec::new(),
            pending_click_rearms: Vec::new(),
            prompts_up: HashSet::new(),
            asks_held: std::collections::HashMap::new(),
            running: None,
            rearms_owed: Vec::new(),
            dice,
        }
    }

    // ---- lookups ----

    /// The message of this id.
    pub fn message(&self, id: i32) -> Option<&Message> {
        self.messages.iter().find(|m| m.id == id)
    }
    /// The index of the task named `name`.
    pub fn task_index(&self, name: &str) -> Option<usize> {
        self.tasks.iter().position(|t| t.symbol.name == name)
    }
    /// The task named `name`.
    pub fn task(&self, name: &str) -> Option<&Task> {
        self.tasks.iter().find(|t| t.symbol.name == name)
    }
    /// The index of the resource named `name`.
    pub fn resource_index(&self, name: &str) -> Option<usize> {
        self.resources.iter().position(|r| r.symbol.name == name)
    }
    /// The resource named `name`.
    pub fn resource(&self, name: &str) -> Option<&Resource> {
        self.resources.iter().find(|r| r.symbol.name == name)
    }
    /// The resource named `name`, mutably.
    pub fn resource_mut(&mut self, name: &str) -> Option<&mut Resource> {
        self.resources.iter_mut().find(|r| r.symbol.name == name)
    }

    // ---- building ----

    /// What a quest keeps across a restore over it (a resync's): its dice, its boxes up, its macro context and its
    /// standing with the party.
    pub(crate) fn take_transient_from(&mut self, old: &mut Quest) {
        std::mem::swap(&mut self.dice, &mut old.dice);
        self.prompts_up = std::mem::take(&mut old.prompts_up);
        self.pending_popups = std::mem::take(&mut old.pending_popups);
        self.pending_click_rearms = std::mem::take(&mut old.pending_click_rearms);
        self.external_mcp = old.external_mcp.take();
        self.last_resource_referenced = old.last_resource_referenced.take();
        self.last_place_referenced = old.last_place_referenced.take();
        self.current_log_message_id = old.current_log_message_id;
        self.holders_heard = std::mem::take(&mut old.holders_heard);
        self.sent_by = old.sent_by.take();
        self.held_sig = old.held_sig.take();
        self.ticks_to_end = old.ticks_to_end;
        self.quest_break = old.quest_break;
    }

    pub(crate) fn add_message(&mut self, message: Message) -> QResult<()> {
        if self.message(message.id).is_some() {
            return err(format!("Duplicate message id: {}", message.id));
        }
        self.messages.push(message);
        Ok(())
    }

    pub(crate) fn add_resource(&mut self, resource: Resource) -> QResult<()> {
        if self.resource(&resource.symbol.name).is_some() {
            return err(format!(
                "Duplicate QuestResource symbol name found: {}",
                resource.symbol.original
            ));
        }
        self.resources.push(resource);
        Ok(())
    }

    pub(crate) fn add_task(&mut self, mut task: Task) {
        match self.task_index(&task.symbol.name) {
            Some(i) => {
                let existing = &mut self.tasks[i];
                existing.actions.append(&mut task.actions);
                existing.pending_lines.append(&mut task.pending_lines);
            }
            None => self.tasks.push(task),
        }
    }

    // ---- task flags ----

    /// `getTriggerValue`: a global-linked task reads the shared flag.
    pub(crate) fn trigger_value(&mut self, ti: usize, globals: &Globals) -> bool {
        let task = &mut self.tasks[ti];
        if task.global_var_link != -1 {
            task.triggered = globals.get(&task.global_var_link).copied().unwrap_or(false);
        }
        task.triggered
    }

    /// `setTriggerValue`: a cleared task rearms its actions; a dropped one stays clear.
    pub(crate) fn set_trigger(&mut self, ti: usize, value: bool, ctx: &mut Ctx) {
        let task = &mut self.tasks[ti];
        if task.global_var_link != -1 {
            ctx.globals.insert(task.global_var_link, value);
        }
        task.triggered = value;
        if task.dropped {
            task.triggered = false;
            return;
        }
        if !value {
            self.rearm_task(ti, false, ctx);
        }
    }

    /// Rearms a task's actions. The running task's actions are out on loan, so theirs is owed until the action
    /// that asked returns.
    pub(crate) fn rearm_task(&mut self, ti: usize, persist: bool, ctx: &mut Ctx) {
        if self.running == Some(ti) {
            self.rearms_owed.push(persist);
            return;
        }
        let mut actions = std::mem::take(&mut self.tasks[ti].actions);
        for a in &mut actions {
            a.rearm(self, persist, ctx);
        }
        self.tasks[ti].actions = actions;
    }

    fn pay_owed_rearms(&mut self, actions: &mut [Action], ctx: &mut Ctx) {
        while !self.rearms_owed.is_empty() {
            let owed: Vec<bool> = std::mem::take(&mut self.rearms_owed);
            for persist in owed {
                for a in actions.iter_mut() {
                    a.rearm(self, persist, ctx);
                }
            }
        }
    }

    /// `startTask`: sets the task, if there is one of that name.
    pub(crate) fn start_task(&mut self, symbol: &Symbol, ctx: &mut Ctx) {
        if let Some(ti) = self.task_index(&symbol.name) {
            self.set_trigger(ti, true, ctx);
        }
    }

    /// `clearTask`.
    pub(crate) fn clear_task(&mut self, symbol: &Symbol, ctx: &mut Ctx) {
        if let Some(ti) = self.task_index(&symbol.name) {
            self.set_trigger(ti, false, ctx);
        }
    }

    /// `Task.drop` (`unset`).
    pub(crate) fn drop_task(&mut self, ti: usize, ctx: &mut Ctx) {
        self.tasks[ti].dropped = true;
        self.set_trigger(ti, false, ctx);
    }

    // ---- the journal and questors ----

    /// Writes a journal step (a step already written keeps its place).
    pub(crate) fn add_log_step(&mut self, step: i32, message: i32, time: f64) {
        let entry = LogEntry {
            step,
            message,
            time,
        };
        match self.log.iter_mut().find(|e| e.step == step) {
            Some(e) => *e = entry,
            None => self.log.push(entry),
        }
    }

    /// Takes a journal step out.
    pub(crate) fn remove_log_step(&mut self, step: i32) {
        self.log.retain(|e| e.step != step);
    }

    /// The journal, `None` once the quest is over (`getLogMessages`).
    pub fn log_messages(&self) -> Option<&[LogEntry]> {
        (!self.complete).then_some(self.log.as_slice())
    }

    /// `addQuestor`: a Person becomes a questor (a repeat or a missing Person is ignored).
    pub(crate) fn add_questor(&mut self, symbol: &Symbol) -> QResult<()> {
        if symbol.name.is_empty() {
            return err("AddQuestor() must receive a named symbol.");
        }
        if self.questors.iter().any(|q| q.symbol.name == symbol.name) {
            return Ok(());
        }
        let Some(person) = self.resource_mut(&symbol.name).and_then(|r| r.person_mut()) else {
            return Ok(());
        };
        person.is_questor = true;
        let name = person.display_name.clone();
        self.questors.push(Questor {
            symbol: symbol.clone(),
            name,
        });
        Ok(())
    }

    /// `dropQuestor`: the Person stays marked a questor; the quest stops counting it.
    pub(crate) fn drop_questor(&mut self, name: &str) {
        self.questors.retain(|q| q.symbol.name != name);
    }

    // ---- messages ----

    /// A message variant's tokens, expanded as `getTextTokens` expands them (the talk topics its `_symbol_`s name
    /// open); empty where the quest has no such message.
    pub(crate) fn expanded_tokens(
        &mut self,
        id: i32,
        variant: usize,
        world: &mut dyn World,
    ) -> QResult<Vec<Token>> {
        let mut tokens = self
            .message(id)
            .and_then(|m| m.variants.get(variant).cloned())
            .unwrap_or_default();
        // C# latches the id with no finally: an expansion that throws leaves it set
        self.current_log_message_id = id;
        crate::macros::expand_quest_message(self, &mut tokens, true, world)?;
        self.current_log_message_id = -1;
        Ok(tokens)
    }

    /// `showMessagePopup`: draws the variant and expands it, then queues the message's boxes; `immediate` shows them
    /// and breaks the tick; `once` shows a message once per quest.
    pub(crate) fn show_message_popup(
        &mut self,
        id: i32,
        immediate: bool,
        once: bool,
        world: &mut dyn World,
    ) -> QResult<()> {
        if self.message(id).is_none() {
            world.message_shown(self.uid, id, immediate, once, None);
            return Ok(());
        }
        let u = self.dice.draw("message.getTextTokens");
        let Some(m) = self.message(id) else {
            return Ok(());
        };
        let variant = m.variant_of(u);
        world.message_shown(self.uid, id, immediate, once, Some(variant));
        let tokens = self.expanded_tokens(id, variant, world)?;
        if tokens.is_empty() || (once && self.one_time_shown.contains(&id)) {
            return Ok(());
        }
        self.pending_popups.extend(chunk_tokens(&tokens, 22));
        if once && !self.one_time_shown.contains(&id) {
            self.one_time_shown.push(id);
        }
        if immediate {
            self.quest_break = true;
            self.show_pending(world);
        }
        Ok(())
    }

    /// The queued boxes, last queued first (DFU's stack).
    fn show_pending(&mut self, world: &mut dyn World) {
        while let Some(tokens) = self.pending_popups.pop() {
            world.show_popup(self.uid, &tokens);
        }
    }

    pub(crate) fn schedule_click_rearm(&mut self, name: &str) {
        self.pending_click_rearms.push(name.to_string());
    }

    // ---- the tick ----

    /// `Quest.update`: one tick of the script.
    pub(crate) fn update(&mut self, ctx: &mut Ctx) -> QResult<()> {
        if self.complete {
            return Ok(());
        }
        if self.ticks_to_end > 0 {
            self.ticks_to_end -= 1;
            if self.ticks_to_end == 0 {
                self.complete = true;
            }
        }
        self.tick_clocks(ctx);
        for ti in 0..self.tasks.len() {
            if self.tasks[ti].dropped {
                continue;
            }
            if self.quest_break || self.complete {
                self.quest_break = false;
                return Ok(());
            }
            self.update_task(ti, ctx)?;
            self.show_pending(ctx.world);
            for name in std::mem::take(&mut self.pending_click_rearms) {
                if let Some(r) = self.resource_mut(&name) {
                    r.player_clicked = false;
                }
            }
        }
        self.show_pending(ctx.world);
        for r in &mut self.resources {
            r.player_clicked = false;
        }
        Ok(())
    }

    /// `Task.update`, with the task's actions on loan to the loop.
    fn update_task(&mut self, ti: usize, ctx: &mut Ctx) -> QResult<()> {
        let mut actions = std::mem::take(&mut self.tasks[ti].actions);
        self.running = Some(ti);
        let result = self.run_actions(ti, &mut actions, ctx);
        self.pay_owed_rearms(&mut actions, ctx);
        self.running = None;
        self.tasks[ti].actions = actions;
        let finished = result?;
        if !finished {
            return Ok(());
        }
        if self.tasks[ti].kind == TaskType::PersistUntil {
            let target = self.tasks[ti].target.clone().unwrap_or_default();
            let Some(target) = self.task_index(&target.name) else {
                return err(format!(
                    "PersistUntil target task {} not found",
                    target.name
                ));
            };
            if self.trigger_value(target, ctx.globals) {
                self.set_trigger(ti, false, ctx);
            } else {
                self.rearm_task(ti, true, ctx);
            }
        }
        self.tasks[ti].prev_triggered = self.trigger_value(ti, ctx.globals);
        Ok(())
    }

    /// The action loop; `false` when a `questBreak` cut it short.
    fn run_actions(&mut self, ti: usize, actions: &mut [Action], ctx: &mut Ctx) -> QResult<bool> {
        let mut ran_primary = false;
        for i in 0..actions.len() {
            if actions[i].is_complete {
                continue;
            }
            let (trigger, always_on) =
                (actions[i].is_trigger_condition(), actions[i].is_always_on());
            if (trigger && !self.trigger_value(ti, ctx.globals)) || always_on {
                let value = actions[i].check_trigger(self, ti, ctx)?;
                self.pay_owed_rearms(actions, ctx);
                if always_on && ran_primary {
                    if value {
                        self.set_trigger(ti, true, ctx);
                    }
                } else {
                    self.set_trigger(ti, value, ctx);
                    ran_primary |= always_on;
                }
                self.pay_owed_rearms(actions, ctx);
            }
            if self.trigger_value(ti, ctx.globals) && !trigger {
                if !self.tasks[ti].prev_triggered {
                    actions[i].initialise_on_set();
                }
                let result = actions[i].update(self, ti, i, ctx);
                self.pay_owed_rearms(actions, ctx);
                result?;
                if self.quest_break {
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }

    /// The Clock resources' tick: a clock that runs out sets the task of its name.
    fn tick_clocks(&mut self, ctx: &mut Ctx) {
        let now = whole(ctx.world.now_seconds());
        for ri in 0..self.resources.len() {
            let Some(clock) = self.resources[ri].clock_mut() else {
                continue;
            };
            if !clock.enabled || clock.finished {
                continue;
            }
            clock.remaining_seconds -= now - clock.last_sample;
            let ran_out = clock.remaining_seconds <= 0;
            if ran_out {
                clock.enabled = false;
                clock.finished = true;
                clock.remaining_seconds = 0;
            }
            clock.last_sample = now;
            if ran_out {
                let symbol = self.resources[ri].symbol.clone();
                self.start_task(&symbol, ctx);
            }
        }
    }

    /// `Clock.startTimer`.
    pub(crate) fn start_timer(&mut self, ri: usize, world: &mut dyn World, globals: &Globals) {
        let uid = self.uid;
        let original = self.resources[ri].symbol.original.clone();
        let Some(clock) = self.resources[ri].clock() else {
            return;
        };
        if clock.enabled {
            return;
        }
        // `_2place_`: a zero-length clock named after a Place lasts the trip there
        let trip_to = (original.len() > 3
            && original.starts_with("_2")
            && original.ends_with('_')
            && clock.starting_seconds == 0)
            .then(|| Symbol::new(&original[2..original.len() - 1]).name)
            .filter(|name| self.resource(name).and_then(Resource::place).is_some());
        let travel_to = trip_to.map(|name| world.quest_travel_seconds(uid, Some(&name), false));
        let travel_armed = clock.travel_arm
            && !clock.finished
            && clock.remaining_seconds == clock.starting_seconds;
        let home = travel_armed && crate::deadline::is_deadline(self, ri, globals);
        let now = whole(world.now_seconds());
        let Some(clock) = self.resources[ri].clock_mut() else {
            return;
        };
        match travel_to {
            Some(Some(t)) => {
                clock.starting_seconds = t;
                clock.remaining_seconds = t;
            }
            Some(None) => clock.travel_pending = true,
            None => {}
        }
        if travel_armed {
            // a deadline's trip counts the way back too
            if let Some(t) = world
                .quest_travel_seconds(uid, None, home)
                .filter(|&t| t > clock.starting_seconds)
            {
                clock.starting_seconds = t;
                clock.remaining_seconds = t;
                clock.travel_pending = false;
            }
        }
        if clock.travel_pending && clock.starting_seconds == 0 {
            return;
        }
        if !clock.finished {
            clock.enabled = true;
            clock.started_after_success = self.success;
            clock.last_sample = now;
        }
    }

    /// `Clock.stopTimer`.
    pub(crate) fn stop_timer(&mut self, ri: usize) {
        if let Some(clock) = self.resources[ri].clock_mut() {
            if !clock.finished {
                clock.enabled = false;
            }
        }
    }

    // ---- ending ----

    /// `endQuest`: two ticks of grace, then over; the faction's reputation moves; the journal goes to the finished
    /// list.
    pub(crate) fn end_quest(&mut self, world: &mut dyn World) {
        if self.ticks_to_end > 0 {
            self.ticks_to_end = 2;
            return;
        }
        self.ticks_to_end = 2;
        world.remove_progress_rumors(self.uid);
        world.remove_questor_post_message(self.uid);
        if self.faction_id > 0 {
            world.change_reputation(
                self.faction_id,
                if self.success {
                    QUEST_SUCCESS_REP
                } else {
                    QUEST_FAILURE_REP
                },
                true,
            );
        }
        if let Some(log) = self.log_messages() {
            let ids: Vec<i32> = log
                .iter()
                .map(|e| e.message)
                .filter(|&id| self.message(id).is_some())
                .collect();
            if !log.is_empty() {
                world.add_finished_quest(self.uid, &ids);
            }
        }
    }

    /// `Quest.tombstone`: the quest is over and its traces in the world go.
    pub(crate) fn tombstone(&mut self, world: &mut dyn World) {
        self.tombstoned = true;
        self.complete = true;
        self.tombstone_time = world.now_seconds();
        let (rumor, questor) = if self.success {
            (1007, 1008)
        } else {
            (1006, 1009)
        };
        if self.message(rumor).is_some() {
            world.add_progress_rumor(self.uid, rumor);
        }
        if self.message(questor).is_some() {
            world.add_questor_post_message(self.uid, questor);
        }
        world.remove_quest_rumors(self.uid);
        world.remove_quest_info_topics(self.uid);
        for r in &self.resources {
            if let Some(p) = r.place() {
                let site = p.site.as_ref();
                world.undiscover_building(
                    site.map_or(0, |s| s.building_key),
                    site.and_then(|s| s.building_name.as_deref()),
                );
            }
        }
        self.questors.clear();
    }

    // ---- places and markers ----

    fn place_or_err(&self, name: &str, what: &str) -> QResult<usize> {
        match self
            .resource_index(name)
            .filter(|&i| self.resources[i].place().is_some())
        {
            Some(i) => Ok(i),
            None => err(format!("{what} Place symbol {name}")),
        }
    }

    pub(crate) fn site_key(&self, pi: usize) -> Option<(i32, i64, i64, i64)> {
        let site = self.resources[pi].place()?.site.as_ref()?;
        Some((
            site.site_type,
            site.map_id,
            site.building_key,
            site.magic_number_index,
        ))
    }

    /// `hasSiteLink`: this quest's link for this Place at its site.
    pub(crate) fn has_site_link(&self, place: &Symbol) -> QResult<bool> {
        let pi = self.place_or_err(&place.name, "HasSiteLink() could not find")?;
        let key = self.site_key(pi);
        Ok(self
            .site_links
            .iter()
            .any(|l| l.place.name == place.name && l.site == key))
    }

    /// `createSiteLink`.
    pub(crate) fn create_site_link(&mut self, place: &Symbol) -> QResult<()> {
        let pi = self.place_or_err(&place.name, "Attempted to add SiteLink for invalid")?;
        let site = self.site_key(pi);
        self.site_links.push(SiteLink {
            place: place.clone(),
            site,
            seq: crate::save::next_link_seq(),
        });
        Ok(())
    }

    /// Links the Place at its site unless it is linked (the placing actions' first step).
    pub(crate) fn ensure_site_link(&mut self, place: &Symbol) -> QResult<()> {
        if !self.has_site_link(place)? {
            self.create_site_link(place)?;
        }
        Ok(())
    }

    /// `cullResourceTarget`: the resource leaves the marker its quest's linked Places last chose.
    fn cull_resource_target(&mut self, symbol: &Symbol) {
        for link in self.site_links.clone() {
            let Some(handle) = self
                .resource(&link.place.name)
                .and_then(Resource::place)
                .and_then(|p| p.site.as_ref())
                .and_then(|s| s.selected.targets)
            else {
                continue;
            };
            let resources = &self.resources;
            let Some(list) = self.marker_lists.get_mut(handle) else {
                continue;
            };
            if let Some(i) = list
                .iter()
                .position(|s| *s == *symbol && resources.iter().any(|r| r.symbol.name == s.name))
            {
                list.remove(i);
            }
        }
    }

    fn range(&mut self, n: usize) -> usize {
        if n == 0 {
            return 0;
        }
        ((self.dice.draw("place._range") * n as f64).floor() as usize).min(n - 1)
    }

    fn pin(&mut self, marker: &mut Marker, symbol: &Symbol) {
        let handle = *marker.targets.get_or_insert_with(|| {
            self.marker_lists.push(Vec::new());
            self.marker_lists.len() - 1
        });
        if let Some(list) = self.marker_lists.get_mut(handle) {
            list.push(symbol.clone());
        }
    }

    /// `assignQuestResource`: pins a resource to a marker at the Place's site.
    pub(crate) fn assign_quest_resource(
        &mut self,
        place: &Symbol,
        target: &Symbol,
        marker_index: i32,
        preference: i32,
    ) -> QResult<()> {
        let pi = self.place_or_err(&place.name, "Could not find")?;
        let has_markers = self.resources[pi]
            .place()
            .and_then(|p| p.site.as_ref())
            .is_some_and(|s| !s.spawn_markers.is_empty() || !s.item_markers.is_empty());
        if !has_markers {
            return err(format!(
                "Tried to assign resource {} to Place without at least a spawn or item marker.",
                target.name
            ));
        }
        let Some(ri) = self.resource_index(&target.name) else {
            return err(format!(
                "Could not locate quest resource with symbol {}",
                target.name
            ));
        };
        let symbol = self.resources[ri].symbol.clone();
        let spawn_kind = matches!(
            self.resources[ri].kind,
            ResourceKind::Person(_) | ResourceKind::Foe(_)
        ) || preference == 1;
        let item_kind = matches!(self.resources[ri].kind, ResourceKind::Item(_));
        self.cull_resource_target(&symbol);
        let Some(mut site) = self.resources[pi].place_mut().and_then(|p| p.site.take()) else {
            return Ok(());
        };
        let result = self.site_marker(
            &mut site,
            &symbol,
            spawn_kind,
            item_kind,
            marker_index,
            preference,
        );
        if let Ok(true) = result {
            let mut selected = std::mem::take(&mut site.selected);
            self.pin(&mut selected, target);
            site.selected = selected;
        }
        if let Some(p) = self.resources[pi].place_mut() {
            p.site = Some(site);
        }
        result.map(|_| ())
    }

    /// `_getSiteMarker`: chooses the Place's marker; `false` when the resource was pinned to an indexed marker.
    fn site_marker(
        &mut self,
        site: &mut crate::resource::Site,
        symbol: &Symbol,
        spawn_kind: bool,
        item_kind: bool,
        marker_index: i32,
        preference: i32,
    ) -> QResult<bool> {
        if site.selected.targets.is_some() {
            if marker_index < 0 {
                return Ok(true);
            }
            let list = if spawn_kind {
                &mut site.spawn_markers
            } else if item_kind {
                &mut site.item_markers
            } else {
                return Ok(false);
            };
            let n = list.len();
            let at = marker_index as usize;
            let at = if n > 0 && at >= n { at % n } else { at };
            let Some(mut marker) = list.get(at).cloned() else {
                return err("Cannot read properties of undefined (reading 'targetResources')");
            };
            self.pin(&mut marker, symbol);
            if let Some(m) = list.get_mut(at) {
                *m = marker;
            }
            return Ok(false);
        }
        if preference == 2 {
            let all: Vec<Marker> = site
                .spawn_markers
                .iter()
                .chain(&site.item_markers)
                .cloned()
                .collect();
            if all.is_empty() {
                return Ok(false);
            }
            let i = self.range(all.len());
            site.selected = all[i].clone();
            return Ok(true);
        }
        let pick = |list: &[Marker], index: i32, quest: &mut Quest| -> Marker {
            if index == -1 {
                let i = quest.range(list.len());
                list[i].clone()
            } else {
                // an index past the list copies no marker (`{ ...undefined }`)
                list.get(index as usize).cloned().unwrap_or_else(|| Marker {
                    raw: Some(Box::default()),
                    ..Marker::default()
                })
            }
        };
        let (has_spawn, has_item) = (
            !site.spawn_markers.is_empty(),
            !site.item_markers.is_empty(),
        );
        if spawn_kind && has_spawn {
            site.selected = pick(&site.spawn_markers, marker_index, self);
        } else if !spawn_kind && item_kind && has_item {
            site.selected = pick(&site.item_markers, marker_index, self);
        } else if has_spawn {
            site.selected = pick(&site.spawn_markers, -1, self);
        } else if has_item {
            site.selected = pick(&site.item_markers, -1, self);
        }
        Ok(true)
    }

    // ---- prompts ----

    /// A prompt's answer: the prompt is spent and the chosen task is set. `button` is 1 for yes and 0 for no on a
    /// yes/no prompt, the button's number on a prompt of several.
    pub(crate) fn answer_prompt(&mut self, task: &str, index: usize, button: i32, ctx: &mut Ctx) {
        if !self.prompts_up.remove(&(task.to_string(), index)) {
            return;
        }
        let Some(ti) = self.task_index(task) else {
            return;
        };
        let Some(action) = self.tasks[ti].actions.get_mut(index) else {
            return;
        };
        action.is_complete = true;
        if let Some(next) = action.prompt_choice(button) {
            self.start_task(&next, ctx);
        }
    }

    /// The questlines' `ask` answered: `pick` the choice's index among those shown, `None` closed unanswered.
    pub(crate) fn answer_choice(
        &mut self,
        task: &str,
        index: usize,
        pick: Option<usize>,
        ctx: &mut Ctx,
    ) {
        let at = (task.to_string(), index);
        if self.asks_held.get(&at) == Some(&crate::action::ASK_UP) {
            self.asks_held.remove(&at);
        }
        let Some(pick) = pick else {
            self.asks_held.insert(at, crate::action::ASK_AGAIN_TICKS);
            return;
        };
        let Some(ti) = self.task_index(task) else {
            return;
        };
        let Some(crate::action::Action {
            kind: crate::action::Kind::QlAsk(a),
            is_complete: false,
        }) = self.tasks[ti].actions.get(index)
        else {
            return;
        };
        let shown: Vec<Symbol> = a
            .choice_ids
            .iter()
            .zip(&a.choice_tasks)
            .filter(|(id, _)| self.message(**id).is_some())
            .map(|(_, t)| t.clone())
            .collect();
        let Some(chosen) = shown.get(pick).cloned() else {
            return;
        };
        let any_set = a.choice_tasks.iter().any(|s| {
            self.task_index(&s.name)
                .is_some_and(|i| self.tasks[i].triggered)
        });
        if crate::questlines::law::is_ending(self) || self.tombstoned || any_set {
            return;
        }
        if let Some(act) = self.tasks[ti].actions.get_mut(index) {
            act.is_complete = true;
        }
        self.start_task(&chosen, ctx);
    }

    /// The draw a quest's action makes (`quest.rolls`).
    pub(crate) fn draw(&mut self, site: &str) -> f64 {
        self.dice.draw(site)
    }
}
