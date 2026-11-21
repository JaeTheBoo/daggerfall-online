//! `cargo run -p dfo-ui-social --example social_b -- [out-dir] [version]`: the online overlays and the notice board with
//! sample state, drawn offscreen as `social-<screen>-<version>.png` (names, pickup feed, loot banners, profile icons,
//! and the notice board's board, read, pin, work and guilds views). Needs ARENA2 (`sh tools/fetch-data.sh`).
mod shared;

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

struct Board {
    tab_guild: bool,
}

fn note(id: &str, subject: &str, body: &str, from: &str, button: Option<&str>, is_new: bool) -> Card {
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

fn icon(kit: &shared::Kit, pal: &DfPalette, archive: i32, record: i32) -> Option<(dfo_ui::image::UiImage, f64, f64)> {
    let name = format!("TEXTURE.{archive:03}");
    let bytes = kit.read(&name)?;
    let tex = TextureFile::load(&bytes, &name, Some(pal.clone())).ok()?;
    let bmp = tex.bitmap(record, 0).ok()??;
    let pic = bitmap_rgba(&bmp, pal, Some(0));
    let (w, h) = (pic.width as f64, pic.height as f64);
    Some((pic, w, h))
}

fn sky(out: &mut Quads, w: f64, h: f64) {
    out.push(Quad { tex: None, x: 0.0, y: 0.0, w, h, uv: FULL_UV, color: [0.22, 0.27, 0.33, 1.0] });
    out.push(Quad { tex: None, x: 0.0, y: h * 0.62, w, h: h * 0.38, uv: FULL_UV, color: [0.18, 0.2, 0.12, 1.0] });
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let dir = args.next().unwrap_or_else(|| "/home/user/wt2/reports".into());
    let ver = args.next().unwrap_or_else(|| "v1".into());
    let mut kit = shared::Kit::new()?;
    let pal = DfPalette::from_file(&kit.read("ART_PAL.COL").ok_or("no ART_PAL.COL")?, "ART_PAL.COL")?;
    let mut arts = Vec::new();
    for (a, r) in [(234, 12), (216, 4), (245, 3), (210, 6)] {
        if let Some((pic, w, h)) = icon(&kit, &pal, a, r) {
            arts.push(Art { tex: kit.upload(&pic), w, h });
        }
    }
    let (w, h) = (shared::W as f64, shared::H as f64);
    let path = |n: &str| format!("{dir}/social-{n}-{ver}.png");

    // the names over three peers, one speaking, one flagged for PvP
    let mut layer = NameLayer::default();
    layer.hear(&HeardLine {
        id: "p1".into(),
        text: "Anyone up for Privateer's Hold? Need a healer and one more blade.".into(),
        at: 0.0,
        ..HeardLine::default()
    });
    let points = vec![
        NamePoint {
            id: "p1".into(),
            name: "Mack".into(),
            x: 260.0,
            y: 300.0,
            scale: 1.0,
            renown: Some(12),
            guild_tag: Some("HND".into()),
            title: Some("founder".into()),
            glyphs: vec!["sprout".into(), "mod".into()],
            ribbon: Some(([0.6, 0.1, 0.1, 1.0], [0.9, 0.75, 0.3, 1.0])),
            ..NamePoint::default()
        },
        NamePoint {
            id: "p2".into(),
            name: "Ysolde".into(),
            x: 560.0,
            y: 330.0,
            scale: 0.8,
            title: Some("shadowfang".into()),
            house: Some("\u{2620} Ysolde II of House Hlaalu".into()),
            ..NamePoint::default()
        },
        NamePoint {
            id: "p3".into(),
            name: "Grimkell".into(),
            x: 800.0,
            y: 380.0,
            scale: 0.6,
            renown: Some(40),
            bar: Some(PvpBar { health: 15.0, shield: 60.0 }),
            skull: true,
            title: Some("penitent".into()),
            ..NamePoint::default()
        },
    ];
    let mut q = Quads::new();
    sky(&mut q, w, h);
    let party = |id: &str| (id == "p1").then_some([0.45, 0.85, 0.45, 1.0]);
    layer.draw(&mut q, &kit.f3, &points, 1000.0, 2.0, &party);
    kit.shoot(&path("names"), &q)?;

    // the pickup feed: a gold purse, a bumped stack, a rare piece and a gather's haul card
    let mut feed = PickupFeed::default();
    let mut dagger = PickupEntry::item("Dwarven Dagger", Some(Rarity::Rare), 1);
    dagger.icon = arts.first().copied();
    let mut arrows = PickupEntry::item("Arrow", None, 12);
    arrows.icon = arts.get(1).copied();
    feed.push(vec![PickupEntry::gold(40), arrows.clone()], 0.0);
    feed.push(vec![dagger, arrows], 500.0);
    let haul = PickupEntry {
        key: "haul:iron".into(),
        count: 3,
        icon: arts.get(3).copied(),
        haul: Some(HaulWords {
            tone: HaulTone::Stores,
            head: "Mining".into(),
            plus: "+3".into(),
            name: "Iron Ore".into(),
            sub: "41 in Stores".into(),
            row: Some(("+24 XP".into(), 0.6, "Rank 7".into())),
            ..HaulWords::default()
        }),
        ..PickupEntry::default()
    };
    feed.push(vec![haul], 900.0);
    let mut q = Quads::new();
    sky(&mut q, w, h);
    let band = FeedBand { centre_x: w / 2.0, base: h * 0.73 - 120.0, upper: h / 2.0 + 30.0, lower: h - 40.0 };
    feed.draw(&mut q, &kit.f3, band, 1000.0, 1.0);
    kit.shoot(&path("pickup"), &q)?;

    // the loot banners: a Rare, an exalted Legendary on a first find, and an honour
    let mut banners = LootBanners::default();
    let mut rare = BannerEntry::item("i1", Rarity::Rare, "Elven Longsword of Frost", "Rare", "Longsword", 1);
    rare.icon = arts.first().copied();
    let mut leg = BannerEntry::item("i2", Rarity::Legendary, "Dwarven Cuirass", "Legendary", "Cuirass", 2);
    leg.icon = arts.get(2).copied();
    (leg.exalted, leg.codex) = (true, true);
    banners.queue.push(vec![rare, leg, honour_entry(false, "penitent").unwrap()]);
    let mut q = Quads::new();
    sky(&mut q, w, h);
    // the first frame lands them; the slide in runs over the next
    banners.frame(&mut Quads::new(), &kit.f3, 16.0, w, h, 1.0, None, &|_| true);
    banners.frame(&mut q, &kit.f3, 400.0, w, h, 1.0, None, &|_| true);
    kit.shoot(&path("lootbanner"), &q)?;

    // the profile icons in a row, the guild crest last
    let mut q = Quads::new();
    sky(&mut q, w, h);
    let mut tiles: Vec<(dfo_ui::TexId, &str)> =
        ICONS.iter().map(|d| (kit.upload(&icon_image(d, 64)), d.text)).collect();
    tiles.push((kit.upload(&crest_image(0x8a1c1c, 0xe0b040, 64)), "Guild Crest"));
    for (i, (tex, words)) in tiles.into_iter().enumerate() {
        let (cx, y) = (96.0 + (i % 6) as f64 * 154.0, 40.0 + (i / 6) as f64 * 130.0);
        q.push(Quad { tex: Some(tex), x: cx - 32.0, y, w: 64.0, h: 64.0, uv: FULL_UV, color: [1.0; 4] });
        let tw = measure_text(&kit.f3.fnt, words) * 2.0;
        draw_text(&mut q, &kit.f3, words, (cx - tw / 2.0).round(), y + 72.0, 2.0, [0.91, 0.89, 0.85, 1.0]);
    }
    kit.shoot(&path("icons"), &q)?;

    // the notice board's views
    let board = Board { tab_guild: true };
    let mut win = NoticeWindow::default();
    let shots: Vec<(&str, NoticeTab, NoticeView)> = vec![
        ("notice-board", NoticeTab::Notices, NoticeView::Board),
        ("notice-read", NoticeTab::Notices, NoticeView::Read(Box::new(board.board().notes.unwrap()[0].clone()))),
        ("notice-pin", NoticeTab::Notices, NoticeView::Pin),
        ("notice-work", NoticeTab::Work, NoticeView::Board),
        ("notice-guilds", NoticeTab::Guilds, NoticeView::Board),
    ];
    win.draft.subject = "LFG Privateer's Hold".into();
    win.draft.body = "Two more for a crypt run tonight.".into();
    win.draft.button = Some(0);
    for (name, tab, view) in shots {
        (win.tab, win.view) = (tab, view);
        let mut q = Quads::new();
        draw_backdrop(&mut q, w, h, [0.0, 0.0, 0.0, 1.0]);
        win.draw(&mut q, &board, w, h, &kit.f3);
        kit.shoot(&path(name), &q)?;
    }
    Ok(())
}
