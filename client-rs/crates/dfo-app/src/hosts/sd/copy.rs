//! Which party's Hour the Rift takes me to (src/scenes/superDungeon/sdCopy.js createSdCopy): the copy kept on the
//! device under its lane's key while its owner is me or still in my party, else the leader's; and the line said
//! stepping in. The choice and the line are dfo-scenerules'; the owner digests (instanceOwnerOf) and the relay's
//! `/sd/open` walk for a player in no party are the online driver's, which hands them in.

use std::collections::HashMap;

use dfo_scenerules::scenes::super_dungeon::{sd_copy_choice, sd_copy_key_of, sd_copy_line, SdCopy};
use serde_json::{json, Value};

use crate::store::Store;

/// The copies kept this run (the JS's `mem`), over the device's store.
#[derive(Default)]
pub struct CopyHost {
    mem: HashMap<String, Value>,
}

impl CopyHost {
    /// The copy kept for slot `s`: this run's, else the store's.
    pub fn kept(&self, s: f64, store: &Store) -> Option<Value> {
        let k = sd_copy_key_of(s);
        self.mem.get(&k).cloned().or_else(|| serde_json::from_str(store.get(&k, "")).ok())
    }

    /// sdCopyChoice over the kept copy: `mine` my account, `leader` my party's, `members` their digests, `party` its id.
    pub fn choice(
        &self,
        s: f64,
        mine: &str,
        leader: Option<&str>,
        members: &[String],
        party: Option<&str>,
        store: &Store,
    ) -> SdCopy {
        sd_copy_choice(s, mine, leader, self.kept(s, store).as_ref(), members, party)
    }

    /// The copy gone into, kept (this run; `store` too when the caller holds it).
    pub fn keep(&mut self, s: f64, mine: &str, owner: &str, party: Option<&str>, store: Option<&mut Store>) {
        let k = sd_copy_key_of(s);
        let v = json!({ "s": s, "a": mine, "o": owner, "p": party });
        if let Some(store) = store {
            store.set(&k, v.to_string());
        }
        self.mem.insert(k, v);
    }

    /// sdCopyLine: the line on stepping into `owner`'s Hour with `n` players in it.
    pub fn line(owner: Option<&str>, n: f64) -> Option<String> {
        sd_copy_line(owner, n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kept_copy_holds_while_its_owner_is_a_member() {
        let mut c = CopyHost::default();
        let store = Store::default();
        let owner = "0123456789abcdef";
        c.keep(1.0, "me", owner, Some("p1"), None);
        let members = vec![owner.to_string()];
        assert_eq!(c.choice(1.0, "me", Some("lead"), &members, Some("p1"), &store), SdCopy::Owner(owner.into()));
        assert_eq!(c.choice(1.0, "me", Some("lead"), &[], Some("p1"), &store), SdCopy::Captain("lead".into()));
    }
}
