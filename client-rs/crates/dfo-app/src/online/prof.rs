//! The gathering hosts' service side online (src/scenes/gatherHost.js with src/net/profBook.js): the harvest a host
//! asks goes to `accountProf.harvest` as the book's `send` builds it, and the answer is run through the book's own
//! `harvest` (its door answering with the service's reply), so the book's taken nodes, Stores and tracks move as the
//! JS's do.

use dfo_trades::professions::book::{BookLaws, Need, ProfBook, ProfHost, RecipeView, StorageThrew};
use serde_json::{json, Value};

/// The harvest's wire body (profBook.js `send` for a harvest carried by no bag): the request with the character and
/// the id the service keys it by.
pub fn harvest_body(req: &Value, character: &str, rid: &str) -> Value {
    let f = |k: &str| req.get(k).cloned().unwrap_or(Value::Null);
    let mut body = json!({
        "character": character, "node": f("node"), "kind": f("kind"), "climate": f("climate"),
        "region": f("region"), "act": f("act"), "at": f("at"), "rid": rid,
    });
    if req.get("jungle") == Some(&Value::Bool(true)) {
        body["jungle"] = Value::Bool(true);
    }
    if let Some(foe) = req.get("foe") {
        body["foe"] = foe.clone();
    }
    if let Some(w) = req.get("watch").filter(|w| w.is_string()) {
        body["watch"] = w.clone();
    }
    body
}

/// A fresh draw in [0, 1) for the ids a body's stamp and a cast mint (the JS's crypto fill and `Math.random`).
pub fn dice() -> f64 {
    use std::hash::{BuildHasher, Hasher};
    let mut h = std::collections::hash_map::RandomState::new().build_hasher();
    h.write_u128(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos()));
    (h.finish() >> 11) as f64 / (1u64 << 53) as f64
}

/// Harvests need no recipe law.
struct NoLaws;
impl BookLaws for NoLaws {
    fn recipe(&self, _id: &str) -> Option<RecipeView> {
        None
    }
    fn chain_plan(
        &self,
        _inputs: &[Need],
        _workable: &dyn Fn(&str) -> f64,
        _track: &dyn Fn(&str) -> Value,
        _room: &dyn Fn(&str) -> f64,
    ) -> Option<Vec<(String, f64)>> {
        None
    }
}

/// The book's host for one answered harvest: its door answers with the reply already heard, under the id it was sent.
struct Answered<'a> {
    now: f64,
    character: Option<String>,
    account: Option<String>,
    rid: String,
    reply: &'a Value,
}
impl ProfHost for Answered<'_> {
    fn now(&self) -> f64 {
        self.now
    }
    fn character(&self) -> Option<String> {
        self.character.clone()
    }
    fn account(&self) -> Option<String> {
        self.account.clone()
    }
    fn rid(&mut self) -> String {
        self.rid.clone()
    }
    fn sleep(&mut self, _ms: f64) {}
    fn random(&mut self) -> f64 {
        0.5
    }
    // shortcut: nothing is kept on this device, so a harvest the service did not answer is let go, not asked again
    // by the pump; keep them in the app's store when a reconnect should carry them.
    fn storage_get(&self, _key: &str) -> Result<Option<String>, StorageThrew> {
        Ok(None)
    }
    fn storage_set(&mut self, _key: &str, _text: &str) -> Result<(), StorageThrew> {
        Ok(())
    }
    fn door(&mut self, _method: &str, _args: Vec<Value>) -> Option<Value> {
        Some(self.reply.clone())
    }
    fn refusal_text(&self, error: Option<&str>) -> String {
        dfo_net::account::account_refusal_text(error.unwrap_or_default()).to_string()
    }
    fn laws(&self) -> &dyn BookLaws {
        &NoLaws
    }
}

/// The service's `reply` to harvest `req` sent as `rid`, kept by the book as its own harvest keeps it; what the
/// gathering host is told (`{ ok, data }` or the refusal).
pub fn heard_harvest(
    book: &mut ProfBook,
    who: (Option<String>, Option<String>),
    req: &Value,
    rid: &str,
    reply: &Value,
    now: f64,
) -> Value {
    let (account, character) = who;
    let mut h = Answered { now, character, account, rid: rid.to_string(), reply };
    book.harvest(&mut h, req)
}

/// A rejoin (the save entered again): a new book, as the JS page makes one each load (`createProfBook`), so the next
/// ground tick reads the state from the account service again and the harvests it kept stand taken. The asks in flight
/// keep their tickets, so a late answer still lands on its own ask.
pub fn rejoined(ground: &mut dfo_net::prof_ground::ProfGround, character: Option<String>) {
    ground.book = ProfBook::new(0.0);
    ground.character = character;
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_net::prof_ground::ProfGround;

    #[test]
    fn a_harvest_answered_is_taken_in_the_book() {
        let req = json!({ "node": "herb:1:2:3:0", "kind": "herb", "climate": 1, "region": 2, "act": {}, "at": 5,
            "material": "x", "jungle": false });
        let body = harvest_body(&req, "c1", "r1");
        assert_eq!(body["character"], "c1");
        assert!(body.get("material").is_none() && body.get("jungle").is_none());
        let mut book = ProfBook::new(0.0);
        let reply = json!({ "ok": true, "data": { "qty": 1, "track": { "profession": "herbalism", "rank": 3 } } });
        let r = heard_harvest(&mut book, (None, Some("c1".into())), &req, "r1", &reply, 1000.0);
        assert_eq!(r["ok"], true);
        assert!(book.taken("herb:1:2:3:0", "herb"));
        // a refusal leaves the node standing
        let mut book = ProfBook::new(0.0);
        let r =
            heard_harvest(&mut book, (None, Some("c1".into())), &req, "r2", &json!({ "ok": false, "error": "x" }), 0.0);
        assert_eq!(r["ok"], false);
        assert!(!book.taken("herb:1:2:3:0", "herb"));
    }

    #[test]
    fn a_rejoin_reads_the_book_again_and_the_harvest_stands_taken() {
        let state = json!({ "ok": true, "data": { "character": "c1", "tracks": [], "taken": ["herb:1:2:3:0|herbs"] } });
        let mut g = ProfGround::default();
        g.character = Some("c1".into());
        let [a] = g.take_asks(1000.0).try_into().unwrap();
        g.heard(a.id, &state, 1000.0);
        assert!(g.book.taken("herb:1:2:3:0", "herbs"));
        assert!(g.take_asks(2000.0).is_empty(), "a fresh read is not asked again");
        rejoined(&mut g, Some("c1".into()));
        assert!(!g.book.taken("herb:1:2:3:0", "herbs"), "the book is the service's word, not this device's");
        let [a] = g.take_asks(3000.0).try_into().unwrap();
        assert!(a.ask.path.contains("prof"), "{}", a.ask.path);
        g.heard(a.id, &state, 3000.0);
        assert!(g.book.taken("herb:1:2:3:0", "herbs"), "the harvest the service kept stands taken again");
    }
}
