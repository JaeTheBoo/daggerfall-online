//! The travel map's Find box: DFU's weighted edit distance, ported from `src/systems/editDistance.js`
//! (EditDistance.cs + DaggerfallDistance.cs) and `MatchesCutOff` from DaggerfallTravelMapWindow.cs.
//!
//! Strings are compared by `char`, where the JS compares UTF-16 units; the two agree on every place name MAPS.BSA
//! carries (Latin-1). The dictionary sorts ordinally, the JS's own recorded departure from C#'s culture sort.

/// `isSeparator`.
pub fn is_separator(c: char) -> bool {
    c == ' ' || c == '-' || c == '\''
}

/// `getNumberOfWords`: separators in `[start, stop)`.
pub fn number_of_words(s: &[char], start: usize, stop: usize) -> f64 {
    s[start..stop].iter().filter(|&&c| is_separator(c)).count() as f64
}

/// `getRelevance`.
pub fn relevance(distance: f64) -> f64 {
    (-0.1 * distance).exp()
}

/// A kept match, best first in [`DaggerfallDistance::find_best_matches`]'s answer.
#[derive(Debug, Clone, PartialEq)]
pub struct Match {
    pub text: String,
    pub relevance: f64,
}

#[derive(Debug, Clone)]
struct Kept {
    text: String,
    distance: f64,
    relevance: f64,
}

/// `compareMatches`: relevance ascending, then the reversed text compare.
fn compare(a: &Kept, b: &Kept) -> std::cmp::Ordering {
    use std::cmp::Ordering::*;
    if a.relevance < b.relevance {
        return Less;
    }
    if a.relevance > b.relevance {
        return Greater;
    }
    b.text.cmp(&a.text)
}

/// EditDistance.PriorityQueue: the C# min-heap, kept verbatim because ties dequeue in its own order.
#[derive(Default)]
struct Queue(Vec<Kept>);

impl Queue {
    fn enqueue(&mut self, item: Kept) {
        self.0.push(item);
        let mut child = self.0.len() - 1;
        while child > 0 {
            let parent = (child - 1) / 2;
            if compare(&self.0[child], &self.0[parent]).is_ge() {
                break;
            }
            self.0.swap(child, parent);
            child = parent;
        }
    }

    fn dequeue(&mut self) -> Kept {
        let last = self.0.len() - 1;
        self.0.swap(0, last);
        let front = self.0.pop().expect("dequeue on an empty queue");
        let last = self.0.len() as isize - 1;
        let mut parent = 0usize;
        loop {
            let mut left = parent * 2 + 1;
            if left as isize > last {
                break;
            }
            let right = left + 1;
            if right as isize <= last && compare(&self.0[right], &self.0[left]).is_lt() {
                left = right;
            }
            if compare(&self.0[parent], &self.0[left]).is_le() {
                break;
            }
            self.0.swap(parent, left);
            parent = left;
        }
        front
    }
}

/// `getDaggerfallDistance()`: the one cost configuration the game ships, over a dictionary of shown names.
#[derive(Debug, Clone, Default)]
pub struct DaggerfallDistance {
    /// (display, canonized), deduped by display and sorted ordinally.
    dictionary: Vec<(String, Vec<char>)>,
}

const PREFIX_WORDS_PADDING: f64 = 0.8;
const WORD_PREFIX_PADDING: f64 = 0.8;
const WORD_SUFFIX_PADDING: f64 = 0.4;
const SUFFIX_WORDS_PADDING: f64 = 0.4;

fn canonize(s: &str) -> Vec<char> {
    s.trim().to_lowercase().chars().collect()
}

fn insert_cost(c: char) -> f64 {
    if is_separator(c) {
        3.0
    } else {
        12.0
    }
}

fn replace_cost(a: char, b: char) -> f64 {
    if is_separator(a) && is_separator(b) {
        3.0
    } else {
        18.0
    }
}

fn seek_cost(s: &[char], stop: usize) -> f64 {
    if stop == 0 {
        return 0.0;
    }
    if is_separator(s[stop - 1]) {
        return PREFIX_WORDS_PADDING * number_of_words(s, 0, stop);
    }
    let mut begin = stop - 1;
    while begin > 0 && !is_separator(s[begin - 1]) {
        begin -= 1;
    }
    WORD_PREFIX_PADDING * (stop - begin) as f64 + PREFIX_WORDS_PADDING * number_of_words(s, 0, begin)
}

fn trim_cost(s: &[char], start: usize) -> f64 {
    let l = s.len();
    if start == l {
        return 0.0;
    }
    if is_separator(s[start]) {
        return SUFFIX_WORDS_PADDING * number_of_words(s, start, l);
    }
    let mut end = start + 1;
    while end < l && !is_separator(s[end]) {
        end += 1;
    }
    WORD_SUFFIX_PADDING * (end - start) as f64 + SUFFIX_WORDS_PADDING * number_of_words(s, end, l)
}

impl DaggerfallDistance {
    /// `setDictionary`.
    pub fn new<S: AsRef<str>>(names: &[S]) -> Self {
        let mut map = std::collections::BTreeMap::new();
        for n in names {
            map.insert(n.as_ref().to_string(), canonize(n.as_ref()));
        }
        DaggerfallDistance { dictionary: map.into_iter().collect() }
    }

    /// `getDistance(s1, s2, upperBound)`: infinity once no cell of a row is at or under the bound.
    pub fn distance(s1: &[char], s2: &[char], upper: f64) -> f64 {
        let l2 = s2.len();
        let mut row: Vec<f64> = (0..=l2).map(|j| seek_cost(s2, j)).collect();
        let mut future = vec![0.0; l2 + 1];
        for &c1 in s1 {
            let mut lesser = upper == f64::INFINITY;
            future[0] = row[0] + insert_cost(c1);
            lesser |= future[0] <= upper;
            for j in 0..l2 {
                future[j + 1] = if c1 == s2[j] {
                    row[j]
                } else {
                    (row[j + 1] + insert_cost(c1))
                        .min(future[j] + insert_cost(s2[j]))
                        .min(row[j] + replace_cost(c1, s2[j]))
                };
                lesser |= future[j + 1] <= upper;
            }
            if !lesser {
                return f64::INFINITY;
            }
            std::mem::swap(&mut row, &mut future);
        }
        (0..=l2).map(|j| row[j] + trim_cost(s2, j)).fold(f64::MAX, f64::min)
    }

    /// `findBestMatches(needle, ntop)`: best first.
    pub fn find_best_matches(&self, needle: &str, ntop: usize) -> Vec<Match> {
        if ntop == 0 {
            return Vec::new();
        }
        let n = canonize(needle);
        let mut kept = Queue::default();
        let mut worse = f64::INFINITY;
        for (display, canon) in &self.dictionary {
            let d = Self::distance(&n, canon, worse);
            if d < worse {
                kept.enqueue(Kept { text: display.clone(), distance: d, relevance: relevance(d) });
                if kept.0.len() > ntop {
                    kept.dequeue();
                    worse = kept.0[0].distance;
                }
            }
        }
        let mut out = Vec::with_capacity(kept.0.len());
        while !kept.0.is_empty() {
            let m = kept.dequeue();
            out.push(Match { text: m.text, relevance: m.relevance });
        }
        out.reverse();
        out
    }
}

/// `MatchesCutOff`: a perfect match keeps only perfect matches, else half the best relevance and up.
pub fn cutoff_threshold(best_relevance: f64) -> f64 {
    if best_relevance == 1.0 {
        1.0
    } else {
        best_relevance * 0.5
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_name_ranks_first_and_cuts_off_the_rest() {
        let d = DaggerfallDistance::new(&["Daggerfall", "Wayrest", "Sentinel", "Dagger Hall"]);
        let m = d.find_best_matches("daggerfall", 10);
        assert_eq!(m[0].text, "Daggerfall");
        assert_eq!(m[0].relevance, 1.0);
        assert_eq!(cutoff_threshold(m[0].relevance), 1.0);
        assert!(m[1..].iter().all(|x| x.relevance < 1.0));
    }
}
