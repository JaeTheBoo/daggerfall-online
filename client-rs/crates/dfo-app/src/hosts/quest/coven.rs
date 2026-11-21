//! The coven's Quest button (covenWindow.js onQuest -> questBridge.offerCovenQuest -> offerFlow.offerCovenQuest): the
//! Witches pool as a nonmember, drawn and loaded on this client's quest machine, its offer a Yes / No box, and the
//! answer's box (AcceptQuest or RefuseQuest) after it.

use dfo_quest::{Machine, Quest};
use dfo_rulesd::systems::quest::offer_flow::{OfferFlow, OfferHost, Step, ACCEPT_QUEST, QUESTOR_OFFER, REFUSE_QUEST};
use dfo_rulesd::systems::quest::quest_lists::{QuestData, QuestLists};

pub use dfo_rulesd::systems::quest::offer_flow::FAIL_QUEST_FLAVOUR_ID as FAIL_TEXT_ID;

use super::world::ClientWorld;
use super::{entry_lines, QuestHost, Roll};

/// The flow between the offer and its answer, and the lists read once.
#[derive(Default)]
pub struct CovenOffer {
    flow: OfferFlow<Quest>,
    lists: Option<QuestLists>,
    roll: u32,
}

/// What the box shows: the offer's words with Yes / No, or the answer's (or the failure's) words with OK.
#[derive(Clone, Debug, PartialEq)]
pub enum CovenBox {
    Offer(Vec<String>),
    Said(Vec<String>),
    /// offerFlow's Fail: TEXT.RSC's "you're too late" record ([`FAIL_TEXT_ID`]), read by the window's host.
    Fail,
}

struct Host<'a, 'w> {
    machine: &'a mut Machine,
    world: &'a mut ClientWorld<'w>,
    roll: &'a mut Roll,
    level: i32,
}

impl OfferHost<Quest> for Host<'_, '_> {
    fn active_questor(&mut self, _guild: bool) -> bool {
        self.machine.last_npc_clicked_questor_of().is_some()
    }
    fn player_level(&self) -> i32 {
        self.level
    }
    fn roll(&mut self) -> f64 {
        dfo_quest::Dice::draw(self.roll, "offerFlow.selectQuest")
    }
    fn has_source(&self, name: &str) -> bool {
        crate::world::sites::quest_pack().get_quest_source_lines(name, false, "").is_some()
    }
    fn load(&mut self, row: &QuestData, faction_id: i32, _partial: bool) -> Result<Option<Quest>, String> {
        let lines = crate::world::sites::quest_pack()
            .get_quest_source_lines(&row.name, false, "")
            .ok_or_else(|| format!("no quest named {}", row.name))?;
        let dice = Box::new(Roll(self.roll.0 ^ 0x00c0_7e11));
        let r = self.machine.parse(&lines, faction_id, self.world, dice);
        Ok(r.ok())
    }
    fn has_message(&self, quest: &Quest, id: i32) -> bool {
        quest.message(id).is_some()
    }
    fn label(&self, quest: &Quest) -> String {
        quest.name.clone()
    }
    // the flow holds the quest by reference; answer_coven takes it out and starts it
    fn start_quest(&mut self, _quest: &Quest) {}
    fn scrub(&mut self, _quest: &Quest) {}
}

impl QuestHost {
    /// offerCovenQuest(factionId, reputation): the box the coven's Quest shows, None with no machine.
    // shortcut: the refusal's talk scrubs (info topics, rumors) are not run; the client keeps no talk rumors yet.
    pub fn offer_coven(&mut self, faction_id: i32, reputation: i32, level: i32) -> Option<CovenBox> {
        let o = &mut self.coven;
        let lists = o.lists.get_or_insert_with(|| {
            let pack = crate::world::sites::quest_pack();
            QuestLists::load(&|n| pack.read_list_table(n).map(str::to_string), &[], false)
        });
        o.roll = o.roll.wrapping_add(1);
        let mut roll = Roll(o.roll.wrapping_mul(0x9e37_79b9));
        let machine = self.machine.as_mut()?;
        let mut world =
            ClientWorld { now: self.now, player: None, acts: &mut self.acts, places: Some(&mut *self.where_) };
        let mut host = Host { machine, world: &mut world, roll: &mut roll, level };
        let step = o.flow.offer_coven_quest(&mut host, lists, faction_id, reputation);
        match step {
            Some(Step::Offer) => {
                let q = o.flow.offered.as_mut()?;
                Some(CovenBox::Offer(entry_lines(q, QUESTOR_OFFER, &mut world)))
            }
            Some(Step::Fail) | None => Some(CovenBox::Fail),
            // questBridge.offerBoxes: a busy questor's close names its quest; a bare close shows nothing
            _ => Some(CovenBox::Said(Vec::new())),
        }
    }

    /// questBridge.offerDaedricQuest(name, summonerId) (offerFlow.offerNamedQuest): a prince's quest made here. `keep`
    /// holds it as the offer its box answers; otherwise it is only asked whether it can be made (the summoning's `q`).
    pub fn offer_named(&mut self, name: &str, faction_id: i32, level: i32, keep: bool) -> Option<CovenBox> {
        let o = &mut self.coven;
        let lists = o.lists.get_or_insert_with(|| {
            let pack = crate::world::sites::quest_pack();
            QuestLists::load(&|n| pack.read_list_table(n).map(str::to_string), &[], false)
        });
        o.roll = o.roll.wrapping_add(1);
        let mut roll = Roll(o.roll.wrapping_mul(0x9e37_79b9));
        let machine = self.machine.as_mut()?;
        let mut world =
            ClientWorld { now: self.now, player: None, acts: &mut self.acts, places: Some(&mut *self.where_) };
        let mut host = Host { machine, world: &mut world, roll: &mut roll, level };
        let mut scratch = OfferFlow::default();
        let flow = if keep { &mut o.flow } else { &mut scratch };
        match flow.offer_named_quest(&mut host, lists, name, faction_id) {
            Ok(Some(Step::Offer)) => {
                let q = flow.offered.as_mut()?;
                Some(CovenBox::Offer(entry_lines(q, QUESTOR_OFFER, &mut world)))
            }
            Ok(Some(_)) => Some(CovenBox::Said(Vec::new())),
            _ => None,
        }
    }

    /// The offer's Yes or No (offerFlow.respond): the quest starts on Yes; the answer's words, if the quest has them.
    pub fn answer_coven(&mut self, yes: bool, level: i32) -> Vec<String> {
        let o = &mut self.coven;
        let mut roll = Roll(o.roll);
        let Some(machine) = self.machine.as_mut() else { return Vec::new() };
        let mut world =
            ClientWorld { now: self.now, player: None, acts: &mut self.acts, places: Some(&mut *self.where_) };
        let mut host = Host { machine, world: &mut world, roll: &mut roll, level };
        let step = o.flow.respond(&mut host, yes);
        let id = match step {
            Step::Accepted { popup } => popup.then_some(ACCEPT_QUEST),
            Step::Refused { popup } => popup.then_some(REFUSE_QUEST),
            _ => None,
        };
        let lines = match (id, o.flow.offered.as_mut()) {
            (Some(id), Some(q)) => entry_lines(q, id, &mut world),
            _ => Vec::new(),
        };
        if let (Step::Accepted { .. }, Some(q)) = (step, o.flow.offered.take()) {
            let _ = machine.start(q, &mut world);
        }
        o.flow.reset();
        lines
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_coven_quest_is_offered_from_the_witches_pool_and_starts_on_yes() {
        let mut h = super::QuestHost::new();
        if h.machine.is_none() || dfo_assets::arena2_path().is_none() {
            return;
        }
        // inside a building of Daggerfall's city: the quest's sites are sought in its region
        let street =
            dfo_intent::Place::Exterior { px: 0, py: 0, region: "Daggerfall".into(), location: "Daggerfall".into() };
        h.where_.stand(Some(&street));
        h.where_.stand(Some(&dfo_intent::Place::Interior { block: "WITCAA02.RMB".into(), record: 0 }));
        // Glenmoril's witches, a level 5 stranger in good standing
        // a draw whose sites do not bind here fails, as DFU's; the next press draws again
        let b = (0..3)
            .filter_map(|_| h.offer_coven(419, 20, 5))
            .find(|b| matches!(b, super::CovenBox::Offer(_)))
            .unwrap_or(super::CovenBox::Fail);
        let before = h.machine.as_ref().map_or(0, |m| m.quests().len());
        let super::CovenBox::Offer(lines) = b else { panic!("a coven quest binds in Daggerfall, got {b:?}") };
        assert!(!lines.is_empty(), "the offer has words");
        h.answer_coven(true, 5);
        assert_eq!(h.machine.as_ref().map_or(0, |m| m.quests().len()), before + 1, "the quest runs");
        // a prince's quest is asked whether it can be made (the summoning's q) without being held
        let hircine = dfo_sysa::daedra_summoning::DAEDRA[0].quest;
        assert!(h.offer_named(hircine, 419, 5, false).is_some(), "Hircine's quest is made here");
        assert!(h.offer_named("NOSUCHQ", 419, 5, false).is_none());
        assert!(matches!(h.offer_named(hircine, 419, 5, true), Some(super::CovenBox::Offer(_))));
    }
}
