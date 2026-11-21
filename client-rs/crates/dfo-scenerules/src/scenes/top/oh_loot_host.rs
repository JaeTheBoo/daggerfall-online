//! The abyss's loot upgrade (`src/scenes/ohLootHost.js`): a pile or a corpse rolled in the dungeon while the abyss asks for it
//! takes dfo-loot `upgrade_abyss_loot` (the game server's rolls take it too).

/// `ohUpgrade`'s gate: only a dungeon's roll, and only while the abyss says to upgrade (asked only then).
/// CLIENT-DECIDES: the client upgrades its own pile and corpse rolls; the server must roll the abyss's upgrade.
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
}
