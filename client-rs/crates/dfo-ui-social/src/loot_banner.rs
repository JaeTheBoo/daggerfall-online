//! The banner a Rare-or-better find raises at the screen's right (`src/ui/lootBanner.js`): the tier's word and its
//! marks over the piece's name in the tier's colour, what it is under that, "New to your codex" on a first find; the
//! top tiers stand taller with a larger picture and a wider edge. A title or an aura won stands as an honour banner,
//! its word in the title's own paint. At most [`LOOT_BANNERS_MAX`] stand; the rest wait, best tier first.
//!
//! The queue ([`BannerQueue`]) and the stack's place ([`banner_layout`]) are ported whole. The tier comes in as state
//! (the items crate decides it); which tiers announce is `src/systems/acquireWatch.js`'s (`BANNER_MIN_TIER`, `BANNER_BIG_TIER`),
//! never the loot gate's. A frame's landings answer a [`BannerSound`] for the app to play. Departures: the light's
//! sweep and the glow's breath are not animated (the slide in and out is); the tier's diamond marks, the Gilded crown
//! and an honour's star are small squares.

use dfo_ui::hud::Art;
use dfo_ui::text::{draw_text, measure_text, Font};
use dfo_ui::{Quad, Quads, FULL_UV};

use crate::badge::{aura, bitmap_text, draw_title, gradient_at, title_badge, TitleBadge};
use crate::pickup::{draw_fitted, stone_frame, tones, Rarity, TEXT_SCALE};

pub const LOOT_BANNERS_MAX: usize = 3;
pub const LOOT_BANNER_PENDING_MAX: usize = 12;
pub const LOOT_BANNER_HOLD_MS: f64 = 4500.0;
pub const LOOT_BANNER_BIG_HOLD_MS: f64 = 7000.0;
pub const LOOT_BANNER_SLIDE_MS: f64 = 260.0;
pub const LOOT_BANNER_ICON_BOX: f64 = 40.0;
pub const LOOT_BANNER_BIG_ICON_BOX: f64 = 56.0;
pub const LOOT_BANNER_GAP: f64 = 10.0;
/// The space between two banners, CSS pixels.
pub const LOOT_BANNER_CARD_GAP: f64 = 8.0;
/// The least tier that announces, and the least that announces loudly.
pub const BANNER_MIN_TIER: Rarity = Rarity::Rare;
pub const BANNER_BIG_TIER: Rarity = Rarity::Aetheric;

pub const CODEX_WORDS: &str = "New to your codex";

/// `tierAnnounces`.
pub fn tier_announces(t: Rarity) -> bool {
    t >= BANNER_MIN_TIER
}

/// `tierIsBig`.
pub fn tier_is_big(t: Rarity) -> bool {
    t >= BANNER_BIG_TIER
}

/// `countText`.
pub fn count_text(n: u32) -> String {
    if n > 1 {
        format!("×{n}")
    } else {
        String::new()
    }
}

/// `honourSub` and `honourKicker`.
pub const HONOUR_SUB: &str = "Wear it from your account card";
pub fn honour_kicker(aura: bool) -> &'static str {
    if aura {
        "New Aura"
    } else {
        "New Title"
    }
}

/// An honour's paint: the title badge its word is drawn in, and its one colour laid over the tier's.
#[derive(Debug, Clone, PartialEq)]
pub struct Honour {
    pub aura: bool,
    pub key: String,
    pub badge: Option<TitleBadge>,
    pub rgba: Option<[f64; 4]>,
}

/// `honourVars`: the tier's colours in an honour's own colour - its light 45% of the way to white, its shade half as
/// bright.
pub fn honour_vars(c: [f64; 4]) -> [[f64; 4]; 3] {
    let byte = |v: f64, k: f64| (v * 255.0 * k).round().clamp(0.0, 255.0);
    let at = |k: f64| [byte(c[0], k) / 255.0, byte(c[1], k) / 255.0, byte(c[2], k) / 255.0, 1.0];
    let hi = |v: f64| (byte(v, 1.0) + (255.0 - byte(v, 1.0)) * 0.45).round() / 255.0;
    [at(1.0), [hi(c[0]), hi(c[1]), hi(c[2]), 1.0], at(0.5)]
}

/// `honourMark`: the well's mark on a 16-cell grid - an aura's ring of light, a title's laurel.
pub fn honour_mark(aura: bool) -> &'static [[f64; 4]] {
    if aura {
        &[
            [6.0, 1.0, 4.0, 1.0],
            [3.0, 2.0, 3.0, 1.0],
            [10.0, 2.0, 3.0, 1.0],
            [2.0, 3.0, 1.0, 3.0],
            [13.0, 3.0, 1.0, 3.0],
            [1.0, 6.0, 1.0, 4.0],
            [14.0, 6.0, 1.0, 4.0],
            [2.0, 10.0, 1.0, 3.0],
            [13.0, 10.0, 1.0, 3.0],
            [3.0, 13.0, 3.0, 1.0],
            [10.0, 13.0, 3.0, 1.0],
            [6.0, 14.0, 4.0, 1.0],
            [7.0, 6.0, 2.0, 4.0],
            [6.0, 7.0, 4.0, 2.0],
        ]
    } else {
        &[
            [7.0, 2.0, 2.0, 2.0],
            [6.0, 4.0, 4.0, 1.0],
            [3.0, 5.0, 2.0, 2.0],
            [11.0, 5.0, 2.0, 2.0],
            [2.0, 7.0, 2.0, 2.0],
            [12.0, 7.0, 2.0, 2.0],
            [3.0, 9.0, 2.0, 2.0],
            [11.0, 9.0, 2.0, 2.0],
            [5.0, 11.0, 2.0, 1.0],
            [9.0, 11.0, 2.0, 1.0],
            [7.0, 12.0, 2.0, 2.0],
            [6.0, 6.0, 4.0, 4.0],
        ]
    }
}

/// One banner's data (`bannerEntry`, said by the caller from the item: its long name, `tierLabel`, its template's name).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BannerEntry {
    /// Two arrivals with one key are one banner: a card is its card, any other piece itself.
    pub key: String,
    pub tier: Option<Rarity>,
    pub name: String,
    pub kicker: String,
    pub sub: String,
    pub exalted: bool,
    pub big: bool,
    pub count: u32,
    pub codex: bool,
    pub icon: Option<Art>,
    pub honour: Option<Honour>,
}

impl BannerEntry {
    /// An item's banner; `big` follows the tier.
    pub fn item(key: &str, tier: Rarity, name: &str, kicker: &str, sub: &str, count: u32) -> BannerEntry {
        BannerEntry {
            key: key.into(),
            tier: Some(tier),
            name: if name.is_empty() { "Item".into() } else { name.into() },
            kicker: kicker.into(),
            sub: sub.into(),
            big: tier_is_big(tier),
            count: count.max(1),
            ..BannerEntry::default()
        }
    }
}

/// `honourEntry`: a title or an aura won, at the top tier; `None` for a word the badge tables do not name.
pub fn honour_entry(is_aura: bool, key: &str) -> Option<BannerEntry> {
    let (name, paint) = if is_aura { aura(key)? } else { (title_badge(key, None)?.def.text, key) };
    let badge = title_badge(paint, None);
    let rgba =
        badge.as_ref().and_then(
            |b| {
                if b.def.gradient.len() > 1 {
                    gradient_at(b.def.gradient, 0.5)
                } else {
                    b.def.rgba
                }
            },
        );
    let kind = if is_aura { "aura" } else { "title" };
    Some(BannerEntry {
        key: format!("honour\u{2}{kind}\u{2}{key}"),
        tier: Some(Rarity::Gilded),
        name: name.into(),
        kicker: honour_kicker(is_aura).into(),
        sub: HONOUR_SUB.into(),
        big: true,
        count: 1,
        honour: Some(Honour { aura: is_aura, key: key.into(), badge, rgba }),
        ..BannerEntry::default()
    })
}

/// A banner standing or waiting.
#[derive(Debug, Clone, PartialEq)]
pub struct Banner {
    pub entry: BannerEntry,
    pub id: u64,
    pub bumps: u32,
    pub left_ms: f64,
    /// Counting down the slide out, once its hold is spent.
    pub out_ms: Option<f64>,
    /// How long it has stood, for the slide in.
    pub age_ms: f64,
}

/// What a frame's landings sound like (`sound`): the top tiers' fanfare, else the codex's chime for a first find.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BannerSound {
    Fanfare,
    Chime,
}

/// `createBannerQueue`: the banners' law.
#[derive(Debug, Clone, Default)]
pub struct BannerQueue {
    seq: u64,
    standing: Vec<Banner>,
    waiting: Vec<Banner>,
}

fn hold_of(e: &BannerEntry) -> f64 {
    if e.big {
        LOOT_BANNER_BIG_HOLD_MS
    } else {
        LOOT_BANNER_HOLD_MS
    }
}

fn rank(e: &BannerEntry) -> i32 {
    e.tier.map_or(-1, Rarity::rank)
}

impl BannerQueue {
    /// What arrived: a match standing adds its count and restarts its hold; a match waiting adds to it.
    pub fn push(&mut self, entries: Vec<BannerEntry>) -> bool {
        let mut added = false;
        for e in entries {
            if e.key.is_empty() || e.count == 0 {
                continue;
            }
            if let Some(s) = self.standing.iter_mut().find(|c| c.entry.key == e.key && c.out_ms.is_none()) {
                s.entry.count += e.count;
                s.left_ms = hold_of(&s.entry);
                s.bumps += 1;
                s.entry.codex |= e.codex;
                added = true;
                continue;
            }
            if let Some(w) = self.waiting.iter_mut().find(|c| c.entry.key == e.key) {
                w.entry.count += e.count;
                w.entry.codex |= e.codex;
                added = true;
                continue;
            }
            self.seq += 1;
            self.waiting.push(Banner { entry: e, id: self.seq, bumps: 0, left_ms: 0.0, out_ms: None, age_ms: 0.0 });
            added = true;
        }
        // a stable sort: one tier keeps its arrival order
        self.waiting.sort_by_key(|b| -rank(&b.entry));
        self.waiting.truncate(LOOT_BANNER_PENDING_MAX);
        added
    }

    /// The frame's clock: holds run down, slides run out, and the waiting take free places unless `can_enter` says
    /// the piece is no longer held. Answers the banners that entered and the ids whose slide out ended.
    pub fn tick(&mut self, ms: f64, can_enter: &dyn Fn(&BannerEntry) -> bool) -> (Vec<Banner>, Vec<u64>) {
        let step = if ms.is_finite() { ms.max(0.0) } else { 0.0 };
        for c in &mut self.standing {
            c.age_ms += step;
            match c.out_ms.as_mut() {
                Some(out) => *out -= step,
                None => {
                    c.left_ms -= step;
                    if c.left_ms <= 0.0 {
                        c.out_ms = Some(LOOT_BANNER_SLIDE_MS);
                    }
                }
            }
        }
        let gone: Vec<u64> =
            self.standing.iter().filter(|c| c.out_ms.is_some_and(|o| o <= 0.0)).map(|c| c.id).collect();
        self.standing.retain(|c| !gone.contains(&c.id));
        let mut entered = Vec::new();
        while !self.waiting.is_empty() && self.standing.iter().filter(|c| c.out_ms.is_none()).count() < LOOT_BANNERS_MAX
        {
            let mut e = self.waiting.remove(0);
            if !can_enter(&e.entry) {
                continue;
            }
            e.left_ms = hold_of(&e.entry);
            e.out_ms = None;
            e.age_ms = 0.0;
            self.standing.insert(0, e.clone());
            entered.push(e);
        }
        (entered, gone)
    }

    pub fn standing(&self) -> &[Banner] {
        &self.standing
    }

    pub fn pending(&self) -> &[Banner] {
        &self.waiting
    }

    pub fn len(&self) -> usize {
        self.standing.len() + self.waiting.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn clear(&mut self) {
        self.standing.clear();
        self.waiting.clear();
    }
}

/// `bannerLayout`: the stack's top and how many show. `notice` is the notices' stack (top, bottom) in the way.
pub fn banner_layout(
    base: f64,
    notice: Option<(f64, f64)>,
    lower: f64,
    heights: &[f64],
    gap: f64,
    card_gap: f64,
) -> (f64, usize) {
    let total =
        |n: usize| if n > 0 { dfo_js::sum(heights[..n].iter().copied()) + (n - 1) as f64 * card_gap } else { 0.0 };
    let mut top = if base.is_finite() { base } else { 0.0 };
    let mut shown = heights.len();
    if let Some((nt, nb)) = notice.filter(|(t, b)| t.is_finite() && b.is_finite() && b > t) {
        if top < nb + gap && top + total(shown) > nt - gap {
            top = nb + gap;
        }
    }
    if lower.is_finite() {
        while shown > 1 && top + total(shown) > lower {
            shown -= 1;
        }
    }
    (top, shown)
}

/// The banners on the screen: the queue and the frame.
#[derive(Debug, Clone, Default)]
pub struct LootBanners {
    pub queue: BannerQueue,
}

/// A banner's height at HUD scale 1.
pub fn banner_height(e: &BannerEntry) -> f64 {
    if e.big {
        LOOT_BANNER_BIG_ICON_BOX + 6.0 + 16.0 + 4.0
    } else {
        LOOT_BANNER_ICON_BOX + 6.0 + 10.0 + 4.0
    }
}

impl LootBanners {
    /// One frame: the clock runs `dt_ms`, the waiting enter, and the stack is drawn at the window's right. `notice` is
    /// the notices' stack in window pixels. Answers the sound the landings make.
    #[allow(clippy::too_many_arguments)]
    pub fn frame(
        &mut self,
        out: &mut Quads,
        font: &Font,
        dt_ms: f64,
        width: f64,
        height: f64,
        hud_scale: f64,
        notice: Option<(f64, f64)>,
        still_held: &dyn Fn(&BannerEntry) -> bool,
    ) -> Option<BannerSound> {
        let (entered, _) = self.queue.tick(dt_ms, &|e| e.honour.is_some() || still_held(e));
        let sound = if entered.iter().any(|e| e.entry.big) {
            Some(BannerSound::Fanfare)
        } else if entered.iter().any(|e| e.entry.codex) {
            Some(BannerSound::Chime)
        } else {
            None
        };
        let k = hud_scale;
        let banners = self.queue.standing();
        let heights: Vec<f64> = banners.iter().map(|b| banner_height(&b.entry) * k).collect();
        let (top, shown) = banner_layout(
            height * 0.6,
            notice,
            height - LOOT_BANNER_GAP,
            &heights,
            LOOT_BANNER_GAP,
            LOOT_BANNER_CARD_GAP * k,
        );
        let w = (360.0 * k).min(width - 24.0);
        let mut y = top;
        for (b, h) in banners.iter().zip(&heights).take(shown) {
            // the slide: in from past the right edge, and out the same way
            let t = match b.out_ms {
                Some(o) => (o / LOOT_BANNER_SLIDE_MS).clamp(0.0, 1.0),
                None => (b.age_ms / LOOT_BANNER_SLIDE_MS).clamp(0.0, 1.0),
            };
            let ease = 1.0 - (1.0 - t).powi(3);
            let x = width - 12.0 * k - w + (1.0 - ease) * (w + 24.0 * k);
            draw_banner(out, font, &b.entry, [x.round(), y.round(), w.round(), h.round()], k, ease);
            y += h + LOOT_BANNER_CARD_GAP * k;
        }
        sound
    }
}

fn rect(out: &mut Quads, x: f64, y: f64, w: f64, h: f64, color: [f64; 4]) {
    if w > 0.0 && h > 0.0 {
        out.push(Quad { tex: None, x, y, w, h, uv: FULL_UV, color });
    }
}

fn draw_banner(out: &mut Quads, font: &Font, e: &BannerEntry, r: [f64; 4], k: f64, alpha: f64) {
    use tones::*;
    let a = |c: [f64; 4]| [c[0], c[1], c[2], c[3] * alpha];
    let tier = e.tier.unwrap_or(Rarity::Rare);
    let [rar, rar_hi, rar_lo] = e.honour.as_ref().and_then(|h| h.rgba).map_or(tier.colours(), honour_vars);
    let edge = if e.big { 8.0 } else { 5.0 } * k;
    stone_frame(out, r, 2.0 * k, GROUND, [STONE_LIT, rar, STONE_DARK, STONE_MID], alpha);
    // the right edge is wider, in the tier's colour, with its light washing left over the ground
    rect(out, r[0] + r[2] - edge, r[1], edge, r[3], a(rar));
    for i in 0..24 {
        let f = i as f64 / 24.0;
        let wash = [rar[0], rar[1], rar[2], 0.22 * (1.0 - f) * alpha];
        rect(
            out,
            r[0] + r[2] - edge - (i + 1) as f64 * r[2] * 0.62 / 24.0,
            r[1] + 2.0 * k,
            r[2] * 0.62 / 24.0,
            r[3] - 4.0 * k,
            wash,
        );
    }
    let ib = if e.big { LOOT_BANNER_BIG_ICON_BOX } else { LOOT_BANNER_ICON_BOX } * k;
    let pad = if e.big { 7.0 } else { 5.0 } * k;
    let (ix, iy) = (r[0] + pad, r[1] + (r[3] - ib - 6.0 * k) / 2.0);
    let well = ib + 6.0 * k;
    rect(out, ix, iy, well, well, a(rar_hi));
    rect(out, ix + 2.0 * k, iy + 2.0 * k, well - 2.0 * k, well - 2.0 * k, a(rar_lo));
    rect(out, ix + 2.0 * k, iy + 2.0 * k, well - 4.0 * k, well - 4.0 * k, a([0.0, 0.0, 0.0, 0.5]));
    if let Some(art) = e.icon {
        draw_fitted(out, art, ix + 3.0 * k, iy + 3.0 * k, ib, 2.0 * k, alpha);
    }
    if let Some(h) = &e.honour {
        // a whole number of pixels a cell of the mark's 16-cell grid
        let cell = ((ib / 16.0).floor()).max(1.0);
        let (mx, my) =
            ((ix + 3.0 * k + (ib - 16.0 * cell) / 2.0).round(), (iy + 3.0 * k + (ib - 16.0 * cell) / 2.0).round());
        for [x, y, w, hh] in honour_mark(h.aura) {
            rect(out, mx + x * cell, my + y * cell, w * cell, hh * cell, a(rar));
        }
    }
    let tx = ix + well + if e.big { 12.0 } else { 10.0 } * k;
    let room = r[0] + r[2] - edge - 6.0 * k - tx;
    let fh = font.fnt.fixed_height as f64;
    let shadowed = |out: &mut Quads, t: &str, x: f64, y: f64, s: f64, c: [f64; 4]| {
        let t = bitmap_text(t);
        draw_text(out, font, &t, x + k, y + k, s, a(OUTLINE));
        draw_text(out, font, &t, x, y, s, a(c))
    };
    let ks = TEXT_SCALE * k * if e.big { 11.0 } else { 10.0 } / 14.0;
    let ns = TEXT_SCALE * k * if e.big { 20.0 } else { 16.0 } / 14.0;
    let ss = TEXT_SCALE * k * 11.0 / 14.0;
    let lines = fh * ks + fh * ns + if e.sub.is_empty() { 0.0 } else { fh * ss } + 4.0 * k;
    let lines = lines + if e.codex { fh * ss + 6.0 * k } else { 0.0 };
    let mut y = r[1] + ((r[3] - lines) / 2.0).max(2.0 * k);
    let kicker = e.kicker.to_uppercase();
    let kw = shadowed(out, &kicker, tx, y, ks, rar_hi);
    let pip = (3.0 * k).round().max(2.0);
    for i in 0..tier.pips(e.exalted) {
        let px = tx + kw + 6.0 * k + i as f64 * (pip + 2.0 * k);
        rect(out, px, y + (fh * ks - pip) / 2.0, pip, pip, a(rar));
    }
    y += fh * ks + 2.0 * k;
    let count = count_text(e.count);
    let cs = TEXT_SCALE * k * 12.0 / 14.0;
    let cw = measure_text(&font.fnt, &bitmap_text(&count)) * cs;
    let name = dfo_ui::page::fit(font, &bitmap_text(&e.name), (room - cw - 6.0 * k) / ns);
    let nw = match e.honour.as_ref().and_then(|h| h.badge.clone()) {
        Some(mut badge) => {
            badge.text = name;
            let mut q = Quads::new();
            let w = draw_title(&mut q, font, &badge, tx, y, ns);
            out.extend(q.into_iter().map(|mut quad| {
                quad.color[3] *= alpha;
                quad
            }));
            w
        }
        None => shadowed(out, &name, tx, y, ns, rar),
    };
    if !count.is_empty() {
        shadowed(out, &count, tx + nw + 6.0 * k, y + (fh * ns - fh * cs), cs, BRASS_HI);
    }
    y += fh * ns + 2.0 * k;
    if !e.sub.is_empty() {
        let sub = dfo_ui::page::fit(font, &bitmap_text(&e.sub), room / ss);
        shadowed(out, &sub, tx, y, ss, STONE_HI);
        y += fh * ss + 2.0 * k;
    }
    if e.codex {
        let cw = measure_text(&font.fnt, &CODEX_WORDS.to_uppercase()) * ss * 0.82;
        rect(out, tx, y + 2.0 * k, cw + 10.0 * k, fh * ss * 0.82 + 4.0 * k, a(BRASS));
        rect(out, tx + k, y + 3.0 * k, cw + 8.0 * k, fh * ss * 0.82 + 2.0 * k, a(GROUND));
        shadowed(out, &CODEX_WORDS.to_uppercase(), tx + 5.0 * k, y + 4.0 * k, ss * 0.82, BRASS_HI);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(key: &str, tier: Rarity) -> BannerEntry {
        BannerEntry::item(key, tier, key, tier.label(), "Longsword", 1)
    }

    #[test]
    fn queue_orders_holds_and_slides() {
        let mut q = BannerQueue::default();
        q.push(vec![item("a", Rarity::Rare), item("b", Rarity::Legendary), item("c", Rarity::Rare)]);
        q.push(vec![item("d", Rarity::Gilded), item("a", Rarity::Rare)]);
        let order: Vec<&str> = q.pending().iter().map(|b| b.entry.key.as_str()).collect();
        assert_eq!(order, ["d", "b", "a", "c"]);
        assert_eq!(q.pending()[2].entry.count, 2);
        let (entered, _) = q.tick(0.0, &|_| true);
        assert_eq!(entered.len(), LOOT_BANNERS_MAX);
        assert_eq!(q.standing()[0].entry.key, "a", "the newest stands first");
        q.push(vec![item("b", Rarity::Legendary)]);
        assert_eq!((q.standing()[1].entry.count, q.standing()[1].bumps), (2, 1));
        // a and b go out, and c takes a place they free
        let (entered, gone) = q.tick(LOOT_BANNER_HOLD_MS, &|_| true);
        assert!(gone.is_empty());
        assert_eq!(entered.iter().map(|b| b.entry.key.as_str()).collect::<Vec<_>>(), ["c"]);
        let out: Vec<&str> = q.standing().iter().filter(|b| b.out_ms.is_some()).map(|b| b.entry.key.as_str()).collect();
        assert_eq!(out, ["a", "b"]);
        let (_, gone) = q.tick(LOOT_BANNER_SLIDE_MS, &|_| true);
        assert_eq!(gone.len(), 2);
        let mut q = BannerQueue::default();
        q.push(vec![item("e", Rarity::Rare)]);
        let (entered, _) = q.tick(0.0, &|_| false);
        assert!(entered.is_empty() && q.is_empty(), "a piece no longer held is dropped");
        assert!(tier_is_big(Rarity::Aetheric) && !tier_is_big(Rarity::Legendary));
        assert!(tier_announces(Rarity::Rare) && !tier_announces(Rarity::Magic));
    }

    #[test]
    fn layout_and_honours() {
        assert_eq!(banner_layout(100.0, None, f64::INFINITY, &[50.0, 50.0], 10.0, 8.0), (100.0, 2));
        assert_eq!(banner_layout(100.0, Some((80.0, 140.0)), f64::INFINITY, &[50.0], 10.0, 8.0), (150.0, 1));
        assert_eq!(banner_layout(100.0, None, 160.0, &[50.0, 50.0], 10.0, 8.0), (100.0, 1));
        let h = honour_entry(false, "founder").unwrap();
        assert_eq!((h.name.as_str(), h.kicker.as_str(), h.tier), ("Founder", "New Title", Some(Rarity::Gilded)));
        let a = honour_entry(true, "dagonfire").unwrap();
        assert_eq!(a.name, "Dagon's Fire");
        assert!(a.honour.unwrap().rgba.is_some());
        assert!(honour_entry(true, "nothing").is_none());
        assert_eq!(count_text(3), "×3");
    }
}
