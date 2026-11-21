//! The relay words the DFO window hosts read that no other book keeps (pkg-winrows-netrows): the park yeets
//! (src/scenes/world.js `online.onParkYeet`, the relay's `parkYeet` frame past `validParkYeet`).

use serde_json::Value;

/// The window hosts' relay words, taken once a frame.
#[derive(Debug, Default)]
pub struct WinFeed {
    yeets: Vec<Value>,
    travellers: Vec<Value>,
}

impl WinFeed {
    /// A relay feature heard: true when this book kept it.
    pub fn heard(&mut self, on: &str, args: &[Value]) -> bool {
        match on {
            // onParkYeet(room, { k, at, from, to }): the relay already passed it through validParkYeet
            "onParkYeet" => match args.get(1) {
                Some(y) if y.is_object() => {
                    self.yeets.push(y.clone());
                    true
                }
                _ => false,
            },
            // onTraveller(frame): a region room's traveller frame past validTravellerFrame, never mine
            // (src/scenes/regionChaseHost.js `hear`)
            "onTraveller" => match args.first() {
                Some(f) if f.get("id").and_then(Value::as_str).is_some() => {
                    self.travellers.push(f.clone());
                    true
                }
                _ => false,
            },
            _ => false,
        }
    }

    /// The traveller frames heard since the last take, oldest first.
    pub fn take_travellers(&mut self) -> Vec<Value> {
        std::mem::take(&mut self.travellers)
    }

    /// The park yeets heard since the last take, oldest first.
    pub fn take_park_yeets(&mut self) -> Vec<Value> {
        std::mem::take(&mut self.yeets)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn park_yeets_are_kept_then_taken() {
        let mut w = WinFeed::default();
        assert!(w.heard("onParkYeet", &[json!("cell:1"), json!({ "k": "a", "at": 1 })]));
        assert!(!w.heard("onParkYeet", &[json!("cell:1"), json!(3)]));
        assert!(!w.heard("onOther", &[]));
        assert_eq!(w.take_park_yeets(), vec![json!({ "k": "a", "at": 1 })]);
        assert!(w.take_park_yeets().is_empty());
        assert!(w.heard("onTraveller", &[json!({ "id": "p" })]));
        assert!(!w.heard("onTraveller", &[json!({})]));
        assert_eq!(w.take_travellers().len(), 1);
    }
}
