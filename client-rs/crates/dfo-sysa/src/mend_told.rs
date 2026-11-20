//! The pack watch's word that a piece was used up mending others (`src/systems/mendTold.js`).

use serde_json::Value;

/// The teller: the piece used and the pieces it mended.
pub type MendTeller = Box<dyn FnMut(&Value, &[Value])>;

/// The module's state: the teller, or none.
#[derive(Default)]
pub struct MendTold {
    tell: Option<MendTeller>,
}

impl MendTold {
    /// `setMendTeller(f)`.
    pub fn set(&mut self, f: Option<MendTeller>) {
        self.tell = f;
    }

    /// `mendTold(used, on)`: told to the teller, if there is one.
    pub fn told(&mut self, used: &Value, on: &[Value]) {
        if let Some(f) = self.tell.as_mut() {
            f(used, on);
        }
    }
}
