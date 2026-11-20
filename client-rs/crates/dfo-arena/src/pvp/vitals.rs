//! A flagged fighter's three pools as the relay's ledgers (src/net/wild/pvpVitals.js): magicka and fatigue paid per cast
//! and swing, health rising only out of a credit the relay grants, and the `vit` report's declarations (`DECLARE`). The
//! referees (net/siege, net/wild) ask these of a fighter; the client builds its `vit` report from `DECLARE`.
//!
//! CLIENT-DECIDES: a report from an unflagged or unheard fighter sets both ledgers to the game's own word
//! (`vitals_report`, src/net/wild/pvpVitals.js `vitalsReport`), and the declarations (`use`) are the game's word that it drank or cast.

use std::collections::BTreeMap;

use super::js::{ceil, is_safe_int, max, min, round};

/// A ledger's whole, in parts (src/net/wild/pvpVitals.js `VITAL_WHOLE`).
pub const VITAL_WHOLE: f64 = 10_000.0;

/// The PvP bar's price list by the kit's order, per cent of maximum magicka (src/net/wild/pvpVitals.js `KIT_COSTS`).
pub const KIT_COSTS: [(&str, f64); 11] = [
    ("damage", 8.0),
    ("heal", 12.0),
    ("shield", 15.0),
    ("resist", 12.0),
    ("reflect", 12.0),
    ("absorb", 12.0),
    ("fortify", 10.0),
    ("regen", 10.0),
    ("jump", 6.0),
    ("speed", 6.0),
    ("resurrect", 25.0),
];

/// A kit price by id (`KIT_COSTS[id]`).
pub fn kit_cost_of(id: &str) -> Option<f64> {
    KIT_COSTS.iter().find(|(k, _)| *k == id).map(|(_, c)| *c)
}

/// An ally cast frame's first effect type to its cheapest kit price (src/net/wild/pvpVitals.js `KIT_COST_BY_TYPE`).
pub fn kit_cost_by_type(kind: i64) -> Option<f64> {
    match kind {
        10 => Some(12.0),
        35 => Some(15.0),
        8 => Some(12.0),
        21 => Some(12.0),
        20 => Some(12.0),
        9 => Some(6.0),
        18 => Some(10.0),
        27 => Some(6.0),
        _ => None,
    }
}

/// `PVP_VITALS` (src/net/wild/pvpVitals.js): the ledgers' numbers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PvpVitalsConsts {
    /// Health credit regen a second, parts.
    pub hp_regen: f64,
    /// Magicka regen a second, parts.
    pub mp_regen: f64,
    /// The potion clock, ms.
    pub potion_ms: f64,
    /// A magicka potion, parts.
    pub mp_potion: f64,
    /// A fatigue potion, parts.
    pub fp_potion: f64,
    /// A paid buff's minute, ms.
    pub buff_ms: f64,
    /// The kit heal's share at Restoration 100, per cent.
    pub heal_lo: f64,
    /// The kit heal's share at Restoration 300, per cent.
    pub heal_hi: f64,
    /// A swing's fatigue, parts.
    pub swing: f64,
    /// A second's run past the fastest walk, parts.
    pub run_per_s: f64,
    /// The fastest walk, m/s.
    pub walk_mps: f64,
    /// One cast's area window, ms.
    pub cast_ms: f64,
    /// The most health credit held, of the whole.
    pub credit_max: f64,
    /// The most regen banks, of the whole.
    pub regen_bank: f64,
    /// How long a paid heal's credit waits, ms.
    pub credit_ms: f64,
    /// The closest two honest arrows come, ms.
    pub shaft_ms: f64,
    /// The arrows (and swings) a late network may bunch.
    pub shaft_burst: f64,
    /// The quickest honest swing, ms.
    pub swing_ms: f64,
    /// A paid Regenerate's most a second, per cent of health.
    pub regen_kit: f64,
}

/// `PVP_VITALS` (src/net/wild/pvpVitals.js).
pub const PVP_VITALS: PvpVitalsConsts = PvpVitalsConsts {
    hp_regen: 10.0,
    mp_regen: 5.0,
    potion_ms: 15_000.0,
    mp_potion: 6_000.0,
    fp_potion: 5_000.0,
    buff_ms: 60_000.0,
    heal_lo: 25.0,
    heal_hi: 35.0,
    swing: 5.0,
    run_per_s: 80.0,
    walk_mps: 8.9,
    cast_ms: 1_500.0,
    credit_max: 1.0,
    regen_bank: 0.05,
    credit_ms: 5_000.0,
    shaft_ms: 250.0,
    shaft_burst: 2.0,
    swing_ms: 450.0,
    regen_kit: 4.0,
};

/// BOW-FAST's cut (src/net/wild/pvpVitals.js `RELAY_BOW_FAST`): per cent a stack, the most stacks, the window, s.
pub const RELAY_BOW_FAST_CUT: f64 = 20.0;
/// `RELAY_BOW_FAST.most` (src/net/wild/pvpVitals.js).
pub const RELAY_BOW_FAST_MOST: f64 = 4.0;
/// `RELAY_BOW_FAST.within` (src/net/wild/pvpVitals.js).
pub const RELAY_BOW_FAST_WITHIN: f64 = 1.0;

/// A bow's own window by its template, s (src/net/wild/pvpVitals.js `BOW_FAST_WITHIN`).
pub fn bow_fast_within(w: Option<f64>) -> Option<f64> {
    match w {
        Some(129.0) => Some(0.75),
        Some(130.0) => Some(1.25),
        _ => None,
    }
}

/// The `vit` report's declarations (src/net/wild/pvpVitals.js `DECLARE`): a potion, or a kit spell on myself (10 + its
/// place in the kit's order).
pub const DECLARE_HP_POTION: f64 = 1.0;
/// `DECLARE.mpPotion` (src/net/wild/pvpVitals.js).
pub const DECLARE_MP_POTION: f64 = 2.0;
/// `DECLARE.otherPotion` (src/net/wild/pvpVitals.js).
pub const DECLARE_OTHER_POTION: f64 = 3.0;
/// `DECLARE.kit` (src/net/wild/pvpVitals.js).
pub const DECLARE_KIT: f64 = 10.0;
/// The last declaration (src/net/wild/pvpVitals.js `DECLARE_MAX`).
pub const DECLARE_MAX: f64 = DECLARE_KIT + KIT_COSTS.len() as f64 - 1.0;
/// The most declarations a report carries (src/net/wild/pvpVitals.js `DECLARES_PER_REPORT`).
pub const DECLARES_PER_REPORT: usize = 8;

/// The declaration for a kit spell cast on myself, by id (`DECLARE.kit + KIT_ORDER.indexOf(id)`).
pub fn declare_kit(id: &str) -> Option<f64> {
    KIT_COSTS.iter().position(|(k, _)| *k == id).map(|i| DECLARE_KIT + i as f64)
}

/// The most health a character of signed level `cl` may claim (src/net/wild/pvpVitals.js `healthCapAt`; `cap` 3000).
pub fn health_cap_at(cl: Option<f64>, cap: f64) -> f64 {
    match cl {
        Some(c) if is_safe_int(c) && c >= 1.0 => min(cap, ceil((cap * (55.0 + 35.0 * (min(c, 45.0) - 1.0))) / 1595.0)),
        _ => cap,
    }
}

/// A Heal Health potion's most at signed level `cl` (src/net/wild/pvpVitals.js `potionHealAt`).
pub fn potion_heal_at(cl: Option<f64>) -> f64 {
    5.0 + 19.0
        * match cl {
            Some(c) if is_safe_int(c) && c >= 1.0 => c,
            _ => 45.0,
        }
}

/// A kit heal's share of the whole at Restoration `resto`, per cent (src/net/wild/pvpVitals.js `kitHealShare`).
pub fn kit_heal_share(resto: f64) -> f64 {
    let r = if resto.is_nan() { 0.0 } else { resto };
    PVP_VITALS.heal_lo + (PVP_VITALS.heal_hi - PVP_VITALS.heal_lo) * max(0.0, min(1.0, (r - 100.0) / 200.0))
}

/// A fighter's ledgers (src/net/wild/pvpVitals.js `Vitals`).
#[derive(Debug, Clone, PartialEq)]
pub struct Vitals {
    /// A report has anchored them.
    pub heard: bool,
    /// Magicka, parts.
    pub mp: f64,
    /// Fatigue, parts.
    pub fp: f64,
    /// Health credit.
    pub credit: f64,
    /// When a paid heal last credited it.
    pub credit_at: f64,
    /// When the ledgers last accrued.
    pub at: f64,
    /// Each potion's last drink, by declaration.
    pub potion: BTreeMap<u8, f64>,
    /// A paid Shield runs till.
    pub shield_to: f64,
    /// A paid Absorb runs till.
    pub absorb_to: f64,
    /// A paid Regenerate runs till.
    pub regen_to: f64,
    /// The last paid cast's number.
    pub cast_c: f64,
    /// When it was paid.
    pub cast_at: f64,
    /// The targets it landed on.
    pub cast_to: Vec<String>,
    /// The arrows in hand.
    pub shafts: f64,
    /// When they were counted.
    pub shaft_at: f64,
    /// BOW-FAST's stacks.
    pub fast_k: f64,
    /// The last shaft's time.
    pub fast_at: f64,
    /// SWING-RATE's count by target: swings in hand, when counted.
    pub swings: BTreeMap<String, (f64, f64)>,
}

/// A fighter as the ledgers read it: its health's top (`max`) and its ledgers (made on first touch).
#[derive(Debug, Clone, PartialEq)]
pub struct VitalFighter {
    /// Its health's top (`f.max`).
    pub max: f64,
    /// Its ledgers (`f.vitals`).
    pub vitals: Option<Vitals>,
}

impl VitalFighter {
    /// A fighter with no ledgers yet.
    pub fn new(max: f64) -> Self {
        VitalFighter { max, vitals: None }
    }
}

/// A fighter's ledgers, made unheard (src/net/wild/pvpVitals.js `vitalsOf`).
pub fn vitals_of(f: &mut VitalFighter, now: f64) -> &mut Vitals {
    f.vitals.get_or_insert_with(|| Vitals {
        heard: false,
        mp: VITAL_WHOLE,
        fp: VITAL_WHOLE,
        credit: 0.0,
        credit_at: f64::NEG_INFINITY,
        at: now,
        potion: BTreeMap::new(),
        shield_to: 0.0,
        absorb_to: 0.0,
        regen_to: 0.0,
        cast_c: 0.0,
        cast_at: 0.0,
        cast_to: Vec::new(),
        shafts: PVP_VITALS.shaft_burst,
        shaft_at: now,
        fast_k: 0.0,
        fast_at: f64::NEG_INFINITY,
        swings: BTreeMap::new(),
    })
}

/// The regen since the ledgers last moved (src/net/wild/pvpVitals.js `accrue`).
fn accrue(fmax: f64, v: &mut Vitals, now: f64) {
    let s = max(0.0, now - v.at) / 1000.0;
    let from = v.at;
    v.at = now;
    v.mp = min(VITAL_WHOLE, v.mp + s * PVP_VITALS.mp_regen);
    let bank = fmax * PVP_VITALS.regen_bank;
    if now - v.credit_at > PVP_VITALS.credit_ms {
        v.credit = min(v.credit, bank);
    }
    if v.credit < bank {
        v.credit = min(bank, v.credit + (s * PVP_VITALS.hp_regen * fmax) / VITAL_WHOLE);
    }
    let rs = max(0.0, min(now, v.regen_to) - from) / 1000.0;
    if rs > 0.0 {
        v.credit = min(fmax * PVP_VITALS.credit_max, v.credit + (rs * PVP_VITALS.regen_kit * fmax) / 100.0);
        v.credit_at = now;
    }
}

fn touch(f: &mut VitalFighter, now: f64) -> (f64, &mut Vitals) {
    let m = f.max;
    let v = vitals_of(f, now);
    accrue(m, v, now);
    (m, v)
}

fn share(n: f64) -> f64 {
    max(0.0, min(VITAL_WHOLE, round(n)))
}

fn parts(pct: f64) -> f64 {
    round((pct * VITAL_WHOLE) / 100.0)
}

/// Pay `pct` of magicka now: false (nothing spent) where the ledger is short (src/net/wild/pvpVitals.js `payMagicka`).
pub fn pay_magicka(f: &mut VitalFighter, pct: f64, now: f64) -> bool {
    let (_, v) = touch(f, now);
    let p = parts(pct);
    if v.mp < p {
        return false;
    }
    v.mp -= p;
    true
}

/// Pay `n` parts of fatigue: false where the ledger is short (src/net/wild/pvpVitals.js `payFatigue`).
pub fn pay_fatigue(f: &mut VitalFighter, n: f64, now: f64) -> bool {
    let v = vitals_of(f, now);
    if v.fp < n {
        return false;
    }
    v.fp -= n;
    true
}

/// BOW-RATE: an arrow loosed now, false where it comes sooner than the bow allows (src/net/wild/pvpVitals.js `shaftPaid`).
pub fn shaft_paid(f: &mut VitalFighter, now: f64) -> bool {
    let v = vitals_of(f, now);
    v.shafts = min(PVP_VITALS.shaft_burst, v.shafts + max(0.0, now - v.shaft_at) / PVP_VITALS.shaft_ms);
    v.shaft_at = now;
    if v.shafts < 1.0 {
        return false;
    }
    v.shafts -= 1.0;
    true
}

/// BOW-FAST: a judged shaft's claim `d` from the bow of template `w`, after its stacks (src/net/wild/pvpVitals.js
/// `bowFastCut`).
pub fn bow_fast_cut(f: &mut VitalFighter, d: f64, now: f64, w: Option<f64>) -> f64 {
    let v = vitals_of(f, now);
    let within = bow_fast_within(w).unwrap_or(RELAY_BOW_FAST_WITHIN);
    v.fast_k = if now - v.fast_at < within * 1000.0 { min(RELAY_BOW_FAST_MOST, v.fast_k + 1.0) } else { 0.0 };
    v.fast_at = now;
    if v.fast_k > 0.0 && d > 0.0 {
        max(1.0, round((d * (100.0 - RELAY_BOW_FAST_CUT * v.fast_k)) / 100.0))
    } else {
        d
    }
}

/// SWING-RATE: a melee blow on `to` now, false where it comes sooner than the quickest swing allows
/// (src/net/wild/pvpVitals.js `swingPaid`).
pub fn swing_paid(f: &mut VitalFighter, to: &str, now: f64) -> bool {
    let v = vitals_of(f, now);
    let (n, at) = v.swings.get(to).copied().unwrap_or((PVP_VITALS.shaft_burst, now));
    let left = min(PVP_VITALS.shaft_burst, n + max(0.0, now - at) / PVP_VITALS.swing_ms);
    if left < 1.0 {
        return false;
    }
    v.swings.retain(|_, s| !(now - s.1 > 10_000.0));
    v.swings.insert(to.to_owned(), (left - 1.0, now));
    true
}

/// A heal of `hp` the relay saw paid for, credited (src/net/wild/pvpVitals.js `creditHeal`).
pub fn credit_heal(f: &mut VitalFighter, hp: f64, now: f64) {
    let (m, v) = touch(f, now);
    v.credit = min(m * PVP_VITALS.credit_max, v.credit + max(0.0, hp));
    v.credit_at = now;
}

/// The health credit held now, its regen counted (src/net/wild/pvpVitals.js `healCredit`).
pub fn heal_credit(f: &mut VitalFighter, now: f64) -> f64 {
    touch(f, now).1.credit
}

/// Spend `n` of the credit (src/net/wild/pvpVitals.js `spendCredit`).
pub fn spend_credit(f: &mut VitalFighter, n: f64, now: f64) {
    let v = vitals_of(f, now);
    v.credit = max(0.0, v.credit - max(0.0, n));
}

/// Whether a paid Shield runs (src/net/wild/pvpVitals.js `shieldPaid`).
pub fn shield_paid(f: &VitalFighter, now: f64) -> bool {
    f.vitals.as_ref().map_or(0.0, |v| v.shield_to) > now
}

/// A paid kit spell landed on `t` (src/net/wild/pvpVitals.js `kitLanded`): a heal's credit (`hp` the frame's own, else
/// the kit's share at `resto`), a Shield's, an Absorb's or a Regenerate's minute.
pub fn kit_landed(t: &mut VitalFighter, id: &str, now: f64, hp: Option<f64>, resto: f64) {
    vitals_of(t, now);
    match id {
        "heal" => {
            let want = hp.unwrap_or_else(|| (t.max * kit_heal_share(resto)) / 100.0);
            let h = min((t.max * PVP_VITALS.heal_hi) / 100.0, want);
            credit_heal(t, h, now);
        }
        "shield" => vitals_of(t, now).shield_to = now + PVP_VITALS.buff_ms,
        "absorb" => vitals_of(t, now).absorb_to = now + PVP_VITALS.buff_ms,
        "regen" => {
            let (_, v) = touch(t, now);
            v.regen_to = now + PVP_VITALS.buff_ms;
        }
        _ => {}
    }
}

/// The `vit` report's ledger fields (src/net/wire.js validVitIn): `mp` and `fp` shares (NaN for none), `use` declarations
/// (NaN for an entry that is not a number; None for no list).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VitReport {
    /// Magicka share.
    pub mp: f64,
    /// Fatigue share.
    pub fp: f64,
    /// Declarations.
    pub uses: Option<Vec<f64>>,
}

/// How a report is read (`vitalsReport`'s options).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VitReportOpts {
    /// The fighter's flag.
    pub flagged: bool,
    /// A fresh report (its declarations counted).
    pub fresh: bool,
    /// The signed level.
    pub cl: Option<f64>,
    /// Restoration, for a kit heal's share.
    pub resto: f64,
}

impl Default for VitReportOpts {
    fn default() -> Self {
        VitReportOpts { flagged: false, fresh: true, cl: None, resto: 0.0 }
    }
}

/// A report's vitals on fighter `f` (src/net/wild/pvpVitals.js `vitalsReport`): unflagged or never heard, the game's
/// word anchors both ledgers; flagged, each fresh declaration is paid for and credited.
pub fn vitals_report(f: &mut VitalFighter, report: &VitReport, now: f64, o: &VitReportOpts) {
    let (_, v) = touch(f, now);
    if !o.flagged || !v.heard {
        // CLIENT-DECIDES: the game's own magicka and fatigue anchor the relay's ledgers (src/net/wild/pvpVitals.js `vitalsReport`)
        v.mp = if report.mp.is_finite() { share(report.mp) } else { VITAL_WHOLE };
        v.fp = if report.fp.is_finite() { share(report.fp) } else { VITAL_WHOLE };
        v.heard = true;
        if !o.flagged {
            return;
        }
    }
    let Some(uses) = report.uses.as_ref().filter(|_| o.fresh) else { return };
    for &u in uses.iter().take(DECLARES_PER_REPORT) {
        if u == DECLARE_HP_POTION || u == DECLARE_MP_POTION || u == DECLARE_OTHER_POTION {
            let key = u as u8;
            let v = vitals_of(f, now);
            if now - v.potion.get(&key).copied().unwrap_or(f64::NEG_INFINITY) < PVP_VITALS.potion_ms {
                continue;
            }
            v.potion.insert(key, now);
            if u == DECLARE_HP_POTION {
                credit_heal(f, potion_heal_at(o.cl), now);
            } else if u == DECLARE_MP_POTION {
                v.mp = min(VITAL_WHOLE, v.mp + PVP_VITALS.mp_potion);
            } else {
                v.fp = min(VITAL_WHOLE, v.fp + PVP_VITALS.fp_potion);
            }
        } else if super::js::is_int(u) && (DECLARE_KIT..=DECLARE_MAX).contains(&u) {
            let (id, cost) = KIT_COSTS[(u - DECLARE_KIT) as usize];
            if id == "damage" || !pay_magicka(f, cost, now) {
                continue;
            }
            kit_landed(f, id, now, None, o.resto);
        }
    }
}

/// A harmful cast's price (src/net/wild/pvpVitals.js `castPaid`): the first landing of cast `c` pays the kit's Damage, a
/// landing on another target within the cast's window is free. False where it cannot pay.
pub fn cast_paid(f: &mut VitalFighter, c: Option<f64>, to: &str, now: f64) -> bool {
    let v = vitals_of(f, now);
    let numbered = c.filter(|&c| is_safe_int(c));
    if numbered == Some(v.cast_c) && now - v.cast_at < PVP_VITALS.cast_ms && !v.cast_to.iter().any(|t| t == to) {
        v.cast_to.push(to.to_owned());
        return true;
    }
    if !pay_magicka(f, 8.0, now) {
        return false;
    }
    if let Some(c) = numbered {
        let v = vitals_of(f, now);
        v.cast_c = c;
        v.cast_at = now;
        v.cast_to = vec![to.to_owned()];
    }
    true
}

/// An Absorb on `t` takes a landed harmful cast's price back (src/net/wild/pvpVitals.js `absorbLanded`).
pub fn absorb_landed(t: &mut VitalFighter, now: f64) {
    let v = vitals_of(t, now);
    if v.absorb_to > now {
        v.mp = min(VITAL_WHOLE, v.mp + parts(8.0));
    }
}

/// A step of `metres` in `ms` past the fastest walk is a run, paid from fatigue (src/net/wild/pvpVitals.js `runPaid`).
pub fn run_paid(f: &mut VitalFighter, metres: f64, ms: f64, now: f64) {
    if !(ms > 0.0) || !(metres > 0.0) || metres / (ms / 1000.0) <= PVP_VITALS.walk_mps {
        return;
    }
    let v = vitals_of(f, now);
    v.fp = max(0.0, v.fp - min(1.0, ms / 1000.0) * PVP_VITALS.run_per_s);
}

/// What the ledgers carry into another room: `(mp, fp)` (src/net/wild/pvpVitals.js `vitalsCarry`).
pub fn vitals_carry(f: &VitalFighter) -> Option<(f64, f64)> {
    f.vitals.as_ref().filter(|v| v.heard).map(|v| (round(v.mp), round(v.fp)))
}

/// The ledgers taken from another room's carry `(mp, fp)` (src/net/wild/pvpVitals.js `vitalsTake`).
pub fn vitals_take(f: &mut VitalFighter, c: Option<(f64, f64)>, now: f64) {
    let Some((mp, fp)) = c.filter(|(mp, fp)| mp.is_finite() && fp.is_finite()) else { return };
    let v = vitals_of(f, now);
    v.mp = share(mp);
    v.fp = share(fp);
    v.heard = true;
}
