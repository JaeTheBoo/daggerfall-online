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

/// A `TalkPick` of one of the talk's legacy rows becomes ("legacy", "Topic", [topic, res, taste, ctx]); the rest pass.
// shortcut: taste 0 and an empty ctx (townTalk.js's tone is not ported); pass them once the talk's tone is.
pub fn route(intents: Vec<Intent>, talk: Option<&Talk>) -> Vec<Intent> {
    let Some(t) = talk.filter(|t| t.resident.is_some() && !t.topics.is_empty()) else { return intents };
    let first = t.options.len().saturating_sub(t.topics.len());
    intents
        .into_iter()
        .map(|i| match i {
            Intent::TalkPick(n) if (n as usize) >= first && (n as usize) < t.options.len() => {
                let res = t.resident.clone().unwrap_or_default();
                Intent::Ui(UiAsk {
                    screen: SCREEN.into(),
                    verb: "Topic".into(),
                    args: vec![t.topics[n as usize - first].clone(), res, "0".into(), "{}".into()],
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
    }

    #[test]
    fn a_talk_without_a_resident_passes() {
        let t = Talk { options: vec!["Rumors".into()], ..Talk::default() };
        assert_eq!(route(vec![Intent::TalkPick(0)], Some(&t)), vec![Intent::TalkPick(0)]);
    }
}
