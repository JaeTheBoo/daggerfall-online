//! The party HUD (`src/ui/partyPanel.js`): one quiet row per person I travel with, top-right over the world, in seat
//! order, then one per companion of mine. A row is the portrait in a one-pixel frame, the green name with the leader's
//! mark, one real health bar and two hairlines (stamina and magicka) under it. Each fact shows only when it is
//! actionable: the health digits only under half health, the place line only for a seat that is not where I am, and an
//! away seat greys whole and says when it was last seen. A hit flares the health fill. A companion's row has its role
//! under the bar, the role's first letter on the plate and no hairlines.
//!
//! It takes no press (the JS panel is `pointer-events: none`), so there is no request enum. The faces are the state's
//! uploaded CIF records ([`Seat::face`]); the vitals and places are the poses the hub relayed.
//!
//! Departures: the heal's rising "+N" and the hit's flash timing are the state's (`hit` is "flare now"); the effects
//! row draws each effect's short word, not its spell icon; the Morrowind head portraits are not drawn.
use crate::chat::{alpha, fill, frame, hex, say, width_of, BONE, BRASS, DIM};
use crate::social::{js_round, last_online_text};
use dfo_ui::hud::Art;
use dfo_ui::text::Font;
use dfo_ui::{Quad, Quads};

pub const LEADER_MARK: &str = "\u{2605}";
pub const VITALS_BLANK: &str = "- / -";
pub const FACE_BLANK_MARK: &str = "?";
pub const FACE_BOX_W: f64 = 32.0;
pub const FACE_BOX_H: f64 = 34.0;
/// The health digits are drawn only under this fill.
pub const HP_DIGITS_BELOW: f64 = 50.0;
/// The panel's place and width (`.dfparty`).
pub const PARTY_RIGHT: f64 = 8.0;
pub const PARTY_TOP: f64 = 92.0;
pub const PARTY_W: f64 = 200.0;
/// The seats a party holds (`src/net/wire.js PARTY_MAX`).
pub const PARTY_MAX: usize = 8;
const CARD_H: f64 = 42.0;
const NAME_SCALE: f64 = 1.5;
const SMALL_SCALE: f64 = 1.25;
const PARTY_GREEN: u32 = 0x73ff73;

/// A party member's pose as the hub relayed it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Pose {
    pub h: f64,
    pub hm: f64,
    pub f: f64,
    pub fm: f64,
    pub m: f64,
    pub mm: f64,
    pub loc: String,
    /// `in`: 1 a dungeon, 2 a building's inside, 0 out in the open.
    pub kind: u8,
    /// The map pixel.
    pub px: i32,
    pub py: i32,
    /// The building's key, inside one.
    pub bk: Option<String>,
}

/// One live effect on a member (`src/net/partyBuffs.js`): its short word, the rounds left, a debuff's red edge.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Effect {
    pub word: String,
    pub rounds: Option<u32>,
    pub debuff: bool,
}

/// One seat other than mine.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Seat {
    pub acct: String,
    pub name: String,
    pub online: bool,
    /// When last seen, ms.
    pub seen: Option<f64>,
    /// No pose yet: dashes, never a zeroed bar.
    pub pose: Option<Pose>,
    pub face: Option<Art>,
    /// The health fill flares this frame.
    pub hit: bool,
    pub effects: Vec<Effect>,
}

/// One of my companions.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Mate {
    pub key: String,
    pub name: String,
    pub role: String,
    pub h: f64,
    pub hm: f64,
    pub hit: bool,
    pub effects: Vec<Effect>,
}

pub trait PartyHudState {
    /// The party's seats other than mine, in seat order.
    fn seats(&self) -> Vec<Seat>;
    /// The seats filled, mine included (0: no party).
    fn size(&self) -> usize;
    fn leader(&self) -> String;
    /// My own place as the host last composed it.
    fn here(&self) -> Option<Pose>;
    fn mates(&self) -> Vec<Mate> {
        Vec::new()
    }
    /// The relay's clock, ms.
    fn now(&self) -> f64;
}

/// `placeText`: where a member is, in words.
pub fn place_text(p: Option<&Pose>) -> String {
    let Some(p) = p else { return String::new() };
    let loc = p.loc.trim();
    let kind = match p.kind {
        1 => "dungeon",
        2 => "inside",
        _ => "",
    };
    if !loc.is_empty() && !kind.is_empty() {
        format!("{loc} - {kind}")
    } else if !loc.is_empty() {
        loc.into()
    } else if !kind.is_empty() {
        kind.into()
    } else {
        "the wilderness".into()
    }
}

/// `barPercent`: a bar's fill, 0..100, whole percent.
pub fn bar_percent(v: f64, max: f64) -> f64 {
    if !max.is_finite() || max <= 0.0 || !v.is_finite() {
        return 0.0;
    }
    js_round(v / max * 100.0).clamp(0.0, 100.0)
}

/// `vitalsText`: "50 / 60".
pub fn vitals_text(v: f64, max: f64) -> String {
    if !v.is_finite() || !max.is_finite() {
        return VITALS_BLANK.into();
    }
    format!("{} / {}", dfo_js::num_str(js_round(v).max(0.0)), dfo_js::num_str(js_round(max).max(0.0)))
}

/// `withMe`: the same map pixel, the same kind and, inside, the same building.
pub fn with_me(p: Option<&Pose>, here: Option<&Pose>) -> bool {
    let (Some(p), Some(h)) = (p, here) else { return false };
    p.px == h.px && p.py == h.py && p.kind == h.kind && (p.kind != 2 || p.bk == h.bk)
}

/// What one row says, ready to draw.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CardView {
    pub name: String,
    pub lead: bool,
    pub away: bool,
    pub mate: bool,
    /// The plate's mark where there is no face.
    pub mark: String,
    pub face: Option<Art>,
    pub health: f64,
    pub fatigue: f64,
    pub magicka: f64,
    pub hp_digits: Option<String>,
    pub line: Option<String>,
    pub hit: bool,
    pub effects: Vec<Effect>,
}

/// The rows the HUD draws this frame: the seats, then my companions. Empty: nothing is drawn.
pub fn cards(s: &dyn PartyHudState) -> Vec<CardView> {
    let here = s.here();
    let leader = s.leader();
    let mut out = Vec::new();
    for seat in s.seats() {
        let p = seat.pose.as_ref();
        let away = !seat.online;
        let pct = |v: f64, m: f64| p.map_or(0.0, |_| bar_percent(v, m));
        let (h, hm) = p.map_or((f64::NAN, f64::NAN), |p| (p.h, p.hm));
        let health = pct(h, hm);
        let hp_digits = if p.is_none() {
            Some(VITALS_BLANK.to_string())
        } else {
            (health < HP_DIGITS_BELOW).then(|| vitals_text(h, hm))
        };
        let line = if away {
            Some(last_online_text(false, seat.seen, s.now()))
        } else if with_me(p, here.as_ref()) {
            None
        } else {
            Some(place_text(p)).filter(|t| !t.is_empty())
        };
        out.push(CardView {
            lead: seat.acct == leader,
            away,
            mate: false,
            mark: FACE_BLANK_MARK.into(),
            face: seat.face,
            health,
            fatigue: p.map_or(0.0, |p| bar_percent(p.f, p.fm)),
            magicka: p.map_or(0.0, |p| bar_percent(p.m, p.mm)),
            hp_digits: if away { None } else { hp_digits },
            line,
            hit: seat.hit,
            effects: seat.effects,
            name: seat.name,
        });
    }
    for m in s.mates() {
        let health = bar_percent(m.h, m.hm);
        out.push(CardView {
            mark: m.role.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_default(),
            lead: false,
            away: false,
            mate: true,
            face: None,
            health,
            fatigue: 0.0,
            magicka: 0.0,
            hp_digits: (health < HP_DIGITS_BELOW).then(|| vitals_text(m.h, m.hm)),
            line: Some(m.role).filter(|r| !r.is_empty()),
            hit: m.hit,
            effects: m.effects,
            name: m.name,
        });
    }
    out
}

fn bar(out: &mut Quads, r: [f64; 4], pct: f64, top: u32, bottom: u32, flare: bool, a: f64) {
    fill(out, r, [0.0, 0.0, 0.0, 0.65 * a]);
    let w = r[2] * pct / 100.0;
    if w <= 0.0 {
        return;
    }
    let lift = |c: [f64; 4]| {
        if flare {
            [(c[0] * 2.6).min(1.0), (c[1] * 2.6).min(1.0), (c[2] * 2.6).min(1.0), c[3]]
        } else {
            c
        }
    };
    let half = (r[3] / 2.0).ceil();
    fill(out, [r[0], r[1], w, half], alpha(lift(hex(top)), a));
    if r[3] > half {
        fill(out, [r[0], r[1] + half, w, r[3] - half], alpha(lift(hex(bottom)), a));
    }
}

/// Draws the HUD on a `width`-wide screen; `covered` (a window over the HUD) draws nothing.
pub fn draw_party(out: &mut Quads, s: &dyn PartyHudState, font: &Font, width: f64, covered: bool) {
    let list = cards(s);
    if covered || list.is_empty() {
        return;
    }
    let fh = font.fnt.fixed_height as f64;
    let x0 = width - PARTY_RIGHT - PARTY_W;
    let mut y = PARTY_TOP;
    // the title: PARTY and the seats filled, right-aligned
    if s.size() > 0 {
        let count = format!("{}/{PARTY_MAX}", s.size());
        let cw = width_of(font, &count, SMALL_SCALE);
        let tw = width_of(font, "PARTY", SMALL_SCALE);
        say(out, font, &count, x0 + PARTY_W - cw, y, SMALL_SCALE, BONE);
        say(out, font, "PARTY", x0 + PARTY_W - cw - 6.0 - tw, y, SMALL_SCALE, BRASS);
        y += fh * SMALL_SCALE + 6.0;
    }
    for c in list {
        let a = if c.away { 0.46 } else { 1.0 };
        let grey = |col: [f64; 4]| {
            if c.away {
                let l = 0.3 * col[0] + 0.59 * col[1] + 0.11 * col[2];
                [l, l, l, col[3] * a]
            } else {
                col
            }
        };
        // the plate: the face at an integer nearest scale, or its mark
        let plate = [x0, y + 3.0, FACE_BOX_W + 2.0, FACE_BOX_H + 2.0];
        fill(out, plate, [0.0, 0.0, 0.0, 0.55 * a]);
        frame(out, plate, [0.0, 0.0, 0.0, 0.9 * a]);
        match c.face {
            Some(art) if art.w > 0.0 && art.h > 0.0 => {
                let k = (FACE_BOX_W / art.w).min(FACE_BOX_H / art.h).floor().max(1.0);
                let (w, h) = ((art.w * k).min(FACE_BOX_W), (art.h * k).min(FACE_BOX_H));
                let (fx, fy) = (plate[0] + 1.0 + (FACE_BOX_W - w) / 2.0, plate[1] + 1.0 + (FACE_BOX_H - h) / 2.0);
                let tint = if c.away { [0.6, 0.6, 0.6, 1.0] } else { [1.0, 1.0, 1.0, 1.0] };
                out.push(Quad {
                    tex: Some(art.tex),
                    x: fx,
                    y: fy,
                    w,
                    h,
                    uv: [0.0, 0.0, w / k / art.w, h / k / art.h],
                    color: tint,
                });
            }
            _ => {
                let mw = width_of(font, &c.mark, NAME_SCALE);
                let ink = if c.mate { BONE } else { alpha(DIM, 0.45) };
                say(
                    out,
                    font,
                    &c.mark,
                    plate[0] + (plate[2] - mw) / 2.0,
                    plate[1] + (plate[3] - fh * NAME_SCALE) / 2.0,
                    NAME_SCALE,
                    grey(ink),
                );
            }
        }
        // the head line: the name, the leader's mark, the low health's digits at the right
        let bx = x0 + FACE_BOX_W + 2.0 + 6.0;
        let bw = PARTY_W - (bx - x0);
        let digits = c.hp_digits.clone().unwrap_or_default();
        let dw = if digits.is_empty() { 0.0 } else { width_of(font, &digits, SMALL_SCALE) + 4.0 };
        let lw = if c.lead { width_of(font, LEADER_MARK, SMALL_SCALE) + 4.0 } else { 0.0 };
        let name = crate::chat::cut(font, &c.name, bw - dw - lw, NAME_SCALE);
        let mut hy = y + 4.0;
        let nw = say(out, font, &name, bx, hy, NAME_SCALE, grey(hex(PARTY_GREEN)));
        if c.lead {
            say(out, font, LEADER_MARK, bx + nw + 4.0, hy + 1.0, SMALL_SCALE, grey(BRASS));
        }
        if !digits.is_empty() {
            let ink = if c.pose_blank() { DIM } else { hex(0xe2554c) };
            say(out, font, &digits, bx + bw - dw + 4.0, hy + 1.0, SMALL_SCALE, grey(ink));
        }
        hy += fh * NAME_SCALE + 3.0;
        bar(out, [bx, hy, bw, 5.0], c.health, 0xd9463c, 0x7d1b15, c.hit, a);
        hy += 8.0;
        if !c.mate {
            let half = (bw - 3.0) / 2.0;
            bar(out, [bx, hy, half, 2.0], c.fatigue, 0x4faa58, 0x2d6b34, false, a);
            bar(out, [bx + half + 3.0, hy, half, 2.0], c.magicka, 0x5d74d8, 0x33418f, false, a);
            hy += 5.0;
        }
        if let Some(line) = &c.line {
            say(out, font, &crate::chat::cut(font, line, bw, SMALL_SCALE), bx, hy, SMALL_SCALE, grey(DIM));
            hy += fh * SMALL_SCALE + 2.0;
        }
        if !c.effects.is_empty() {
            let mut ex = bx;
            for e in &c.effects {
                let r = [ex, hy, 16.0, 16.0];
                fill(out, r, [0.0, 0.0, 0.0, 0.55 * a]);
                frame(out, r, if e.debuff { hex(0xe2554c) } else { [0.0, 0.0, 0.0, 0.6] });
                let w: String = e.word.chars().take(2).collect();
                say(out, font, &w, ex + 2.0, hy + 4.0, 1.0, grey(BONE));
                if let Some(n) = e.rounds {
                    say(out, font, &n.to_string(), ex + 10.0, hy + 10.0, 0.75, grey(BONE));
                }
                ex += 18.0;
            }
            hy += 18.0;
        }
        y = (hy + 3.0).max(y + CARD_H);
    }
}

impl CardView {
    fn pose_blank(&self) -> bool {
        self.hp_digits.as_deref() == Some(VITALS_BLANK)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Hub;
    impl PartyHudState for Hub {
        fn seats(&self) -> Vec<Seat> {
            let pose = |h: f64, px| Pose {
                h,
                hm: 60.0,
                f: 10.0,
                fm: 20.0,
                m: 5.0,
                mm: 0.0,
                loc: "Daggerfall".into(),
                px,
                ..Pose::default()
            };
            vec![
                Seat {
                    acct: "a".into(),
                    name: "Ada".into(),
                    online: true,
                    pose: Some(pose(20.0, 1)),
                    ..Seat::default()
                },
                Seat {
                    acct: "b".into(),
                    name: "Bo".into(),
                    online: true,
                    pose: Some(pose(55.0, 9)),
                    ..Seat::default()
                },
                Seat { acct: "c".into(), name: "Cy".into(), online: true, pose: None, ..Seat::default() },
                Seat { acct: "d".into(), name: "Dee".into(), online: false, seen: Some(0.0), ..Seat::default() },
            ]
        }
        fn size(&self) -> usize {
            5
        }
        fn leader(&self) -> String {
            "a".into()
        }
        fn here(&self) -> Option<Pose> {
            Some(Pose { px: 1, ..Pose::default() })
        }
        fn mates(&self) -> Vec<Mate> {
            vec![Mate {
                key: "m".into(),
                name: "Hilda".into(),
                role: "bosun".into(),
                h: 10.0,
                hm: 10.0,
                ..Mate::default()
            }]
        }
        fn now(&self) -> f64 {
            3_600_000.0 * 3.0
        }
    }

    #[test]
    fn words_and_bars() {
        assert_eq!(place_text(None), "");
        assert_eq!(place_text(Some(&Pose::default())), "the wilderness");
        assert_eq!(place_text(Some(&Pose { loc: "Wayrest".into(), kind: 2, ..Pose::default() })), "Wayrest - inside");
        assert_eq!(bar_percent(1.0, 3.0), 33.0);
        assert_eq!(bar_percent(5.0, 0.0), 0.0);
        assert_eq!(bar_percent(90.0, 60.0), 100.0);
        assert_eq!(vitals_text(49.5, 60.0), "50 / 60");
        assert_eq!(vitals_text(f64::NAN, 60.0), VITALS_BLANK);
        let inside = |bk: &str| Pose { kind: 2, bk: Some(bk.into()), ..Pose::default() };
        assert!(with_me(Some(&inside("x")), Some(&inside("x"))));
        assert!(!with_me(Some(&inside("x")), Some(&inside("y"))));
        assert!(!with_me(Some(&Pose::default()), None));
    }

    #[test]
    fn each_fact_only_when_it_counts() {
        let c = cards(&Hub);
        assert_eq!(c.len(), 5);
        // Ada: low health shows digits, she stands with me: no place line, she leads
        assert_eq!(c[0].hp_digits.as_deref(), Some("20 / 60"));
        assert!(c[0].line.is_none() && c[0].lead);
        // Bo: healthy, elsewhere
        assert!(c[1].hp_digits.is_none());
        assert_eq!(c[1].line.as_deref(), Some("Daggerfall"));
        // Cy: no pose yet: dashes, an empty bar
        assert_eq!(c[2].hp_digits.as_deref(), Some(VITALS_BLANK));
        assert_eq!(c[2].health, 0.0);
        // Dee: away, last seen
        assert!(c[3].away);
        assert_eq!(c[3].line.as_deref(), Some("Last online 3 h ago"));
        // the companion: its role under the bar, its initial on the plate
        assert!(c[4].mate);
        assert_eq!((c[4].mark.as_str(), c[4].line.as_deref()), ("B", Some("bosun")));
        let mut q = Quads::new();
        draw_party(&mut q, &Hub, &crate::chat::tests::font(), 1280.0, false);
        assert!(!q.is_empty());
        let mut q = Quads::new();
        draw_party(&mut q, &Hub, &crate::chat::tests::font(), 1280.0, true);
        assert!(q.is_empty());
    }
}
