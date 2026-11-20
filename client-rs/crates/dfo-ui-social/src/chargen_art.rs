//! The classic character-creation art and geometry, ported from `src/ui/chargenArt.js` (DFU's CreateChar* windows):
//! every rect the screens draw and hit, the IMG files they draw, the race map's click law over TAMRIEL2's indices,
//! the face CIF names, the list picker, the reflex strip, the biography buttons and the special advantage label
//! block. [`crate::chargen`] draws the screens with these and answers presses.
//!
//! Departures: the Morrowind head portraits and the worn UI pack's pictures are not drawn (the classic records
//! stand); the constellation CELs do not play and the question chart keeps its own palette (no answered blues).

use std::collections::HashMap;

use dfo_assets::baseimage::DfBitmap;
use dfo_assets::cifrci::CifRciFile;
use dfo_assets::fnt::FntFile;
use dfo_assets::gfx::GfxFile;
use dfo_assets::img::ImgFile;
use dfo_assets::palette::DfPalette;
use dfo_assets::text_rsc::TextRsc;
use dfo_ui::hud::Art;
use dfo_ui::image::{bitmap_rgba, load_cif_arts, UiImage};
use dfo_ui::msgbox::{draw_message_box, BoxLayout, BoxRow, MsgBoxArt, DEFAULT_HIGHLIGHT_COLOR};
use dfo_ui::native::{draw_rect, Metrics};
use dfo_ui::text::{build_font_atlas, Font};
use dfo_ui::{Quads, TexId};

/// CreateCharNameSelect.cs:79-81: the Random button's backing.
pub const RANDOM_BUTTON_BG: [f64; 4] = [0.5, 0.5, 0.5, 0.75];
pub const RANDOM_LABEL: &str = "Random";
pub const HOME_PROVINCE_PROMPT: &str = "Please select your home province...";
/// TEXT.RSC 2200, the gender box's prompt.
pub const GENDER_PROMPT: &str = "Select thy character's gender.";

/// DaggerfallUI.cs:52-62.
pub const ALT_SHADOW_1: [f64; 4] = [44.0 / 255.0, 60.0 / 255.0, 60.0 / 255.0, 1.0];
pub const SELECTED_TEXT: [f64; 4] = [162.0 / 255.0, 36.0 / 255.0, 12.0 / 255.0, 1.0];
pub const INPUT_TEXT: [f64; 4] = [227.0 / 255.0, 223.0 / 255.0, 0.0, 1.0];
/// StatsRollout.cs:47, a value that differs from its roll.
pub const MODIFIED_STAT: [f64; 4] = [0.0, 1.0, 0.0, 1.0];
/// DFU's ScreenDimColor: drawn, but it paints nothing.
pub const SCREEN_DIM: [f64; 4] = [0.0, 0.0, 0.0, 0.0];

pub const NAME_BOX: [f64; 4] = [80.0, 5.0, 214.0, 7.0];
pub const RANDOM_NAME: [f64; 4] = [279.0, 3.0, 36.0, 10.0];
pub const OK: [f64; 4] = [263.0, 172.0, 39.0, 22.0];
pub const REROLL: [f64; 4] = [263.0, 147.0, 39.0, 22.0];
pub const SAVE_ROLL: [f64; 4] = [162.0, 162.0, 71.0, 9.0];
pub const LOAD_ROLL: [f64; 4] = [162.0, 171.0, 71.0, 9.0];
pub const FACE_DISPLAY: [f64; 4] = [247.0, 25.0, 64.0, 40.0];
pub const FACE_PREV: [f64; 4] = [245.0, 69.0, 42.0, 9.0];
pub const FACE_NEXT: [f64; 4] = [287.0, 69.0, 26.0, 9.0];
pub const PICK_LIST: [f64; 4] = [26.0, 27.0, 138.0, 72.0];
pub const PICK_PREV: [f64; 4] = [179.0, 10.0, 9.0, 9.0];
pub const PICK_NEXT: [f64; 4] = [179.0, 108.0, 9.0, 9.0];
pub const PICK_SCROLL: [f64; 4] = [181.0, 23.0, 5.0, 82.0];
pub const SUMMARY_NAME: [f64; 4] = [100.0, 5.0, 214.0, 7.0];
pub const RESTART: [f64; 4] = [263.0, 147.0, 39.0, 22.0];
pub const SUMMARY_REFLEX_ORIGIN: [f64; 2] = [246.0, 95.0];

/// The class-method window (BUTN01I0, 184x144 centred) and its two baked buttons, panel-local.
pub const METHOD_PANEL: [f64; 4] = [68.0, 28.0, 184.0, 144.0];
pub const METHOD_CHOOSE_CLASS: [f64; 4] = [8.0, 41.0, 167.0, 43.0];
pub const METHOD_CHOOSE_QUESTIONS: [f64; 4] = [8.0, 100.0, 167.0, 34.0];
/// The list picker's panel (PICK00I0, 200x128 centred) and its scroll bar in native pixels.
pub const PICK_PANEL: [f64; 4] = [60.0, 36.0, 200.0, 128.0];
pub const PICK_SCROLL_RECT: [f64; 4] =
    [PICK_PANEL[0] + PICK_SCROLL[0], PICK_PANEL[1] + PICK_SCROLL[1], PICK_SCROLL[2], PICK_SCROLL[3]];

/// The custom-class builder (CUST00I0) and its sub-windows.
pub const CUSTOM_SKILL_RECTS: [[f64; 4]; 12] = [
    [66.0, 31.0, 108.0, 8.0],
    [66.0, 41.0, 108.0, 8.0],
    [66.0, 51.0, 108.0, 8.0],
    [66.0, 80.0, 108.0, 8.0],
    [66.0, 90.0, 108.0, 8.0],
    [66.0, 100.0, 108.0, 8.0],
    [66.0, 129.0, 108.0, 8.0],
    [66.0, 139.0, 108.0, 8.0],
    [66.0, 149.0, 108.0, 8.0],
    [66.0, 159.0, 108.0, 8.0],
    [66.0, 169.0, 108.0, 8.0],
    [66.0, 179.0, 108.0, 8.0],
];
pub const CUSTOM_HP_UP: [f64; 4] = [252.0, 46.0, 8.0, 10.0];
pub const CUSTOM_HP_DOWN: [f64; 4] = [252.0, 57.0, 8.0, 10.0];
pub const CUSTOM_HELP: [f64; 4] = [249.0, 74.0, 66.0, 22.0];
pub const CUSTOM_ADVANTAGE: [f64; 4] = [249.0, 98.0, 66.0, 22.0];
pub const CUSTOM_DISADVANTAGE: [f64; 4] = [249.0, 122.0, 66.0, 22.0];
pub const CUSTOM_REP: [f64; 4] = [249.0, 146.0, 66.0, 22.0];
pub const CUSTOM_EXIT: [f64; 4] = [263.0, 172.0, 38.0, 21.0];
pub const CUSTOM_HP_LABEL: [f64; 2] = [285.0, 55.0];
pub const CUSTOM_DAGGER_X: f64 = 220.0;
pub const CUSTOM_SKILL_LABEL_OFF: [f64; 2] = [3.0, 2.0];
pub const SPECIAL_ADV_PANEL: [f64; 4] = [0.0, 0.0, 168.0, 198.0];
pub const SPECIAL_ADV_ADD: [f64; 4] = [80.0, 4.0, 72.0, 22.0];
pub const SPECIAL_ADV_EXIT: [f64; 4] = [6.0, 179.0, 155.0, 13.0];
pub const ADV_PICKER_ITEM_COUNT: usize = 12;
/// The reputation window (CUST03I0, 168x189 centred: Unity lands it on the half pixel).
pub const REP_PANEL: [f64; 4] = [76.0, 5.5, 168.0, 189.0];
pub const REP_COLUMN_X: [f64; 5] = [3.0, 36.0, 69.0, 102.0, 135.0];
pub const REP_LABEL_X: [f64; 5] = [18.0, 50.0, 82.0, 114.0, 146.0];
pub const REP_BAR_TOP: f64 = 24.0;
pub const REP_BAR_BOTTOM: f64 = 128.0;
pub const REP_GREEN: [f64; 4] = [0.388, 0.549, 0.223, 1.0];
pub const REP_RED: [f64; 4] = [0.58, 0.031, 0.0, 1.0];
pub const REP_EXIT: [f64; 4] = [129.0, 165.0, 33.0, 14.0];

/// The biography-method window (BUTN02I0, 184x168 centred) and its two baked buttons, panel-local.
pub const BIO_METHOD_PANEL: [f64; 4] = [68.0, 16.0, 184.0, 168.0];
pub const BIO_CHOOSE_GENERATE: [f64; 4] = [8.0, 41.0, 167.0, 54.0];
pub const BIO_CHOOSE_QUESTIONS: [f64; 4] = [8.0, 113.0, 167.0, 46.0];

/// The class-questions scroll.
pub const QSCROLL_Y: f64 = 120.0;
pub const QSCROLL_W: f64 = 320.0;
pub const QSCROLL_H: f64 = 80.0;
pub const QSCROLL_TEXT_OFFSET: f64 = 16.0;
pub const QSCROLL_TEXT_LEFT: f64 = 20.0;
pub const QUESTION_ROW_H: f64 = 7.0;

/// StatsRollout.cs:88-127 and the bonus-stats window's derived labels.
pub const STAT_PANEL: [f64; 4] = [8.0, 33.0, 34.0, 6.0];
pub const STAT_BUTTON: [f64; 4] = [7.0, 20.0, 36.0, 20.0];
pub const STAT_STEP: f64 = 22.0;
pub const STAT_SPINNER: [f64; 2] = [44.0, 21.0];
pub const STAT_COUNT: usize = 8;
/// damage, encumbrance, spell points, magic resist, to hit, hit points, healing rate.
pub const DERIVED_POS: [[f64; 2]; 7] =
    [[83.0, 22.0], [103.0, 32.0], [112.0, 49.0], [121.0, 71.0], [97.0, 93.0], [101.0, 110.0], [122.0, 120.0]];
/// SkillsRollout.cs:182-236: label x, value x, row pitch, spinner x; the three groups' tops.
pub const SKILL_LABEL_X: f64 = 68.0;
pub const SKILL_VALUE_X: f64 = 187.0;
pub const SKILL_ROW_STEP: f64 = 10.0;
pub const SKILL_SPINNER_X: f64 = 203.0;
pub const SKILL_GROUP_TOP: [f64; 3] = [32.0, 81.0, 130.0];
pub const SKILL_SPINNER_TOP: [f64; 3] = [31.0, 80.0, 129.0];
/// UpDownSpinner.cs:96-116 (15x20: up, value, down) and LeftRightSpinner.cs:82-96.
pub const UD_SPINNER: [f64; 2] = [15.0, 20.0];
pub const UD_UP_H: f64 = 7.0;
pub const UD_VALUE: [f64; 4] = [0.0, 7.0, 15.0, 6.0];
pub const UD_DOWN: [f64; 4] = [0.0, 13.0, 15.0, 7.0];
pub const LR_VALUE: [f64; 4] = [0.0, 2.0, 15.0, 9.0];
pub const LR_RIGHT_X: f64 = 26.0;
pub const LR_ARROW_W: f64 = 11.0;

/// CreateCharBiography.cs:32-42.
pub const BIOG_QUESTION_LINES: usize = 2;
pub const BIOG_LINE_SPACE: f64 = 11.0;
pub const BIOG_QUESTION_LEFT: f64 = 30.0;
pub const BIOG_QUESTION_TOP: f64 = 23.0;
pub const BIOG_BUTTONS: usize = 10;
pub const BIOG_LABEL_OFF: [f64; 2] = [21.0, 5.0];

/// The ReflexPicker: five 66x9 rows, CHAR05I1 a five-band highlight strip.
pub const REFLEX_INFO_TOP: f64 = 15.0;
pub const REFLEX_PICKER: [f64; 4] = [127.0, 148.0, 66.0, 45.0];
pub const REFLEX_ROW_H: f64 = 9.0;
pub const REFLEX_COUNT: usize = 5;
pub const REFLEX_INFO_TEXT_ID: u32 = 307;
pub const SUMMARY_BONUS_TEXT_ID: u32 = 14;
pub const CLASS_DESCRIPTION_TEXT_ID: u32 = 2100;
/// ListBox.cs:36-37: nine rows, one pixel apart.
pub const CLASS_LIST_ROWS: usize = 9;

/// The special advantage label block (src/systems/specialAdvantages.js).
pub const LABEL_ORIGIN: [f64; 2] = [8.0, 35.0];
pub const LABEL_SPACING: f64 = 8.0;
pub const TANDEM_SPACING: f64 = 6.0;
pub const LABEL_HIT_HEIGHT: f64 = 5.0;
pub const MAX_LABELS: usize = 14;

/// The difficulty dagger's track (src/systems/customClass.js).
pub const DAGGER_Y_MIN: f64 = 46.0;
pub const DAGGER_Y_MAX: f64 = 186.0;
pub const DAGGER_Y_DEFAULT: f64 = 115.0;

/// The classic chargen pictures, loaded once.
pub const IMG_NAMES: [&str; 19] = [
    "CHAR00I0.IMG",
    "CHAR01I0.IMG",
    "CHAR02I0.IMG",
    "CHAR03I0.IMG",
    "CHAR04I0.IMG",
    "PICK00I0.IMG",
    "TMAP00I0.IMG",
    "CHAR02I1.IMG",
    "CHAR03I1.IMG",
    "BIOG00I0.IMG",
    "CHAR05I0.IMG",
    "CHAR05I1.IMG",
    "BUTN01I0.IMG",
    "BUTN02I0.IMG",
    "CUST00I0.IMG",
    "CUST08I0.IMG",
    "CUST03I0.IMG",
    "CUST01I0.IMG",
    "CUST02I0.IMG",
];

/// One playable race (src/systems/races.js): its key, its id (TAMRIEL2's palette index), its TEXT.RSC description and its
/// art index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Race {
    pub key: &'static str,
    pub name: &'static str,
    pub id: u8,
    pub description_id: u32,
    pub art_index: u8,
}

pub const RACES: [Race; 8] = [
    Race { key: "Breton", name: "Breton", id: 1, description_id: 2003, art_index: 0 },
    Race { key: "Redguard", name: "Redguard", id: 2, description_id: 2002, art_index: 1 },
    Race { key: "Nord", name: "Nord", id: 3, description_id: 2000, art_index: 2 },
    Race { key: "DarkElf", name: "Dark Elf", id: 4, description_id: 2007, art_index: 3 },
    Race { key: "HighElf", name: "High Elf", id: 5, description_id: 2006, art_index: 4 },
    Race { key: "WoodElf", name: "Wood Elf", id: 6, description_id: 2005, art_index: 5 },
    Race { key: "Khajiit", name: "Khajiit", id: 7, description_id: 2001, art_index: 6 },
    Race { key: "Argonian", name: "Argonian", id: 8, description_id: 2004, art_index: 7 },
];
pub const FACES_PER_RACE: usize = 10;

pub fn race_by_id(id: u8) -> Option<Race> {
    RACES.iter().copied().find(|r| r.id == id)
}

/// `raceArt(...).heads`: the race and gender's FACE CIF.
pub fn face_cif_name(race: Race, female: bool) -> String {
    if female {
        format!("FACE1{}I0.CIF", race.art_index)
    } else {
        format!("FACE{:02}I0.CIF", race.art_index)
    }
}

/// `raceAtPickerPoint`: TAMRIEL2's index at a native point is the race there.
pub fn race_at_picker_point(bmp: &DfBitmap, vx: f64, vy: f64) -> Option<Race> {
    let (x, y) = (vx.floor(), vy.floor());
    if x < 0.0 || y < 0.0 || x >= bmp.width as f64 {
        return None;
    }
    let off = (y * bmp.width as f64 + x) as usize;
    bmp.data.get(off).and_then(|&i| race_by_id(i))
}

/// `biogButtonRect`: even answers in the left column, odd in the right, a row every two.
pub fn biog_button_rect(i: usize) -> [f64; 4] {
    let x = if i.is_multiple_of(2) { 10.0 } else { 10.0 + 149.0 };
    [x, 71.0 + (i / 2) as f64 * 24.0, 149.0, 24.0]
}

/// `reflexRowRect`.
pub fn reflex_row_rect(i: usize, origin: [f64; 2]) -> [f64; 4] {
    [origin[0], origin[1] + i as f64 * REFLEX_ROW_H, REFLEX_PICKER[2], REFLEX_ROW_H]
}

/// `daggerY`: the difficulty dagger's top for the class's difficulty points.
pub fn dagger_y(points: f64) -> f64 {
    if points >= 0.0 {
        DAGGER_Y_MIN.max((DAGGER_Y_DEFAULT - 37.0 * (points / 40.0)).trunc())
    } else {
        DAGGER_Y_MAX.min((DAGGER_Y_DEFAULT + 41.0 * (-points / 12.0)).trunc())
    }
}

/// One label of the special advantage block: its text, its y and the item it removes.
#[derive(Debug, Clone, PartialEq)]
pub struct AdvLabel {
    pub text: String,
    pub y: f64,
    pub index: usize,
}

/// `labelRows`: each item's primary on the next label, its secondary squished 6 below, then 8 to the next.
pub fn label_rows(items: &[(String, Option<String>)]) -> Vec<AdvLabel> {
    let mut rows = Vec::new();
    let mut y = LABEL_ORIGIN[1];
    for (i, (primary, secondary)) in items.iter().enumerate() {
        if rows.len() >= MAX_LABELS {
            break;
        }
        rows.push(AdvLabel { text: primary.clone(), y, index: i });
        if let Some(s) = secondary {
            y += TANDEM_SPACING;
            rows.push(AdvLabel { text: s.clone(), y, index: i });
        }
        y += LABEL_SPACING;
    }
    rows
}

/// VerticalScrollBar's thumb `(y, h)` bar-local, none when the list fits (THUMB_MIN_H 10).
pub fn thumb_span(bar_h: f64, total: usize, display: usize, scroll: usize) -> Option<(f64, f64)> {
    if total <= display {
        return None;
    }
    let h = (bar_h * display as f64 / total as f64).max(10.0);
    Some((scroll as f64 * (bar_h - h) / (total - display) as f64, h))
}

pub(crate) fn in_rect(r: [f64; 4], vx: f64, vy: f64) -> bool {
    vx >= r[0] && vy >= r[1] && vx < r[0] + r[2] && vy < r[1] + r[3]
}

/// BUTTONS.RCI's records past the shared [`dfo_ui::msgbox::MbButton`]s (src/ui/messageBox.js MB_BUTTONS).
pub const BUTTON_MALE: usize = 6;
pub const BUTTON_FEMALE: usize = 7;
pub const BUTTON_DELETE: usize = 9;

/// The loaded art. Pictures are uploaded; TAMRIEL2 stays raw (never drawn, its indices are the click law).
pub struct ChargenArt {
    pub imgs: HashMap<&'static str, Art>,
    pub picker: DfBitmap,
    pub boxes: MsgBoxArt,
    /// The question chart (CHGN00I0, its own palette) and the sixteen scroll frames; empty when the files are not
    /// there, and the questions screen then draws nothing.
    pub chart: Option<Art>,
    pub scroll: Vec<Art>,
    /// DaggerfallUI.SmallFont (FONT0002), the special advantage window's font.
    pub small_font: Option<Font>,
    /// The face set for one race and gender (see [`ChargenArt::load_faces`]).
    pub faces: Vec<Art>,
    pub faces_key: String,
    text_rsc: Vec<u8>,
}

impl ChargenArt {
    /// `preloadChargenArt`: every chargen picture through `upload`. The questions art and FONT0002 are optional,
    /// as the JS keeps them in their own guards.
    pub fn load(
        read: &dyn Fn(&str) -> Option<Vec<u8>>,
        palette: &DfPalette,
        upload: &mut dyn FnMut(&UiImage) -> TexId,
    ) -> Result<ChargenArt, String> {
        let mut imgs = HashMap::new();
        for name in IMG_NAMES {
            let img = load_img(read, palette, name)?;
            let pic = bitmap_rgba(img.bitmap(0, 0).ok_or(format!("{name} has no picture"))?, &img.palette, Some(0));
            imgs.insert(name, Art { tex: upload(&pic), w: pic.width as f64, h: pic.height as f64 });
        }
        let picker = load_img(read, palette, "TAMRIEL2.IMG")?.bitmap(0, 0).cloned().unwrap_or_default();
        let boxes = MsgBoxArt {
            slices: load_cif_arts(read, palette, "SPOP.RCI", upload)?,
            buttons: load_cif_arts(read, palette, "BUTTONS.RCI", upload)?,
        };
        let (mut chart, mut scroll) = (None, Vec::new());
        if let Ok(chgn) = load_img(read, palette, "CHGN00I0.IMG") {
            if let Some(bmp) = chgn.bitmap(0, 0) {
                let pic = bitmap_rgba(bmp, &chgn.palette, Some(0));
                chart = Some(Art { tex: upload(&pic), w: pic.width as f64, h: pic.height as f64 });
                // the scroll frames borrow the chart's palette, as DFU assigns it
                for name in ["SCRL00I0.GFX", "SCRL01I0.GFX"] {
                    let Some(gfx) = read(name).and_then(|b| GfxFile::load(&b, name).ok().flatten()) else { continue };
                    for f in &gfx.frames {
                        let bmp = DfBitmap { width: f.width, height: f.height, data: f.data.clone() };
                        let pic = bitmap_rgba(&bmp, &chgn.palette, Some(0));
                        scroll.push(Art { tex: upload(&pic), w: pic.width as f64, h: pic.height as f64 });
                    }
                }
            }
        }
        let small_font = read("FONT0002.FNT").and_then(|b| FntFile::load(&b).ok()).map(|fnt| {
            let (w, h, rgba) = build_font_atlas(&fnt);
            Font { tex: upload(&UiImage { width: w, height: h, rgba }), fnt }
        });
        let text_rsc = read("TEXT.RSC").unwrap_or_default();
        Ok(ChargenArt {
            imgs,
            picker,
            boxes,
            chart,
            scroll,
            small_font,
            faces: Vec::new(),
            faces_key: String::new(),
            text_rsc,
        })
    }

    /// `loadFaceSet`: the race and gender's ten head records, loaded when the identity changes.
    pub fn load_faces(
        &mut self,
        read: &dyn Fn(&str) -> Option<Vec<u8>>,
        palette: &DfPalette,
        race: Race,
        female: bool,
        upload: &mut dyn FnMut(&UiImage) -> TexId,
    ) -> Result<(), String> {
        let name = face_cif_name(race, female);
        if self.faces_key == name {
            return Ok(());
        }
        let bytes = read(&name).ok_or(format!("{name} is missing"))?;
        let cif = CifRciFile::load(&bytes, &name, Some(palette.clone())).map_err(|e| format!("{name}: {e}"))?;
        let mut faces = Vec::new();
        for i in 0..FACES_PER_RACE as i32 {
            let bmp = cif.bitmap(i, 0).map_err(|e| format!("{name} #{i}: {e}"))?.unwrap_or_default();
            let pic = bitmap_rgba(&bmp, &cif.palette, Some(0));
            faces.push(Art { tex: upload(&pic), w: pic.width as f64, h: pic.height as f64 });
        }
        (self.faces, self.faces_key) = (faces, name);
        Ok(())
    }

    pub fn img(&self, name: &str) -> Option<Art> {
        self.imgs.get(name).copied()
    }

    /// A TEXT.RSC record as message-box rows (the race and class descriptions, the reflex info, the pool box).
    pub fn text_rows(&self, id: u32) -> Vec<BoxRow> {
        let Ok(rsc) = TextRsc::load(&self.text_rsc, true) else { return Vec::new() };
        rsc.lines_by_id(id, 0)
            .into_iter()
            .map(|r| BoxRow { text: r.text, center: r.center, highlight: false })
            .collect()
    }
}

fn load_img(read: &dyn Fn(&str) -> Option<Vec<u8>>, palette: &DfPalette, name: &str) -> Result<ImgFile, String> {
    let bytes = read(name).ok_or_else(|| format!("{name} is missing"))?;
    ImgFile::load(&bytes, name, Some(palette.clone())).map_err(|e| format!("{name}: {e}"))
}

/// `drawScrollThumb` over the list picker's bar.
pub fn draw_picker_thumb(out: &mut Quads, m: Metrics, total: usize, display: usize, scroll: usize) {
    dfo_ui::inventory::draw_thumb(out, m, PICK_SCROLL_RECT, thumb_span(PICK_SCROLL[3], total, display, scroll));
}

/// A box whose buttons are BUTTONS.RCI records the shared [`MbButton`](dfo_ui::msgbox::MbButton) lacks (Male,
/// Female, Delete): laid out with stand-in buttons of the same count, drawn with `records` in their place.
pub fn draw_box_records(out: &mut Quads, art: &MsgBoxArt, m: Metrics, font: &Font, b: &BoxLayout, records: &[usize]) {
    let bare = BoxLayout { buttons: Vec::new(), ..b.clone() };
    draw_message_box(out, art, m, font, &bare, None, DEFAULT_HIGHLIGHT_COLOR);
    for ((_, r), &rec) in b.buttons.iter().zip(records) {
        if let Some(a) = art.buttons.get(rec) {
            dfo_ui::native::draw_img_crop(out, *a, m, [0.0, 0.0, a.w, a.h], *r);
        }
    }
}

/// `drawScreenDimBackdrop`'s colour over the native panel.
pub fn draw_dim(out: &mut Quads, m: Metrics) {
    draw_rect(out, m, 0.0, 0.0, 320.0, 200.0, SCREEN_DIM);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn race_click_reads_the_index() {
        let bmp = DfBitmap { width: 4, height: 2, data: vec![0, 1, 2, 9, 3, 4, 5, 8] };
        assert_eq!(race_at_picker_point(&bmp, 1.5, 0.2).map(|r| r.key), Some("Breton"));
        assert_eq!(race_at_picker_point(&bmp, 3.0, 1.0).map(|r| r.key), Some("Argonian"));
        assert_eq!(race_at_picker_point(&bmp, 0.0, 0.0), None);
        assert_eq!(race_at_picker_point(&bmp, 4.0, 0.0), None);
        assert_eq!(race_at_picker_point(&bmp, 0.0, 5.0), None);
    }

    #[test]
    fn geometry_laws() {
        assert_eq!(biog_button_rect(0), [10.0, 71.0, 149.0, 24.0]);
        assert_eq!(biog_button_rect(3), [159.0, 95.0, 149.0, 24.0]);
        assert_eq!(reflex_row_rect(2, SUMMARY_REFLEX_ORIGIN), [246.0, 113.0, 66.0, 9.0]);
        assert_eq!(dagger_y(0.0), 115.0);
        assert_eq!(dagger_y(40.0), 78.0);
        assert_eq!(dagger_y(400.0), 46.0);
        assert_eq!(dagger_y(-12.0), 156.0);
        assert_eq!(dagger_y(-100.0), 186.0);
        assert_eq!(face_cif_name(RACES[3], false), "FACE03I0.CIF");
        assert_eq!(face_cif_name(RACES[3], true), "FACE13I0.CIF");
        assert_eq!(thumb_span(82.0, 9, 9, 0), None);
        assert_eq!(thumb_span(82.0, 18, 9, 9), Some((41.0, 41.0)));
    }

    #[test]
    fn label_block_squishes_secondaries() {
        let items = vec![("A".to_string(), Some("a".to_string())), ("B".to_string(), None)];
        let rows = label_rows(&items);
        let ys: Vec<f64> = rows.iter().map(|r| r.y).collect();
        assert_eq!(ys, vec![35.0, 41.0, 49.0]);
        assert_eq!(rows[2].index, 1);
    }
}
