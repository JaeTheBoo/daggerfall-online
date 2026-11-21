//! The Ketch's constructs' kinds, ported from `src/net/ketch/ketchConstructs.js` (`KT_KINDS`, `KT_KIND_BY_K`): each
//! kind's body, walk, health share and blows, read by the page to draw and name what the ship sends. The constructs'
//! walking, choosing and beating are the relay's brain (`src/net/ketch/ketchBrain.js`) and are not here.

use serde::Serialize;

/// A blow's wave after it lands: its outer radius, delay, share, base and name.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Wave {
    pub r1: f64,
    pub after: f64,
    pub p: f64,
    pub b: f64,
    pub name: &'static str,
}

/// A blow: its key, name, shape (`sh`) and its shape's numbers, wind-up, recovery, share `p`, base `b`, element,
/// reach and choosing weight. The Warden's carry their wire number `a`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Blow {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub a: Option<f64>,
    pub key: &'static str,
    pub name: &'static str,
    pub sh: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub len: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub w: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arc: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ahead: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
    pub wu: f64,
    pub rec: f64,
    pub p: f64,
    pub b: f64,
    pub el: Option<&'static str>,
    pub range: f64,
    pub w8: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wave: Option<Wave>,
}

/// A blow with no shape numbers, to fill in.
pub const BLOW: Blow = Blow {
    a: None,
    key: "",
    name: "",
    sh: "",
    len: None,
    w: None,
    r: None,
    arc: None,
    ahead: None,
    max: None,
    wu: 0.0,
    rec: 0.0,
    p: 0.0,
    b: 0.0,
    el: None,
    range: 0.0,
    w8: 0.0,
    wave: None,
};

/// A construct's kind: its wire number `k`, body, walk, health a share of the team's (`hpS`), the crew's share of it
/// (`crewX`), the distance it keeps, and its blows.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Kind {
    pub k: f64,
    pub key: &'static str,
    pub r: f64,
    pub h: f64,
    pub speed: f64,
    #[serde(rename = "hpS")]
    pub hp_s: f64,
    #[serde(rename = "crewX", skip_serializing_if = "Option::is_none")]
    pub crew_x: Option<f64>,
    pub keep: f64,
    pub blows: &'static [Blow],
}

const fn some(x: f64) -> Option<f64> {
    Some(x)
}

/// `KT_KIND_BY_K`: the kinds by their wire number.
pub const KT_KIND_BY_K: [Kind; 5] = [
    Kind {
        k: 0.0,
        key: "sphere",
        r: 0.7,
        h: 1.6,
        speed: 4.6,
        hp_s: 16.0,
        crew_x: None,
        keep: 0.0,
        blows: &[
            Blow {
                key: "lunge",
                name: "Lunge",
                sh: "lane",
                len: some(6.0),
                w: some(2.4),
                wu: 900.0,
                rec: 700.0,
                p: 0.11,
                b: 6.0,
                range: 5.5,
                w8: 2.0,
                ..BLOW
            },
            Blow {
                key: "spark",
                name: "Spark",
                sh: "self",
                r: some(2.6),
                wu: 1100.0,
                rec: 800.0,
                p: 0.09,
                b: 5.0,
                el: Some("shock"),
                range: 1.6,
                w8: 1.0,
                ..BLOW
            },
        ],
    },
    Kind {
        k: 1.0,
        key: "sentry",
        r: 0.8,
        h: 2.2,
        speed: 2.0,
        hp_s: 24.0,
        crew_x: None,
        keep: 12.0,
        blows: &[
            Blow {
                key: "bolt",
                name: "Bolt",
                sh: "at",
                r: some(2.2),
                wu: 1500.0,
                rec: 900.0,
                p: 0.12,
                b: 6.0,
                el: Some("shock"),
                range: 24.0,
                w8: 2.0,
                ..BLOW
            },
            Blow {
                key: "volley",
                name: "Volley",
                sh: "ats",
                r: some(1.8),
                max: some(3.0),
                wu: 1800.0,
                rec: 1100.0,
                p: 0.09,
                b: 5.0,
                el: Some("shock"),
                range: 24.0,
                w8: 1.0,
                ..BLOW
            },
        ],
    },
    Kind {
        k: 2.0,
        key: "spider",
        r: 0.45,
        h: 0.7,
        speed: 5.4,
        hp_s: 5.0,
        crew_x: None,
        keep: 0.0,
        blows: &[Blow {
            key: "sting",
            name: "Sting",
            sh: "self",
            r: some(1.8),
            wu: 700.0,
            rec: 600.0,
            p: 0.07,
            b: 4.0,
            el: Some("shock"),
            range: 1.2,
            w8: 1.0,
            ..BLOW
        }],
    },
    Kind {
        k: 3.0,
        key: "warden",
        r: 1.3,
        h: 3.4,
        speed: 2.6,
        hp_s: 72.0,
        crew_x: some(0.7),
        keep: 0.0,
        blows: &[
            Blow {
                key: "hammer",
                name: "Hammer",
                sh: "ahead",
                r: some(3.4),
                ahead: some(2.0),
                wu: 1400.0,
                rec: 900.0,
                p: 0.24,
                b: 10.0,
                range: 3.8,
                w8: 2.0,
                ..BLOW
            },
            Blow {
                key: "sweep",
                name: "Sweep",
                sh: "cone",
                r: some(6.0),
                arc: some(160.0),
                wu: 1300.0,
                rec: 900.0,
                p: 0.19,
                b: 8.0,
                range: 5.0,
                w8: 2.0,
                ..BLOW
            },
            Blow {
                key: "steam",
                name: "Steam",
                sh: "lane",
                len: some(12.0),
                w: some(4.0),
                wu: 1600.0,
                rec: 1000.0,
                p: 0.16,
                b: 6.0,
                el: Some("fire"),
                range: 11.0,
                w8: 1.0,
                ..BLOW
            },
        ],
    },
    Kind {
        k: 4.0,
        key: "captain",
        r: 1.7,
        h: 4.6,
        speed: 2.4,
        hp_s: 100.0,
        crew_x: some(0.8),
        keep: 0.0,
        blows: &[
            Blow {
                key: "stomp",
                name: "Stomp",
                sh: "self",
                r: some(5.0),
                wu: 1700.0,
                rec: 1100.0,
                p: 0.27,
                b: 12.0,
                range: 4.0,
                w8: 2.0,
                wave: Some(Wave { r1: 14.0, after: 800.0, p: 0.16, b: 6.0, name: "Tonal Wave" }),
                ..BLOW
            },
            Blow {
                key: "cleave",
                name: "Cleave",
                sh: "cone",
                r: some(8.0),
                arc: some(140.0),
                wu: 1400.0,
                rec: 900.0,
                p: 0.22,
                b: 10.0,
                range: 6.5,
                w8: 2.0,
                ..BLOW
            },
            Blow {
                key: "steam",
                name: "Steam",
                sh: "lane",
                len: some(14.0),
                w: some(4.5),
                wu: 1700.0,
                rec: 1000.0,
                p: 0.16,
                b: 6.0,
                el: Some("fire"),
                range: 13.0,
                w8: 1.0,
                ..BLOW
            },
        ],
    },
];

/// `KT_KINDS[key]`: a kind by its key.
pub fn kt_kind(key: &str) -> Option<&'static Kind> {
    KT_KIND_BY_K.iter().find(|k| k.key == key)
}

/// `src/net/ketch/ketchLink.js ktKindOf`: a kind by its wire number.
pub fn kt_kind_of(k: f64) -> Option<&'static Kind> {
    if k >= 0.0 && k.trunc() == k {
        KT_KIND_BY_K.get(k as usize)
    } else {
        None
    }
}
