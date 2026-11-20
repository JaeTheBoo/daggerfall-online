//! src/scenes/delve/delveHost.js, its display and input side: the line each site says (near, sealed, won, failed), the
//! press keys on the activation ray, where a carried flame or weight is held, the chest's facing. The ledgers, waves,
//! foes and the vault's roll are the server's and the rule thread's (see the halls report's flagged list).

use dfo_events::delve::law::{DelveSite, Spot};
use dfo_events::delve::words::{delve_line, delve_near};

/// The Enhanced Features row's key, read as the dungeon is built.
pub const DELVE_PREF: &str = "dungeonEncounters";
/// A site's own key prefix on the activation ray.
pub const DELVE_KEY: &str = "delve:";
/// The near line is said this far past the ward (m).
pub const DELVE_NEAR_M: f64 = 6.0;
/// Out of a running Hold's ward this long, the player is told to go back (ms).
pub const DELVE_AWAY_SAY_MS: f64 = 2000.0;
/// A carried flame or weight is held this far before its carrier and this high (m).
pub const DELVE_CARRY_AHEAD_M: f64 = 0.55;
pub const DELVE_CARRY_UP_M: f64 = 0.95;

/// A vault's press key.
pub fn vault_key(i: f64) -> String {
    format!("{DELVE_KEY}vault:{i}")
}
/// A weight's press key.
pub fn weight_key(i: f64, j: usize) -> String {
    format!("{DELVE_KEY}weight:{i}:{j}")
}
/// A press's site, off its key (`delve:vault:<i>`), or None.
pub fn delve_key_site(key: &str) -> Option<u64> {
    let d = key.strip_prefix("delve:vault:")?;
    (!d.is_empty() && d.bytes().all(|b| b.is_ascii_digit())).then(|| d.parse().ok()).flatten()
}
/// A press's weight, off its key (`delve:weight:<i>:<j>`, j one digit), as (i, j), or None.
pub fn delve_key_weight(key: &str) -> Option<(u64, u32)> {
    let (i, j) = key.strip_prefix("delve:weight:")?.split_once(':')?;
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    (digits(i) && j.len() == 1 && digits(j)).then(|| Some((i.parse().ok()?, j.parse().ok()?))).flatten()
}

/// The line a site says as the player first comes near it (`k` its plates or sources, `look` the sources').
pub fn near_line(site: &DelveSite, k: f64, look: &str) -> String {
    let kind = match site.kind.as_str() {
        "wellsprings" => "springs",
        k @ ("hold" | "litany" | "vigil" | "brazier" | "weighing") => k,
        _ => "seals",
    };
    delve_near(kind, k, look)
}
fn table(kind: &str) -> &'static str {
    match kind {
        "hold" => "hold",
        "litany" => "litany",
        "wellsprings" => "springs",
        "vigil" => "vigil",
        "brazier" => "brazier",
        "weighing" => "weighing",
        _ => "seals",
    }
}
/// What opens a sealed vault, said on its plaque.
pub fn sealed_line(kind: &str) -> String {
    let key = match table(kind) {
        "hold" => "sealedHold",
        "litany" => "sealedLitany",
        "springs" => "sealedSprings",
        "vigil" => "sealedVigil",
        "brazier" => "sealedBrazier",
        "weighing" => "sealedWeighing",
        _ => "sealedSeals",
    };
    delve_line("vault", key, 0.0, 0.0)
}
/// The line a win says, by kind.
pub fn won_line(kind: &str) -> String {
    delve_line(table(kind), "won", 0.0, 0.0)
}
/// The line an ended attempt says: the relic's light out, the sources' or the captain's time run, nobody holding.
pub fn failed_line(kind: &str, dark: bool, springs: bool, outlasted: bool) -> String {
    if dark {
        delve_line("vigil", "dark", 0.0, 0.0)
    } else if springs {
        delve_line("springs", "outlasted", 0.0, 0.0)
    } else if outlasted {
        delve_line("hold", "outlasted", 0.0, 0.0)
    } else if kind == "vigil" {
        delve_line("vigil", "failed", 0.0, 0.0)
    } else {
        delve_line("hold", "failed", 0.0, 0.0)
    }
}
/// Where a carried flame or weight is held: before the carrier's `feet` along its `yaw`, at hand height.
pub fn carry_at(feet: Spot, yaw: f64) -> Spot {
    [feet[0] + yaw.sin() * DELVE_CARRY_AHEAD_M, feet[1] + DELVE_CARRY_UP_M, feet[2] + yaw.cos() * DELVE_CARRY_AHEAD_M]
}
/// The chest's facing (degrees): its front to the site's heart.
pub fn chest_yaw(site: &DelveSite) -> f64 {
    let v = site.vault.unwrap_or([site.x, site.y, site.z]);
    ((site.x - v[0]).atan2(site.z - v[2]) * 180.0) / std::f64::consts::PI
}

#[cfg(test)]
mod tests {
    use super::*;

    fn site(kind: &str, vault: Option<Spot>) -> DelveSite {
        DelveSite { i: 2.0, kind: kind.into(), x: 10.0, y: 0.0, z: -4.0, r: 6.0, tier: "mid".into(), vault }
    }

    #[test]
    fn keys_lines_and_facing() {
        assert_eq!(vault_key(3.0), "delve:vault:3");
        assert_eq!(delve_key_site("delve:vault:12"), Some(12));
        assert_eq!(delve_key_site("delve:vault:1x"), None);
        assert_eq!(delve_key_site("delve:vault:"), None);
        assert_eq!(delve_key_weight(&weight_key(4.0, 2)), Some((4, 2)));
        assert_eq!(delve_key_weight("delve:weight:4:12"), None);
        assert_eq!(won_line("wellsprings"), "The sources are broken. The vault is open.");
        assert_eq!(sealed_line("mystery"), "Break the seals to open it");
        assert_eq!(
            failed_line("vigil", false, false, false),
            "Nobody kept the relic. It goes dark and its foes crumble."
        );
        assert_eq!(
            failed_line("hold", false, true, true),
            "The sources outlasted the ward. It goes dark and its foes crumble."
        );
        assert!(near_line(&site("wellsprings", None), 3.0, "pool").starts_with("3 dark pools"));
        // the chest faces the heart: a vault at -z of it faces +z (0 degrees), one at +x faces -x (-90)
        assert!((chest_yaw(&site("hold", Some([10.0, 0.0, -8.0]))) - 0.0).abs() < 1e-12);
        assert!((chest_yaw(&site("hold", Some([14.0, 0.0, -4.0]))) + 90.0).abs() < 1e-12);
        let c = carry_at([1.0, 2.0, 3.0], std::f64::consts::FRAC_PI_2);
        assert!((c[0] - 1.55).abs() < 1e-12 && (c[1] - 2.95).abs() < 1e-12 && (c[2] - 3.0).abs() < 1e-12);
    }
}
