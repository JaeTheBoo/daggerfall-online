//! The paths a bound world opens, which the headless fixtures never take: a prompt that is shown and answered, and a
//! clock that runs out on the world's time.

use std::path::Path;

use dfo_quest::{Dice, Machine, QuestTables, World};

struct Half;

impl Dice for Half {
    fn draw(&mut self, _: &str) -> f64 {
        0.5
    }
}

#[derive(Default)]
struct Bound {
    now: f64,
    prompts: Vec<(String, usize)>,
    gold: Vec<i32>,
    offers: Vec<String>,
}

impl World for Bound {
    fn now_seconds(&self) -> f64 {
        self.now
    }
    fn show_prompt(&mut self, _: u64, _: i32, task: &str, index: usize) -> bool {
        self.prompts.push((task.to_string(), index));
        true
    }
    fn add_gold(&mut self, amount: i32) {
        self.gold.push(amount);
    }
    fn offer_reward(&mut self, _: u64, symbol: &str) {
        self.offers.push(symbol.to_string());
    }
}

const SCRIPT: &str = "Quest: TEST01
QRC:

QuestorOffer:  [1000]
Offer.

Message:  1011
Hello.

QBN:
Clock _c_ 00:10
Item _gold_ gold range 5 to 5

--	start
	prompt 1011 yes _yes_ no _no_
	start timer _c_

_yes_ task:
	give pc _gold_

_no_ task:
	end quest

_c_ task:
	get item _gold_
";

#[test]
fn a_shown_prompt_waits_for_its_answer_and_a_clock_runs_out() {
    let tables = QuestTables::from_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../vendor/dfu-quests/Tables"),
    )
    .expect("tables");
    let mut machine = Machine::new(tables, Box::new(|_| Box::new(Half)));
    let mut world = Bound::default();
    let lines: Vec<String> = SCRIPT.lines().map(str::to_string).collect();
    let quest = machine
        .parse(&lines, 0, &mut world, Box::new(Half))
        .expect("parse");
    let uid = machine.start(quest, &mut world).expect("start");
    machine.tick(&mut world);
    assert_eq!(world.prompts, [("2".to_string(), 0)]);
    machine.tick(&mut world);
    assert_eq!(world.prompts.len(), 1, "a held prompt is not shown again");
    machine.answer_prompt(uid, "2", 0, 1, &mut world);
    machine.tick(&mut world);
    let quest = machine.quest(uid).expect("quest");
    assert!(quest.task("yes").is_some_and(|t| t.triggered));
    assert!(quest.success, "the reward offer makes it a success");
    assert_eq!(world.offers, ["gold"]);
    world.now = 600.0;
    machine.tick(&mut world);
    assert!(machine
        .quest(uid)
        .and_then(|q| q.task("c"))
        .is_some_and(|t| t.triggered));
    assert!(world.gold.is_empty(), "gold paid once is not paid again");
}

/// A quest that runs `child` and waits on it.
fn parent(name: &str, child: &str) -> Vec<String> {
    format!(
        "Quest: {name}\nQRC:\n\nMessage:  1011\nHello.\n\nQBN:\n\n--\tstart\n\trun quest {child} then _won_ or _lost_\n\n_won_ task:\n\tend quest\n\n_lost_ task:\n\tend quest\n"
    )
    .lines()
    .map(str::to_string)
    .collect()
}

struct Nest;

impl World for Nest {
    fn quest_source(&mut self, name: &str) -> Option<Vec<String>> {
        match name {
            "QB" => Some(parent("QB", "QC")),
            "QC" => Some(
                "Quest: QC\nQRC:\n\nMessage:  1011\nHello.\n\nQBN:\nClock _c_ 01:00\n\n--\tstart\n\tstart timer _c_\n"
                    .lines()
                    .map(str::to_string)
                    .collect(),
            ),
            _ => None,
        }
    }
}

#[test]
fn ending_a_quest_ends_the_quests_it_runs_down_every_level() {
    let tables = QuestTables::from_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../vendor/dfu-quests/Tables"),
    )
    .expect("tables");
    let mut machine = Machine::new(tables, Box::new(|_| Box::new(Half)));
    let mut world = Nest;
    let quest = machine
        .parse(&parent("QA", "QB"), 0, &mut world, Box::new(Half))
        .expect("parse");
    let a = machine.start(quest, &mut world).expect("start");
    for _ in 0..4 {
        machine.tick(&mut world);
    }
    assert_eq!(machine.quests().len(), 3, "{:?}", machine.faults);
    machine.tombstone_quest(a, &mut world);
    assert!(machine.quests().iter().all(|q| q.tombstoned));
}
