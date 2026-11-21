//! The town talk's own rows online (src/scenes/townTalk.js openTalkWindow, showGreeting, openCategories, pagedList,
//! answerWhereIs, toneOption): "Where is..." and the tone laid on the talk a person opens, the town's building
//! directory's groups and buildings paged on it, and a building picked answered here by dfo_rulestalk. A Living
//! World resident's legacy rows stay the last options and go to the legacy host with the tone's taste and ctx.

use dfo_intent::{Intent, Talk, UiAsk};
use dfo_rulestalk::{answer_pick, legacy_ctx, question_text, Building, Category, Pick, Reply, TalkText, TownTalk};
use dfo_society::talk::{reaction_tier_012, ReactionAsk};
use dfo_society::talk_session::{expand_answer_record, honorific_of, race_display_name, AnswerValues};

use super::legacy::SCREEN;

/// townTalk.js pagedList's `per`: eight rows a page.
const PER_PAGE: usize = 8;
/// townTalk.js showGreeting's W row; showAnswer's.
pub const WHERE_IS: &str = "W - where is...";
pub const ASK_ANOTHER: &str = "W - ask another";
/// townTalk.js pagedList's N row.
pub const MORE: &str = "N - more";
/// The way back to the first rows (the JS window's Esc goes; the talk's Goodbye does that here).
pub const BACK: &str = "Back";
/// TalkManager's 'talk' seed salt (livingTown.js `_talkSeed`: lwSeed(textSeed(res.id), 0x74616c6b)).
const TALK_SALT: f64 = 0x7461_6c6b as u32 as f64;

/// Where the talk stands.
#[derive(Clone, Debug, Default, PartialEq)]
enum Stage {
    #[default]
    Closed,
    /// The first rows, or an answer's (`asked`).
    Root {
        asked: bool,
    },
    Categories {
        page: usize,
    },
    Buildings {
        cat: usize,
        page: usize,
    },
}

/// What the talk reads of the person, the player and the town, filled by the online world each tick.
#[derive(Clone, Debug, Default)]
pub struct TalkCtx {
    pub directory: Vec<Building>,
    pub town_name: String,
    pub player_pos: [f64; 3],
    pub personality: f64,
    pub etiquette: f64,
    pub streetwise: f64,
    pub player_name: String,
    pub female: bool,
    pub race: String,
    /// The resident's regard of the player today (None: not a resident, or no record on the client).
    pub regard: Option<f64>,
    /// The person's own seed (townTalk.js `_talkSeed`).
    pub npc_seed: u32,
    pub npc_name: String,
}

/// The person's seed: a resident's own (livingTown.js `p._talkSeed`), else one off the room's person.
// shortcut: a room's FLD person has no `_talkSeed` on the client; the seed is drawn from their faction, building and
// quality. Use the person's record's seed once the room's people carry it.
pub fn npc_seed(resident_id: Option<&str>, faction: i64, building_type: i64, quality: f64) -> u32 {
    use dfo_society::lw_seed::{lw_seed, text_seed};
    match resident_id {
        Some(id) => lw_seed(&[f64::from(text_seed(id)), TALK_SALT]) & 0x7fff_ffff,
        None => lw_seed(&[faction as f64, building_type as f64, quality]) & 0x7fff_ffff,
    }
}

/// TEXT.RSC's records and the rolls the talk reads (townTalk.js randomVariant, expandAnswerRecord, rolls).
pub struct HostText<'a> {
    pub rsc: Option<&'a dfo_assets::text_rsc::TextRsc<'a>>,
    pub rng: &'a mut u64,
    pub values: AnswerValues,
    pub found: Vec<u32>,
}

impl HostText<'_> {
    fn next(&mut self) -> f64 {
        // xorshift64*: the page's Math.random
        let mut x = *self.rng;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        *self.rng = x;
        (x.wrapping_mul(0x2545_f491_4f6c_dd1d) >> 11) as f64 / (1u64 << 53) as f64
    }
}

impl TalkText for HostText<'_> {
    fn variant(&mut self, id: i64, fallback: &str) -> String {
        let vs = self.rsc.and_then(|t| t.plain_text(id as u32)).unwrap_or_default();
        if vs.is_empty() {
            return fallback.into();
        }
        let i = ((self.next() * vs.len() as f64) as usize).min(vs.len() - 1);
        vs[i].split_whitespace().collect::<Vec<_>>().join(" ")
    }
    /// townTalk.js answerText's `expandAnswerRecord(raw, {...})` (talk_session expand_answer_record).
    // shortcut: no name bank (%fn/%mn read their own text) and no oath (%oth empty); feed the region's name bank and
    // the race's oath records once the client holds them.
    fn expand(&mut self, raw: &str) -> String {
        expand_answer_record(raw, &self.values, None, None, None)
    }
    fn roll(&mut self) -> f64 {
        self.next()
    }
    fn discover(&mut self, b: &Building) {
        self.found.push(b.building_key);
    }
}

/// The talk's own rows and where it stands.
#[derive(Default)]
pub struct TownTalkHost {
    stage: Stage,
    /// The talk as last laid; another one in its place is a new conversation.
    laid: Option<Talk>,
    greeting: Vec<String>,
    /// The resident's legacy rows (topic, label), laid last.
    legacy: Vec<(String, String)>,
    cats: Vec<Category>,
    /// talk_session's tone cache (`toneReactionForTalkSession`) for this conversation.
    tone_session: [f64; 3],
    rng: u64,
    /// The buildings a `%hnt` marked on the map, for the discovery book.
    pub discovered: Vec<u32>,
}

fn page<T>(items: &[T], page: usize) -> (&[T], bool) {
    let s = (page * PER_PAGE).min(items.len());
    let e = (s + PER_PAGE).min(items.len());
    (&items[s..e], e < items.len())
}

impl TownTalkHost {
    fn lay_root(&self, tt: &TownTalk, t: &mut Talk, asked: bool) {
        let first = if asked { ASK_ANOTHER } else { WHERE_IS };
        let mut options = Vec::new();
        if !self.cats.is_empty() {
            options.push(first.to_string());
        }
        options.push(tt.tone_label());
        options.extend(self.legacy.iter().map(|(_, l)| l.clone()));
        t.options = options;
        t.topics = self.legacy.iter().map(|(k, _)| k.clone()).collect();
    }

    fn lay_list(&self, t: &mut Talk) {
        let (labels, more): (Vec<String>, bool) = match &self.stage {
            Stage::Categories { page: p } => {
                let (s, m) = page(&self.cats, *p);
                (s.iter().map(|c| c.label.clone()).collect(), m)
            }
            Stage::Buildings { cat, page: p } => {
                let (s, m) = page(&self.cats[*cat].buildings, *p);
                (s.iter().map(|b| b.name.clone()).collect(), m)
            }
            _ => return,
        };
        t.options = labels.into_iter().enumerate().map(|(i, l)| format!("{} - {l}", i + 1)).collect();
        if more {
            t.options.push(MORE.into());
        }
        t.options.push(BACK.into());
        t.topics.clear();
    }

    /// A new talk: the tone's gate and count reset (townTalk.js openTalkWindow), its legacy rows kept, the
    /// directory's groups read (`directoryByCategory`), the first rows laid.
    fn open(&mut self, tt: &mut TownTalk, t: &mut Talk, ctx: &TalkCtx, seed: u64) {
        tt.open();
        self.tone_session = [0.0; 3];
        if self.rng == 0 {
            self.rng = seed | 1;
        }
        self.greeting = t.lines.clone();
        let first = t.options.len().saturating_sub(t.topics.len());
        self.legacy = t.topics.iter().cloned().zip(t.options[first..].iter().cloned()).collect();
        self.cats = dfo_rulestalk::directory_by_category(&ctx.directory);
        self.stage = Stage::Root { asked: false };
        self.lay_root(tt, t, false);
    }

    /// townTalk.js `tierNow` over `computeTier(null, 0)`: reactionTier012 at the tone, a Commoner, the live
    /// Personality and the tone's skill.
    fn tier(&mut self, tt: &mut TownTalk, ctx: &TalkCtx, roll: f64) -> u8 {
        let session = &mut self.tone_session;
        tt.tier_now(|tone| {
            let skill_value = match tone {
                0 => ctx.etiquette,
                2 => ctx.streetwise,
                _ => 0.0,
            };
            let ask = ReactionAsk {
                personality: ctx.personality,
                npc_seed: ctx.npc_seed,
                social_group: 0,
                question_index: 0,
                tone_index: usize::from(tone),
                skill_value,
            };
            reaction_tier_012(ask, Some(session), roll).0
        })
    }

    /// The tick's presses: the talk's own rows answered and taken, a legacy row made its host's Topic press, the
    /// rest left. `rsc` is TEXT.RSC; `seed` the clock, for the first conversation's rolls.
    pub fn step(
        &mut self,
        intents: Vec<Intent>,
        tt: &mut TownTalk,
        talk: Option<&mut Talk>,
        ctx: &TalkCtx,
        rsc: Option<&dfo_assets::text_rsc::TextRsc>,
        seed: u64,
    ) -> Vec<Intent> {
        let Some(t) = talk else {
            (self.stage, self.laid) = (Stage::Closed, None);
            return intents;
        };
        if self.laid.as_ref() != Some(t) {
            self.open(tt, t, ctx, seed);
            self.laid = Some(t.clone());
        }
        let mut out = Vec::with_capacity(intents.len());
        for i in intents {
            let Intent::TalkPick(n) = i else {
                out.push(i);
                continue;
            };
            if let Some(press) = self.pick(n as usize, tt, t, ctx, rsc) {
                out.push(press);
            }
        }
        self.laid = Some(t.clone());
        out
    }

    /// One row picked: None when the talk answered it here.
    fn pick(
        &mut self,
        n: usize,
        tt: &mut TownTalk,
        t: &mut Talk,
        ctx: &TalkCtx,
        rsc: Option<&dfo_assets::text_rsc::TextRsc>,
    ) -> Option<Intent> {
        match self.stage.clone() {
            Stage::Closed => Some(Intent::TalkPick(n as u8)),
            Stage::Root { asked } => {
                let w = usize::from(!self.cats.is_empty());
                if n + 1 == w {
                    self.stage = Stage::Categories { page: 0 };
                    self.lay_list(t);
                } else if n == w {
                    // townTalk.js toneOption: T cycles Polite > Normal > Blunt and re-shows the window
                    tt.cycle_tone();
                    self.lay_root(tt, t, asked);
                } else if let Some((topic, _)) = self.legacy.get(n - w - 1).cloned() {
                    return Some(self.legacy_press(tt, t, ctx, &topic));
                }
                None
            }
            Stage::Categories { page: p } => {
                let (rows, more) = page(&self.cats, p);
                match n {
                    n if n < rows.len() => self.stage = Stage::Buildings { cat: p * PER_PAGE + n, page: 0 },
                    n if more && n == rows.len() => self.stage = Stage::Categories { page: p + 1 },
                    _ => {
                        self.stage = Stage::Root { asked: false };
                        self.lay_root(tt, t, false);
                        return None;
                    }
                }
                self.lay_list(t);
                None
            }
            Stage::Buildings { cat, page: p } => {
                let (rows, more) = page(&self.cats[cat].buildings, p);
                match n {
                    n if n < rows.len() => {
                        let b = rows[n].clone();
                        t.lines = self.answer(tt, ctx, rsc, &b);
                        self.stage = Stage::Root { asked: true };
                        self.lay_root(tt, t, true);
                        return None;
                    }
                    n if more && n == rows.len() => self.stage = Stage::Buildings { cat, page: p + 1 },
                    _ => self.stage = Stage::Categories { page: 0 },
                }
                self.lay_list(t);
                None
            }
        }
    }

    /// townTalk.js `question(row)` then `answer(row)` for a building: the player's question and the answer.
    fn answer(
        &mut self,
        tt: &mut TownTalk,
        ctx: &TalkCtx,
        rsc: Option<&dfo_assets::text_rsc::TextRsc>,
        b: &Building,
    ) -> Vec<String> {
        let values = AnswerValues {
            player_name: ctx.player_name.clone(),
            oath: String::new(),
            city_name: ctx.town_name.clone(),
            hint: String::new(),
            key: b.name.clone(),
            honorific: honorific_of(if ctx.female { "female" } else { "male" }).into(),
            race: race_display_name(Some(&ctx.race)),
        };
        let mut rng = self.rng;
        let mut x = HostText { rsc, rng: &mut rng, values, found: Vec::new() };
        let roll = x.next();
        let tier = self.tier(tt, ctx, roll);
        // getReactionToPlayer for the "friend"/"stranger" name: the regard where it is known, else the tier's sign
        let reaction = ctx.regard.unwrap_or(f64::from(tier));
        let q = question_text(tt, &mut x, reaction, &ctx.npc_name, b);
        let ctx_json = legacy_ctx(0.0, ctx.personality, ctx.etiquette, &ctx.town_name);
        let reply =
            answer_pick(tt, &mut x, Pick::WhereIs(b), ctx_json, ctx.player_pos, ctx.personality, ctx.npc_seed, tier);
        self.discovered.append(&mut x.found);
        self.rng = rng;
        let mut lines = vec![q];
        if let Reply::Lines(l) = reply {
            lines.extend(l);
        }
        lines
    }

    /// townTalk.js `answer(row)`'s legacy arm: the host's Topic press with the tone's taste and topicRows' ctx (the
    /// regard and the town where the client has them).
    fn legacy_press(&mut self, tt: &mut TownTalk, t: &Talk, ctx: &TalkCtx, topic: &str) -> Intent {
        let res = t.resident.clone().unwrap_or_default();
        let c = legacy_ctx(ctx.regard.unwrap_or(0.0), ctx.personality, ctx.etiquette, &ctx.town_name);
        let mut x = HostText { rsc: None, rng: &mut self.rng, values: AnswerValues::default(), found: Vec::new() };
        let r = answer_pick(tt, &mut x, Pick::Legacy(topic), c, ctx.player_pos, ctx.personality, ctx.npc_seed, 1);
        let Reply::Legacy { topic, taste, ctx } = r else { unreachable!("a legacy pick answers Legacy") };
        Intent::Ui(UiAsk {
            screen: SCREEN.into(),
            verb: "Topic".into(),
            args: vec![topic, res, taste.to_string(), ctx.to_string()],
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn b(name: &str, t: i64, key: u32, x: f64) -> Building {
        Building { name: name.into(), building_type: t, yard: None, building_key: key, position: [x, 0.0, 0.0] }
    }

    fn ctx(seed: u32) -> TalkCtx {
        let directory = (0..10).map(|i| b(&format!("Inn {i}"), 15, i + 1, 100.0 * f64::from(i))).collect::<Vec<_>>();
        let mut directory = directory;
        directory.push(b("Alchemy", 0, 99, -50.0));
        TalkCtx { directory, town_name: "Daggerfall".into(), personality: 50.0, npc_seed: seed, ..TalkCtx::default() }
    }

    fn talk() -> Talk {
        Talk {
            lines: vec!["Hail.".into()],
            options: vec!["Courtship".into()],
            resident: Some(r#"{"id":"r1"}"#.into()),
            topics: vec!["courtship".into()],
        }
    }

    #[test]
    fn where_is_tone_and_legacy_rows_are_laid() {
        let (mut h, mut tt, mut t) = (TownTalkHost::default(), TownTalk::default(), talk());
        let out = h.step(vec![], &mut tt, Some(&mut t), &ctx(1), None, 7);
        assert!(out.is_empty());
        assert_eq!(t.options, [WHERE_IS, "T - tone: Normal", "Courtship"]);
        assert_eq!(t.topics, ["courtship"]);
        h.step(vec![Intent::TalkPick(1)], &mut tt, Some(&mut t), &ctx(1), None, 7);
        assert_eq!((tt.tone, t.options[1].as_str()), (2, "T - tone: Blunt"));
    }

    #[test]
    fn a_legacy_row_is_the_topic_press_with_the_town() {
        let (mut h, mut tt, mut t) = (TownTalkHost::default(), TownTalk::default(), talk());
        let c = TalkCtx { regard: Some(12.0), ..ctx(1) };
        let out = h.step(vec![Intent::TalkPick(2)], &mut tt, Some(&mut t), &c, None, 7);
        let [Intent::Ui(a)] = &out[..] else { panic!("{out:?}") };
        assert_eq!((a.verb.as_str(), a.args[0].as_str(), a.args[2].as_str()), ("Topic", "courtship", "0"));
        assert!(a.args[3].contains("\"regard\":12.0") && a.args[3].contains("Daggerfall"), "{}", a.args[3]);
    }

    #[test]
    fn a_building_is_found_by_group_and_answered() {
        let (mut h, mut tt, mut t) = (TownTalkHost::default(), TownTalk::default(), talk());
        h.step(vec![Intent::TalkPick(0)], &mut tt, Some(&mut t), &ctx(1), None, 7);
        assert_eq!(t.options, ["1 - Alchemists", "2 - Taverns", BACK]);
        assert!(t.topics.is_empty());
        h.step(vec![Intent::TalkPick(1)], &mut tt, Some(&mut t), &ctx(1), None, 7);
        assert_eq!(t.options.len(), PER_PAGE + 2);
        assert_eq!((t.options[0].as_str(), t.options[8].as_str()), ("1 - Inn 0", MORE));
        h.step(vec![Intent::TalkPick(8)], &mut tt, Some(&mut t), &ctx(1), None, 7);
        assert_eq!(t.options, ["1 - Inn 8", "2 - Inn 9", BACK]);
        h.step(vec![Intent::TalkPick(1)], &mut tt, Some(&mut t), &ctx(1), None, 7);
        assert_eq!(t.lines.len(), 2, "{:?}", t.lines);
        assert!(t.lines[0].ends_with("Where can I find Inn 9?"), "{:?}", t.lines);
        assert_eq!((t.options[0].as_str(), tt.questions_asked), (ASK_ANOTHER, 1));
    }

    #[test]
    fn each_resident_answers_by_their_own_seed() {
        let ids: std::collections::HashSet<_> = (0..40u32)
            .map(|s| {
                let seed = npc_seed(Some(&format!("r{s}")), 0, -1, 0.0);
                dfo_society::talk::where_is_answer([0.0; 3], 5, [9.0, 0.0, 0.0], 50.0, seed, 0, None).text_id
            })
            .collect();
        assert!(ids.len() > 1, "{ids:?}");
        assert_ne!(npc_seed(Some("a"), 0, 0, 0.0), npc_seed(Some("b"), 0, 0, 0.0));
    }

    #[test]
    fn a_closed_talk_forgets_the_stage() {
        let (mut h, mut tt, mut t) = (TownTalkHost::default(), TownTalk::default(), talk());
        h.step(vec![Intent::TalkPick(0)], &mut tt, Some(&mut t), &ctx(1), None, 7);
        assert_eq!(h.step(vec![Intent::TalkPick(0)], &mut tt, None, &ctx(1), None, 7), [Intent::TalkPick(0)]);
        let mut t = talk();
        h.step(vec![], &mut tt, Some(&mut t), &ctx(1), None, 7);
        assert_eq!(t.options[0], WHERE_IS);
    }

    #[test]
    fn the_answer_macros_expand() {
        let mut rng = 3;
        let values = AnswerValues { city_name: "Wayrest".into(), ..AnswerValues::default() };
        let mut x = HostText { rsc: None, rng: &mut rng, values, found: Vec::new() };
        assert_eq!(x.expand("In %cn."), "In Wayrest.");
    }
}
