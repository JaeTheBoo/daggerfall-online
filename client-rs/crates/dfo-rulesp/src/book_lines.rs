//! A translation's book as the reader lays it: src/ui/bookReader.js `layoutLocalizedBookLines`, `parseBookColor`,
//! `parseBookScale`, over src/formats/textRsc.js `markupTokens` (DFU's DaggerfallStringTableImporter
//! ConvertStringToRSCTokens): a `[/...]` run up to its `]` is one markup, the rest is text.

/// `RSC.NewLine`, `RSC.PositionPrefix`, `RSC.FontPrefix`, `RSC.JustifyLeft`, `RSC.JustifyCenter`,
/// `RSC.InputCursorPositioner`, `RSC.EndOfRecord`, `RSC.SubrecordSeparator` and `TOKEN_TEXT` (src/formats/textRsc.js).
pub const NEW_LINE: i32 = 0x00;
pub const INPUT_CURSOR: i32 = 0xf8;
pub const FONT_PREFIX: i32 = 0xf9;
pub const POSITION_PREFIX: i32 = 0xfb;
pub const JUSTIFY_LEFT: i32 = 0xfc;
pub const JUSTIFY_CENTER: i32 = 0xfd;
pub const END_OF_RECORD: i32 = 0xfe;
pub const SUBRECORD_SEPARATOR: i32 = 0xff;
pub const TOKEN_TEXT: i32 = -1;
/// `RSC_CUSTOM`: a translation's colour, scale and image.
pub const COLOR: i32 = 0x100;
pub const SCALE: i32 = 0x101;
pub const IMAGE: i32 = 0x102;

/// A markup token: `{ formatting, text, x, y }`.
#[derive(Clone, Debug, PartialEq)]
pub struct Token {
    pub formatting: i32,
    pub text: String,
    pub x: f64,
    pub y: f64,
}

fn token(formatting: i32, text: &str) -> Token {
    Token { formatting, text: text.to_string(), x: 0.0, y: 0.0 }
}

/// `Number(digits)`.
fn number(d: &str) -> f64 {
    d.parse::<f64>().unwrap_or(f64::NAN)
}

/// The ASCII digits at the start of `s`.
fn digits(s: &str) -> &str {
    &s[..s.bytes().take_while(u8::is_ascii_digit).count()]
}

/// Each place `pat` stands in `m`, with what follows it.
fn after<'a>(m: &'a str, pat: &'a str) -> impl Iterator<Item = &'a str> + 'a {
    m.match_indices(pat).map(move |(i, _)| &m[i + pat.len()..])
}

/// `/scale=([+-]?([0-9]*[.])?[0-9]+)/`'s capture at a place.
fn scale_at(s: &str) -> Option<&str> {
    let sign = usize::from(s.starts_with(['+', '-']));
    let rest = &s[sign..];
    let run = digits(rest).len();
    if rest[run..].starts_with('.') {
        let frac = digits(&rest[run + 1..]).len();
        if frac > 0 {
            return Some(&s[..sign + run + 1 + frac]);
        }
    }
    (run > 0).then(|| &s[..sign + run])
}

/// `/\[\/image=(.*)\]/`'s capture: `.` takes no line's end, so the last `]` before one.
fn image_of(m: &str) -> Option<&str> {
    for (i, _) in m.match_indices("[/image=") {
        let rest = &m[i + 8..];
        let line = rest.find(['\n', '\r', '\u{2028}', '\u{2029}']).unwrap_or(rest.len());
        if let Some(end) = rest[..line].rfind(']') {
            return Some(&rest[..end]);
        }
    }
    None
}

/// `prefixedToken(m)`: a markup with an operand, else its own text.
fn prefixed_token(m: &str) -> Token {
    let text = || token(TOKEN_TEXT, m);
    if m.starts_with("[/pos") {
        for s in after(m, "pos:x=") {
            let x = digits(s);
            if let Some(rest) = s[x.len()..].strip_prefix(",y=").filter(|_| !x.is_empty()) {
                let y = digits(rest);
                if !y.is_empty() {
                    return Token { formatting: POSITION_PREFIX, text: String::new(), x: number(x), y: number(y) };
                }
            }
        }
        return text();
    }
    if m.starts_with("[/font") {
        return after(m, "font=")
            .map(digits)
            .find(|d| !d.is_empty())
            .map_or_else(text, |d| Token { x: number(d), ..token(FONT_PREFIX, "") });
    }
    if m.starts_with("[/color") {
        let hex = |s: &str| s.len() >= 6 && s.bytes().take(6).all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
        return after(m, "color=").find(|s| hex(s)).map_or_else(text, |s| token(COLOR, &s[..6]));
    }
    if m.starts_with("[/scale") {
        return after(m, "scale=").find_map(scale_at).map_or_else(text, |s| token(SCALE, s));
    }
    if m.starts_with("[/image") {
        return image_of(m).map_or_else(text, |s| token(IMAGE, s));
    }
    text()
}

/// `markupTokens(input)`: a newline is editor air and stripped, a `[/...]` run up to its `]` is one markup, the rest
/// text.
pub fn markup_tokens(s: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut text = String::new();
    let mut i = 0;
    while i < s.len() {
        let c = s[i..].chars().next().unwrap_or('\0');
        if c == '\n' {
            i += 1;
            continue;
        }
        if s[i..].starts_with("[/") {
            if let Some(end) = s[i + 2..].find(']').map(|e| e + i + 2) {
                if !text.is_empty() {
                    tokens.push(token(TOKEN_TEXT, &std::mem::take(&mut text)));
                }
                let m = &s[i..=end];
                let fixed = match m {
                    "[/left]" => Some(JUSTIFY_LEFT),
                    "[/center]" => Some(JUSTIFY_CENTER),
                    "[/newline]" => Some(NEW_LINE),
                    "[/record]" => Some(SUBRECORD_SEPARATOR),
                    "[/input]" => Some(INPUT_CURSOR),
                    "[/end]" => Some(END_OF_RECORD),
                    _ => None,
                };
                tokens.push(fixed.map_or_else(|| prefixed_token(m), |f| token(f, "")));
                i = end + 1;
                continue;
            }
        }
        text.push(c);
        i += c.len_utf8();
    }
    if !text.is_empty() {
        tokens.push(token(TOKEN_TEXT, &text));
    }
    tokens
}

/// `parseBookColor(hex)`: six hex digits as an opaque colour, else none.
pub fn parse_book_color(hex: &str) -> Option<[f64; 4]> {
    if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let ch = |i: usize| f64::from(u8::from_str_radix(&hex[i..i + 2], 16).unwrap_or(0)) / 255.0;
    Some([ch(0), ch(2), ch(4), 1.0])
}

/// `parseBookScale(text)`: the number, at least 0.1; else 1. `text` is a Scale token's, a decimal the markup's own
/// pattern took, so `Number.parseFloat` reads it whole.
pub fn parse_book_scale(text: &str) -> f64 {
    let n = text.parse::<f64>().unwrap_or(f64::NAN);
    if n.is_finite() {
        n.max(0.1)
    } else {
        1.0
    }
}

/// A laid line: its text, whether centred, its font, a -LOC book's colour and scale.
#[derive(Clone, Debug, PartialEq)]
pub struct BookLine {
    pub text: String,
    pub center: bool,
    pub font: f64,
    pub color: Option<[f64; 4]>,
    pub scale: f64,
}

/// `layoutLocalizedBookLines(content)`: a translation's book content into the reader's lines - a line of no tokens
/// is an empty left label that resets alignment, colour and scale (never the font); an image stands 0 high.
pub fn layout_localized_book_lines(content: &str) -> Vec<BookLine> {
    let mut lines = Vec::new();
    let (mut center, mut font, mut color, mut scale) = (false, 0.0, None, 1.0);
    for line in content.split('\n') {
        let tokens = markup_tokens(line);
        if tokens.is_empty() {
            lines.push(BookLine { text: String::new(), center: false, font: 0.0, color: None, scale: 1.0 });
            (center, color, scale) = (false, None, 1.0);
            continue;
        }
        for t in tokens {
            match t.formatting {
                FONT_PREFIX => font = t.x,
                COLOR => color = parse_book_color(&t.text),
                JUSTIFY_LEFT => center = false,
                JUSTIFY_CENTER => center = true,
                SCALE => scale = parse_book_scale(&t.text),
                IMAGE => {}
                _ => lines.push(BookLine { text: t.text, center, font, color, scale }),
            }
        }
    }
    lines
}
