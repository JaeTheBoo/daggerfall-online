//! The Enhanced and Enhanced Plus skins of `src/ui/enhanced` and `src/ui/plus`: the skin choice (`skin`), the
//! colours (`tones`), the stone-and-brass kit (`kit`), the frame-built screen (`sheet`), and the screens in four
//! groups: `play` (HUD, hotbar, notices, the journey bars), `menu` (the pause menu and its panes, account, season),
//! `goods` (inventory, sheet, spellbook, shops, trade) and `talk` (dialogs, talk, pickers, level-up, rest, death,
//! chargen, book, chronicle, the pad).
//!
//! Drawing and input only. State comes in through each screen's trait; every action goes out as a request enum.
//! Nothing here decides an outcome, a price or a chance.

pub mod goods;
pub mod i18n;
pub mod kit;
pub mod menu;
pub mod play;
pub mod sheet;
pub mod skin;
pub mod talk;
pub mod tones;
pub mod webfont;
