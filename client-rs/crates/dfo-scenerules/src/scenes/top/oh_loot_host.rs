//! The abyss's loot upgrade (`src/scenes/ohLootHost.js`): a pile or a corpse rolled in the dungeon while the abyss asks for it
//! takes dfo-loot `upgrade_abyss_loot` (the game server's rolls take it too).

/// `ohUpgrade`'s gate: only a dungeon's roll, and only while the abyss says to upgrade (asked only then).
///
/// Online the game server rolls every dungeon pile and body and applies the abyss's upgrade itself; the client sends
/// its loot intents (the corpse window's takes, hosts::windows::corpse) and shows the pieces the server's list holds.
/// No client path calls this gate to change a roll: it stays as the JS rule's record, for the server-side port only.
pub fn oh_upgrade_due(where_: Option<&str>, should_upgrade: impl FnOnce() -> bool) -> bool {
    where_ == Some("dungeon") && should_upgrade()
}

#[cfg(test)]
mod tests {
    #[test]
    fn only_a_dungeon_asks() {
        let mut asked = false;
        assert!(!super::oh_upgrade_due(Some("wild"), || {
            asked = true;
            true
        }));
        assert!(!asked);
        assert!(super::oh_upgrade_due(Some("dungeon"), || true));
        assert!(!super::oh_upgrade_due(None, || true));
    }

    #[test]
    fn no_client_crate_calls_the_gate() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../dfo-app/src");
        let mut stack = vec![std::path::PathBuf::from(root)];
        while let Some(d) = stack.pop() {
            for e in std::fs::read_dir(&d).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() {
                    stack.push(p);
                } else if p.extension().is_some_and(|x| x == "rs") {
                    let s = std::fs::read_to_string(&p).unwrap();
                    assert!(!s.contains(concat!("oh_upgrade", "_due(")), "{} decides the abyss's upgrade", p.display());
                }
            }
        }
    }
}
