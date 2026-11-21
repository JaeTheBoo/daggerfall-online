//! The classic talk screen's art, ported from `src/ui/native/nativeTalk.js` (`NativeTalkWindow.draw` and the layout
//! laws it draws by): TALK01I0 at 320x200 with its six button strips cut from TALK01I0, TALK02I0 and TALK03I0 by the
//! window's mode, the NPC's portrait, the name, the player's question, the tone's mark, the topic list (panned and cut
//! to its box) and the conversation (questions right, answers left, the selected row white, a copied row's shadow
//! blue). How the window opens and what its presses ask is the host's; here is what it draws and where.

use crate::hud::Art;
use crate::native::{
    draw_backdrop, draw_img, draw_img_crop, draw_rect, native_metrics, DEFAULT_SHADOW_COLOR, DEFAULT_TEXT_COLOR,
    SCREEN_DIM,
};
use crate::text::{measure_text, shadow_text, wrap_text, Font, Label};
use crate::{clip_quad, Quads};

/// `TALK_RECTS`: the window's rects in virtual pixels (DaggerfallTalkWindow's own).
pub mod rects {
    pub const TELL_ME_ABOUT: [f64; 4] = [4.0, 4.0, 107.0, 10.0];
    pub const WHERE_IS: [f64; 4] = [4.0, 14.0, 107.0, 10.0];
    pub const CATEGORY_LOCATION: [f64; 4] = [4.0, 26.0, 107.0, 10.0];
    pub const CATEGORY_PEOPLE: [f64; 4] = [4.0, 36.0, 107.0, 10.0];
    pub const CATEGORY_THINGS: [f64; 4] = [4.0, 46.0, 107.0, 10.0];
    pub const CATEGORY_WORK: [f64; 4] = [4.0, 56.0, 107.0, 10.0];
    pub const OKAY: [f64; 4] = [4.0, 186.0, 107.0, 10.0];
    pub const GOODBYE: [f64; 4] = [118.0, 183.0, 67.0, 10.0];
    pub const LOGBOOK: [f64; 4] = [118.0, 158.0, 67.0, 18.0];
    pub const TOPIC_LIST: [f64; 4] = [6.0, 71.0, 94.0, 104.0];
    pub const CONVERSATION: [f64; 4] = [189.0, 65.0, 114.0, 126.0];
    pub const NPC_NAME: [f64; 4] = [117.0, 52.0, 197.0, 10.0];
    pub const TONE_POLITE: [f64; 4] = [258.0, 18.0, 6.0, 6.0];
    pub const TONE_NORMAL: [f64; 4] = [258.0, 28.0, 6.0, 6.0];
    pub const TONE_BLUNT: [f64; 4] = [258.0, 38.0, 6.0, 6.0];
    pub const TOPIC_UP: [f64; 4] = [102.0, 69.0, 9.0, 16.0];
    pub const CONVERSATION_UP: [f64; 4] = [303.0, 64.0, 9.0, 16.0];
    pub const CONVERSATION_DOWN: [f64; 4] = [303.0, 176.0, 9.0, 16.0];
    pub const TOPIC_DOWN: [f64; 4] = [102.0, 161.0, 9.0, 16.0];
    pub const TOPIC_LEFT: [f64; 4] = [4.0, 177.0, 16.0, 9.0];
    pub const TOPIC_RIGHT: [f64; 4] = [86.0, 177.0, 16.0, 9.0];
    pub const TOPIC_SLIDER: [f64; 4] = [22.0, 178.0, 62.0, 5.0];
}

/// `TALK_CATEGORIES_IMG`, `TALK_HIGHLIGHT_IMG`: the two strip sheets beside TALK01I0.
pub const TALK_BASE_IMG: &str = "TALK01I0.IMG";
pub const TALK_CATEGORIES_IMG: &str = "TALK02I0.IMG";
pub const TALK_HIGHLIGHT_IMG: &str = "TALK03I0.IMG";

/// FONT0003's fixed height: a topic row and a conversation line.
pub const TOPIC_ROW_H: f64 = 7.0;
pub const ROW_H: f64 = 7.0;
/// ListBox RowSpacing, per conversation item.
pub const ROW_SPACING: f64 = 4.0;
pub const SELECTED_TEXT_COLOR: [f64; 4] = [0.98, 0.98, 0.98, 1.0];
/// MarkCopiedListItem's `Color.blue`.
pub const COPIED_SHADOW_COLOR: [f64; 4] = [0.0, 0.0, 1.0, 1.0];
/// The topic list's selected row (DaggerfallDefaultSelectedTextColor), drawn with no shadow.
pub const TOPIC_SELECTED_TEXT_COLOR: [f64; 4] = [162.0 / 255.0, 36.0 / 255.0, 12.0 / 255.0, 1.0];
pub const QUESTION_COLOR: [f64; 4] = [0.698, 0.812, 1.0, 1.0];
pub const MODERN_TEXT_SCALE: f64 = 0.8;
pub const MODERN_BLOCK_SIZE: f64 = 0.75;
pub const MODERN_QUESTION_BG: [f64; 4] = [0.3, 0.35, 0.43, 1.0];
pub const MODERN_ANSWER_BG: [f64; 4] = [0.32, 0.31, 0.06, 1.0];
pub const PLAYER_SAYS_RECT: [f64; 4] = [123.0, 8.0, 124.0, 38.0];
pub const PORTRAIT_RECT: [f64; 4] = [119.0, 65.0, 64.0, 64.0];
/// DaggerfallTalkWindow.toggleColor: the tone's mark.
pub const TALK_TOGGLE_COLOR: [f64; 4] = [162.0 / 255.0, 36.0 / 255.0, 12.0 / 255.0, 1.0];

/// `clampScrollPixels`: VerticalScrollBar.SetScrollIndex's clamp.
pub fn clamp_scroll_pixels(px: f64, content_h: f64, panel_h: f64) -> f64 {
    (content_h - panel_h).max(0.0).min(px).max(0.0)
}

/// `clampTopicHScroll`: HorizontalSlider.SetScrollIndex's clamp over widths.
pub fn clamp_topic_hscroll(px: f64, width_content: f64, panel_w: f64) -> f64 {
    clamp_scroll_pixels(px, width_content, panel_w)
}

/// `conversationScroll`: a conversation shorter than the panel sits at the top, a long one pinned to its last row.
pub fn conversation_scroll(content_h: f64, panel_h: f64) -> f64 {
    (content_h - panel_h).max(0.0)
}

/// `layoutPixelRows`: ListBox.Draw's PixelWise rows from y = -scroll, each `heights[i]` + `spacing`; a row is
/// dropped only when wholly outside the band. Answers (index, y).
pub fn layout_pixel_rows(heights: &[f64], scroll: f64, panel_h: f64, spacing: f64) -> Vec<(usize, f64)> {
    let mut y = -scroll;
    let mut out = Vec::new();
    for (i, h) in heights.iter().enumerate() {
        if !(y + h < 0.0 || y >= panel_h) {
            out.push((i, y));
        }
        y += h + spacing;
    }
    out
}

/// The window's talk mode: Tell me about, or Where is with its category.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TalkMode {
    TellMeAbout,
    #[default]
    WhereIs,
}

/// SetTalkCategory's four (anything else is Location).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Category {
    #[default]
    Location,
    People,
    Things,
    Work,
}

/// Where a strip is cut: its sheet and its source rect.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sheet {
    /// TALK01I0 itself, at the button's own rect.
    Base,
    /// TALK03I0's halves: 0 Tell me about, 1 Where is.
    Highlighted(u8),
    /// TALK02I0's quarters: Location, People, Things, Work top-down.
    Categories(u8),
}

/// `talkButtonStrips`: the six buttons' rects and the strip each wears. Tell me about greys all four categories;
/// Where is lights its one.
pub fn talk_button_strips(mode: TalkMode, category: Category) -> [([f64; 4], Sheet); 6] {
    let where_is = mode == TalkMode::WhereIs;
    let cat = |c: Category, i: u8| if where_is && category == c { Sheet::Base } else { Sheet::Categories(i) };
    [
        (rects::TELL_ME_ABOUT, if where_is { Sheet::Base } else { Sheet::Highlighted(0) }),
        (rects::WHERE_IS, if where_is { Sheet::Highlighted(1) } else { Sheet::Base }),
        (rects::CATEGORY_LOCATION, cat(Category::Location, 0)),
        (rects::CATEGORY_PEOPLE, cat(Category::People, 1)),
        (rects::CATEGORY_THINGS, cat(Category::Things, 2)),
        (rects::CATEGORY_WORK, cat(Category::Work, 3)),
    ]
}

/// The talk screen's pictures: TALK01I0, the two strip sheets (a missing one leaves its buttons the base art) and
/// the NPC's portrait (none: the art's frame shows).
#[derive(Debug, Clone, Copy)]
pub struct TalkArt {
    pub base: Art,
    pub categories: Option<Art>,
    pub highlighted: Option<Art>,
    pub portrait: Option<Art>,
}

impl TalkArt {
    /// `talkStripSource`: a strip's picture and source rect, None where its sheet has not landed.
    pub fn strip(&self, sheet: Sheet, rect: [f64; 4]) -> Option<(Art, [f64; 4])> {
        let band = |a: Art, i: u8, n: f64| {
            let h = (a.h / n).round();
            (a, [0.0, f64::from(i) * h, a.w, h])
        };
        match sheet {
            Sheet::Base => Some((self.base, rect)),
            Sheet::Highlighted(i) => self.highlighted.map(|a| band(a, i, 2.0)),
            Sheet::Categories(i) => self.categories.map(|a| band(a, i, 4.0)),
        }
    }
}

/// One conversation entry: an NPC's answer or the player's question.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Entry {
    pub text: String,
    pub question: bool,
}

/// What the talk screen shows, and the scroll state its draw keeps.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TalkView {
    pub npc_name: String,
    /// The pending question in the player-says panel.
    pub question: String,
    /// 0 polite, 1 normal, 2 blunt.
    pub tone: usize,
    pub mode: TalkMode,
    pub category: Category,
    /// The topic rows as shown.
    pub topics: Vec<String>,
    pub selected: Option<usize>,
    /// The topic list's scroll, px.
    pub scroll: f64,
    pub topic_hscroll: f64,
    pub conversation: Vec<Entry>,
    pub conversation_selected: Option<usize>,
    /// Rows marked for the logbook.
    pub copied: Vec<usize>,
    /// None: new content since the last draw (pinned to the newest row once).
    pub conversation_scroll: Option<f64>,
    /// EnableModernConversationStyleInTalkWindow.
    pub modern: bool,
    /// What the last draw measured: the widest topic, the conversation's height and its entries' heights.
    pub topic_width_content: f64,
    pub conversation_content_h: f64,
    pub conversation_heights: Vec<f64>,
}

/// `NativeTalkWindow.draw`: the screen in a `width` x `height` window. Clamps and keeps the scrolls on `v`.
pub fn draw_talk(out: &mut Quads, font: &Font, art: &TalkArt, v: &mut TalkView, width: f64, height: f64) {
    use rects as r;
    let m = native_metrics(width, height);
    // the window's parent panel is ScreenDimColor (clear): the letterbox is not painted
    draw_backdrop(out, width, height, SCREEN_DIM);
    draw_img(out, art.base, m, 0.0, 0.0);
    for (rect, sheet) in talk_button_strips(v.mode, v.category) {
        if let Some((a, src)) = art.strip(sheet, rect) {
            draw_img_crop(out, a, m, src, rect);
        }
    }
    if let Some(p) = art.portrait {
        draw_img_crop(out, p, m, [0.0, 0.0, p.w, p.h], PORTRAIT_RECT);
    }
    let name = Label { center_in: Some(r::NPC_NAME[2]), ..Label::default() };
    shadow_text(out, font, &v.npc_name, m, r::NPC_NAME[0], r::NPC_NAME[1] + 1.0, name);
    if !v.question.is_empty() {
        let rows = (PLAYER_SAYS_RECT[3] / TOPIC_ROW_H).floor() as usize;
        for (i, l) in wrap_text(&font.fnt, &v.question, PLAYER_SAYS_RECT[2]).iter().take(rows).enumerate() {
            let y = PLAYER_SAYS_RECT[1] + i as f64 * TOPIC_ROW_H;
            shadow_text(out, font, l, m, PLAYER_SAYS_RECT[0], y, Label { color: QUESTION_COLOR, ..Label::default() });
        }
    }
    let tone = [r::TONE_POLITE, r::TONE_NORMAL, r::TONE_BLUNT][v.tone.min(2)];
    draw_rect(out, m, tone[0], tone[1], tone[2], tone[3], TALK_TOGGLE_COLOR);
    // the topic rows pan inside their box, never cut short
    v.topic_width_content = v.topics.iter().map(|t| measure_text(&font.fnt, t)).fold(0.0, f64::max);
    v.topic_hscroll = clamp_topic_hscroll(v.topic_hscroll, v.topic_width_content, r::TOPIC_LIST[2]);
    let mut rows = Quads::new();
    let heights = vec![TOPIC_ROW_H; v.topics.len()];
    for (i, y) in layout_pixel_rows(&heights, v.scroll, r::TOPIC_LIST[3], 0.0) {
        let l = if v.selected == Some(i) {
            Label { color: TOPIC_SELECTED_TEXT_COLOR, shadow_offset: 0.0, ..Label::default() }
        } else {
            Label::default()
        };
        shadow_text(&mut rows, font, &v.topics[i], m, r::TOPIC_LIST[0] - v.topic_hscroll, r::TOPIC_LIST[1] + y, l);
    }
    let [tx, ty, tw, th] = r::TOPIC_LIST;
    let clip = [m.ox + tx * m.s, m.oy + ty * m.s, tw * m.s, th * m.s];
    out.extend(rows.into_iter().filter_map(|q| clip_quad(q, clip)));
    draw_conversation(out, font, v, m);
}

fn draw_conversation(out: &mut Quads, font: &Font, v: &mut TalkView, m: crate::native::Metrics) {
    let c = rects::CONVERSATION;
    let (scale, row_h) = if v.modern { (MODERN_TEXT_SCALE, ROW_H * MODERN_TEXT_SCALE) } else { (1.0, ROW_H) };
    // a modern line wraps at three quarters of the panel, in glyphs drawn at 0.8
    let wrap_w = if v.modern { (c[2] * MODERN_BLOCK_SIZE).trunc() / MODERN_TEXT_SCALE } else { c[2] };
    let entries: Vec<Vec<String>> =
        v.conversation.iter().map(|e| wrap_text(&font.fnt, &e.text, wrap_w.round())).collect();
    let heights: Vec<f64> = entries.iter().map(|l| l.len() as f64 * row_h).collect();
    let content_h = heights.iter().sum::<f64>() + entries.len().saturating_sub(1) as f64 * ROW_SPACING;
    v.conversation_content_h = content_h;
    v.conversation_heights = heights.clone();
    let scroll = match v.conversation_scroll {
        None => conversation_scroll(content_h, c[3]),
        Some(s) => clamp_scroll_pixels(s, content_h, c[3]),
    };
    v.conversation_scroll = Some(scroll);
    for (i, y) in layout_pixel_rows(&heights, scroll, c[3], ROW_SPACING) {
        let e = &v.conversation[i];
        let color = if v.conversation_selected == Some(i) {
            SELECTED_TEXT_COLOR
        } else if e.question {
            QUESTION_COLOR
        } else {
            DEFAULT_TEXT_COLOR
        };
        let shadow = if v.copied.contains(&i) { COPIED_SHADOW_COLOR } else { DEFAULT_SHADOW_COLOR };
        for (j, text) in entries[i].iter().enumerate() {
            let tw = measure_text(&font.fnt, text) * scale;
            // questions hug the right margin, answers the left
            let x = if e.question { c[0] + c[2] - tw } else { c[0] };
            let ly = c[1] + y + j as f64 * row_h;
            if v.modern {
                let bg = if e.question { MODERN_QUESTION_BG } else { MODERN_ANSWER_BG };
                draw_rect(out, m, x, ly, tw, row_h, bg);
            }
            shadow_text(out, font, text, m, x, ly, Label { color, shadow, scale, ..Label::default() });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_drop_only_wholly_outside_the_band() {
        let rows = layout_pixel_rows(&[7.0; 20], 3.0, 104.0, 0.0);
        assert_eq!(rows[0], (0, -3.0));
        assert_eq!(rows.last().unwrap().0, 15); // 15 * 7 - 3 = 102 < 104
        assert_eq!(layout_pixel_rows(&[7.0, 14.0], 0.0, 100.0, 4.0), vec![(0, 0.0), (1, 11.0)]);
    }

    #[test]
    fn scrolls_clamp_to_their_content() {
        assert_eq!(clamp_scroll_pixels(50.0, 100.0, 126.0), 0.0);
        assert_eq!(clamp_scroll_pixels(50.0, 200.0, 126.0), 50.0);
        assert_eq!(clamp_scroll_pixels(-5.0, 200.0, 126.0), 0.0);
        assert_eq!(conversation_scroll(200.0, 126.0), 74.0);
    }

    #[test]
    fn strips_follow_the_mode() {
        let s = talk_button_strips(TalkMode::WhereIs, Category::People);
        assert_eq!(s[0].1, Sheet::Base);
        assert_eq!(s[1].1, Sheet::Highlighted(1));
        assert_eq!(s[2].1, Sheet::Categories(0));
        assert_eq!(s[3].1, Sheet::Base);
        let t = talk_button_strips(TalkMode::TellMeAbout, Category::People);
        assert_eq!(t[0].1, Sheet::Highlighted(0));
        assert!(t[2..].iter().enumerate().all(|(i, (_, s))| *s == Sheet::Categories(i as u8)));
    }

    #[test]
    fn a_strip_sheet_cuts_its_band() {
        let a = |w, h| Art { tex: crate::TexId(0), w, h };
        let art =
            TalkArt { base: a(320.0, 200.0), categories: Some(a(107.0, 40.0)), highlighted: None, portrait: None };
        assert_eq!(art.strip(Sheet::Categories(2), rects::CATEGORY_THINGS).unwrap().1, [0.0, 20.0, 107.0, 10.0]);
        assert!(art.strip(Sheet::Highlighted(0), rects::TELL_ME_ABOUT).is_none());
        assert_eq!(art.strip(Sheet::Base, rects::WHERE_IS).unwrap().1, rects::WHERE_IS);
    }
}
