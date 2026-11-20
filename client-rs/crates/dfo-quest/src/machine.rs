//! The quest machine (`src/systems/quest/machine.js`): parses scripts, starts quests, ticks them and ends them.

use std::collections::HashMap;

use crate::action::Kind;
use crate::quest::{Ctx, Host, NoHost, Quest};
use crate::table::QuestTables;
use crate::text::{err, QResult, QuestError};
use crate::{parser, Dice, ReadySpell, World};

/// A tombstoned quest stays this long (game seconds) before it is removed.
pub const SECONDS_PER_WEEK: f64 = 604_800.0;

/// The main story's quests: an error in one never removes it.
pub const PROTECTED_QUESTS: [&str; 12] = [
    "S0000999", "S0000977", "_BRISIEN", "_STARTIB", "_STARTSK", "_STARTMW", "_STARTIC", "_STARTBM",
    "_STARTEL", "_STARTVW", "_STARTSU", "_STARTHD",
];

/// Makes the dice of a quest the machine starts on its own (`start quest`, `run quest`), by the quest's name.
pub type DiceMaker = Box<dyn FnMut(&str) -> Box<dyn Dice>>;

/// The quests a game runs.
pub struct Machine {
    /// The data tables every script reads.
    pub tables: QuestTables,
    /// The global variables every quest shares (Quests-GlobalVars ids).
    pub globals: HashMap<i32, bool>,
    /// Each quest that failed and why, oldest first, for the host to log (the JS engine's warnings).
    pub faults: Vec<(String, QuestError)>,
    quests: Vec<Quest>,
    to_invoke: Vec<Quest>,
    next_uid: u64,
    beat: u64,
    new_dice: DiceMaker,
}

impl std::fmt::Debug for Machine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Machine")
            .field("quests", &self.quests)
            .field("beat", &self.beat)
            .finish_non_exhaustive()
    }
}

/// The rest of the machine while one quest runs.
struct Others<'a> {
    before: &'a mut [Quest],
    after: &'a mut [Quest],
    to_invoke: &'a mut Vec<Quest>,
    tables: &'a QuestTables,
    next_uid: &'a mut u64,
    new_dice: &'a mut DiceMaker,
}

impl Host for Others<'_> {
    fn start_quest(&mut self, name: &str, world: &mut dyn World) -> Option<u64> {
        let lines = world.quest_source(name)?;
        let dice = (self.new_dice)(name);
        let quest = parser::parse(&lines, 0, self.tables, world, dice, self.next_uid).ok()?;
        let uid = quest.uid;
        self.to_invoke.push(quest);
        Some(uid)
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
        if let Some(q) = self
            .before
            .iter_mut()
            .chain(self.after.iter_mut())
            .chain(self.to_invoke.iter_mut())
            .find(|q| q.uid == uid)
        {
            children.extend(q.tasks.iter().flat_map(|t| &t.actions).filter_map(
                |a| match &a.kind {
                    Kind::RunQuest(r) => r.quest_uid,
                    _ => None,
                },
            ));
            tombstone(q, &mut NoHost, world);
        }
        for child in children {
            if self
                .quest_outcome(child)
                .is_some_and(|(complete, _)| !complete)
            {
                self.tombstone(child, world);
            }
        }
    }
}

/// `tombstoneQuest`: the quest's items, actions and site links go, then the quest itself.
fn tombstone(q: &mut Quest, host: &mut dyn Host, world: &mut dyn World) {
    for r in &q.resources {
        if r.item()
            .is_some_and(|i| i.quest_linked && !i.made_permanent)
        {
            world.remove_item_from_player(q.uid, &r.symbol.name);
        }
    }
    let mut globals = HashMap::new();
    let mut ctx = Ctx {
        world,
        globals: &mut globals,
        host,
    };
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
            globals: HashMap::new(),
            faults: Vec::new(),
            quests: Vec::new(),
            to_invoke: Vec::new(),
            next_uid: 0,
            beat: 0,
            new_dice,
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
        parser::parse(
            lines,
            faction_id,
            &self.tables,
            world,
            dice,
            &mut self.next_uid,
        )
    }

    /// Starts a parsed quest now (`startQuestImmediate`); a uid already running is refused.
    pub fn start(&mut self, mut quest: Quest, world: &mut dyn World) -> QResult<u64> {
        if self.quests.iter().any(|q| q.uid == quest.uid) {
            return err("An item with the same key has already been added.");
        }
        quest.start_time = world.world_seconds();
        let uid = quest.uid;
        self.quests.push(quest);
        Ok(uid)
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

    /// Runs `f` on one quest with the rest of the machine as its host.
    fn with_quest<R>(
        &mut self,
        index: usize,
        world: &mut dyn World,
        f: impl FnOnce(&mut Quest, &mut Ctx) -> R,
    ) -> R {
        let Machine {
            tables,
            globals,
            quests,
            to_invoke,
            next_uid,
            new_dice,
            ..
        } = self;
        let (before, rest) = quests.split_at_mut(index);
        let (quest, after) = rest.split_at_mut(1);
        let mut others = Others {
            before,
            after,
            to_invoke,
            tables,
            next_uid,
            new_dice,
        };
        let mut ctx = Ctx {
            world,
            globals,
            host: &mut others,
        };
        f(&mut quest[0], &mut ctx)
    }

    /// One tick (`QuestMachine.tick`): scheduled quests start, every quest runs, ended quests are tombstoned and old
    /// or failed ones removed. Answers the quests removed.
    pub fn tick(&mut self, world: &mut dyn World) -> Vec<Quest> {
        self.beat += 1;
        for quest in std::mem::take(&mut self.to_invoke) {
            let name = quest.name.clone();
            if let Err(e) = self.start(quest, world) {
                self.faults.push((name, e));
            }
        }
        let (mut tomb, mut remove) = (Vec::new(), Vec::new());
        for i in 0..self.quests.len() {
            if !self.quests[i].complete {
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
        remove
            .into_iter()
            .filter_map(|uid| self.remove_quest(uid, world))
            .collect()
    }

    /// Ends a quest now (`tombstoneQuest`).
    pub fn tombstone_quest(&mut self, uid: u64, world: &mut dyn World) {
        if let Some(i) = self.quests.iter().position(|q| q.uid == uid) {
            self.with_quest(i, world, |q, ctx| tombstone(q, ctx.host, ctx.world));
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
    pub fn answer_prompt(
        &mut self,
        uid: u64,
        task: &str,
        index: usize,
        button: i32,
        world: &mut dyn World,
    ) {
        if let Some(i) = self.quests.iter().position(|q| q.uid == uid) {
            self.with_quest(i, world, |q, ctx| q.answer_prompt(task, index, button, ctx));
        }
    }

    /// The player readied a spell (`Some`) or cast it (`None`): `cast ... do` conditions watch for it.
    pub fn ready_spell(&mut self, spell: Option<&ReadySpell>) {
        for a in self
            .quests
            .iter_mut()
            .flat_map(|q| q.tasks.iter_mut())
            .flat_map(|t| t.actions.iter_mut())
        {
            a.ready_spell(spell);
        }
    }
}
