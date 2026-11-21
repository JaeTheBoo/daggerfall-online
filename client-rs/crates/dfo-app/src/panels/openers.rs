//! The one opener table: for each DFO window, the key, menu row, Notice tab, press or world word that opens it in the
//! JS. The key map ([`key_opener`]) reads it; the other kinds name where the opening press comes from, so a host
//! that draws the row opens the window by [`super::Panels::open`]. A window with no row here opens on its door word
//! alone (`set_door`, [`super::Panels::watch`]).

use super::PanelId;

/// How a window opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Opener {
    /// A bound action's key (src/systems/inputActions.js names), while nothing is up.
    Key(&'static str),
    /// A row of the pause menu (classic pauseWindow.js, Enhanced enhancedMenu.js `SECTIONS_PAUSE`).
    Menu(&'static str),
    /// A tab of the Notice board (src/ui/noticeWindow.js `notice-tabs`).
    NoticeTab(&'static str),
    /// A press on another window: that window's screen and its verb.
    Press(&'static str, &'static str),
    /// The world's own word: a box it asks, a wait it starts.
    World(&'static str),
}

use Opener::*;

/// Every opener, in the order the key map tries them, with the JS that opens it.
pub const OPENERS: &[(PanelId, Opener, &str)] = &[
    (PanelId::Chat, Key("ActivateCursor"), "chatPanel.js open"),
    // world.js socialPick: F on a player in front opens the social menu, else the social panel (Panels::open)
    (PanelId::PeerMenu, Key("SocialInteract"), "world.js:socialPick socialMenu.show"),
    (PanelId::Social, Key("SocialInteract"), "socialPanel.js toggle"),
    (PanelId::Professions, Key("Professions"), "professions/professionsWindow.js"),
    (PanelId::QuickDial, Key("QuickDial"), "pixelDial.js openPixelDial"),
    // world.js keydown: `if (act === 'Rest') hudCtx.toggleRest()` - the rest window, not a bare rest
    (PanelId::Rest, Key("Rest"), "world.js:toggleRest restDoor.js createRestWindow"),
    (PanelId::Transport, Key("Transport"), "transportWindow.js"),
    (PanelId::MagicItem, Key("UseMagicItem"), "useMagicItemWindow.js createUseMagicItemWindow"),
    (PanelId::Rest, Menu("Rest"), "world.js openRest (the Enhanced menu's camp row)"),
    (PanelId::Save, Menu("Save Game"), "pauseWindow.js openSave"),
    (PanelId::Tutorials, Menu("Tutorials"), "enhancedMenu.js SECTIONS_PAUSE drawTutorialsPane"),
    (PanelId::Overhauls, Menu("Overhauls"), "enhancedMenu.js SECTIONS_PAUSE"),
    (PanelId::Market, NoticeTab("market"), "noticeWindow.js tabs"),
    (PanelId::Seat, NoticeTab("seat"), "noticeWindow.js:823 seatTab.open"),
    (PanelId::Notice, Press("townpanel", "Notice"), "world.js openNoticeBoard noticeDoor.js"),
    (
        PanelId::Notice,
        NoticeTab("work"),
        "noticeWindow.js tabs: Work is the board's own tab (its writs read at the open)",
    ),
    (PanelId::Bounty, Press("townpanel", "Bounty"), "bountyHost.js openBoardWindow bountyDoor.js createBountyOverlay"),
    (PanelId::EgStart, World("/breach"), "egClient.js command askStart (OpenBook::route sets the door)"),
    (PanelId::EgBoard, World("/breach board"), "egClient.js command board, egBoardWindow.js createEgBoardDoor"),
    // the Broker's press on her at the omen's cage site (hosts/broker_trade.rs) asks `broker Open`, which dfo-net
    // turns into `open.want_door(Some("broker"))` // pkg-panels-trade
    (PanelId::Broker, World("the Broker's post"), "world.js openBroker brokerDoor.js createBrokerOverlay"),
    (PanelId::Profile, Press("peermenu", "profile.inspect"), "world.js inspectPeer"),
    (PanelId::SpellMaker, Press("shop", "Service"), "guildServices.js guildServiceSpellMaker createSpellMakerWindow"),
    (PanelId::PackPick, Press("market", "List"), "marketTab.js listForm packPicker.js packPickerNode"),
    (PanelId::IconPicker, Press("spellbook", "Icon"), "spellbookWindow.js _openIconPicker"),
    (PanelId::PvpMenu, Press("hotbar", "PvpSet"), "pvpSpellMenu.js openMenu"),
    (PanelId::Decor, Press("decor", "Open"), "decorTool.js createDecorButton onPress (own house only)"),
    (PanelId::Wyrd, Press("wyrd", "Open"), "witchesHost.js shop (a Wyrd Sister pressed at a tavern door)"),
    (PanelId::Wardrobe, Press("shop", "Wardrobe"), "wardrobeCounter.js wardrobeDoor.js createWardrobeOverlay"),
    (PanelId::Bank, Press("bankledger", "BuyShip"), "bankWindow.js BankPurchasePopup (ships)"),
    (PanelId::Bank, Press("bankledger", "BuyHouse"), "bankWindow.js BankPurchasePopup (houses)"),
    (PanelId::Growth, Menu("Growth"), "enhancedMenu.js PAUSE_TABS growth (open_doors pause PauseTab)"),
    (PanelId::Stable, Menu("Holdings"), "enhancedMenu.js PAUSE_TABS holdings, holdingsSections stable"),
    (PanelId::Revenants, Menu("Holdings"), "enhancedMenu.js holdingsSections revenants (REVENANT-PAGE)"),
    (PanelId::Collections, Menu("Holdings"), "enhancedMenu.js holdingsSections collections"),
    (PanelId::Family, Menu("Family"), "enhancedMenu.js PAUSE_TABS family, FAMILY_PAGE_SECTIONS"),
    (PanelId::Questlines, Menu("Quests"), "enhancedMenu.js Quests tab, qlJournal.js offerWaitingWords"),
    (PanelId::Firmament, Press("growth", "OpenFirmament"), "growthTab.js openFirmament"),
    (PanelId::ItemMaker, Press("shop", "Service"), "guildServiceFlow.js MakeMagicItems guildServiceItemMaker"),
    (PanelId::Reforge, Press("shop", "Reforge"), "shopRows.js reforge row, reforgeWindow.js"),
    (PanelId::Lift, Press("shop", "Lift"), "shopRows.js Lift Curse row, reforgeWindow.js lift"),
    (PanelId::PvpMenu, Press("spellbook", "SecondSet"), "enhancedSpellbook.js openHotbarSecondSet"),
    (PanelId::Wait, World("raise time"), "foragingWait.js add (the quest's raised time online)"),
    (PanelId::AskBox, World("ask"), "yesNoBox.js, staffMessageBox.js: the world's question"),
    (PanelId::Wait, World("forage"), "foragingWait.js new WaitWindow"),
];

/// The openers of `id`.
// shortcut: the pause menus (enh.rs, screens) and the Notice tabs (social.rs) are other packages' files and open
// by their own match; upgrade by reading this table there.
#[allow(dead_code)]
pub fn openers_of(id: PanelId) -> impl Iterator<Item = Opener> {
    OPENERS.iter().filter(move |(p, _, _)| *p == id).map(|(_, o, _)| *o)
}

/// The window a bound key opens, by the table (the first row whose action is held).
pub fn key_opener(actions: &[&str]) -> Option<PanelId> {
    OPENERS.iter().find_map(|(p, o, _)| matches!(o, Key(a) if actions.contains(a)).then_some(*p))
}

/// The windows a menu row opens, in the table's order (the pause tabs read it: open_doors' `pause PauseTab`).
pub fn menu_openers(row: &str) -> impl Iterator<Item = PanelId> + '_ {
    OPENERS.iter().filter_map(move |(p, o, _)| matches!(o, Menu(r) if *r == row).then_some(*p))
}

/// The window a menu row opens (the first).
// shortcut: the classic pause menu (screens) opens by its own match; upgrade by reading this table there.
#[cfg(test)]
pub fn menu_opener(row: &str) -> Option<PanelId> {
    menu_openers(row).next()
}

/// The window a Notice tab opens.
// shortcut: the pause menus (enh.rs, screens) and the Notice tabs (social.rs) are other packages' files and open
// by their own match; upgrade by reading this table there.
#[allow(dead_code)]
pub fn tab_opener(tab: &str) -> Option<PanelId> {
    OPENERS.iter().find_map(|(p, o, _)| matches!(o, NoticeTab(t) if *t == tab).then_some(*p))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_opens_each_window_as_the_js_does() {
        assert_eq!(key_opener(&["Rest"]), Some(PanelId::Rest));
        assert_eq!(key_opener(&["SocialInteract"]), Some(PanelId::PeerMenu));
        assert_eq!(menu_opener("Tutorials"), Some(PanelId::Tutorials));
        assert_eq!(menu_opener("Save Game"), Some(PanelId::Save));
        assert_eq!(tab_opener("seat"), Some(PanelId::Seat));
        assert_eq!(key_opener(&["MoveForwards"]), None);
        assert!(openers_of(PanelId::Rest).count() == 2);
    }
}
