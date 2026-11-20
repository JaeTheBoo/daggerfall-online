//! The terms and the privacy notice the account page asks a player to accept (`src/net/legalLaw.js`): the versions,
//! the pages' addresses and the accepted pair the page sends.

/// `TERMS_VERSION`.
pub const TERMS_VERSION: &str = "2026-10-17";
/// `PRIVACY_VERSION`.
pub const PRIVACY_VERSION: &str = "2026-10-17";
/// `TERMS_URL`.
pub const TERMS_URL: &str = "https://daggerfalljs.dev/terms/";
/// `PRIVACY_URL`.
pub const PRIVACY_URL: &str = "https://daggerfalljs.dev/privacy/";
/// `ACCEPTED`: the pair the page sends as accepted, terms then privacy.
pub const ACCEPTED: (&str, &str) = (TERMS_VERSION, PRIVACY_VERSION);

/// `LEGAL_VERSION_RE` (`/^\d{4}-\d{2}-\d{2}$/`): a version's shape.
pub fn legal_version_ok(v: &str) -> bool {
    let b = v.as_bytes();
    b.len() == 10 && b.iter().enumerate().all(|(i, c)| if i == 4 || i == 7 { *c == b'-' } else { c.is_ascii_digit() })
}
