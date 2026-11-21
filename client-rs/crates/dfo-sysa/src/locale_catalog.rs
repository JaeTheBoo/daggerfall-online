//! The languages the port offers (`src/systems/localeCatalog.js`): the catalog, a locale file's path, the locale a
//! setting resolves to, and the one a browser's languages suggest.

/// One language in the catalog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Locale {
    pub code: &'static str,
    pub name: &'static str,
    pub english_name: &'static str,
    pub script: &'static str,
    /// `'base'`, `'machine'` or `'pseudo'`.
    pub source: &'static str,
    pub dir: &'static str,
    /// The port's own strings are not yet drafted whole.
    pub drafting: bool,
    pub hidden: bool,
}

const fn l(
    code: &'static str,
    name: &'static str,
    english_name: &'static str,
    script: &'static str,
    drafting: bool,
) -> Locale {
    Locale { code, name, english_name, script, source: "machine", dir: "ltr", drafting, hidden: false }
}

/// `LOCALE_CATALOG`, in its order.
pub const LOCALE_CATALOG: [Locale; 27] = [
    Locale { source: "base", ..l("en", "English", "English", "latin", false) },
    l("bg", "Български", "Bulgarian", "cyrillic", false),
    l("zh-Hans", "简体中文", "Chinese (Simplified)", "han", true),
    l("zh-Hant", "繁體中文", "Chinese (Traditional)", "han", true),
    l("cs", "Čeština", "Czech", "latin", false),
    l("da", "Dansk", "Danish", "latin", false),
    l("nl", "Nederlands", "Dutch", "latin", true),
    l("fi", "Suomi", "Finnish", "latin", true),
    l("fr", "Français", "French", "latin", false),
    l("de", "Deutsch", "German", "latin", false),
    l("el", "Ελληνικά", "Greek", "greek", true),
    l("hu", "Magyar", "Hungarian", "latin", true),
    l("id", "Bahasa Indonesia", "Indonesian", "latin", false),
    l("it", "Italiano", "Italian", "latin", false),
    l("ja", "日本語", "Japanese", "han", true),
    l("ko", "한국어", "Korean", "hangul", false),
    l("nb", "Norsk bokmål", "Norwegian", "latin", false),
    l("pl", "Polski", "Polish", "latin", true),
    l("pt-BR", "Português (Brasil)", "Portuguese (Brazil)", "latin", false),
    l("ro", "Română", "Romanian", "latin", false),
    l("ru", "Русский", "Russian", "cyrillic", false),
    l("es", "Español", "Spanish", "latin", false),
    l("sv", "Svenska", "Swedish", "latin", true),
    l("tr", "Türkçe", "Turkish", "latin", true),
    l("uk", "Українська", "Ukrainian", "cyrillic", true),
    l("vi", "Tiếng Việt", "Vietnamese", "latin", true),
    Locale { source: "pseudo", hidden: true, ..l("qps-ploc", "Pseudo", "Pseudo-locale (testing)", "latin", false) },
];

fn rows() -> &'static [Locale] {
    &LOCALE_CATALOG
}

/// `catalogLocale(code)`.
pub fn catalog_locale(code: &str) -> Option<&'static Locale> {
    rows().iter().find(|l| l.code == code)
}

/// `localeFileOf(path)`: `{ code, table }` of a `locales/<code>/<table>.csv` path.
pub fn locale_file_of(path: &str) -> Option<(String, String)> {
    let rest = path.strip_suffix(".csv")?;
    let (head, table) = rest.rsplit_once('/')?;
    let (pre, code) = head.rsplit_once('/')?;
    let base_ok = pre == "locales" || pre.ends_with("/locales");
    let code_ok = !code.is_empty() && code.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
    let table_ok = !table.is_empty() && table.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
    (base_ok && code_ok && table_ok).then(|| (code.to_string(), table.to_string()))
}

/// `resolveLocale(wanted, has)`: the catalog's code where it is one and `has` it, else English.
pub fn resolve_locale(wanted: &str, has: impl Fn(&str) -> bool) -> String {
    if catalog_locale(wanted).is_some() && has(wanted) {
        wanted.into()
    } else {
        "en".into()
    }
}

/// The Chinese and Norwegian folds.
fn catalog_tag_for(tag: &str) -> Option<&'static str> {
    let parts: Vec<&str> = tag.split(['-', '_']).collect();
    let lang = parts[0].to_lowercase();
    if lang == "zh" {
        let trad = parts.iter().any(|p| p.to_lowercase() == "hant")
            || parts.get(1).is_some_and(|r| ["TW", "HK", "MO"].contains(&r.to_uppercase().as_str()));
        return Some(if trad { "zh-Hant" } else { "zh-Hans" });
    }
    if lang == "no" || lang == "nn" {
        return Some("nb");
    }
    None
}

/// `localeForBrowser(languages, has)`: the first browser language the catalog offers (its exact tag, its fold, its
/// language alone); None where English comes first or nothing matches.
pub fn locale_for_browser(languages: &[String], has: impl Fn(&str) -> bool) -> Option<String> {
    let ok = |code: Option<&str>| {
        code.is_some_and(|c| !c.is_empty() && c != "en" && catalog_locale(c).is_some_and(|l| !l.hidden) && has(c))
    };
    for raw in languages {
        if raw.is_empty() {
            continue;
        }
        let lang = raw.split(['-', '_']).next().unwrap_or("").to_lowercase();
        if lang == "en" {
            return None;
        }
        let exact = rows().iter().find(|l| l.code.to_lowercase() == raw.to_lowercase()).map(|l| l.code);
        if ok(exact) {
            return exact.map(str::to_string);
        }
        let folded = catalog_tag_for(raw);
        if ok(folded) {
            return folded.map(str::to_string);
        }
        let by_lang =
            rows().iter().find(|l| l.code.split('-').next().unwrap_or("").to_lowercase() == lang).map(|l| l.code);
        if ok(by_lang) {
            return by_lang.map(str::to_string);
        }
    }
    None
}
