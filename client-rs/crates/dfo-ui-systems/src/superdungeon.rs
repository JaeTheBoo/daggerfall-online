//! The Abyss Dungeon's HUD (`src/ui/superDungeon`): the Brass Remnant's bar (`src/ui/superDungeon/sdRemnantBar.js`), the Hour's marks card
//! (`src/ui/superDungeon/sdMarksView.js`), the title card (`src/ui/superDungeon/sdTitleCard.js`) and the map ring's colours (`src/ui/superDungeon/sdMapMark.js`).
//!
//! The boss bar itself is the gate's (`src/ui/gate/gateBossBar.js` draws it in the JS); [`BossBar`] is its model, which
//! the Remnant, the star master ([`crate::starfall`]) and the Tonal Warden ([`crate::ketch`]) all fill, and
//! [`draw_boss_bar`] draws it on the classic screen. The fight's rules (each blow's wind-up, the phases' thresholds, the
//! Echoes' pair window) are the fight link's: the caller hands them resolved in [`RemnantFight`]. Nothing here decides
//! a blow or its damage. The signs' SVG paths (`SD_MARK_ICONS`) are not drawn: the card names each mark in words.

use dfo_ui::native::{draw_rect, native_metrics, Metrics, DEFAULT_TEXT_COLOR};
use dfo_ui::page::{fit, BAR_BG, DIM_COLOR};
use dfo_ui::text::{shadow_text, Font, Label};
use dfo_ui::Quads;

use crate::card::{draw_card, CardLine};
use dfo_ui::page::Tone;

/// A CSS `#rrggbb` as an RGBA colour (opaque); a malformed one is white.
pub fn css(hex: &str) -> [f64; 4] {
    let h = hex.trim_start_matches('#');
    let c = |i: usize| h.get(i..i + 2).and_then(|s| u8::from_str_radix(s, 16).ok()).map_or(1.0, |v| v as f64 / 255.0);
    if h.len() != 6 {
        return [1.0; 4];
    }
    [c(0), c(2), c(4), 1.0]
}

/// The map ring's ink, the fill under it and the legend's word (`src/ui/superDungeon/sdMapMark.js`).
pub const SD_RING_MAP_CSS: &str = "#e8b24a";
pub const SD_FILL_RGBA: [f64; 4] = [232.0 / 255.0, 178.0 / 255.0, 74.0 / 255.0, 0.16];
pub const SD_LEGEND_TEXT: &str = "Abyss Dungeon";

/// A blow's call on the bar: its words in its colour and its wind-up's share (`None` for a plain line).
#[derive(Debug, Clone, PartialEq)]
pub struct Callout {
    pub text: String,
    pub color: [f64; 4],
    pub t: Option<f64>,
    /// A blow the whole arena must answer (the Reset, the End, the Keel-Song): drawn in the warning colour.
    pub dagon: bool,
}

/// The gate bar's model (`remnantBarModel`, `starBarModel`, `wardenBarModel` all answer this shape).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BossBar {
    pub ring: [f64; 4],
    pub name: String,
    pub title: String,
    pub frac: f64,
    /// The thresholds drawn on the bar, as shares of its health.
    pub marks: Vec<f64>,
    pub spent: Vec<bool>,
    pub warded: bool,
    pub warded_text: Option<String>,
    pub fallen: bool,
    pub fallen_text: String,
    pub callout: Option<Callout>,
    pub wrath: Option<String>,
    pub wrath_near: bool,
    pub fighters: u32,
    pub fighters_line: String,
    pub host: Option<String>,
    pub host_near: bool,
    pub reckon_in: Option<String>,
    pub alpha: f64,
    pub low: bool,
}

/// `countdownText` (`src/net/gate/gateLaw.js`): "m:ss", rounded up to the second.
pub fn countdown_text(ms: f64) -> String {
    let s = (if ms.is_finite() { ms } else { 0.0 } / 1000.0).ceil().max(0.0) as i64;
    format!("{}:{:02}", s / 60, s % 60)
}

/// The fall's hold and fade (`src/ui/gate/gateBossBar.js`) and the low-health line (`src/world/gate/gateBoss.js`).
pub const FELL_HOLD_MS: f64 = 1200.0;
pub const FELL_FADE_MS: f64 = 500.0;
pub const LOW_HEALTH: f64 = 0.1;

/// The fall's fade, as the bars round it (to the twentieth).
pub fn fell_alpha(fell_at: Option<f64>, now: f64, hold: f64, fade: f64) -> f64 {
    let a = match fell_at {
        Some(at) => (1.0 - ((now - at).max(0.0) - hold) / fade).clamp(0.0, 1.0),
        None => 1.0,
    };
    (a * 20.0).round() / 20.0
}

/// A wind-up's share at `now`, whole once it lands.
pub fn windup_share(at: f64, windup: f64, now: f64) -> f64 {
    if windup > 0.0 {
        ((now - (at - windup)) / windup).clamp(0.0, 1.0)
    } else {
        1.0
    }
}

// ---- the Brass Remnant (src/ui/superDungeon/sdRemnantBar.js) ----

/// `SD_BAR_CSS`, by blow key.
pub fn sd_bar_css(key: &str) -> [f64; 4] {
    css(match key {
        "stomp" => "#ffb347",
        "hand" => "#ffd27a",
        "volley" => "#ff8a4c",
        "pulse" => "#7fffa0",
        "reset" => "#9cffc8",
        "end" => "#ff6a5a",
        "stun" => "#fff2a6",
        "ward" => "#f0c060",
        _ => "#e8c060",
    })
}

/// `SD_PHASE_AT` and `SD_PHASE_NAMES` (`src/net/superDungeon/sdRemnant.js`).
pub const SD_PHASE_AT: [f64; 2] = [0.7, 0.35];
pub const SD_PHASE_NAMES: [&str; 3] = ["The Walking Hour", "The Dragon Break", "The Last Moment"];
/// The Hour's end counts down this close to it, and pulses in its last minute; an Echo's rising pulses its last 5 s.
pub const SD_ENDS_WARN_MS: f64 = 5.0 * 60.0 * 1000.0;
pub const SD_ENDS_NEAR_MS: f64 = 60.0 * 1000.0;
pub const SD_ECHO_RISE_NEAR_MS: f64 = 5000.0;

/// `SD_BAR_TEXT`.
pub mod sd_text {
    pub const NAME: &str = "The Brass Remnant";
    pub const OUTSIDE: &str = "Outside time. Strike the Echoes";
    pub const ENDED: &str = "The Hour has ended";
    pub const UNDONE: &str = "Undone";
    pub fn stirs(secs: i64) -> String {
        format!("It stirs - {secs}s")
    }
    pub fn returns(secs: i64) -> String {
        format!("It returns - {secs}s")
    }
    pub fn rises(e: usize, secs: i64) -> String {
        format!("{} rises - {secs}s", if e == 0 { "Gold" } else { "Silver" })
    }
    pub fn rises_in(secs: i64) -> String {
        format!("rises in {secs}s")
    }
    pub fn stunned(secs: i64) -> String {
        format!("Stunned - {secs}s")
    }
    pub fn reset(left: usize, n: usize, secs: i64) -> String {
        format!("The Reset - {left} of {n} {} - {secs}s", if n == 1 { "Heart" } else { "Hearts" })
    }
    pub fn echo(e: usize, name: &str) -> String {
        format!("{} Echo: {name}", if e == 0 { "Gold" } else { "Silver" })
    }
    pub fn echoes(g: &str, s: &str) -> String {
        format!("Gold {g} - Silver {s}")
    }
    pub fn echo_left(h: f64, m: f64) -> String {
        if h > 0.0 {
            format!("{}%", ((h / m.max(1.0)) * 100.0).round().max(1.0))
        } else {
            "fallen".into()
        }
    }
    pub fn reset_in(left: &str) -> String {
        format!("The Reset in {left}")
    }
    pub fn ends_in(left: &str) -> String {
        format!("The Hour ends in {left}")
    }
    pub fn fighters(n: u32) -> String {
        if n == 1 {
            "1 in the arena".into()
        } else {
            format!("{n} in the arena")
        }
    }
}

/// One blow as the fight link resolves it: its name and colour key, when it lands, its wind-up for the body that
/// throws it, and whether it is done (`sdBlowDone`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Blow {
    pub name: String,
    pub key: String,
    pub at: f64,
    pub windup: f64,
    pub done: bool,
    /// The Reset (its call counts the Hearts).
    pub reset: bool,
}

/// A Gold or Silver Echo: its health, when it fell (0 standing) and its blow.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Echo {
    pub h: f64,
    pub m: f64,
    pub dn: f64,
    pub atk: Option<Blow>,
}

/// The fight `s` (`SdFightState`) with its rules resolved by the link.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RemnantFight {
    pub fi: u32,
    pub lost: bool,
    pub fell_at: Option<f64>,
    pub h: f64,
    pub m: f64,
    /// Asleep until; outside time until; stunned until (relay ms).
    pub op: f64,
    pub ou: f64,
    pub su: f64,
    pub ph: u32,
    pub rem: Option<Blow>,
    pub ec: Vec<Echo>,
    pub clk: Option<Blow>,
    /// The Hearts: `(standing, of)` while the Reset winds up.
    pub hearts: Option<(usize, usize)>,
    pub ends: f64,
    pub ended: bool,
    /// The next Reset (relay ms), 0 for none.
    pub rk: f64,
    pub n: u32,
    /// The Dragon Break's pair window (`sdProfileOf(s).pairMs`).
    pub pair_ms: f64,
    /// `sdHourOver(s, now)`.
    pub hour_over: bool,
}

fn plain(text: String, color: [f64; 4]) -> Option<Callout> {
    Some(Callout { text, color, t: None, dagon: false })
}

fn call_of(b: &Blow, now: f64, text: Option<String>, dagon: bool) -> Option<Callout> {
    Some(Callout {
        text: text.unwrap_or_else(|| b.name.clone()),
        color: sd_bar_css(&b.key),
        t: Some(windup_share(b.at, b.windup, now)),
        dagon,
    })
}

fn secs(ms: f64) -> i64 {
    (ms / 1000.0).ceil() as i64
}

/// `remnantBarModel(s, now)`.
pub fn remnant_bar_model(s: &RemnantFight, now: f64) -> Option<BossBar> {
    if s.fi == 0 || s.lost {
        return None;
    }
    let fell = s.fell_at.is_some();
    let frac = if fell {
        0.0
    } else if s.m > 0.0 {
        (s.h / s.m).clamp(0.0, 1.0)
    } else {
        1.0
    };
    let asleep = now < s.op;
    let outside = s.ph == 2 || now < s.ou;
    let stunned = !fell && now < s.su;
    let live = |b: &Option<Blow>| b.as_ref().filter(|b| !b.done).cloned();
    let dagon = |b: &Blow| b.reset || b.key == "end";
    let rise_in = |e: &Echo| (e.h <= 0.0 && e.dn > 0.0).then(|| (e.dn + s.pair_ms - now).max(0.0));
    let mut callout = None;
    if !fell {
        let rem = live(&s.rem);
        let echo = s.ec.iter().enumerate().find_map(|(i, e)| {
            (e.h > 0.0).then(|| e.atk.as_ref().filter(|b| !b.done).map(|b| (i, b.clone()))).flatten()
        });
        let clk = live(&s.clk);
        let fallen = if s.ph == 2 { s.ec.iter().position(|e| e.h <= 0.0 && e.dn > 0.0) } else { None };
        callout = if asleep {
            plain(sd_text::stirs(secs(s.op - now)), sd_bar_css("ward"))
        } else if let (Some(r), Some((left, n))) = (rem.as_ref().filter(|r| r.reset && now < r.at), s.hearts) {
            call_of(r, now, Some(sd_text::reset(left, n, secs(r.at - now))), true)
        } else if let Some(r) = rem.as_ref().filter(|r| s.ph != 2 && now < r.at) {
            call_of(r, now, None, dagon(r))
        } else if let Some((e, b)) = echo.as_ref().filter(|(_, b)| now < b.at) {
            call_of(b, now, Some(sd_text::echo(*e, &b.name)), dagon(b))
        } else if let Some(c) = clk.as_ref() {
            call_of(c, now, None, dagon(c))
        } else if stunned {
            plain(sd_text::stunned(secs(s.su - now)), sd_bar_css("stun"))
        } else if let Some(r) = rem.as_ref().filter(|_| s.ph != 2) {
            call_of(r, now, None, dagon(r))
        } else if let Some((e, b)) = echo.as_ref() {
            call_of(b, now, Some(sd_text::echo(*e, &b.name)), dagon(b))
        } else if let Some(f) = fallen {
            plain(sd_text::rises(f, secs(s.ec[f].dn + s.pair_ms - now).max(0)), sd_bar_css("ward"))
        } else if s.ph == 2 {
            plain(sd_text::OUTSIDE.into(), sd_bar_css("ward"))
        } else if outside {
            plain(sd_text::returns(secs(s.ou - now).max(0)), sd_bar_css("ward"))
        } else {
            None
        };
    }
    let to_end = if s.ends.is_finite() && s.ends > 0.0 { s.ends - now } else { f64::INFINITY };
    let ec = (!fell && s.ph == 2 && s.ec.len() >= 2).then_some(&s.ec);
    let chip = |e: &Echo| match rise_in(e) {
        None => sd_text::echo_left(e.h, e.m),
        Some(r) => sd_text::rises_in(secs(r)),
    };
    let reset_coming =
        !fell && !s.ended && s.ph >= 3 && s.rk > now && !s.rem.as_ref().is_some_and(|r| r.reset && !r.done);
    Some(BossBar {
        ring: sd_bar_css("ring"),
        name: sd_text::NAME.into(),
        title: SD_PHASE_NAMES.get((s.ph as usize).wrapping_sub(1)).copied().unwrap_or("").into(),
        frac,
        marks: SD_PHASE_AT.to_vec(),
        spent: (0..SD_PHASE_AT.len()).map(|i| s.ph as usize > i + 1).collect(),
        warded: !fell && (asleep || outside),
        warded_text: None,
        fallen: fell,
        fallen_text: sd_text::UNDONE.into(),
        callout,
        wrath: if fell {
            None
        } else if s.hour_over {
            Some(sd_text::ENDED.into())
        } else if to_end <= SD_ENDS_WARN_MS {
            Some(sd_text::ends_in(&countdown_text(to_end)))
        } else {
            None
        },
        wrath_near: !fell && (s.ended || to_end <= SD_ENDS_NEAR_MS),
        fighters: s.n,
        fighters_line: sd_text::fighters(s.n),
        host: ec.map(|ec| sd_text::echoes(&chip(&ec[0]), &chip(&ec[1]))),
        host_near: ec.is_some_and(|ec| ec.iter().any(|e| rise_in(e).is_some_and(|r| r <= SD_ECHO_RISE_NEAR_MS))),
        reckon_in: reset_coming.then(|| sd_text::reset_in(&countdown_text(s.rk - now))),
        alpha: fell_alpha(s.fell_at, now, FELL_HOLD_MS, FELL_FADE_MS),
        low: !fell && frac > 0.0 && frac < LOW_HEALTH,
    })
}

/// The bar's rect on the 320x200 screen (top centre, the gate bar's place).
pub const BAR_RECT: [f64; 4] = [70.0, 14.0, 180.0, 4.0];

fn faded(mut c: [f64; 4], a: f64) -> [f64; 4] {
    c[3] *= a;
    c
}

/// Draws the boss bar: its name, the bar with its phase marks, its title, the call, and the lines under it.
pub fn draw_boss_bar(out: &mut Quads, b: &BossBar, width: f64, height: f64, font: &Font) -> Metrics {
    let m = native_metrics(width, height);
    let a = b.alpha;
    let [x, y, w, h] = BAR_RECT;
    let label = |color: [f64; 4]| Label {
        color: faded(color, a),
        shadow: faded(dfo_ui::native::DEFAULT_SHADOW_COLOR, a),
        center_in: Some(w),
        ..Label::default()
    };
    shadow_text(out, font, &fit(font, &crate::questlines::fold(&b.name), w), m, x, y - 9.0, label(b.ring));
    draw_rect(out, m, x - 1.0, y - 1.0, w + 2.0, h + 2.0, faded(BAR_BG, a));
    let fill = if b.fallen {
        DIM_COLOR
    } else if b.warded {
        [0.94, 0.75, 0.38, 1.0]
    } else if b.low {
        [0.95, 0.25, 0.2, 1.0]
    } else {
        [0.8, 0.15, 0.1, 1.0]
    };
    draw_rect(out, m, x, y, w * b.frac.clamp(0.0, 1.0), h, faded(fill, a));
    for (i, at) in b.marks.iter().enumerate() {
        let c = if b.spent.get(i).copied().unwrap_or(false) { DIM_COLOR } else { b.ring };
        draw_rect(out, m, x + w * at, y - 1.0, 1.0, h + 2.0, faded(c, a));
    }
    let mut ly = y + h + 2.0;
    let sub = if b.fallen {
        b.fallen_text.clone()
    } else if b.warded {
        b.warded_text.clone().unwrap_or_else(|| b.title.clone())
    } else {
        b.title.clone()
    };
    shadow_text(out, font, &fit(font, &crate::questlines::fold(&sub), w), m, x, ly, label(DIM_COLOR));
    ly += 9.0;
    if let Some(c) = &b.callout {
        let color = if c.dagon { [1.0, 0.42, 0.35, 1.0] } else { c.color };
        shadow_text(out, font, &fit(font, &crate::questlines::fold(&c.text), w), m, x, ly, label(color));
        ly += 8.0;
        if let Some(t) = c.t {
            draw_rect(out, m, x + w * 0.25, ly, w * 0.5 * t.clamp(0.0, 1.0), 1.0, faded(color, a));
        }
        ly += 2.0;
    }
    for (line, near) in [(&b.host, b.host_near), (&b.wrath, b.wrath_near), (&b.reckon_in, false)] {
        if let Some(t) = line {
            let c = if near { [1.0, 0.42, 0.35, 1.0] } else { DEFAULT_TEXT_COLOR };
            shadow_text(out, font, &fit(font, &crate::questlines::fold(t), w), m, x, ly, label(c));
            ly += 9.0;
        }
    }
    if !b.fallen && b.fighters > 0 {
        shadow_text(out, font, &fit(font, &crate::questlines::fold(&b.fighters_line), w), m, x, ly, label(DIM_COLOR));
    }
    m
}

// ---- the Hour's marks (src/ui/superDungeon/sdMarksView.js) ----

/// `SD_ELEMENT_WORD`.
pub fn sd_element_word(el: &str) -> &'static str {
    match el {
        "fire" => "Fire",
        "frost" => "Frost",
        "shock" => "Lightning",
        "poison" => "Poison",
        _ => "Magic",
    }
}

/// `SD_MARK_TIPS`: how to meet each mark.
pub fn sd_mark_tip(id: &str) -> &'static str {
    match id {
        "daggerfall" => "Its Stomp's ring reaches the rim. Jump it.",
        "sentinel" => "Spread out; its brass burns long.",
        "wayrest" => "Its Hand reaches three quarters round. Keep a pillar near.",
        "orsinium" => "It closes fast; give its Stomp a wider berth.",
        "underking" => "Heal between Pulses; they come quicker.",
        "blades" => "Fell Gold and Silver within 10 seconds of each other.",
        "brazen" => "Bring more damage.",
        "quickened" => "Move at the word, before the fill.",
        "short" => "Fell it in 12 minutes.",
        "hardened" => "Bring everyone to the Hearts.",
        "burning" => "Fight clear of the brass.",
        "fraying" => "Learn the gearing before you spend turns.",
        "restless" => "Heal after every Pulse.",
        "unending" => "Keep near the Hearts' ring.",
        "twin" => "Keep a pillar between you and the pair.",
        _ => "",
    }
}

/// `sdEndingEpithet`.
pub fn sd_ending_epithet(stone: &str) -> String {
    format!("Keeper of the Ending of {stone}")
}

/// The aspect's tip: resist its element, then the Ending's own advice.
pub fn sd_aspect_tip(element: &str, id: &str) -> String {
    let word = sd_element_word(element);
    let resist = if word == "Lightning" { "shock".to_string() } else { word.to_lowercase() };
    format!("Resist {resist} to blunt its own blows and brass. {}", sd_mark_tip(id))
}

/// One mark as the card shows it: its name, what it does and how to meet it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SdMark {
    pub id: String,
    pub name: String,
    pub text: String,
    pub tip: String,
    pub color: Option<[f64; 4]>,
}

/// `SD_MARKS_CARD_TEXT` and the card's span.
pub const SD_MARKS_TITLE: &str = "The Hour's Marks";
pub fn sd_marks_sub(stone: &str) -> String {
    format!("The Brass Remnant keeps the Ending of {stone}")
}
pub const SD_MARKS_ARRIVE_MS: f64 = 9000.0;
pub const SD_MARKS_FADE_MS: f64 = 700.0;

/// The card in `sdMarksCardModel`'s two modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarksMode {
    Arrive,
    Gate,
}

/// `sdMarksCardModel`'s alpha: from `since` the card stands SD_MARKS_ARRIVE_MS (its last SD_MARKS_FADE_MS a fade);
/// at the gate it stands while the player does. `None` once gone.
pub fn sd_marks_alpha(mode: MarksMode, since: f64, now: f64) -> Option<f64> {
    if mode == MarksMode::Gate {
        return Some(1.0);
    }
    let age = now - since;
    if !(0.0..SD_MARKS_ARRIVE_MS).contains(&age) {
        return None;
    }
    let a = (age / 250.0).min((SD_MARKS_ARRIVE_MS - age) / SD_MARKS_FADE_MS).min(1.0);
    Some((a * 100.0).round() / 100.0)
}

/// A card's lines folded to the classic font and wrapped to a card `w` wide, so no line is cut; gauge lines stay whole.
pub fn wrap_card(font: &Font, lines: Vec<CardLine>, w: f64) -> Vec<CardLine> {
    let inner = w - crate::card::PAD * 2.0;
    lines
        .into_iter()
        .flat_map(|l| {
            if l.bar.is_some() {
                return vec![CardLine { text: crate::questlines::fold(&l.text), ..l }];
            }
            dfo_ui::text::wrap_text(&font.fnt, &crate::questlines::fold(&l.text), inner)
                .into_iter()
                .map(|t| CardLine::new(t, l.tone))
                .collect()
        })
        .collect()
}

/// The marks card, low on the right (clear of the crosshair): the title, the Ending's line, its aspect and each trial.
pub fn draw_marks_card(
    out: &mut Quads,
    stone: &str,
    aspect: &SdMark,
    trials: &[SdMark],
    width: f64,
    height: f64,
    font: &Font,
) {
    let m = native_metrics(width, height);
    let mut lines = vec![
        CardLine::new(SD_MARKS_TITLE, Tone::Title),
        CardLine::new(sd_marks_sub(stone), Tone::Note),
        CardLine::new(&aspect.name, Tone::Good),
        CardLine::new(&aspect.tip, Tone::Plain),
    ];
    for t in trials {
        lines.push(CardLine::new(&t.name, Tone::Bad));
        lines.push(CardLine::new(&t.tip, Tone::Plain));
    }
    let lines = wrap_card(font, lines, 150.0);
    let h = crate::card::card_rect(0.0, 0.0, 150.0, &lines)[3];
    draw_card(out, m, font, 166.0, 196.0 - h, 150.0, &lines);
}

/// The title card's model (`src/ui/gate/gateTitleCard.js titleCardModel`'s).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TitleCard {
    pub kicker: String,
    pub main: String,
    pub color: Option<[f64; 4]>,
    pub sub: String,
    pub alpha: f64,
}

/// `SD_TITLE_BRASS`.
pub const SD_TITLE_BRASS: &str = "#e8c060";

/// `drawSdTitleCard`: the kicker, the main line in its colour (the Hour's brass by default), a rule and the sub, centred
/// a third down the screen.
pub fn draw_title_card(out: &mut Quads, card: &TitleCard, width: f64, height: f64, font: &Font) {
    let m = native_metrics(width, height);
    let a = card.alpha.clamp(0.0, 1.0);
    let label = |color: [f64; 4], scale: f64| Label {
        color: faded(color, a),
        shadow: faded(dfo_ui::native::DEFAULT_SHADOW_COLOR, a),
        center_in: Some(320.0),
        scale,
        ..Label::default()
    };
    let brass = card.color.unwrap_or_else(|| css(SD_TITLE_BRASS));
    shadow_text(out, font, &card.kicker, m, 0.0, 52.0, label(DIM_COLOR, 1.0));
    shadow_text(out, font, &card.main, m, 0.0, 62.0, label(brass, 2.0));
    draw_rect(out, m, 110.0, 82.0, 100.0, 1.0, faded(brass, a));
    shadow_text(out, font, &card.sub, m, 0.0, 86.0, label(DEFAULT_TEXT_COLOR, 1.0));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fight() -> RemnantFight {
        RemnantFight { fi: 1, h: 500.0, m: 1000.0, ph: 1, n: 3, ends: 1e9, pair_ms: 10_000.0, ..Default::default() }
    }

    #[test]
    fn the_remnant_bar_reads_the_fight() {
        let now = 100_000.0;
        assert!(remnant_bar_model(&RemnantFight::default(), now).is_none());
        let mut s = fight();
        s.op = now + 4500.0;
        let b = remnant_bar_model(&s, now).unwrap();
        assert_eq!(b.callout.unwrap().text, "It stirs - 5s");
        assert!(b.warded && b.frac == 0.5 && b.title == "The Walking Hour");
        s.op = 0.0;
        s.rem = Some(Blow {
            name: "Stomp".into(),
            key: "stomp".into(),
            at: now + 1000.0,
            windup: 2000.0,
            ..Default::default()
        });
        let c = remnant_bar_model(&s, now).unwrap().callout.unwrap();
        assert_eq!((c.text.as_str(), c.t), ("Stomp", Some(0.5)));
        s.ph = 2;
        s.rem = None;
        s.ec = vec![
            Echo { h: 0.0, m: 100.0, dn: now - 3000.0, atk: None },
            Echo { h: 40.0, m: 100.0, dn: 0.0, atk: None },
        ];
        let b = remnant_bar_model(&s, now).unwrap();
        assert_eq!(b.callout.unwrap().text, "Gold rises - 7s");
        assert_eq!(b.host.as_deref(), Some("Gold rises in 7s - Silver 40%"));
        s.ends = now + 61_000.0;
        assert_eq!(remnant_bar_model(&s, now).unwrap().wrath.as_deref(), Some("The Hour ends in 1:01"));
        s.fell_at = Some(now - 1450.0);
        let b = remnant_bar_model(&s, now).unwrap();
        assert!(b.fallen && b.callout.is_none() && b.alpha == 0.5);
    }

    #[test]
    fn words() {
        assert_eq!(countdown_text(61_001.0), "1:02");
        assert_eq!(
            sd_aspect_tip("shock", "brazen"),
            "Resist shock to blunt its own blows and brass. Bring more damage."
        );
        assert_eq!(sd_marks_alpha(MarksMode::Arrive, 0.0, 125.0), Some(0.5));
        assert_eq!(sd_marks_alpha(MarksMode::Arrive, 0.0, 9000.0), None);
        assert_eq!(css("#ff0000"), [1.0, 0.0, 0.0, 1.0]);
    }
}
