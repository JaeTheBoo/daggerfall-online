//! `src/systems/graphemes.js`: the characters as a reader counts them, so a cut never halves a surrogate pair or a
//! joined emoji. The JS uses `Intl.Segmenter` (ICU's extended grapheme clusters); this uses Unicode's own UAX 29 rules.

use unicode_segmentation::UnicodeSegmentation;

/// `graphemesOf(text)`: the text as the reader's characters, in order; joined, they are the text again.
pub fn graphemes_of(text: &str) -> Vec<String> {
    text.graphemes(true).map(str::to_string).collect()
}
