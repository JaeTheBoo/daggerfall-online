//! The JavaScript semantics the rules crates share, in one place: how JS prints a number, rounds, trims, compares
//! and measures strings, sorts with a comparator, and reads a number as a 32-bit integer. `conformance/js.fixture.mjs`
//! records Node's answers and `tests/js.rs` holds every helper here to them.

use std::cmp::Ordering;

/// V8's `Math`, bit for bit (it lives in dfo-motor, whose motor tests pin it).
pub use dfo_motor::jsmath;
pub use dfo_motor::jsmath::{max, min};

/// JS `String(x)` for a number: the shortest digits that read back as `x`, in the exponent form below 1e-6 and from
/// 1e21 (`"1e+21"`, `"1.5e-7"`); -0 prints `"0"`.
pub fn num_str(x: f64) -> String {
    if x.is_nan() {
        return "NaN".into();
    }
    if x == 0.0 {
        return "0".into();
    }
    if x.is_infinite() {
        return if x > 0.0 { "Infinity" } else { "-Infinity" }.into();
    }
    let sign = if x < 0.0 { "-" } else { "" };
    let (digits, n) = shortest(x.abs());
    let k = digits.len() as i64;
    let body = if k <= n && n <= 21 {
        format!("{digits}{}", "0".repeat((n - k) as usize))
    } else if 0 < n && n <= 21 {
        format!("{}.{}", &digits[..n as usize], &digits[n as usize..])
    } else if -6 < n && n <= 0 {
        format!("0.{}{digits}", "0".repeat((-n) as usize))
    } else {
        let es = if n > 0 { format!("+{}", n - 1) } else { format!("{}", n - 1) };
        if k == 1 {
            format!("{digits}e{es}")
        } else {
            format!("{}.{}e{es}", &digits[..1], &digits[1..])
        }
    };
    format!("{sign}{body}")
}

/// The shortest digits that read back as `x` (finite, not negative) and the place of the point after the first
/// digit (the JS spec's `n`). Rust's `{:e}` finds them; where two such digit strings lie equally near `x`, Rust
/// takes the larger and JS the even one (Number::toString, step 5), so the tie is settled here.
fn shortest(x: f64) -> (String, i64) {
    let split = |e: &str| -> (String, i64) {
        let (m, exp) = e.split_once('e').unwrap_or((e, "0"));
        (m.chars().filter(|c| *c != '.').collect(), exp.parse::<i64>().unwrap_or(0) + 1)
    };
    let (digits, point) = split(&format!("{x:e}"));
    let k = digits.len();
    // An integer below 2^53 prints exactly, so no tie. Otherwise a tie needs the next digit to be 5: check that with
    // one digit more before the slow exact form.
    let exact_int = x.fract() == 0.0 && x < 9_007_199_254_740_992.0;
    let next_is_5 = || {
        let (more, at) = split(&format!("{x:.k$e}"));
        at == point && more.as_bytes().get(k) == Some(&b'5')
    };
    if !exact_int && digits.ends_with(['1', '3', '5', '7', '9']) && next_is_5() {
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

/// `Math.round(x)`: the nearest integer, a half toward +Infinity, and -0 for -0.5 ..= -0 (`Math.round(-0.4)` is -0).
pub fn round(x: f64) -> f64 {
    if !x.is_finite() || x == 0.0 {
        return x;
    }
    // x - floor(x) is exact, where x + 0.5 rounds up for the largest double below 0.5
    let f = x.floor();
    let r = if x - f >= 0.5 { f + 1.0 } else { f };
    if r == 0.0 && x < 0.0 {
        -0.0
    } else {
        r
    }
}

/// `xs.reduce((a, b) => a + b, 0)`: the sum folded from +0 in order. Rust's f64 `Sum` starts at -0, so an empty
/// list or a list of only -0 sums to -0 there and to 0 in JS.
pub fn sum(xs: impl IntoIterator<Item = f64>) -> f64 {
    xs.into_iter().fold(0.0, |a, b| a + b)
}

/// Whether `String.prototype.trim` and RegExp `\s` count `c` as space: the WhiteSpace and LineTerminator code points.
/// Rust's `char::is_whitespace` differs (it takes U+0085, and not U+FEFF).
pub fn is_space(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}'
    )
}

/// `s.trim()`.
pub fn trim(s: &str) -> &str {
    s.trim_matches(is_space)
}

/// `s.trimStart()`.
pub fn trim_start(s: &str) -> &str {
    s.trim_start_matches(is_space)
}

/// `s.trimEnd()`.
pub fn trim_end(s: &str) -> &str {
    s.trim_end_matches(is_space)
}

/// `s.length`: UTF-16 code units.
pub fn utf16_len(s: &str) -> usize {
    s.encode_utf16().count()
}

/// Two strings in JS's `<` and default `sort()` order: by UTF-16 code units (Rust's `str` order is by code point,
/// which differs past U+FFFF).
pub fn utf16_cmp(a: &str, b: &str) -> Ordering {
    a.encode_utf16().cmp(b.encode_utf16())
}

/// `Array.prototype.sort(cmp)` as V8 runs it (its TimSort, third_party/v8/builtins/array-sort.tq): stable, a
/// negative answer puts `a` first, and NaN reads as 0. Every comparison V8 makes is made here in the same order, so
/// even a comparator that is no total order (NaN keys, mixed rules) lands where V8 lands. It never panics, where
/// Rust's `sort_by` may on such a comparator.
pub fn sort_by<T>(v: &mut [T], mut cmp: impl FnMut(&T, &T) -> f64) {
    if v.len() < 2 {
        return;
    }
    let order = {
        let mut s = TimSort {
            work: (0..v.len()).collect(),
            runs: Vec::new(),
            min_gallop: MIN_GALLOP,
            cmp: |a: usize, b: usize| {
                let o = cmp(&v[a], &v[b]);
                if o.is_nan() {
                    0.0
                } else {
                    o
                }
            },
        };
        s.sort();
        s.work
    };
    apply_order(v, order);
}

const MIN_GALLOP: usize = 7;

/// The sort's state: `work` holds indices into the caller's slice, compared through `cmp`.
struct TimSort<F: FnMut(usize, usize) -> f64> {
    work: Vec<usize>,
    /// The pending runs as (base, length).
    runs: Vec<(usize, usize)>,
    min_gallop: usize,
    cmp: F,
}

impl<F: FnMut(usize, usize) -> f64> TimSort<F> {
    fn lt(&mut self, a: usize, b: usize) -> bool {
        (self.cmp)(a, b) < 0.0
    }

    fn sort(&mut self) {
        let mut remaining = self.work.len();
        let mut low = 0;
        let min_run = min_run_length(remaining);
        while remaining != 0 {
            let mut run = self.count_and_make_run(low, low + remaining);
            if run < min_run {
                let forced = min_run.min(remaining);
                self.binary_insertion_sort(low, low + run, low + forced);
                run = forced;
            }
            self.runs.push((low, run));
            self.merge_collapse();
            low += run;
            remaining -= run;
        }
        while self.runs.len() > 1 {
            let mut n = self.runs.len() - 2;
            if n > 0 && self.runs[n - 1].1 < self.runs[n + 1].1 {
                n -= 1;
            }
            self.merge_at(n);
        }
    }

    fn count_and_make_run(&mut self, low_arg: usize, high: usize) -> usize {
        let low = low_arg + 1;
        if low == high {
            return 1;
        }
        let mut run = 2;
        let descending = self.lt(self.work[low], self.work[low - 1]);
        let mut prev = self.work[low];
        for idx in low + 1..high {
            let cur = self.work[idx];
            let o = (self.cmp)(cur, prev);
            if (descending && o >= 0.0) || (!descending && o < 0.0) {
                break;
            }
            prev = cur;
            run += 1;
        }
        if descending {
            self.work[low_arg..low_arg + run].reverse();
        }
        run
    }

    fn binary_insertion_sort(&mut self, low: usize, start_arg: usize, high: usize) {
        let mut start = if low == start_arg { start_arg + 1 } else { start_arg };
        while start < high {
            let (mut left, mut right) = (low, start);
            let pivot = self.work[start];
            while left < right {
                let mid = left + ((right - left) >> 1);
                if self.lt(pivot, self.work[mid]) {
                    right = mid;
                } else {
                    left = mid + 1;
                }
            }
            self.work[left..=start].rotate_right(1);
            start += 1;
        }
    }

    fn invariant(&self, n: usize) -> bool {
        n < 2 || self.runs[n - 2].1 > self.runs[n - 1].1 + self.runs[n].1
    }

    fn merge_collapse(&mut self) {
        while self.runs.len() > 1 {
            let mut n = self.runs.len() - 2;
            if !self.invariant(n + 1) || !self.invariant(n) {
                if n > 0 && self.runs[n - 1].1 < self.runs[n + 1].1 {
                    n -= 1;
                }
                self.merge_at(n);
            } else if self.runs[n].1 <= self.runs[n + 1].1 {
                self.merge_at(n);
            } else {
                break;
            }
        }
    }

    fn merge_at(&mut self, i: usize) {
        let (mut base_a, mut len_a) = self.runs[i];
        let (base_b, mut len_b) = self.runs[i + 1];
        self.runs[i].1 = len_a + len_b;
        self.runs.remove(i + 1);
        let key = self.work[base_b];
        let k = gallop_right(&self.work, &mut self.cmp, key, base_a, len_a, 0);
        base_a += k;
        len_a -= k;
        if len_a == 0 {
            return;
        }
        let key = self.work[base_a + len_a - 1];
        len_b = gallop_left(&self.work, &mut self.cmp, key, base_b, len_b, len_b - 1);
        if len_b == 0 {
            return;
        }
        if len_a <= len_b {
            self.merge_low(base_a, len_a, base_b, len_b);
        } else {
            self.merge_high(base_a, len_a, base_b, len_b);
        }
    }

    fn merge_low(&mut self, base_a: usize, mut len_a: usize, base_b: usize, mut len_b: usize) {
        let temp: Vec<usize> = self.work[base_a..base_a + len_a].to_vec();
        let (mut dest, mut ct, mut cb) = (base_a, 0usize, base_b);
        self.work[dest] = self.work[cb];
        dest += 1;
        cb += 1;
        // true: Succeed; false: CopyB
        let succeed = 'merge: {
            len_b -= 1;
            if len_b == 0 {
                break 'merge true;
            }
            if len_a == 1 {
                break 'merge false;
            }
            let mut min_gallop = self.min_gallop;
            loop {
                let (mut wins_a, mut wins_b) = (0usize, 0usize);
                loop {
                    if self.lt(self.work[cb], temp[ct]) {
                        self.work[dest] = self.work[cb];
                        dest += 1;
                        cb += 1;
                        wins_b += 1;
                        len_b -= 1;
                        wins_a = 0;
                        if len_b == 0 {
                            break 'merge true;
                        }
                        if wins_b >= min_gallop {
                            break;
                        }
                    } else {
                        self.work[dest] = temp[ct];
                        dest += 1;
                        ct += 1;
                        wins_a += 1;
                        len_a -= 1;
                        wins_b = 0;
                        if len_a == 1 {
                            break 'merge false;
                        }
                        if wins_a >= min_gallop {
                            break;
                        }
                    }
                }
                min_gallop += 1;
                let mut first = true;
                while wins_a >= MIN_GALLOP || wins_b >= MIN_GALLOP || first {
                    first = false;
                    min_gallop = min_gallop.saturating_sub(1).max(1);
                    self.min_gallop = min_gallop;
                    wins_a = gallop_right(&temp, &mut self.cmp, self.work[cb], ct, len_a, 0);
                    if wins_a > 0 {
                        self.work[dest..dest + wins_a].copy_from_slice(&temp[ct..ct + wins_a]);
                        dest += wins_a;
                        ct += wins_a;
                        len_a -= wins_a;
                        if len_a == 1 {
                            break 'merge false;
                        }
                        // impossible for a consistent comparator, but this one may not be
                        if len_a == 0 {
                            break 'merge true;
                        }
                    }
                    self.work[dest] = self.work[cb];
                    dest += 1;
                    cb += 1;
                    len_b -= 1;
                    if len_b == 0 {
                        break 'merge true;
                    }
                    wins_b = gallop_left(&self.work, &mut self.cmp, temp[ct], cb, len_b, 0);
                    if wins_b > 0 {
                        self.work.copy_within(cb..cb + wins_b, dest);
                        dest += wins_b;
                        cb += wins_b;
                        len_b -= wins_b;
                        if len_b == 0 {
                            break 'merge true;
                        }
                    }
                    self.work[dest] = temp[ct];
                    dest += 1;
                    ct += 1;
                    len_a -= 1;
                    if len_a == 1 {
                        break 'merge false;
                    }
                }
                min_gallop += 1;
                self.min_gallop = min_gallop;
            }
        };
        if succeed {
            if len_a > 0 {
                self.work[dest..dest + len_a].copy_from_slice(&temp[ct..ct + len_a]);
            }
        } else {
            // the last of run A belongs at the end of the merge
            self.work.copy_within(cb..cb + len_b, dest);
            self.work[dest + len_b] = temp[ct];
        }
    }

    fn merge_high(&mut self, base_a: usize, mut len_a: usize, base_b: usize, mut len_b: usize) {
        let temp: Vec<usize> = self.work[base_b..base_b + len_b].to_vec();
        // cursors as isize: V8 lets them step one below a run's start
        let mut dest = (base_b + len_b - 1) as isize;
        let mut ct = len_b as isize - 1;
        let mut ca = (base_a + len_a - 1) as isize;
        let w = |i: isize| i as usize;
        self.work[w(dest)] = self.work[w(ca)];
        dest -= 1;
        ca -= 1;
        // true: Succeed; false: CopyA
        let succeed = 'merge: {
            len_a -= 1;
            if len_a == 0 {
                break 'merge true;
            }
            if len_b == 1 {
                break 'merge false;
            }
            let mut min_gallop = self.min_gallop;
            loop {
                let (mut wins_a, mut wins_b) = (0usize, 0usize);
                loop {
                    if self.lt(temp[w(ct)], self.work[w(ca)]) {
                        self.work[w(dest)] = self.work[w(ca)];
                        dest -= 1;
                        ca -= 1;
                        wins_a += 1;
                        len_a -= 1;
                        wins_b = 0;
                        if len_a == 0 {
                            break 'merge true;
                        }
                        if wins_a >= min_gallop {
                            break;
                        }
                    } else {
                        self.work[w(dest)] = temp[w(ct)];
                        dest -= 1;
                        ct -= 1;
                        wins_b += 1;
                        len_b -= 1;
                        wins_a = 0;
                        if len_b == 1 {
                            break 'merge false;
                        }
                        if wins_b >= min_gallop {
                            break;
                        }
                    }
                }
                min_gallop += 1;
                let mut first = true;
                while wins_a >= MIN_GALLOP || wins_b >= MIN_GALLOP || first {
                    first = false;
                    min_gallop = min_gallop.saturating_sub(1).max(1);
                    self.min_gallop = min_gallop;
                    let k = gallop_right(&self.work, &mut self.cmp, temp[w(ct)], base_a, len_a, len_a - 1);
                    wins_a = len_a - k;
                    if wins_a > 0 {
                        dest -= wins_a as isize;
                        ca -= wins_a as isize;
                        self.work.copy_within(w(ca + 1)..w(ca + 1) + wins_a, w(dest + 1));
                        len_a -= wins_a;
                        if len_a == 0 {
                            break 'merge true;
                        }
                    }
                    self.work[w(dest)] = temp[w(ct)];
                    dest -= 1;
                    ct -= 1;
                    len_b -= 1;
                    if len_b == 1 {
                        break 'merge false;
                    }
                    let k = gallop_left(&temp, &mut self.cmp, self.work[w(ca)], 0, len_b, len_b - 1);
                    wins_b = len_b - k;
                    if wins_b > 0 {
                        dest -= wins_b as isize;
                        ct -= wins_b as isize;
                        self.work[w(dest + 1)..w(dest + 1) + wins_b]
                            .copy_from_slice(&temp[w(ct + 1)..w(ct + 1) + wins_b]);
                        len_b -= wins_b;
                        if len_b == 1 {
                            break 'merge false;
                        }
                        // impossible for a consistent comparator, but this one may not be
                        if len_b == 0 {
                            break 'merge true;
                        }
                    }
                    self.work[w(dest)] = self.work[w(ca)];
                    dest -= 1;
                    ca -= 1;
                    len_a -= 1;
                    if len_a == 0 {
                        break 'merge true;
                    }
                }
                min_gallop += 1;
                self.min_gallop = min_gallop;
            }
        };
        if succeed {
            if len_b > 0 {
                let to = w(dest - (len_b as isize - 1));
                self.work[to..to + len_b].copy_from_slice(&temp[..len_b]);
            }
        } else {
            // the first of run B belongs at the front of the merge
            dest -= len_a as isize;
            ca -= len_a as isize;
            self.work.copy_within(w(ca + 1)..w(ca + 1) + len_a, w(dest + 1));
            self.work[w(dest)] = temp[w(ct)];
        }
    }
}

/// TimSort's minimum run: `n` below 64, else between 32 and 64 so `n / run` is a power of two or just under.
fn min_run_length(mut n: usize) -> usize {
    let mut r = 0;
    while n >= 64 {
        r |= n & 1;
        n >>= 1;
    }
    n + r
}

/// Where `key` goes in the sorted `a[base..base + len]`, left of any equal (V8's `GallopLeft`), searched out from
/// `hint`.
fn gallop_left(
    a: &[usize],
    cmp: &mut impl FnMut(usize, usize) -> f64,
    key: usize,
    base: usize,
    len: usize,
    hint: usize,
) -> usize {
    let (mut last, mut ofs) = (0usize, 1usize);
    if cmp(a[base + hint], key) < 0.0 {
        let max = len - hint;
        while ofs < max {
            if cmp(a[base + hint + ofs], key) >= 0.0 {
                break;
            }
            last = ofs;
            ofs = (ofs << 1) + 1;
        }
        ofs = ofs.min(max);
        last += hint;
        ofs += hint;
    } else {
        let max = hint + 1;
        while ofs < max {
            if cmp(a[base + hint - ofs], key) < 0.0 {
                break;
            }
            last = ofs;
            ofs = (ofs << 1) + 1;
        }
        ofs = ofs.min(max);
        (last, ofs) = ((hint as isize - ofs as isize) as usize, hint - last);
    }
    // `last` may be -1 here (wrapped); the +1 brings it back
    last = last.wrapping_add(1);
    while last < ofs {
        let m = last + ((ofs - last) >> 1);
        if cmp(a[base + m], key) < 0.0 {
            last = m + 1;
        } else {
            ofs = m;
        }
    }
    ofs
}

/// Where `key` goes in the sorted `a[base..base + len]`, right of any equal (V8's `GallopRight`), searched out from
/// `hint`.
fn gallop_right(
    a: &[usize],
    cmp: &mut impl FnMut(usize, usize) -> f64,
    key: usize,
    base: usize,
    len: usize,
    hint: usize,
) -> usize {
    let (mut last, mut ofs) = (0usize, 1usize);
    if cmp(key, a[base + hint]) < 0.0 {
        let max = hint + 1;
        while ofs < max {
            if cmp(key, a[base + hint - ofs]) >= 0.0 {
                break;
            }
            last = ofs;
            ofs = (ofs << 1) + 1;
        }
        ofs = ofs.min(max);
        (last, ofs) = ((hint as isize - ofs as isize) as usize, hint - last);
    } else {
        let max = len - hint;
        while ofs < max {
            if cmp(key, a[base + hint + ofs]) < 0.0 {
                break;
            }
            last = ofs;
            ofs = (ofs << 1) + 1;
        }
        ofs = ofs.min(max);
        last += hint;
        ofs += hint;
    }
    last = last.wrapping_add(1);
    while last < ofs {
        let m = last + ((ofs - last) >> 1);
        if cmp(key, a[base + m]) < 0.0 {
            ofs = m;
        } else {
            last = m + 1;
        }
    }
    ofs
}

/// Puts `v` in the order `idx` names (`idx[k]` is the old place of the new `k`th), by following its cycles.
fn apply_order<T>(v: &mut [T], mut idx: Vec<usize>) {
    for start in 0..idx.len() {
        let mut cur = start;
        while idx[cur] != start {
            let next = idx[cur];
            v.swap(cur, next);
            idx[cur] = cur;
            cur = next;
        }
        idx[cur] = cur;
    }
}

/// `ToInt32(x)` (`x | 0`): NaN and the infinities are 0, everything else truncated and wrapped modulo 2^32.
pub fn to_int32(x: f64) -> i32 {
    to_uint32(x) as i32
}

/// `ToUint32(x)` (`x >>> 0`).
pub fn to_uint32(x: f64) -> u32 {
    if !x.is_finite() {
        return 0;
    }
    x.trunc().rem_euclid(4_294_967_296.0) as u32
}

/// `Math.imul(a, b)`.
pub fn imul(a: f64, b: f64) -> i32 {
    to_int32(a).wrapping_mul(to_int32(b))
}

/// src/world/blockHash.js `hash32(...ns)`: an FNV-1a-style mix of whole numbers (each read `>>> 0`) to an unsigned
/// 32-bit.
pub fn hash32(ns: &[f64]) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for &n in ns {
        h ^= to_uint32(n);
        h = h.wrapping_mul(0x0100_0193);
        h ^= h >> 15;
        h = h.wrapping_mul(0x2c1b_3c6d);
        h ^= h >> 12;
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sort_survives_a_bad_comparator() {
        let mut v: Vec<f64> = (0..100).map(|i| ((i * 37) % 11) as f64).collect();
        sort_by(&mut v, |_, _| f64::NAN);
        assert_eq!(v[0], 0.0); // NaN is 0: nothing moves
        let mut w = v.clone();
        let mut flip = false;
        sort_by(&mut w, |_, _| {
            flip = !flip;
            if flip {
                1.0
            } else {
                -1.0
            }
        });
        w.sort_by(f64::total_cmp);
        let mut v2 = v.clone();
        v2.sort_by(f64::total_cmp);
        assert_eq!(w, v2); // a permutation, nothing lost
    }

    #[test]
    fn sort_is_stable() {
        let mut v: Vec<(i32, i32)> = (0..50).map(|i| (i % 3, i)).collect();
        sort_by(&mut v, |a, b| f64::from(a.0 - b.0));
        assert!(v.windows(2).all(|w| w[0].0 < w[1].0 || (w[0].0 == w[1].0 && w[0].1 < w[1].1)));
    }
}
