//! `src/systems/grammar/frenchGrammar.js`: DFU's French grammar rules (`FrenchGrammarRules.cs`), the article, gender and
//! number tokens a French text carries (`{.le}`, `{.MS}`, `{#beau#beaux#belle#belles}` ...). The JS works on UTF-16
//! code units (`indexOf`, `slice`, `text[i]`), so this does too: an accented letter is one unit there and here.

use serde_json::Value;

type W = Vec<u16>;

fn w(s: &str) -> W {
    s.encode_utf16().collect()
}
fn s(u: &[u16]) -> String {
    String::from_utf16_lossy(u)
}
fn lower(u: &[u16]) -> W {
    w(&s(u).to_lowercase())
}
fn upper(u: &[u16]) -> W {
    w(&s(u).to_uppercase())
}
/// `indexOf(n, from)`.
fn find(h: &[u16], n: &[u16], from: usize) -> Option<usize> {
    let from = from.min(h.len());
    if n.is_empty() {
        return Some(from);
    }
    h.get(from..)?.windows(n.len()).position(|x| x == n).map(|i| i + from)
}
/// `lastIndexOf(n)`.
fn rfind(h: &[u16], n: &[u16]) -> Option<usize> {
    if n.is_empty() {
        return Some(h.len());
    }
    h.windows(n.len()).rposition(|x| x == n)
}
/// `slice(a, b)` with both ends clamped.
fn sl(h: &[u16], a: usize, b: usize) -> &[u16] {
    let b = b.min(h.len());
    &h[a.min(b)..b]
}
/// `split(pat).join(rep)` for a non-empty `pat`.
fn replace_all(h: &[u16], pat: &[u16], rep: &[u16]) -> W {
    let mut out = W::new();
    let mut i = 0;
    while let Some(at) = find(h, pat, i) {
        out.extend_from_slice(&h[i..at]);
        out.extend_from_slice(rep);
        i = at + pat.len();
    }
    out.extend_from_slice(&h[i..]);
    out
}
/// `split(sep)` on one code unit set.
fn split_on(h: &[u16], seps: &[u16]) -> Vec<W> {
    h.split(|c| seps.contains(c)).map(<[u16]>::to_vec).collect()
}

/// `isUpper`: a unit whose lower case differs and whose upper case is itself.
fn is_upper(c: Option<u16>) -> bool {
    let Some(c) = c else { return false };
    let one = [c];
    lower(&one) != one && upper(&one) == one
}
/// `upperFirst`.
fn upper_first(u: &[u16]) -> W {
    match u.split_first() {
        None => W::new(),
        Some((f, rest)) => [upper(&[*f]), rest.to_vec()].concat(),
    }
}

const GENDER_NUMS: [&str; 4] = ["MS", "MP", "FS", "FP"];
fn is_gender_num(u: &[u16]) -> bool {
    GENDER_NUMS.iter().any(|g| w(g) == u)
}
fn word_stop(c: u16) -> bool {
    w(" .,{").contains(&c)
}

/// `isMaleGender`: the game's genders as the port holds them ('male'/'female', or DFU's 0/1).
pub fn is_male_gender(g: Option<&Value>) -> bool {
    match g {
        Some(Value::String(t)) => t == "male" || t == "Male",
        Some(Value::Number(n)) => n.as_f64() == Some(0.0),
        _ => false,
    }
}

enum Tok {
    NotFound,
    HeroGender,
    NpcGender,
    IsPlural,
    Number,
    Unknown,
    Adjective,
    GenderNum(W),
    Article,
}

struct Token {
    kind: Tok,
    b_pos: usize,
    cursor_pos: usize,
    content: W,
}

/// `getNextToken`: the next `{token}` from `start`; a DFU token as `{0}` is left in place.
fn next_token(text: &[u16], start: usize) -> Token {
    let none = Token { kind: Tok::NotFound, b_pos: 0, cursor_pos: 0, content: W::new() };
    let mut from = start;
    loop {
        let Some(b_pos) = find(text, &w("{"), from) else { return none };
        let Some(close) = find(text, &w("}"), b_pos) else { return none };
        let cursor_pos = close + 1;
        let mut content = text[b_pos + 1..close].to_vec();
        let tok = |kind, content| Token { kind, b_pos, cursor_pos, content };
        let Some(&ch) = content.first() else { return tok(Tok::Unknown, content) };
        if !(u16::from(b'0')..=u16::from(b'9')).contains(&ch) {
            if content.contains(&u16::from(b'/')) {
                return tok(Tok::HeroGender, content);
            }
            if content.contains(&u16::from(b'?')) {
                let head = split_on(&content, &w("?")).swap_remove(0);
                let kind = if head == w("IsPlural") {
                    Tok::IsPlural
                } else if head == w("NPCGender") {
                    Tok::NpcGender
                } else {
                    Tok::Number
                };
                return tok(kind, content);
            }
            if ch == u16::from(b'#') {
                return tok(Tok::Adjective, content);
            }
            if ch == u16::from(b'.') {
                content.remove(0);
                if is_gender_num(&content) {
                    let after: W = text[cursor_pos..].iter().copied().take_while(|c| !word_stop(*c)).collect();
                    return tok(Tok::GenderNum(after), content);
                }
                return tok(Tok::Article, content);
            }
            return tok(Tok::Unknown, content);
        }
        from = cursor_pos;
    }
}

/// `FrenchGrammarRules`, with the C#'s statics: the last gender and number defined outlive one text.
#[derive(Clone, Debug)]
pub struct French {
    cur_gender_num: W,
    is_male: bool,
    is_singular: bool,
    gender_defined: bool,
    h_aspire: bool,
    adjective_before_word: bool,
    gender_num_found: bool,
    check_a_article: bool,
    check_de_article: bool,
}

impl Default for French {
    /// `_resetFrenchGrammarForTests`: the statics' first values.
    fn default() -> Self {
        French {
            cur_gender_num: w("MS"),
            is_male: true,
            is_singular: true,
            gender_defined: false,
            h_aspire: false,
            adjective_before_word: false,
            gender_num_found: false,
            check_a_article: false,
            check_de_article: false,
        }
    }
}

impl French {
    fn handle_gender_prefix(&mut self) {
        let g = s(&self.cur_gender_num);
        self.is_male = g == "MS" || g == "MP";
        self.is_singular = g == "MS" || g == "FS";
        self.gender_defined = true;
    }

    /// `getNextGenderNum`: the sentence's next gender token from `start` becomes the current one; answers the word
    /// behind it, lowercase.
    fn next_gender_num(&mut self, text: &[u16], start: usize) -> Option<W> {
        let sentence = match find(text, &w(". "), start) {
            Some(d) => &text[..d + 1],
            None => text,
        };
        let mut cp = find(sentence, &w("{."), start);
        while let Some(mut c) = cp {
            let token = sl(sentence, c + 2, c + 4);
            if is_gender_num(token) {
                self.cur_gender_num = token.to_vec();
                self.handle_gender_prefix();
                self.gender_num_found = true;
                if c == start {
                    self.adjective_before_word = false;
                    if text.len() >= c + 9 && sl(text, c + 5, c + 9) == w("{.h}") {
                        self.h_aspire = true;
                        c += 4;
                    }
                } else {
                    self.adjective_before_word = true;
                }
                let after: W = sl(sentence, c + 5, sentence.len())
                    .iter()
                    .zip(c + 5..)
                    .map(|(_, i)| text[i])
                    .take_while(|ch| !word_stop(*ch))
                    .collect();
                return Some(lower(&after));
            }
            cp = find(sentence, &w("{."), c + 1);
        }
        None
    }

    /// `nextCharIsVowel`: an h aspiré acts as a consonant, an h muet as a vowel.
    fn vowel(&self, word: &[u16]) -> bool {
        let Some(&ch) = word.first() else { return false };
        if w("aeiouyàâéèêîAEIOUYÀÂÉÈÊÎ").contains(&ch) {
            return true;
        }
        if w("hH").contains(&ch) {
            return !self.h_aspire;
        }
        false
    }

    fn with_case(token: &[u16], prefix: &str) -> W {
        if is_upper(token.first().copied()) {
            upper_first(&w(prefix))
        } else {
            w(prefix)
        }
    }

    fn le(&self, word: &[u16], token: &[u16]) -> W {
        let wd = s(word);
        let mut prefix = if wd == "le" || wd == "la" || wd == "les" || wd.starts_with("l'") || !self.gender_defined {
            ""
        } else if !self.is_singular {
            "les "
        } else if !self.adjective_before_word && self.vowel(word) {
            "l'"
        } else if !self.is_male {
            "la "
        } else {
            "le "
        };
        if word.is_empty() && prefix.ends_with(' ') {
            prefix = prefix.trim_end();
        }
        Self::with_case(token, prefix)
    }

    fn de(&mut self, word: &[u16], token: &[u16]) -> W {
        let wd = s(word);
        let prefix = if wd == "la" || wd.starts_with("l'") {
            "de "
        } else if wd == "le" || wd == "les" {
            self.check_de_article = true;
            "de "
        } else if !self.is_singular {
            "des "
        } else if !self.gender_defined {
            self.check_de_article = true;
            if self.vowel(word) {
                "d'"
            } else {
                "de "
            }
        } else if self.vowel(word) {
            "de l'"
        } else if self.is_male {
            "du "
        } else {
            "de la "
        };
        Self::with_case(token, prefix)
    }

    fn a(&mut self, word: &[u16], token: &[u16]) -> W {
        let wd = s(word);
        let prefix = if wd == "la" || wd.starts_with("l'") {
            "à "
        } else if wd == "le" || wd == "les" || !self.gender_defined {
            self.check_a_article = true;
            "à "
        } else if !self.is_singular {
            "aux "
        } else if self.vowel(word) {
            "à l'"
        } else if self.is_male {
            "au "
        } else {
            "à la "
        };
        Self::with_case(token, prefix)
    }

    fn possessive(&self, word: &[u16], token: &[u16], plural: &str, masc: &str, fem: &str) -> W {
        let p = if !self.is_singular {
            plural
        } else if self.vowel(word) || self.is_male {
            masc
        } else {
            fem
        };
        Self::with_case(token, p)
    }

    /// `adjective`: #MS#MP#FS#FP, and a fifth value for beau/vieux/nouveau/fou before a masculine vowel word.
    fn adjective(&self, word: &[u16], before_word: bool, expression: &[u16]) -> W {
        let v = split_on(expression, &w("#"));
        let at = |i: usize| v.get(i).cloned().unwrap_or_else(|| w("undefined"));
        match s(&self.cur_gender_num).as_str() {
            "MS" if v.len() == 6 && before_word && self.vowel(word) => at(5),
            "MS" => at(1),
            "MP" => at(2),
            "FS" => at(3),
            _ => at(4),
        }
    }

    /// `processGrammar`. `hero_male` / `npc_male`: `GrammarManager`'s hero and NPC genders through `is_male_gender`
    /// (a missing hero reader counts male; a missing NPC one reads 'male').
    pub fn process(&mut self, source: &str, hero_male: bool, npc_male: bool) -> String {
        let text = w(source);
        if !text.contains(&u16::from(b'{')) {
            return source.to_string();
        }
        self.h_aspire = false;
        self.gender_defined = false;
        self.gender_num_found = false;
        self.is_male = true;
        self.is_singular = true;
        let mut processed = W::new();
        let mut start = 0;
        let mut word_after_gender = W::new();
        let mut t = next_token(&text, start);
        while !matches!(t.kind, Tok::NotFound) {
            processed.extend_from_slice(sl(&text, start, t.b_pos));
            let mut cursor_pos = t.cursor_pos;
            let pick = |v: &[W], first: bool| {
                let i = if first { 0 } else { 1 };
                v.get(i).cloned().unwrap_or_else(|| w("undefined"))
            };
            match &t.kind {
                Tok::HeroGender => processed.extend(pick(&split_on(&t.content, &w("/")), hero_male)),
                Tok::NpcGender => processed.extend(pick(&split_on(sl(&t.content, 10, usize::MAX), &w("#")), npc_male)),
                Tok::IsPlural => {
                    processed.extend(pick(&split_on(sl(&t.content, 9, usize::MAX), &w("#")), self.is_singular))
                }
                Tok::Number => processed.extend(number_word(&t.content, &processed)),
                Tok::Unknown => processed.extend(w(&format!(" -UT: {source} - "))),
                Tok::Adjective => {
                    if !self.gender_num_found {
                        if let Some(word) = self.next_gender_num(&text, cursor_pos) {
                            word_after_gender = word;
                        }
                    }
                    processed.extend(self.adjective(&word_after_gender, self.adjective_before_word, &t.content));
                }
                Tok::GenderNum(after) => {
                    word_after_gender = after.clone();
                    self.cur_gender_num = t.content.clone();
                    self.handle_gender_prefix();
                    processed.extend_from_slice(&word_after_gender);
                    cursor_pos += word_after_gender.len();
                }
                Tok::Article => {
                    word_after_gender = self.next_gender_num(&text, cursor_pos).unwrap_or_default();
                    let word = word_after_gender.clone();
                    let token = &t.content;
                    self.check_a_article = false;
                    self.check_de_article = false;
                    let add = match s(&lower(token)).as_str() {
                        "le" => self.le(&word, token),
                        "un" => Self::with_case(
                            token,
                            if !self.is_singular {
                                "des "
                            } else if !self.is_male {
                                "une "
                            } else {
                                "un "
                            },
                        ),
                        "ce" => Self::with_case(
                            token,
                            if !self.is_singular {
                                "ces "
                            } else if !self.is_male {
                                "cette "
                            } else if self.vowel(&word) {
                                "cet "
                            } else {
                                "ce "
                            },
                        ),
                        "de" => self.de(&word, token),
                        "deit" => Self::with_case(token, if self.vowel(&word) { "d'" } else { "de " }),
                        "du" => {
                            let tk = format!("{} ", s(token));
                            Self::with_case(
                                token,
                                if !self.is_singular {
                                    "des "
                                } else if self.vowel(&word) {
                                    "de l'"
                                } else if !self.is_male {
                                    "de la "
                                } else {
                                    &tk
                                },
                            )
                        }
                        "à" => self.a(&word, token),
                        "mon" => self.possessive(&word, token, "mes ", "mon ", "ma "),
                        "ton" => self.possessive(&word, token, "tes ", "ton ", "ta "),
                        "son" => self.possessive(&word, token, "ses ", "son ", "sa "),
                        "min" => {
                            processed = min_suffix(&processed, token);
                            W::new()
                        }
                        "maj" => {
                            processed = maj_suffix(&processed);
                            W::new()
                        }
                        _ => W::new(),
                    };
                    processed.extend(add);
                }
                Tok::NotFound => {}
            }
            start = cursor_pos;
            t = next_token(&text, start);
        }
        processed.extend_from_slice(sl(&text, start, text.len()));
        if self.check_a_article {
            for (p, r) in [("à le ", "au "), ("à Le ", "au "), ("à les ", "aux "), ("à Les ", "aux ")] {
                processed = replace_all(&processed, &w(p), &w(r));
            }
            self.check_a_article = false;
        }
        if self.check_de_article {
            for (p, r) in [("de le ", "du "), ("de Le ", "du "), ("de les ", "des "), ("de Les ", "des ")] {
                processed = replace_all(&processed, &w(p), &w(r));
            }
            self.check_de_article = false;
        }
        s(&processed)
    }
}

/// `numberWord`: the singular for a number under 2 before the token, else the plural.
fn number_word(content: &[u16], processed: &[u16]) -> W {
    let v = split_on(sl(content, 7, usize::MAX), &w("#"));
    let words = split_on(processed, &w(" "));
    let at = |i: usize| v.get(i).cloned().unwrap_or_else(|| w("undefined"));
    let plural = words.len().checked_sub(2).is_some_and(|i| {
        let n = s(&words[i]);
        let t = crate::js::trim(&n);
        let (neg, d) = match t.strip_prefix('-') {
            Some(d) => (true, d),
            None => (false, t.strip_prefix('+').unwrap_or(t)),
        };
        !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()) && {
            let x: f64 = d.parse().unwrap_or(0.0);
            (if neg { -x } else { x }) >= 2.0
        }
    });
    if plural {
        at(1)
    } else {
        at(0)
    }
}

/// `minSuffix`: `{.min}` lowercases the first capitalised word among the last three; `{.Min}` the sentence's words but
/// its first.
fn min_suffix(processed: &[u16], token: &[u16]) -> W {
    let mut out = processed.to_vec();
    let words = split_on(processed, &w(" .'"));
    let mut n = words.len() as isize - 1;
    if words[n as usize].is_empty() {
        if n != 0 {
            n -= 1;
        } else {
            return out;
        }
    }
    let at = |i: isize| -> Option<&W> { usize::try_from(i).ok().and_then(|i| words.get(i)) };
    if s(token) == "min" {
        let mut finished = false;
        let mut i = 1;
        while !finished && i < 4 {
            if let Some(word) = at(n).filter(|x| is_upper(x.first().copied())) {
                if n != 0 && at(n - 1).is_some_and(|p| !p.is_empty()) {
                    out = replace_all(&out, word, &lower(word));
                }
                finished = true;
            }
            n -= 1;
            if n < 0 || at(n).is_some_and(W::is_empty) {
                finished = true;
            }
            i += 1;
        }
        return out;
    }
    let mut finished = false;
    while !finished {
        if let Some(word) = at(n).filter(|x| is_upper(x.first().copied())) {
            if n != 0 && at(n - 1).is_some_and(|p| !p.is_empty()) {
                if let Some(p) = rfind(&out, word) {
                    let tail = out[p + word.len()..].to_vec();
                    out.truncate(p);
                    out.extend(lower(word));
                    out.extend(tail);
                }
            } else {
                finished = true;
            }
        }
        n -= 1;
        if n < 0 || at(n).is_some_and(W::is_empty) {
            finished = true;
        }
    }
    out
}

/// `majSuffix`: `{.Maj}` capitalises the first letter of the sentence it closes.
fn maj_suffix(processed: &[u16]) -> W {
    let ends = |c: u8| processed.last() == Some(&u16::from(c));
    let punc: &[u16] = if ends(b'.') {
        &[46]
    } else if ends(b'?') {
        &[63]
    } else if ends(b'!') {
        &[33]
    } else {
        &[]
    };
    let mut p = processed.to_vec();
    if !punc.is_empty() {
        while p.last().is_some_and(|c| [46, 63, 33].contains(c)) {
            p.pop();
        }
    }
    let last = [46u16, 63, 33].iter().filter_map(|c| p.iter().rposition(|x| x == c)).max();
    match last {
        None => p = upper_first(&p),
        Some(l) if p.len() > l + 2 => {
            let up = upper(&[p[l + 2]]);
            p = [&p[..l + 2], &up[..], &p[l + 3..]].concat();
        }
        Some(_) => {}
    }
    p.extend_from_slice(punc);
    p
}
