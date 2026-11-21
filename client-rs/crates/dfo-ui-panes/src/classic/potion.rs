//! `src/ui/potionMakerWindow.js`: the classic potion maker (DFU's DaggerfallPotionMakerWindow) over MASK00I0.IMG.
//! It draws the ingredient grid, the cauldron, the recipe name and the gold, scrolls the grid, and holds the recipe
//! picker and the click-anywhere box. Which items are ingredients, the cauldron's contents, mixing and its outcome
//! are the caller's ([`PotionView`] in, [`PotionIntent`] out).

use dfo_ui::hud::Art;
use dfo_ui::inventory::{draw_stack_label, ItemCell, CELL_MARGIN, CELL_W, CELL_X, SLOT_H};
use dfo_ui::msgbox::{layout_message_box, BoxRow, MsgBoxArt};
use dfo_ui::native::{draw_backdrop, draw_img, draw_img_crop, native_metrics, Metrics, SCREEN_DIM};
use dfo_ui::text::{shadow_text, Font, Label};
use dfo_ui::Quads;

use super::mouse::prompt;
use super::popup::Pen;
use crate::listpicker::{ListPicker, PickerAnswer, SMALL_FONT_PICKER_ROWS};

pub const POTION_IMG: &str = "MASK00I0.IMG";
pub const RECIPES_RECT: [f64; 4] = [169.0, 26.0, 36.0, 16.0];
pub const MIX_RECT: [f64; 4] = [169.0, 42.0, 36.0, 16.0];
pub const EXIT_RECT: [f64; 4] = [290.0, 178.0, 24.0, 16.0];
pub const INGREDIENTS_LIST: [f64; 4] = [5.0, 30.0, 151.0, 142.0];
pub const CAULDRON_LIST: [f64; 4] = [221.0, 30.0, 84.0, 142.0];
pub const NAME_AT: [f64; 2] = [33.0, 185.0];
pub const GOLD_AT: [f64; 2] = [237.0, 185.0];
pub const INGREDIENT_LIST_X: f64 = 11.0;
pub const INGREDIENT_ROWS: usize = 4;
pub const INGREDIENT_COLS: usize = 3;
pub const CAULDRON_CAPACITY: usize = 8;
pub const SCROLL_UP: [f64; 4] = [5.0, 30.0, 9.0, 16.0];
pub const SCROLL_DOWN: [f64; 4] = [5.0, 30.0 + 142.0 - 16.0, 9.0, 16.0];

pub const POTION_MIXED: &str = "Your potion has been mixed.";
pub const POTION_FAILED: &str = "Those ingredients did not concoct an effective potion.";
pub const NO_RECIPES: &str = "You have no recipes.";
pub const REQ_INGREDIENTS: &str = "You do not have the ingredients required.";

/// The buttons of a `cols`-wide, four-row grid: 28x28 on a 56x38 pitch.
pub fn grid(cols: usize) -> Vec<[f64; 4]> {
    (0..4).flat_map(|row| (0..cols).map(move |col| [col as f64 * 56.0, row as f64 * 38.0, 28.0, 28.0])).collect()
}

fn in_rect([x, y, w, h]: [f64; 4], px: f64, py: f64) -> bool {
    px >= x && py >= y && px < x + w && py < y + h
}

/// `slotAt`: the button of `buttons` (laid from `origin` moved by `dx`) under the point.
pub fn slot_at(origin: [f64; 4], buttons: &[[f64; 4]], dx: f64, x: f64, y: f64) -> Option<usize> {
    buttons.iter().position(|b| in_rect([origin[0] + dx + b[0], origin[1] + b[1], b[2], b[3]], x, y))
}

/// What the caller's inventory and cauldron read.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PotionView {
    /// The carried ingredients less what is in the cauldron (`ingredients()`).
    pub ingredients: Vec<ItemCell>,
    pub cauldron: Vec<ItemCell>,
    /// The recipe the cauldron was filled from, or empty.
    pub name: String,
    pub gold: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PotionIntent {
    None,
    /// ButtonClick only (the grid scrolled).
    Click,
    /// ButtonClick and close (EXIT); Escape and E close without it.
    Close,
    /// ButtonClick, then mix the cauldron (the caller shows the outcome through [`PotionMakerWindow::show_box`]).
    Mix,
    /// ButtonClick, then [`PotionMakerWindow::open_recipes`] with the known recipes, or the [`NO_RECIPES`] box.
    Recipes,
    /// Put one of `ingredients[i]` into the cauldron.
    Add(usize),
    /// Take cauldron slot `i` out.
    Remove(usize),
    /// Fill the cauldron from recipe `i` of the list given to [`PotionMakerWindow::open_recipes`].
    Pick(usize),
}

#[derive(Default)]
pub struct PotionMakerWindow {
    pub art: Option<Art>,
    /// PICK00I0.IMG for the recipe picker.
    pub picker_art: Option<Art>,
    /// The ingredient grid's first row.
    pub scroll: usize,
    picker: Option<ListPicker>,
    boxed: Option<Vec<BoxRow>>,
}

impl PotionMakerWindow {
    pub fn new(art: Option<Art>, picker_art: Option<Art>) -> Self {
        PotionMakerWindow { art, picker_art, ..Default::default() }
    }

    /// A click-anywhere box of centred rows.
    pub fn show_box(&mut self, rows: &[&str]) {
        self.boxed = Some(rows.iter().map(|r| BoxRow::centred(*r)).collect());
    }

    pub fn clear_box(&mut self) {
        self.boxed = None;
    }

    /// The recipe picker, in the small font's twelve rows.
    pub fn open_recipes(&mut self, names: Vec<String>) {
        let mut p = ListPicker::new(names, 0);
        p.rows = SMALL_FONT_PICKER_ROWS;
        self.picker = Some(p);
    }

    pub fn picker(&self) -> Option<&ListPicker> {
        self.picker.as_ref()
    }

    fn answer(&mut self, a: Option<PickerAnswer>) -> PotionIntent {
        match a {
            Some(PickerAnswer::Pick(i)) => {
                self.picker = None;
                PotionIntent::Pick(i)
            }
            Some(PickerAnswer::Cancel) => {
                self.picker = None;
                PotionIntent::None
            }
            None => PotionIntent::None,
        }
    }

    pub fn key_down(&mut self, code: &str) -> PotionIntent {
        if let Some(p) = &mut self.picker {
            let a = p.key(code);
            return self.answer(a);
        }
        if self.boxed.take().is_some() {
            return PotionIntent::None;
        }
        match code {
            "Escape" | "KeyE" => PotionIntent::Close,
            "Enter" | "KeyM" => PotionIntent::Mix,
            "KeyR" => PotionIntent::Recipes,
            _ => PotionIntent::None,
        }
    }

    pub fn hover(&mut self, vx: f64, vy: f64, held: bool) {
        if let Some(p) = &mut self.picker {
            p.hover(vx, vy, held);
        }
        // shortcut: no item tooltip (src/ui/toolTip.js is not ported), add it with the tooltip port.
    }

    pub fn wheel(&mut self, dir: f64) {
        if let Some(p) = &mut self.picker {
            p.wheel(dir);
        }
    }

    fn scroll_by(&mut self, v: &PotionView, dir: i64) -> PotionIntent {
        let rows = v.ingredients.len().div_ceil(INGREDIENT_COLS);
        let max = rows.saturating_sub(INGREDIENT_ROWS) as i64;
        self.scroll = (self.scroll as i64 + dir).clamp(0, max) as usize;
        PotionIntent::Click
    }

    /// A press at virtual `(vx, vy)`; `now_ms` times the picker's double click.
    pub fn click(&mut self, v: &PotionView, vx: f64, vy: f64, now_ms: f64) -> PotionIntent {
        if let Some(p) = &mut self.picker {
            let a = p.click(vx, vy, now_ms);
            return self.answer(a);
        }
        if self.boxed.take().is_some() {
            return PotionIntent::None;
        }
        if in_rect(EXIT_RECT, vx, vy) {
            return PotionIntent::Close;
        }
        if in_rect(MIX_RECT, vx, vy) {
            return PotionIntent::Mix;
        }
        if in_rect(RECIPES_RECT, vx, vy) {
            return PotionIntent::Recipes;
        }
        if in_rect(SCROLL_UP, vx, vy) {
            return self.scroll_by(v, -1);
        }
        if in_rect(SCROLL_DOWN, vx, vy) {
            return self.scroll_by(v, 1);
        }
        if let Some(i) = slot_at(CAULDRON_LIST, &grid(2), 0.0, vx, vy) {
            return if i < v.cauldron.len() { PotionIntent::Remove(i) } else { PotionIntent::None };
        }
        if let Some(i) = slot_at(INGREDIENTS_LIST, &grid(INGREDIENT_COLS), INGREDIENT_LIST_X, vx, vy) {
            let at = self.scroll * INGREDIENT_COLS + i;
            if at < v.ingredients.len() && v.cauldron.len() < CAULDRON_CAPACITY {
                return PotionIntent::Add(at);
            }
        }
        PotionIntent::None
    }

    /// `fonts` are the window's face and FONT0002, the picker's.
    pub fn draw(
        &mut self,
        out: &mut Quads,
        width: f64,
        height: f64,
        (font, small): (&Font, &Font),
        v: &PotionView,
        boxes: &MsgBoxArt,
    ) {
        let Some(art) = self.art else { return };
        let m = native_metrics(width, height);
        draw_backdrop(out, width, height, SCREEN_DIM);
        draw_img(out, art, m, 0.0, 0.0);
        if let (Some(p), Some(pa)) = (&mut self.picker, self.picker_art) {
            p.draw(out, width, height, pa, small);
            return;
        }
        let first = self.scroll * INGREDIENT_COLS;
        let ingredients = v.ingredients.iter().skip(first);
        for (it, b) in ingredients.zip(grid(INGREDIENT_COLS)) {
            let rect = [INGREDIENTS_LIST[0] + INGREDIENT_LIST_X + b[0], INGREDIENTS_LIST[1] + b[1], 28.0, 28.0];
            draw_in_cell(out, m, it.icon, rect);
            draw_stack_label(out, m, font, rect, 0, it.stack);
        }
        for (it, b) in v.cauldron.iter().take(CAULDRON_CAPACITY).zip(grid(2)) {
            draw_in_cell(out, m, it.icon, [CAULDRON_LIST[0] + b[0], CAULDRON_LIST[1] + b[1], 28.0, 28.0]);
        }
        shadow_text(out, font, &v.name, m, NAME_AT[0], NAME_AT[1], Label::default());
        shadow_text(out, font, &v.gold.to_string(), m, GOLD_AT[0], GOLD_AT[1], Label::default());
        if let Some(rows) = &self.boxed {
            let l = layout_message_box(font, rows.clone(), &[]);
            prompt(out, boxes, &Pen { m, font }, &l);
        }
    }
}

/// `drawInCell`: the icon fitted to the shared item cell (CELL_X across, SLOT_H down, from the button's corner),
/// never scaled up, centred.
fn draw_in_cell(out: &mut Quads, m: Metrics, icon: Option<Art>, rect: [f64; 4]) {
    let Some(a) = icon.filter(|a| a.w > 0.0 && a.h > 0.0) else { return };
    let fit = 1f64.min((CELL_W - CELL_MARGIN * 2.0) / a.w).min((SLOT_H - CELL_MARGIN * 2.0) / a.h);
    let (w, h) = (a.w * fit, a.h * fit);
    let dst = [rect[0] + CELL_X + (CELL_W - w) / 2.0, rect[1] + (SLOT_H - h) / 2.0, w, h];
    draw_img_crop(out, a, m, [0.0, 0.0, a.w, a.h], dst);
}
