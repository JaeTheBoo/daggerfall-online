//! The Hour's marks, ported from `src/net/superDungeon/sdMarks.js`: the Ending a Hollow keeps (its element, light and
//! signature blow), its two omens, the cycle of marks by slot, and their composed law.

use serde::Serialize;

use super::front::mulberry;

/// What a mark changes in the fight; each `None` is "the table's own".
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SdMarkLaw {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stomp_r: Option<f64>,
    #[serde(rename = "stompR1", skip_serializing_if = "Option::is_none")]
    pub stomp_r1: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stomp_wave: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hand_arc: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hand_active: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub volley_max: Option<f64>,
    #[serde(rename = "poolMsX", skip_serializing_if = "Option::is_none")]
    pub pool_ms_x: Option<f64>,
    #[serde(rename = "poolRX", skip_serializing_if = "Option::is_none")]
    pub pool_r_x: Option<f64>,
    #[serde(rename = "remSpeedX", skip_serializing_if = "Option::is_none")]
    pub rem_speed_x: Option<f64>,
    #[serde(rename = "echoSpeedX", skip_serializing_if = "Option::is_none")]
    pub echo_speed_x: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pulse_ms: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pair_ms: Option<f64>,
    #[serde(rename = "hpX", skip_serializing_if = "Option::is_none")]
    pub hp_x: Option<f64>,
    #[serde(rename = "windX", skip_serializing_if = "Option::is_none")]
    pub wind_x: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ends_ms: Option<f64>,
    #[serde(rename = "heartX", skip_serializing_if = "Option::is_none")]
    pub heart_x: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fray: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pulse_step: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reset_ms: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pair_hand_ms: Option<f64>,
}

impl SdMarkLaw {
    const NONE: SdMarkLaw = SdMarkLaw {
        stomp_r: None,
        stomp_r1: None,
        stomp_wave: None,
        hand_arc: None,
        hand_active: None,
        volley_max: None,
        pool_ms_x: None,
        pool_r_x: None,
        rem_speed_x: None,
        echo_speed_x: None,
        pulse_ms: None,
        pair_ms: None,
        hp_x: None,
        wind_x: None,
        ends_ms: None,
        heart_x: None,
        fray: None,
        pulse_step: None,
        reset_ms: None,
        pair_hand_ms: None,
    };
    /// `other` laid over this one: its multipliers (the `X` keys) multiplied in, the rest replacing.
    fn compose(&mut self, o: &SdMarkLaw) {
        fn mul(a: &mut Option<f64>, b: Option<f64>) {
            if let Some(v) = b {
                *a = Some(a.map_or(v, |x| x * v));
            }
        }
        fn set(a: &mut Option<f64>, b: Option<f64>) {
            if b.is_some() {
                *a = b;
            }
        }
        set(&mut self.stomp_r, o.stomp_r);
        set(&mut self.stomp_r1, o.stomp_r1);
        set(&mut self.stomp_wave, o.stomp_wave);
        set(&mut self.hand_arc, o.hand_arc);
        set(&mut self.hand_active, o.hand_active);
        set(&mut self.volley_max, o.volley_max);
        mul(&mut self.pool_ms_x, o.pool_ms_x);
        mul(&mut self.pool_r_x, o.pool_r_x);
        mul(&mut self.rem_speed_x, o.rem_speed_x);
        mul(&mut self.echo_speed_x, o.echo_speed_x);
        set(&mut self.pulse_ms, o.pulse_ms);
        set(&mut self.pair_ms, o.pair_ms);
        mul(&mut self.hp_x, o.hp_x);
        mul(&mut self.wind_x, o.wind_x);
        set(&mut self.ends_ms, o.ends_ms);
        mul(&mut self.heart_x, o.heart_x);
        set(&mut self.fray, o.fray);
        set(&mut self.pulse_step, o.pulse_step);
        set(&mut self.reset_ms, o.reset_ms);
        set(&mut self.pair_hand_ms, o.pair_hand_ms);
    }
}

/// One of the Warp in the West's endings: the Orrery's stone it is, its element, its heart's light and its signature.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct SdEnding {
    pub id: &'static str,
    pub stone: &'static str,
    pub sign: &'static str,
    pub el: &'static str,
    pub light: [f64; 3],
    pub sig: &'static str,
    pub text: &'static str,
    pub law: SdMarkLaw,
}
/// One omen a Hollow keeps.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct SdOmen {
    pub id: &'static str,
    pub name: &'static str,
    pub text: &'static str,
    pub law: SdMarkLaw,
}

/// The elements a blow may carry.
pub const SD_ELEMENTS: [&str; 5] = ["fire", "frost", "shock", "poison", "magic"];
/// The Endings, in the Orrery's stones' order.
pub const SD_ENDINGS: [SdEnding; 6] = [
    SdEnding {
        id: "daggerfall",
        stone: "Daggerfall",
        sign: "the lion",
        el: "shock",
        light: [0.75, 0.82, 1.0],
        sig: "The Lion's Roar",
        text: "Its Stomp's ring rolls faster, out to the arena's rim.",
        law: SdMarkLaw { stomp_r1: Some(26.0), stomp_wave: Some(13.0), ..SdMarkLaw::NONE },
    },
    SdEnding {
        id: "sentinel",
        stone: "Sentinel",
        sign: "the sun",
        el: "fire",
        light: [1.0, 0.62, 0.22],
        sig: "Sunfall",
        text: "Its Gear Volley throws 7 gears, and its brass burns 50% longer.",
        law: SdMarkLaw { volley_max: Some(7.0), pool_ms_x: Some(1.5), ..SdMarkLaw::NONE },
    },
    SdEnding {
        id: "wayrest",
        stone: "Wayrest",
        sign: "the ship",
        el: "frost",
        light: [0.55, 0.9, 1.0],
        sig: "The Turning Tide",
        text: "Its Hour-Hand sweeps three quarters of the arena over 5 seconds.",
        law: SdMarkLaw { hand_arc: Some(1.5 * std::f64::consts::PI), hand_active: Some(5000.0), ..SdMarkLaw::NONE },
    },
    SdEnding {
        id: "orsinium",
        stone: "Orsinium",
        sign: "the tusk",
        el: "poison",
        light: [0.62, 1.0, 0.3],
        sig: "The Tusk",
        text: "It walks faster, and its Stomp lands wider.",
        law: SdMarkLaw { rem_speed_x: Some(1.4), stomp_r: Some(8.5), ..SdMarkLaw::NONE },
    },
    SdEnding {
        id: "underking",
        stone: "the Underking",
        sign: "the crown of bone",
        el: "magic",
        light: [0.78, 0.5, 1.0],
        sig: "The Hungering Heart",
        text: "The Mantella pulses every 22 seconds.",
        law: SdMarkLaw { pulse_ms: Some(22_000.0), ..SdMarkLaw::NONE },
    },
    SdEnding {
        id: "blades",
        stone: "the Blades",
        sign: "the dragon",
        el: "fire",
        light: [1.0, 0.36, 0.26],
        sig: "The Dragon's Haste",
        text: "Its Echoes walk faster and must fall within 10 seconds of each other.",
        law: SdMarkLaw { pair_ms: Some(10_000.0), echo_speed_x: Some(1.2), ..SdMarkLaw::NONE },
    },
];
/// The omens, two a Hollow.
pub const SD_OMENS: [SdOmen; 9] = [
    SdOmen {
        id: "brazen",
        name: "The Brazen Hide",
        text: "It has 25% more health.",
        law: SdMarkLaw { hp_x: Some(1.25), ..SdMarkLaw::NONE },
    },
    SdOmen {
        id: "quickened",
        name: "The Quickened Gears",
        text: "Its blows wind up faster.",
        law: SdMarkLaw { wind_x: Some(0.85), ..SdMarkLaw::NONE },
    },
    SdOmen {
        id: "short",
        name: "The Short Hour",
        text: "The Hour ends at 12 minutes.",
        law: SdMarkLaw { ends_ms: Some(12.0 * 60_000.0), ..SdMarkLaw::NONE },
    },
    SdOmen {
        id: "hardened",
        name: "The Hardened Hearts",
        text: "Its Hearts take 25% more to break.",
        law: SdMarkLaw { heart_x: Some(1.25), ..SdMarkLaw::NONE },
    },
    SdOmen {
        id: "burning",
        name: "The Burning Brass",
        text: "Its brass burns twice as long and spreads wider.",
        law: SdMarkLaw { pool_ms_x: Some(2.0), pool_r_x: Some(4.0 / 3.0), ..SdMarkLaw::NONE },
    },
    SdOmen {
        id: "fraying",
        name: "The Fraying",
        text: "The Orrery snaps back at 36 turns.",
        law: SdMarkLaw { fray: Some(36.0), ..SdMarkLaw::NONE },
    },
    SdOmen {
        id: "restless",
        name: "The Restless Pulse",
        text: "Each Mantella Pulse climbs twice as fast, to three quarters of your health at most.",
        law: SdMarkLaw { pulse_step: Some(0.04), ..SdMarkLaw::NONE },
    },
    SdOmen {
        id: "unending",
        name: "The Unending Reset",
        text: "The Reset comes every 40 seconds.",
        law: SdMarkLaw { reset_ms: Some(40_000.0), ..SdMarkLaw::NONE },
    },
    SdOmen {
        id: "twin",
        name: "The Twin Hands",
        text: "The Echoes' paired Hour-Hand comes every 10 seconds.",
        law: SdMarkLaw { pair_hand_ms: Some(10_000.0), ..SdMarkLaw::NONE },
    },
];
/// How many omens a Hollow keeps.
pub const SD_OMENS_A_HOLLOW: usize = 2;
/// The cycle's own salt.
pub const SD_MARKS_SALT: u32 = 0x5d18a;

/// A Hollow's marks: `[ending id, omen id, omen id]`.
pub type SdMarks = [&'static str; 3];

fn shuffled<T: Copy>(r: &mut impl FnMut() -> f64, xs: &[T]) -> Vec<T> {
    let mut a = xs.to_vec();
    for i in (1..a.len()).rev() {
        let j = (r() * (i as f64 + 1.0)).floor() as usize;
        a.swap(i, j);
    }
    a
}

/// A ring through every pair of `n` seats, each pair sharing no seat with the next (nor the last with the first),
/// found by a depth-first walk in a fixed order. None where no such ring stands.
pub fn disjoint_ring(n: usize) -> Option<Vec<[usize; 2]>> {
    let mut pairs = Vec::new();
    for i in 0..n {
        for j in i + 1..n {
            pairs.push([i, j]);
        }
    }
    if pairs.is_empty() {
        return None;
    }
    let apart = |p: [usize; 2], q: [usize; 2]| p[0] != q[0] && p[0] != q[1] && p[1] != q[0] && p[1] != q[1];
    fn walk(
        pairs: &[[usize; 2]],
        used: &mut [bool],
        ring: &mut Vec<usize>,
        apart: &dyn Fn([usize; 2], [usize; 2]) -> bool,
    ) -> bool {
        if ring.len() == pairs.len() {
            return apart(pairs[ring[ring.len() - 1]], pairs[ring[0]]);
        }
        let last = pairs[ring[ring.len() - 1]];
        for k in 0..pairs.len() {
            if used[k] || !apart(last, pairs[k]) {
                continue;
            }
            used[k] = true;
            ring.push(k);
            if walk(pairs, used, ring, apart) {
                return true;
            }
            used[k] = false;
            ring.pop();
        }
        false
    }
    let mut used = vec![false; pairs.len()];
    used[0] = true;
    let mut ring = vec![0];
    walk(&pairs, &mut used, &mut ring, &apart).then(|| ring.iter().map(|&k| pairs[k]).collect())
}

/// The cycle of marks: every [Ending, omen, omen] once, 216 of them, made once.
pub fn sd_marks_cycle() -> &'static [SdMarks] {
    static CYCLE: std::sync::OnceLock<Vec<SdMarks>> = std::sync::OnceLock::new();
    CYCLE.get_or_init(|| {
        let mut a = SD_MARKS_SALT;
        let mut r = move || {
            a = a.wrapping_add(0x6d2b_79f5);
            mulberry(a)
        };
        let ends = shuffled(&mut r, &SD_ENDINGS.map(|e| e.id));
        let seats = shuffled(&mut r, &SD_OMENS.map(|o| o.id));
        let ring = disjoint_ring(seats.len()).unwrap_or_default();
        let n = ends.len() * ring.len();
        (0..n)
            .map(|k| {
                let p = ring[k % ring.len()];
                let e = ends[(k + k / ring.len()) % ends.len()];
                [e, seats[p[0]], seats[p[1]]]
            })
            .collect()
    })
}
/// A Hollow's marks by its slot (1, 2, 3 ...).
pub fn sd_marks_of(s: f64) -> SdMarks {
    let c = sd_marks_cycle();
    let len = c.len() as f64;
    let k = (if s.is_nan() { 0.0 } else { s }).floor() - 1.0;
    let i = ((k % len) + len) % len;
    c.get(i as usize).copied().unwrap_or(c[0])
}
/// The Ending a set of marks names.
pub fn sd_ending_of(mk: &[&str]) -> Option<&'static SdEnding> {
    let id = mk.first()?;
    SD_ENDINGS.iter().find(|e| e.id == *id)
}
/// The omens a set of marks names, unknown ids dropped.
pub fn sd_omens_of(mk: &[&str]) -> Vec<&'static SdOmen> {
    mk.iter().skip(1).filter_map(|id| SD_OMENS.iter().find(|o| o.id == *id)).collect()
}
/// Whether `mk` is a set of marks: one known Ending, then two distinct known omens.
pub fn valid_sd_marks(mk: &[&str]) -> bool {
    mk.len() == 1 + SD_OMENS_A_HOLLOW
        && sd_ending_of(mk).is_some()
        && sd_omens_of(mk).len() == SD_OMENS_A_HOLLOW
        && mk[1] != mk[2]
}
/// A set of marks' law, composed: multipliers multiplied, the rest the last that names it.
pub fn sd_marks_law(mk: &[&str]) -> SdMarkLaw {
    let mut out = SdMarkLaw::NONE;
    if let Some(e) = sd_ending_of(mk) {
        out.compose(&e.law);
    }
    for o in sd_omens_of(mk) {
        out.compose(&o.law);
    }
    out
}
