//! The page stands back (`src/net/askRest.js`): one rule for the finds a service decides, the Battle Pass's and the
//! Witches' Festival's. The service's word that it is shut rests the page and is read again after the rest; a refusal
//! rests it as long as its cause lasts. A rest is the account's that asked: another signed in asks at once.

use serde_json::Value;

/// A brief rest (a find called closed, a rate, a read due that went unanswered) and a long one (the service shut for
/// the account, a seat or a hold refused), ms.
pub const ASK_REST_BRIEF_MS: f64 = 60_000.0;
pub const ASK_REST_LONG_MS: f64 = 600_000.0;

/// `utcDay(nowS)`: the UTC day a second falls in.
pub fn utc_day(now_s: f64) -> f64 {
    (now_s / 86_400.0).floor()
}

/// `createAskRest`'s state. Every call takes the shared clock and the account asking now.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AskRest {
    until: f64,
    of: Option<String>,
    shut: bool,
    reread: bool,
}

impl AskRest {
    fn rest(&mut self, at: f64, account: Option<&str>, why: bool) {
        self.until = at;
        self.of = account.map(str::to_string);
        self.shut = why;
    }
    /// Whether a rest stands now: no find is asked.
    pub fn resting(&self, now: f64, account: Option<&str>) -> bool {
        self.of.as_deref() == account && now < self.until
    }
    /// Whether the rest standing is the service's word that it is shut.
    pub fn shut(&self, now: f64, account: Option<&str>) -> bool {
        self.shut && self.resting(now, account)
    }
    /// Whether the state is read before the next find: a find was called closed, or `open` (the state's last word)
    /// is false.
    pub fn due(&self, open: Option<&Value>) -> bool {
        self.reread || open == Some(&Value::Bool(false))
    }
    /// A read answered, `open` its word.
    pub fn heard(&mut self, now: f64, account: Option<&str>, open: Option<&Value>) {
        self.reread = false;
        if open == Some(&Value::Bool(false)) {
            self.rest(now + ASK_REST_LONG_MS, account, true);
        } else if open == Some(&Value::Bool(true)) && self.shut {
            self.rest(0.0, account, false);
        }
    }
    /// A read due that went unanswered: a brief rest.
    pub fn unheard(&mut self, now: f64, account: Option<&str>) {
        self.rest(now + ASK_REST_BRIEF_MS, account, false);
    }
    /// A find refused, by its error.
    pub fn refused(&mut self, now: f64, account: Option<&str>, error: Option<&Value>) {
        match error.and_then(Value::as_str) {
            Some("capped") => self.rest((utc_day((now / 1000.0).floor()) + 1.0) * 86_400_000.0, account, false),
            Some("closed") => {
                self.rest(now + ASK_REST_BRIEF_MS, account, false);
                self.reread = true;
            }
            Some("rate" | "progress-play") => self.rest(now + ASK_REST_BRIEF_MS, account, false),
            Some("progress-seat" | "trade-held") => self.rest(now + ASK_REST_LONG_MS, account, false),
            _ => {}
        }
    }
    /// Bound anew: no rest, nothing to read again.
    pub fn reset(&mut self) {
        *self = AskRest::default();
    }
}
