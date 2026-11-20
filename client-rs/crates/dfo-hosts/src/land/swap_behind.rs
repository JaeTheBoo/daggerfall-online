//! A pixel built again behind its standing view (src/scenes/swapBehind.js): the old view stays drawn while the new build
//! lays its buckets under a behind key, then the two swap in one step, so a rebuild never pops a hole in the city.
//! The host does the tearing down, the collider's holds and the queue; this keeps who is owed what and says which.

use std::collections::HashMap;

/// The suffix of a build's own key while it builds behind its pixel's standing view.
pub const BEHIND: &str = "#b";

/// A pixel's key ("x,y") and its behind key.
pub fn pixel_key(px: i32, py: i32) -> String {
    format!("{px},{py}")
}
pub fn behind_key_of(key: &str) -> String {
    format!("{key}{BEHIND}")
}

/// swapBehindOff: `?swapbehind=off` builds every rebuild torn down first, as it was.
pub fn swap_behind_off(search: &str) -> bool {
    search.split(['?', '&']).any(|p| p == "swapbehind=off" || p.starts_with("swapbehind=off"))
}

/// What a mark asks the host to do with the standing pixel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    /// Nothing stands, or the switch is off: tear it down as ever.
    TearDown,
    /// Take the rebuild's carry now; the view stands until the build publishes.
    TakeCarry,
    /// Already owed: nothing now (marked again if its build is under way).
    Owed,
}

#[derive(Clone, Copy, Debug, Default)]
struct Owe {
    started: bool,
    again: bool,
}

/// The pixels owed a build behind their view.
#[derive(Default)]
pub struct SwapBehind {
    owed: HashMap<String, Owe>,
    /// Every publish so far.
    pub swaps: u64,
    /// The kill switch.
    pub off: bool,
}

impl SwapBehind {
    /// stands: would a rebuild of `key` build behind a view that stands.
    pub fn stands(&self, built: bool) -> bool {
        !self.off && built
    }

    /// mark: a rebuild of `key`, `built` whether it stands.
    pub fn mark(&mut self, key: &str, built: bool) -> Mark {
        if !self.stands(built) {
            return Mark::TearDown;
        }
        if let Some(o) = self.owed.get_mut(key) {
            if o.started {
                o.again = true;
            }
            return Mark::Owed;
        }
        self.owed.insert(key.to_string(), Owe::default());
        Mark::TakeCarry
    }

    pub fn owes(&self, key: &str) -> bool {
        self.owed.contains_key(key)
    }

    pub fn owed(&self) -> usize {
        self.owed.len()
    }

    /// keyFor: the key a build lays its own under: the pixel's, or the behind key (the host holds its buckets).
    pub fn key_for(&mut self, key: &str, built: bool) -> String {
        let Some(o) = self.owed.get_mut(key) else { return key.to_string() };
        if !o.started && !built {
            self.owed.remove(key);
            return key.to_string();
        }
        o.started = true;
        behind_key_of(key)
    }

    /// publish: the new entry stands for `key`, built under `rkey`. Answers whether it was behind (the host takes the
    /// old view down, wakes the new one's buckets under the pixel's key and moves its doors) and whether it was marked
    /// again meanwhile (the host marks it and queues it at the head).
    pub fn publish(&mut self, key: &str, rkey: &str) -> (bool, bool) {
        self.swaps += 1;
        if rkey == key {
            return (false, false);
        }
        let again = self.owed.remove(key).is_some_and(|o| o.again);
        (true, again)
    }

    /// failed: a build that failed behind its view: the behind key whose held buckets the host lets go, or None.
    pub fn failed(&mut self, key: &str) -> Option<String> {
        if !self.owed.get(key).is_some_and(|o| o.started) {
            return None;
        }
        self.owed.remove(key);
        Some(behind_key_of(key))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn owes_builds_behind_and_swaps() {
        let mut s = SwapBehind::default();
        let k = pixel_key(3, -4);
        assert_eq!(k, "3,-4");
        assert_eq!(s.mark(&k, false), Mark::TearDown);
        assert_eq!(s.mark(&k, true), Mark::TakeCarry);
        assert_eq!(s.mark(&k, true), Mark::Owed);
        let r = s.key_for(&k, true);
        assert_eq!(r, "3,-4#b");
        assert_eq!(s.mark(&k, true), Mark::Owed);
        assert_eq!(s.publish(&k, &r), (true, true));
        assert!(!s.owes(&k));
        assert_eq!(s.publish("1,1", "1,1"), (false, false));
        assert_eq!(s.swaps, 2);
        // a view let go before its build started builds as ever
        s.mark("2,2", true);
        assert_eq!(s.key_for("2,2", false), "2,2");
        s.mark("5,5", true);
        s.key_for("5,5", true);
        assert_eq!(s.failed("5,5").as_deref(), Some("5,5#b"));
        assert_eq!(s.failed("5,5"), None);
        s.off = true;
        assert_eq!(s.mark("6,6", true), Mark::TearDown);
        assert!(swap_behind_off("?a=1&swapbehind=off"));
        assert!(!swap_behind_off("?swapbehind=on"));
    }
}
