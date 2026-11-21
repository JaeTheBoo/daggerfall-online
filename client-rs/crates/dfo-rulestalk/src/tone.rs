//! The talk's tone and its gate (townTalk.js: `tone`, `toneOption`, `_toneTaste`, `tierNow`, the session reset).

use dfo_society::talk::tone_taste;

/// townTalk.js `TONE_NAMES`: DFU TalkToneToIndex.
pub const TONE_NAMES: [&str; 3] = ["Polite", "Normal", "Blunt"];

/// One conversation's state: the tone (0 Polite, 1 Normal, 2 Blunt), the tier gate and the questions asked.
#[derive(Clone, Debug, PartialEq)]
pub struct TownTalk {
    pub tone: u8,
    last_tone_index: i32,
    current_tier: u8,
    /// TalkManager.numQuestionsAsked (townTalk.js `_questionsAsked`).
    pub questions_asked: u32,
}

impl Default for TownTalk {
    fn default() -> Self {
        Self { tone: 1, last_tone_index: -1, current_tier: 1, questions_asked: 0 }
    }
}

impl TownTalk {
    /// townTalk.js openTalkWindow's reset: a new conversation keeps the tone and forgets the gate and the count.
    pub fn open(&mut self) {
        self.last_tone_index = -1;
        self.questions_asked = 0;
    }

    /// townTalk.js `toneOption`: the T button, Polite > Normal > Blunt.
    pub fn cycle_tone(&mut self) {
        self.tone = (self.tone + 1) % 3;
    }

    /// townTalk.js `toneOption` label.
    pub fn tone_label(&self) -> String {
        format!("T - tone: {}", TONE_NAMES[self.tone as usize])
    }

    /// townTalk.js `_toneTaste`: talkTopics.js toneTaste for the group spoken to (a mobile is a Commoner, 0).
    pub fn taste(&self, social_group: i64) -> i32 {
        tone_taste(i64::from(self.tone), social_group)
    }

    /// townTalk.js `tierNow`: the tier is computed once per tone change (`lastToneIndex`), else the cached one.
    pub fn tier_now(&mut self, compute: impl FnOnce(u8) -> u8) -> u8 {
        if self.last_tone_index != i32::from(self.tone) {
            self.current_tier = compute(self.tone);
            self.last_tone_index = i32::from(self.tone);
        }
        self.current_tier
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn taste_matches_the_js() {
        // node: for t in 0..3, g in 0..5: toneTaste(t, g)
        let js = [-1, 1, 1, 1, -1, 0, 0, 0, 0, 0, 1, 1, -1, -1, 1];
        let mut t = TownTalk::default();
        for tone in 0..3u8 {
            t.tone = tone;
            for g in 0..5 {
                assert_eq!(t.taste(g), js[tone as usize * 5 + g as usize], "tone {tone} group {g}");
            }
        }
    }

    #[test]
    fn tier_is_cached_until_the_tone_moves() {
        let mut t = TownTalk::default();
        assert_eq!(t.tier_now(|_| 2), 2);
        assert_eq!(t.tier_now(|_| 0), 2);
        t.cycle_tone();
        assert_eq!((t.tone, t.tone_label().as_str()), (2, "T - tone: Blunt"));
        assert_eq!(t.tier_now(|_| 0), 0);
        t.cycle_tone();
        assert_eq!(t.tone, 0);
    }
}
