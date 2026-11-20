//! Daggerfall Enemy Expansion's own CSV helpers (`src/systems/enemyExpansion/dexCsv.js`), quirks kept: every cell the
//! mod's tables hold is read through them. Errors are the JS's messages.

pub use dfo_js::is_space as js_space;

pub use dfo_js::trim as js_trim;

/// src/systems/enemyExpansion/dexCsv.js `splitCsvLine`: BestiaryMod.SplitCsvLine over `/(?:^|,)("(?:\\"|[^"])*"|[^,]*)/g`, its empty first
/// cell's double push kept.
pub fn split_csv_line(line: &str) -> Vec<String> {
    let c: Vec<char> = line.chars().collect();
    let n = c.len();
    // ends[i]: where the quoted run's body starting at i closes (one past the closing quote), with the regex's
    // backtracking order: one more `\"`, else one more non-quote, else the closing quote here.
    let mut ends: Vec<Option<usize>> = vec![None; n + 2];
    for i in (0..n).rev() {
        let mut r = None;
        if c[i] == '\\' && i + 1 < n && c[i + 1] == '"' {
            r = ends[i + 2];
        }
        if r.is_none() && c[i] != '"' {
            r = ends[i + 1];
        }
        if r.is_none() && c[i] == '"' {
            r = Some(i + 1);
        }
        ends[i] = r;
    }
    let group = |at: usize| -> usize {
        if at < n && c[at] == '"' {
            if let Some(e) = ends[at + 1] {
                return e;
            }
        }
        let mut e = at;
        while e < n && c[e] != ',' {
            e += 1;
        }
        e
    };
    let mut out = Vec::new();
    let mut p = 0;
    while p <= n {
        let start = if p == 0 { Some(0) } else { (p..n).find(|&i| c[i] == ',') };
        let Some(s) = start else { break };
        let body = if s == 0 && p == 0 { 0 } else { s + 1 };
        let end = group(body);
        let m: String = c[s..end].iter().collect();
        if m.is_empty() {
            out.push(String::new());
        }
        let v = m.trim_start_matches([',', ';']).replace("\\\"", "\"");
        out.push(v.trim_start_matches('"').trim_end_matches('"').to_string());
        p = if end == s { end + 1 } else { end };
    }
    out
}

/// src/systems/enemyExpansion/dexCsv.js `splitCsvHeader`: split on `;` or `,`, each `"`-trimmed.
pub fn split_csv_header(header: &str) -> Vec<String> {
    header.split([';', ',']).map(|f| f.trim_start_matches('"').trim_end_matches('"').to_string()).collect()
}

/// src/systems/enemyExpansion/dexCsv.js `csvLines`: the lines (CRLF, LF or CR), a leading BOM dropped, no line for a final terminator.
pub fn csv_lines(text: &str) -> Vec<String> {
    let t = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut lines: Vec<String> = t.replace("\r\n", "\n").split(['\n', '\r']).map(str::to_string).collect();
    if lines.last().is_some_and(String::is_empty) {
        lines.pop();
    }
    lines
}

/// src/systems/enemyExpansion/dexCsv.js `parseCsInt`: C#'s int.Parse as the mod calls it.
pub fn parse_cs_int(s: &str, context: &str) -> Result<f64, String> {
    let v = js_trim(s);
    let d = v.strip_prefix(['+', '-']).unwrap_or(v);
    if d.is_empty() || !d.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!("Error parsing ({context}): '{s}' is not an integer"));
    }
    Ok(v.parse::<f64>().unwrap_or(f64::NAN))
}

fn bracket_body<'a>(a: &'a str, context: &str) -> Result<&'a str, String> {
    let first = a.chars().next();
    let last = a.chars().last();
    if first == Some('[') || first == Some('{') {
        if (first == Some('[') && last != Some(']')) || (first == Some('{') && last != Some('}')) {
            return Err(format!("Error parsing ({context}): array argument has mismatched brackets"));
        }
        let mut it = a.char_indices();
        let start = it.nth(1).map_or(a.len(), |(i, _)| i);
        let end = a.char_indices().last().map_or(0, |(i, _)| i);
        return Ok(if start <= end { &a[start..end] } else { "" });
    }
    Ok(a)
}

/// src/systems/enemyExpansion/dexCsv.js `parseArrayArg`: `{0,1}`, `[0;1]` or `7,10` as integers, an empty element -1.
pub fn parse_array_arg(arg: Option<&str>, context: &str) -> Result<Vec<f64>, String> {
    let Some(a) = arg.filter(|a| !a.is_empty()) else { return Ok(Vec::new()) };
    let body = bracket_body(a, context)?;
    body.split([',', ';']).map(|f| parse_cs_int(if f.is_empty() { "-1" } else { f }, context)).collect()
}

fn float_ok(v: &str) -> bool {
    let b = v.strip_prefix(['+', '-']).unwrap_or(v);
    let (mant, exp) = match b.find(['e', 'E']) {
        Some(i) => (&b[..i], Some(&b[i + 1..])),
        None => (b, None),
    };
    let mant_ok = match mant.split_once('.') {
        Some((i, f)) => {
            (!i.is_empty() && i.bytes().all(|c| c.is_ascii_digit()) && f.bytes().all(|c| c.is_ascii_digit()))
                || (i.is_empty() && !f.is_empty() && f.bytes().all(|c| c.is_ascii_digit()))
        }
        None => !mant.is_empty() && mant.bytes().all(|c| c.is_ascii_digit()),
    };
    let exp_ok = exp.is_none_or(|e| {
        let d = e.strip_prefix(['+', '-']).unwrap_or(e);
        !d.is_empty() && d.bytes().all(|c| c.is_ascii_digit())
    });
    mant_ok && exp_ok
}

/// src/systems/enemyExpansion/dexCsv.js `parseFloatArrayArg`: the same shape, invariant-culture floats.
pub fn parse_float_array_arg(arg: Option<&str>, context: &str) -> Result<Vec<f64>, String> {
    let Some(a) = arg.filter(|a| !a.is_empty()) else { return Ok(Vec::new()) };
    let body = bracket_body(a, context)?;
    body.split([',', ';'])
        .map(|s| {
            let v = js_trim(if s.is_empty() { "-1" } else { s });
            if !float_ok(v) {
                return Err(format!("Error parsing ({context}): '{s}' is not a number"));
            }
            let t = v.strip_suffix('.').unwrap_or(v);
            Ok(t.parse::<f64>().unwrap_or(f64::NAN))
        })
        .collect()
}

/// src/systems/enemyExpansion/dexCsv.js `parseBool`: empty false, `true`/`false` in any case, else an error.
pub fn parse_bool(value: Option<&str>, context: &str) -> Result<bool, String> {
    let Some(v) = value.filter(|v| !v.is_empty()) else { return Ok(false) };
    match v.to_lowercase().as_str() {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err(format!("Error parsing ({context}): invalid boolean value '{v}'")),
    }
}

/// One row of a table (src/systems/enemyExpansion/dexCsv.js `readCsvTable`'s rows).
#[derive(Clone, Debug, PartialEq)]
pub struct CsvRow {
    /// The JS record's `lineNumber`.
    pub line_number: usize,
    /// The JS record's `line`.
    pub line: String,
    /// The JS record's `tokens`.
    pub tokens: Vec<String>,
}

/// src/systems/enemyExpansion/dexCsv.js `readCsvTable`: the header's fields and every later line split.
#[derive(Clone, Debug, PartialEq)]
pub struct CsvTable {
    /// The JS record's `fields`.
    pub fields: Vec<String>,
    /// The JS record's `rows`.
    pub rows: Vec<CsvRow>,
}

impl CsvTable {
    /// `readCsvTable(text)`.
    pub fn read(text: &str) -> CsvTable {
        let lines = csv_lines(text);
        let fields = split_csv_header(lines.first().map_or("", String::as_str));
        let rows = lines
            .iter()
            .enumerate()
            .skip(1)
            .map(|(i, l)| CsvRow { line_number: i + 1, line: l.clone(), tokens: split_csv_line(l) })
            .collect();
        CsvTable { fields, rows }
    }

    /// `column(name)`: a field's index, case-insensitively, or `None`.
    pub fn column(&self, name: &str) -> Option<usize> {
        let n = name.to_lowercase();
        self.fields.iter().position(|f| f.to_lowercase() == n)
    }
}
