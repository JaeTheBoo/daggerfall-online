//! The quest machine's world half as the app answers it (src/scenes/questWorld.js `createQuestWorld`): the clocks,
//! the player's sheet as the source shows it, the quest pack's scripts, and the screen's doors.
//!
//! CLIENT-DECIDES: the JS machine pays its rewards and changes standing on the page. Here every such act is a
//! request ([`Intent::Ui`] on the `quest` screen) and the server decides it; nothing is paid on the client.

use dfo_intent::{Intent, Player, UiAsk};
use dfo_quest::{Token, World};

/// What one tick's acts asked of the client.
#[derive(Debug, Default)]
pub struct QuestActs {
    pub intents: Vec<Intent>,
    /// Lines for the HUD's message stack.
    pub says: Vec<String>,
    /// Popups asked (a message's tokens, macros unexpanded), by quest.
    pub popups: Vec<(u64, Vec<Token>)>,
    /// DAGGER.SND clips asked.
    pub sounds: Vec<i32>,
}

impl QuestActs {
    fn ask(&mut self, verb: &str, args: Vec<String>) {
        self.intents.push(Intent::Ui(UiAsk { screen: "quest".into(), verb: verb.into(), args }));
    }
}

/// The world one tick reads: the clocks, the player, and where its acts go.
pub struct ClientWorld<'a> {
    /// The character's clock (game seconds).
    pub now: f64,
    pub player: Option<&'a Player>,
    pub acts: &'a mut QuestActs,
    /// The map the binding asks (None: no places, the headless world).
    pub places: Option<&'a mut (dyn super::lens::QuestWhere + 'static)>,
}

impl World for ClientWorld<'_> {
    fn now_seconds(&self) -> f64 {
        self.now
    }
    fn player_level(&self) -> i32 {
        self.player.map_or(1, |p| p.level)
    }
    fn gold_pieces(&self) -> i64 {
        self.player.map_or(0, |p| p.gold)
    }
    fn total_gold(&self) -> i64 {
        self.gold_pieces()
    }
    fn player_name(&self) -> Option<String> {
        self.player.map(|p| p.name.clone())
    }
    fn player_race_name(&self) -> Option<String> {
        self.player.map(|p| p.race.clone())
    }
    fn player_gender(&self) -> i32 {
        self.player.is_some_and(|p| p.female) as i32
    }
    fn places(&mut self) -> Option<&mut dyn dfo_quest::bind::Places> {
        self.places.as_deref_mut().map(|p| p as &mut dyn dfo_quest::bind::Places)
    }
    fn quest_source(&mut self, name: &str) -> Option<Vec<String>> {
        crate::world::sites::quest_pack().get_quest_source_lines(name, true, "")
    }
    // foragingWait.js add: online, the quest's raised time is a wait the client shows // pkg-panels-open
    fn raise_time(&mut self, seconds: i64) {
        self.acts.ask("RaiseTime", vec![seconds.to_string()]); // pkg-panels-open
    }
    fn add_hud_text(&mut self, text: &str) {
        self.acts.says.push(text.to_string());
    }
    fn show_popup(&mut self, uid: u64, tokens: &[Token]) {
        self.acts.popups.push((uid, tokens.to_vec()));
    }
    fn play_sound(&mut self, sound_id: i32) -> bool {
        self.acts.sounds.push(sound_id);
        true
    }
    // CLIENT-DECIDES: each below is the JS paying or changing state on the page; the app asks the server instead.
    fn add_gold(&mut self, amount: i32) {
        self.acts.ask("addGold", vec![amount.to_string()]);
    }
    fn deduct_gold(&mut self, amount: i32) {
        self.acts.ask("deductGold", vec![amount.to_string()]);
    }
    fn deduct_gold_pieces(&mut self, amount: i32) {
        self.acts.ask("deductGoldPieces", vec![amount.to_string()]);
    }
    fn change_reputation(&mut self, faction_id: i32, amount: i32, propagate: bool) {
        self.acts.ask("changeReputation", vec![faction_id.to_string(), amount.to_string(), propagate.to_string()]);
    }
    fn change_legal_rep(&mut self, amount: i32) {
        self.acts.ask("changeLegalRep", vec![amount.to_string()]);
    }
    fn give_item_to_player(&mut self, uid: u64, symbol: &str, front: bool) {
        self.acts.ask("giveItem", vec![uid.to_string(), symbol.to_string(), front.to_string()]);
    }
    fn remove_item_from_player(&mut self, uid: u64, symbol: &str) {
        self.acts.ask("removeItem", vec![uid.to_string(), symbol.to_string()]);
    }
    fn quest_reward(&mut self, uid: u64, symbol: Option<&str>) {
        self.acts.ask("reward", vec![uid.to_string(), symbol.unwrap_or("").to_string()]);
    }
    fn quest_started(&mut self, uid: u64, name: &str) {
        self.acts.ask("started", vec![uid.to_string(), name.to_string()]);
    }
    fn quest_ended(&mut self, uid: u64, name: &str) {
        self.acts.ask("ended", vec![uid.to_string(), name.to_string()]);
    }
}
