//! Where is: the player's question and the person's answer (townTalk.js `questionText`, `answerText`).

use dfo_society::talk::{building_hint, where_is_answer};

use crate::tone::TownTalk;
use crate::topics::Building;

/// What the talk reads from the page: TEXT.RSC's records, the full macro pass, the rolls and the map's marks.
pub trait TalkText {
    /// townTalk.js `randomVariant(id, fallback)`: one of a record's variants, else the fallback.
    fn variant(&mut self, id: i64, fallback: &str) -> String;
    /// townTalk.js `expandRecord` / `expandAnswerRecord`: the macros the talk does not fill itself.
    fn expand(&mut self, raw: &str) -> String {
        raw.to_string()
    }
    /// The page's `rolls` (uniform in [0, 1)).
    fn roll(&mut self) -> f64;
    /// portPlaces.js `lettersOnMap(buildingKey)`.
    fn letters_on_map(&self, _building_key: u32) -> bool {
        true
    }
    /// discovery.js `discoverBuilding`: the map reveal of `%hnt`.
    fn discover(&mut self, _b: &Building) {}
    /// The town's spoken rumors, expanded (rumorMill.js `getValidRumors()` then `_expandCommon`), each its weight.
    fn rumors(&mut self) -> Vec<(String, u32)> {
        Vec::new()
    }
    /// answerPipeline.js deps `expandQuestTokens(questID, tokens)`: a quest answer's tokens as text.
    fn quest_tokens(&mut self, _quest_id: u64, tokens: &serde_json::Value) -> String {
        let list = tokens.as_array().map(Vec::as_slice).unwrap_or(&[]);
        list.iter().filter_map(|t| t["text"].as_str()).collect()
    }
    /// A quest building marked on the map (getKeySubjectBuildingOnMap's markLocationOnMap).
    fn mark_quest_building(&mut self, _key: i64, _name: &str) {}
}

/// townTalk.js `questionText(building)`: a greeting first (7215 + tone), a follow-up later (7218 + tone), the name
/// "friend"/"stranger" (7221 + tone) when the reaction is 0 or less, then the question (7225 + tone).
pub fn question_text(t: &TownTalk, x: &mut dyn TalkText, reaction: f64, npc_name: &str, b: &Building) -> String {
    let tone = i64::from(t.tone);
    let opening = x.variant(if t.questions_asked == 0 { 7215 } else { 7218 } + tone, "Hail to thee");
    let name = if reaction <= 0.0 {
        x.variant(7221 + tone, "stranger")
    } else if npc_name.is_empty() {
        "stranger".into()
    } else {
        npc_name.into()
    };
    let q = x.variant(7225 + tone, "%1com. Where can I find %key?");
    let com = x.expand(&opening).replace("%n", &name);
    x.expand(&q).replace("%1com", &com).replace("%key", &b.name)
}

/// townTalk.js `answerText(building)`: whereIsAnswer's record, each `%hnt`/`%hnt2` its own buildingHint roll (a
/// direction, 7333, or the map's mark, 7332, which discovers the building); counts the question.
pub fn answer_text(
    t: &mut TownTalk,
    x: &mut dyn TalkText,
    player_pos: [f64; 3],
    personality: f64,
    npc_seed: u32,
    tier: u8,
    b: &Building,
) -> String {
    let a = where_is_answer(player_pos, b.building_key, b.position, personality, npc_seed, 0, Some(tier));
    let raw = a.text_id.map_or_else(|| "%hnt".to_string(), |id| x.variant(id, "%hnt"));
    let mut out = String::new();
    let mut rest = raw.as_str();
    while let Some(i) = rest.find("%hnt") {
        out.push_str(&rest[..i]);
        let tail = &rest[i + 4..];
        rest = tail.strip_prefix('2').unwrap_or(tail);
        let (reveal, id) = building_hint(x.roll(), !x.letters_on_map(b.building_key));
        let fallback = if reveal { "... Let me just mark %loc here on your map" } else { "%di of here" };
        out.push_str(&x.variant(id, fallback).replace("%loc", &b.name).replace("%di", a.direction));
        if reveal {
            x.discover(b);
        }
    }
    out.push_str(rest);
    t.questions_asked += 1;
    x.expand(&out).replace("%key", &b.name)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Plain(Vec<f64>, u32);
    impl TalkText for Plain {
        fn variant(&mut self, _id: i64, fallback: &str) -> String {
            fallback.into()
        }
        fn roll(&mut self) -> f64 {
            self.0.pop().unwrap_or(0.9)
        }
        fn discover(&mut self, _b: &Building) {
            self.1 += 1;
        }
    }

    fn inn() -> Building {
        Building { name: "The Inn".into(), building_type: 15, yard: None, building_key: 7, position: [100.0, 0.0, 0.0] }
    }

    #[test]
    fn question_names_a_stranger_on_a_cold_reaction() {
        let t = TownTalk::default();
        assert_eq!(
            question_text(&t, &mut Plain(vec![], 0), 0.0, "Ann", &inn()),
            "Hail to thee. Where can I find The Inn?"
        );
    }

    #[test]
    fn answer_rolls_the_hint_and_counts_the_question() {
        let mut t = TownTalk::default();
        let mut x = Plain(vec![0.1], 0);
        let s = answer_text(&mut t, &mut x, [0.0; 3], 50.0, 1, 1, &inn());
        assert_eq!((s.as_str(), x.1, t.questions_asked), ("... Let me just mark The Inn here on your map", 1, 1));
        let s = answer_text(&mut t, &mut Plain(vec![0.9], 0), [0.0; 3], 50.0, 1, 1, &inn());
        assert!(s.ends_with("of here"), "{s}");
    }
}
