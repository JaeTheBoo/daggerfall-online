//! A person's name from their people's customs and their region's, ported from `src/characters/regionNames.js`
//! (one seed, culture, region, home and gender make one name on every machine), and the game's doors to it from
//! `src/characters/personNames.js` (DFU's FullName drawn first on the DFRandom stream, then the customs).
//!
//! The JS keeps caches (a list's fashion weights, a region's families and tastes); they only save work, so each is
//! computed afresh here. The parts are ASCII; strings are indexed by `char`, which is the JS's UTF-16 unit for them.

use dfo_items::dfrandom::DfRandom;
use dfo_items::painting::full_name;

use super::region_data::*;
use crate::js::{to_int32, to_uint32};

/// `nameHash`: the text's own hash (FNV-1a over UTF-16 units).
pub fn name_hash(s: &str) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for u in s.encode_utf16() {
        h ^= u32::from(u);
        h = h.wrapping_mul(0x0100_0193);
    }
    h
}

/// `mixSeed(a, b)`: two numbers mixed into one seed (each read through `>>> 0`).
pub fn mix_seed(a: f64, b: f64) -> u32 {
    let (a, b) = (to_uint32(a), to_uint32(b));
    let mut h = (a ^ 0x9e37_79b9).wrapping_mul(0x85eb_ca6b) ^ b.wrapping_add(0x6a09_e667).wrapping_mul(0xc2b2_ae35);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    h
}

/// `stream(seed)`: mulberry32, a draw in [0, 1) each call.
struct Stream(u32);

impl Stream {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6d2b_79f5);
        let mut t = self.0;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }
}

/// `pick(r, list, fashion)`: one of `list`, a region's fashion favouring a third of it three to one.
/// `fashion` is the JS number (an int32 after `^`); 0 is none.
fn pick(r: &mut Stream, list: &[&str], fashion: f64) -> String {
    if list.is_empty() {
        r.next();
        return String::new();
    }
    if fashion == 0.0 || list.len() < 4 {
        return list[(r.next() * list.len() as f64) as usize].to_string();
    }
    let mut cum = Vec::with_capacity(list.len());
    let mut t = 0.0;
    for i in 0..list.len() {
        t += if mix_seed(fashion, i as f64).is_multiple_of(3) { 3.0 } else { 1.0 };
        cum.push(t);
    }
    let x = r.next() * t;
    let mut i = 0;
    while i < cum.len() - 1 && x >= cum[i] {
        i += 1;
    }
    list[i].to_string()
}

fn vowel(c: char) -> bool {
    matches!(c.to_ascii_lowercase(), 'a' | 'e' | 'i' | 'o' | 'u' | 'y')
}

/// `join(a, b)`: a part made of a start and an end, a letter met at the seam once, and no letter three times.
fn join(a: &str, b: &str) -> String {
    let bc: Vec<char> = b.chars().collect();
    let same = match (a.chars().last(), bc.first()) {
        (Some(x), Some(y)) => x.to_lowercase().eq(y.to_lowercase()),
        _ => false,
    };
    let seam = same && (vowel(bc[0]) || !vowel(bc.get(1).copied().unwrap_or('a')));
    let joined: Vec<char> =
        if seam { a.chars().chain(bc[1..].iter().copied()).collect() } else { a.chars().chain(bc).collect() };
    // `/(.)\1\1+/g` -> `$1$1`: a run of three or more of one letter kept at two.
    let mut out = String::with_capacity(joined.len());
    let mut i = 0;
    while i < joined.len() {
        let c = joined[i];
        let mut j = i;
        while j < joined.len() && joined[j] == c && c != '\n' {
            j += 1;
        }
        let run = (j - i).max(1);
        for _ in 0..if run >= 3 { 2 } else { run } {
            out.push(c);
        }
        i += run;
    }
    out
}

/// `cap(s)`: the first letter upper case.
fn cap(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}

fn consonant(c: char) -> bool {
    matches!(
        c.to_ascii_lowercase(),
        'b' | 'c' | 'd' | 'f' | 'g' | 'j' | 'k' | 'l' | 'm' | 'n' | 'p' | 'q' | 'r' | 's' | 't' | 'v' | 'w' | 'x' | 'z'
    )
}

/// Whether `s` ends in `n` units, each a consonant or one of the sounds `[cgkpst]h`.
fn ends_units(s: &[char], n: usize) -> bool {
    if n == 0 {
        return true;
    }
    let l = s.len();
    (l >= 1 && consonant(s[l - 1]) && ends_units(&s[..l - 1], n - 1))
        || (l >= 2
            && s[l - 1].eq_ignore_ascii_case(&'h')
            && matches!(s[l - 2].to_ascii_lowercase(), 'c' | 'g' | 'k' | 'p' | 's' | 't')
            && ends_units(&s[..l - 2], n - 1))
}

/// `harsh(x, y)`: `CLUSTER_END` (two consonant sounds at x's end) met by a consonant.
fn harsh(x: &str, y: &str) -> bool {
    let xc: Vec<char> = x.chars().collect();
    ends_units(&xc, 2) && y.chars().next().is_some_and(|c| !vowel(c))
}

/// The cultures (`NAME_CULTURES`, in their order).
pub const NAME_CULTURES: [&str; 11] =
    ["breton", "redguard", "nord", "dunmer", "altmer", "bosmer", "khajiit", "argonian", "imperial", "orc", "reach"];

/// `BAY_REGIONS`: the Bay's own regions; the provinces and their areas after.
pub const BAY_REGIONS: f64 = 62.0;
/// `REGION_FAMILIES`: the families a region keeps.
pub const REGION_FAMILIES: usize = 24;
/// `REGION_FAMILY_SHARE`: the share of a region's people of one of them.
pub const REGION_FAMILY_SHARE: f64 = 0.45;

/// `Ctx`: one person's draw.
struct Ctx {
    r: Stream,
    female: bool,
    fashion: f64,
    culture: &'static str,
    fams: Option<Vec<String>>,
    classic: String,
    on_bay: bool,
    home: Option<String>,
    zone: Option<String>,
}

fn fashion_xor(f: f64, k: i32) -> f64 {
    f64::from(to_int32(f) ^ k)
}

impl Ctx {
    fn given(&mut self, m: &[&str], f: &[&str]) -> String {
        let fa = self.fashion;
        pick(&mut self.r, if self.female { f } else { m }, fa)
    }
    fn two_part(&mut self, a: &[&str], b: &[&str]) -> String {
        two_part(&mut self.r, self.fashion, a, b)
    }
    fn p(&mut self, list: &[&str]) -> String {
        let fa = self.fashion;
        pick(&mut self.r, list, fa)
    }
    fn p0(&mut self, list: &[&str]) -> String {
        pick(&mut self.r, list, 0.0)
    }
    fn chance(&mut self, below: f64) -> bool {
        self.r.next() < below
    }
    /// `c.fam()`: one of the region's families, or one of the culture's own.
    fn fam(&mut self) -> String {
        if let Some(fams) = &self.fams {
            if self.r.next() < REGION_FAMILY_SHARE {
                let i = (self.r.next() * fams.len() as f64) as usize;
                return fams.get(i).cloned().unwrap_or_else(|| "undefined".into());
            }
        }
        family(self.culture, &mut self.r)
    }
    fn home_is(&self, h: &str) -> bool {
        self.home.as_deref() == Some(h)
    }
    fn zone_is(&self, z: &str) -> bool {
        self.zone.as_deref() == Some(z)
    }
}

/// `twoPart(c, a, b)`: a start and an end, drawn again (three times) where they would meet harshly.
fn two_part(r: &mut Stream, fashion: f64, a: &[&str], b: &[&str]) -> String {
    let (mut x, mut y) = (String::new(), String::new());
    for _ in 0..3 {
        x = pick(r, a, fashion);
        y = pick(r, b, fashion_xor(fashion, 0x51));
        if !harsh(&x, &y) {
            break;
        }
    }
    if harsh(&x, &y) {
        let soft: Vec<&&str> = b.iter().filter(|v| v.chars().next().is_some_and(vowel)).collect();
        if !soft.is_empty() {
            y = soft[(r.next() * soft.len() as f64) as usize].to_string();
        }
    }
    cap(&join(&x, &y))
}

/// A culture's `family(r)`: one of its own family names.
fn family(culture: &str, r: &mut Stream) -> String {
    let cj = |r: &mut Stream, a: &[&str], b: &[&str]| {
        let x = pick(r, a, 0.0);
        cap(&join(&x, &pick(r, b, 0.0)))
    };
    match culture {
        "breton" => {
            let k = r.next();
            if k < 0.45 {
                cj(r, breton::ANGLIC_A, breton::ANGLIC_B)
            } else if k < 0.8 {
                cj(r, breton::FRANK_A, breton::FRANK_B)
            } else if r.next() < 0.3 {
                format!("Le {}", pick(r, breton::CELT_LE, 0.0))
            } else {
                cj(r, breton::CELT_A, breton::CELT_B)
            }
        }
        "redguard" => cj(r, redguard::FAM_A, redguard::FAM_B),
        "nord" => {
            let a = pick(r, nord::CLAN_A, 0.0);
            format!("{a}-{}", pick(r, nord::CLAN_B, 0.0))
        }
        "dunmer" => cj(r, dunmer::FAM_A, dunmer::FAM_B),
        "altmer" => cj(r, altmer::FAM_A, altmer::FAM_B),
        "bosmer" => {
            if r.next() < 0.65 {
                return cj(r, bosmer::FAM_A, bosmer::FAM_B);
            }
            let a = pick(r, bosmer::NAT_A, 0.0);
            let mut b = pick(r, bosmer::NAT_B, 0.0);
            if b.to_lowercase() == a.to_lowercase() {
                b = "song".into();
            }
            cap(&join(&a, &b))
        }
        "khajiit" => cj(r, khajiit::FAM_A, khajiit::FAM_B),
        "argonian" => pick(r, argonian::JEL_TAIL, 0.0),
        "imperial" => {
            if r.next() < 0.6 {
                cj(r, imperial::COL_STEM, imperial::COL_FAM)
            } else {
                cj(r, imperial::NIB_FAM_A, imperial::NIB_FAM_B)
            }
        }
        "orc" => two_part(r, 0.0, orc::ON, orc::END_M),
        _ => cj(r, reach::CLAN_A, reach::CLAN_B),
    }
}

/// A culture's customs' keys, in order.
fn custom_keys(culture: &str) -> &'static [&'static str] {
    match culture {
        "breton" => &["daggerfall", "anglic", "frankish", "celtic"],
        "redguard" => &["daggerfall", "crown", "family", "place"],
        "nord" => &["daggerfall", "patronym", "clan", "epithet"],
        "dunmer" => &["daggerfall", "house", "great-house", "ashlander"],
        "altmer" => &["daggerfall", "family", "of-city"],
        "bosmer" => &["daggerfall", "nature", "single"],
        "khajiit" => &["daggerfall", "titled", "plain"],
        "argonian" => &["imperial", "jel", "translated"],
        "imperial" => &["daggerfall", "colovian", "nibenese"],
        "orc" => &["stronghold"],
        _ => &["single", "epithet", "clan"],
    }
}

/// A custom's share for the place (`w(c)`).
fn custom_w(culture: &str, i: usize, c: &Ctx) -> f64 {
    let bay = |on: f64, off: f64| if c.on_bay { on } else { off };
    let home = |h: &str, yes: f64, no: f64| if c.home_is(h) { yes } else { no };
    match (culture, i) {
        ("breton", 0) => bay(0.3, 0.05),
        ("breton", 1) => bay(0.3, 0.2),
        ("breton", 2) => home("HighRock", 0.4, 0.25),
        ("breton", _) => home("HighRock", 0.25, 0.15),
        ("redguard", 0) => bay(0.35, 0.05),
        ("redguard", 1) => home("Hammerfell", 0.4, 0.25),
        ("redguard", 2) => {
            if c.home.as_deref().is_some_and(|h| !h.is_empty()) && !c.home_is("Hammerfell") {
                0.45
            } else {
                0.25
            }
        }
        ("redguard", _) => home("Hammerfell", 0.2, 0.1),
        ("nord", 0) => bay(0.4, 0.05),
        ("nord", 1) => bay(0.35, 0.25),
        ("nord", 2) => home("Skyrim", 0.4, 0.15),
        ("nord", _) => home("Skyrim", 0.2, 0.08),
        ("dunmer", 0) => bay(0.35, 0.05),
        ("dunmer", 1) => 0.55,
        ("dunmer", 2) => home("Morrowind", 0.04, 0.01),
        ("dunmer", _) => home("Morrowind", 0.15, 0.0),
        ("altmer", 0) => bay(0.35, 0.05),
        ("altmer", 1) => home("Sumurset", 0.6, 0.4),
        ("altmer", _) => home("Sumurset", 0.15, 0.3),
        ("bosmer", 0) => bay(0.35, 0.05),
        ("bosmer", 1) => 0.45,
        ("bosmer", _) => home("Valenwood", 0.4, 0.25),
        ("khajiit", 0) => bay(0.35, 0.05),
        ("khajiit", 1) => home("Elsweyr", 0.55, 0.35),
        ("khajiit", _) => 0.35,
        ("argonian", 0) => home("BlackMarsh", 0.1, 0.25),
        ("argonian", 1) => home("BlackMarsh", 0.5, 0.35),
        ("argonian", _) => 0.4,
        ("imperial", 0) => bay(0.35, 0.05),
        ("imperial", 1) => {
            if c.zone_is("cyrodiilBlackwood") {
                0.2
            } else {
                0.45
            }
        }
        ("imperial", _) => {
            if c.zone_is("cyrodiilBlackwood") {
                0.55
            } else {
                home("Imperial", 0.35, 0.15)
            }
        }
        ("orc", _) => 1.0,
        (_, 0) => 0.5,
        (_, 1) => 0.3,
        _ => 0.2,
    }
}

fn redguard_given(c: &mut Ctx, female: bool) -> String {
    let mut s = c.p(redguard::ONSET);
    if c.chance(0.45) {
        s += &c.p0(redguard::MID);
    }
    let after_vowel = s.chars().last().is_some_and(|x| matches!(x.to_ascii_lowercase(), 'a' | 'e' | 'i' | 'o' | 'u'));
    let end = match (after_vowel, female) {
        (true, true) => redguard::VOWEL_END_F,
        (true, false) => redguard::VOWEL_END_M,
        (false, true) => redguard::END_F,
        (false, false) => redguard::END_M,
    };
    s = join(&s, &c.p0(end));
    if s.chars().count() < 4 {
        s = join(&s, &c.p0(redguard::MID));
    }
    if c.chance(0.12) && s.chars().count() > 3 {
        let mut it = s.chars();
        let first: String = it.next().into_iter().collect();
        s = format!("{first}'{}", it.as_str().to_lowercase());
    }
    cap(&s)
}

fn nord_given(c: &mut Ctx) -> String {
    if c.female {
        c.two_part(nord::PRE_F, nord::SUF_F)
    } else {
        c.two_part(nord::PRE_M, nord::SUF_M)
    }
}

fn khajiit_root(c: &mut Ctx) -> String {
    let mut s = c.p(khajiit::ROOTS);
    let twice = c.chance(0.5);
    if twice || s.chars().count() < 3 {
        s += &c.p0(khajiit::ROOTS);
    }
    let end = if c.female { khajiit::END_F } else { khajiit::END_M };
    join(&s, &c.p0(end))
}

/// `cap(join(pick(c.r, a, c.fashion), pick(c.r, b)))`.
fn fashioned(c: &mut Ctx, a: &[&str], b: &[&str]) -> String {
    let x = c.p(a);
    cap(&join(&x, &c.p0(b)))
}

/// A custom's `make(c)`.
fn make(culture: &str, i: usize, c: &mut Ctx) -> String {
    let fe = c.female;
    let mf = |m: &'static [&'static str], f: &'static [&'static str]| if fe { f } else { m };
    match (culture, i) {
        ("orc", _) => {
            let n = c.two_part(orc::ON, mf(orc::END_M, orc::END_F));
            format!("{n} {}-{}", if fe { "gra" } else { "gro" }, c.fam())
        }
        ("argonian", 0) => c.classic.clone(),
        (_, 0) if culture != "reach" => c.classic.clone(),
        ("breton", 1) => {
            let g = c.given(breton::ANGLIC_M, breton::ANGLIC_F);
            let f = if c.chance(0.5) { c.fam() } else { fashioned(c, breton::ANGLIC_A, breton::ANGLIC_B) };
            format!("{g} {f}")
        }
        ("breton", 2) => {
            let g = c.given(breton::FRANK_M, breton::FRANK_F);
            let de = if c.chance(0.12) { "de " } else { "" };
            let f = if c.chance(0.5) { c.fam() } else { fashioned(c, breton::FRANK_A, breton::FRANK_B) };
            format!("{g} {de}{f}")
        }
        ("breton", _) => {
            let g = c.given(breton::CELT_M, breton::CELT_F);
            let f = if c.chance(0.3) {
                format!("Le {}", c.p0(breton::CELT_LE))
            } else {
                fashioned(c, breton::CELT_A, breton::CELT_B)
            };
            format!("{g} {f}")
        }
        ("redguard", 1) => {
            let n = redguard_given(c, fe);
            if c.chance(0.35) {
                let f = c.chance(0.3);
                format!("{n} at-{}", redguard_given(c, f))
            } else {
                n
            }
        }
        ("redguard", 2) => {
            let n = redguard_given(c, fe);
            format!("{n} {}", c.fam())
        }
        ("redguard", _) => {
            let n = redguard_given(c, fe);
            format!("{n} al-{}", c.p(redguard::PLACES))
        }
        ("nord", 1) => {
            let father = c.two_part(nord::PRE_M, nord::SUF_M);
            let n = nord_given(c);
            let end = if fe {
                if c.chance(0.5) {
                    "sdottir"
                } else {
                    "sen"
                }
            } else if c.chance(0.6) {
                "sen"
            } else {
                "son"
            };
            format!("{n} {father}{end}")
        }
        ("nord", 2) => {
            let n = nord_given(c);
            format!("{n} {}", c.fam())
        }
        ("nord", _) => {
            let n = nord_given(c);
            format!("{n} the {}", c.p(nord::EPITHET))
        }
        ("dunmer", 1) => {
            let n = c.two_part(mf(dunmer::ON_M, dunmer::ON_F), mf(dunmer::END_M, dunmer::END_F));
            format!("{n} {}", c.fam())
        }
        ("dunmer", 2) => {
            let h = c.p0(dunmer::HOUSES);
            format!("{h} {}", c.two_part(mf(dunmer::ON_M, dunmer::ON_F), mf(dunmer::END_M, dunmer::END_F)))
        }
        ("dunmer", _) => fashioned(c, dunmer::ASH_A, dunmer::ASH_B),
        ("altmer", 1) => {
            let n = c.two_part(mf(altmer::ON_M, altmer::ON_F), mf(altmer::END_M, altmer::END_F));
            format!("{n} {}", c.fam())
        }
        ("altmer", _) => {
            let n = c.two_part(mf(altmer::ON_M, altmer::ON_F), mf(altmer::END_M, altmer::END_F));
            format!("{n} of {}", c.p(altmer::CITIES))
        }
        ("bosmer", 1) => {
            let n = c.two_part(mf(bosmer::ON_M, bosmer::ON_F), mf(bosmer::END_M, bosmer::END_F));
            format!("{n} {}", c.fam())
        }
        ("bosmer", _) => c.two_part(mf(bosmer::ON_M, bosmer::ON_F), mf(bosmer::END_M, bosmer::END_F)),
        ("khajiit", 1) => {
            let t = c.p(khajiit::TITLES);
            format!("{t}{}", khajiit_root(c))
        }
        ("khajiit", _) => {
            if c.chance(0.5) {
                let n = cap(&khajiit_root(c));
                format!("{n} {}", c.fam())
            } else {
                cap(&khajiit_root(c))
            }
        }
        ("argonian", 1) => {
            let n = fashioned(c, argonian::JEL_A, argonian::JEL_B);
            if c.chance(0.4) {
                format!("{n}-{}", c.fam())
            } else {
                n
            }
        }
        ("argonian", _) => {
            let v = c.p(argonian::VERBS);
            let l = if c.chance(0.25) { (if fe { "Her" } else { "His" }).to_string() } else { c.p0(argonian::LINKS) };
            format!("{v}-{l}-{}", c.p0(argonian::NOUNS))
        }
        ("imperial", 1) => {
            let n = c.two_part(imperial::COL_STEM, mf(imperial::COL_END_M, imperial::COL_END_F));
            format!("{n} {}", c.fam())
        }
        ("imperial", _) => {
            let n = c.two_part(imperial::NIB_STEM_M, mf(imperial::NIB_END_M, imperial::NIB_END_F));
            format!("{n} {}", fashioned(c, imperial::NIB_FAM_A, imperial::NIB_FAM_B))
        }
        // the Reach: single, epithet, clan
        (_, 0) => c.two_part(mf(reach::ON_M, reach::ON_F), mf(reach::END_M, reach::END_F)),
        (_, 1) => {
            let n = c.two_part(mf(reach::ON_M, reach::ON_F), mf(reach::END_M, reach::END_F));
            format!("{n} the {}", c.p0(reach::EPITHET))
        }
        _ => {
            let n = c.two_part(mf(reach::ON_M, reach::ON_F), mf(reach::END_M, reach::END_F));
            format!("{n} {}", c.fam())
        }
    }
}

fn known(culture: &str) -> Option<&'static str> {
    NAME_CULTURES.iter().copied().find(|c| *c == culture)
}

/// `cultureOfRace(race)`: a race's culture; None for none.
pub fn culture_of_race(race: Option<&str>) -> Option<&'static str> {
    Some(match race? {
        "Breton" => "breton",
        "Redguard" => "redguard",
        "Nord" => "nord",
        "DarkElf" => "dunmer",
        "HighElf" => "altmer",
        "WoodElf" => "bosmer",
        "Khajiit" => "khajiit",
        "Argonian" => "argonian",
        "Imperial" => "imperial",
        "Orc" => "orc",
        "Reachman" => "reach",
        _ => return None,
    })
}

/// `cultureOfBank(bank)`: a DFU name bank's culture (0..7); Breton for any other.
pub fn culture_of_bank(bank: f64) -> &'static str {
    const BANKS: [&str; 8] = ["breton", "redguard", "nord", "dunmer", "altmer", "bosmer", "khajiit", "imperial"];
    if bank >= 0.0 && bank.trunc() == bank && bank < 8.0 {
        BANKS[bank as usize]
    } else {
        "breton"
    }
}

/// `cultureAt(culture, home, seed)`: a Breton of the Reach is a Reachman seven times in ten.
pub fn culture_at<'a>(culture: &'a str, home: Option<&str>, seed: f64) -> &'a str {
    if culture == "breton" && home == Some("skyrimReach") && mix_seed(seed, f64::from(0x7265_6163u32)) % 10 < 7 {
        "reach"
    } else {
        culture
    }
}

/// `provinceOfHome(home)`: the province a src/characters/provinceFolk.js zone lies in; a province is its own.
pub fn province_of_home(home: Option<&str>) -> Option<String> {
    let h = home?;
    Some(
        match h {
            "skyrimReach" => "Skyrim",
            "valenwoodReapersMarch" => "Valenwood",
            "blackMarshGloomire" => "BlackMarsh",
            "cyrodiilBlackwood" => "Imperial",
            _ => h,
        }
        .to_string(),
    )
}

/// `regionFamilies(culture, region)`: the families a region of a culture keeps. None for an unknown culture (the JS
/// throws).
pub fn region_families(culture: &str, region: f64) -> Option<Vec<String>> {
    let culture = known(culture)?;
    let mut r = Stream(mix_seed(f64::from(name_hash(culture)), region + 70.0));
    let mut set: Vec<String> = Vec::new();
    let mut i = 0;
    while i < REGION_FAMILIES * 4 && set.len() < REGION_FAMILIES {
        let f = family(culture, &mut r);
        if !set.contains(&f) {
            set.push(f);
        }
        i += 1;
    }
    Some(set)
}

/// `customWeights(culture, region, c)`: each custom's weight for the place times the region's own taste, normalized.
fn custom_weights(culture: &str, region: f64, c: &Ctx) -> Vec<f64> {
    let keys = custom_keys(culture);
    let h = name_hash(culture) as i32;
    let w: Vec<f64> = keys
        .iter()
        .enumerate()
        .map(|(i, k)| {
            if (*k == "daggerfall" || *k == "imperial") && c.classic.is_empty() {
                return 0.0;
            }
            let taste = 0.5 + f64::from(mix_seed(f64::from(h ^ i as i32), region + 119.0) % 1000) / 1000.0;
            custom_w(culture, i, c) * taste
        })
        .collect();
    let sum: f64 = w.iter().fold(0.0, |a, b| a + b);
    let total = if sum == 0.0 || sum.is_nan() { 1.0 } else { sum };
    w.iter().map(|x| x / total).collect()
}

/// `regionName({ culture, gender, seed, region, home, classic })`: a person's name, their culture's customs as their
/// region keeps them. `region` -1 for none; `home` a src/characters/provinceFolk.js key (None on the Bay); `classic` Daggerfall's own
/// name (empty: never chosen). None for an unknown culture (the JS throws).
pub fn region_name(
    culture: &str,
    gender: f64,
    seed: f64,
    region: f64,
    home: Option<&str>,
    classic: &str,
) -> Option<String> {
    let own = known(culture_at(culture, home, seed))?;
    let r = Stream(mix_seed(seed, f64::from(name_hash(own))));
    let regional = region >= 0.0;
    let fams = if regional { region_families(own, region) } else { None };
    let mut c = Ctx {
        r,
        female: gender != 0.0,
        fashion: if regional { f64::from(mix_seed(f64::from(name_hash(own)), region + 250.0)) } else { 0.0 },
        culture: own,
        fams,
        classic: classic.to_string(),
        on_bay: if regional { region < BAY_REGIONS } else { home.is_none() },
        home: province_of_home(home),
        zone: home.map(str::to_string),
    };
    let w = custom_weights(own, if regional { region } else { 32767.0 }, &c);
    let mut x = c.r.next();
    let mut i = 0;
    while i < w.len() - 1 && x >= w[i] {
        x -= w[i];
        i += 1;
    }
    let name = crate::js::js_trim(&make(own, i, &mut c)).to_string();
    if !name.is_empty() {
        return Some(name);
    }
    if !classic.is_empty() {
        return Some(classic.to_string());
    }
    Some(crate::js::js_trim(&make(own, w.len() - 1, &mut c)).to_string())
}

/// `personName(bank, gender, { race, region, home })` on the caller's DFRandom stream: DFU's FullName drawn, then the
/// person named by their customs. `bank` one of NameHelper's people banks (0..7) and `gender` 0 or 1; None for another
/// (the JS reads another gender as female in one test and male in another).
pub fn person_name(
    rng: &mut DfRandom,
    bank: f64,
    gender: f64,
    race: Option<&str>,
    region: f64,
    home: Option<&str>,
) -> Option<String> {
    if !(0.0..8.0).contains(&bank) || bank.trunc() != bank || (gender != 0.0 && gender != 1.0) {
        return None;
    }
    let classic = full_name(rng, bank as usize, gender == 1.0, "sen");
    let seed = mix_seed(f64::from(rng.seed()), f64::from(name_hash(&classic)));
    let culture = culture_of_race(race).unwrap_or_else(|| culture_of_bank(bank));
    region_name(culture, gender, f64::from(seed), region, home, &classic)
}

/// `seededPersonName(seed, bank, gender, where)`: src/systems/livingWorld/census.js's frame, DFRandom seeded with the person's own seed.
pub fn seeded_person_name(
    seed: f64,
    bank: f64,
    gender: f64,
    race: Option<&str>,
    region: f64,
    home: Option<&str>,
) -> Option<String> {
    let s = to_uint32(seed);
    let mut rng = DfRandom::new(if s == 0 { 1 } else { s });
    person_name(&mut rng, bank, gender, race, region, home)
}
