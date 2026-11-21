//! A player guild's vault law (`src/net/guild/guildVaultLaw.js`): its slots, what each rank may put in and take out
//! by default, and a guildmaster's grant to one member. The account service decides every vault move; the client
//! reads these to show the vault and grey what the service would refuse.

use crate::guild_law::{rank_ok, GUILD_RANKS_MAX};
use dfo_sheet::js::is_safe_integer;
use serde_json::Value;

/// The vault's slots, and the slots a hall adds.
pub const GUILD_VAULT_SLOTS: i64 = 50;
pub const GUILD_VAULT_HALL_SLOTS: i64 = 50;
/// The vault log's latest lines shown.
pub const GUILD_VAULT_LOG_SHOWN: usize = 40;
/// The levels, least first.
pub const VAULT_LEVELS: [&str; 3] = ["none", "deposit", "withdraw"];
/// The most pieces a day a grant may let a member take.
pub const VAULT_LIMIT_MAX: f64 = 100.0;
/// The limits the grant's picker offers (0 any number).
pub const VAULT_LIMIT_CHOICES: [f64; 6] = [1.0, 3.0, 5.0, 10.0, 25.0, 0.0];
/// Each of the four first ranks' standing: level and a day's limit (0 any number).
pub const VAULT_RANK_DEFAULTS: [(&str, f64); 4] =
    [("withdraw", 0.0), ("withdraw", 10.0), ("deposit", 0.0), ("deposit", 0.0)];
/// A grant to take out with no limit named takes an officer's.
pub const VAULT_GRANT_LIMIT: f64 = 10.0;

/// `guildVaultSlots(hasHall)`.
pub fn guild_vault_slots(has_hall: bool) -> i64 {
    GUILD_VAULT_SLOTS + if has_hall { GUILD_VAULT_HALL_SLOTS } else { 0 }
}

/// `vaultLevelOk(level)`.
pub fn vault_level_ok(level: &Value) -> bool {
    level.as_str().is_some_and(|l| VAULT_LEVELS.contains(&l))
}

/// `vaultLimitOk(n)`.
pub fn vault_limit_ok(n: &Value) -> bool {
    n.as_f64().is_some_and(|n| is_safe_integer(n) && (0.0..=VAULT_LIMIT_MAX).contains(&n))
}

/// A member's standing at the vault: level, a day's limit, and whether a grant set it.
#[derive(Clone, Debug, PartialEq)]
pub struct VaultStanding {
    pub level: String,
    pub limit: f64,
    pub granted: bool,
}

/// `vaultStanding(rank, grant)`: the guildmaster's, or a grant's where one is held, else the rank's default (a rank
/// past the four first reads a recruit's).
pub fn vault_standing(rank: f64, grant: Option<&Value>) -> VaultStanding {
    let i = if rank_ok(rank, GUILD_RANKS_MAX as f64) { rank as usize } else { 3 };
    let (level, limit) = VAULT_RANK_DEFAULTS.get(i).copied().unwrap_or(VAULT_RANK_DEFAULTS[3]);
    let given = grant.filter(|g| !g.is_null() && *g != &Value::Bool(false));
    let glevel = given.and_then(|g| g.get("level")).unwrap_or(&Value::Null);
    if rank == 0.0 || given.is_none() || !vault_level_ok(glevel) {
        return VaultStanding { level: level.into(), limit, granted: false };
    }
    let level = glevel.as_str().unwrap_or("none").to_string();
    let glimit = given.and_then(|g| g.get("limit")).unwrap_or(&Value::Null);
    let limit = if level == "withdraw" && vault_limit_ok(glimit) { glimit.as_f64().unwrap_or(0.0) } else { 0.0 };
    VaultStanding { level, limit, granted: true }
}

fn level_at(level: &str) -> i64 {
    VAULT_LEVELS.iter().position(|l| *l == level).map_or(-1, |i| i as i64)
}

/// `vaultGrantWithin(own, next)`: a grant never past the granter's own standing.
pub fn vault_grant_within(own: &VaultStanding, next: &VaultStanding) -> bool {
    if level_at(&next.level) > level_at(&own.level) {
        return false;
    }
    if next.level != "withdraw" {
        return true;
    }
    own.limit == 0.0 || (next.limit != 0.0 && next.limit <= own.limit)
}

/// `vaultMayPut(s)`.
pub fn vault_may_put(s: Option<&VaultStanding>) -> bool {
    s.is_some_and(|s| s.level == "deposit" || s.level == "withdraw")
}

/// `vaultMayTake(s, takenToday)`: `taken_today` as `| 0` reads it.
pub fn vault_may_take(s: Option<&VaultStanding>, taken_today: f64) -> bool {
    s.is_some_and(|s| {
        s.level == "withdraw" && (s.limit == 0.0 || f64::from(dfo_sheet::js::to_int32(taken_today)) < s.limit)
    })
}

/// A grant as the service takes it: a level (none revokes) and a limit.
#[derive(Clone, Debug, PartialEq)]
pub struct VaultGrant {
    pub level: Option<String>,
    pub limit: f64,
}

/// `vaultGrantOf(raw)`: a grant's shape, or `None` where it is no grant.
pub fn vault_grant_of(raw: &Value) -> Option<VaultGrant> {
    let o = match raw {
        Value::Object(_) | Value::Array(_) => raw,
        _ => return None,
    };
    let level = o.get("level").unwrap_or(&Value::Null);
    if level.is_null() {
        return Some(VaultGrant { level: None, limit: 0.0 });
    }
    let withdraw = level.as_str() == Some("withdraw");
    let asked = o.get("limit").unwrap_or(&Value::Null);
    let limit =
        if asked.is_null() { serde_json::json!(if withdraw { VAULT_GRANT_LIMIT } else { 0.0 }) } else { asked.clone() };
    if !vault_level_ok(level) || !vault_limit_ok(&limit) {
        return None;
    }
    Some(VaultGrant {
        level: level.as_str().map(str::to_string),
        limit: if withdraw { limit.as_f64().unwrap_or(0.0) } else { 0.0 },
    })
}

/// `vaultStandingText(s)`.
pub fn vault_standing_text(s: Option<&VaultStanding>) -> String {
    match s.map(|s| (s.level.as_str(), s.limit)) {
        Some(("withdraw", l)) if l > 0.0 => format!("Takes out, {} a day", dfo_sheet::js::number_to_string(l)),
        Some(("withdraw", _)) => "Takes out, any number".into(),
        Some(("deposit", _)) => "Puts in".into(),
        _ => "No access".into(),
    }
}
