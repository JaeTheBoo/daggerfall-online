//! `src/systems/quest/offerFlow.js`: the quest offer flow (DFU's quest offer window, the quest popup's
//! offer/accept/refuse half and the guild popup's Quests service) as steps a UI host shows.
//!
//! The quest, its messages and the machine are the host's ([`OfferHost`]); this owns the picks: which pool, which
//! status and rank, which faction, when the door closes, the picker's failure prune (C#'s index-drift bug kept), and
//! what each answer does.

use super::quest_lists::{select_quest, QuestData, QuestLists, HOLY_ORDER, KNIGHTLY_ORDER, WITCHES};

/// TEXT.RSC's "you're too late" flavour family.
pub const FAIL_QUEST_FLAVOUR_ID: i32 = 600;
pub const GETTING_QUESTS_1: &str = "Hmm, let me see what tasks we have available.";
pub const GETTING_QUESTS_2: &str = "Please have patience and wait here a moment, %pcf.";
/// Why a door closed: the clicked NPC is the questor of a quest still open.
pub const ACTIVE_QUESTOR: &str = "activeQuestor";
/// The quest message ids the flow shows.
pub const QUESTOR_OFFER: i32 = 1000;
pub const REFUSE_QUEST: i32 = 1001;
pub const ACCEPT_QUEST: i32 = 1002;

/// What the machine, the player and the quest give the flow.
pub trait OfferHost<Q> {
    fn inside_castle(&self) -> bool {
        false
    }
    fn remove_npc_questor(&mut self, _name_seed: i64) {}
    /// `isLastNPCClickedAnActiveQuestor`; `guild` is true where the guild rides in as the active quest's provider.
    fn active_questor(&mut self, guild: bool) -> bool;
    /// The open quest the clicked questor holds (`lastNPCClickedQuestorOf().quest`), by name.
    fn active_questor_quest(&self) -> Option<String> {
        None
    }
    fn reputation(&self, _faction_id: i32) -> i32 {
        0
    }
    fn player_level(&self) -> i32 {
        0
    }
    fn guild_faction_id(&self, _guild_group: i32) -> i32 {
        0
    }
    /// The "choose guild jobs" setting.
    fn guild_quest_list_box(&self) -> bool {
        false
    }
    /// Online (`sharedClock()` given).
    fn online(&self) -> bool {
        false
    }
    /// The pool draw's die.
    fn roll(&mut self) -> f64;
    /// `getQuestSourceLines(name)` answers.
    fn has_source(&self, name: &str) -> bool;
    /// `loadQuest`: `Err` where it throws (no source), `Ok(None)` where the parse fails.
    fn load(&mut self, row: &QuestData, faction_id: i32, partial: bool) -> Result<Option<Q>, String>;
    /// The quest has the message (`createMessagePrompt` / `getMessage` answer).
    fn has_message(&self, quest: &Q, id: i32) -> bool;
    /// The picker's label: the localized name, else the display name, else the quest name.
    fn label(&self, quest: &Q) -> String;
    /// The member's guild becomes the quest's external provider.
    fn set_guild_provider(&mut self, _quest: &mut Q) {}
    fn start_quest(&mut self, quest: &Q);
    /// The refusal's three talk scrubs: info topics, quest rumors, progress rumors.
    fn scrub(&mut self, quest: &Q);
}

/// The DFU guild the guild door is given.
#[derive(Clone, Debug, Default)]
pub struct GuildView {
    pub is_member: bool,
    pub rank: i32,
    pub deity: String,
    pub reputation: i32,
    pub satisfy_req_by_level: bool,
}

/// A step the UI host shows. `Offer` holds the drawn quest until the answer.
#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    Close {
        reason: Option<&'static str>,
        quest: Option<String>,
    },
    Offer,
    Fail,
    GettingQuests,
    PickQuest(Vec<String>),
    /// Accepted: the AcceptQuest popup shows where the message is there; the quest is started either way.
    Accepted {
        popup: bool,
    },
    Refused {
        popup: bool,
    },
}

const BARE_CLOSE: Step = Step::Close { reason: None, quest: None };

/// The flow's state (`QuestOfferFlow`).
#[derive(Debug)]
pub struct OfferFlow<Q> {
    pub offered: Option<Q>,
    pub pool: Option<Vec<QuestData>>,
    /// Popups opened from a talk menu close back to it.
    pub menu: bool,
    guild: Option<GuildView>,
    guild_group: Option<i32>,
    building_faction_id: i32,
}

impl<Q> Default for OfferFlow<Q> {
    fn default() -> Self {
        OfferFlow { offered: None, pool: None, menu: false, guild: None, guild_group: None, building_faction_id: 0 }
    }
}

/// The guild door's membership letter: Member or Nonmember, a temple member's deity letter; `Err` for a deity outside
/// the enum (C#'s `Enum.Parse`).
pub fn guild_status(is_member: bool, guild_group: i32, deity: &str) -> Result<char, String> {
    if !is_member {
        return Ok('N');
    }
    if guild_group != HOLY_ORDER {
        return Ok('M');
    }
    super::quest_lists::membership_status(deity).ok_or_else(|| format!("Requested value '{deity}' was not found."))
}

/// `GetFactionIdForGuild`: the orders home on the building's faction, everyone else on their guild's.
pub fn faction_for_guild(guild_group: Option<i32>, building_faction_id: i32, guild_faction_id: i32) -> i32 {
    if guild_group == Some(HOLY_ORDER) || guild_group == Some(KNIGHTLY_ORDER) {
        building_faction_id
    } else {
        guild_faction_id
    }
}

/// The picker's prune: C# removes by the ORIGINAL indices while each removal shifts the list, so a later failure
/// prunes the wrong row, or throws past the end.
pub fn prune_failures<T>(pool: &mut Vec<T>, failures: &[usize]) -> Result<(), String> {
    for &i in failures {
        if i >= pool.len() {
            return Err("Index was out of range. Must be non-negative and less than the size of the collection.".into());
        }
        pool.remove(i);
    }
    Ok(())
}

impl<Q> OfferFlow<Q> {
    pub fn new() -> Self {
        Self::default()
    }

    /// A load discards the offer in hand.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    fn faction_id(&self, host: &dyn OfferHost<Q>) -> i32 {
        let g = self.guild_group;
        faction_for_guild(g, self.building_faction_id, g.map_or(0, |g| host.guild_faction_id(g)))
    }

    fn questor_busy(host: &dyn OfferHost<Q>) -> Step {
        Step::Close { reason: Some(ACTIVE_QUESTOR), quest: host.active_questor_quest() }
    }

    /// The social door: the clicked questor leaves the work pool (outside castles), then a social pool draw.
    pub fn offer_social_quest(
        &mut self,
        host: &mut dyn OfferHost<Q>,
        lists: &mut QuestLists,
        npc: (i32, i64, bool),
        social_group: i32,
        menu: bool,
    ) -> Step {
        let (faction_id, name_seed, female) = npc;
        self.offered = None;
        self.pool = None;
        self.guild = None;
        self.menu = menu;
        if !host.inside_castle() {
            host.remove_npc_questor(name_seed);
        }
        if host.active_questor(false) {
            return BARE_CLOSE;
        }
        let rep = host.reputation(faction_id);
        let level = host.player_level();
        let pool = lists.social_quest_pool(social_group, female, rep, level);
        self.offered = draw(host, pool.as_deref(), faction_id);
        if let Some(q) = &self.offered {
            return if host.has_message(q, QUESTOR_OFFER) { Step::Offer } else { BARE_CLOSE };
        }
        if !host.inside_castle() {
            return Step::Fail;
        }
        BARE_CLOSE
    }

    /// The daedric summoning's named quest: `None` where it does not load (no step at all).
    pub fn offer_named_quest(
        &mut self,
        host: &mut dyn OfferHost<Q>,
        lists: &QuestLists,
        name: &str,
        faction_id: i32,
    ) -> Result<Option<Step>, String> {
        self.offered = None;
        self.menu = false;
        self.guild = None;
        self.guild_group = None;
        self.building_faction_id = faction_id;
        let Some(row) = lists.quest_row(name, host.has_source(name)) else {
            return Ok(None);
        };
        self.offered = host.load(&row, faction_id, false)?;
        if self.offered.is_none() {
            return Ok(None);
        }
        Ok(self.offer_quest(host))
    }

    /// The witches' coven: the Witches pool as a nonmember, rank = player level.
    pub fn offer_coven_quest(
        &mut self,
        host: &mut dyn OfferHost<Q>,
        lists: &mut QuestLists,
        faction_id: i32,
        reputation: i32,
    ) -> Option<Step> {
        self.offered = None;
        self.pool = None;
        self.menu = false;
        self.guild = None;
        self.guild_group = Some(WITCHES);
        self.building_faction_id = faction_id;
        if host.active_questor(false) {
            return Some(Self::questor_busy(host));
        }
        let level = host.player_level();
        let pool = lists.guild_quest_pool(WITCHES, 'N', reputation, level);
        self.offered = draw(host, pool.as_deref(), faction_id);
        self.offer_quest(host)
    }

    /// The guild door. `Err` is the deity throw.
    pub fn offer_guild_quest(
        &mut self,
        host: &mut dyn OfferHost<Q>,
        lists: &mut QuestLists,
        guild_group: i32,
        guild: GuildView,
        building_faction_id: i32,
    ) -> Result<Option<Step>, String> {
        self.offered = None;
        self.menu = false;
        self.guild_group = Some(guild_group);
        self.building_faction_id = building_faction_id;
        self.guild = Some(guild.clone());
        if host.active_questor(true) {
            return Ok(Some(Self::questor_busy(host)));
        }
        let status = guild_status(guild.is_member, guild_group, &guild.deity)?;
        let faction_id = self.faction_id(host);
        let level = host.player_level();
        let rank = if guild.satisfy_req_by_level && level > guild.rank { level } else { guild.rank };
        self.pool = lists.guild_quest_pool(guild_group, status, guild.reputation, rank).map(|rows| {
            let names: Vec<String> = rows.iter().map(|q| q.name.clone()).collect();
            let kept = dfo_quest::share::repute_gated(names, guild.reputation, host.online());
            rows.into_iter().filter(|q| kept.contains(&q.name)).collect()
        });
        let empty = self.pool.as_ref().is_none_or(Vec::is_empty);
        if host.guild_quest_list_box() {
            return Ok(Some(if empty { Step::Fail } else { Step::GettingQuests }));
        }
        let pool = self.pool.clone();
        self.offered = draw(host, pool.as_deref(), faction_id);
        Ok(self.offer_quest(host))
    }

    /// `OfferQuest`: the member's guild rides the quest; the pool clears whatever happened. A quest with no
    /// QuestorOffer message shows nothing (`None`) and leaks unstarted, as DFU's does.
    fn offer_quest(&mut self, host: &mut dyn OfferHost<Q>) -> Option<Step> {
        let step = match &mut self.offered {
            Some(q) => {
                if self.guild.as_ref().is_some_and(|g| g.is_member) {
                    host.set_guild_provider(q);
                }
                host.has_message(q, QUESTOR_OFFER).then_some(Step::Offer)
            }
            None => Some(Step::Fail),
        };
        if let Some(p) = &mut self.pool {
            p.clear();
        }
        step
    }

    /// The wait box closes: every pool row labelled by a header-only parse, the failures pruned (C#'s bug kept).
    pub fn getting_quests_closed(&mut self, host: &mut dyn OfferHost<Q>) -> Result<Step, String> {
        let faction_id = self.faction_id(host);
        let rows = self.pool.clone().unwrap_or_default();
        let mut entries = Vec::new();
        let mut failures = Vec::new();
        for (i, row) in rows.iter().enumerate() {
            // A parse that answers no quest throws in the JS too (it reads the null's name).
            match host.load(row, faction_id, true) {
                Ok(Some(q)) => entries.push(host.label(&q)),
                _ => failures.push(i),
            }
        }
        if let Some(p) = &mut self.pool {
            prune_failures(p, &failures)?;
        }
        Ok(if entries.is_empty() { Step::Fail } else { Step::PickQuest(entries) })
    }

    /// The picker's pick: a full parse of that row; `None` past the pool, or with no pool. `Err` where the load throws.
    pub fn quest_picked(&mut self, host: &mut dyn OfferHost<Q>, index: usize) -> Result<Option<Step>, String> {
        let Some(row) = self.pool.as_ref().and_then(|p| p.get(index)).cloned() else {
            return Ok(None);
        };
        let faction_id = self.faction_id(host);
        self.offered = host.load(&row, faction_id, false)?;
        Ok(self.offer_quest(host))
    }

    /// The offer's answer: yes starts the quest behind AcceptQuest; no scrubs the talk and shows RefuseQuest.
    pub fn respond(&mut self, host: &mut dyn OfferHost<Q>, yes: bool) -> Step {
        let Some(q) = &self.offered else {
            return BARE_CLOSE;
        };
        if yes {
            let popup = host.has_message(q, ACCEPT_QUEST);
            host.start_quest(q);
            return Step::Accepted { popup };
        }
        host.scrub(q);
        Step::Refused { popup: host.has_message(q, REFUSE_QUEST) }
    }
}

/// `selectQuest` through the host's die and loader.
fn draw<Q>(host: &mut dyn OfferHost<Q>, pool: Option<&[QuestData]>, faction_id: i32) -> Option<Q> {
    // Two closures over one host: the die is read first, then the load, never at once.
    let host = std::cell::RefCell::new(host);
    select_quest(pool, &mut || host.borrow_mut().roll(), &mut |row| host.borrow_mut().load(row, faction_id, false))
}
