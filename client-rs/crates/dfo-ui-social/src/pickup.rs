//! What a press put in the pack, as cards under the crosshair (`src/ui/pickupFeed.js`): "+Name x3" or "+40 Gold", the
//! name in its tier's colour with the tier's edge down the card's left, newest nearest the centre, four at most. A
//! pickup of the same thing while its card stands bumps it; a card holds [`PICKUP_FEED_HOLD_MS`], then fades.
//! Gathering, strikes and claims use the same feed as two-line haul cards (`src/ui/haulCards.js`), whose words the caller says.
//!
//! The queue ([`PickupQueue`]) and the band the feed stands in ([`pickup_feed_layout`]) are ported whole and checked
//! against the JS. Units are CSS pixels at HUD scale 1 (the JS's own), times the caller's `hud_scale` when drawn.
//! Departures: the bump's pop and the slide-in are not animated (the fade is); the Pixelify face is the classic font
//! at twice its size; the icon is whatever picture the caller hands (`inventoryItemImage` stays with the items crate).

use dfo_ui::hud::Art;
use dfo_ui::text::{draw_text, measure_text, Font};
use dfo_ui::{Quad, Quads, FULL_UV};

use crate::badge::bitmap_text;

pub const PICKUP_FEED_MAX: usize = 4;
pub const PICKUP_FEED_HOLD_MS: f64 = 2500.0;
pub const PICKUP_FEED_FADE_MS: f64 = 400.0;
pub const PICKUP_FEED_GAP: f64 = 8.0;
pub const PICKUP_FEED_MARGIN: f64 = 8.0;
pub const PICKUP_CROSS_GAP: f64 = 18.0;
pub const PICKUP_CARD_GAP: f64 = 3.0;
pub const PICKUP_ICON_BOX: f64 = 20.0;
/// The card's line (CSS 20px) and its height with padding and border.
pub const CARD_H: f64 = 28.0;
pub const HAUL_CARD_H: f64 = 46.0;
const CARD_MIN_W: f64 = 168.0;
const CARD_MAX_W: f64 = 440.0;
/// CSS pixels a font pixel: FONT0003 at twice its size stands for the 14px face.
pub const TEXT_SCALE: f64 = 2.0;

/// The enhanced frame's tones (`src/ui/enhanced/enhancedFrame.js` FRAME_TONES) the cards and banners are dressed in.
pub mod tones {
    pub const OUTLINE: [f64; 4] = hex(0x050608);
    pub const STONE_HI: [f64; 4] = hex(0xc2b79a);
    pub const STONE_LIT: [f64; 4] = hex(0x9a9079);
    pub const STONE_MID: [f64; 4] = hex(0x7a7260);
    pub const STONE_DIM: [f64; 4] = hex(0x3a352a);
    pub const STONE_DARK: [f64; 4] = hex(0x25221b);
    pub const BRASS_HI: [f64; 4] = hex(0xf3cf86);
    pub const BRASS: [f64; 4] = hex(0xc08a3e);
    pub const BRASS_LO: [f64; 4] = hex(0x7a5424);
    /// `.hud` text.
    pub const TEXT: [f64; 4] = hex(0xd8cfae);
    pub const SILVER: [f64; 4] = hex(0xc9d1d9);
    pub const SILVER_HI: [f64; 4] = hex(0xeef2f5);
    /// A card's ground, rgba(10,12,17,0.9).
    pub const GROUND: [f64; 4] = [10.0 / 255.0, 12.0 / 255.0, 17.0 / 255.0, 0.9];

    pub const fn hex(c: u32) -> [f64; 4] {
        [((c >> 16) & 255) as f64 / 255.0, ((c >> 8) & 255) as f64 / 255.0, (c & 255) as f64 / 255.0, 1.0]
    }
}

/// An item's tier (`src/systems/loot/lootRarity.js` RARITIES): its rank, label and colours (`src/ui/enhanced/enhancedPlusStyle.js` RARITY_VARS).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Rarity {
    Common,
    Magic,
    Rare,
    Legendary,
    Aetheric,
    Artifact,
    Gilded,
}

impl Rarity {
    pub fn rank(self) -> i32 {
        self as i32
    }

    pub fn label(self) -> &'static str {
        ["Common", "Magic", "Rare", "Legendary", "Aetheric", "Artifact", "Gilded"][self as usize]
    }

    /// The wire's word.
    pub fn from_key(k: &str) -> Option<Rarity> {
        let all = [
            Rarity::Common,
            Rarity::Magic,
            Rarity::Rare,
            Rarity::Legendary,
            Rarity::Aetheric,
            Rarity::Artifact,
            Rarity::Gilded,
        ];
        all.into_iter().find(|r| r.label().eq_ignore_ascii_case(k))
    }

    /// `--rar`, `--rar-hi`, `--rar-lo`.
    pub fn colours(self) -> [[f64; 4]; 3] {
        use tones::hex;
        match self {
            Rarity::Common => [hex(0xe9e4d9), hex(0xe9e4d9), tones::STONE_DARK],
            Rarity::Magic => [hex(0x6f9ee8), hex(0xb3cdf6), hex(0x34568f)],
            Rarity::Rare => [hex(0xe4c34f), hex(0xf6e398), hex(0x8f7420)],
            Rarity::Legendary => [hex(0xe07a2e), hex(0xf7b684), hex(0x8e4518)],
            Rarity::Aetheric => [hex(0xbfe8ff), hex(0xf0faff), hex(0x4d7fa3)],
            Rarity::Artifact => [hex(0xb57bee), hex(0xdcbcf8), hex(0x683a9c)],
            Rarity::Gilded => [hex(0xff3b4a), hex(0xff7480), hex(0x8e1622)],
        }
    }

    /// `--rar-pips`: how many marks follow the tier's word (an Exalted Legendary's star is the fourth).
    pub fn pips(self, exalted: bool) -> usize {
        match self {
            Rarity::Common => 0,
            Rarity::Magic => 1,
            Rarity::Rare => 2,
            Rarity::Legendary => 3 + usize::from(exalted),
            _ => 1,
        }
    }
}

/// `pickupCardText`.
pub fn pickup_card_text(gold: bool, name: &str, count: u32) -> String {
    if gold {
        format!("+{count} Gold")
    } else {
        format!("+{name}")
    }
}

/// `pickupCountText`.
pub fn pickup_count_text(gold: bool, count: u32) -> String {
    if !gold && count > 1 {
        format!("×{count}")
    } else {
        String::new()
    }
}

/// A haul card's tone (`buildHaul`'s class).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HaulTone {
    #[default]
    Stores,
    Silver,
    Treasury,
    Lode,
    Note,
}

/// A haul card's words (`src/ui/haulCards.js` haulWords), said by the caller.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct HaulWords {
    pub tone: HaulTone,
    pub head: String,
    pub plus: String,
    pub name: String,
    pub sub: String,
    pub tag: String,
    pub end: String,
    /// The bar row: its words, its fill (0..1) and its end.
    pub row: Option<(String, f64, String)>,
    /// A note card's one line.
    pub note: String,
    /// A Motherlode's own row (`haul-lode`): its silver struck, the purse it leaves, its miners.
    pub lode: Option<(String, String, String)>,
}

/// One pickup (`pickupEntry`): its key makes two pickups one card.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PickupEntry {
    pub key: String,
    pub name: String,
    pub rarity: Option<Rarity>,
    pub exalted: bool,
    pub gold: bool,
    pub count: u32,
    pub icon: Option<Art>,
    pub haul: Option<HaulWords>,
    /// A card's own hold, ms, where it is not the feed's.
    pub hold: Option<f64>,
}

impl PickupEntry {
    /// A pickup of `count` of an item called `name` in `rarity`: the key is its name and its tier.
    pub fn item(name: &str, rarity: Option<Rarity>, count: u32) -> PickupEntry {
        let tier = rarity.map(|r| r.label().to_ascii_lowercase()).unwrap_or_default();
        let name = if name.is_empty() { "Item" } else { name };
        PickupEntry {
            key: format!("item\u{2}{name}\u{2}{tier}"),
            name: name.into(),
            rarity,
            count,
            ..PickupEntry::default()
        }
    }

    /// Gold pieces: all gold is one purse.
    pub fn gold(count: u32) -> PickupEntry {
        PickupEntry { key: "gold".into(), name: "Gold".into(), gold: true, count, ..PickupEntry::default() }
    }
}

/// A card standing.
#[derive(Debug, Clone, PartialEq)]
pub struct PickupCard {
    pub entry: PickupEntry,
    pub id: u64,
    pub at: f64,
    pub bumps: u32,
    pub fading: bool,
}

/// `createPickupQueue`: the feed's law.
#[derive(Debug, Clone)]
pub struct PickupQueue {
    pub max: usize,
    pub hold: f64,
    pub fade: f64,
    seq: u64,
    cards: Vec<PickupCard>,
}

impl Default for PickupQueue {
    fn default() -> Self {
        PickupQueue {
            max: PICKUP_FEED_MAX,
            hold: PICKUP_FEED_HOLD_MS,
            fade: PICKUP_FEED_FADE_MS,
            seq: 0,
            cards: vec![],
        }
    }
}

impl PickupQueue {
    fn hold_of(&self, c: &PickupCard) -> f64 {
        c.entry.hold.filter(|h| h.is_finite() && *h > 0.0).unwrap_or(self.hold)
    }

    /// Drops the cards whose fade has run out; answers whether any went.
    pub fn tick(&mut self, now: f64) -> bool {
        let before = self.cards.len();
        let (hold, fade) = (self.hold, self.fade);
        self.cards.retain(|c| now - c.at < c.entry.hold.filter(|h| h.is_finite() && *h > 0.0).unwrap_or(hold) + fade);
        self.cards.len() != before
    }

    /// One press's pickups, in the order they were taken: a match bumps its card to the front.
    pub fn push(&mut self, entries: Vec<PickupEntry>, now: f64) -> bool {
        self.tick(now);
        let mut block: Vec<PickupCard> = Vec::new();
        for e in entries {
            if e.count == 0 || e.key.is_empty() {
                continue;
            }
            if let Some(mine) = block.iter_mut().find(|c| c.entry.key == e.key) {
                mine.entry.count += e.count;
                continue;
            }
            if let Some(i) = self.cards.iter().position(|c| c.entry.key == e.key) {
                let mut c = self.cards.remove(i);
                c.entry.count += e.count;
                if e.haul.is_some() {
                    c.entry.haul = e.haul;
                }
                c.at = now;
                c.bumps += 1;
                block.push(c);
                continue;
            }
            self.seq += 1;
            block.push(PickupCard { entry: e, id: self.seq, at: now, bumps: 0, fading: false });
        }
        if block.is_empty() {
            return false;
        }
        block.append(&mut self.cards);
        block.truncate(self.max.max(1));
        self.cards = block;
        true
    }

    /// What stands, newest first, each with `fading` once its hold is spent.
    pub fn standing(&self, now: f64) -> Vec<PickupCard> {
        self.cards.iter().map(|c| PickupCard { fading: now - c.at >= self.hold_of(c), ..c.clone() }).collect()
    }

    pub fn len(&self) -> usize {
        self.cards.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cards.is_empty()
    }

    pub fn clear(&mut self) {
        self.cards.clear();
    }
}

/// `pickupFeedLayout`: the feed's top and how many cards fit between `upper` and `lower`; one card always shows.
pub fn pickup_feed_layout(base: f64, upper: f64, lower: f64, heights: &[f64], gap: f64) -> (f64, usize) {
    let height = |n: usize| if n > 0 { dfo_js::sum(heights[..n].iter().copied()) + (n - 1) as f64 * gap } else { 0.0 };
    let up = if upper.is_finite() { upper } else { 0.0 };
    let mut top = (if base.is_finite() { base } else { up }).max(up);
    let mut shown = heights.len();
    if lower.is_finite() {
        if top + height(shown) > lower {
            top = up.max(lower - height(shown));
        }
        while shown > 1 && top + height(shown) > lower {
            shown -= 1;
        }
    }
    (top, shown)
}

fn rect(out: &mut Quads, x: f64, y: f64, w: f64, h: f64, color: [f64; 4]) {
    if w > 0.0 && h > 0.0 {
        out.push(Quad { tex: None, x, y, w, h, uv: FULL_UV, color });
    }
}

/// A stone frame: the outline, the bevel (lit top-left, dark bottom-right), then the ground. Window pixels.
pub fn stone_frame(out: &mut Quads, r: [f64; 4], b: f64, ground: [f64; 4], edges: [[f64; 4]; 4], alpha: f64) {
    let a = |c: [f64; 4]| [c[0], c[1], c[2], c[3] * alpha];
    let [x, y, w, h] = r;
    rect(out, x - 1.0, y - 1.0, w + 2.0, h + 2.0, a(tones::OUTLINE));
    let [top, right, bottom, left] = edges;
    rect(out, x, y, w, b, a(top));
    rect(out, x, y + h - b, w, b, a(bottom));
    rect(out, x, y + b, b, h - 2.0 * b, a(left));
    rect(out, x + w - b, y + b, b, h - 2.0 * b, a(right));
    rect(out, x + b, y + b, w - 2.0 * b, h - 2.0 * b, a(ground));
}

/// A picture fitted into a `box_` square at `(x, y)`, never stretched past its own size times `scale`.
pub fn draw_fitted(out: &mut Quads, art: Art, x: f64, y: f64, box_: f64, scale: f64, alpha: f64) {
    if art.w <= 0.0 || art.h <= 0.0 {
        return;
    }
    let k = (box_ / art.w).min(box_ / art.h).min(scale);
    let (w, h) = (art.w * k, art.h * k);
    let (dx, dy) = ((x + (box_ - w) / 2.0).round(), (y + (box_ - h) / 2.0).round());
    out.push(Quad { tex: Some(art.tex), x: dx, y: dy, w, h, uv: FULL_UV, color: [1.0, 1.0, 1.0, alpha] });
}

/// The feed's state on the screen: the queue and where the band stands.
#[derive(Debug, Clone, Default)]
pub struct PickupFeed {
    pub queue: PickupQueue,
}

/// Where the feed may stand, window pixels: its top line (the mid-screen label's), the lowest edge of what stands
/// under the crosshair, and the highest edge of what stands at the foot (the HUD's bottom block).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FeedBand {
    pub centre_x: f64,
    pub base: f64,
    pub upper: f64,
    pub lower: f64,
}

impl PickupFeed {
    pub fn push(&mut self, entries: Vec<PickupEntry>, now: f64) -> bool {
        self.queue.push(entries, now)
    }

    /// The cards, centred on `band.centre_x`. Answers how many were drawn.
    pub fn draw(&mut self, out: &mut Quads, font: &Font, band: FeedBand, now: f64, hud_scale: f64) -> usize {
        self.queue.tick(now);
        let cards = self.queue.standing(now);
        if cards.is_empty() {
            return 0;
        }
        let k = hud_scale;
        let heights: Vec<f64> = cards.iter().map(|c| card_height(&c.entry) * k).collect();
        let lower = band.lower - PICKUP_FEED_GAP * k;
        let upper = band.upper + PICKUP_FEED_GAP * k;
        let (top, shown) = pickup_feed_layout(band.base, upper, lower, &heights, PICKUP_CARD_GAP * k);
        let s = TEXT_SCALE * k;
        let width = cards[..shown]
            .iter()
            .map(|c| card_width(font, &c.entry) * k)
            .fold(CARD_MIN_W * k, f64::max)
            .min(CARD_MAX_W * k);
        let mut y = top;
        for (c, h) in cards.iter().zip(&heights).take(shown) {
            let alpha = if c.fading {
                let hold = c.entry.hold.unwrap_or(self.queue.hold);
                (1.0 - (now - c.at - hold) / self.queue.fade).clamp(0.0, 1.0)
            } else {
                1.0
            };
            let r = [(band.centre_x - width / 2.0).round(), y.round(), width.round(), h.round()];
            draw_card(out, font, &c.entry, r, s, k, alpha);
            y += h + PICKUP_CARD_GAP * k;
        }
        shown
    }
}

/// A card's height at HUD scale 1: a Motherlode's has its own row under the bar's.
fn card_height(e: &PickupEntry) -> f64 {
    match &e.haul {
        Some(h) if h.lode.is_some() => HAUL_CARD_H + LODE_ROW_H,
        Some(_) => HAUL_CARD_H,
        None => CARD_H,
    }
}

/// The Motherlode row's height (`.haul-row`'s line).
const LODE_ROW_H: f64 = 14.0;

/// A card's natural width at HUD scale 1.
fn card_width(font: &Font, e: &PickupEntry) -> f64 {
    let m = |t: &str| measure_text(&font.fnt, &bitmap_text(t)) * TEXT_SCALE;
    match &e.haul {
        Some(h) if h.tone == HaulTone::Note => m(&h.note) + 24.0,
        Some(h) => 2.0 + 36.0 + 6.0 + m(&format!("{} {} {} {} {}", h.plus, h.name, h.sub, h.tag, h.end)) + 14.0,
        None => {
            let name = if e.gold { pickup_card_text(true, &e.name, e.count) } else { format!("+{}", e.name) };
            2.0 + 22.0 + 6.0 + m(&name) + 6.0 + m(&pickup_count_text(e.gold, e.count)) + 14.0
        }
    }
}

fn draw_card(out: &mut Quads, font: &Font, e: &PickupEntry, r: [f64; 4], s: f64, k: f64, alpha: f64) {
    use tones::*;
    let a = |c: [f64; 4]| [c[0], c[1], c[2], c[3] * alpha];
    let edges = [STONE_LIT, STONE_DIM, STONE_DARK, STONE_MID];
    stone_frame(out, r, 2.0 * k, GROUND, edges, alpha);
    let rar = e.rarity.map(Rarity::colours);
    let edge = match (&e.haul, rar) {
        (Some(h), _) if h.tone == HaulTone::Silver => Some(SILVER),
        (Some(h), _) if h.tone == HaulTone::Treasury => Some(BRASS),
        (_, Some(c)) => Some(c[0]),
        _ if e.gold => Some(BRASS),
        _ => None,
    };
    if let Some(c) = edge {
        rect(out, r[0] + 2.0 * k, r[1] + 2.0 * k, 2.0 * k, r[3] - 4.0 * k, a(c));
    }
    let fh = font.fnt.fixed_height as f64 * s;
    let text = |out: &mut Quads, t: &str, x: f64, y: f64, sc: f64, c: [f64; 4]| {
        let t = bitmap_text(t);
        draw_text(out, font, &t, x + k, y + k, sc, a(OUTLINE));
        draw_text(out, font, &t, x, y, sc, a(c))
    };
    let right = r[0] + r[2] - 10.0 * k;
    if let Some(h) = &e.haul {
        if h.tone == HaulTone::Note {
            text(out, &h.note, r[0] + 10.0 * k, r[1] + (r[3] - fh) / 2.0, s, STONE_HI);
            return;
        }
        let ib = 36.0 * k;
        let (ix, iy) = (r[0] + 4.0 * k, r[1] + (r[3] - ib) / 2.0);
        icon_well(out, [ix, iy, ib, ib], rar, alpha);
        match (h.tone, e.icon) {
            (HaulTone::Silver | HaulTone::Treasury, _) => {
                let c = if h.tone == HaulTone::Treasury { BRASS } else { SILVER };
                rect(out, ix + 9.0 * k, iy + 9.0 * k, 18.0 * k, 18.0 * k, a(c));
            }
            (_, Some(art)) => draw_fitted(out, art, ix + 2.0 * k, iy + 2.0 * k, 32.0 * k, 2.0 * k, alpha),
            _ => {}
        }
        let tx = ix + ib + 6.0 * k;
        let small = s * 11.0 / 14.0;
        let mut y = r[1] + 4.0 * k;
        if !h.head.is_empty() {
            let head_c = if h.tone == HaulTone::Lode { rar.map_or(BRASS_HI, |c| c[1]) } else { BRASS };
            text(out, &h.head.to_uppercase(), tx, y, small, head_c);
            y += 12.0 * k;
        }
        let name_c = match h.tone {
            HaulTone::Silver => SILVER_HI,
            HaulTone::Treasury => BRASS_HI,
            _ => rar.map_or(TEXT, |c| c[0]),
        };
        let mut x = tx;
        x += text(out, &h.plus, x, y, s, if h.tone == HaulTone::Silver { SILVER_HI } else { BRASS_HI }) + 5.0 * k;
        x += text(out, &h.name, x, y, s, name_c) + 5.0 * k;
        x += text(out, &h.sub, x, y + 2.0 * k, small, STONE_HI);
        let tail = [h.tag.as_str(), h.end.as_str()].iter().filter(|t| !t.is_empty()).copied().collect::<Vec<_>>();
        let tail = tail.join(" ");
        if !tail.is_empty() {
            let tw = measure_text(&font.fnt, &bitmap_text(&tail)) * small;
            text(out, &tail, (right - tw).max(x + 5.0 * k), y + 2.0 * k, small, STONE_HI);
        }
        if let Some((words, fill, end)) = &h.row {
            let ry = y + 18.0 * k;
            let mut bx = tx + text(out, words, tx, ry, small, STONE_HI) + 6.0 * k;
            let ew = measure_text(&font.fnt, &bitmap_text(end)) * small;
            let bw = (right - ew - 6.0 * k - bx).max(36.0 * k);
            rect(out, bx - k, ry + 2.0 * k, bw + 2.0 * k, 6.0 * k, a(OUTLINE));
            let fill_c = if h.tone == HaulTone::Silver { SILVER } else { BRASS };
            rect(out, bx, ry + 3.0 * k, bw * fill.clamp(0.0, 1.0), 4.0 * k, a(fill_c));
            bx += bw + 6.0 * k;
            text(out, end, bx, ry, small, STONE_HI);
        }
        if let Some((silver, held, miners)) = &h.lode {
            let ry = y + if h.row.is_some() { 32.0 } else { 18.0 } * k;
            let mut lx = tx;
            // no silver struck, no coin
            if !silver.is_empty() {
                rect(out, lx, ry + 2.0 * k, 10.0 * k, 10.0 * k, a(SILVER));
                lx += 16.0 * k;
                lx += text(out, silver, lx, ry, small, SILVER_HI) + 6.0 * k;
            }
            if !held.is_empty() {
                text(out, held, lx, ry, small, STONE_HI);
            }
            let mw = measure_text(&font.fnt, &bitmap_text(miners)) * small;
            text(out, miners, right - mw, ry, small, STONE_HI);
        }
        return;
    }
    let ib = (PICKUP_ICON_BOX + 2.0) * k;
    let (ix, iy) = (r[0] + 4.0 * k, r[1] + (r[3] - ib) / 2.0);
    let mut x = ix;
    if let Some(art) = e.icon {
        icon_well(out, [ix, iy, ib, ib], rar, alpha);
        draw_fitted(out, art, ix + k, iy + k, PICKUP_ICON_BOX * k, 2.0 * k, alpha);
        x += ib + 6.0 * k;
    } else {
        x = r[0] + 10.0 * k;
    }
    let y = r[1] + (r[3] - fh) / 2.0;
    if e.gold {
        text(out, &pickup_card_text(true, &e.name, e.count), x, y, s, BRASS_HI);
        return;
    }
    x += text(out, "+", x, y, s, BRASS_HI) - 2.0 * k;
    let count = bitmap_text(&pickup_count_text(false, e.count));
    let cs = s * 12.0 / 14.0;
    let cw = measure_text(&font.fnt, &count) * cs;
    let room = right - cw - 6.0 * k - x;
    let name = dfo_ui::page::fit(font, &bitmap_text(&e.name), room / s);
    text(out, &name, x, y, s, rar.map_or(TEXT, |c| c[0]));
    if !count.is_empty() {
        text(out, &count, right - cw, y + (fh - font.fnt.fixed_height as f64 * cs) / 2.0, cs, BRASS);
    }
}

/// The icon's well: a sunk square framed in the tier's light and shade, or in stone.
fn icon_well(out: &mut Quads, r: [f64; 4], rar: Option<[[f64; 4]; 3]>, alpha: f64) {
    use tones::*;
    let a = |c: [f64; 4]| [c[0], c[1], c[2], c[3] * alpha];
    let (hi, lo) = rar.map_or((STONE_MID, STONE_DARK), |c| (c[1], c[2]));
    rect(out, r[0], r[1], r[2], r[3], a(hi));
    rect(out, r[0] + 1.0, r[1] + 1.0, r[2] - 1.0, r[3] - 1.0, a(lo));
    rect(out, r[0] + 1.0, r[1] + 1.0, r[2] - 2.0, r[3] - 2.0, a([0.0, 0.0, 0.0, 0.85]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words() {
        assert_eq!(pickup_card_text(true, "Gold", 40), "+40 Gold");
        assert_eq!(pickup_card_text(false, "Iron Dagger", 1), "+Iron Dagger");
        assert_eq!(pickup_count_text(false, 3), "×3");
        assert_eq!(pickup_count_text(false, 1), "");
        assert_eq!(pickup_count_text(true, 3), "");
        assert_eq!(Rarity::from_key("legendary"), Some(Rarity::Legendary));
        assert_eq!(Rarity::Legendary.pips(true), 4);
    }

    #[test]
    fn queue_bumps_and_fades() {
        let mut q = PickupQueue::default();
        assert!(q.push(vec![PickupEntry::gold(5), PickupEntry::item("Arrow", None, 2), PickupEntry::gold(3)], 0.0));
        let s = q.standing(0.0);
        assert_eq!((s[0].entry.count, s[1].entry.name.as_str()), (8, "Arrow"));
        q.push(vec![PickupEntry::item("Arrow", None, 1)], 1000.0);
        let s = q.standing(1000.0);
        assert_eq!((s[0].entry.name.as_str(), s[0].entry.count, s[0].bumps), ("Arrow", 3, 1));
        assert!(q.standing(2600.0)[1].fading && !q.standing(2600.0)[0].fading);
        assert!(q.tick(2900.0));
        assert_eq!(q.len(), 1);
        for i in 0..6 {
            q.push(vec![PickupEntry::item(&format!("I{i}"), Some(Rarity::Rare), 1)], 3000.0);
        }
        assert_eq!(q.len(), PICKUP_FEED_MAX);
        assert_eq!(q.standing(3000.0)[0].entry.name, "I5");
    }

    #[test]
    fn layout_band() {
        assert_eq!(pickup_feed_layout(100.0, 50.0, f64::INFINITY, &[28.0; 3], 3.0), (100.0, 3));
        assert_eq!(pickup_feed_layout(100.0, 50.0, 150.0, &[28.0; 3], 3.0), (60.0, 3));
        assert_eq!(pickup_feed_layout(100.0, 50.0, 100.0, &[28.0; 3], 3.0), (50.0, 1));
        assert_eq!(pickup_feed_layout(f64::NAN, 40.0, f64::INFINITY, &[], 3.0), (40.0, 0));
    }
}
