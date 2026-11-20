//! `src/systems/classQuestions.js`: chargen's ten class questions (CreateCharClassQuestions.cs) - the library read
//! from TEXT.RSC record 9000, the draw of ten, the answer weights and the class they point to in CLASSES.DAT. The
//! RSC reader and CLASSES.DAT are the second track's (dfo-assets); this takes their text and bytes.

/// `CLASS_QUESTIONS_TEXT_ID`.
pub const CLASS_QUESTIONS_TEXT_ID: u32 = 9000;
/// `QUESTION_COUNT`.
pub const QUESTION_COUNT: usize = 10;
/// `NO_CLASS_INDEX`.
pub const NO_CLASS_INDEX: u8 = 255;
/// `QUESTION_LIBRARY_SIZE`.
pub const QUESTION_LIBRARY_SIZE: usize = 40;
/// `ANSWER_TABLE`: per question, which weight each of a, b, c adds to.
pub const ANSWER_TABLE: [u8; 120] = [
    0, 2, 1, 0, 2, 1, 0, 1, 2, 2, 0, 1, 0, 1, 2, 1, 0, 2, 0, 1, 2, 2, 0, 1, 0, 2, 1, 0, 1, 2, 0, 1, 2, 0, 1, 2, 0, 2,
    1, 0, 1, 2, 1, 0, 2, 1, 2, 0, 2, 0, 1, 1, 0, 2, 0, 1, 2, 2, 0, 1, 1, 0, 2, 0, 1, 2, 0, 2, 1, 2, 1, 0, 1, 0, 2, 0,
    2, 1, 2, 1, 0, 2, 0, 1, 2, 1, 0, 2, 1, 0, 2, 0, 1, 1, 0, 2, 0, 2, 1, 2, 1, 0, 1, 2, 0, 2, 0, 1, 2, 0, 1, 1, 2, 0,
    0, 1, 2, 1, 2, 0,
];

/// A line with its leading "N." numbering cut (`line.split(/\d+[.]/)`'s second piece, or the whole line).
fn unnumbered(line: &str) -> &str {
    let b = line.as_bytes();
    for i in 0..b.len() {
        if b[i].is_ascii_digit() {
            let mut j = i;
            while j < b.len() && b[j].is_ascii_digit() {
                j += 1;
            }
            if j < b.len() && b[j] == b'.' {
                let rest = &line[j + 1..];
                // split's second piece ends where the next "N." begins
                return match find_numbered(rest) {
                    Some(k) => &rest[..k],
                    None => rest,
                };
            }
        }
    }
    line
}
fn find_numbered(s: &str) -> Option<usize> {
    let b = s.as_bytes();
    (0..b.len()).find(|&i| {
        b[i].is_ascii_digit() && {
            let mut j = i;
            while j < b.len() && b[j].is_ascii_digit() {
                j += 1;
            }
            j < b.len() && b[j] == b'.'
        }
    })
}

/// `parseQuestionLibrary` on the classic record's plain text: forty questions, split at `{`, numbering cut.
pub fn parse_question_library_plain(plain: &str) -> Vec<String> {
    let parts: Vec<&str> = plain.split('{').collect();
    (1..=QUESTION_LIBRARY_SIZE)
        .map(|q| parts.get(q).copied().unwrap_or("").split('\n').map(unnumbered).collect::<Vec<_>>().join("\n"))
        .collect()
}

/// `parseQuestionLibrary` on a locale's records (`9000.1` .. `9000.40`, each a list of token texts).
pub fn parse_question_library_locale(records: &[Vec<String>]) -> Vec<String> {
    (0..QUESTION_LIBRARY_SIZE)
        .map(|q| {
            records
                .get(q)
                .map_or_else(String::new, |toks| toks.iter().map(|t| unnumbered(t)).collect::<Vec<_>>().join("\n"))
        })
        .collect()
}

/// A question as the window lays it out: its non-empty lines and where its answers start.
#[derive(Debug, Clone, PartialEq)]
pub struct ShownQuestion {
    pub lines: Vec<String>,
    pub a_index: usize,
    pub b_index: usize,
    pub c_index: usize,
}

/// `displayQuestion(text)`.
pub fn display_question(text: &str) -> ShownQuestion {
    let lines: Vec<String> = text.split('\n').filter(|x| !x.is_empty()).map(String::from).collect();
    let (mut a, mut b, mut c) = (0, 0, 0);
    for (i, l) in lines.iter().enumerate() {
        if l.contains("a)") {
            a = i;
        } else if l.contains("b)") {
            b = i;
        } else if l.contains("c)") {
            c = i;
        }
    }
    ShownQuestion { lines, a_index: a, b_index: b, c_index: c }
}

/// `pickQuestionIndices(librarySize, rolls)`: ten distinct questions (a taken one steps to the next).
pub fn pick_question_indices(library_size: usize, mut rolls: impl FnMut() -> f64) -> Vec<usize> {
    let mut picked: Vec<usize> = Vec::new();
    for _ in 0..QUESTION_COUNT {
        let mut index = (rolls() * library_size as f64).floor() as usize;
        while picked.contains(&index) {
            index = (index + 1) % library_size.max(1);
        }
        picked.push(index);
    }
    picked
}

/// `answerWeightIndex(question, column)`.
pub fn answer_weight_index(question: usize, column: usize) -> Option<u8> {
    ANSWER_TABLE.get(question * 3 + column).copied()
}

fn weights_to_uint(w: [u8; 3]) -> u32 {
    u32::from(w[0]) | (u32::from(w[1]) << 8) | (u32::from(w[2]) << 16)
}

/// `getHeaderIndex(classData, weights)`: which class's weight set CLASSES.DAT holds these weights in.
pub fn header_index(class_data: &[u8], weights: [u8; 3]) -> Option<usize> {
    let want = weights_to_uint(weights);
    (0..66).find_map(|i| {
        let o = 18 + i * 3;
        let w = [*class_data.get(o)?, *class_data.get(o + 1)?, *class_data.get(o + 2)?];
        (weights_to_uint(w) == want).then_some(i / 4)
    })
}

/// `getClassIndex(headerIndex, classData)`.
pub fn class_index(header: usize, class_data: &[u8]) -> Option<u8> {
    let r = *class_data.get(header)?;
    Some(if header > 3 { r & 0x0f } else { r })
}

/// `resolveClassIndex(classData, weights)`.
pub fn resolve_class_index(class_data: &[u8], weights: [u8; 3]) -> Option<u8> {
    class_index(header_index(class_data, weights)?, class_data)
}
