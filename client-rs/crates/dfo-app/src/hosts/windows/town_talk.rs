//! The town talk's own rows online (src/scenes/townTalk.js openTalkWindow, showGreeting, openCategories, pagedList,
//! answerWhereIs, toneOption): "Where is..." and the tone laid on the talk a person opens, the town's building
//! directory's groups and buildings paged on it, and a building picked answered here by dfo_rulestalk. A Living
//! World resident's legacy rows stay the last options and go to the legacy host with the tone's taste and ctx.

use dfo_intent::{Intent, Talk, UiAsk};
use dfo_rulesd::systems::topic_tree::{question_type as qt, ListItem, INFO_FACTION_IDS};
use dfo_rulestalk::pipeline::{answer_in, question_of, work_list_item, NpcSession};
use dfo_rulestalk::quest_topics::QuestTopics;
use dfo_rulestalk::{answer_pick, legacy_ctx, question_text, Building, Category, Pick, Reply, TalkText, TownTalk};
use dfo_society::talk::{reaction_tier_012, ReactionAsk};
use dfo_society::talk_session::{expand_answer_record, honorific_of, race_display_name, AnswerValues};

use super::legacy::SCREEN;

/// townTalk.js pagedList's `per`: eight rows a page.
const PER_PAGE: usize = 8;
/// townTalk.js showGreeting's W row; showAnswer's.
pub const WHERE_IS: &str = "W - where is...";
pub const ASK_ANOTHER: &str = "W - ask another";
/// The talk window's other pages (townTalk.js openTalkWindow: tellMeAboutTopics, askWork, peopleTopics, thingsTopics).
pub const TELL_ME_ABOUT: &str = "A - tell me about...";
pub const WORK: &str = "K - any work?";
pub const PEOPLE: &str = "P - people...";
pub const THINGS: &str = "H - things...";
/// townTalk.js pagedList's N row.
pub const MORE: &str = "N - more";
/// The way back to the first rows (the JS window's Esc goes; the talk's Goodbye does that here).
pub const BACK: &str = "Back";
/// TalkManager's 'talk' seed salt (livingTown.js `_talkSeed`: lwSeed(textSeed(res.id), 0x74616c6b)).
const TALK_SALT: f64 = 1_952_541_803.0;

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
    /// A flat tree list (0 Tell me about, 1 People, 2 Things).
    Topics {
        list: usize,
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
    /// The region's name and index, for "Where am I?" and the name bank.
    pub region_name: String,
    pub region: i64,
    /// The people's name bank for `%fn`/`%mn` (getNameBankOfRegion, the province's past the Bay).
    pub name_bank: i64,
    /// The person's race key, for `%oth` (oathTextId).
    pub npc_race: String,
    /// The Tell me about organizations' captions, in INFO_FACTION_IDS order.
    pub orgs: Vec<String>,
    /// TalkManager.WorkAvailable: the town's questor pool is not empty (npcSession.js `workAvailable`).
    pub work_available: bool,
    /// The pool's questors as (name, building name), in the pool's order (npcSession.js `npcsWithWork`,
    /// getQuestorName, getQuestorLocation), and the one standing selected (`selectedNpcWorkKey`).
    pub questors: Vec<(String, String)>,
    pub questor: usize,
    /// The town's spoken rumors, expanded, each its weight (rumorMill.js getValidRumors, `_expandCommon`).
    pub news: Vec<(String, u32)>,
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
    /// The name draws' DFRandom stream, the bank and the region (talkMacros.js femaleName/maleName).
    pub names: dfo_items::dfrandom::DfRandom,
    pub bank: i64,
    pub region: i64,
    pub race: String,
    /// The standing questor's name and building (`%pqn`, `%pqp`), and the spoken rumors.
    pub questor: Option<(String, String)>,
    pub news: Vec<(String, u32)>,
}

impl HostText<'_> {
    /// townTalk.js `randomPooledText(id, '')`: one line of all the record's lines.
    fn pooled(&mut self, id: i64) -> String {
        let lines: Vec<String> = self
            .rsc
            .and_then(|t| t.plain_text(id as u32))
            .unwrap_or_default()
            .iter()
            .flat_map(|v| v.lines().map(str::trim).filter(|l| !l.is_empty()).map(String::from).collect::<Vec<_>>())
            .collect();
        if lines.is_empty() {
            return String::new();
        }
        let i = ((self.next() * lines.len() as f64) as usize).min(lines.len() - 1);
        lines[i].clone()
    }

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
    /// townTalk.js answerText's `expandAnswerRecord(raw, {...})`: `%oth` drawn only when the record carries it
    /// (randomPooledText(oathTextId(race))), `%fn`/`%mn` off the bank (MaleName's 3547 seed nudge).
    fn expand(&mut self, raw: &str) -> String {
        // talkMacros.js potentialQuestorName / potentialQuestorLocation
        let raw = match &self.questor {
            Some((n, l)) => raw.replace("%pqn", n).replace("%pqp", l),
            None => raw.to_string(),
        };
        let raw = raw.as_str();
        let mut v = self.values.clone();
        if raw.contains("%oth") {
            v.oath = self.pooled(dfo_society::talk_session::oath_text_id(&self.race));
        }
        let (bank, region) = (self.bank as f64, self.region as f64);
        let names = std::cell::RefCell::new(&mut self.names);
        let draw = |gender: f64| {
            let mut rng = names.borrow_mut();
            dfo_netrest::names::region::person_name(&mut rng, bank, gender, None, region, None)
        };
        let mut female = || draw(1.0);
        let mut male = || {
            names.borrow_mut().bump_seed(3547);
            let n = draw(0.0);
            names.borrow_mut().bump_seed(-3547);
            n
        };
        expand_answer_record(raw, &v, Some(&mut female), Some(&mut male), None)
    }
    fn roll(&mut self) -> f64 {
        self.next()
    }
    fn discover(&mut self, b: &Building) {
        self.found.push(b.building_key);
    }
    fn rumors(&mut self) -> Vec<(String, u32)> {
        self.news.clone()
    }
    fn mark_quest_building(&mut self, key: i64, _name: &str) {
        if let Ok(k) = u32::try_from(key) {
            self.found.push(k);
        }
    }
}

/// A [`HostText`] over the person and the town: the name stream seeded off the talk's rolls.
pub fn host_text<'a>(
    rsc: Option<&'a dfo_assets::text_rsc::TextRsc<'a>>,
    rng: &'a mut u64,
    values: AnswerValues,
    ctx: &TalkCtx,
) -> HostText<'a> {
    let names = dfo_items::dfrandom::DfRandom::new((*rng as u32) | 1);
    let race = if ctx.npc_race.is_empty() { "Breton".into() } else { ctx.npc_race.clone() };
    let questor = ctx.questors.get(ctx.questor).cloned();
    let news = ctx.news.clone();
    HostText {
        rsc,
        rng,
        values,
        found: Vec::new(),
        names,
        bank: ctx.name_bank,
        region: ctx.region,
        race,
        questor,
        news,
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
    /// The person's session (answerPipeline.js npcSession) and the three flat lists' items, knowledge cached.
    session: NpcSession,
    lists: [Vec<ListItem>; 3],
    /// The quest machine's topic tree and the game around it (answerPipeline.js `deps.tree`), set by the wiring.
    // shortcut: nothing sets it online yet (the quest machine's tree is not kept on this client); People and Things
    // stay empty and the quest hints answer the resolving error until a host hands it in.
    pub quest:
        Option<(dfo_rulesd::systems::topic_tree::TopicTree, Box<dyn dfo_rulesd::systems::topic_tree::TopicHost>)>,
    /// A Work answer's npcSession.setRandomQuestor: the pool index drawn (CLIENT-DECIDES: the JS draws it on the page
    /// too, unseeded), for the wiring to keep as the pool's selection.
    pub questor_drawn: Option<usize>,
}

/// topicTree.js assembleTopiclistTellMeAbout: "Any news?", "Where am I?", the quests' rows, the organizations.
fn tell_me_about(ctx: &TalkCtx, quest_rows: Vec<ListItem>) -> Vec<ListItem> {
    let mut out = vec![
        ListItem { question_type: qt::NEWS, caption: Some("Any news?".into()), ..ListItem::default() },
        ListItem { question_type: qt::WHERE_AM_I, caption: Some("Where am I?".into()), ..ListItem::default() },
    ];
    out.extend(quest_rows);
    out.extend(INFO_FACTION_IDS.iter().enumerate().filter_map(|(i, id)| {
        let caption = ctx.orgs.get(i).filter(|c| !c.is_empty())?.clone();
        Some(ListItem {
            question_type: qt::ORGANIZATION_INFO,
            faction_id: *id,
            caption: Some(caption),
            index: i as i32,
            ..ListItem::default()
        })
    }));
    out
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
        options.extend([TELL_ME_ABOUT, WORK, PEOPLE, THINGS].map(String::from));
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
            Stage::Topics { list, page: p } => {
                let (s, m) = page(&self.lists[*list], *p);
                (s.iter().map(|i| i.caption.clone().unwrap_or_default()).collect(), m)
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
        self.session = NpcSession::default();
        let [quest_rows, people, things] = match &self.quest {
            Some((tree, host)) => QuestTopics { tree, host: host.as_ref() }.lists(),
            None => Default::default(),
        };
        self.lists = [tell_me_about(ctx, quest_rows), people, things];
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
                } else if n == w + 2 {
                    let mut item = work_list_item();
                    t.lines = self.ask(tt, ctx, rsc, &mut item);
                    self.stage = Stage::Root { asked: true };
                    self.lay_root(tt, t, true);
                } else if n > w && n < w + 5 {
                    // Tell me about, People, Things: the tree's flat lists
                    self.stage = Stage::Topics { list: [0, 0, 0, 1, 2][n - w], page: 0 };
                    self.lay_list(t);
                } else if let Some((topic, _)) = self.legacy.get(n - w - 5).cloned() {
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
            Stage::Topics { list, page: p } => {
                let (rows, more) = page(&self.lists[list], p);
                match n {
                    n if n < rows.len() => {
                        let i = p * PER_PAGE + n;
                        let mut item = self.lists[list][i].clone();
                        t.lines = self.ask(tt, ctx, rsc, &mut item);
                        self.lists[list][i] = item;
                        self.stage = Stage::Root { asked: true };
                        self.lay_root(tt, t, true);
                        return None;
                    }
                    n if more && n == rows.len() => self.stage = Stage::Topics { list, page: p + 1 },
                    _ => {
                        self.stage = Stage::Root { asked: false };
                        self.lay_root(tt, t, false);
                        return None;
                    }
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
        let mut x = host_text(rsc, &mut rng, values, ctx);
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

    /// townTalk.js `question(row)` then `answer(row)` for a tree row or Work (`workQuestion`, `askWork`):
    /// the pipeline's question and answer.
    fn ask(
        &mut self,
        tt: &mut TownTalk,
        ctx: &TalkCtx,
        rsc: Option<&dfo_assets::text_rsc::TextRsc>,
        item: &mut ListItem,
    ) -> Vec<String> {
        let values = self.values(ctx, item.caption.as_deref().unwrap_or(""));
        let mut rng = self.rng;
        let mut x = host_text(rsc, &mut rng, values, ctx);
        let roll = x.next();
        let tier = self.tier(tt, ctx, roll);
        let reaction = ctx.regard.unwrap_or(f64::from(tier));
        let q = question_of(tt, &mut x, reaction, &ctx.npc_name, item);
        let here = (ctx.town_name.as_str(), ctx.region_name.as_str());
        let topics = self.quest.as_ref().map(|(tree, host)| QuestTopics { tree, host: host.as_ref() });
        let s = &mut self.session;
        let a = answer_in(tt, &mut x, item, s, tier, ctx.npc_seed, ctx.work_available, here, topics.as_ref());
        // npcSession.js setRandomQuestor: an empty pool leaves the selection
        if std::mem::take(&mut s.questor_draw) && !ctx.questors.is_empty() {
            let i = ((x.next() * ctx.questors.len() as f64) as usize).min(ctx.questors.len() - 1);
            self.questor_drawn = Some(i);
        }
        self.discovered.append(&mut x.found);
        self.rng = rng;
        vec![q, a]
    }

    fn values(&self, ctx: &TalkCtx, key: &str) -> AnswerValues {
        AnswerValues {
            player_name: ctx.player_name.clone(),
            oath: String::new(),
            city_name: ctx.town_name.clone(),
            hint: String::new(),
            key: key.into(),
            honorific: honorific_of(if ctx.female { "female" } else { "male" }).into(),
            race: race_display_name(Some(&ctx.race)),
        }
    }

    /// townTalk.js `answer(row)`'s legacy arm: the host's Topic press with the tone's taste and topicRows' ctx (the
    /// regard and the town where the client has them).
    fn legacy_press(&mut self, tt: &mut TownTalk, t: &Talk, ctx: &TalkCtx, topic: &str) -> Intent {
        let res = t.resident.clone().unwrap_or_default();
        let c = legacy_ctx(ctx.regard.unwrap_or(0.0), ctx.personality, ctx.etiquette, &ctx.town_name);
        let mut x = host_text(None, &mut self.rng, AnswerValues::default(), ctx);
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
        assert_eq!(t.options, [WHERE_IS, "T - tone: Normal", TELL_ME_ABOUT, WORK, PEOPLE, THINGS, "Courtship"]);
        assert_eq!(t.topics, ["courtship"]);
        h.step(vec![Intent::TalkPick(1)], &mut tt, Some(&mut t), &ctx(1), None, 7);
        assert_eq!((tt.tone, t.options[1].as_str()), (2, "T - tone: Blunt"));
    }

    #[test]
    fn a_legacy_row_is_the_topic_press_with_the_town() {
        let (mut h, mut tt, mut t) = (TownTalkHost::default(), TownTalk::default(), talk());
        let c = TalkCtx { regard: Some(12.0), ..ctx(1) };
        let out = h.step(vec![Intent::TalkPick(6)], &mut tt, Some(&mut t), &c, None, 7);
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
    fn work_and_tell_me_about_answer_through_the_pipeline() {
        let (mut h, mut tt, mut t) = (TownTalkHost::default(), TownTalk::default(), talk());
        let c = TalkCtx { orgs: vec!["The Mages Guild".into()], region_name: "Wayrest".into(), ..ctx(1) };
        h.step(vec![Intent::TalkPick(3)], &mut tt, Some(&mut t), &c, None, 7);
        assert_eq!((t.lines.len(), t.options[0].as_str(), tt.questions_asked), (2, ASK_ANOTHER, 1));
        h.step(vec![Intent::TalkPick(2)], &mut tt, Some(&mut t), &c, None, 7);
        assert_eq!(t.options, ["1 - Any news?", "2 - Where am I?", "3 - The Mages Guild", BACK]);
        h.step(vec![Intent::TalkPick(1)], &mut tt, Some(&mut t), &c, None, 7);
        assert_eq!(t.lines, ["Where am I?", "You are in Daggerfall in Wayrest."]);
        h.step(vec![Intent::TalkPick(4)], &mut tt, Some(&mut t), &c, None, 7);
        assert_eq!(t.options, [BACK]);
    }

    #[test]
    fn news_and_work_read_the_mill_and_the_pool() {
        let (mut h, mut tt, mut t) = (TownTalkHost::default(), TownTalk::default(), talk());
        let c = TalkCtx {
            news: vec![("The king is ill.".into(), 1)],
            work_available: true,
            questors: vec![("Ann".into(), "The Inn".into()), ("Bo".into(), "The Forge".into())],
            personality: 100.0,
            ..ctx(1)
        };
        h.step(vec![Intent::TalkPick(2)], &mut tt, Some(&mut t), &c, None, 7);
        h.step(vec![Intent::TalkPick(0)], &mut tt, Some(&mut t), &c, None, 7);
        assert_eq!(t.lines[1], "The king is ill.");
        // one answer a talk: the second is the out-of-news record (no TEXT.RSC: empty)
        h.step(vec![Intent::TalkPick(2), Intent::TalkPick(0)], &mut tt, Some(&mut t), &c, None, 7);
        assert_eq!(t.lines[1], "");
        let mut drawn = false;
        for _ in 0..8 {
            h.step(vec![Intent::TalkPick(3)], &mut tt, Some(&mut t), &c, None, 7);
            drawn |= h.questor_drawn.take().is_some_and(|i| i < 2);
        }
        assert!(drawn);
        let mut rng = 3;
        let mut x = host_text(None, &mut rng, AnswerValues::default(), &c);
        assert_eq!(x.expand("See %pqn at %pqp."), "See Ann at The Inn.");
    }

    #[test]
    fn the_names_and_the_oath_are_drawn() {
        let mut rng = 3;
        let c = TalkCtx { name_bank: 1, region: 17, ..TalkCtx::default() };
        let mut x = host_text(None, &mut rng, AnswerValues::default(), &c);
        let s = x.expand("%fn and %mn");
        assert!(!s.contains('%') && s.contains(" and "), "{s}");
        assert_eq!(x.expand("By %oth!"), "By !");
    }

    #[test]
    fn the_answer_macros_expand() {
        let mut rng = 3;
        let values = AnswerValues { city_name: "Wayrest".into(), ..AnswerValues::default() };
        let mut x = host_text(None, &mut rng, values, &TalkCtx::default());
        assert_eq!(x.expand("In %cn."), "In Wayrest.");
    }
}
