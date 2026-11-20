//! A quest message (`src/systems/quest/message.js`): the text of a popup, a journal step, a letter or a rumour.
//!
//! Each source line becomes a text token and a formatting token; `<ce>` centres a line, `<--->` starts another
//! variant (a rumour's alternatives, one drawn at random). Macros (`%pcn`, `_symbol_`) stay in the text: the client
//! expands them where it shows the words.

use serde::Serialize;

const CENTER_TOKEN: &str = "<ce>";
const SPLIT_TOKEN: &str = "<--->";

/// How a token lays out (`Formatting` in message.js).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Formatting {
    /// A line break after the text before it.
    Nothing,
    /// The words themselves.
    Text,
    /// A centred line break.
    Center,
}

/// One piece of a message.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Token {
    /// What the token does.
    pub formatting: Formatting,
    /// The words of a `Text` token; empty otherwise.
    pub text: String,
}

/// A message: its id and its variants' tokens.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Message {
    /// The message id (1000 for QuestorOffer, 1011 and up for the script's own).
    pub id: i32,
    /// Each variant's tokens, unexpanded.
    pub variants: Vec<Vec<Token>>,
}

impl Message {
    /// Reads a message from its source lines.
    pub fn new(id: i32, source: &[String]) -> Self {
        let mut variants = Vec::new();
        let mut variant = Vec::new();
        for raw in source {
            let (formatting, line) = if raw.starts_with(CENTER_TOKEN) {
                (
                    Formatting::Center,
                    crate::text::js_trim(&raw.replace(CENTER_TOKEN, "")).to_string(),
                )
            } else {
                (
                    Formatting::Nothing,
                    crate::text::js_trim_end(raw).to_string(),
                )
            };
            if line.contains(SPLIT_TOKEN) {
                variants.push(std::mem::take(&mut variant));
                continue;
            }
            variant.push(Token {
                formatting: Formatting::Text,
                text: line,
            });
            variant.push(Token {
                formatting,
                text: String::new(),
            });
        }
        variants.push(variant);
        Message { id, variants }
    }

    /// The source lines again (`getSaveData`), which is what a save and the fixture keep.
    pub fn source_lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (i, variant) in self.variants.iter().enumerate() {
            if i > 0 {
                lines.push(SPLIT_TOKEN.to_string());
            }
            let mut found_text = false;
            let mut current = String::new();
            for token in variant {
                match token.formatting {
                    Formatting::Text => {
                        if found_text {
                            lines.push(std::mem::take(&mut current));
                            found_text = false;
                            continue;
                        }
                        current.push_str(&token.text);
                        found_text = true;
                    }
                    Formatting::Center => {
                        lines.push(format!("{CENTER_TOKEN}{}", std::mem::take(&mut current)));
                        found_text = false;
                    }
                    Formatting::Nothing => {
                        lines.push(std::mem::take(&mut current));
                        found_text = false;
                    }
                }
            }
        }
        lines
    }

    /// The variant a uniform draw in [0, 1) picks (`getTextTokens(-1, roll)`).
    pub fn variant_of(&self, u: f64) -> usize {
        ((u * self.variants.len() as f64).floor() as usize)
            .min(self.variants.len().saturating_sub(1))
    }
}

/// `chunkMessageTokens` (Quest.cs ShowMessagePopup): a message longer than 22 lines is several boxes. The break lands
/// on the twenty-third line, which opens the next chunk after being counted in the previous one - DFU's own count.
pub fn chunk_tokens(tokens: &[Token], chunk_size: usize) -> Vec<Vec<Token>> {
    let mut chunks = Vec::new();
    let mut current = Vec::new();
    let mut lines = 0;
    for token in tokens {
        current.push(token.clone());
        if matches!(token.formatting, Formatting::Center | Formatting::Nothing) {
            lines += 1;
            if lines > chunk_size {
                chunks.push(std::mem::take(&mut current));
                lines = 0;
            }
        }
    }
    if !current.is_empty() {
        chunks.push(current);
    }
    chunks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn variants_and_centering_round_trip() {
        let src: Vec<String> = ["<ce>  Hello  ", "  left  ", "<--->", "two"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let m = Message::new(1011, &src);
        assert_eq!(m.variants.len(), 2);
        assert_eq!(
            m.source_lines(),
            vec!["<ce>Hello", "  left", "<--->", "two"]
        );
    }
}
