//! The quest half of the talk: the tree's People and Things lists, the region and same-building knowledge checks, and
//! the quest hints (src/systems/answerPipeline.js `getDialogHint`, `getDialogHint2`, `getKeySubjectPersonHint`,
//! `getKeySubjectBuildingHint`; src/scenes/townTalk.js `treeFlatTopics`). The tree is the quest machine's
//! (dfo_rulesd topic_tree); this module only reads it.

use dfo_rulesd::systems::topic_tree::{
    list_item_type, question_type as qt, ListItem, ResourceInfo, ResourceView, TopicHost, TopicTree,
};
use dfo_society::talk::{DIRECTION_TEXT_ID, MAP_REVEAL_TEXT_ID};
use serde_json::Value;

use crate::pipeline::RESOLVING_ERROR;
use crate::where_is::TalkText;

/// The tree and the game around it, as the pipeline reads them (answerPipeline.js `deps.tree`).
pub struct QuestTopics<'a> {
    pub tree: &'a TopicTree,
    pub host: &'a dyn TopicHost,
}

/// townTalk.js `treeFlatTopics(list)`: a tree list without its back row.
pub fn flat_topics(list: &[ListItem]) -> Vec<ListItem> {
    list.iter().filter(|i| i.kind != list_item_type::NAVIGATION_BACK).cloned().collect()
}

impl QuestTopics<'_> {
    /// The tree's three flat lists: Tell me about's quest rows, People and Things (townTalk.js tellMeAboutTopics'
    /// tree half, peopleTopics, thingsTopics).
    pub fn lists(&self) -> [Vec<ListItem>; 3] {
        let quest_rows = |l: &[ListItem]| {
            flat_topics(l)
                .into_iter()
                .filter(|i| [qt::QUEST_LOCATION, qt::QUEST_PERSON, qt::QUEST_ITEM].contains(&i.question_type))
                .collect()
        };
        [
            quest_rows(&self.tree.list_tell_me_about),
            flat_topics(&self.tree.list_person),
            flat_topics(&self.tree.list_thing),
        ]
    }

    /// answerPipeline.js `getNPCKnowledgeAboutItem`'s tree arms: Some(false) out of the region, Some(true) in the
    /// topic's building, None to go on to the roll.
    pub fn knowledge_gate(&self, item: &mut ListItem) -> Option<bool> {
        if !self.tree.check_npc_can_know_about_tell_me_about_topic(item, self.host) {
            return Some(false);
        }
        self.tree.check_npc_is_in_same_building_as_topic(item, self.host).then_some(true)
    }

    /// `checkNPCisInSameBuildingAsTopic` for the one-answer gate.
    pub fn same_building(&self, item: &mut ListItem) -> bool {
        self.tree.check_npc_is_in_same_building_as_topic(item, self.host)
    }

    /// answerPipeline.js `_resourceInfo`.
    fn info(&self, item: &ListItem) -> Option<&ResourceInfo> {
        let (_, list) = self.tree.dict_quest_info.iter().find(|(q, _)| *q == item.quest_id)?;
        list.iter().find(|(n, _)| *n == item.key).map(|(_, i)| i)
    }

    /// answerPipeline.js `getDialogHint(listItem)`: the anyInfo answers.
    pub fn dialog_hint(&self, x: &mut dyn TalkText, item: &ListItem) -> String {
        match self.info(item) {
            Some(i) => answer_from_tokens(x, item.quest_id, &i.any_info_answers),
            None => RESOLVING_ERROR.into(),
        }
    }

    /// answerPipeline.js `getDialogHint2(listItem)`: the spymaster's anyInfo, everyone else's rumors, anyInfo when
    /// there are no rumors.
    pub fn dialog_hint2(&self, x: &mut dyn TalkText, item: &ListItem, is_spy_master: bool) -> String {
        let Some(i) = self.info(item) else { return RESOLVING_ERROR.into() };
        let mut answers = if is_spy_master { &i.any_info_answers } else { &i.rumors_answers };
        if answers.as_array().is_none_or(Vec::is_empty) {
            answers = &i.any_info_answers;
        }
        answer_from_tokens(x, item.quest_id, answers)
    }

    /// answerPipeline.js `getKeySubjectPersonHint`: the person's building (a questor's own, else their Place's), the
    /// home's name for a residence, then `getKeySubjectBuildingHint` as a quest row (always marked outdoors).
    pub fn person_hint(&self, x: &mut dyn TalkText, item: &ListItem) -> String {
        let Ok(person) = self.tree.get_person_resource(item.quest_id, &item.key, self.host) else {
            return RESOLVING_ERROR.into();
        };
        let ResourceView::Person(p) = person.view else { return RESOLVING_ERROR.into() };
        let (key, mut subject) = if p.is_questor {
            let key = if p.questor_building_key != 0 {
                p.questor_building_key
            } else {
                let list = self.tree.list_buildings.as_deref().unwrap_or(&[]);
                list.iter().find(|b| b.name == p.home_building_name).map_or(0, |b| b.building_key)
            };
            (key, String::new())
        } else {
            match self.tree.get_person_site_details(item.quest_id, &p, self.host) {
                Ok(s) => (s.building_key, s.building_name.unwrap_or_default()),
                Err(_) => return RESOLVING_ERROR.into(),
            }
        };
        if subject.is_empty() || subject == "residence" {
            subject = p.home_building_name.clone();
        }
        // the fork's roll is spent, but a quest row is always marked outdoors (getKeySubjectBuildingHint's questRow)
        let _ = x.roll();
        let id = if self.host.is_player_inside() { DIRECTION_TEXT_ID } else { MAP_REVEAL_TEXT_ID };
        if id == MAP_REVEAL_TEXT_ID {
            x.mark_quest_building(key, &subject);
        }
        x.variant(id, RESOLVING_ERROR).replace("%loc", &subject)
    }
}

/// answerPipeline.js `_answerFromTokensArray`: one variant, its tokens through the quest's macros.
fn answer_from_tokens(x: &mut dyn TalkText, quest_id: u64, answers: &Value) -> String {
    let Some(list) = answers.as_array().filter(|l| !l.is_empty()) else { return RESOLVING_ERROR.into() };
    let i = ((x.roll() * list.len() as f64) as usize).min(list.len() - 1);
    x.quest_tokens(quest_id, &list[i])
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_rulesd::systems::topic_tree::{PersonView, TopicResource};

    struct Host;
    impl TopicHost for Host {
        fn resources(&self, _q: u64) -> Vec<TopicResource> {
            vec![TopicResource {
                name: "_giver_".into(),
                view: ResourceView::Person(PersonView {
                    is_questor: true,
                    questor_building_key: 42,
                    home_building_name: "The Inn".into(),
                    ..PersonView::default()
                }),
                shown_name: "Ann".into(),
            }]
        }
    }

    struct X(Vec<f64>, Vec<i64>);
    impl TalkText for X {
        fn variant(&mut self, id: i64, _f: &str) -> String {
            format!("r{id} %loc")
        }
        fn roll(&mut self) -> f64 {
            self.0.pop().unwrap_or(0.0)
        }
        fn mark_quest_building(&mut self, key: i64, _name: &str) {
            self.1.push(key);
        }
    }

    fn tree() -> TopicTree {
        let tok = |s: &str| serde_json::json!([[{ "text": s }]]);
        let info = |rumors: Value| ResourceInfo {
            resource_type: dfo_rulesd::systems::topic_tree::info_type::PERSON,
            any_info_answers: tok("any"),
            rumors_answers: rumors,
            linked: true,
            ..ResourceInfo::default()
        };
        TopicTree {
            dict_quest_info: vec![(7, vec![("_giver_".into(), info(tok("rumor"))), ("_x_".into(), info(Value::Null))])],
            list_person: vec![
                ListItem { question_type: qt::QUEST_PERSON, key: "_giver_".into(), quest_id: 7, ..ListItem::default() },
                ListItem { kind: list_item_type::NAVIGATION_BACK, ..ListItem::default() },
            ],
            ..TopicTree::default()
        }
    }

    #[test]
    fn hints_read_any_info_and_rumors() {
        let t = tree();
        let q = QuestTopics { tree: &t, host: &Host };
        let item = &q.lists()[1][0];
        assert_eq!(q.lists()[1].len(), 1);
        let mut x = X(vec![], vec![]);
        assert_eq!(q.dialog_hint(&mut x, item), "any");
        assert_eq!(q.dialog_hint2(&mut x, item, false), "rumor");
        assert_eq!(q.dialog_hint2(&mut x, item, true), "any");
        let none = ListItem { key: "_x_".into(), quest_id: 7, ..ListItem::default() };
        assert_eq!(q.dialog_hint2(&mut x, &none, false), "any");
        assert_eq!(q.dialog_hint(&mut x, &ListItem::default()), RESOLVING_ERROR);
    }

    #[test]
    fn a_questor_is_marked_at_their_building() {
        let t = tree();
        let q = QuestTopics { tree: &t, host: &Host };
        let mut x = X(vec![], vec![]);
        let item = q.lists()[1][0].clone();
        assert_eq!(q.person_hint(&mut x, &item), "r7332 The Inn");
        assert_eq!(x.1, [42]);
    }
}
