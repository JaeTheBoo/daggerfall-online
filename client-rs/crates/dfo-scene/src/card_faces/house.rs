//! src/render/cardFaces.js: the deck of the Iliac Bay. The four suits are the Bay's four crowns, each its own colour
//! and charge; the courts are their royals; each ace is its crown's seal; the back is the Bay's medallion with the four
//! charges round it. One painter serves the cloth's atlas (cards::table_draw) and the panel's little cards.

use crate::gambit_draw::canvas::Ctx;
use crate::makers::js::{cos, sin, PI};

/// The courts' ranks (cardLaw's RANKS index): the Jack, the Queen, the King; the ace is 12.
pub const RANK_JACK: i64 = 9;
pub const RANK_QUEEN: i64 = 10;
pub const RANK_KING: i64 = 11;
pub const RANK_ACE: i64 = 12;

/// cardLaw's RANKS: the poker player's own letters.
const RANKS: &str = "23456789TJQKA";

/// One court card: who, the title the card writes, what is on the head.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Court {
    pub name: Option<&'static str>,
    pub title: &'static str,
    pub head: &'static str,
}

/// One crown: its charge, its colour, its royals' skin and hair, its Jack, Queen and King in rank order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crown {
    pub crown: &'static str,
    pub charge: &'static str,
    pub colour: &'static str,
    pub skin: &'static str,
    pub hair: &'static str,
    pub courts: [Court; 3],
}

const fn court(name: Option<&'static str>, title: &'static str, head: &'static str) -> Court {
    Court { name, title, head }
}

/// The four crowns in cardLaw's suit order (c, d, h, s).
pub const SUIT_CROWNS: [Crown; 4] = [
    Crown {
        crown: "Orsinium",
        charge: "axe",
        colour: "#2f5a2a",
        skin: "#7f9a5c",
        hair: "#2a2a22",
        courts: [
            court(None, "Champion of Orsinium", "helm"),
            court(None, "Queen of Orsinium", "circlet"),
            court(Some("Gortwog"), "King of Orsinium", "crown"),
        ],
    },
    Crown {
        crown: "Sentinel",
        charge: "sun",
        colour: "#9a5c08",
        skin: "#8a5a3a",
        hair: "#1c1410",
        courts: [
            court(Some("Lhotun"), "Prince of Sentinel", "coronet"),
            court(Some("Akorithi"), "Queen of Sentinel", "circlet"),
            court(Some("Camaron"), "King of Sentinel", "crown"),
        ],
    },
    Crown {
        crown: "Wayrest",
        charge: "rose",
        colour: "#a3141e",
        skin: "#e6bc94",
        hair: "#5a3a22",
        courts: [
            court(Some("Helseth"), "Prince of Wayrest", "coronet"),
            court(Some("Barenziah"), "Queen of Wayrest", "circlet"),
            court(Some("Eadwyre"), "King of Wayrest", "crown"),
        ],
    },
    Crown {
        crown: "Daggerfall",
        charge: "dagger",
        colour: "#1d3f8a",
        skin: "#e9c29c",
        hair: "#6a4a2a",
        courts: [
            court(Some("Nulfaga"), "Mage of Daggerfall", "hood"),
            court(Some("Aubk-i"), "Queen of Daggerfall", "circlet"),
            court(Some("Gothryd"), "King of Daggerfall", "crown"),
        ],
    },
];

fn is_card(c: i64) -> bool {
    (0..52).contains(&c)
}
fn rank_of(c: i64) -> i64 {
    c % 13
}
fn suit_of(c: i64) -> usize {
    (c / 13) as usize
}

/// The court card a card is, or None for a pip or an ace.
pub fn court_of(c: i64) -> Option<&'static Court> {
    (is_card(c) && (RANK_JACK..=RANK_KING).contains(&rank_of(c)))
        .then(|| &SUIT_CROWNS[suit_of(c)].courts[(rank_of(c) - RANK_JACK) as usize])
}

/// The rank as a card's corner writes it: 2-10, J, Q, K, A.
pub fn rank_label(r: i64) -> String {
    match RANKS.as_bytes().get(r as usize) {
        Some(b'T') => "10".to_string(),
        Some(&b) => (b as char).to_string(),
        None => String::new(),
    }
}

/// A card in words, as the panel's hover says it: "Gothryd, King of Daggerfall", "The Seal of Wayrest", "7 of Sentinel".
pub fn card_title(c: i64) -> String {
    if !is_card(c) {
        return "A card face down".to_string();
    }
    let crown = SUIT_CROWNS[suit_of(c)].crown;
    if let Some(ct) = court_of(c) {
        return match ct.name {
            Some(n) => format!("{n}, {}", ct.title),
            None => format!("The {}", ct.title),
        };
    }
    if rank_of(c) == RANK_ACE {
        return format!("The Seal of {crown}");
    }
    format!("{} of {crown}", rank_label(rank_of(c)))
}

/// The pips of 2-10, each `[x, y]` in the face's pip box (x -1..1 across, y -1..1 down).
pub fn pip_layout(r: usize) -> Vec<[f64; 2]> {
    let t = 1.0 / 3.0;
    let (t1, t2) = (-1.0 / 3.0, -2.0 / 3.0);
    let rows: [&[[f64; 2]]; 9] = [
        &[[0.0, -1.0], [0.0, 1.0]],
        &[[0.0, -1.0], [0.0, 0.0], [0.0, 1.0]],
        &[[-1.0, -1.0], [1.0, -1.0], [-1.0, 1.0], [1.0, 1.0]],
        &[[-1.0, -1.0], [1.0, -1.0], [0.0, 0.0], [-1.0, 1.0], [1.0, 1.0]],
        &[[-1.0, -1.0], [1.0, -1.0], [-1.0, 0.0], [1.0, 0.0], [-1.0, 1.0], [1.0, 1.0]],
        &[[-1.0, -1.0], [1.0, -1.0], [0.0, -0.5], [-1.0, 0.0], [1.0, 0.0], [-1.0, 1.0], [1.0, 1.0]],
        &[[-1.0, -1.0], [1.0, -1.0], [0.0, -0.5], [-1.0, 0.0], [1.0, 0.0], [0.0, 0.5], [-1.0, 1.0], [1.0, 1.0]],
        &[[-1.0, -1.0], [1.0, -1.0], [-1.0, t1], [1.0, t1], [0.0, 0.0], [-1.0, t], [1.0, t], [-1.0, 1.0], [1.0, 1.0]],
        &[
            [-1.0, -1.0],
            [1.0, -1.0],
            [0.0, t2],
            [-1.0, t1],
            [1.0, t1],
            [-1.0, t],
            [1.0, t],
            [0.0, 2.0 / 3.0],
            [-1.0, 1.0],
            [1.0, 1.0],
        ],
    ];
    rows.get(r).map_or_else(Vec::new, |p| p.to_vec())
}

/// The card stock, its border, the gold and the ink of the Bay's back.
pub const STOCK: &str = "#f4ecd6";
const BORDER: &str = "#8a7a52";
const GOLD: &str = "#c9a24a";
const BACK_FIELD: &str = "#5a1a22";

/// Trace a charge's outline about the origin, `s` its height, and fill it in `ink`; `cut` is the stock colour a
/// charge's inner details are cut back in (the JS's default is [`STOCK`]).
pub fn paint_charge(ctx: &mut Ctx, charge: &str, s: f64, ink: &str, cut: &str) {
    ctx.save();
    ctx.scale(s, s);
    ctx.fill_style(ink);
    ctx.begin_path();
    match charge {
        "dagger" => {
            ctx.move_to(0.0, -0.5);
            ctx.line_to(0.14, 0.1);
            ctx.line_to(-0.14, 0.1);
            ctx.close_path();
            ctx.rect(-0.32, 0.08, 0.64, 0.11);
            ctx.rect(-0.065, 0.18, 0.13, 0.2);
            ctx.move_to(0.08, 0.44);
            ctx.arc(0.0, 0.44, 0.08, 0.0, PI * 2.0);
            ctx.fill();
            ctx.fill_style(cut);
            ctx.begin_path();
            ctx.move_to(0.0, -0.38);
            ctx.line_to(0.03, 0.04);
            ctx.line_to(-0.03, 0.04);
            ctx.close_path();
            ctx.fill();
        }
        "rose" => {
            for k in 0..5 {
                let a = -PI / 2.0 + (k as f64 * 2.0 * PI) / 5.0;
                let (x, y) = (cos(a) * 0.22, sin(a) * 0.22);
                ctx.move_to(x + 0.2, y);
                ctx.arc(x, y, 0.2, 0.0, PI * 2.0);
            }
            ctx.fill();
            ctx.fill_style(cut);
            ctx.begin_path();
            ctx.arc(0.0, 0.0, 0.12, 0.0, PI * 2.0);
            ctx.fill();
            ctx.fill_style(ink);
            ctx.begin_path();
            ctx.arc(0.0, 0.0, 0.07, 0.0, PI * 2.0);
            ctx.fill();
        }
        "sun" => {
            for k in 0..12 {
                let (a, w) = ((k as f64 * PI) / 6.0, PI / 18.0);
                ctx.move_to(cos(a - w) * 0.28, sin(a - w) * 0.28);
                ctx.line_to(cos(a) * 0.5, sin(a) * 0.5);
                ctx.line_to(cos(a + w) * 0.28, sin(a + w) * 0.28);
                ctx.close_path();
            }
            ctx.move_to(0.27, 0.0);
            ctx.arc(0.0, 0.0, 0.27, 0.0, PI * 2.0);
            ctx.fill();
            ctx.fill_style(cut);
            ctx.begin_path();
            ctx.arc(0.0, 0.0, 0.17, 0.0, PI * 2.0);
            ctx.fill();
            ctx.fill_style(ink);
            ctx.begin_path();
            ctx.arc(0.0, 0.0, 0.11, 0.0, PI * 2.0);
            ctx.fill();
        }
        _ => {
            // the axe: Orsinium's double-bitted iron
            ctx.rect(-0.045, -0.5, 0.09, 1.0);
            for m in [1.0, -1.0] {
                ctx.move_to(0.045 * m, -0.24);
                ctx.line_to(0.28 * m, -0.4);
                ctx.quad_to(0.56 * m, -0.12, 0.28 * m, 0.18);
                ctx.line_to(0.045 * m, 0.02);
                ctx.close_path();
            }
            ctx.fill();
        }
    }
    ctx.restore();
}

/// The court figure's headwear, drawn over the head at (0, hy) with the head's radius `r`.
fn paint_head(ctx: &mut Ctx, head: &str, hy: f64, r: f64, ink: &str) {
    ctx.line_width(1.0);
    match head {
        "crown" | "coronet" => {
            let pts = if head == "crown" { 5 } else { 3 };
            let top = if head == "crown" { r * 1.15 } else { r * 0.7 };
            let n = pts as f64;
            ctx.fill_style(GOLD);
            ctx.begin_path();
            ctx.move_to(-r * 0.95, hy - r * 0.55);
            for k in 0..pts {
                let x0 = -r * 0.95 + (k as f64 * 1.9 * r) / n;
                ctx.line_to(x0 + (0.95 * r) / n, hy - r * 0.55 - top);
                ctx.line_to(x0 + (1.9 * r) / n, hy - r * 0.55);
            }
            ctx.line_to(r * 0.95, hy - r * 0.35);
            ctx.line_to(-r * 0.95, hy - r * 0.35);
            ctx.close_path();
            ctx.fill();
            ctx.fill_style(ink);
            ctx.begin_path();
            ctx.arc(0.0, hy - r * 0.45, r * 0.1, 0.0, PI * 2.0);
            ctx.fill();
        }
        "circlet" => {
            ctx.stroke_style(GOLD);
            ctx.line_width(r * 0.18);
            ctx.begin_path();
            ctx.ellipse(0.0, hy - r * 0.5, r * 0.95, r * 0.28, 0.0, 0.0, PI * 2.0);
            ctx.stroke();
            ctx.fill_style(ink);
            ctx.begin_path();
            ctx.arc(0.0, hy - r * 0.78, r * 0.13, 0.0, PI * 2.0);
            ctx.fill();
        }
        "helm" => {
            ctx.fill_style("#8c9096");
            ctx.begin_path();
            ctx.arc(0.0, hy - r * 0.1, r * 1.08, PI, 0.0);
            ctx.line_to(r * 1.08, hy + r * 0.25);
            ctx.line_to(-r * 1.08, hy + r * 0.25);
            ctx.close_path();
            ctx.fill();
            ctx.fill_style("#2a2a2a");
            ctx.fill_rect(-r * 0.7, hy - r * 0.15, r * 1.4, r * 0.18);
            ctx.fill_style(ink);
            ctx.begin_path();
            ctx.move_to(0.0, hy - r * 1.6);
            ctx.line_to(r * 0.25, hy - r * 1.05);
            ctx.line_to(-r * 0.25, hy - r * 1.05);
            ctx.close_path();
            ctx.fill();
        }
        _ => {
            // the hood: a mage's
            ctx.fill_style("#3a2f4a");
            ctx.begin_path();
            ctx.move_to(0.0, hy - r * 1.9);
            ctx.quad_to(r * 1.6, hy - r * 0.6, r * 1.3, hy + r * 1.3);
            ctx.line_to(r * 0.85, hy + r * 1.3);
            ctx.quad_to(r * 1.0, hy - r * 0.2, 0.0, hy - r * 1.05);
            ctx.quad_to(-r * 1.0, hy - r * 0.2, -r * 0.85, hy + r * 1.3);
            ctx.line_to(-r * 1.3, hy + r * 1.3);
            ctx.quad_to(-r * 1.6, hy - r * 0.6, 0.0, hy - r * 1.9);
            ctx.close_path();
            ctx.fill();
        }
    }
}

/// A queen's veil, behind her head and shoulders.
fn paint_veil(ctx: &mut Ctx, hy: f64, r: f64) {
    ctx.fill_style("#d8ccb0");
    ctx.begin_path();
    ctx.ellipse(0.0, hy + r * 0.2, r * 1.25, r * 1.35, 0.0, PI, 0.0);
    ctx.line_to(r * 1.35, hy + r * 1.6);
    ctx.line_to(-r * 1.35, hy + r * 1.6);
    ctx.close_path();
    ctx.fill();
}

/// A court card's picture in a box w x h about the origin: the royal's bust, the rank's headwear, the shield.
fn paint_court(ctx: &mut Ctx, c: i64, w: f64, h: f64) {
    let crown = &SUIT_CROWNS[suit_of(c)];
    let Some(ct) = court_of(c) else { return };
    ctx.save();
    ctx.begin_path();
    ctx.rect(-w / 2.0, -h / 2.0, w, h);
    ctx.clip();
    ctx.fill_style("#ebe0c2");
    ctx.fill_rect(-w / 2.0, -h / 2.0, w, h);
    let (r, hy) = (w * 0.17, -h * 0.12);
    if ct.head == "circlet" {
        paint_veil(ctx, hy, r);
    }
    ctx.fill_style(crown.colour); // the robe
    ctx.begin_path();
    ctx.move_to(-w * 0.46, h / 2.0);
    ctx.quad_to(-w * 0.42, hy + r * 1.4, 0.0, hy + r * 1.2);
    ctx.quad_to(w * 0.42, hy + r * 1.4, w * 0.46, h / 2.0);
    ctx.close_path();
    ctx.fill();
    ctx.fill_style(GOLD); // the collar's trim
    ctx.begin_path();
    ctx.move_to(-r * 0.9, hy + r * 1.25);
    ctx.line_to(0.0, hy + r * 2.1);
    ctx.line_to(r * 0.9, hy + r * 1.25);
    ctx.line_to(r * 0.6, hy + r * 1.2);
    ctx.line_to(0.0, hy + r * 1.75);
    ctx.line_to(-r * 0.6, hy + r * 1.2);
    ctx.close_path();
    ctx.fill();
    ctx.fill_style(crown.skin); // the neck and the face
    ctx.fill_rect(-r * 0.32, hy + r * 0.6, r * 0.64, r * 0.7);
    ctx.begin_path();
    ctx.ellipse(0.0, hy, r * 0.82, r, 0.0, 0.0, PI * 2.0);
    ctx.fill();
    ctx.fill_style(crown.hair); // the hair under the headwear, and the eyes
    ctx.begin_path();
    ctx.ellipse(0.0, hy - r * 0.55, r * 0.85, r * 0.5, 0.0, PI, 0.0);
    ctx.fill();
    ctx.fill_rect(-r * 0.4, hy - r * 0.05, r * 0.2, r * 0.12);
    ctx.fill_rect(r * 0.2, hy - r * 0.05, r * 0.2, r * 0.12);
    if suit_of(c) == 0 {
        // an orc's tusks
        ctx.fill_style(STOCK);
        for m in [-1.0, 1.0] {
            ctx.begin_path();
            ctx.move_to(m * r * 0.32, hy + r * 0.55);
            ctx.line_to(m * r * 0.24, hy + r * 0.28);
            ctx.line_to(m * r * 0.16, hy + r * 0.55);
            ctx.close_path();
            ctx.fill();
        }
    }
    paint_head(ctx, ct.head, hy, r, crown.colour);
    let (sx, sy, sw) = (w * 0.27, h * 0.27, w * 0.2);
    ctx.fill_style(STOCK);
    ctx.stroke_style(GOLD);
    ctx.line_width(1f64.max(w * 0.015));
    ctx.begin_path();
    ctx.move_to(sx - sw / 2.0, sy - sw * 0.55);
    ctx.line_to(sx + sw / 2.0, sy - sw * 0.55);
    ctx.line_to(sx + sw / 2.0, sy + sw * 0.1);
    ctx.quad_to(sx + sw / 2.0, sy + sw * 0.55, sx, sy + sw * 0.75);
    ctx.quad_to(sx - sw / 2.0, sy + sw * 0.55, sx - sw / 2.0, sy + sw * 0.1);
    ctx.close_path();
    ctx.fill();
    ctx.stroke();
    ctx.save();
    ctx.translate(sx, sy);
    paint_charge(ctx, crown.charge, sw * 0.8, crown.colour, STOCK);
    ctx.restore();
    ctx.restore();
    ctx.stroke_style(crown.colour);
    ctx.line_width(1f64.max(w * 0.02));
    ctx.stroke_rect(-w / 2.0, -h / 2.0, w, h);
}

/// The text a card writes across its foot, fitted to `max_w`.
fn foot_text(ctx: &mut Ctx, text: &str, y: f64, max_w: f64, size: f64) {
    let mut px = size;
    ctx.font(&format!("bold {px}px Georgia, serif"));
    while px > 6.0 && ctx.measure_text(text) > max_w {
        px -= 1.0;
        ctx.font(&format!("bold {px}px Georgia, serif"));
    }
    ctx.fill_text(text, 0.0, y);
}

/// paintFace: card `c`, filling (0, 0)-(w, h) of `ctx`.
pub fn paint_face(ctx: &mut Ctx, c: i64, w: f64, h: f64) {
    let crown = &SUIT_CROWNS[suit_of(c)];
    let (r, u) = (rank_of(c), w / 128.0);
    ctx.save();
    ctx.fill_style(STOCK);
    ctx.fill_rect(0.0, 0.0, w, h);
    ctx.stroke_style(BORDER);
    ctx.line_width(3.0 * u);
    ctx.stroke_rect(1.5 * u, 1.5 * u, w - 3.0 * u, h - 3.0 * u);
    ctx.stroke_style(crown.colour);
    ctx.line_width(1.2 * u);
    ctx.stroke_rect(7.0 * u, 7.0 * u, w - 14.0 * u, h - 14.0 * u);
    ctx.text_align("center");
    ctx.text_baseline("middle");
    let label = rank_label(r);
    let corner = |ctx: &mut Ctx| {
        ctx.fill_style(crown.colour);
        let px = if label.len() > 1 { 22.0 * u } else { 26.0 * u };
        ctx.font(&format!("bold {px}px Georgia, serif"));
        ctx.fill_text(&label, 0.0, 0.0);
        ctx.translate(0.0, 22.0 * u);
        paint_charge(ctx, crown.charge, 17.0 * u, crown.colour, STOCK);
    };
    ctx.save();
    ctx.translate(16.0 * u, 21.0 * u);
    corner(ctx);
    ctx.restore();
    ctx.save();
    ctx.translate(w - 16.0 * u, h - 21.0 * u);
    ctx.rotate(PI);
    corner(ctx);
    ctx.restore();
    ctx.translate(w / 2.0, h / 2.0);
    if r <= 8 {
        for [x, y] in pip_layout(r as usize) {
            ctx.save();
            ctx.translate(x * 22.0 * u, y * 54.0 * u);
            if y > 0.01 {
                ctx.rotate(PI);
            }
            paint_charge(ctx, crown.charge, 24.0 * u, crown.colour, STOCK);
            ctx.restore();
        }
    } else if r == RANK_ACE {
        ctx.stroke_style(crown.colour);
        ctx.line_width(2.5 * u);
        ctx.begin_path();
        ctx.arc(0.0, -8.0 * u, 38.0 * u, 0.0, PI * 2.0);
        ctx.stroke();
        ctx.stroke_style(GOLD);
        ctx.line_width(1.5 * u);
        ctx.begin_path();
        ctx.arc(0.0, -8.0 * u, 33.0 * u, 0.0, PI * 2.0);
        ctx.stroke();
        ctx.save();
        ctx.translate(0.0, -8.0 * u);
        paint_charge(ctx, crown.charge, 54.0 * u, crown.colour, STOCK);
        ctx.restore();
        ctx.fill_style(crown.colour);
        foot_text(ctx, &crown.crown.to_uppercase(), 44.0 * u, 70.0 * u, 13.0 * u);
    } else {
        let ct = court_of(c);
        ctx.save();
        ctx.translate(0.0, -6.0 * u);
        paint_court(ctx, c, 76.0 * u, 110.0 * u);
        ctx.restore();
        ctx.fill_style(crown.colour);
        let name = ct.and_then(|t| t.name).unwrap_or(crown.crown);
        foot_text(ctx, &name.to_uppercase(), 58.0 * u, 66.0 * u, 12.0 * u);
    }
    ctx.restore();
}

/// paintBack: the Bay's field in a gold lattice, its medallion with the four charges, filling (0, 0)-(w, h).
pub fn paint_back(ctx: &mut Ctx, w: f64, h: f64) {
    let u = w / 128.0;
    ctx.save();
    ctx.fill_style(STOCK);
    ctx.fill_rect(0.0, 0.0, w, h);
    ctx.fill_style(BACK_FIELD);
    ctx.fill_rect(7.0 * u, 7.0 * u, w - 14.0 * u, h - 14.0 * u);
    ctx.save();
    ctx.begin_path();
    ctx.rect(7.0 * u, 7.0 * u, w - 14.0 * u, h - 14.0 * u);
    ctx.clip();
    ctx.stroke_style("rgba(201,162,74,0.55)");
    ctx.line_width(1.2 * u);
    let mut k = -h;
    while k < w + h {
        ctx.begin_path();
        ctx.move_to(k, 0.0);
        ctx.line_to(k + h, h);
        ctx.stroke();
        ctx.begin_path();
        ctx.move_to(k + h, 0.0);
        ctx.line_to(k, h);
        ctx.stroke();
        k += 14.0 * u;
    }
    ctx.restore();
    ctx.stroke_style(GOLD);
    ctx.line_width(2.0 * u);
    ctx.stroke_rect(12.0 * u, 12.0 * u, w - 24.0 * u, h - 24.0 * u);
    ctx.translate(w / 2.0, h / 2.0);
    ctx.fill_style(BACK_FIELD);
    ctx.begin_path();
    ctx.arc(0.0, 0.0, 40.0 * u, 0.0, PI * 2.0);
    ctx.fill();
    ctx.stroke_style(GOLD);
    ctx.line_width(3.0 * u);
    ctx.stroke();
    ctx.line_width(1.2 * u);
    ctx.begin_path();
    ctx.arc(0.0, 0.0, 34.0 * u, 0.0, PI * 2.0);
    ctx.stroke();
    // the four crowns round the Bay: Daggerfall north, Wayrest east, Sentinel south, Orsinium west
    for (s, x, y) in [(3, 0.0, -1.0), (2, 1.0, 0.0), (1, 0.0, 1.0), (0, -1.0, 0.0)] {
        ctx.save();
        ctx.translate(x * 19.0 * u, y * 19.0 * u);
        paint_charge(ctx, SUIT_CROWNS[s].charge, 15.0 * u, GOLD, BACK_FIELD);
        ctx.restore();
    }
    ctx.fill_style(GOLD);
    ctx.begin_path();
    ctx.arc(0.0, 0.0, 3.0 * u, 0.0, PI * 2.0);
    ctx.fill();
    ctx.restore();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles_read_as_the_panel_says_them() {
        assert_eq!(card_title(3 * 13 + RANK_KING), "Gothryd, King of Daggerfall");
        assert_eq!(card_title(RANK_JACK), "The Champion of Orsinium");
        assert_eq!(card_title(2 * 13 + RANK_ACE), "The Seal of Wayrest");
        assert_eq!(card_title(13 + 5), "7 of Sentinel");
        assert_eq!(card_title(13 + 8), "10 of Sentinel");
        assert_eq!(card_title(-1), "A card face down");
        assert_eq!(pip_layout(8).len(), 10);
    }
}
