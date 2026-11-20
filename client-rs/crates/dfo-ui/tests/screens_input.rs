//! Presses and keys on the classic screens answer the intents the JS windows act on (no ARENA2 needed).
use dfo_ui::charsheet::{rects as sheet, CharSheet, CharSheetState, Rollout, SheetIntent, SkillRow};
use dfo_ui::hud::Art;
use dfo_ui::inventory::{rects as inv, InvIntent, InventoryState, InventoryWindow, ItemCell, Mode, Tab};
use dfo_ui::menu::{pause_rects as pr, PauseIntent, PauseState, PauseWindow, PAUSE_PANEL_Y};
use dfo_ui::TexId;

fn mid(r: [f64; 4]) -> (f64, f64) {
    (r[0] + r[2] / 2.0, r[1] + r[3] / 2.0)
}

struct Sheet(Option<Rollout>);

impl CharSheetState for Sheet {
    fn name(&self) -> String {
        "Mara".into()
    }
    fn race(&self) -> String {
        "Breton".into()
    }
    fn class_name(&self) -> String {
        "Mage".into()
    }
    fn level(&self) -> i32 {
        3
    }
    fn gold(&self) -> i64 {
        120
    }
    fn fatigue(&self) -> (i32, i32) {
        (80, 100)
    }
    fn health(&self) -> (i32, i32) {
        (30, 40)
    }
    fn encumbrance(&self) -> (i32, i32) {
        (12, 150)
    }
    fn stats(&self) -> [(i32, i32); 8] {
        [(50, 50); 8]
    }
    fn doll(&self) -> Option<TexId> {
        None
    }
    fn skills(&self, _page: usize) -> Vec<SkillRow> {
        vec![SkillRow { name: "Destruction".into(), value: 40, recently_increased: false, mastered: false }]
    }
    fn hand_to_hand(&self, _page: usize) -> Option<String> {
        None
    }
    fn skill_footer(&self, _page: usize) -> Vec<(char, String)> {
        vec![('M', "Master Skills: off  (M)".into()), ('W', "Martial paths  (W)".into())]
    }
    fn rollout(&self) -> Option<Rollout> {
        self.0.clone()
    }
}

#[test]
fn sheet_buttons_answer_their_intents() {
    let s = Sheet(None);
    let mut w = CharSheet::default();
    let at = |w: &mut CharSheet, r| {
        let (x, y) = mid(r);
        w.click(&s, x, y)
    };
    assert_eq!(at(&mut w, sheet::EXIT), SheetIntent::Exit);
    assert_eq!(at(&mut w, sheet::GOLD), SheetIntent::Gold);
    assert_eq!(at(&mut w, sheet::INVENTORY), SheetIntent::Inventory);
    assert_eq!(at(&mut w, sheet::HISTORY), SheetIntent::History);
    assert_eq!(at(&mut w, sheet::AFFILIATIONS), SheetIntent::Affiliations);
    assert_eq!(w.click(&s, 150.0, 6.0 + 24.0 * 3.0 + 5.0), SheetIntent::StatInfo(3));
    // a skill button opens its page; the page eats the next press, except its footer row
    assert_eq!(at(&mut w, sheet::SKILLS[2]), SheetIntent::Click);
    assert_eq!(w.page, 3);
    let mut q = Vec::new();
    let glyphs = vec![dfo_assets::fnt::FntGlyph { width: 4, data: vec![0; 32] }; 240];
    let fnt = dfo_assets::fnt::FntFile { fixed_width: 5, fixed_height: 7, glyphs };
    let font = dfo_ui::text::Font { fnt, tex: TexId(0) };
    let art = dfo_ui::charsheet::CharSheetArt { sheet: Art { tex: TexId(1), w: 320.0, h: 200.0 }, spinner: None };
    w.draw(&mut q, &art, &s, 960.0, 600.0, &font);
    // page 3: one row; plate at (8, min(100, 198 - h)), the footer row at y + 13 + 9
    // page 3: one row and two footer rows, h = 3 * 9 + 14; the plate at (8, min(100, 198 - h)), footers from y + 22
    let y = 100.0f64.min(198.0 - 41.0);
    assert_eq!(w.click(&s, 20.0, y + 23.0), SheetIntent::SkillFooter('M'));
    assert_eq!(w.click(&s, 20.0, y + 32.0), SheetIntent::SkillFooter('W'));
    assert_eq!(w.key(&s, "KeyM"), SheetIntent::SkillFooter('M'));
    assert_eq!(w.key(&s, "w"), SheetIntent::SkillFooter('W'));
    // no arcane row is offered: S does nothing and the page stays
    assert_eq!(w.key(&s, "KeyS"), SheetIntent::None);
    assert_eq!(w.page, 3);
    assert_eq!(w.click(&s, 300.0, 190.0), SheetIntent::None);
    assert_eq!(w.page, 0);
    assert_eq!(w.key(&s, "Digit4"), SheetIntent::None);
    assert_eq!(w.page, 4);
    assert_eq!(w.key(&s, "Escape"), SheetIntent::None);
    assert_eq!(w.page, 0);
    assert_eq!(w.key(&s, "Escape"), SheetIntent::Exit);
}

#[test]
fn rollout_takes_the_stat_rects_and_keys() {
    let s = Sheet(Some(Rollout { working: [50; 8], base: [50; 8], pool: 4, cursor: 2 }));
    let mut w = CharSheet::default();
    let sy = 6.0 + 24.0 * 2.0;
    assert_eq!(w.click(&s, 180.0, sy + 2.0), SheetIntent::RolloutPlus);
    assert_eq!(w.click(&s, 180.0, sy + 15.0), SheetIntent::RolloutMinus);
    assert_eq!(w.click(&s, 150.0, 6.0 + 24.0 * 5.0), SheetIntent::RolloutSelect(5));
    assert_eq!(w.key(&s, "ArrowUp"), SheetIntent::RolloutSelect(1));
    assert_eq!(w.key(&s, "ArrowDown"), SheetIntent::RolloutSelect(3));
    assert_eq!(w.key(&s, "NumpadAdd"), SheetIntent::RolloutPlus);
}

struct Bag;

impl InventoryState for Bag {
    fn local_items(&self, tab: Tab) -> Vec<ItemCell> {
        vec![ItemCell::default(); if tab == Tab::Weapons { 9 } else { 2 }]
    }
    fn remote_items(&self) -> Vec<ItemCell> {
        vec![ItemCell::default(); 3]
    }
    fn using_wagon(&self) -> bool {
        false
    }
    fn doll(&self) -> Option<TexId> {
        None
    }
    fn armor_labels(&self) -> Option<[i32; 7]> {
        None
    }
    fn accessory(&self, _slot: usize) -> Option<Art> {
        None
    }
    fn local_target(&self) -> (Option<Art>, String) {
        (None, String::new())
    }
    fn remote_target(&self) -> (Option<Art>, String) {
        (None, String::new())
    }
    fn info_rows(&self) -> Option<Vec<String>> {
        None
    }
}

#[test]
fn inventory_presses_answer_their_intents() {
    let mut w = InventoryWindow::default();
    let at = |w: &mut InventoryWindow, r, right| {
        let (x, y) = mid(r);
        w.click(&Bag, x, y, right)
    };
    assert_eq!(at(&mut w, inv::EXIT, false), InvIntent::Close);
    assert_eq!(at(&mut w, inv::WAGON, false), InvIntent::Wagon);
    assert_eq!(at(&mut w, inv::GOLD, false), InvIntent::DropGold);
    assert_eq!(at(&mut w, inv::USE, false), InvIntent::Mode(Mode::Use));
    assert_eq!(at(&mut w, inv::EQUIP, false), InvIntent::Mode(Mode::Equip));
    assert_eq!(at(&mut w, inv::REMOTE_TARGET_ICON, true), InvIntent::RemoteIcon(-1));
    // the down arrow scrolls the bag by one; the second cell is then item 2, and a right press swaps equip/remove
    assert_eq!(w.click(&Bag, 165.0, 48.0 + 140.0, false), InvIntent::Scrolled);
    assert_eq!(w.scroll, 1);
    assert_eq!(w.click(&Bag, 190.0, 48.0 + 40.0, false), InvIntent::LocalItem(2, Mode::Equip));
    assert_eq!(w.click(&Bag, 190.0, 48.0 + 40.0, true), InvIntent::LocalItem(2, Mode::Remove));
    // the remote list has 3: its fourth cell is empty
    assert_eq!(w.click(&Bag, 290.0, 48.0 + 3.0 * 38.0 + 5.0, false), InvIntent::None);
    assert_eq!(w.click(&Bag, 290.0, 50.0, false), InvIntent::RemoteItem(0, Mode::Equip));
    assert_eq!(w.click(&Bag, 60.0, 30.0, false), InvIntent::Doll(11, 17, Mode::Equip));
    assert_eq!(w.click(&Bag, 25.0, 11.0 + 31.0 + 1.0, false), InvIntent::Accessory(3, Mode::Equip));
    // a tab resets the scroll
    assert_eq!(at(&mut w, inv::TAB_RECTS[1], false), InvIntent::Tab(Tab::Magic));
    assert_eq!(w.scroll, 0);
    assert_eq!(w.key(&Bag, "Escape"), InvIntent::Close);
}

struct Opts;

impl PauseState for Opts {
    fn sound_volume(&self) -> f64 {
        0.5
    }
    fn music_volume(&self) -> f64 {
        0.5
    }
    fn quality_level(&self) -> i32 {
        5
    }
    fn large_hud(&self) -> bool {
        false
    }
    fn head_bobbing(&self) -> bool {
        true
    }
    fn version(&self) -> String {
        "DFO Online test".into()
    }
}

#[test]
fn pause_presses_answer_their_intents() {
    let mut w = PauseWindow::new(Art { tex: TexId(1), w: 150.0, h: 84.0 });
    let px = 85.0;
    let at = |w: &mut PauseWindow, r: [f64; 4], dx: f64| {
        w.click(&Opts, px + r[0] + dx, PAUSE_PANEL_Y + r[1] + 2.0, Vec::new)
    };
    assert_eq!(at(&mut w, pr::CONTINUE, 5.0), PauseIntent::Continue);
    assert_eq!(at(&mut w, pr::SAVE, 5.0), PauseIntent::Save);
    assert_eq!(at(&mut w, pr::SOUND_BAR, 0.0), PauseIntent::SetSoundVolume(0.0));
    assert_eq!(at(&mut w, pr::MUSIC_BAR, 54.55), PauseIntent::SetMusicVolume(0.5));
    assert_eq!(at(&mut w, pr::DETAIL_BAR, 109.0), PauseIntent::SetQuality(5));
    assert_eq!(at(&mut w, pr::FULL_SCREEN, 5.0), PauseIntent::SetLargeHud(true));
    assert_eq!(at(&mut w, pr::HEAD_BOBBING, 5.0), PauseIntent::SetHeadBobbing(false));
    // Exit asks; N closes the box; Y in the box exits
    assert_eq!(at(&mut w, pr::EXIT, 5.0), PauseIntent::Click);
    assert_eq!(w.key_down("KeyN", false), PauseIntent::None);
    assert_eq!(at(&mut w, pr::EXIT, 5.0), PauseIntent::Click);
    assert_eq!(w.key_down("KeyY", false), PauseIntent::ExitToMenu);
    // Escape closes on its release, not its press
    let mut w = PauseWindow::new(Art { tex: TexId(1), w: 150.0, h: 84.0 });
    assert_eq!(w.key_up("Escape"), PauseIntent::None);
    assert_eq!(w.key_down("Escape", false), PauseIntent::None);
    assert_eq!(w.key_up("Escape"), PauseIntent::Continue);
}
