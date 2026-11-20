//! The Brass Colossus's kill tag (`src/net/maulProof.js`): `MAUL_COLOSSUS_KIND`, `COLOSSUS_KILL_TAG_RE`,
//! `colossusKillTag` and `colossusOfKillTag`. The proof's reader (`readMaulProof`) is dfo-wire `relay::law::hub`.
//!
//! Left out: the proof's mint and its signature check (`mintMaulProof`, `verifyMaulProof`) are the relay's and the
//! account service's; `attachMaulHearer` and `hearMaulProof` are the page's listener.

/// `MAUL_COLOSSUS_KIND`: the Brass Colossus's foe kind.
pub const MAUL_COLOSSUS_KIND: i64 = 290;

/// `colossusKillTag(px, py)`: the kill's tag, `cm.<px>.<py>`.
pub fn colossus_kill_tag(px: f64, py: f64) -> String {
    format!("cm.{}.{}", dfo_js::num_str(px), dfo_js::num_str(py))
}

/// `colossusOfKillTag(tag)`: the pixel a tag names (`/^cm\.(\d{1,4})\.(\d{1,4})$/`), or None.
pub fn colossus_of_kill_tag(tag: &str) -> Option<(f64, f64)> {
    let rest = tag.strip_prefix("cm.")?;
    let (x, y) = rest.split_once('.')?;
    let digits = |s: &str| (1..=4).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit());
    if !digits(x) || !digits(y) {
        return None;
    }
    Some((x.parse().ok()?, y.parse().ok()?))
}
