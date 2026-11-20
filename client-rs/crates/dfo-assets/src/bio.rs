//! BIO.DAT (the classic save's biography text) and BIOG##T#.TXT (the chargen biography questions), ported from
//! `src/formats/bioFile.js` and `src/formats/biogFile.js` (DFU's BioFile.cs and BiogFile.cs).

use crate::cstr::latin1;
use serde::Serialize;

pub const BIOG_QUESTION_COUNT: usize = 12;
pub const BIOG_QUESTION_LINES: usize = 2;
/// The classic backstory record base.
pub const DEFAULT_BACKSTORIES_START: i32 = 4116;

/// BIO.DAT: the latin1 text split on NUL, every piece kept (a trailing NUL gives a last empty string).
pub fn read_bio(bytes: &[u8]) -> Vec<String> {
    latin1(bytes).split('\0').map(str::to_string).collect()
}

/// JavaScript's `String.prototype.trim` set: it differs from Rust's `trim` on U+0085 (kept) and U+FEFF (trimmed).
pub(crate) fn is_js_space(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}')
        || matches!(c, '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}')
}

pub(crate) fn js_trim(s: &str) -> &str {
    s.trim_matches(is_js_space)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BiogAnswer {
    pub text: String,
    pub effects: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BiogQuestion {
    pub text: [String; 2],
    pub answers: Vec<BiogAnswer>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Biog {
    pub backstory_id: i32,
    pub questions: Vec<BiogQuestion>,
}

/// `int.TryParse`: optional surrounding whitespace, optional sign, digits, and it fits an i32.
fn try_parse_int(s: &str) -> Option<i32> {
    let t = s.trim_matches([' ', '\t', '\n', '\r', '\u{c}', '\u{b}']);
    let digits = t.strip_prefix(['+', '-']).unwrap_or(t);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    t.parse().ok()
}

/// `indexOf('.')` in UTF-16 units, as the JS measures it.
fn dot_at(s: &str) -> Option<usize> {
    s.encode_utf16().position(|u| u == b'.' as u16)
}

/// `length <= 1` in UTF-16 units.
fn blank(s: &str) -> bool {
    s.encode_utf16().nth(1).is_none()
}

/// `parseBiog`: one BIOG file's decoded text. `backstory_id` is the file's `#<id>` first line when it parses, else
/// `DEFAULT_BACKSTORIES_START + class_index`.
pub fn parse_biog(text: &str, class_index: i32) -> Biog {
    let lines: Vec<&str> = text.split("\r\n").flat_map(|l| l.split(['\r', '\n'])).collect();
    let mut p = 0;
    let mut next = || {
        let l = lines.get(p).copied();
        p += 1;
        l
    };
    let mut cur = next();
    let mut backstory_id = None;
    let mut questions = Vec::new();
    for i in 0..BIOG_QUESTION_COUNT {
        let mut q = BiogQuestion { text: [String::new(), String::new()], answers: Vec::new() };
        while cur.is_some_and(blank) {
            cur = next();
        }
        let Some(line) = cur else { break };
        if i == 0 && line.starts_with('#') {
            backstory_id = Some(try_parse_int(&line[1..]).unwrap_or(DEFAULT_BACKSTORIES_START + class_index));
            loop {
                cur = next();
                if !cur.is_some_and(blank) {
                    break;
                }
            }
            if cur.is_none() {
                break;
            }
        }
        for j in 0..BIOG_QUESTION_LINES {
            let Some(line) = cur else { break };
            if j == 0 {
                q.text[j] = line.split_once('.').map_or("", |(_, rest)| js_trim(rest)).to_string();
            } else if !matches!(dot_at(line), Some(1 | 2)) {
                q.text[j] = js_trim(line).to_string();
            } else {
                break;
            }
            cur = next();
        }
        while let Some(line) = cur.filter(|l| dot_at(l) == Some(1) && l.starts_with(|c: char| c.is_ascii_alphabetic()))
        {
            let mut answer =
                BiogAnswer { text: js_trim(line.split('.').nth(1).unwrap_or("")).to_string(), effects: Vec::new() };
            cur = next();
            while let Some(e) = cur.filter(|l| dot_at(l) != Some(1) && !blank(l)) {
                answer.effects.push(js_trim(e).to_string());
                cur = next();
            }
            q.answers.push(answer);
        }
        questions.push(q);
    }
    Biog { backstory_id: backstory_id.unwrap_or(DEFAULT_BACKSTORIES_START + class_index), questions }
}

/// `BIOG%02dT%d.TXT`.
pub fn biog_file_name(class_index: i32, set: i32) -> String {
    format!("BIOG{class_index:02}T{set}.TXT")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn biog_reads_questions_answers_and_effects() {
        let b = parse_biog("#12\n\n1. Why? Really.\nsecond\na. Yes.\nfx1\nfx2\nb. No\n\n2. Next\n", 3);
        assert_eq!(b.backstory_id, 12);
        assert_eq!(b.questions[0].text, ["Why? Really.".to_string(), "second".to_string()]);
        assert_eq!(
            b.questions[0].answers[0],
            BiogAnswer { text: "Yes".into(), effects: vec!["fx1".into(), "fx2".into()] }
        );
        assert_eq!(b.questions[1].text[0], "Next");
        assert_eq!(parse_biog("#4116abc\n1. a\n", 2).backstory_id, DEFAULT_BACKSTORIES_START + 2);
        // A two-digit question header right after a question is not that question's second line.
        assert_eq!(parse_biog("9. a\n10. b\n", 0).questions[0].text[1], "");
        assert_eq!(read_bio(b"a\0b\0"), ["a", "b", ""]);
        assert_eq!(js_trim("\u{feff} x\u{85}"), "x\u{85}");
    }
}
