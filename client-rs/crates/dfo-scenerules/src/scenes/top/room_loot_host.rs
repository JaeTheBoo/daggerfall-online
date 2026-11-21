//! Room loot's host rules (`src/scenes/roomLootHost.js` createRoomLoot): a body's room key, a mint's terms, a claim too old to
//! grant, the claims' frame (lapse, say again, give up, trim), a verdict's line and the takes and puts a list shows
//! since its last compose. The judging and composing laws are src/systems/roomLoot.js's (judgeRoomClaim,
//! composeRoomView, mergeRoomWord), and not here: see the crate's report.

use serde_json::Value;

use crate::js::t;

/// src/systems/roomLoot.js `ROOM_CLAIM_TIMEOUT_MS`: a claim with no verdict this long lapses.
pub const ROOM_CLAIM_TIMEOUT_MS: f64 = 4000.0;
/// src/systems/roomLoot.js `ROOM_PUT_RESAY_MS`: a put or claim with no verdict is said again this often.
pub const ROOM_PUT_RESAY_MS: f64 = 1500.0;
/// src/systems/loot/claimLedger.js `CLAIM_KEEP_MS`: a claim is given up this long after it was made.
pub const CLAIM_KEEP_MS: f64 = 300_000.0;
/// src/systems/loot/claimLedger.js `CLAIMS_KEPT_MAX`: the most lapsed claims kept for a late verdict.
pub const CLAIMS_KEPT_MAX: usize = 512;
/// The host waits this long for the room's memory before it mints a pile's terms, and another client this long for
/// the host's word before it mints at all (ms).
pub const ROOM_TERMS_WAIT_HOST_MS: f64 = 1500.0;
pub const ROOM_TERMS_WAIT_PEER_MS: f64 = 6000.0;
/// src/systems/roomLoot.js `ROOM_TAKEN_TEXT` (src/systems/wild/wildZone.js WILD_TEXT.taken).
pub const ROOM_TAKEN_TEXT: &str = "Someone took that first.";

/// src/systems/roomLoot.js `ROOM_LAPSED_TEXT()`.
pub fn room_lapsed_text() -> String {
    t("loot.room.lapsed", "That take was not confirmed in time, so the item is back where it was.", &Value::Null)
}
/// src/systems/roomLoot.js `LOOT_SKEW_TEXT()`.
pub fn loot_skew_text() -> String {
    t(
        "loot.room.skew",
        "Another player here is on a different version of the game, so this can't be opened until you are both on the same one.",
        &Value::Null,
    )
}

/// What `roomCanonOfFoe` reads of a foe and its dungeon.
pub struct FoeFacts<'a> {
    /// The foe is a party member's own (`_ownFrom`), a revenant, or a companion.
    pub own_revenant_or_companion: bool,
    /// A rest encounter's id (`_encId`), and whether the shared list holds this very foe under it.
    pub enc_id: Option<(&'a str, bool)>,
    /// Its index among the dungeon's foes, if any.
    pub index: Option<usize>,
    /// How many of the foes are the layout's.
    pub layout_foes: usize,
    /// A passing company of the living world left its body picked over.
    pub deep_cleared: bool,
}

/// `roomCanonOfFoe(f)`: a layout foe's `corpse:<i>` or a rest encounter's `enc:<id>`, else None.
pub fn room_canon_of_foe(f: &FoeFacts<'_>) -> Option<String> {
    if f.own_revenant_or_companion {
        return None;
    }
    if let Some((id, same)) = f.enc_id {
        return same.then(|| format!("enc:{id}"));
    }
    let i = f.index.filter(|i| *i < f.layout_foes)?;
    (!f.deep_cleared).then(|| format!("corpse:{i}"))
}

/// `isCarried(canon)`: a search's find, its base the searcher's roll.
pub fn is_carried(canon: &str) -> bool {
    canon.starts_with("srch:")
}

/// `tooOldToGrant(cl)`: a take claim (not a put) made at least half of CLAIM_KEEP_MS ago on the shared clock.
pub fn too_old_to_grant(claim: &Value, now: Option<f64>) -> bool {
    let tm = claim.get("tm").and_then(Value::as_f64).filter(|t| t.is_finite());
    claim.get("it").is_none() && matches!((now, tm), (Some(n), Some(tm)) if n - tm >= CLAIM_KEEP_MS / 2.0)
}

/// `bodyGeneration(canon, f)`: its death, or past a stale memory word's when one was let go.
pub fn body_generation(died_at: Option<f64>, next_gen: Option<f64>) -> f64 {
    let death = died_at.filter(|d| d.is_finite()).unwrap_or(0.0);
    death.max(next_gen.unwrap_or(0.0))
}

/// `mintRoomTerms`' generation: a whole number, at least 0 (`Math.trunc(Number(g) || 0)`).
pub fn mint_generation(g: f64) -> f64 {
    let g = if g.is_nan() { 0.0 } else { g };
    g.trunc().max(0.0)
}

/// `mintRoomTerms`' fight count for a body: the fight's (shared foe) or 1, held in 1..=8 (`| 0` first).
pub fn mint_fight_n(shared_fight_n: Option<f64>) -> f64 {
    let n = f64::from(crate::js::to_int32(shared_fight_n.unwrap_or(1.0)));
    n.clamp(1.0, 8.0)
}

/// One of this player's claims or puts the host has not answered (`_roomMine`'s entries, as the frame reads them).
#[derive(Clone, Debug, PartialEq)]
pub struct Mine {
    pub id: String,
    pub canon: String,
    /// A take claim (else a put).
    pub claim: bool,
    pub at: f64,
    pub said_at: f64,
    pub lapsed: bool,
    pub refused: bool,
}

/// What the claims' frame does.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClaimTick {
    /// The containers whose claims lapsed (each recomposed, with ROOM_LAPSED_TEXT said once a lapse).
    pub lapsed: Vec<String>,
    /// The containers whose words are said again.
    pub resay: Vec<String>,
    /// The claims given up (out of the claims heard here too).
    pub given_up: Vec<(String, String)>,
}

/// `roomClaimTick`'s claims half: a claim with no verdict past ROOM_CLAIM_TIMEOUT_MS lapses; what the host does not
/// judge here is said again every ROOM_PUT_RESAY_MS (a refused put never); a claim past CLAIM_KEEP_MS is given up;
/// only the newest CLAIMS_KEPT_MAX lapsed are kept. `host_judges(canon)` is whether this client judges the container.
/// `due` holds the containers roomSettle moved this frame; they are said again too.
pub fn room_claim_tick(
    mine: &mut Vec<Mine>,
    now: f64,
    host_judges: &dyn Fn(&str) -> bool,
    due: &[String],
) -> ClaimTick {
    let mut out = ClaimTick::default();
    let mut resay: Vec<String> = due.to_vec();
    for m in mine.iter_mut() {
        if m.claim && !m.lapsed && now - m.at >= ROOM_CLAIM_TIMEOUT_MS {
            m.lapsed = true;
            out.lapsed.push(m.canon.clone());
        }
        if host_judges(&m.canon) || m.refused || now - m.said_at < ROOM_PUT_RESAY_MS {
            continue;
        }
        m.said_at = now;
        if !resay.contains(&m.canon) {
            resay.push(m.canon.clone());
        }
    }
    out.resay = resay;
    mine.retain(|m| {
        let gone = m.claim && now - m.at >= CLAIM_KEEP_MS;
        if gone {
            out.given_up.push((m.id.clone(), m.canon.clone()));
        }
        !gone
    });
    let lapsed: Vec<String> = mine.iter().filter(|m| m.lapsed).map(|m| m.id.clone()).collect();
    let drop = lapsed.len().saturating_sub(CLAIMS_KEPT_MAX);
    mine.retain(|m| !lapsed[..drop].contains(&m.id));
    out
}

/// `roomResolve`'s line for a verdict `g` on a take: None on a grant or where a sibling claim on that place was
/// granted, the game server's refusal where it gave one, else ROOM_TAKEN_TEXT.
pub fn room_verdict_line(g: f64, won_sibling: bool, server_refusal: Option<&str>) -> Option<String> {
    if g > 0.0 || won_sibling {
        return None;
    }
    Some(server_refusal.unwrap_or(ROOM_TAKEN_TEXT).to_string())
}

/// `roomResolve`'s won key: `canon#g|place` (`p`, else `sp`, else `b<bp>`).
pub fn room_won_key(canon: &str, g: &Value, claim: &Value) -> String {
    let place = [claim.get("p"), claim.get("sp")]
        .into_iter()
        .flatten()
        .find(|v| !v.is_null())
        .map(|v| crate::js::template_string(Some(v)))
        .unwrap_or_else(|| format!("b{}", crate::js::template_string(claim.get("bp"))));
    format!("{canon}#{}|{place}", crate::js::template_string(Some(g)))
}

/// One move `roomSettle` reads off a list against what it held at its last compose.
#[derive(Clone, Debug, PartialEq)]
pub enum Settle {
    /// `n` more were laid onto the room's piece at index `seen` of the composed list.
    PutOnto { seen: usize, n: f64 },
    /// `k` of the piece at index `seen` were taken.
    Take { seen: usize, k: f64 },
    /// A piece not in the composed list was laid in (index in the list now).
    PutNew { list: usize },
}

/// `roomSettle`'s reading: `seen` the composed counts (Some(count) per piece still known, by its identity), `now`
/// the list's pieces now as (identity in `seen` or None, count, personal). Answers the moves in the JS's order.
pub fn room_settle_moves(seen: &[f64], now: &[(Option<usize>, f64, bool)]) -> Vec<Settle> {
    let mut out = Vec::new();
    for (i, was) in seen.iter().enumerate() {
        let cur = now.iter().find(|(id, _, _)| *id == Some(i)).map_or(0.0, |(_, n, _)| *n);
        if cur == *was {
            continue;
        }
        if cur > *was {
            out.push(Settle::PutOnto { seen: i, n: cur - was });
        } else {
            out.push(Settle::Take { seen: i, k: was - cur });
        }
    }
    for (j, (id, _, personal)) in now.iter().enumerate() {
        if id.is_none() && !personal {
            out.push(Settle::PutNew { list: j });
        }
    }
    out
}

/// `searchFound`'s generation: the search's period, the shared minute over the search's cooldown.
pub fn search_generation(minute: f64, cooldown_minutes: f64) -> f64 {
    if minute.is_finite() {
        (minute / cooldown_minutes).floor().max(0.0)
    } else {
        0.0
    }
}

/// `roomBorn(h)`: a pile or a find always stands; a body once it has fallen (`lootable`).
pub fn room_born(pile_or_find: bool, lootable: bool) -> bool {
    pile_or_find || lootable
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn canon_of_foe() {
        let base = FoeFacts {
            own_revenant_or_companion: false,
            enc_id: None,
            index: Some(2),
            layout_foes: 5,
            deep_cleared: false,
        };
        assert_eq!(room_canon_of_foe(&base).as_deref(), Some("corpse:2"));
        assert_eq!(room_canon_of_foe(&FoeFacts { index: Some(5), ..base }), None);
        assert_eq!(room_canon_of_foe(&FoeFacts { deep_cleared: true, ..base }), None);
        assert_eq!(room_canon_of_foe(&FoeFacts { enc_id: Some(("e7", true)), ..base }).as_deref(), Some("enc:e7"));
        assert_eq!(room_canon_of_foe(&FoeFacts { enc_id: Some(("e7", false)), ..base }), None);
        assert_eq!(room_canon_of_foe(&FoeFacts { own_revenant_or_companion: true, ..base }), None);
    }

    #[test]
    fn grants_and_terms() {
        assert!(too_old_to_grant(&json!({ "tm": 0 }), Some(150_000.0)));
        assert!(!too_old_to_grant(&json!({ "tm": 0 }), Some(149_999.0)));
        assert!(!too_old_to_grant(&json!({ "tm": 0, "it": {} }), Some(150_000.0)));
        assert!(!too_old_to_grant(&json!({ "tm": 0 }), None));
        assert!(!too_old_to_grant(&json!({ "tm": "x" }), Some(1e9)));
        assert_eq!(body_generation(Some(5.0), Some(9.0)), 9.0);
        assert_eq!(body_generation(None, None), 0.0);
        assert_eq!(mint_generation(f64::NAN), 0.0);
        assert_eq!(mint_generation(-3.7), 0.0);
        assert_eq!(mint_generation(4.9), 4.0);
        assert_eq!(mint_fight_n(Some(12.0)), 8.0);
        assert_eq!(mint_fight_n(Some(0.5)), 1.0);
        assert_eq!(mint_fight_n(None), 1.0);
        assert_eq!(search_generation(601.0, 300.0), 2.0);
        assert_eq!(search_generation(f64::NAN, 300.0), 0.0);
    }

    #[test]
    fn claims_frame() {
        let m = |id: &str, claim: bool, at: f64| Mine {
            id: id.into(),
            canon: "loot:1".into(),
            claim,
            at,
            said_at: at,
            lapsed: false,
            refused: false,
        };
        let mut mine = vec![m("a", true, 0.0), m("b", false, 3000.0), m("c", true, -400_000.0)];
        let tick = room_claim_tick(&mut mine, 4000.0, &|_| false, &[]);
        assert_eq!(tick.lapsed, vec!["loot:1".to_string(), "loot:1".to_string()]);
        assert_eq!(tick.resay, vec!["loot:1".to_string()]);
        assert_eq!(tick.given_up, vec![("c".to_string(), "loot:1".to_string())]);
        assert_eq!(mine.len(), 2);
        assert!(mine[0].lapsed && mine[0].said_at == 4000.0);
        assert_eq!(mine[1].said_at, 3000.0);
        let tick = room_claim_tick(&mut mine, 9000.0, &|_| true, &[]);
        assert!(tick.resay.is_empty() && tick.lapsed.is_empty());
    }

    #[test]
    fn verdicts_and_settle() {
        assert_eq!(room_verdict_line(1.0, false, None), None);
        assert_eq!(room_verdict_line(0.0, true, Some("x")), None);
        assert_eq!(room_verdict_line(0.0, false, Some("Too far.")).as_deref(), Some("Too far."));
        assert_eq!(room_verdict_line(0.0, false, None).as_deref(), Some(ROOM_TAKEN_TEXT));
        assert_eq!(room_won_key("loot:1", &json!(3), &json!({ "p": 2 })), "loot:1#3|2");
        assert_eq!(room_won_key("loot:1", &json!(3), &json!({ "sp": "s.r1:2" })), "loot:1#3|s.r1:2");
        assert_eq!(room_won_key("loot:1", &json!(3), &json!({ "bp": 4 })), "loot:1#3|b4");
        let moves = room_settle_moves(
            &[5.0, 1.0, 2.0],
            &[(Some(0), 7.0, false), (Some(2), 1.0, false), (None, 1.0, true), (None, 3.0, false)],
        );
        assert_eq!(
            moves,
            vec![
                Settle::PutOnto { seen: 0, n: 2.0 },
                Settle::Take { seen: 1, k: 1.0 },
                Settle::Take { seen: 2, k: 1.0 },
                Settle::PutNew { list: 3 },
            ]
        );
    }
}
