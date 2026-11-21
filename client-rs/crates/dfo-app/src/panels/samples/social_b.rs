//! Offline sample state for the DFO windows, from the crate's own example (examples/social_b.rs).
#![allow(dead_code, unused_imports, clippy::all)]

use dfo_assets::palette::DfPalette;
use dfo_assets::texture::TextureFile;
use dfo_ui::hud::Art;
use dfo_ui::image::bitmap_rgba;
use dfo_ui::native::draw_backdrop;
use dfo_ui::text::{draw_text, measure_text};
use dfo_ui::{Quad, Quads, FULL_UV};
use dfo_ui_social::loot_banner::{honour_entry, BannerEntry, LootBanners};
use dfo_ui_social::names::{HeardLine, NameLayer, NamePoint, PvpBar};
use dfo_ui_social::notices::*;
use dfo_ui_social::pickup::{FeedBand, HaulTone, HaulWords, PickupEntry, PickupFeed, Rarity};
use dfo_ui_social::profile_icons::{crest_image, icon_image, ICONS};

pub struct Board {
    pub tab_guild: bool,
}

pub fn note(id: &str, subject: &str, body: &str, from: &str, button: Option<&str>, is_new: bool) -> Card {
    Card {
        key: format!("note:{id}"),
        seal: Seal::Player,
        subject: subject.into(),
        body: body.into(),
        from: Some(from.into()),
        expires_at: Some(3.0 * 86_400.0),
        is_new,
        note: Some(Note { id: id.into(), button: button.map(Into::into), ..Note::default() }),
        ..Card::default()
    }
}

impl NoticeState for Board {
    fn town(&self) -> String {
        "Daggerfall".into()
    }
    fn board(&self) -> BoardRead {
        BoardRead {
            town: "Daggerfall".into(),
            rumour: vec!["They say the king's ghost walks the castle at night.".into()],
            bounty_line: true,
            gate: Some(("An Oblivion Gate stands".into(), "A gate has opened near Wayrest.".into())),
            sd: None,
            notices: vec![Card {
                key: "notice:1".into(),
                subject: "Server restart tonight".into(),
                body: "The realm restarts at 03:00 UTC for an update.".into(),
                from: Some("The developers".into()),
                ..Card::default()
            }],
            notes: Some(vec![
                note(
                    "p1",
                    "LFG Privateer's Hold",
                    "Two more for a crypt run tonight.\nBring cure disease.",
                    "Mack",
                    Some("party"),
                    true,
                ),
                note("p2", "Selling dwarven ingots", "Fair prices, ask in Trade.", "Ysolde", None, false),
            ]),
        }
    }
    fn notes_read(&self) -> NotesRead {
        NotesRead::Read
    }
    fn questlines(&self) -> Vec<Card> {
        vec![Card {
            key: "ql:1".into(),
            subject: "The Lost Heir".into(),
            body: "Find my son, last seen on the Wrothgarian road.".into(),
            from: Some("Lady Brisienna".into()),
            ..Card::default()
        }]
    }
    fn me(&self) -> Me {
        Me { can_pin: true, live: 1, max: 3, developer: true, moderator: false, registered: true }
    }
    fn shown(&self) -> [bool; 5] {
        [true, true, true, true, true]
    }
    fn work(&self) -> Option<WorkRead> {
        let writ = |kind: &str, poster: Option<&str>, goods: &str, state: &str, refused: Option<&str>| Writ {
            kind: kind.into(),
            poster: poster.map(Into::into),
            qty: 12,
            goods: goods.into(),
            pay: 1500,
            renown: 20,
            earns_merit: true,
            state: state.into(),
            expires_at: 5.0 * 3600.0,
            held: 40,
            carrying: false,
            refused: refused.map(Into::into),
        };
        Some(WorkRead {
            region: "Daggerfall".into(),
            filled: 1,
            max: 3,
            stale: false,
            writs: Some(Ok(vec![
                writ("court", None, "iron ingots", "open", None),
                writ("hall", Some("Fighters Guild"), "leather hides", "open", Some("Not enough in your Stores")),
                writ("member", Some("Mages Guild"), "nightshade", "mine", None),
            ])),
            crafts: Vec::new(),
            crafts_today: (0, 3),
            chapters: vec![ChapterCard {
                head: "Fighters Guild - Steady".into(),
                lines: vec!["Strength 52 of 100.".into(), "Your Merit here: 120 this week.".into()],
                acts: vec![],
            }],
            guide: vec![("What a chapter is".into(), "Every guild keeps a chapter in each region.".into())],
        })
    }
    fn posters(&self) -> Vec<Poster> {
        vec![Poster {
            card: note("p3", "Recruiting brave souls", "We raid weekly.", "Mack", Some("guild"), false),
            tag: "HND".into(),
            name: "The Hand".into(),
        }]
    }
    fn guild_board(&self) -> Option<Result<GuildBoard, GuildBoardEmpty>> {
        if !self.tab_guild {
            return None;
        }
        Some(Ok(GuildBoard {
            tag: "HND".into(),
            name: "The Hand".into(),
            notes: vec![note("g1", "Raid Saturday", "Meet at the hall at 20:00.", "Mack", None, false)],
            me: Me { can_pin: true, live: 0, max: 3, ..Me::default() },
        }))
    }
    fn word(&self) -> Option<(bool, String)> {
        None
    }
    fn now_s(&self) -> f64 {
        0.0
    }
}

pub fn sky(out: &mut Quads, w: f64, h: f64) {
    out.push(Quad { tex: None, x: 0.0, y: 0.0, w, h, uv: FULL_UV, color: [0.22, 0.27, 0.33, 1.0] });
    out.push(Quad { tex: None, x: 0.0, y: h * 0.62, w, h: h * 0.38, uv: FULL_UV, color: [0.18, 0.2, 0.12, 1.0] });
}
