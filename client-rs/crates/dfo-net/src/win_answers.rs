//! The window hosts' answers (pkg-winrows-netrows2): a window's press routed to the account service
//! ([`crate::intent::NetWorld::route_ui`]'s `UiRoute::Account`) waits here by its path, and the service's answer
//! (`call`'s `{ ok, data }`, heard through [`crate::intent::NetWorld::heard_account`]) is handed back to the press's
//! window as the JS's own `await host.ask(...)` reads it (src/scenes/*Host.js: each press awaits its answer).

use dfo_intent::UiAsk;
use serde_json::Value;

/// One answer: the press (window, verb, its arguments) and the service's reply.
#[derive(Clone, Debug, PartialEq)]
pub struct WinAnswer {
    pub screen: String,
    pub verb: String,
    pub args: Vec<String>,
    pub reply: Value,
}

/// The presses waiting on the service, and the answers landed since the last take.
#[derive(Debug, Default)]
pub struct WinAnswers {
    waiting: Vec<(String, UiAsk)>,
    landed: Vec<WinAnswer>,
}

// shortcut: at most this many presses wait (a press never answered is dropped oldest first); key by a request id
// when the door carries one.
const WAITING_MAX: usize = 64;

impl WinAnswers {
    /// A press sent to the service at `path`.
    pub fn sent(&mut self, path: &str, ask: &UiAsk) {
        if self.waiting.len() >= WAITING_MAX {
            self.waiting.remove(0);
        }
        self.waiting.push((path.to_string(), ask.clone()));
    }

    /// The service answered `path`: the oldest press waiting on it gets the reply. Whether one waited.
    pub fn heard(&mut self, path: &str, reply: &Value) -> bool {
        let Some(i) = self.waiting.iter().position(|(p, _)| p == path) else { return false };
        let (_, a) = self.waiting.remove(i);
        self.landed.push(WinAnswer { screen: a.screen, verb: a.verb, args: a.args, reply: reply.clone() });
        true
    }

    /// The answers landed since the last take, oldest first.
    pub fn take(&mut self) -> Vec<WinAnswer> {
        std::mem::take(&mut self.landed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn an_answer_goes_back_to_its_press() {
        let mut w = WinAnswers::default();
        let ask = UiAsk { screen: "mentor".into(), verb: "word".into(), args: vec!["a".into()] };
        w.sent("/v1/mentor", &ask);
        assert!(!w.heard("/v1/other", &json!({})));
        assert!(w.heard("/v1/mentor", &json!({ "ok": true })));
        let got = w.take();
        assert_eq!(got.len(), 1);
        assert_eq!((got[0].screen.as_str(), got[0].verb.as_str()), ("mentor", "word"));
        assert!(w.take().is_empty() && !w.heard("/v1/mentor", &json!({})));
    }

    // pkg-winrows-netrows3: the town registry's strike and audit (src/scenes/townEconHost.js command) come back to the
    // town window as its answer rows
    #[test]
    fn town_strike_and_audit_answers_reach_the_town_window() {
        use crate::intent::NetWorld;
        use crate::ui::UiRoute;
        let mut w = NetWorld::new();
        for (verb, args, path) in
            [("strike", vec!["7"], "/v1/towns/strike"), ("audit", vec!["3", "0"], "/v1/towns/audit")]
        {
            let ask =
                UiAsk { screen: "town".into(), verb: verb.into(), args: args.iter().map(|s| s.to_string()).collect() };
            let UiRoute::Account(a) = w.route_ui(&ask, &[]) else { panic!("{verb} not routed") };
            assert_eq!(a.path, path);
            assert!(w.heard_account(&a, &json!({ "ok": true, "data": { "v": verb } })));
            let got = w.answers.take();
            assert_eq!(got.len(), 1);
            assert_eq!((got[0].screen.as_str(), got[0].verb.as_str()), ("town", verb));
            assert_eq!(got[0].reply["data"]["v"], json!(verb));
        }
    }
}
