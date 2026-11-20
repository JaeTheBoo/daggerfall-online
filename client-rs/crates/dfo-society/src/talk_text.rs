//! The talk window's text (`src/systems/talk/talkMacros.js`, DFU's MacroHelper): the walk that expands `%macros` in
//! TEXT.RSC tokens, the one step that keeps an unknown macro out of the player's mouth, and a random record joined.
//! The records come from TEXT.RSC through [`TextRecords`], which the asset reader implements; what each macro says is
//! the caller's (`talkMacroHandlers`).

use crate::jstext::is_js_space;

/// One TEXT.RSC token as the talk reads it: its text (`None` for a formatting token with none).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TextToken {
    pub text: Option<String>,
}

/// TEXT.RSC's records, as the asset reader holds them.
pub trait TextRecords {
    /// `randomTokens(recordIndex)`: one of a record's random variants, as tokens (`None` for no such record).
    fn random_tokens(&self, record: i64) -> Option<Vec<TextToken>>;
}

/// `MACRO_TERMINATORS`: a character that ends a macro's symbol.
pub const MACRO_TERMINATORS: [char; 18] =
    [' ', '%', '.', ',', '\'', '?', '!', '/', '(', ')', '{', '}', '[', ']', '"', ';', ':', '|'];

/// `expandTalkMacros(tokens, handlers)`: each `%symbol` in each token's text replaced by its value. `value` answers
/// a known macro's words (`Some("")` for one that says nothing), `None` for a symbol no handler knows, which reads
/// `<symbol>[undefined]` as DFU's does. Each symbol is asked once per call. A `|` right after a macro is dropped.
pub fn expand_talk_macros(tokens: &mut [TextToken], mut value: impl FnMut(&str) -> Option<String>) {
    let mut cache: Vec<(String, String)> = Vec::new();
    for token in tokens.iter_mut() {
        let Some(text) = token.text.as_deref().filter(|t| t.contains('%')) else { continue };
        let mut out = String::new();
        let mut current = 0;
        while let Some(found) = text[current..].find('%') {
            let at = current + found;
            let end = text[at + 1..].find(|c| MACRO_TERMINATORS.contains(&c)).map_or(text.len(), |e| at + 1 + e);
            out.push_str(&text[current..at]);
            let name = &text[at..end];
            let v = match cache.iter().find(|(k, _)| k == name) {
                Some((_, v)) => v.clone(),
                None => {
                    let v = value(name).unwrap_or_else(|| format!("{name}[undefined]"));
                    cache.push((name.to_string(), v.clone()));
                    v
                }
            };
            out.push_str(&v);
            current = end;
            if text[current..].starts_with('|') {
                current += 1;
            }
        }
        out.push_str(&text[current..]);
        token.text = Some(out);
    }
}

/// `speakable(text)`: an `[undefined]` macro (one classic wrote and DFU never implemented) dropped from spoken
/// text, the white space around it one space where it had some on both sides.
pub fn speakable(text: &str) -> String {
    const SENTINEL: &str = "[undefined]";
    if !text.contains(SENTINEL) {
        return text.to_string();
    }
    let c: Vec<(usize, char)> = text.char_indices().collect();
    let byte = |i: usize| c.get(i).map_or(text.len(), |x| x.0);
    let mut out = String::new();
    let (mut from, mut i) = (0, 0);
    while i < c.len() {
        let mut j = i;
        while j < c.len() && is_js_space(c[j].1) {
            j += 1;
        }
        if j < c.len() && c[j].1 == '%' {
            let mut k = j + 1;
            while k < c.len() && c[k].1 != '[' && !is_js_space(c[k].1) {
                k += 1;
            }
            if text[byte(k)..].starts_with(SENTINEL) {
                let mut e = k + SENTINEL.len();
                let post = e;
                while e < c.len() && is_js_space(c[e].1) {
                    e += 1;
                }
                out.push_str(&text[byte(from)..byte(i)]);
                if j > i && e > post {
                    out.push(' ');
                }
                from = e;
                i = e;
                continue;
            }
        }
        i += 1;
    }
    out.push_str(&text[byte(from)..]);
    out
}

/// `tokensToString(tokens, addSpaceAtTokenEnd)`: the tokens' texts joined, an empty token a space or nothing.
pub fn tokens_to_string(tokens: &[TextToken], add_space_at_token_end: bool) -> String {
    let sep = if add_space_at_token_end { " " } else { "" };
    tokens.iter().map(|t| t.text.as_deref().filter(|s| !s.is_empty()).unwrap_or(sep)).collect()
}

/// `expandRandomTextRecord(recordIndex, ctx)`: a record's random variant, its macros expanded, joined, spoken.
pub fn expand_random_text_record(
    records: &impl TextRecords,
    record: i64,
    value: impl FnMut(&str) -> Option<String>,
) -> String {
    let mut tokens = records.random_tokens(record).unwrap_or_default();
    expand_talk_macros(&mut tokens, value);
    speakable(&tokens_to_string(&tokens, false))
}
