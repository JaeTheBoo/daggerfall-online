//! The quest engine the client runs: the port of `src/systems/quest` (DFU's QuestMachine, with DFO's changes).
//!
//! A quest is a script (`vendor/dfu-quests/Quests/*.txt`): a QRC section of messages and a QBN section of resources
//! (clocks, items, people, foes, places) and tasks, each task a list of actions. [`Machine`] reads scripts
//! ([`parser`]), runs them one tick at a time and ends them. Everything the engine needs from the game - the player,
//! the map, the pack, the screen - it asks through [`World`]; the default answers are the headless ones, the answers
//! the JS engine gets with no world bound. Its dice come through [`Dice`], each draw named by the part that asks.
//!
//! The server decides what a quest gives and takes online (`src/net/realm/questBook.js`); the client runs the script
//! and shows its steps. The points where this engine still decides a reward or a spawn on its own are listed in the
//! crate's report as CLIENT-DECIDES.

pub mod action;
pub mod bind;
pub mod deadline;
pub mod lifecycle;
pub mod machine;
pub mod macros;
pub mod message;
pub mod parser;
pub mod quest;
pub mod questlines;
pub(crate) mod regexes;
pub mod reseat;
pub mod resource;
pub mod save;
pub mod share;
pub mod table;
pub mod text;

pub use machine::Machine;
pub use message::{Formatting, Message, Token};
pub use quest::{Quest, Task, TaskType};
pub use table::QuestTables;
pub use text::{QResult, QuestError, Symbol};

/// The engine's dice: a uniform draw in [0, 1). `site` names the part that asks (`message.getTextTokens`,
/// `place._range`, `actions.update`, `clock.fromRange`, `item._createGold`, `place.setResource`), as the JS
/// fixture tags its draws.
pub trait Dice {
    /// One draw.
    fn draw(&mut self, site: &str) -> f64;
}

/// The player's standing in a guild, for the gold reward (`getGuild`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Guild {
    /// The player's rank, 0 and up.
    pub rank: i32,
    /// The guild's power.
    pub power: i32,
    /// The player is not a member.
    pub is_non_member: bool,
    /// The Fighters Guild, whose reward grows with rank.
    pub fighters_guild: bool,
}

/// How a skill lesson (`train pc`) went.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lesson {
    /// No player to teach.
    NoPlayer,
    /// The home gave the lesson.
    ThroughHome,
    /// The lesson is the client's to give: the engine draws its size and hands it to [`World::tally_skill`].
    Local,
}

/// The game around the quests. Every method has the headless answer as its default, so a host binds what it has.
/// `uid` is the asking quest's; `symbol` a resource's inner name.
#[allow(unused_variables)]
pub trait World {
    // ---- time ----
    /// The character's clock in game seconds (`nowSeconds`): countdowns and spawn timers run on it.
    fn now_seconds(&self) -> f64 {
        0.0
    }
    /// The sky's clock (`skySeconds`): the hour and season a trigger reads.
    fn sky_seconds(&self) -> f64 {
        self.now_seconds()
    }
    /// The event clock (`worldSeconds`): the journal's dates.
    fn world_seconds(&self) -> f64 {
        self.now_seconds()
    }
    /// The game seconds of a trip to a quest Place (`place` is its symbol) or, with `None`, to the quest's farthest
    /// site; `home` asks for the way back to the questor as well. `None`: not known yet.
    fn quest_travel_seconds(&mut self, uid: u64, place: Option<&str>, home: bool) -> Option<i64> {
        None
    }
    /// Raises time by a lesson's hours.
    fn raise_time(&mut self, seconds: i64) {}

    // ---- the player ----
    /// The player's level.
    fn player_level(&self) -> i32 {
        0
    }
    /// The player's standing in a guild, `None` where the faction is no guild.
    fn guild(&self, faction_id: i32) -> Option<Guild> {
        None
    }
    /// The region's price adjustment.
    fn region_price_adjustment(&self) -> i32 {
        0
    }
    /// A skill's live value (`SKILLS` order), `None` without a player.
    fn skill(&self, skill: i32) -> Option<i32> {
        None
    }
    /// A stat's live value by name (`strength` ...), `None` without a player.
    fn stat(&self, name: &str) -> Option<i32> {
        None
    }
    /// The faction's reputation.
    fn reputation(&self, faction_id: i32) -> i32 {
        0
    }
    /// The faction's record as the world knows it (`getFactionData`): its reputation, `None` where there is none.
    fn faction_reputation(&self, faction_id: i32) -> Option<i32> {
        None
    }
    /// Gold pieces in the pack.
    fn gold_pieces(&self) -> i64 {
        0
    }
    /// Gold in the pack and the bank.
    fn total_gold(&self) -> i64 {
        0
    }
    /// The player's lesson in a skill.
    fn train_skill(&mut self, skill: i32) -> Lesson {
        Lesson::NoPlayer
    }
    /// A local lesson's tally: `base` (10 to 20) before the skill's advancement multiplier.
    fn tally_skill(&mut self, skill: i32, base: i32) {}

    // ---- where the player is ----
    /// The player stands at the quest's Place `symbol` (`isPlayerHere`).
    fn player_at_place(&self, uid: u64, symbol: &str) -> bool {
        false
    }
    /// Inside a building of a Quests-Places building type (`isPlayerAtBuildingType`).
    fn player_at_building_type(&self, p2: i64, p3: i64) -> bool {
        false
    }
    /// Inside a dungeon of a Quests-Places dungeon type (`isPlayerAtDungeonType`).
    fn player_at_dungeon_type(&self, p2: i64) -> bool {
        false
    }
    /// Inside a location's rectangle.
    fn player_in_location_rect(&self) -> bool {
        false
    }
    /// The current location's type, once it is loaded.
    fn current_location_type(&self) -> Option<i32> {
        None
    }
    /// In a town (a reward waits for one).
    fn is_player_in_town(&self) -> bool {
        false
    }
    /// The weather's key (`sunny` ...).
    fn current_weather(&self) -> Option<String> {
        None
    }
    /// The climate index (223 ...).
    fn current_climate(&self) -> Option<i32> {
        None
    }
    /// The last NPC the player clicked, as its faction id and an identity the host compares.
    fn last_npc_clicked(&self) -> Option<(i32, u64)> {
        None
    }
    /// The quest persons of a faction now placed in the world (`activeFactionPersons`).
    fn active_faction_persons(&self, faction_id: i32) -> usize {
        0
    }

    // ---- the screen ----
    /// A script asked for message `id` (`showMessagePopup`); `variant` is the variant drawn, `None` where the quest
    /// has no such message.
    fn message_shown(
        &mut self,
        uid: u64,
        id: i32,
        immediate: bool,
        once: bool,
        variant: Option<usize>,
    ) {
    }
    /// Shows a popup: one box of a message's tokens, macros unexpanded.
    fn show_popup(&mut self, uid: u64, tokens: &[Token]) {}
    /// Shows a yes/no prompt; `false`: no box was shown, the prompt is spent at once. The answer comes back through
    /// [`Machine::answer_prompt`] with the same `task` and `index`.
    fn show_prompt(&mut self, uid: u64, message_id: i32, task: &str, index: usize) -> bool {
        false
    }
    /// Shows a prompt of several buttons; `false`: no box was shown. The button comes back as a prompt's answer.
    fn show_prompt_multi(
        &mut self,
        uid: u64,
        message_id: i32,
        buttons: &[i32],
        task: &str,
        index: usize,
    ) -> bool {
        false
    }
    /// A line on the HUD.
    fn add_hud_text(&mut self, text: &str) {}
    /// The world keeps journal notes (`journal note` draws its message's variant only then).
    fn takes_notes(&self) -> bool {
        false
    }
    /// A message's tokens as a journal note.
    fn add_note_tokens(&mut self, tokens: &[Token]) {}
    /// Plays a video (`ANIM0013.VID`).
    fn play_video(&mut self, name: &str) {}
    /// Plays a sound; `true` when it played.
    fn play_sound(&mut self, sound_id: i32) -> bool {
        false
    }
    /// Plays a song (`02.HMI`).
    fn play_song(&mut self, record: &str) {}
    /// A face on the HUD's escort row.
    fn add_face(&mut self, uid: u64, symbol: &str) {}
    /// A face off the escort row.
    fn drop_face(&mut self, uid: u64, symbol: &str) {}

    // ---- talk ----
    /// A talk topic linked (`dialog link`): `kind` 1 place, 2 person, 3 thing.
    fn dialog_link(&mut self, uid: u64, a: &str, kind_a: i32, b: Option<(&str, i32)>) {}
    /// A talk topic added (`add dialog`).
    fn add_dialog(&mut self, uid: u64, symbol: &str, kind: i32) {}
    /// A talk topic a popup's words named (`_symbol_`); the JS engine passes its kind by name.
    fn reveal_dialog(&mut self, uid: u64, symbol: &str, kind: i32) {
        self.add_dialog(uid, symbol, kind);
    }
    /// A rumour from the quest (`rumor mill`): its message, `None` where the quest has none.
    fn add_quest_rumor(&mut self, uid: u64, message_id: Option<i32>) {}
    /// The quest's ending rumour.
    fn add_progress_rumor(&mut self, uid: u64, message_id: i32) {}
    /// The questor's word after the quest.
    fn add_questor_post_message(&mut self, uid: u64, message_id: i32) {}
    /// The ending rumours go.
    fn remove_progress_rumors(&mut self, uid: u64) {}
    /// The questor's word goes.
    fn remove_questor_post_message(&mut self, uid: u64) {}
    /// The quest's rumours go.
    fn remove_quest_rumors(&mut self, uid: u64) {}
    /// The quest's talk topics go.
    fn remove_quest_info_topics(&mut self, uid: u64) {}
    /// The finished quest's journal pages.
    fn add_finished_quest(&mut self, uid: u64, message_ids: &[i32]) {}
    /// A Place's building leaves the map when the quest ends.
    fn undiscover_building(&mut self, building_key: i64, name: Option<&str>) {}
    /// A Place's location shows on the map (`reveal`); `read_map` adds the journal's "studied a map" note.
    fn discover_location(&mut self, uid: u64, symbol: &str, read_map: bool) {}

    // ---- rewards and the pack ----
    /// Reputation changes (`propagate` to allied factions).
    fn change_reputation(&mut self, faction_id: i32, amount: i32, propagate: bool) {}
    /// Legal reputation changes.
    fn change_legal_rep(&mut self, amount: i32) {}
    /// Gold to the player.
    fn add_gold(&mut self, amount: i32) {}
    /// Gold from the pack and the bank.
    fn deduct_gold(&mut self, amount: i32) {}
    /// Gold pieces from the pack.
    fn deduct_gold_pieces(&mut self, amount: i32) {}
    /// A quest item into the pack (`front`: at the top).
    fn give_item_to_player(&mut self, uid: u64, symbol: &str, front: bool) {}
    /// A quest item out of the pack.
    fn remove_item_from_player(&mut self, uid: u64, symbol: &str) {}
    /// The pack holds the quest item.
    fn player_has_item(&self, uid: u64, symbol: &str) -> bool {
        false
    }
    /// The player carries the quest item (`toting`).
    fn carries_quest_item(&self, uid: u64, symbol: &str) -> bool {
        false
    }
    /// A `give pc` reward waits for the next rest or fast travel to be handed over.
    fn offer_pending(&mut self, uid: u64, symbol: &str) {}
    /// The quest lets go of an item: it is the player's now.
    fn release_quest_item(&mut self, uid: u64, symbol: &str) {}
    /// Held copies of the item stay when the quest ends.
    fn make_held_items_permanent(&mut self, uid: u64, symbol: &str) {}
    /// The reward window offers the item.
    fn offer_reward(&mut self, uid: u64, symbol: &str) {}
    /// A reward was paid (`None`: nothing).
    fn quest_reward(&mut self, uid: u64, symbol: Option<&str>) {}

    // ---- the body and the law ----
    /// A disease (Quests-Diseases id).
    fn make_pc_diseased(&mut self, disease: i32) {}
    /// A disease cured.
    fn cure_disease(&mut self, disease: i32) {}
    /// Vampirism cured.
    fn end_vampirism(&mut self) {}
    /// Lycanthropy cured.
    fn end_lycanthropy(&mut self) {}
    /// The player's crime.
    fn set_player_crime(&mut self, crime: i32) {}
    /// Guards come.
    fn spawn_city_guards(&mut self, immediate: bool) {}
    /// Enemies turn hostile.
    fn make_enemies_hostile(&mut self) {}
    /// Enemies go.
    fn clear_enemies(&mut self) {}

    // ---- foes and the world's layout ----
    /// The world can make foes (`createFoeGameObjects`); without one `create foe` waits.
    fn spawns_foes(&self) -> bool {
        false
    }
    /// The world keeps this foe off for now (`foeKeptOff`).
    fn foe_kept_off(&self, uid: u64, symbol: &str) -> bool {
        false
    }
    /// Makes `count` instances of a foe, waiting to be placed; `false` if it could not.
    fn create_foes(&mut self, uid: u64, symbol: &str, count: i32) -> bool {
        false
    }
    /// Places the `index`th made instance near the player; `false`: not yet.
    fn try_place_foe(&mut self, uid: u64, symbol: &str, index: usize) -> bool {
        false
    }
    /// An encounter began.
    fn raise_encounter(&mut self) {}
    /// Sets the foe's instances' infighting; answers how many there were.
    fn set_foe_infighting(&mut self, uid: u64, symbol: &str, attackable: bool) -> usize {
        0
    }
    /// Sets the foe's instances' team (`MOBILE_TEAMS` index); answers how many there were.
    fn set_foe_team(&mut self, uid: u64, symbol: &str, team: i32) -> usize {
        0
    }
    /// The player is respawning (a teleport waits).
    fn is_respawning(&self) -> bool {
        false
    }
    /// Moves the player to the Place's site; `false` if it could not.
    fn respawn_player_at_site(&mut self, uid: u64, symbol: &str) -> bool {
        false
    }
    /// Puts the respawned player at the Place's spawn marker.
    fn set_player_at_marker(&mut self, uid: u64, symbol: &str, marker: usize) {}
    /// A world variant (`worldupdate`): `kind`, region, location index, location name, block, record, variant.
    #[allow(clippy::too_many_arguments)]
    fn world_update(
        &mut self,
        kind: &str,
        region: i32,
        location: i32,
        name: &str,
        block: &str,
        record: i32,
        variant: &str,
    ) {
    }
    /// The classic spell's effects, `None` where the world has no spell book.
    fn classic_spell_effects(&self, spell_id: i32) -> Option<serde_json::Value> {
        None
    }
    /// The readied spell has every effect of the classic spell (`spellHasMatchForClassicEffect`).
    fn ready_spell_matches(&self, ready: &ReadySpell, effects: &serde_json::Value) -> bool {
        false
    }

    // ---- the world's places ----
    /// The map, blocks, factions and names a quest's Places and Persons are bound to; `None` binds nothing.
    fn places(&mut self) -> Option<&mut dyn bind::Places> {
        None
    }

    // ---- what the message macros read (`questMacros.js`'s hooks) ----
    /// The player's name (`%pcn`), `None` without a player.
    fn player_name(&self) -> Option<String> {
        None
    }
    /// The player's race as shown (`%ra`).
    fn player_race_name(&self) -> Option<String> {
        None
    }
    /// The player's gender: 0 male, 1 female.
    fn player_gender(&self) -> i32 {
        0
    }
    /// The player's numbers the vitals and biography macros read, `None` without a player.
    fn player_entity(&self) -> Option<PlayerEntity> {
        None
    }
    /// The sky's clock at the instant the event clock read `seconds` (a journal step's date): the same instant
    /// offline.
    fn sky_seconds_of_event(&self, seconds: f64) -> f64 {
        seconds
    }
    /// The race (a `RACES` value) of the NPC the player last clicked, where the world knows it.
    fn last_npc_clicked_race(&self) -> Option<i32> {
        None
    }
    /// The engine's own uniform draw in [0, 1) (UnityEngine.Random: a quest letter's variant).
    fn engine_roll(&mut self) -> f64 {
        0.0
    }
    /// The region and the two factions a talk window set for its news (`%reg`, `%fx1`, `%fx2`), -1 for none.
    fn macro_ids(&self) -> (i32, i32, i32) {
        (-1, -1, -1)
    }
    /// A name from the name generator seeded with `seed`: of `gender`, or with `None` of the gender its first draw
    /// picks (`%n`, `%fn`, `%mn`).
    fn seeded_person_name(&mut self, bank: i32, gender: Option<i32>, seed: u32) -> Option<String> {
        None
    }
    /// A surname of a random race's bank (`%ln`, the engine's seed).
    fn random_surname(&mut self) -> Option<String> {
        None
    }
    /// Makes the item a quest's `Item` line asks for (`item.js` `_createItem`), drawing on `dice` as the item system
    /// draws; `None` where the world makes no items (the item's macros then expand to nothing).
    fn mint_item(
        &mut self,
        uid: u64,
        symbol: &str,
        mint: &ItemMint,
        dice: &mut dyn Dice,
    ) -> Option<MintedItem> {
        None
    }

    // ---- other quests ----
    /// A quest's script by name (`getQuestSourceLines`), for `start quest` and `run quest`.
    fn quest_source(&mut self, name: &str) -> Option<Vec<String>> {
        None
    }

    // ---- saves and the machine's lifecycle ----
    /// The SmallerDungeons state a quest freezes at its start (`smallerDungeonsStateNow`): 1 Disabled, the offline
    /// default.
    fn smaller_dungeons_state(&self) -> i32 {
        1
    }
    /// The item a restored save holds (`daggerfallUnityItem`), as the macros name it. The default reads its `name`.
    fn restored_item(
        &self,
        uid: u64,
        symbol: &str,
        data: &serde_json::Value,
    ) -> Option<MintedItem> {
        Some(MintedItem {
            name: data
                .get("name")
                .and_then(|n| n.as_str())
                .map(str::to_string),
            parchment: false,
            data: Some(data.clone()),
        })
    }
    /// A quest started (`onQuestStarted`).
    fn quest_started(&mut self, uid: u64, name: &str) {}
    /// A quest a system ends in its own place settles its questlines outcome (`hooks.questEnding`).
    fn quest_ending(&mut self, uid: u64) {}
    /// A quest was tombstoned (`onQuestEnded`).
    fn quest_ended(&mut self, uid: u64, name: &str) {}
    /// The talk topics need a rebuild (`forceTopicListsUpdate`).
    fn force_topic_lists_update(&mut self) {}
    /// A quest set aside came back: its talk topics are its own again (`relinkQuestTopics`).
    fn relink_quest_topics(&mut self, uid: u64) {}
    /// The player keeps the quest's item anywhere, pack or house (`keepsQuestItem`, else `carriesQuestItem`).
    fn keeps_quest_item(&self, uid: u64, symbol: &str) -> bool {
        self.carries_quest_item(uid, symbol)
    }
    /// Puts a town on the travel map by its names (`world.discoverLocation`); `false` where the world has no map.
    fn discover_named_location(&mut self, region: &str, location: &str) -> bool {
        false
    }
    /// A quest's faction record by id (`getFactionData`), for a Person a save restores.
    fn faction_data(&mut self, id: i32) -> Option<bind::Faction> {
        self.places().and_then(|p| p.faction(id))
    }

    // ---- the party: quest sharing (`questShare.js`) ----
    /// The page is online (`isOnlinePage`): the repute gate holds a share, and Start keeps its own dungeon size.
    fn is_online(&self) -> bool {
        false
    }
    /// The build the page runs (`BUILD_TAG`), written into a share so a refusal can name a skew.
    fn build_tag(&self) -> String {
        String::new()
    }
    /// A shared copy's identity, unique across every machine in a room (`mintShareId`). The default is unique in
    /// this process only.
    fn mint_share_id(&mut self) -> String {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        format!("s{:x}{n:x}", self.now_seconds().max(0.0) as u64)
    }
    /// The party's size, the player included (`partySize`).
    fn party_size(&self) -> i32 {
        1
    }
    /// The account is in the player's party (`partyHas`).
    fn party_has(&self, account: &str) -> bool {
        true
    }
    /// The quest lists' row for a quest (`questLists.findQuestMeta`), `None` where no list holds it.
    fn quest_meta(&self, name: &str) -> Option<share::QuestMeta> {
        None
    }
    /// A one-time quest the player took before (`questLists.hasAcceptedOneTime`).
    fn has_accepted_one_time(&self, name: &str) -> bool {
        false
    }
    /// A one-time quest is taken (`questLists.markOneTimeAccepted`).
    fn mark_one_time_accepted(&mut self, name: &str) {}
    /// The quest is a step of a questline (`qlLines.js lineStepOf`): never shared.
    fn questline_step(&self, name: &str) -> bool {
        questlines::lines::line_step_of(name).is_some()
    }

    // ---- the questlines layer (`qlLayer.js`'s ctx and the bridge's deps) ----
    /// The questlines switch (`questlinesOn`): the player's offline, forced on online.
    fn questlines_on(&self) -> bool {
        false
    }
    /// The quest list row's minReq (`findQuestMeta(name).quest.minReq`), `None` for none.
    fn quest_min_req(&self, name: &str) -> Option<i64> {
        None
    }
    /// A start's quest (`isStartQuestName`): begun on a new character, never taken.
    fn is_start_quest(&self, name: &str) -> bool {
        false
    }
    /// The Tutorials' Questlines page (`noteFirstUse('questlines')`).
    fn questlines_first_use(&mut self) {}
    /// The item system's roll of a reward's pieces (`rollRewardChoice`).
    fn roll_reward_choice(
        &mut self,
        roll: &questlines::rewards::RewardRoll,
    ) -> Vec<questlines::rewards::Piece> {
        Vec::new()
    }
    /// The character's home took the quest: its ending's gear is the home's (`questHomeHolds`).
    fn quest_home_holds(&self, uid: u64) -> bool {
        false
    }
    /// Online, the quest's clock is the shared one (`hooks.sharedClock`): a failure costs no standing.
    fn shared_clock(&self) -> bool {
        false
    }
    /// The host has a door a taken piece goes through (`ctx.offerReward`).
    fn has_reward_door(&self) -> bool {
        false
    }
    /// A taken piece goes through the door.
    fn offer_reward_piece(&mut self, item: &serde_json::Value) {}
    /// An offer made (`onQuestlineOffer`).
    fn questline_offer(&mut self, offer: &questlines::layer::Offer) {}
    /// An offer the cap dropped (`onOfferDropped`).
    fn questline_offer_dropped(&mut self, offer: &questlines::layer::Offer) {}
    /// A title or key the service paid (`onHonour`).
    fn questline_honour(&mut self, honour: &serde_json::Value) {}
    /// The account service's door for the lines' claims is there (`service`).
    fn ql_service(&self) -> bool {
        false
    }
    /// A guest's page (`service.guest()`).
    fn ql_guest(&self) -> bool {
        false
    }
    /// A step's need holds now (`NEED_CHECKS`).
    fn ql_need(&self, need: questlines::lines::Need) -> bool {
        false
    }
    /// The questlines' `ask` (`showChoice`): the question's message and the choices' messages; the answer comes back
    /// through [`Machine::answer_choice`] with the same `task` and `index`. `false`: no box shown, asked again later.
    fn show_choice(
        &mut self,
        uid: u64,
        message_id: Option<i32>,
        choices: &[i32],
        task: &str,
        index: usize,
    ) -> bool {
        false
    }
    /// A quest Foe stands in a scene now (`questFoeStands`), `None` where the world cannot say.
    fn quest_foe_stands(&self, uid: u64, symbol: &str) -> Option<bool> {
        None
    }
    /// A quest's script for a shared copy's shape check, read as the copy was (`questlines`: its questlines stamp;
    /// `None`: the switch as it stands).
    fn quest_source_for_share(
        &mut self,
        name: &str,
        questlines: Option<bool>,
    ) -> Option<Vec<String>> {
        self.quest_source(name)
    }
    /// The questlines tier the holder's stamp reads for a received copy (`questlinesStamp`), `None` for the floor.
    fn questlines_tier(&mut self, uid: u64) -> Option<i64> {
        None
    }
    /// A received quest's talk topics (`addQuestTopics`).
    fn add_quest_topics(&mut self, uid: u64) {}
    /// The quest's home takes it (`questHome.js questTook`): what it minted is what the quest pays.
    fn quest_took(&mut self, uid: u64) {}
    /// A quest its home never took, taken once a home is heard (`questHome.js questAdopted`); answers whether asked.
    fn quest_adopted(&mut self, quest: &mut Quest) -> bool {
        false
    }
    /// A shared copy's dungeons laid on this page's world sizes (`questRepair.js relayQuestOnline` with `online`, and
    /// `relayQuestMovedLayout`). The default is the JS with no world bound: online, a quest with no dungeon site
    /// takes the whole dungeon's size.
    fn relay_shared_copy(&mut self, quest: &mut Quest, online: bool) {
        if online
            && quest.smaller_dungeons_state != 1
            && !quest.resources.iter().any(|r| {
                r.place()
                    .and_then(|p| p.site.as_ref())
                    .is_some_and(|s| s.site_type == 2)
            })
        {
            quest.smaller_dungeons_state = 1;
        }
    }

    // ---- re-seats (`place.js`, `person.js`) ----
    /// The host knows its towns' layouts (`townLayoutsKnown`): a copy that arrives is re-seated only then.
    fn town_layouts_known(&self) -> bool {
        true
    }
    /// A quest's site moved off a player's home (`questSiteMoved`): the town map's mark and the talk move with it.
    fn quest_site_moved(&mut self, uid: u64, symbol: &str, was: &resource::Site) {}
}

/// The player's numbers the vitals and biography macros read (`playerEntity` through the stat formulas).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerEntity {
    /// Magicka (`%spc`), `None` where the entity has none.
    pub magicka: Option<f64>,
    /// Most magicka (`%spt`).
    pub max_magicka: Option<f64>,
    /// The most it can carry (`%enc`).
    pub max_encumbrance: f64,
    /// Live willpower (`%mad` is a tenth of it).
    pub willpower: i32,
    /// The derived modifiers over the live stats (`%thd`, `%dam`, `%hea`, `%hmd`).
    pub to_hit_modifier: i32,
    /// See `to_hit_modifier`.
    pub damage_modifier: i32,
    /// See `to_hit_modifier`.
    pub hit_points_modifier: i32,
    /// See `to_hit_modifier`.
    pub healing_rate_modifier: i32,
    /// The career's primary skills in order, each its name and permanent value (`%ski`); `None` without a career.
    pub primary_skills: Option<Vec<(String, i32)>>,
}

/// What a quest's `Item` line asks the item system to make.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ItemMint {
    /// `item class N`, or the Quests-Items row's class, -1 for none.
    pub item_class: i32,
    /// The subclass, -1 for a random one.
    pub item_sub_class: i32,
    /// `template N`, or -1.
    pub item_template: i32,
    /// `key N`, or -1.
    pub item_key: i32,
    /// `artifact`.
    pub artifact: bool,
}

/// The item the item system made, as the quest's macros name it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MintedItem {
    /// Its name as `_item_` shows it: an artifact's short name, else its long name (ResolveItemLongName without the
    /// quest-letter arm); `None` for none.
    pub name: Option<String>,
    /// A parchment: as a quest's item it is named after its `used` message's last line.
    pub parchment: bool,
    /// The item as the item system keeps it (the JS `daggerfallUnityItem`), linked to the quest: a save writes it.
    pub data: Option<serde_json::Value>,
}

/// A spell the player readied, for `cast X spell do` and `cast X effect do`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ReadySpell {
    /// Its effects' DFU keys (`Levitate` ...).
    pub effect_keys: Vec<String>,
}

/// The world with nothing bound.
#[derive(Clone, Copy, Debug, Default)]
pub struct Headless;

impl World for Headless {}
