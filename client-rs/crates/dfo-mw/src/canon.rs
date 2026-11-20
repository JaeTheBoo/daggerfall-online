//! Canonical JSON written exactly as JavaScript writes it: keys sorted at every level, no whitespace, numbers in
//! `Number.prototype.toString` form. The conformance part `conformance/assets/mw.mjs` hashes the JS readers' output
//! with the same text, so one FNV-1a hash compares a whole decoded record.
use serde_json::Value;

/// 32-bit FNV-1a as an 8-digit hex string, the same as conformance/assets/_util.mjs.
pub fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}

/// FNV-1a over the raw little-endian bytes of an f32 slice (a JS Float32Array's bytes).
pub fn fnv_f32(v: &[f32]) -> String {
    let bytes: Vec<u8> = v.iter().flat_map(|x| x.to_le_bytes()).collect();
    fnv(&bytes)
}

/// FNV-1a over the raw little-endian bytes of a u16 slice (a JS Uint16Array's bytes).
pub fn fnv_u16(v: &[u16]) -> String {
    let bytes: Vec<u8> = v.iter().flat_map(|x| x.to_le_bytes()).collect();
    fnv(&bytes)
}

/// A number as JavaScript's `String(n)` writes it (shortest round trip, exponent outside 1e-7..1e21).
pub fn js_number(v: f64) -> String {
    if v.is_nan() {
        return "null".into();
    }
    if v.is_infinite() {
        return "null".into(); // JSON.stringify writes null for both infinities
    }
    if v == 0.0 {
        return "0".into();
    }
    // ryu's shortest digits (serde_json prints with it) break 17-digit ties as V8 does; `{:e}` does not.
    let text = serde_json::Number::from_f64(v.abs()).unwrap().to_string();
    let (m, e) = text.split_once(['e', 'E']).map_or((text.as_str(), 0), |(m, e)| (m, e.parse::<i32>().unwrap()));
    let point = m.find('.').unwrap_or(m.len()) as i32;
    let all: String = m.chars().filter(|c| *c != '.').collect();
    let lead = all.len() - all.trim_start_matches('0').len();
    let digits = all.trim_start_matches('0').trim_end_matches('0');
    let (k, n) = (digits.len() as i32, point - lead as i32 + e);
    let body = if k <= n && n <= 21 {
        format!("{digits}{}", "0".repeat((n - k) as usize))
    } else if 0 < n && n <= 21 {
        format!("{}.{}", &digits[..n as usize], &digits[n as usize..])
    } else if -6 < n && n <= 0 {
        format!("0.{}{digits}", "0".repeat((-n) as usize))
    } else {
        let e = n - 1;
        let sign = if e >= 0 { "+" } else { "-" };
        if k == 1 {
            format!("{digits}e{sign}{}", e.abs())
        } else {
            format!("{}.{}e{sign}{}", &digits[..1], &digits[1..], e.abs())
        }
    };
    if v < 0.0 {
        format!("-{body}")
    } else {
        body
    }
}

/// The canonical text of a JSON value.
pub fn canon(v: &Value) -> String {
    let mut out = String::new();
    write(v, &mut out);
    out
}

fn write(v: &Value, out: &mut String) {
    match v {
        Value::Array(a) => {
            out.push('[');
            for (i, x) in a.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write(x, out);
            }
            out.push(']');
        }
        Value::Object(o) => {
            let mut keys: Vec<&String> = o.keys().collect();
            keys.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
            out.push('{');
            for (i, k) in keys.into_iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str(&serde_json::to_string(k).unwrap());
                out.push(':');
                write(&o[k], out);
            }
            out.push('}');
        }
        Value::Number(n) => out.push_str(&js_number(n.as_f64().unwrap())),
        other => out.push_str(&other.to_string()),
    }
}

/// FNV-1a of a value's canonical text.
pub fn canon_hash<T: serde::Serialize>(value: &T) -> String {
    fnv(canon(&serde_json::to_value(value).unwrap()).as_bytes())
}

#[cfg(test)]
mod tests {
    use super::js_number;

    #[test]
    fn numbers_print_as_javascript_does() {
        for (v, want) in [
            (1.0, "1"),
            (-0.0, "0"),
            (0.5, "0.5"),
            (1e21, "1e+21"),
            (123456.0, "123456"),
            (1e-7, "1e-7"),
            (1.5e-7, "1.5e-7"),
            (0.000001, "0.000001"),
            (0.1f32 as f64, "0.10000000149011612"),
            (-2.25, "-2.25"),
            (3.0326309204101562, "3.0326309204101562"),
            (f64::INFINITY, "null"),
        ] {
            assert_eq!(js_number(v), want, "{v}");
        }
    }
}
