//! The talk's other pages through DFU's question/answer ladder (src/systems/answerPipeline.js `AnswerPipeline`):
//! `getQuestionText` and `getAnswerText` for Tell me about, Work, People and Things, with `getNPCKnowledgeAboutItem`
//! and the one-answer gate. Where is keeps its own path (where_is.rs).

use dfo_items::dfrandom::DfRandom;
use dfo_rulesd::systems::topic_tree::{question_type as qt, ListItem};
use dfo_society::talk::{ANSWERS_TO_DIRECTIONS, ANSWERS_TO_NON_DIRECTIONS, KNOWLEDGE_MODIFIERS};
use dfo_sysa::answer_pipeline::{get_classic_question_index, organization_info_record};

use crate::quest_topics::QuestTopics;
use crate::tone::TownTalk;
use crate::where_is::TalkText;

/// answerPipeline.js `QUESTION_RECORDS`.
pub const TELL_ME_ABOUT_RECORD: i64 = 7212;
pub const WHERE_IS_RECORD: i64 = 7225;
pub const NEWS_RECORD: i64 = 7231;
/// rumorMill.js `OUT_OF_NEWS_RECORD_INDEX`, `MAX_ANSWERS_TELL_ME_ABOUT_OR_RUMORS`.
pub const OUT_OF_NEWS_RECORD: i64 = 1457;
pub const MAX_ANSWERS_TELL_ME_ABOUT_OR_RUMORS: u32 = 1;
/// answerPipeline.js `WORK_RECORDS`.
pub const WORK_RECORDS: [i64; 4] = [8078, 8075, 8076, 8077];
/// answerPipeline.js `TALK_STRINGS` the ladder speaks.
pub const WHERE_AM_I: &str = "Where am I?";
pub const ANSWER_WHERE_AM_I: &str = "You are in {0} in {1}.";
pub const RESOLVING_ERROR: &str = "...never mind...";
/// `NPC_KNOWLEDGE`.
pub const DOES_NOT_KNOW: i32 = 1;
pub const KNOWS: i32 = 2;

/// SetTalkCategoryWork's fake list item (townTalk.js `workListItem`).
pub fn work_list_item() -> ListItem {
    ListItem { question_type: qt::WORK, caption: Some(String::new()), ..ListItem::default() }
}

/// The person's half of the talk session (answerPipeline.js `npcSession`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NpcSession {
    pub social_group: usize,
    pub is_spy_master: bool,
    pub answers_given: u32,
    /// `npcsKnowEverything()`.
    pub knows_everything: bool,
    /// The Work answer asked for npcSession.setRandomQuestor (answerPipeline.js `deps.setRandomQuestor`): the host
    /// draws from its pool and clears it.
    pub questor_draw: bool,
}

/// src/formats/netRuntime.js `stringHash`: Java's string hash over UTF-16 units.
fn string_hash(s: &str) -> i32 {
    s.encode_utf16().fold(0i32, |h, c| h.wrapping_shl(5).wrapping_sub(h).wrapping_add(i32::from(c)))
}

/// answerPipeline.js `getNPCKnowledgeAboutItem` with no tree: the seeded 1..20 roll against the knowledge modifier.
pub fn npc_knowledge(item: &ListItem, npc_seed: u32, s: &NpcSession) -> i32 {
    npc_knowledge_in(&mut item.clone(), npc_seed, s, None)
}

/// answerPipeline.js `getNPCKnowledgeAboutItem`: the tree's region gate and same-building arm, then the roll.
// shortcut: the quest person's building dependency (currentKeySubjectBuildingKey over listTopicLocation) is not read;
// upgrade when the Where is list carries the tree's location groups.
pub fn npc_knowledge_in(item: &mut ListItem, npc_seed: u32, s: &NpcSession, topics: Option<&QuestTopics>) -> i32 {
    match topics.and_then(|q| q.knowledge_gate(item)) {
        Some(false) => return DOES_NOT_KNOW,
        Some(true) => return KNOWS,
        None => {}
    }
    if s.is_spy_master || s.knows_everything {
        return KNOWS;
    }
    let add = if item.building_key != -1 {
        item.building_key as u32
    } else if !item.key.is_empty() {
        string_hash(&item.key) as u32
    } else {
        string_hash(item.caption.as_deref().unwrap_or("")) as u32
    };
    let mut rng = DfRandom::new(npc_seed.wrapping_add(add));
    let classic = get_classic_question_index(f64::from(item.question_type)) as usize;
    let to_beat = KNOWLEDGE_MODIFIERS[classic * 5 + s.social_group.min(4)] + 10.0;
    if rng.range_inclusive(1, 20).unwrap_or(1) as f64 <= to_beat {
        KNOWS
    } else {
        DOES_NOT_KNOW
    }
}

/// answerPipeline.js `getPCGreetingOrFollowUpText` filled into a question's `%1com`, with `%key` the subject.
fn with_opening(t: &TownTalk, x: &mut dyn TalkText, reaction: f64, npc_name: &str, q: &str, key: &str) -> String {
    let tone = i64::from(t.tone);
    let opening = x.variant(if t.questions_asked == 0 { 7215 } else { 7218 } + tone, "Hail to thee");
    let name = if reaction <= 0.0 {
        x.variant(7221 + tone, "stranger")
    } else if npc_name.is_empty() {
        "stranger".into()
    } else {
        npc_name.into()
    };
    let com = x.expand(&opening).replace("%n", &name);
    x.expand(q).replace("%1com", &com).replace("%key", key).replace("%qt", key)
}

/// answerPipeline.js `getQuestionText(listItem, toneIndex)`: the record the player's question draws.
pub fn question_of(t: &TownTalk, x: &mut dyn TalkText, reaction: f64, npc_name: &str, item: &ListItem) -> String {
    let tone = i64::from(t.tone);
    let key = item.caption.clone().unwrap_or_default();
    let record = match item.question_type {
        qt::NEWS => NEWS_RECORD,
        qt::WHERE_AM_I => return WHERE_AM_I.into(),
        // classic did not implement this either
        qt::THING => return "Not implemented".into(),
        qt::LOCAL_BUILDING | qt::PERSON | qt::REGIONAL => WHERE_IS_RECORD,
        qt::ORGANIZATION_INFO | qt::QUEST_LOCATION | qt::QUEST_PERSON | qt::QUEST_ITEM | qt::WORK => {
            TELL_ME_ABOUT_RECORD
        }
        _ => return String::new(),
    };
    let key = if item.question_type == qt::REGIONAL { key.replacen("Any", "any", 1) } else { key };
    let q = x.variant(record + tone, "%1com. What can you tell me about %key?");
    with_opening(t, x, reaction, npc_name, &q, &key)
}

/// The answer's `%hnt`/`%hnt2` (talkMacros.js `dialogHint`, `dialogHint2`): an organization's own record, a quest
/// row's getDialogHint/getDialogHint2, a quest person's getKeySubjectPersonHint, else the resolving error.
fn hint(x: &mut dyn TalkText, item: &ListItem, two: bool, s: &NpcSession, topics: Option<&QuestTopics>) -> String {
    match (item.question_type, topics) {
        (qt::ORGANIZATION_INFO, _) => {
            let id = organization_info_record(f64::from(item.index)) as i64;
            x.variant(id, RESOLVING_ERROR)
        }
        (qt::QUEST_LOCATION | qt::QUEST_PERSON | qt::QUEST_ITEM, Some(q)) if two => {
            q.dialog_hint2(x, item, s.is_spy_master)
        }
        (qt::QUEST_LOCATION | qt::QUEST_PERSON | qt::QUEST_ITEM, Some(q)) => q.dialog_hint(x, item),
        (qt::PERSON, Some(q)) => q.person_hint(x, item),
        _ => RESOLVING_ERROR.into(),
    }
}

fn record(x: &mut dyn TalkText, id: i64, item: &ListItem) -> String {
    record_in(x, id, item, &NpcSession::default(), None)
}

fn record_in(x: &mut dyn TalkText, id: i64, item: &ListItem, s: &NpcSession, topics: Option<&QuestTopics>) -> String {
    let raw = x.variant(id, "");
    let mut out = String::new();
    let mut rest = raw.as_str();
    while let Some(i) = rest.find("%hnt") {
        out.push_str(&rest[..i]);
        let tail = &rest[i + 4..];
        let two = tail.starts_with('2');
        rest = tail.strip_prefix('2').unwrap_or(tail);
        out.push_str(&hint(x, item, two, s, topics));
    }
    out.push_str(rest);
    x.expand(&out).replace("%key", item.caption.as_deref().unwrap_or(""))
}

/// answerPipeline.js `getAnswerText(listItem, { npcSeed, workAvailable })` for the pages the client lays: the
/// knowledge, the one-answer gate (Tell me about only), Work's tier records; counts the question.
#[allow(clippy::too_many_arguments)]
pub fn answer_of(
    t: &mut TownTalk,
    x: &mut dyn TalkText,
    item: &mut ListItem,
    s: &mut NpcSession,
    tier: u8,
    npc_seed: u32,
    work_available: bool,
    where_am_i: (&str, &str),
) -> String {
    answer_in(t, x, item, s, tier, npc_seed, work_available, where_am_i, None)
}

/// rumorMill.js `getNewsOrRumors(session)`: the one-answer gate, then a weighted pick of the valid rumors
/// (`weightedRandomRumor`), else the out-of-news record.
pub fn news_or_rumors(x: &mut dyn TalkText, s: &mut NpcSession) -> String {
    if s.answers_given >= MAX_ANSWERS_TELL_ME_ABOUT_OR_RUMORS && !s.is_spy_master && !s.knows_everything {
        let raw = x.variant(OUT_OF_NEWS_RECORD, "");
        return x.expand(&raw);
    }
    let valid = x.rumors();
    let Some(first) = valid.first() else {
        let raw = x.variant(OUT_OF_NEWS_RECORD, "");
        return x.expand(&raw);
    };
    let (mut total, mut pick) = (0u32, first.0.clone());
    for (text, weight) in &valid {
        let r = (x.roll() * f64::from(total + weight)) as u32;
        if r >= total {
            pick = text.clone();
        }
        total += weight;
    }
    s.answers_given += 1;
    pick
}

/// [`answer_of`] over the quest topics (answerPipeline.js `getAnswerText` with `deps.tree`).
#[allow(clippy::too_many_arguments)]
pub fn answer_in(
    t: &mut TownTalk,
    x: &mut dyn TalkText,
    item: &mut ListItem,
    s: &mut NpcSession,
    tier: u8,
    npc_seed: u32,
    work_available: bool,
    where_am_i: (&str, &str),
    topics: Option<&QuestTopics>,
) -> String {
    let base = 3 * s.social_group.min(4) + usize::from(tier.min(2));
    let answer = match item.question_type {
        qt::WHERE_AM_I => ANSWER_WHERE_AM_I.replace("{0}", where_am_i.0).replace("{1}", where_am_i.1),
        qt::NEWS => news_or_rumors(x, s),
        qt::LOCAL_BUILDING | qt::PERSON | qt::THING => {
            if item.npc_knowledge_about_item == 0 {
                item.npc_knowledge_about_item = npc_knowledge_in(item, npc_seed, s, topics);
            }
            let knows = item.npc_knowledge_about_item != DOES_NOT_KNOW || s.knows_everything;
            record_in(x, ANSWERS_TO_DIRECTIONS[if knows { 15 } else { 0 } + base], item, s, topics)
        }
        qt::ORGANIZATION_INFO | qt::QUEST_LOCATION | qt::QUEST_PERSON | qt::QUEST_ITEM => {
            if item.npc_knowledge_about_item == 0 {
                item.npc_knowledge_about_item = npc_knowledge_in(item, npc_seed, s, topics);
            }
            // getAnswerTellMeAboutTopic: the topic's own building keeps the gate open
            let same = topics.is_some_and(|q| q.same_building(item));
            let gate_closed = s.answers_given >= 1 && !same && !s.is_spy_master && !s.knows_everything;
            if item.npc_knowledge_about_item == DOES_NOT_KNOW || gate_closed {
                record_in(x, ANSWERS_TO_NON_DIRECTIONS[base], item, s, topics)
            } else {
                s.answers_given += 1;
                record_in(x, ANSWERS_TO_NON_DIRECTIONS[15 + base], item, s, topics)
            }
        }
        qt::WORK if !work_available => record(x, WORK_RECORDS[0], item),
        qt::WORK => {
            // the record reads the standing questor (%pqn, %pqp); the draw follows it, as getAnswerText's order
            let a = record(x, WORK_RECORDS[1 + usize::from(tier.min(2))], item);
            s.questor_draw = tier > 0;
            a
        }
        _ => String::new(),
    };
    t.questions_asked += 1;
    answer
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Ids(Vec<i64>);
    impl TalkText for Ids {
        fn variant(&mut self, id: i64, _fallback: &str) -> String {
            self.0.push(id);
            if id == 7277 {
                "Ah, %hnt".into()
            } else {
                format!("r{id}")
            }
        }
        fn roll(&mut self) -> f64 {
            0.5
        }
    }

    fn org(index: i32) -> ListItem {
        ListItem {
            question_type: qt::ORGANIZATION_INFO,
            caption: Some("The Mages Guild".into()),
            index,
            ..ListItem::default()
        }
    }

    #[test]
    fn work_draws_its_tier_record() {
        let (mut t, mut s) = (TownTalk::default(), NpcSession::default());
        let mut x = Ids(vec![]);
        let w = &mut work_list_item();
        assert_eq!(answer_of(&mut t, &mut x, w, &mut s, 2, 1, false, ("", "")), "r8078");
        assert_eq!(answer_of(&mut t, &mut x, w, &mut s, 2, 1, true, ("", "")), "r8077");
        assert_eq!(answer_of(&mut t, &mut x, w, &mut s, 0, 1, true, ("", "")), "r8075");
        assert_eq!(t.questions_asked, 3);
        let q = question_of(&t, &mut Ids(vec![]), 1.0, "Ann", &work_list_item());
        assert_eq!(q, "r7213");
    }

    #[test]
    fn tell_me_about_gives_one_answer_and_the_org_hint() {
        let mut t = TownTalk::default();
        let mut s = NpcSession { social_group: 2, knows_everything: false, ..NpcSession::default() };
        let mut i = org(9);
        i.npc_knowledge_about_item = KNOWS;
        let mut x = Ids(vec![]);
        // 15 + 3*2 + 1 = 22: 7277, whose %hnt is the organization's record (860 + 9 + 1)
        assert_eq!(answer_of(&mut t, &mut x, &mut i, &mut s, 1, 1, false, ("", "")), "Ah, r870");
        assert_eq!(s.answers_given, 1);
        // the gate has closed: the doesn't-know record
        assert_eq!(answer_of(&mut t, &mut x, &mut i, &mut s, 1, 1, false, ("", "")), "r7267");
    }

    struct News(Vec<(String, u32)>);
    impl TalkText for News {
        fn variant(&mut self, id: i64, _f: &str) -> String {
            format!("r{id}")
        }
        fn roll(&mut self) -> f64 {
            0.99
        }
        fn rumors(&mut self) -> Vec<(String, u32)> {
            self.0.clone()
        }
    }

    #[test]
    fn news_answers_once_then_is_out_of_news() {
        let mut s = NpcSession::default();
        let mut x = News(vec![("a".into(), 1), ("b".into(), 1)]);
        assert_eq!(news_or_rumors(&mut x, &mut s), "b");
        assert_eq!(news_or_rumors(&mut x, &mut s), "r1457");
        assert_eq!(news_or_rumors(&mut News(vec![]), &mut NpcSession::default()), "r1457");
        let mut spy = NpcSession { is_spy_master: true, answers_given: 3, ..NpcSession::default() };
        assert_eq!(news_or_rumors(&mut x, &mut spy), "b");
    }

    #[test]
    fn work_asks_for_a_questor_past_tier_zero() {
        let (mut t, mut s) = (TownTalk::default(), NpcSession::default());
        let w = &mut work_list_item();
        answer_of(&mut t, &mut Ids(vec![]), w, &mut s, 0, 1, true, ("", ""));
        assert!(!s.questor_draw);
        answer_of(&mut t, &mut Ids(vec![]), w, &mut s, 1, 1, true, ("", ""));
        assert!(s.questor_draw);
    }

    #[test]
    fn knowledge_is_seeded_and_where_am_i_reads_the_town() {
        let s = NpcSession::default();
        let a: Vec<_> = (0..30).map(|seed| npc_knowledge(&org(1), seed, &s)).collect();
        assert!(a.contains(&KNOWS) && a.contains(&DOES_NOT_KNOW), "{a:?}");
        assert_eq!(npc_knowledge(&org(1), 5, &NpcSession { is_spy_master: true, ..s.clone() }), KNOWS);
        let mut i = ListItem { question_type: qt::WHERE_AM_I, ..ListItem::default() };
        let (mut t, mut s) = (TownTalk::default(), NpcSession::default());
        let a = answer_of(&mut t, &mut Ids(vec![]), &mut i, &mut s, 1, 1, false, ("Wayrest", "Wayrest"));
        assert_eq!(a, "You are in Wayrest in Wayrest.");
        assert_eq!(string_hash("ab"), 3105);
    }
}
