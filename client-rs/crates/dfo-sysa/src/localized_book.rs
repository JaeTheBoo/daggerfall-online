//! A book in the player's language (`src/systems/localizedBook.js`, DFU LocalizedBook.cs): the `-LOC` file's name,
//! its lines, and the header and content its read loop takes out of them.

/// `localizedFilenameSuffix`.
const LOC_SUFFIX: &str = "-LOC";

/// `localizedBookName(filename)`: the book's key (`BOK00042`), its folder, extension and `-LOC` suffix off, upper-cased.
pub fn localized_book_name(filename: &str) -> Option<String> {
    if filename.is_empty() {
        return None;
    }
    let path = filename.replace('\\', "/");
    let last = path.rsplit('/').next().unwrap_or("");
    let base = match last.rfind('.') {
        Some(i) => &last[..i],
        None => last,
    };
    let base = base.strip_suffix(LOC_SUFFIX).unwrap_or(base);
    Some(base.to_uppercase())
}

/// `readAllLines(text)`: C#'s ReadAllLines - `\r\n`, `\r` or `\n` end a line, and a final newline opens no new one.
pub fn read_all_lines(text: &str) -> Vec<String> {
    let mut lines = Vec::new();
    let mut cur = String::new();
    let mut it = text.chars().peekable();
    while let Some(c) = it.next() {
        match c {
            '\r' => {
                if it.peek() == Some(&'\n') {
                    it.next();
                }
                lines.push(std::mem::take(&mut cur));
            }
            '\n' => lines.push(std::mem::take(&mut cur)),
            _ => cur.push(c),
        }
    }
    lines.push(cur);
    if lines.last().is_some_and(String::is_empty) {
        lines.pop();
    }
    lines
}

/// A book's header and content as the read loop leaves them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Book {
    pub title: Option<String>,
    pub author: Option<String>,
    pub is_naughty: bool,
    pub price: i32,
    pub is_unique: bool,
    pub when_var_set: Option<String>,
    pub content: String,
}

/// A line's keyword, any case.
fn starts_with_ci(line: &str, keyword: &str) -> bool {
    let head: String = crate::js::js_slice(line, crate::js::js_len(keyword));
    head.to_lowercase() == keyword.to_lowercase()
}

/// `s.slice(n).trim()` in UTF-16 units.
fn after(line: &str, n: usize) -> String {
    let units: Vec<u16> = line.encode_utf16().skip(n).collect();
    crate::js::trim(&String::from_utf16_lossy(&units)).to_string()
}

/// C#'s bool.TryParse as the JS reads it: `true` or `false`, any case, padded.
fn try_parse_bool(s: &str) -> Option<bool> {
    let v = crate::js::trim(s).to_lowercase();
    match v.as_str() {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

/// C#'s int.TryParse: an optional sign and digits, padded, within Int32.
fn try_parse_int(s: &str) -> Option<i32> {
    let v = crate::js::trim(s);
    let body = v.strip_prefix(['+', '-']).unwrap_or(v);
    if body.is_empty() || !body.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let n = crate::js::number(v);
    (-2_147_483_648.0..=2_147_483_647.0).contains(&n).then_some(n as i32)
}

/// What a parse said (C# writes a line for a value that will not parse).
pub type Said = Vec<String>;

/// `parseLocalizedBook(lines)`: the header up to `Content:`, read by keyword; the rest is the book.
pub fn parse_localized_book(lines: &[String]) -> (Book, Said) {
    let mut book = Book::default();
    let mut said = Vec::new();
    let mut reading = false;
    for raw in lines {
        if reading {
            book.content.push_str(raw);
            book.content.push('\n');
            continue;
        }
        let line = crate::js::trim(raw);
        if starts_with_ci(line, "Title:") {
            book.title = Some(after(line, 6));
        } else if starts_with_ci(line, "Author:") {
            book.author = Some(after(line, 7));
        } else if starts_with_ci(line, "IsNaughty:") {
            let v = after(line, 10);
            book.is_naughty = try_parse_bool(&v).unwrap_or(false);
            if try_parse_bool(&v).is_none() {
                said.push(format!("Could not parse IsNaughty bool from '{v}'. Value must be True or False."));
            }
        } else if starts_with_ci(line, "Price:") {
            let v = after(line, 6);
            book.price = try_parse_int(&v).unwrap_or(0);
            if try_parse_int(&v).is_none() {
                said.push(format!("Could not parse Price int from '{v}'. Value must be numerical."));
            }
        } else if starts_with_ci(line, "IsUnique:") {
            let v = after(line, 9);
            book.is_unique = try_parse_bool(&v).unwrap_or(false);
            if try_parse_bool(&v).is_none() {
                said.push(format!("Could not parse IsUnique bool from '{v}'. Value must be True or False."));
            }
        } else if starts_with_ci(line, "WhenVarSet:") {
            book.when_var_set = Some(after(line, 11));
        } else if starts_with_ci(line, "Content:") {
            reading = true;
        }
    }
    (book, said)
}

/// `openLocalizedBookFile(filename)` over the document the language holds for it: None for no document or one with
/// no lines.
pub fn open_localized_book(text: Option<&str>) -> Option<Book> {
    let lines = read_all_lines(text?);
    (!lines.is_empty()).then(|| parse_localized_book(&lines).0)
}
