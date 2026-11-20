//! The page's query (src/systems/pageQuery.js): `?name=value` read as `URLSearchParams` reads it. The JS memoises the
//! parse on the search string; here a parse is a plain call.

/// `application/x-www-form-urlencoded` decoding: `+` is a space, `%XX` a byte, the bytes read as UTF-8.
fn decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'+' => out.push(b' '),
            b'%' if i + 2 < b.len() => {
                let hex = |c: u8| (c as char).to_digit(16);
                match (hex(b[i + 1]), hex(b[i + 2])) {
                    (Some(h), Some(l)) => {
                        out.push((h * 16 + l) as u8);
                        i += 3;
                        continue;
                    }
                    _ => out.push(b'%'),
                }
            }
            c => out.push(c),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// The search's pairs, in order (`new URLSearchParams(search)`).
pub fn pairs(search: &str) -> Vec<(String, String)> {
    let s = search.strip_prefix('?').unwrap_or(search);
    s.split('&')
        .filter(|p| !p.is_empty())
        .map(|p| match p.split_once('=') {
            Some((k, v)) => (decode(k), decode(v)),
            None => (decode(p), String::new()),
        })
        .collect()
}

/// `pageParam(name, search)`: the first value of `name`, or None when it is absent.
pub fn page_param(name: &str, search: &str) -> Option<String> {
    pairs(search).into_iter().find(|(k, _)| k == name).map(|(_, v)| v)
}

/// `pageHas(name, search)`: whether the query carries `name` at all.
pub fn page_has(name: &str, search: &str) -> bool {
    pairs(search).iter().any(|(k, _)| k == name)
}
