//! Offline sample state for the DFO windows, from the crate's own example (examples/social_d.rs).
#![allow(dead_code, unused_imports, clippy::all)]

use dfo_assets::palette::DfPalette;
use dfo_ui::hud::Art;
use dfo_ui::msgbox::BoxRow;
use dfo_ui::Quads;
use dfo_ui_social::account::{AccountCard, AccountInfo, AccountState, Stage};
use dfo_ui_social::chargen::{
    ChargenScreen, ChargenView, CustomSub, CustomView, PickView, QuestionView, SkillGroupView, StatsView, Step,
};
use dfo_ui_social::chargen_art::{ChargenArt, RACES};
use dfo_ui_social::credits::{CreditsPage, CreditsState, TranslationCredit};
use dfo_ui_social::save::{SaveInfo, SaveMode, SaveRow, SaveState, SaveWindow};

pub struct Flow(pub Stage);
impl AccountState for Flow {
    fn stage(&self) -> Stage {
        self.0
    }
    fn busy(&self) -> bool {
        false
    }
    fn error(&self) -> String {
        if self.0 == Stage::Login {
            "That username and password do not match.".into()
        } else {
            String::new()
        }
    }
    fn note(&self) -> String {
        String::new()
    }
    fn account(&self) -> Option<AccountInfo> {
        Some(AccountInfo {
            handle: Some("Ysolde".into()),
            guest_name: String::new(),
            registered: Some("Sep 21, 2026".into()),
            played_s: 41_000.0,
            recovery_left: Some(6),
            record: vec![("Duels".into(), "12".into()), ("Breaches closed".into(), "3".into())],
        })
    }
    fn recovery_codes(&self) -> Vec<String> {
        (1..=8).map(|i| format!("k{i}q7-xm2p-{i}d4r")).collect()
    }
    fn discord(&self) -> (bool, bool) {
        (true, false)
    }
    fn discord_first(&self) -> bool {
        false
    }
    fn discord_link(&self) -> Option<String> {
        None
    }
}

pub struct Store;
impl SaveState for Store {
    fn player_name(&self) -> String {
        "Ysolde".into()
    }
    fn most_recent_character(&self) -> Option<String> {
        Some("Ysolde".into())
    }
    fn saves(&self, _: &str) -> Vec<SaveRow> {
        let names = ["Before the Mages Guild", "Quicksave", "Privateer's Hold", "Daggerfall docks"];
        names
            .iter()
            .enumerate()
            .map(|(i, n)| SaveRow { key: i as i64 + 3, name: (*n).into(), real_time: i as f64 })
            .collect()
    }
    fn characters(&self) -> Vec<String> {
        vec!["Ysolde".into(), "Brand".into()]
    }
    fn info(&self, _: i64) -> Option<SaveInfo> {
        Some(SaveInfo {
            version: 2,
            real_time: "Friday, November 20, 2026".into(),
            game_time: "Morndas, 4 Rain's Hand".into(),
        })
    }
    fn screenshot(&self, _: i64) -> Option<Art> {
        None
    }
    fn has_classic(&self) -> bool {
        true
    }
}

pub struct Langs;
impl CreditsState for Langs {
    fn translations(&self) -> Vec<TranslationCredit> {
        vec![TranslationCredit {
            title: "Deutsch".into(),
            author: "Claude (Anthropic)".into(),
            what: "Machine translation by Claude, still being checked. Corrections from native speakers are welcome."
                .into(),
            terms: None,
            link: None,
        }]
    }
}

pub fn rows(text: &[&str]) -> Vec<BoxRow> {
    text.iter().map(|t| BoxRow::centred(*t)).collect()
}
