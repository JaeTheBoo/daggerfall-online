//! The few JavaScript number rules the sheet's JS leans on, where Rust's own differ.
//!
//! `Math.max` and `Math.min` answer NaN when either side is NaN (Rust's `f64::max` drops the NaN), and
//! `Math.round` rounds a half up towards +infinity (Rust's `f64::round` rounds it away from zero).

/// `Math.max(a, b)`.
pub fn max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        return f64::NAN;
    }
    if a > b {
        a
    } else if b > a {
        b
    } else if a.is_sign_positive() {
        a
    } else {
        b
    }
}

/// `Math.min(a, b)`.
pub fn min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        return f64::NAN;
    }
    if a < b {
        a
    } else if b < a {
        b
    } else if a.is_sign_negative() {
        a
    } else {
        b
    }
}

/// `Math.round(x)`: the nearest whole number, a half rounding up; -0 kept for -0.5 < x <= -0.
pub fn round(x: f64) -> f64 {
    if !x.is_finite() {
        return x;
    }
    let f = x.floor();
    let r = if x - f >= 0.5 { f + 1.0 } else { f };
    if r == 0.0 && (x < 0.0 || x.is_sign_negative()) {
        -0.0
    } else {
        r
    }
}

/// `ToInt32(x)`: the value a JS bit operator works on.
pub fn to_int32(x: f64) -> i32 {
    if !x.is_finite() {
        return 0;
    }
    let t = x.trunc() % 4294967296.0;
    let t = if t < 0.0 { t + 4294967296.0 } else { t };
    (t as u64 as u32) as i32
}

/// `Number.isSafeInteger(x)`.
pub fn is_safe_integer(x: f64) -> bool {
    x.is_finite() && x.trunc() == x && x.abs() <= 9007199254740991.0
}

/// The shortest digits that read back as `x` (finite, not negative) and the place of the point after the first
/// digit (the JS spec's `n`). Rust's `{:e}` finds them; where two such digit strings lie equally near `x`, Rust
/// takes the larger and JS the even one (Number::toString, step 5), so the tie is settled here.
fn shortest(x: f64) -> (String, i64) {
    let split = |e: &str| -> (String, i64) {
        let (m, exp) = e.split_once('e').unwrap_or((e, "0"));
        (
            m.chars().filter(|c| *c != '.').collect(),
            exp.parse::<i64>().unwrap_or(0) + 1,
        )
    };
    let (digits, point) = split(&format!("{x:e}"));
    let k = digits.len();
    if digits.ends_with(['1', '3', '5', '7', '9']) {
        // the exact value: an f64 has at most 767 significant digits
        let (exact, at) = split(&format!("{x:.800e}"));
        let tail = exact.get(k..).unwrap_or("");
        let tie = at == point && tail.starts_with('5') && tail[1..].bytes().all(|c| c == b'0');
        if tie {
            let low = &exact[..k];
            let mut even = if low == digits.as_str() {
                // Rust kept the low one, so the even one is a unit up. A last 9 would carry into a shorter string,
                // which `{:e}` would have found: keep Rust's there.
                let mut b = low.as_bytes().to_vec();
                if b[k - 1] == b'9' {
                    return (digits, point);
                }
                b[k - 1] += 1;
                String::from_utf8(b).unwrap_or_default()
            } else {
                low.to_string()
            };
            if format!("{even}e{}", point - k as i64).parse::<f64>() != Ok(x) {
                even = digits;
            }
            return (even, point);
        }
    }
    (digits, point)
}

/// `Number.prototype.toString()` (`String(n)`): the shortest digits that read back the same, plainly written
/// between 1e-7 and 1e21 and with an exponent outside; -0 prints `0`.
pub fn number_to_string(n: f64) -> String {
    if n.is_nan() {
        return "NaN".into();
    }
    if n == 0.0 {
        return "0".into();
    }
    if n.is_infinite() {
        return if n > 0.0 { "Infinity" } else { "-Infinity" }.into();
    }
    let sign = if n < 0.0 { "-" } else { "" };
    let (digits, point) = shortest(n.abs());
    let k = digits.len() as i64;
    let body = if k <= point && point <= 21 {
        format!("{digits}{}", "0".repeat((point - k) as usize))
    } else if 0 < point && point <= 21 {
        format!(
            "{}.{}",
            &digits[..point as usize],
            &digits[point as usize..]
        )
    } else if -6 < point && point <= 0 {
        format!("0.{}{digits}", "0".repeat((-point) as usize))
    } else {
        let e = point - 1;
        let e = if e < 0 {
            format!("-{}", -e)
        } else {
            format!("+{e}")
        };
        if k == 1 {
            format!("{digits}e{e}")
        } else {
            format!("{}.{}e{e}", &digits[..1], &digits[1..])
        }
    };
    format!("{sign}{body}")
}

/// `new Intl.NumberFormat('en').format(n)` for a finite `n`, as the text table's `{n, number}` prints it: at most
/// three decimals (a half rounds away from zero, on the shortest digits), groups of three, -0 as `-0`.
pub fn intl_number(n: f64) -> String {
    if n.is_nan() {
        return "NaN".into();
    }
    if n.is_infinite() {
        return if n > 0.0 { "∞" } else { "-∞" }.into();
    }
    let neg = n.is_sign_negative();
    let (digits, mut point) = shortest(n.abs());
    let mut digits: Vec<u8> = digits.bytes().map(|c| c - b'0').collect();
    if n == 0.0 {
        digits = vec![0];
        point = 1;
    }
    // keep the digits down to the third decimal, rounding on the first one dropped
    let keep = point + 3;
    if keep < 0 {
        digits = vec![0];
        point = 1;
    } else if (keep as usize) < digits.len() {
        let up = digits[keep as usize] >= 5;
        digits.truncate(keep as usize);
        if up {
            let mut i = digits.len();
            loop {
                if i == 0 {
                    digits.insert(0, 1);
                    point += 1;
                    break;
                }
                i -= 1;
                if digits[i] == 9 {
                    digits[i] = 0;
                } else {
                    digits[i] += 1;
                    break;
                }
            }
        }
        if digits.is_empty() {
            digits = vec![0];
            point = 1;
        }
    }
    // whole part and fraction; an index outside the digits is a 0 (a leading one for a negative index)
    let at = |i: i64| -> u8 {
        if i >= 0 && (i as usize) < digits.len() {
            digits[i as usize]
        } else {
            0
        }
    };
    let whole: String = if point <= 0 {
        "0".into()
    } else {
        (0..point).map(|i| char::from(b'0' + at(i))).collect()
    };
    let frac: String = (point..digits.len() as i64)
        .map(|i| char::from(b'0' + at(i)))
        .collect::<String>()
        .trim_end_matches('0')
        .to_string();
    let whole = whole.trim_start_matches('0');
    let whole = if whole.is_empty() { "0" } else { whole };
    let mut grouped = String::new();
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(c);
    }
    let sign = if neg { "-" } else { "" };
    if frac.is_empty() {
        format!("{sign}{grouped}")
    } else {
        format!("{sign}{grouped}.{frac}")
    }
}

/// JS white space and line terminators, which `Number(string)` trims.
fn js_space(c: char) -> bool {
    matches!(
        c,
        '\u{9}'..='\u{d}'
            | ' '
            | '\u{a0}'
            | '\u{1680}'
            | '\u{2000}'..='\u{200a}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{202f}'
            | '\u{205f}'
            | '\u{3000}'
            | '\u{feff}'
    )
}

/// `Number(string)`: the StringToNumber grammar (decimal, `Infinity`, `0x`/`0o`/`0b`), NaN for anything else.
pub fn string_to_number(s: &str) -> f64 {
    let t = s.trim_matches(js_space);
    if t.is_empty() {
        return 0.0;
    }
    for (prefix, radix) in [
        ("0x", 16),
        ("0X", 16),
        ("0o", 8),
        ("0O", 8),
        ("0b", 2),
        ("0B", 2),
    ] {
        if let Some(d) = t.strip_prefix(prefix) {
            if d.is_empty() || !d.chars().all(|c| c.is_digit(radix)) {
                return f64::NAN;
            }
            // exact up to 128 bits, then each digit folds in with a rounding
            return match u128::from_str_radix(d, radix) {
                Ok(v) => v as f64,
                Err(_) => d.chars().fold(0.0, |a, c| {
                    a * f64::from(radix) + f64::from(c.to_digit(radix).unwrap_or(0))
                }),
            };
        }
    }
    let (sign, body) = match t.as_bytes()[0] {
        b'+' => (1.0, &t[1..]),
        b'-' => (-1.0, &t[1..]),
        _ => (1.0, t),
    };
    if body == "Infinity" {
        return sign * f64::INFINITY;
    }
    // StrUnsignedDecimalLiteral: digits [. digits] [e[+-]digits], or . digits; Rust's parser then rounds it right
    let b = body.as_bytes();
    let mut i = 0;
    let int_digits = b.iter().take_while(|c| c.is_ascii_digit()).count();
    i += int_digits;
    let mut frac_digits = 0;
    if b.get(i) == Some(&b'.') {
        i += 1;
        frac_digits = b[i..].iter().take_while(|c| c.is_ascii_digit()).count();
        i += frac_digits;
    }
    if int_digits + frac_digits == 0 {
        return f64::NAN;
    }
    if matches!(b.get(i), Some(b'e' | b'E')) {
        i += 1;
        if matches!(b.get(i), Some(b'+' | b'-')) {
            i += 1;
        }
        let exp_digits = b[i..].iter().take_while(|c| c.is_ascii_digit()).count();
        if exp_digits == 0 {
            return f64::NAN;
        }
        i += exp_digits;
    }
    if i != b.len() {
        return f64::NAN;
    }
    sign * body.parse::<f64>().unwrap_or(f64::NAN)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounds_as_js() {
        assert_eq!(round(2.5), 3.0);
        assert_eq!(round(-2.5), -2.0);
        assert!(round(-0.4).is_sign_negative());
        assert_eq!(round(0.49999999999999994), 0.0);
        assert_eq!(intl_number(f64::NAN), "NaN");
        assert_eq!(intl_number(f64::NEG_INFINITY), "-∞");
        assert!(max(f64::NAN, 1.0).is_nan());
        assert!(min(0.0, -0.0).is_sign_negative());
        assert!(max(-0.0, 0.0).is_sign_positive());
        assert_eq!(to_int32(4294967295.0), -1);
        assert_eq!(to_int32(-1.0), -1);
    }

    #[test]
    // the ties are exact binary fractions, written out in full
    #[allow(clippy::excessive_precision)]
    fn prints_and_reads_numbers_as_js() {
        for (n, t) in [
            (8943942785263.0625, "8943942785263.062"),
            (714156389236450.25, "714156389236450.2"),
            (1e21, "1e+21"),
            (1e-7, "1e-7"),
            (1.5e-7, "1.5e-7"),
            (123e-20, "1.23e-18"),
            (0.000001, "0.000001"),
            (-0.0, "0"),
            (1e20, "100000000000000000000"),
            (0.1 + 0.2, "0.30000000000000004"),
            (-2.5, "-2.5"),
            (f64::MAX, "1.7976931348623157e+308"),
            (5e-324, "5e-324"),
        ] {
            assert_eq!(number_to_string(n), t);
        }
        assert_eq!(string_to_number(" 12 "), 12.0);
        assert_eq!(string_to_number(""), 0.0);
        assert_eq!(string_to_number("0x1F"), 31.0);
        assert!(string_to_number("-0x1F").is_nan());
        assert!(string_to_number("inf").is_nan());
        assert!(string_to_number("1e").is_nan());
        assert_eq!(string_to_number("-Infinity"), f64::NEG_INFINITY);
        assert_eq!(string_to_number(".5e1"), 5.0);
        assert_eq!(string_to_number("5."), 5.0);
        for (n, t) in [
            (-0.0, "-0"),
            (-0.0001, "-0"),
            (1e21, "1,000,000,000,000,000,000,000"),
            (1234.5678, "1,234.568"),
            (0.0005, "0.001"),
            (1.0005, "1.001"),
            (2.5e-7, "0"),
            (-1234567.891, "-1,234,567.891"),
            (999.9996, "1,000"),
            (0.05, "0.05"),
            (714156389236450.25, "714,156,389,236,450.2"),
        ] {
            assert_eq!(intl_number(n), t, "{n}");
        }
    }
}
