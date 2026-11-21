//! The online talk's legacy rows (src/scenes/legacyHost.js `topicRows`): a Living World resident's courtship topics
//! and deeds laid as the talk's last options, and a pick of one sent as the legacy host's Topic press, whose answer
//! (answerTopic, answerDeed) is said in the HUD.

use dfo_intent::{Intent, Talk, UiAsk};

use super::legacy::{LegacyHost, SCREEN};
use crate::hosts::interior::people::Met;

/// `topicRows(res, ctx)` laid on the person met, when they carry a resident.
// shortcut: regard 0 and the deeds off (the Living World's regards are not on the client); feed them when the
// regards reach the frame.
pub fn lay(mut m: Met, legacy: &LegacyHost) -> Met {
    if let Some(res) = &m.resident {
        m.topics = legacy.topic_rows(res, 0.0, false).into_iter().map(|r| (r.topic, r.label)).collect();
    }
    m
}

// pkg-winrows-towntalk3
/// `topicRows(res, ctx)` with the resident's real regard (regardClock.js characterRelations) and the deeds on while
/// the save keeps the regards; None keeps `lay`'s regard 0 and the deeds off.
pub fn lay_regard(mut m: Met, legacy: &LegacyHost, regard: Option<f64>) -> Met {
    if let (Some(res), Some(r)) = (&m.resident, regard) {
        m.topics = legacy.topic_rows(res, r, true).into_iter().map(|r| (r.topic, r.label)).collect();
    }
    m
}
// pkg-winrows-towntalk3 end

/// A `TalkPick` of one of the talk's legacy rows becomes ("legacy", "Topic", [topic, res, taste, ctx]); the rest pass.
pub fn route(intents: Vec<Intent>, talk: Option<&Talk>) -> Vec<Intent> {
    route_toned(intents, talk, &dfo_rulestalk::TownTalk::default(), None)
}

// pkg-winrows-towntalk
/// The Personality and Etiquette the legacy ctx carries (live values off the sheet).
fn sheet_of(p: Option<&dfo_intent::Player>) -> (f64, f64) {
    let per = p.map_or(50.0, |p| f64::from(p.stats[5].0));
    let eti = p.and_then(|p| p.skills.iter().find(|s| s.name == "Etiquette")).map_or(0.0, |s| f64::from(s.value));
    (per, eti)
}

/// `route` with the talk's tone (townTalk.js openTalkWindow `answer(row)`): a legacy row's press carries the tone's
/// taste and topicRows' ctx (dfo_rulestalk::answer_pick).
/// With no regard heard and no town known: regard 0 and an empty town name.
pub fn route_toned(
    intents: Vec<Intent>,
    talk: Option<&Talk>,
    tt: &dfo_rulestalk::TownTalk,
    player: Option<&dfo_intent::Player>,
) -> Vec<Intent> {
    route_ctx(intents, talk, tt, player, 0.0, "")
}

// pkg-winrows-talkctx
/// `route_toned` with topicRows' whole ctx: the resident's regard (residentRegard) and the town's name.
pub fn route_ctx(
    intents: Vec<Intent>,
    talk: Option<&Talk>,
    tt: &dfo_rulestalk::TownTalk,
    player: Option<&dfo_intent::Player>,
    regard: f64,
    town: &str,
) -> Vec<Intent> {
    let (per, eti) = sheet_of(player);
    let Some(t) = talk.filter(|t| t.resident.is_some() && !t.topics.is_empty()) else { return intents };
    let first = t.options.len().saturating_sub(t.topics.len());
    intents
        .into_iter()
        .map(|i| match i {
            Intent::TalkPick(n) if (n as usize) >= first && (n as usize) < t.options.len() => {
                let res = t.resident.clone().unwrap_or_default();
                let topic = t.topics[n as usize - first].clone();
                let taste = tt.taste(0);
                let ctx = dfo_rulestalk::legacy_ctx(regard, per, eti, town);
                Intent::Ui(UiAsk {
                    screen: SCREEN.into(),
                    verb: "Topic".into(),
                    args: vec![topic, res, taste.to_string(), ctx.to_string()],
                })
            }
            i => i,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_legacy_row_picked_is_the_topic_press() {
        let t = Talk {
            lines: vec!["Hail.".into()],
            options: vec!["Courtship".into()],
            resident: Some(r#"{"id":"r1"}"#.into()),
            topics: vec!["courtship".into()],
        };
        let out = route(vec![Intent::TalkPick(0), Intent::Goodbye], Some(&t));
        let Intent::Ui(a) = &out[0] else { panic!("{out:?}") };
        assert_eq!((a.screen.as_str(), a.verb.as_str(), a.args[0].as_str()), ("legacy", "Topic", "courtship"));
        assert_eq!(out[1], Intent::Goodbye);
        assert_eq!(a.args[2], "0");
        assert!(a.args[3].contains("\"personality\":50"), "{}", a.args[3]);
    }

    #[test]
    fn a_blunt_tone_is_tasted() {
        let t = Talk {
            options: vec!["Courtship".into()],
            resident: Some("{}".into()),
            topics: vec!["courtship".into()],
            ..Talk::default()
        };
        let mut tt = dfo_rulestalk::TownTalk::default();
        tt.cycle_tone();
        let out = route_toned(vec![Intent::TalkPick(0)], Some(&t), &tt, None);
        let Intent::Ui(a) = &out[0] else { panic!() };
        assert_eq!(a.args[2], "1");
    }

    #[test]
    fn a_talk_without_a_resident_passes() {
        let t = Talk { options: vec!["Rumors".into()], ..Talk::default() };
        assert_eq!(route(vec![Intent::TalkPick(0)], Some(&t)), vec![Intent::TalkPick(0)]);
    }
}
