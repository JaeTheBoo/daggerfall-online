//! The pass's words (`src/ui/passText.js`): the season's name and story, a folio's and a stage's name, a challenge's
//! words with its count, the season's notices in the world, an item's kind and name by its grant, and a page's
//! numeral. English only. The Folios section's own words (`PASS_PANEL_TEXT`) are dfo-ui-enhanced's
//! (`menu::enhanced_pass::words`); its accessibility labels are the drawing thread's.

use dfo_scenerules::js::t;
use dfo_trades::pass::pass_challenge_of;
use serde_json::json;

/// `PASS_SEASON_TEXT[season]()`.
pub fn pass_season_text(season: &str) -> Option<&'static str> {
    (season == "s1").then_some("Dwemer's Breach")
}
/// `PASS_SEASON_LOOK[season]()`.
pub fn pass_season_look(season: &str) -> Option<&'static str> {
    (season == "s1").then_some(
        "A tremor runs under the Iliac Bay. Brass fissures open, Dwemer constructs walk again, and something vast wakes below.",
    )
}
/// `passFolioName(season, track)`: the season's folio of a track, "Folio" for one it does not know.
pub fn pass_folio_name(season: &str, track: &str) -> &'static str {
    match (season, track) {
        ("s1", "free") => "The Brass Folio",
        ("s1", "premium") => "The Gilded Folio",
        _ => "Folio",
    }
}
/// `PASS_STAGE_TEXT[stage]()`.
pub fn pass_stage_text(stage: &str) -> Option<&'static str> {
    Some(match stage {
        "tremor" => "The Tremor",
        "halls" => "The Brass Halls",
        "heart" => "The Heart Wakes",
        _ => return None,
    })
}

/// The words of a challenge's family (`CHALLENGE_WORDS`), its count `n` in them.
fn challenge_words(fam: &str, n: f64) -> Option<String> {
    let en = match fam {
        "foes" => "Kill {n, plural, one {# foe} other {# foes}}",
        "constructs" => "Destroy {n, plural, one {# Dwemer construct} other {# Dwemer constructs}}",
        "gather" => "Gather {n, plural, one {# time} other {# times}}",
        "tavern" => "Win {n, plural, one {# tavern game} other {# tavern games}}",
        "endgame" => "Win {n, plural, one {# endgame fight} other {# endgame fights}}: a breach, a Redoubt, the Serpent, the Dwarven Dragon or a star",
        "elites" => "Kill {n, plural, one {# elite or champion} other {# elites or champions}}",
        "make" => "Make, socket or reforge {n, plural, one {# item} other {# items}}",
        "world" => "Finish {n, plural, one {# world event, quest or bounty} other {# world events, quests or bounties}}",
        "sea" => "Gather or win at sea {n, plural, one {# time} other {# times}}",
        _ => return None,
    };
    Some(t("", en, &json!({ "n": n })))
}

/// `passChallengeText(key)`: a challenge's words with its count, '' for a key the law does not know. Its family is
/// the key after its first '-'.
pub fn pass_challenge_text(key: &str) -> String {
    let Some(c) = pass_challenge_of(key) else { return String::new() };
    let fam = key.find('-').map_or(key, |i| &key[i + 1..]);
    challenge_words(fam, c.n).unwrap_or_default()
}

/// `PASS_EVENT_TEXT.challenge(text, n)`: a challenge done and the Aurum it paid.
pub fn pass_event_challenge(text: &str, n: f64) -> String {
    t("", "Season challenge done: {text}. {n, number} Aurum is yours.", &json!({ "text": text, "n": n }))
}
/// `PASS_EVENT_TEXT.full()`.
pub const PASS_EVENT_FULL: &str = "You have found all the Aurum you can today. More tomorrow.";

/// A grant's kind and key: `kind:key`; with no ':' the JS's slices read the kind as the grant less its last character
/// and the key as the whole grant.
fn grant_parts(grant: &str) -> (String, &str) {
    match grant.find(':') {
        Some(i) => (grant[..i].to_string(), &grant[i + 1..]),
        None => {
            let mut k: Vec<char> = grant.chars().collect();
            k.pop();
            (k.into_iter().collect(), grant)
        }
    }
}

/// `passGrantKind(grant)`: an item's kind in words, '' for a kind it does not know.
pub fn pass_grant_kind(grant: &str) -> &'static str {
    match grant_parts(grant).0.as_str() {
        "title" => "Title",
        "glyph" => "Glyph",
        "icon" => "Profile icon",
        "aura" => "Aura",
        "kill" => "Kill effect",
        "portal" => "Portal skin",
        "mount" => "Mount look",
        _ => "",
    }
}

/// `passGrantName(grant)`: an item's name, its key where it has none. `name_of(kind, key)` is the vocabularies'
/// (src/ui/playerBadge.js TITLE_TEXT and AURA_TEXT, src/ui/profileIcons.js ICON_TEXT, src/ui/enhanced/enhancedAccount.js GLYPH_LABEL) and, for a
/// kill effect, a portal skin or a mount look, src/ui/effectText.js effectName.
pub fn pass_grant_name(grant: &str, name_of: &dyn Fn(&str, &str) -> Option<String>) -> String {
    let (kind, key) = grant_parts(grant);
    match kind.as_str() {
        "title" | "aura" | "icon" | "glyph" | "kill" | "portal" | "mount" => {
            name_of(&kind, key).unwrap_or_else(|| key.to_string())
        }
        _ => key.to_string(),
    }
}

/// `passPanelNumeral(p, arabic)`: a page's number as its tab says it (`p` from 0) - I to VI, else its number.
pub fn pass_panel_numeral(p: f64, arabic: bool) -> String {
    const ROMAN: [&str; 6] = ["I", "II", "III", "IV", "V", "VI"];
    let n = || dfo_items::js::number_to_string(p + 1.0);
    if arabic {
        return n();
    }
    if p >= 0.0 && p.fract() == 0.0 && p < 6.0 {
        ROMAN[p as usize].to_string()
    } else {
        n()
    }
}
