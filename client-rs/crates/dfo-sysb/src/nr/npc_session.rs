//! A talk's NPC session (src/systems/npcSession.js, DFU TalkManager): the factions a talk walks, the greeting it
//! opens with, the doors that close before the window, the questor pool and the castle's one roll. What the talk
//! window, the quest machine and the faction table do is the host's ([`NpcDeps`]); the session's state and rules
//! are here. CLIENT-DECIDES: the page rolls the questor pool and the castle's offer.

use dfo_sheet::dfrandom::DfRandom;
use serde_json::{json, Value};

/// FactionFile.FactionTypes.
pub mod faction_type {
    pub const NONE: f64 = -1.0;
    pub const DAEDRA: f64 = 0.0;
    pub const GOD: f64 = 1.0;
    pub const GROUP: f64 = 2.0;
    pub const SUBGROUP: f64 = 3.0;
    pub const INDIVIDUAL: f64 = 4.0;
    pub const OFFICIAL: f64 = 5.0;
    pub const VAMPIRE_CLAN: f64 = 6.0;
    pub const PROVINCE: f64 = 7.0;
    pub const WITCHES_COVEN: f64 = 8.0;
    pub const TEMPLE: f64 = 9.0;
    pub const KNIGHTLY_GUARD: f64 = 10.0;
    pub const MAGIC_USER: f64 = 11.0;
    pub const GENERIC: f64 = 12.0;
    pub const THIEVES: f64 = 13.0;
    pub const COURTS: f64 = 14.0;
    pub const PEOPLE: f64 = 15.0;
}

/// FactionFile.SocialGroups.
pub mod social_group {
    pub const NONE: f64 = -1.0;
    pub const COMMONERS: f64 = 0.0;
    pub const MERCHANTS: f64 = 1.0;
    pub const SCHOLARS: f64 = 2.0;
    pub const NOBILITY: f64 = 3.0;
    pub const UNDERWORLD: f64 = 4.0;
    pub const SGROUP5: f64 = 5.0;
    pub const SUPERNATURAL_BEINGS: f64 = 6.0;
    pub const GUILD_MEMBERS: f64 = 7.0;
}

/// The three generic factions redirected to the region's court.
pub const RANDOM_RULER: f64 = 852.0;
pub const RANDOM_NOBLE: f64 = 242.0;
pub const RANDOM_KNIGHT: f64 = 853.0;
/// The greeting records from FALL.EXE, read as `GREETINGS[3 * index + n]`.
pub const GREETINGS: [f64; 27] = [
    8550.0, 8551.0, 8552.0, 8553.0, 8554.0, 8555.0, 8556.0, 8557.0, 8558.0, 8559.0, 8560.0, 8561.0, 8562.0, 8562.0,
    8563.0, 8564.0, 8564.0, 8565.0, 8566.0, 8566.0, 8567.0, 8568.0, 8568.0, 8569.0, 8570.0, 8570.0, 8571.0,
];
pub const DISLIKE_GREETING: f64 = 7206.0;
pub const NEUTRAL_GREETING: f64 = 7207.0;
pub const LIKE_GREETING: f64 = 7208.0;
pub const VERY_LIKE_GREETING: f64 = 7209.0;
/// src/systems/talk/talkSession.js's reactions.
pub const NO_RESPONSE_TEXT_ID: f64 = 7205.0;
pub const MIN_NEUTRAL_REACTION: f64 = 0.0;
pub const MIN_LIKE_REACTION: f64 = 10.0;
pub const MIN_VERY_LIKE_REACTION: f64 = 30.0;
pub const REFUSE_TALK_REACTION: f64 = -20.0;
/// The face shown when nothing else resolves.
pub const OOPS_PORTRAIT_RECORD: f64 = 410.0;
/// DFLocation.BuildingTypes.Palace.
pub const PALACE: f64 = 16.0;

/// A FACTION.TXT record, the fields the talk reads.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Faction {
    pub id: f64,
    pub parent: f64,
    pub kind: f64,
    pub rep: f64,
    pub sgroup: f64,
    pub ggroup: f64,
    pub name: String,
    pub allies: [f64; 3],
    pub enemies: [f64; 3],
    pub face: f64,
    pub flat1: f64,
    pub flat2: f64,
}

impl Faction {
    /// A record read off its JSON (`type`, `ally1`.. as FACTION.TXT's reader writes them).
    pub fn from_json(v: &Value) -> Self {
        let n = |k: &str| v.get(k).and_then(Value::as_f64).unwrap_or(0.0);
        Faction {
            id: n("id"),
            parent: n("parent"),
            kind: n("type"),
            rep: n("rep"),
            sgroup: n("sgroup"),
            ggroup: n("ggroup"),
            name: v.get("name").and_then(Value::as_str).unwrap_or("").into(),
            allies: [n("ally1"), n("ally2"), n("ally3")],
            enemies: [n("enemy1"), n("enemy2"), n("enemy3")],
            face: n("face"),
            flat1: n("flat1"),
            flat2: n("flat2"),
        }
    }
}

/// `isAlly(a, b)`.
pub fn is_ally(a: &Faction, b: &Faction) -> bool {
    a.allies.contains(&b.id)
}
/// `isEnemy(a, b)`.
pub fn is_enemy(a: &Faction, b: &Faction) -> bool {
    a.enemies.contains(&b.id)
}

/// What the session asks of its host.
pub trait NpcDeps {
    /// `factionData(id)`: the record, None when the table has none.
    fn faction(&self, id: f64) -> Option<Faction>;
    /// `factionName(id)` through the language's name.
    fn faction_name(&self, id: f64) -> String {
        self.faction(id).map(|f| f.name).unwrap_or_default()
    }
    fn court_of_current_region(&self) -> f64 {
        0.0
    }
    fn people_of_current_region(&self) -> f64 {
        0.0
    }
    /// `guildMemberships()`: each membership's faction id.
    fn guild_memberships(&self) -> Vec<f64> {
        Vec::new()
    }
    /// `sgroupReputation(sgroup)`.
    fn sgroup_reputation(&self, _sgroup: f64) -> f64 {
        0.0
    }
    /// `isLastNPCClickedAnActiveQuestor()`.
    fn last_npc_is_active_questor(&self) -> bool {
        false
    }
    /// `isPlayerInsideCastle()`.
    fn inside_castle(&self) -> bool {
        false
    }
    /// `currentLocationIndex()`.
    fn current_location_index(&self) -> f64 {
        0.0
    }
    /// `nameBankOfCurrentRegion()`.
    fn name_bank(&self) -> f64 {
        0.0
    }
}

/// The NPC's data (`newNPCData`).
#[derive(Clone, Debug, PartialEq)]
pub struct NpcData {
    pub race: String,
    pub social_group: f64,
    pub guild_group: f64,
    pub faction: Option<Faction>,
    pub npc_faction_name: String,
    pub pc_faction_name: String,
    pub ally_faction_name: String,
    pub enemy_faction_name: String,
    pub num_answers: f64,
    pub is_spy_master: bool,
    pub allow_guild_response: bool,
}

impl Default for NpcData {
    fn default() -> Self {
        NpcData {
            race: String::new(),
            social_group: social_group::COMMONERS,
            guild_group: 0.0,
            faction: None,
            npc_faction_name: String::new(),
            pc_faction_name: String::new(),
            ally_faction_name: String::new(),
            enemy_faction_name: String::new(),
            num_answers: 0.0,
            is_spy_master: false,
            allow_guild_response: true,
        }
    }
}

/// A building's type as the click or the pool names it: DFU's name ('Palace') or its number (16).
#[derive(Clone, Debug, PartialEq)]
pub enum BuildingType {
    Name(String),
    Number(f64),
    None,
}

impl BuildingType {
    fn is_palace(&self) -> bool {
        matches!(self, BuildingType::Name(n) if n == "Palace") || *self == BuildingType::Number(PALACE)
    }
}

/// A questor in the pool.
#[derive(Clone, Debug, PartialEq)]
pub struct Questor {
    /// The NPC's record, with its `buildingKey` and `nameBank`.
    pub npc: Value,
    pub social_group: f64,
    pub building_name: String,
}

/// What a talk opened to.
#[derive(Clone, Debug, PartialEq)]
pub enum TalkOpen {
    /// The quest offer, instead of the talk window.
    QuestOffer { npc: Value, social_group: f64, menu: bool },
    /// A suppression's message box.
    Suppressed(String),
    /// `7205`: the NPC will not talk.
    NoResponse,
    /// The greeting rejected the player: its record's tokens in a box.
    Rejected(f64),
    /// The window opens with the greeting record (expanded by the host), or a quest's post message.
    Talk(Greeting),
}

/// The greeting the window opens with.
#[derive(Clone, Debug, PartialEq)]
pub enum Greeting {
    /// A record the host expands.
    Record(f64),
    /// The questor's post-quest message, already words.
    Text(String),
}

/// The session (`NPCSession`).
#[derive(Clone, Debug, Default)]
pub struct NpcSession {
    pub npc_data: NpcData,
    /// `Static`, `Mobile` or `Unset`.
    pub current_npc_type: &'static str,
    pub name_npc: String,
    pub reaction_to_player: f64,
    pub already_rejected_once: bool,
    pub same_talk_target_as_before: bool,
    /// The last targets, by the caller's key.
    pub last_target_static: Option<String>,
    pub last_target_mobile: Option<String>,
    pub npcs_with_work: Vec<(f64, Questor)>,
    pub castle_npcs_spoken_to: Vec<f64>,
    pub selected_npc_work_key: f64,
    pub exterior_used_for_questors: f64,
    pub tone_reaction: [f64; 3],
}

impl NpcSession {
    /// A session as the JS constructs it.
    pub fn new() -> Self {
        NpcSession { current_npc_type: "Unset", ..Default::default() }
    }

    /// `getStaticNPCFactionData(factionId, buildingType)`.
    pub fn static_npc_faction(&self, d: &dyn NpcDeps, faction_id: f64, bt: &BuildingType) -> Option<Faction> {
        let id = if faction_id == 0.0 {
            if bt.is_palace() {
                d.court_of_current_region()
            } else {
                d.people_of_current_region()
            }
        } else if faction_id == RANDOM_RULER || faction_id == RANDOM_NOBLE || faction_id == RANDOM_KNIGHT {
            d.court_of_current_region()
        } else {
            faction_id
        };
        d.faction(id)
    }

    /// `getParentGroupFaction(faction)`: up until the parent is 0 or a Group, a Province or a Temple.
    pub fn parent_group_faction(d: &dyn NpcDeps, f: Option<&Faction>) -> Faction {
        let mut p = f.cloned().unwrap_or_default();
        while p.parent != 0.0
            && p.kind != faction_type::GROUP
            && p.kind != faction_type::PROVINCE
            && p.kind != faction_type::TEMPLE
        {
            match d.faction(p.parent) {
                Some(n) => p = n,
                None => break,
            }
        }
        p
    }

    /// `getGreetingIndex(reputation, npcGroupFaction)`: the closest relation of the PC's guilds to the NPC's group,
    /// lowest index winning; DFU's unguarded first ally and enemy arms kept.
    pub fn greeting_index(&mut self, d: &dyn NpcDeps, reputation: f64, npc_f: &Faction) -> (usize, f64) {
        let mut gi = 8usize;
        let mut rep = reputation;
        let names = &mut self.npc_data;
        let npc_name = npc_f.name.clone();
        for gid in d.guild_memberships() {
            let g = d.faction(gid).unwrap_or_default();
            if npc_f.id == g.id {
                names.npc_faction_name = g.name.clone();
                names.pc_faction_name = g.name.clone();
                return (0, rep);
            }
            let mark = |names: &mut NpcData| {
                names.npc_faction_name = npc_name.clone();
                names.pc_faction_name = g.name.clone();
            };
            if ((g.parent != 0.0 && npc_f.parent != 0.0 && g.parent == npc_f.parent)
                || g.parent == npc_f.id
                || npc_f.parent == g.id)
                && gi > 1
            {
                mark(names);
                gi = 1;
                rep += 15.0;
            }
            if is_ally(&g, npc_f) || (is_ally(npc_f, &g) && gi > 2) {
                mark(names);
                rep += 10.0;
                gi = 2;
            }
            if is_enemy(&g, npc_f) || (is_enemy(npc_f, &g) && gi > 3) {
                mark(names);
                rep -= 20.0;
                gi = 3;
            }
            for ge in g.enemies {
                for ne in npc_f.enemies {
                    if ge != 0.0 && ge == ne && gi > 4 {
                        mark(names);
                        names.enemy_faction_name = d.faction_name(ge);
                        gi = 4;
                        rep += 5.0;
                    }
                }
            }
            for ga in g.allies {
                for na in npc_f.allies {
                    if ga != 0.0 && ga == na && gi > 5 {
                        mark(names);
                        names.ally_faction_name = d.faction_name(ga);
                        gi = 5;
                        rep += 5.0;
                    }
                }
            }
            for ne in npc_f.enemies {
                if let Some(enemy) = d.faction(ne) {
                    if is_ally(&g, &enemy) && gi > 6 {
                        mark(names);
                        names.enemy_faction_name = enemy.name.clone();
                        gi = 6;
                        rep -= 5.0;
                    }
                }
            }
            for na in npc_f.allies {
                if let Some(ally) = d.faction(na) {
                    if is_enemy(&g, &ally) && gi > 7 {
                        mark(names);
                        names.ally_faction_name = ally.name.clone();
                        gi = 7;
                        rep -= 5.0;
                    }
                }
            }
        }
        (gi, rep)
    }

    /// `getNPCGreetingRecord()`: the faction greeting unless the NPC's group is a Province, else the reaction ladder.
    pub fn greeting_record(&mut self, d: &dyn NpcDeps, rnd: &mut DfRandom) -> f64 {
        let parent = Self::parent_group_faction(d, self.npc_data.faction.as_ref());
        if parent.kind != faction_type::PROVINCE {
            let f = self.npc_data.faction.clone().unwrap_or_default();
            let (gi, mut rep) = self.greeting_index(d, f.rep, &parent);
            if f.sgroup < 5.0 {
                rep += d.sgroup_reputation(f.sgroup);
            }
            let reaction = rnd.random_range_inclusive(0.0, 15.0) - 10.0;
            if rep >= reaction {
                if f.rep >= 30.0 && gi != 8 {
                    return GREETINGS[3 * gi];
                }
                if f.rep <= 5.0 || gi != 8 {
                    return GREETINGS[1 + 3 * gi];
                }
            } else {
                self.already_rejected_once = true;
                return GREETINGS[2 + 3 * gi];
            }
        }
        if self.reaction_to_player >= MIN_VERY_LIKE_REACTION {
            VERY_LIKE_GREETING
        } else if self.reaction_to_player >= MIN_LIKE_REACTION {
            LIKE_GREETING
        } else if self.reaction_to_player >= MIN_NEUTRAL_REACTION {
            NEUTRAL_GREETING
        } else {
            DISLIKE_GREETING
        }
    }

    /// `setTargetNPC`, the mobile overload: a repeat on the same mobile keeps its data.
    pub fn set_target_mobile(&mut self, key: &str, name: &str, race: &str, faction: Option<Faction>) {
        self.same_talk_target_as_before = false;
        if self.last_target_mobile.as_deref() == Some(key) {
            self.same_talk_target_as_before = true;
            return;
        }
        self.already_rejected_once = false;
        self.last_target_mobile = Some(key.into());
        self.name_npc = name.into();
        self.npc_data = NpcData { race: race.into(), faction, ..Default::default() };
    }

    /// `setTargetNPC`, the static overload: the social group off the faction, clamped to Merchants at 5 and above.
    pub fn set_target_static(&mut self, key: &str, name: &str, race: &str, faction: Option<Faction>) {
        self.same_talk_target_as_before = false;
        if self.last_target_static.as_deref() == Some(key) {
            self.same_talk_target_as_before = true;
            return;
        }
        self.already_rejected_once = false;
        self.last_target_static = Some(key.into());
        self.name_npc = name.into();
        let f = faction.clone().unwrap_or_default();
        self.npc_data = NpcData {
            race: race.into(),
            social_group: if f.sgroup < 5.0 { f.sgroup } else { social_group::MERCHANTS },
            guild_group: f.ggroup,
            faction,
            ..Default::default()
        };
    }

    /// `talkToNpc()`'s doors: a suppression, a refusal, then the greeting (`quest_greeting` the questor's message).
    pub fn talk_to_npc(
        &mut self,
        d: &dyn NpcDeps,
        rnd: &mut DfRandom,
        suppress: Option<String>,
        quest_greeting: Option<String>,
    ) -> TalkOpen {
        if let Some(s) = suppress.filter(|s| !s.is_empty()) {
            return TalkOpen::Suppressed(s);
        }
        if self.reaction_to_player < REFUSE_TALK_REACTION || self.already_rejected_once {
            return TalkOpen::NoResponse;
        }
        let greeting = match quest_greeting.filter(|g| !g.is_empty() && self.current_npc_type == "Static") {
            Some(g) => Greeting::Text(g),
            None => {
                let rec = self.greeting_record(d, rnd);
                if self.already_rejected_once {
                    return TalkOpen::Rejected(rec);
                }
                Greeting::Record(rec)
            }
        };
        self.tone_reaction = [0.0; 3];
        TalkOpen::Talk(greeting)
    }

    /// `talkToMobileNPC(target)`: every mobile speaks for the region's people. `reaction` reads the faction.
    #[allow(clippy::too_many_arguments)]
    pub fn talk_to_mobile(
        &mut self,
        d: &dyn NpcDeps,
        rnd: &mut DfRandom,
        key: &str,
        name: &str,
        race: &str,
        reaction: &dyn Fn(Option<&Faction>) -> f64,
        suppress: Option<String>,
    ) -> TalkOpen {
        self.current_npc_type = "Mobile";
        let f = d.faction(d.people_of_current_region());
        self.reaction_to_player = reaction(f.as_ref());
        self.same_talk_target_as_before = false;
        self.set_target_mobile(key, name, race, f);
        self.npc_data.num_answers = 0.0;
        self.talk_to_npc(d, rnd, suppress, None)
    }

    /// `talkToStaticNPC(target, { menu, isSpyMaster })`: the questor door first, then the walk up to a faction with
    /// its own reputation. `npc` is the NPC's data record (`factionID`, `nameSeed`, `race`).
    #[allow(clippy::too_many_arguments)]
    pub fn talk_to_static(
        &mut self,
        d: &dyn NpcDeps,
        rnd: &mut DfRandom,
        rolls: &mut dyn FnMut() -> f64,
        key: &str,
        name: &str,
        npc: &Value,
        is_child: bool,
        building: &BuildingType,
        menu: bool,
        is_spy_master: bool,
        reaction: &dyn Fn(Option<&Faction>) -> f64,
        suppress: Option<String>,
        quest_greeting: Option<String>,
    ) -> TalkOpen {
        let fid = npc.get("factionID").and_then(Value::as_f64).unwrap_or(0.0);
        let mut f = self.static_npc_faction(d, fid, building);
        let seed = npc.get("nameSeed").and_then(Value::as_f64).unwrap_or(0.0);
        if !is_child && self.is_npc_offering_quest(d, seed) {
            if let Some((_, q)) = self.npcs_with_work.iter().find(|(k, _)| *k == seed) {
                return TalkOpen::QuestOffer { npc: q.npc.clone(), social_group: q.social_group, menu };
            }
        }
        if !is_child && self.is_castle_npc_offering_quest(d, seed, rolls) {
            let sg = f.as_ref().map_or(0.0, |f| f.sgroup);
            return TalkOpen::QuestOffer { npc: npc.clone(), social_group: sg, menu };
        }
        self.current_npc_type = "Static";
        while let Some(cur) = f.as_ref() {
            let stop = [
                faction_type::GROUP,
                faction_type::PROVINCE,
                faction_type::TEMPLE,
                faction_type::PEOPLE,
                faction_type::COURTS,
                faction_type::INDIVIDUAL,
            ];
            if cur.parent == 0.0 || stop.contains(&cur.kind) {
                break;
            }
            match d.faction(cur.parent) {
                Some(n) => f = Some(n),
                None => break,
            }
        }
        self.reaction_to_player = reaction(f.as_ref());
        self.same_talk_target_as_before = false;
        let race = npc.get("race").and_then(Value::as_str).unwrap_or("").to_string();
        self.set_target_static(key, name, &race, f);
        self.npc_data.num_answers = 0.0;
        self.npc_data.is_spy_master = is_spy_master;
        self.npc_data.allow_guild_response = !(!menu && is_spy_master);
        self.talk_to_npc(d, rnd, suppress, quest_greeting)
    }

    /// `workAvailable`.
    pub fn work_available(&self) -> bool {
        !self.npcs_with_work.is_empty()
    }
    /// `isNpcOfferingQuest(nameSeed)`.
    pub fn is_npc_offering_quest(&self, d: &dyn NpcDeps, seed: f64) -> bool {
        self.npcs_with_work.iter().any(|(k, _)| *k == seed) && !d.last_npc_is_active_questor()
    }
    /// `isCastleNpcOfferingQuest(nameSeed)`: one roll ever, at 25%, stamped only past the three guards.
    pub fn is_castle_npc_offering_quest(&mut self, d: &dyn NpcDeps, seed: f64, rolls: &mut dyn FnMut() -> f64) -> bool {
        if !d.inside_castle() || self.castle_npcs_spoken_to.contains(&seed) || d.last_npc_is_active_questor() {
            return false;
        }
        let result = (rolls() * 4.0).floor() == 0.0;
        self.castle_npcs_spoken_to.push(seed);
        result
    }
    /// `setRandomQuestor()`.
    pub fn set_random_questor(&mut self, rolls: &mut dyn FnMut() -> f64) {
        if !self.work_available() {
            return;
        }
        let i = (rolls() * self.npcs_with_work.len() as f64).floor() as usize;
        if let Some((k, _)) = self.npcs_with_work.get(i) {
            self.selected_npc_work_key = *k;
        }
    }
    /// The selected questor.
    pub fn questor(&self) -> Option<&Questor> {
        self.npcs_with_work.iter().find(|(k, _)| *k == self.selected_npc_work_key).map(|(_, q)| q)
    }
    /// `removeNpcQuestor(nameSeed)`.
    pub fn remove_npc_questor(&mut self, seed: f64) {
        self.npcs_with_work.retain(|(k, _)| *k != seed);
        self.hold_selection();
    }
    /// A stale selection takes the last questor the pool holds.
    fn hold_selection(&mut self) {
        if self.npcs_with_work.is_empty() || self.questor().is_some() {
            return;
        }
        if let Some((k, _)) = self.npcs_with_work.last() {
            self.selected_npc_work_key = *k;
        }
    }
    /// `buildQuestorPool(buildings)`: rebuilt only when the location changed; DFU's roll order kept. `buildings`
    /// are `{ buildingType, buildingKey, buildingName, isNamedBuilding, npcs: [{ nameSeed, factionID, isChild }] }`.
    pub fn build_questor_pool(&mut self, d: &dyn NpcDeps, buildings: &[Value], rolls: &mut dyn FnMut() -> f64) -> bool {
        let loc = d.current_location_index();
        if self.exterior_used_for_questors == loc {
            return false;
        }
        self.npcs_with_work.clear();
        let bank = d.name_bank();
        for b in buildings {
            let bt = match b.get("buildingType") {
                Some(Value::String(s)) => BuildingType::Name(s.clone()),
                Some(Value::Number(n)) => BuildingType::Number(n.as_f64().unwrap_or(f64::NAN)),
                _ => BuildingType::None,
            };
            for npc in b.get("npcs").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default() {
                let fid = npc.get("factionID").and_then(Value::as_f64).unwrap_or(0.0);
                let sg = self.static_npc_faction(d, fid, &bt).map_or(0.0, |f| f.sgroup);
                if sg != social_group::MERCHANTS && sg != social_group::COMMONERS && sg != social_group::NOBILITY {
                    continue;
                }
                if (rolls() * 4.0).floor() < 3.0 {
                    continue;
                }
                let seed = npc.get("nameSeed").and_then(Value::as_f64).unwrap_or(f64::NAN);
                if crate::js::truthy(npc.get("isChild"))
                    || self.npcs_with_work.iter().any(|(k, _)| *k == seed)
                    || !crate::js::truthy(b.get("isNamedBuilding"))
                {
                    continue;
                }
                let mut rec = npc.clone();
                if let Some(o) = rec.as_object_mut() {
                    o.insert("buildingKey".into(), b.get("buildingKey").cloned().unwrap_or(Value::Null));
                    o.insert("nameBank".into(), crate::js::number(bank));
                }
                let name = b.get("buildingName").map(crate::js::value_to_string).unwrap_or_default();
                self.npcs_with_work.push((seed, Questor { npc: rec, social_group: sg, building_name: name }));
                self.selected_npc_work_key = seed;
            }
            self.exterior_used_for_questors = loc;
        }
        true
    }
    /// `getSaveData()`.
    pub fn save_data(&self) -> Value {
        json!({
            "npcsWithWork": self.npcs_with_work.iter().map(|(k, q)| json!([k, {
                "npc": q.npc, "socialGroup": q.social_group, "buildingName": q.building_name,
            }])).collect::<Vec<_>>(),
            "castleNPCsSpokenTo": self.castle_npcs_spoken_to.iter().map(|k| json!([k, true])).collect::<Vec<_>>(),
        })
    }
    /// `restoreSaveData(data)`: each half only when the save carries it.
    pub fn restore_save_data(&mut self, data: &Value) {
        if let Some(a) = data.get("npcsWithWork").and_then(Value::as_array) {
            self.npcs_with_work = a
                .iter()
                .filter_map(|e| {
                    let k = e.get(0)?.as_f64()?;
                    let v = e.get(1)?;
                    Some((
                        k,
                        Questor {
                            npc: v.get("npc").cloned().unwrap_or(Value::Null),
                            social_group: v.get("socialGroup").and_then(Value::as_f64).unwrap_or(0.0),
                            building_name: v.get("buildingName").and_then(Value::as_str).unwrap_or("").into(),
                        },
                    ))
                })
                .collect();
        }
        if let Some(a) = data.get("castleNPCsSpokenTo").and_then(Value::as_array) {
            self.castle_npcs_spoken_to = a.iter().filter_map(|e| e.get(0).and_then(Value::as_f64)).collect();
        }
        self.hold_selection();
    }
    /// `onEnterDungeonInterior()`: every castle NPC gets a fresh roll.
    pub fn on_enter_dungeon_interior(&mut self) {
        self.castle_npcs_spoken_to.clear();
    }
}

/// `portraitIndexFromStaticNPCBillboard(data, { factionData, flatFaceIndex })`: `(archive, record)`.
pub fn portrait_index_from_static_npc_billboard(
    female: bool,
    billboard: (f64, f64),
    f: Option<&Faction>,
    flat_face_index: Option<&dyn Fn(f64, f64) -> f64>,
) -> (&'static str, f64) {
    let f = f.cloned().unwrap_or_default();
    if f.kind == faction_type::INDIVIDUAL {
        return (if f.face > 60.0 { "CommonFaces" } else { "SpecialFaces" }, f.face);
    }
    let mut record = OOPS_PORTRAIT_RECORD;
    let flat = crate::js::to_int32(if female { f.flat2 } else { f.flat1 });
    let look = |a: f64, r: f64| flat_face_index.map_or(-1.0, |g| g(a, r));
    let from_faction = look(f64::from(flat >> 7), f64::from(flat & 0x7f));
    if from_faction >= 0.0 {
        record = from_faction;
    }
    let from_billboard = look(billboard.0, billboard.1);
    if from_billboard >= 0.0 {
        record = from_billboard;
    }
    ("CommonFaces", record)
}
