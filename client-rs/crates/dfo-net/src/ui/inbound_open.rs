//! The open package's inbound rows: what the player-facing windows the F key and the peer menu open (the social menu,
//! src/ui/socialMenu.js; the profile card, src/ui/profileWindow.js) read from the relay's frames the session already
//! hears, and the presses on them that leave the client.
//!
//! INSPECT1 (src/scenes/world.js `inspectPeer`, `online.onCard`): the card stands at once from what the room knows (the
//! name a chat line said) and asks the peer for their card; an answer from the peer asked fills it.

use std::collections::HashMap;

use dfo_intent::UiAsk;
use dfo_ui_desk::profile::{ProfileState, ProfileView};
use serde_json::{json, Value};

use super::UiRoute;
use crate::relay::Event;

/// The names the room said and the profile asked for.
#[derive(Debug, Default)]
pub struct OpenBook {
    /// A peer's name, by relay id, from the chat lines heard (`peerName`).
    names: HashMap<String, String>,
    /// The profile being asked for, and its card once answered (`_profileAsk`, `onCard`'s `d.card`).
    asked: Option<(String, Option<Value>)>,
}

impl OpenBook {
    /// One relay event: a chat line names its speaker; a card answers the profile asked for.
    pub fn heard(&mut self, ev: &Event) {
        match ev {
            Event::Chat(line) => {
                let id = line.get("id").and_then(Value::as_str);
                let name = line.get("name").and_then(Value::as_str).filter(|n| !n.is_empty());
                if let (Some(id), Some(name)) = (id, name) {
                    self.names.insert(id.to_string(), name.to_string());
                }
            }
            // world.js online.onCard: `if (!d?.card || _profileAsk?.peerId !== id) return;`
            Event::Feature { on: "onCard", args } => {
                let id = args.first().and_then(Value::as_str);
                let card = args.get(1).and_then(|d| d.get("card")).filter(|c| c.is_object());
                if let (Some(id), Some(card), Some((want, got))) = (id, card, self.asked.as_mut()) {
                    if want == id {
                        *got = Some(card.clone());
                    }
                }
            }
            _ => {}
        }
    }

    /// A peer's name as the room said it, else the JS's fallback (`peerName(id) ?? 'another player'`).
    pub fn name_of(&self, peer: &str) -> String {
        self.names.get(peer).cloned().unwrap_or_else(|| "another player".into())
    }

    /// The presses of the peer menu and the profile card. None: not this package's screen.
    pub fn route(&mut self, ask: &UiAsk) -> Option<UiRoute> {
        let peer = ask.args.first().cloned().unwrap_or_default();
        Some(match (ask.screen.as_str(), ask.verb.as_str()) {
            // world.js inspectPeer: the card asked of the peer (`online.sendCard({ to, ask: true })`)
            ("peermenu", "profile.inspect") if !peer.is_empty() => {
                self.asked = Some((peer.clone(), None));
                UiRoute::RelaySend { send: "send_directed", arg: json!(["card", { "to": peer, "ask": true }]) }
            }
            ("profile", "Close") => {
                self.asked = None;
                UiRoute::Window
            }
            _ => return None,
        })
    }

    /// The profile card asked for, as profileWindow.js `profileView` builds it (the name, the card's level, race,
    /// class, attributes and vitals once it answered).
    pub fn profile(&self) -> Option<(String, ProfileView)> {
        let (peer, card) = self.asked.as_ref()?;
        let name = self.name_of(peer);
        let mut v = ProfileView { name: name.clone(), ..ProfileView::default() };
        v.state = if card.is_some() { ProfileState::Answered } else { ProfileState::Asking };
        if let Some(c) = card {
            let worn = c.get("look");
            let s = |k: &str| worn.and_then(|w| w.get(k)).and_then(Value::as_str).map(str::to_string);
            let level = c.get("level").and_then(Value::as_i64).map(|l| format!("Level {l}"));
            v.line = [level, s("race"), s("class")].into_iter().flatten().collect::<Vec<_>>().join(" ");
            let n = |k: &str, i: usize| c.get(k).and_then(|a| a.get(i)).and_then(Value::as_i64).unwrap_or(0);
            v.attrs = c.get("attrs").filter(|a| a.is_array()).map(|_| std::array::from_fn(|i| n("attrs", i)));
            v.vitals = std::array::from_fn(|i| n("vitals", i));
        }
        Some((peer.clone(), v))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_inspect_asks_the_card_and_its_answer_fills_the_profile() {
        let mut b = OpenBook::default();
        b.heard(&Event::Chat(json!({"id": "p1", "name": "Traveller", "text": "hi"})));
        let ask = UiAsk { screen: "peermenu".into(), verb: "profile.inspect".into(), args: vec!["p1".into()] };
        assert!(matches!(b.route(&ask), Some(UiRoute::RelaySend { send: "send_directed", .. })));
        assert_eq!(b.profile().unwrap().1.state, ProfileState::Asking);
        // another's answer is not drawn
        b.heard(&Event::Feature { on: "onCard", args: vec![json!("p2"), json!({"card": {"level": 3}})] });
        assert_eq!(b.profile().unwrap().1.state, ProfileState::Asking);
        let card = json!({"card": {"level": 12, "look": {"race": "Breton", "class": "Mage"}, "attrs": [1,2,3,4,5,6,7,8], "vitals": [9,10,11]}});
        b.heard(&Event::Feature { on: "onCard", args: vec![json!("p1"), card] });
        let (peer, v) = b.profile().unwrap();
        assert_eq!((peer.as_str(), v.name.as_str(), v.line.as_str()), ("p1", "Traveller", "Level 12 Breton Mage"));
        assert_eq!((v.attrs, v.vitals), (Some([1, 2, 3, 4, 5, 6, 7, 8]), [9, 10, 11]));
    }
}
