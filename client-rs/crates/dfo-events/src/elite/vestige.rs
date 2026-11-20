//! The Vestiges, Masteries, Capstones and Accords a company carries, ported from `src/net/eliteGates/egVestige.js`:
//! the tables, a holder's rank and value, the families resonating, the Accords between two holders and a card's words.

use dfo_motor::jsmath;

use crate::js::{num_str, round, JsMath};

/// How near an Accord's mates stand, in metres.
pub const EG_ACCORD_M: f64 = 10.0;
/// How long Shield-Hymn lasts.
pub const EG_HYMN_MS: f64 = 4000.0;
/// The Wall's share.
pub const EG_WALL_X: f64 = 0.1;
/// The echo's quantum.
pub const EG_ECHO_Q: f64 = 1_073_741_824.0;
/// Bloodied Fury's health line.
pub const EG_BLOODIED_UNDER: f64 = 0.5;
/// The most a holder's declared Vestiges grow its damage bucket.
pub const EG_BUCKET_X_MAX: f64 = 1.25;
/// Momentum's step.
pub const EG_MOMENTUM_STEP: f64 = 0.04;
/// Second Wind's health line.
pub const EG_SECOND_WIND_UNDER: f64 = 0.3;
/// The Vestige families.
pub const EG_V_FAMILIES: [&str; 5] = ["stone", "blade", "hunt", "arcana", "fellowship"];

fn pc(v: f64) -> String {
    format!("{}%", num_str(round(v * 100.0)))
}

/// A Vestige: a card of three ranks.
#[derive(Clone, Copy, Debug)]
pub struct Vestige {
    /// Its id (its index).
    pub id: usize,
    /// Its key.
    pub key: &'static str,
    /// Its family.
    pub fam: &'static str,
    /// Its name.
    pub name: &'static str,
    /// Its value at each rank.
    pub v: [f64; 3],
    /// What it grows the damage bucket by at each rank.
    pub x: Option<[f64; 3]>,
    /// Who judges it: "client", "word" or "relay".
    pub by: &'static str,
    /// Its aura's reach.
    pub aura: Option<f64>,
    /// Its words at a value.
    pub line: fn(f64) -> String,
}

const fn vt(
    id: usize,
    key: &'static str,
    fam: &'static str,
    name: &'static str,
    v: [f64; 3],
    by: &'static str,
    line: fn(f64) -> String,
) -> Vestige {
    Vestige { id, key, fam, name, v, x: None, by, aura: None, line }
}

/// `EG_VESTIGES`.
pub const EG_VESTIGES: [Vestige; 27] = [
    vt(0, "stoneskin", "stone", "Stoneskin", [0.1, 0.18, 0.25], "client", |v| format!("+{} maximum health.", pc(v))),
    vt(1, "ironfooting", "stone", "Iron Footing", [0.35, 0.65, 1.0], "client", |v| {
        format!("You are pushed {} less.", pc(v))
    }),
    vt(2, "secondwind", "stone", "Second Wind", [0.15, 0.25, 0.35], "client", |v| {
        format!("Once a hall, falling under {} health heals you {}.", pc(EG_SECOND_WIND_UNDER), pc(v))
    }),
    Vestige {
        aura: Some(6.0),
        ..vt(3, "bastion", "stone", "Bastion", [0.04, 0.08, 0.12], "word", |v| {
            format!("Allies within 6 m take {} less damage.", pc(v))
        })
    },
    vt(4, "oath", "stone", "Challenger's Oath", [1.5, 2.0, 2.5], "relay", |v| {
        format!("Your threat x{}, and lords' blows hurt you less.", num_str(v))
    }),
    Vestige {
        x: Some([1.04, 1.07, 1.1]),
        ..vt(5, "searing", "blade", "Searing Edge", [3.0, 6.0, 9.0], "client", |v| {
            format!("Melee hits deal +{} fire damage.", num_str(v))
        })
    },
    Vestige {
        x: Some([1.05, 1.07, 1.09]),
        ..vt(6, "momentum", "blade", "Momentum", [3.0, 4.0, 5.0], "client", |v| {
            format!("Each hit on one target adds {} damage, up to {} times.", pc(EG_MOMENTUM_STEP), num_str(v))
        })
    },
    vt(7, "sweeping", "blade", "Sweeping Arc", [0.2, 0.35, 0.5], "relay", |v| {
        format!("Melee hits splash {} of their damage onto adds within 3 m.", pc(v))
    }),
    Vestige {
        x: Some([1.03, 1.05, 1.07]),
        ..vt(8, "bloodied", "blade", "Bloodied Fury", [0.1, 0.18, 0.25], "client", |v| {
            format!("+{} damage while under half health.", pc(v))
        })
    },
    vt(9, "culling", "blade", "Culling Edge", [0.3, 0.45, 0.6], "relay", |v| {
        format!("+{} damage to adds under a quarter health.", pc(v))
    }),
    vt(10, "longsight", "hunt", "Long Sight", [0.08, 0.14, 0.2], "relay", |v| {
        format!("Arrows and spells deal +{} from beyond 12 m.", pc(v))
    }),
    vt(11, "featherstep", "hunt", "Featherstep", [0.2, 0.35, 0.5], "client", |v| {
        format!("Crumbling ground holds {} s longer under you, and falls cost less.", num_str(v))
    }),
    vt(12, "fade", "hunt", "Fade", [1.5, 2.5, 3.5], "relay", |v| {
        format!("After you strike, adds lose track of you for {} s.", num_str(v))
    }),
    vt(13, "huntersmark", "hunt", "Hunter's Mark", [0.05, 0.08, 0.12], "relay", |v| {
        format!("Your first arrow from beyond 12 m marks a foe, and the company deals +{} damage to it.", pc(v))
    }),
    vt(14, "fleetfoot", "hunt", "Fleetfoot", [0.04, 0.07, 0.1], "client", |v| format!("Run speed +{}.", pc(v))),
    vt(15, "focus", "arcana", "Battlemage's Focus", [0.1, 0.18, 0.25], "client", |v| format!("Spell cost -{}.", pc(v))),
    Vestige {
        x: Some([1.08, 1.14, 1.2]),
        ..vt(16, "overcharge", "arcana", "Overcharge", [0.08, 0.14, 0.2], "client", |v| {
            format!("Spell damage +{}.", pc(v))
        })
    },
    vt(17, "spellbane", "arcana", "Spellbane", [10.0, 18.0, 25.0], "client", |v| {
        format!("Every resistance +{}.", num_str(v))
    }),
    vt(18, "shieldweaver", "arcana", "Shieldweaver", [0.2, 0.35, 0.5], "client", |v| {
        format!("Your Shield spell absorbs {} more.", pc(v))
    }),
    Vestige {
        x: Some([1.05, 1.08, 1.11]),
        ..vt(19, "echo", "arcana", "Arcane Echo", [0.1, 0.16, 0.22], "client", |v| {
            format!("{} of your damage spells repeat at half strength.", pc(v))
        })
    },
    vt(20, "rally", "fellowship", "Rally", [0.08, 0.14, 0.2], "word", |v| {
        format!("When a hall's door opens, the company heals {}.", pc(v))
    }),
    Vestige {
        aura: Some(10.0),
        ..vt(21, "standard", "fellowship", "Spire's Standard", [0.04, 0.07, 0.1], "relay", |v| {
            format!("Allies within 10 m deal +{} damage.", pc(v))
        })
    },
    vt(22, "watchfire", "fellowship", "Watchfire", [0.15, 0.25, 0.35], "relay", |v| {
        format!("The company sees blows aimed near you {} s sooner.", num_str(v))
    }),
    vt(23, "fallensdue", "fellowship", "Fallen's Due", [0.1, 0.15, 0.2], "relay", |v| {
        format!("When an ally falls, the rest deal +{} damage for the hall.", pc(v))
    }),
    vt(24, "steadfast", "fellowship", "Steadfast Line", [0.05, 0.1, 0.15], "client", |v| {
        format!("With 3 allies within 8 m, you take {} less damage.", pc(v))
    }),
    vt(25, "mender", "fellowship", "Mender's Grace", [0.15, 0.25, 0.35], "word", |v| {
        format!("Your heals on allies are {} stronger.", pc(v))
    }),
    vt(26, "lifeline", "fellowship", "Lifeline", [0.2, 0.25, 0.3], "word", |v| {
        format!("Healing an ally under 30% health makes them take {} less damage for 3 s.", pc(v))
    }),
];

/// `EG_V_BY_KEY`.
pub fn eg_v_by_key(key: &str) -> Option<&'static Vestige> {
    EG_VESTIGES.iter().find(|v| v.key == key)
}

/// A Mastery: one held at a time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mastery {
    /// Its id (from 100).
    pub id: usize,
    /// Its key.
    pub key: &'static str,
    /// Its family.
    pub fam: &'static str,
    /// Its name.
    pub name: &'static str,
    /// What it does.
    pub line: &'static str,
}

/// `EG_MASTERIES`.
pub const EG_MASTERIES: [Mastery; 5] = [
    Mastery { id: 100, key: "immovable", fam: "stone", name: "Immovable", line: "Stand still for 1 s on a fight floor to take 25% less damage and ignore pushes until you move." },
    Mastery { id: 101, key: "counterstroke", fam: "blade", name: "Counterstroke", line: "Strike a lord in melee within 0.6 s after its blow lands near you for x1.4 damage." },
    Mastery {
        id: 102,
        key: "spotter",
        fam: "hunt",
        name: "Spotter",
        line: "Your arrow from beyond 12 m spots a foe for 8 s. The company deals it +10% damage, and an add loses the attack it is winding.",
    },
    Mastery { id: 103, key: "spillover", fam: "arcana", name: "Spillover", line: "A spell's overkill on an add carries to the nearest add within 6 m." },
    Mastery { id: 104, key: "spirebridge", fam: "fellowship", name: "Spirebridge", line: "Once a span, raise a gold bridge over the next gap for 6 s." },
];

/// `EG_M_BY_ID`.
pub fn eg_m_by_id(id: f64) -> Option<&'static Mastery> {
    EG_MASTERIES.iter().find(|m| m.id as f64 == id)
}

/// `EG_SPIREBRIDGE_ID`.
pub const EG_SPIREBRIDGE_ID: f64 = 104.0;

/// A family's capstone: its name and words (`EG_CAPSTONES`).
pub fn eg_capstone(fam: &str) -> Option<(&'static str, &'static str)> {
    Some(match fam {
        "stone" => ("Rooted", "You cannot be pushed, and your threat doubles."),
        "blade" => ("Bladestorm", "Every fifth melee blow strikes every foe within 3 m."),
        "hunt" => ("Deadeye", "An arrow from beyond 12 m pierces the add behind its target."),
        "arcana" => ("Spellweave", "Every fourth damage spell costs nothing."),
        "fellowship" => (
            "Rallying Cry",
            "Rally's heal and the company's Second Winds come again at each Court phase and when a hall's door opens.",
        ),
        _ => return None,
    })
}

/// `EG_V_FAMILY_NAMES`.
pub fn eg_v_family_name(fam: &str) -> Option<&'static str> {
    Some(match fam {
        "stone" => "Stone",
        "blade" => "Blade",
        "hunt" => "Hunt",
        "arcana" => "Arcana",
        "fellowship" => "Fellowship",
        _ => return None,
    })
}

/// An Accord: two Vestiges held by two mates near each other.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Accord {
    /// Its key.
    pub key: &'static str,
    /// Its name.
    pub name: &'static str,
    /// One Vestige.
    pub a: &'static str,
    /// The other.
    pub b: &'static str,
    /// What it does.
    pub line: &'static str,
}

/// `EG_ACCORDS`.
pub const EG_ACCORDS: [Accord; 8] = [
    Accord {
        key: "hammer",
        name: "Hammer and Anvil",
        a: "oath",
        b: "huntersmark",
        line: "A foe under Hunter's Mark takes +8% damage from the Challenger's Oath holder.",
    },
    Accord {
        key: "hymn",
        name: "Shield-Hymn",
        a: "bastion",
        b: "rally",
        line: "Rally's heal also gives 4 s of Bastion's protection.",
    },
    Accord {
        key: "ambush",
        name: "Ambush",
        a: "fade",
        b: "standard",
        line: "Your first blow after a Fade deals +15% near the Standard.",
    },
    Accord {
        key: "kindled",
        name: "Kindled Steel",
        a: "searing",
        b: "overcharge",
        line: "Searing Edge's melee fire splashes 2 m.",
    },
    Accord {
        key: "farwatch",
        name: "Far Watch",
        a: "longsight",
        b: "watchfire",
        line: "Blows aimed at the Long Sight holder are seen even sooner.",
    },
    Accord {
        key: "livingwall",
        name: "Living Wall",
        a: "stoneskin",
        b: "mender",
        line: "Heals on the Stoneskin holder are 10% stronger.",
    },
    Accord {
        key: "noquarter",
        name: "No Quarter",
        a: "culling",
        b: "fallensdue",
        line: "While Fallen's Due is active, Culling Edge works on adds under a third of their health.",
    },
    Accord {
        key: "warchorus",
        name: "War-Chorus",
        a: "echo",
        b: "standard",
        line: "Near the Standard, Arcane Echo repeats at full strength.",
    },
];

/// A holder's Vestiges: `[id, rank]` pairs.
pub type Held = [(f64, f64)];

/// `egRankOf`: a holder's rank in a Vestige (0 when not held).
pub fn eg_rank_of(vs: &Held, key: &str) -> f64 {
    let Some(v) = eg_v_by_key(key) else { return 0.0 };
    vs.iter().find(|p| p.0 == v.id as f64).map_or(0.0, |p| p.1)
}

/// `egVOf`: a holder's value in a Vestige.
pub fn eg_v_of(vs: &Held, key: &str) -> f64 {
    let r = eg_rank_of(vs, key);
    if r == 0.0 || r.is_nan() {
        return 0.0;
    }
    let v = eg_v_by_key(key).map(|v| v.v);
    if r >= 1.0 && r.fract() == 0.0 {
        v.and_then(|v| v.get(r as usize - 1).copied()).unwrap_or(f64::NAN)
    } else {
        f64::NAN
    }
}

/// `egResonance`: the families a holder holds three of.
pub fn eg_resonance(vs: &Held) -> Vec<&'static str> {
    EG_V_FAMILIES
        .iter()
        .copied()
        .filter(|f| {
            vs.iter()
                .filter(|(id, _)| {
                    *id >= 0.0 && id.fract() == 0.0 && EG_VESTIGES.get(*id as usize).is_some_and(|v| v.fam == *f)
                })
                .count()
                >= 3
        })
        .collect()
}

/// A company member as the Accords read it.
#[derive(Clone, Debug, PartialEq)]
pub struct Mate {
    /// Its id.
    pub sub: String,
    /// Its Vestiges.
    pub vs: Vec<(f64, f64)>,
    /// Where it stands.
    pub x: f64,
    /// Where it stands.
    pub z: f64,
}

/// `egHymnOf`: the Bastion holders a Rally holder stands near.
pub fn eg_hymn_of(ms: &[Mate]) -> Vec<String> {
    let rally: Vec<&Mate> = ms.iter().filter(|m| eg_rank_of(&m.vs, "rally") > 0.0).collect();
    ms.iter()
        .filter(|b| {
            eg_rank_of(&b.vs, "bastion") > 0.0
                && rally.iter().any(|r| r.sub != b.sub && jsmath::hypot2(r.x - b.x, r.z - b.z) <= EG_ACCORD_M)
        })
        .map(|b| b.sub.clone())
        .collect()
}

/// `egAccordMates`: the mates near `me` who hold the other half of an Accord (`as_b` reads `me` as its second half).
pub fn eg_accord_mates(ms: &[Mate], me: &str, key: &str, as_b: bool) -> Vec<String> {
    let (Some(a), Some(m)) = (EG_ACCORDS.iter().find(|a| a.key == key), ms.iter().find(|x| x.sub == me)) else {
        return vec![];
    };
    let (mine, other) = if as_b { (a.b, a.a) } else { (a.a, a.b) };
    if !(eg_rank_of(&m.vs, mine) > 0.0) {
        return vec![];
    }
    ms.iter()
        .filter(|o| {
            o.sub != me && eg_rank_of(&o.vs, other) > 0.0 && jsmath::hypot2(o.x - m.x, o.z - m.z) <= EG_ACCORD_M
        })
        .map(|o| o.sub.clone())
        .collect()
}

/// `egDeclaredX`: what a holder's declared Vestiges grow its damage bucket by, capped.
pub fn eg_declared_x(vs: &Held) -> f64 {
    let mut x = 1.0;
    for &(id, r) in vs {
        let v = if id >= 0.0 && id.fract() == 0.0 { EG_VESTIGES.get(id as usize) } else { None };
        if let Some(xs) = v.and_then(|v| v.x) {
            x *= if r >= 1.0 && r.fract() == 0.0 {
                xs.get(r as usize - 1).copied().unwrap_or(f64::NAN)
            } else {
                f64::NAN
            };
        }
    }
    EG_BUCKET_X_MAX.js_min(x)
}

/// `egCardText`: a card's name, words and family (the next rank of a Vestige a holder has; a Mastery from 100).
pub fn eg_card_text(card: f64, vs: &Held) -> (String, String, &'static str) {
    if card >= 100.0 {
        return eg_m_by_id(card).map_or((String::new(), String::new(), ""), |m| {
            (format!("{} (Mastery)", m.name), m.line.to_string(), m.fam)
        });
    }
    let Some(v) = (if card >= 0.0 && card.fract() == 0.0 { EG_VESTIGES.get(card as usize) } else { None }) else {
        return (String::new(), String::new(), "");
    };
    let r = 3f64.js_min(eg_rank_of(vs, v.key) + 1.0) as usize;
    (format!("{} {}", v.name, ["I", "II", "III"][r - 1]), (v.line)(v.v[r - 1]), v.fam)
}

/// `egAccordsOf`: the Accords two holders make.
pub fn eg_accords_of(a: &Held, b: &Held) -> Vec<&'static Accord> {
    let has = |vs: &Held, k: &str| eg_rank_of(vs, k) > 0.0;
    EG_ACCORDS.iter().filter(|x| (has(a, x.a) && has(b, x.b)) || (has(a, x.b) && has(b, x.a))).collect()
}

/// An Accord a card would make with a mate: its key, the mate's name, and the mate's Vestige.
#[derive(Clone, Debug, PartialEq)]
pub struct CardAccord {
    /// The Accord's key.
    pub key: &'static str,
    /// The mate's name.
    pub name: String,
    /// The mate's Vestige's name.
    pub with: &'static str,
}

/// `egCardAccords`: the Accords a Vestige card (not yet held) would make with the company (`[name, vs]` each).
pub fn eg_card_accords(card: f64, vs: &Held, co: &[(String, Vec<(f64, f64)>)]) -> Vec<CardAccord> {
    let v = if (0.0..100.0).contains(&card) && card.fract() == 0.0 { EG_VESTIGES.get(card as usize) } else { None };
    let Some(v) = v.filter(|v| !(eg_rank_of(vs, v.key) > 0.0)) else { return vec![] };
    let mut out = Vec::new();
    for a in &EG_ACCORDS {
        let other = if a.a == v.key {
            Some(a.b)
        } else if a.b == v.key {
            Some(a.a)
        } else {
            None
        };
        if let Some(other) = other {
            for (name, ovs) in co {
                if eg_rank_of(ovs, other) > 0.0 {
                    out.push(CardAccord {
                        key: a.key,
                        name: name.clone(),
                        with: eg_v_by_key(other).map_or("", |v| v.name),
                    });
                }
            }
        }
    }
    out
}
