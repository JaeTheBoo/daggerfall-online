//! Whether a window over the dungeon holds its world (src/scenes/windowWorld.js windowHoldsDungeon). Daggerfall Unity
//! pauses the game under a PauseWhileOpen window (UserInterfaceManager.PushWindow -> GameManager.PauseGame). Offline
//! this client does the same in a dungeon. Online the world's clock is nobody's to stop and a room's foes are one
//! simulation, so a window holds no dungeon while I live under it: only my own input waits. The death screen holds
//! it in both. A departure from DFU's PauseGame, online alone.

/// Does a window hold the dungeon's frame: `up` a window open over it, `alive` me alive under it, `shared` the world's
/// shared clock on (online)?
pub fn window_holds_dungeon(up: bool, alive: bool, shared: bool) -> bool {
    up && !(shared && alive)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offline_a_window_holds_online_only_over_the_dead() {
        assert!(window_holds_dungeon(true, true, false), "offline: DFU's pause");
        assert!(!window_holds_dungeon(true, true, true), "online: the world runs on");
        assert!(window_holds_dungeon(true, false, true), "the death screen holds it");
        assert!(!window_holds_dungeon(false, false, false), "no window, no hold");
    }
}
