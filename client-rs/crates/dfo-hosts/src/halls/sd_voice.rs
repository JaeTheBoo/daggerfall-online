//! src/scenes/superDungeon/sdVoice.js: the Hour's voice, every line said over the middle of the screen, paced. A line
//! stands for its length and is never replaced inside it by a line no more urgent; a line said while another stands
//! waits its turn by rank (the fight's turns, then the floor's notes, then the readouts), a more urgent one cuts it and
//! the cut line goes back to be read whole. A line of a thread (`key`) takes the place of its thread's line. Under a
//! window nothing is written and the turns' and notes' waits stand still.
//!
//! Pure: the clock is handed in and the lines to show come back.

/// The ranks, the most urgent first.
pub const TURN: usize = 0;
pub const NOTE: usize = 1;
pub const READOUT: usize = 2;
/// How long a line may wait for the screen before it is let go (ms), by rank.
pub const SD_VOICE_WAIT_MS: [f64; 3] = [8000.0, 8000.0, 5000.0];
/// A line cut with less than this left of its time was read (ms); one cut sooner goes back.
pub const SD_VOICE_READ_MS: f64 = 1000.0;
/// src/scenes/gate/gateCourt.js COURT_READ_S and COURT_READ_WPS: a line stands its words at this pace, within these seconds.
pub const COURT_READ_S: [f64; 2] = [1.5, 6.0];
pub const COURT_READ_WPS: f64 = 3.5;

/// src/scenes/gate/gateCourt.js courtSaySeconds: how long a line stands.
pub fn court_say_seconds(text: &str) -> f64 {
    let words = text.split_whitespace().count() as f64;
    COURT_READ_S[0].max(COURT_READ_S[1].min(words / COURT_READ_WPS))
}

/// A line to show on the mid-screen label for `seconds`.
#[derive(Clone, Debug, PartialEq)]
pub struct Show {
    pub text: String,
    pub seconds: f64,
}

#[derive(Clone, Debug)]
struct Line {
    text: String,
    rank: usize,
    at: f64,
    until: f64,
    key: Option<String>,
}

/// The voice: the line standing and the lines waiting.
#[derive(Default)]
pub struct SdVoice {
    standing: Option<Line>,
    waiting: Vec<Line>,
    covered_at: Option<f64>,
    shown: Vec<Show>,
}

impl SdVoice {
    fn put(&mut self, text: String, rank: usize, t: f64, key: Option<String>) {
        let s = court_say_seconds(&text);
        self.shown.push(Show { text: text.clone(), seconds: s });
        self.standing = Some(Line { text, rank, at: t, until: t + s * 1000.0, key });
    }
    fn back(&mut self, w: Line, t: f64) {
        if w.until - t < SD_VOICE_READ_MS || self.waiting.iter().any(|x| x.text == w.text) {
            return;
        }
        let i = self.waiting.iter().take_while(|x| x.rank < w.rank).count();
        self.waiting.insert(i, Line { at: t, ..w });
    }
    fn pump(&mut self, t: f64, covered: bool) {
        if covered {
            self.covered_at.get_or_insert(t);
            return;
        }
        if let Some(c) = self.covered_at.take() {
            if let Some(s) = &mut self.standing {
                s.until += t - c;
            }
            for w in &mut self.waiting {
                if w.rank != READOUT {
                    w.at += t - c.max(w.at);
                }
            }
            if self.standing.as_ref().is_some_and(|s| self.waiting.first().is_some_and(|w| w.rank < s.rank)) {
                let s = self.standing.take().expect("standing");
                self.back(s, t);
            }
        }
        if self.standing.as_ref().is_some_and(|s| t < s.until) {
            return;
        }
        self.standing = None;
        while !self.waiting.is_empty() {
            let w = self.waiting.remove(0);
            if t - w.at <= SD_VOICE_WAIT_MS[w.rank] {
                self.put(w.text, w.rank, t, w.key);
                return;
            }
        }
    }

    /// A line said at `t`: at once if nothing stands (or what stands is less urgent, or its own thread's), else in its
    /// turn. `key` its thread, if it has one; `covered` whether a window is up over the label.
    pub fn say(&mut self, text: &str, rank: usize, key: Option<&str>, t: f64, covered: bool) {
        if text.is_empty() {
            return;
        }
        let r = if rank < SD_VOICE_WAIT_MS.len() { rank } else { TURN };
        let k = key.filter(|k| !k.is_empty()).map(str::to_owned);
        self.pump(t, covered);
        let cuts = match &self.standing {
            None => true,
            Some(s) => r < s.rank || (k.is_some() && s.key == k),
        };
        if self.covered_at.is_none() && cuts {
            if k.is_some() {
                self.waiting.retain(|w| w.key != k);
            }
            if let Some(s) = self.standing.clone() {
                if r < s.rank && (k.is_none() || s.key != k) {
                    self.back(s, t);
                }
            }
            self.put(text.into(), r, t, k);
            return;
        }
        if k.is_some() {
            if let Some(j) = self.waiting.iter().position(|w| w.key == k) {
                if self.waiting[j].rank == r {
                    self.waiting[j] = Line { text: text.into(), rank: r, at: t, until: 0.0, key: k };
                    return;
                }
                self.waiting.remove(j);
            }
        }
        if self.waiting.iter().any(|w| w.text == text) {
            return;
        }
        let i = self.waiting.len() - self.waiting.iter().rev().take_while(|w| w.rank > r).count();
        self.waiting.insert(i, Line { text: text.into(), rank: r, at: t, until: 0.0, key: k });
    }
    /// One frame: the next line waiting, once the one standing has stood its time.
    pub fn frame(&mut self, t: f64, covered: bool) {
        self.pump(t, covered);
    }
    /// The lines to show since the last call, in order (the label shows the last).
    pub fn take_shown(&mut self) -> Vec<Show> {
        std::mem::take(&mut self.shown)
    }
    /// Nothing more to say: what waits is let go; what stands, stands.
    pub fn clear(&mut self) {
        self.waiting.clear();
    }
    /// The Hour left: its readouts and notes are let go; its turns still come in their order.
    pub fn leave(&mut self) {
        self.waiting.retain(|w| w.rank == TURN);
    }
    /// What waits, in order.
    pub fn waiting(&self) -> Vec<&str> {
        self.waiting.iter().map(|w| w.text.as_str()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A script pinned from a Node run of src/scenes/superDungeon/sdVoice.js (testdata/sd_voice.mjs): every show and the queue after each step.
    #[test]
    fn matches_the_js() {
        let steps: serde_json::Value = serde_json::from_str(include_str!("testdata/sd_voice.json")).unwrap();
        let mut v = SdVoice::default();
        for s in steps.as_array().unwrap() {
            let t = s["t"].as_f64().unwrap();
            let covered = s["covered"].as_bool().unwrap();
            match s["op"].as_str().unwrap() {
                "say" => v.say(
                    s["text"].as_str().unwrap(),
                    s["rank"].as_u64().unwrap() as usize,
                    s["key"].as_str(),
                    t,
                    covered,
                ),
                "frame" => v.frame(t, covered),
                "leave" => v.leave(),
                _ => v.clear(),
            }
            let shown: Vec<String> = v.take_shown().iter().map(|x| format!("{}|{}", x.text, x.seconds)).collect();
            let want: Vec<String> = s["shown"].as_array().unwrap().iter().map(|x| x.as_str().unwrap().into()).collect();
            assert_eq!(shown, want, "t {t}");
            let wait: Vec<&str> = s["waiting"].as_array().unwrap().iter().map(|x| x.as_str().unwrap()).collect();
            assert_eq!(v.waiting(), wait, "t {t}");
        }
        assert!((court_say_seconds("one two three four five six seven eight nine ten") - 10.0 / 3.5).abs() < 1e-12);
    }
}
