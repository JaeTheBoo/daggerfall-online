//! The rule parts of a lock picked: DFU's chances and the look-at text (`src/world/actionSystem.js`), the action
//! graph's AttemptLockpicking and the tumblers' opened lock (`lockpicked`), and the host that opens a lock's window
//! (`src/scenes/lockpickHost.js`). The window itself, its sounds and the mid-screen line are drawn elsewhere: the host
//! answers what it would do as [`HostEvent`]s.

use dfo_items::Item;
use dfo_society::guild_words::{localized_text, localized_text_list, t, Words};

use super::item::{lockpick_count, spend_lockpick, LockOpened};
use super::{lock_band, lock_seed, LockSpec, LockpickAct};

/// A lock of this value or more is magically held: no pick opens it.
pub const MAGIC_LOCK_THRESHOLD: f64 = 20.0;
/// How long the opened plug is seen turning before the window shuts (ms).
pub const OPEN_HOLD_MS: f64 = 650.0;
/// `SOUND.ActivateLockUnlock`.
pub const SOUND_LOCK_UNLOCK: i64 = 316;
pub const LOCKPICKING_SUCCESS_TEXT: &str = "You successfully pick the lock.";
pub const LOCKPICKING_FAILURE_TEXT: &str = "You fail to pick the lock.";

/// `interiorLockpickingChance(level, lock, skill)`: 5 x (level - lock) + skill, held to 5..95.
pub fn interior_lockpicking_chance(level: f64, lock: f64, skill: f64) -> f64 {
    clamp95(5.0 * (level - lock) + skill)
}
/// `exteriorLockpickingChance(lock, skill)`: skill - 5 x lock, held to 5..95 (no level term).
pub fn exterior_lockpicking_chance(lock: f64, skill: f64) -> f64 {
    clamp95(skill - 5.0 * lock)
}
fn clamp95(c: f64) -> f64 {
    if c.is_nan() {
        f64::NAN
    } else {
        c.clamp(5.0, 95.0)
    }
}
/// `lookAtLockText(lock, level, skill)`: the line a locked door says, by the interior chance (DFU uses it at a front
/// door too).
pub fn look_at_lock_text(w: &dyn Words, lock: f64, level: f64, skill: f64) -> String {
    if lock >= MAGIC_LOCK_THRESHOLD {
        return localized_text(w, "magicLock", "This is a magically held lock...");
    }
    let chance = interior_lockpicking_chance(level, lock, skill);
    if chance < 30.0 {
        return localized_text(w, "lockpickChance1", "This lock has nothing to fear from you...");
    }
    if chance < 35.0 {
        return localized_text(w, "lockpickChance2", "It'd be a miracle if you picked this lock...");
    }
    if chance < 45.0 {
        return localized_text(w, "lockpickChance3", "This lock looks to be beyond your skills...");
    }
    let list = localized_text_list(
        w,
        "lockpickChance",
        &[
            "You doubt your ability to open this lock...",
            "This lock looks difficult...",
            "You would be challenged by this lock...",
            "This lock would prove a good challenge...",
            "You think you should be able to pick this lock...",
            "This lock seems relatively easy...",
            "You are amused by this lock...",
            "You laugh at the amateur quality of this lock...",
            "You see a pathetic excuse for a lock...",
            "This lock is an insult to your abilities...",
        ],
    );
    let i = if chance >= 95.0 { 9 } else { ((chance - 45.0) / 5.0).trunc() as usize };
    list.get(i).cloned().unwrap_or_default()
}

/// A door of the action graph as the pick reads it: its swing (`start`, `end`, `forward`, `reverse`), its lock and
/// the skill a pick last failed at.
#[derive(Clone, Debug, PartialEq)]
pub struct Door {
    pub state: String,
    pub current_lock_value: f64,
    pub failed_skill_level: f64,
}
impl Door {
    fn moving(&self) -> bool {
        self.state == "forward" || self.state == "reverse"
    }
}
/// What AttemptLockpicking asks of the graph's hooks, in order.
#[derive(Clone, Debug, PartialEq)]
pub enum GraphCall {
    /// The host's tumblers take the lock (`onLockpickAttempt`).
    Attempt,
    /// TallySkill(Lockpicking, 1).
    Tally,
    /// The attempt's line and chime (`onLockpickResult`).
    Result(bool),
    /// The door swung open (`toggleDoor(o, true)`).
    Toggle,
}
/// `attemptLockpicking(o)`: DFU's roll on a dungeon door, or the host's tumblers where it has them (`hooked`). `roll`
/// is the die (0..1). Answers whether it opened, and the hooks called.
pub fn attempt_lockpicking(door: &mut Door, hooked: bool, skill: f64, level: f64, roll: f64) -> (bool, Vec<GraphCall>) {
    let mut calls = Vec::new();
    if door.moving() {
        return (false, calls);
    }
    if hooked && door.current_lock_value < MAGIC_LOCK_THRESHOLD {
        calls.push(GraphCall::Attempt);
        return (false, calls);
    }
    // the retry gate: the skill must have moved since the last failure, either way
    if door.failed_skill_level == skill {
        return (false, calls);
    }
    if door.current_lock_value >= MAGIC_LOCK_THRESHOLD {
        calls.push(GraphCall::Result(false));
        return (false, calls);
    }
    calls.push(GraphCall::Tally);
    let chance = interior_lockpicking_chance(level, door.current_lock_value, skill);
    if (roll * 100.0).floor().partial_cmp(&chance) != Some(std::cmp::Ordering::Less) {
        calls.push(GraphCall::Result(false));
        door.failed_skill_level = skill;
        return (false, calls);
    }
    calls.push(GraphCall::Result(true));
    door.current_lock_value = 0.0;
    calls.push(GraphCall::Toggle);
    (true, calls)
}
/// `lockpicked(o)`: the lock the tumblers opened zeroed and its door swung, unless it moves or is open already.
pub fn lockpicked(door: &mut Door) -> bool {
    if door.moving() || door.current_lock_value.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) {
        return false;
    }
    door.current_lock_value = 0.0;
    true
}

/// The host's words outside the window.
pub fn need_text(w: &dyn Words) -> String {
    t(w, "lock.need", "You need a lockpick to pick this lock.", &[])
}
pub fn door_text(w: &dyn Words) -> String {
    t(w, "lock.what.door", "the door", &[])
}
/// A locked searchable: a crate, else a chest.
pub fn container_text(w: &dyn Words, kind: &str) -> String {
    if kind == "crate" {
        t(w, "lock.what.crate", "the crate", &[])
    } else {
        t(w, "lock.what.chest", "the chest", &[])
    }
}

/// DFU's success tail at each site, run once the opened lock's window shuts.
#[derive(Clone, Debug, PartialEq)]
pub enum Tail {
    /// The caller's own (a dungeon's chest or crate, a plain `begin`).
    Plain,
    /// A building's front door: the Thieves Guild's tally, the line, the chime, the door entered.
    FrontDoor,
    /// An action graph's door: swung through the graph (`lockpicked`), then its own result hook where it has one,
    /// else the line and the chime.
    Graph { has_result: bool },
}

/// What the host does, in order.
#[derive(Clone, Debug, PartialEq)]
pub enum HostEvent {
    /// The mid-screen line (no lockpick).
    Say(String),
    /// The window made: what it locks, the lock's seed, the live skill, the look-at text, the picks held.
    Overlay {
        what: String,
        seed: u32,
        skill: f64,
        difficulty: String,
        picks: f64,
    },
    Mount,
    /// One pick gone from the pack.
    Spent,
    /// TallySkill(Lockpicking, 1).
    Tally,
    /// The pack moved.
    Changed,
    /// The last pick gone: the window's attempt ends.
    Out,
    /// Every ear hears the lock opened (`lockOpened`).
    Heard(LockOpened),
    /// The window shuts itself after this many ms.
    ShutAfter(f64),
    /// The caller's success tail.
    OnOpen,
    /// The Thieves Guild's tally: a picked front door is a break-in.
    CrimeTally,
    /// The host's popup line.
    Line(String),
    Sound(i64),
    /// The front door activated again, picked.
    Enter,
    /// The graph swings its door (`actions.lockpicked(o)`).
    Lockpicked,
    /// The graph's own result hook.
    Result(bool),
    /// A window left up at the host's end, shut with no tail.
    Dispose,
}

/// One lock's attempt, kept past its window so a late close still finds it.
#[derive(Clone, Debug)]
pub struct Attempt {
    pub key: String,
    pub tail: Tail,
    pub act: LockpickAct,
    pub opened: bool,
    pub snaps: u32,
}

/// What a lock met in Steal mode is: its value, DFU's chance here, its name, what it locks, a front door or not, and
/// its success tail.
#[derive(Clone, Debug)]
pub struct LockAsk {
    pub lock: f64,
    pub chance: f64,
    pub key: String,
    pub what: Option<String>,
    pub exterior: bool,
    pub tail: Tail,
}

/// The character as the host reads it, live: its pack, level, Lockpicking and Agility.
pub struct Picker<'a> {
    pub items: &'a mut Vec<Item>,
    pub level: f64,
    pub skill: f64,
    pub agility: f64,
}

/// `createLockpickHost`: one lock at a time.
#[derive(Clone, Debug, Default)]
pub struct LockpickHost {
    pub dead: bool,
    /// The window is up.
    pub shown: bool,
    pub attempt: Option<Attempt>,
}

impl LockpickHost {
    /// Whether a lock's window is up.
    pub fn busy(&self) -> bool {
        self.shown
    }

    /// `begin`: a lock met in Steal mode. None in the pack, the lock says so and nothing is rolled or spent.
    pub fn begin(&mut self, w: &dyn Words, p: &Picker, ask: LockAsk) -> Vec<HostEvent> {
        if self.dead || self.shown {
            return vec![];
        }
        if lockpick_count(p.items) < 1.0 {
            return vec![HostEvent::Say(need_text(w))];
        }
        let seed = lock_seed(&ask.key);
        let act = LockpickAct::new(LockSpec {
            lock: ask.lock,
            chance: ask.chance,
            seed: f64::from(seed),
            band: lock_band(p.agility),
            skill: p.skill,
            exterior: ask.exterior,
        });
        let what = ask.what.unwrap_or_else(|| door_text(w));
        let ev = vec![
            HostEvent::Overlay {
                what,
                seed,
                skill: p.skill,
                difficulty: look_at_lock_text(w, ask.lock, p.level, p.skill),
                picks: lockpick_count(p.items),
            },
            HostEvent::Mount,
        ];
        self.attempt = Some(Attempt { key: ask.key, tail: ask.tail, act, opened: false, snaps: 0 });
        self.shown = true;
        ev
    }

    /// `frontDoor`: a building's front door, DFU's exterior chance at `skill`.
    pub fn front_door(&mut self, w: &dyn Words, p: &Picker, lock: f64, skill: f64, key: &str) -> Vec<HostEvent> {
        let ask = LockAsk {
            lock,
            chance: exterior_lockpicking_chance(lock, skill),
            key: key.into(),
            what: None,
            exterior: true,
            tail: Tail::FrontDoor,
        };
        self.begin(w, p, ask)
    }

    /// `inside`: a lock underground, DFU's interior chance at the character's level and live Lockpicking.
    pub fn inside(
        &mut self,
        w: &dyn Words,
        p: &Picker,
        lock: f64,
        key: &str,
        what: Option<String>,
        tail: Tail,
    ) -> Vec<HostEvent> {
        let ask = LockAsk {
            lock,
            chance: interior_lockpicking_chance(p.level, lock, p.skill),
            key: key.into(),
            what,
            exterior: false,
            tail,
        };
        self.begin(w, p, ask)
    }

    /// `wire`'s attempt: an action graph's locked door, its lock named `place:key`.
    pub fn graph_door(
        &mut self,
        w: &dyn Words,
        p: &Picker,
        place: &str,
        door_key: &str,
        lock: f64,
        has_result: bool,
    ) -> Vec<HostEvent> {
        self.inside(w, p, lock, &format!("{place}:{door_key}"), None, Tail::Graph { has_result })
    }

    /// The window's answer to a press (`onAnswer`): a snap spends a pick and tallies once; the lock opened tallies
    /// once and is heard with its snaps.
    pub fn answer(&mut self, items: &mut Vec<Item>, a: &str) -> Vec<HostEvent> {
        let Some(at) = self.attempt.as_mut() else {
            return vec![];
        };
        let mut ev = Vec::new();
        if a == "break" {
            if spend_lockpick(items) {
                ev.push(HostEvent::Spent);
            }
            ev.push(HostEvent::Tally);
            at.snaps += 1;
            ev.push(HostEvent::Changed);
            if lockpick_count(items) < 1.0 {
                ev.push(HostEvent::Out);
            }
        } else if a == "open" {
            at.opened = true;
            ev.push(HostEvent::Tally);
            ev.push(HostEvent::Heard(LockOpened { key: at.key.clone(), snaps: at.snaps }));
            ev.push(HostEvent::ShutAfter(OPEN_HOLD_MS));
        }
        ev
    }

    /// The window shut (`onClose`): the success tail only when it shut itself or by the player's hand, the host alive
    /// and the character too. `graph_lockpicked` swings a graph's door and answers whether it did.
    pub fn close(&mut self, by_self: bool, alive: bool, graph_lockpicked: &mut dyn FnMut() -> bool) -> Vec<HostEvent> {
        self.shown = false;
        let Some(at) = self.attempt.as_ref() else {
            return vec![];
        };
        if !(at.opened && by_self && !self.dead && alive) {
            return vec![];
        }
        let success = || HostEvent::Line(LOCKPICKING_SUCCESS_TEXT.into());
        match at.tail {
            Tail::Plain => vec![HostEvent::OnOpen],
            Tail::FrontDoor => {
                vec![HostEvent::CrimeTally, success(), HostEvent::Sound(SOUND_LOCK_UNLOCK), HostEvent::Enter]
            }
            Tail::Graph { has_result } => {
                let mut ev = vec![HostEvent::Lockpicked];
                if !graph_lockpicked() {
                    return ev;
                }
                if has_result {
                    ev.push(HostEvent::Result(true));
                } else {
                    ev.extend([success(), HostEvent::Sound(SOUND_LOCK_UNLOCK)]);
                }
                ev
            }
        }
    }

    /// `dispose`: the host's end; a window still up is shut, its tail never run.
    pub fn dispose(&mut self) -> Vec<HostEvent> {
        self.dead = true;
        let was = std::mem::replace(&mut self.shown, false);
        if was {
            vec![HostEvent::Dispose]
        } else {
            vec![]
        }
    }
}
