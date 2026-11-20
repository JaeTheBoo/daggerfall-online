//! The online overlays and the notice board match the JS (conformance/assets/social_b.mjs): the title, glyph, aura
//! and icon tables, the bubble and cone laws, the pickup feed's and the loot banners' queues and layouts, and the
//! notice board's words and card order. The notice window's presses are checked on a synthetic font.
use dfo_assets::fnt::{FntFile, FntGlyph};
use dfo_ui::page::{CONTENT, ROW_H};
use dfo_ui::text::Font;
use dfo_ui::TexId;
use dfo_ui_social::badge::{aura, gradient_at, title_badge, GLYPHS, TITLES};
use dfo_ui_social::loot_banner::{banner_layout, honour_entry, BannerEntry, BannerQueue};
use dfo_ui_social::names::{bubble_alpha, bubble_said, name_cone_step, name_cone_target, BUBBLE_MS};
use dfo_ui_social::notices::*;
use dfo_ui_social::pickup::{
    pickup_card_text, pickup_count_text, pickup_feed_layout, PickupEntry, PickupQueue, Rarity,
};
use dfo_ui_social::profile_icons::{icon_text, Bezel, ICONS};
use serde_json::Value;

fn fixture() -> Option<Value> {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/social_b.json");
    let text = std::fs::read_to_string(p).ok()?;
    Some(serde_json::from_str(&text).expect("fixture is JSON"))
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::INFINITY)
}

fn rgba(v: &Value) -> Option<[f64; 4]> {
    v.as_array().map(|a| [f(&a[0]), f(&a[1]), f(&a[2]), f(&a[3])])
}

fn close(a: Option<[f64; 4]>, b: Option<[f64; 4]>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-3),
        (None, None) => true,
        _ => false,
    }
}

#[test]
fn badge_tables_match_the_js() {
    let Some(fx) = fixture() else { return };
    let b = &fx["badges"];
    let titles = b["titles"].as_array().unwrap();
    assert_eq!(titles.len(), TITLES.len());
    for t in titles {
        let key = t[0].as_str().unwrap();
        let badge = title_badge(key, None).unwrap_or_else(|| panic!("{key} missing"));
        assert_eq!(badge.text, t[1].as_str().unwrap(), "{key}");
        assert!(close(badge.def.rgba, rgba(&t[2])), "{key} colour");
        let stops: Vec<[f64; 4]> = t[3].as_array().unwrap().iter().filter_map(rgba).collect();
        assert_eq!(stops.len(), badge.def.gradient.len(), "{key} gradient");
        assert!(stops.iter().zip(badge.def.gradient).all(|(a, b)| close(Some(*a), Some(*b))), "{key} stops");
        assert!(close(badge.def.edge, rgba(&t[4])), "{key} edge");
    }
    let glyphs = b["glyphs"].as_array().unwrap();
    assert_eq!(glyphs.len(), GLYPHS.len());
    for (g, def) in glyphs.iter().zip(GLYPHS) {
        assert_eq!((g[0].as_str().unwrap(), g[1].as_str().unwrap()), (def.key, def.mark));
        assert!(close(def.rgba, rgba(&g[2])), "{}", def.key);
    }
    let all: Vec<&str> = GLYPHS.iter().rev().map(|g| g.key).collect();
    assert_eq!(dfo_ui_social::badge::glyph_marks(&all), b["order"].as_str().unwrap());
    for a in b["auras"].as_array().unwrap() {
        let (words, paint) = aura(a[0].as_str().unwrap()).unwrap();
        assert_eq!((words, paint), (a[1].as_str().unwrap(), a[2].as_str().unwrap()));
    }
    let pen = title_badge("penitent", None).unwrap();
    for g in b["gradient"].as_array().unwrap() {
        assert!(close(gradient_at(pen.def.gradient, f(&g[0])), rgba(&g[1])));
    }
}

#[test]
fn icons_match_the_js() {
    let Some(fx) = fixture() else { return };
    for i in fx["icons"].as_array().unwrap() {
        let key = i[0].as_str().unwrap();
        assert_eq!(icon_text(key), i[1].as_str(), "{key}");
        let Some(def) = ICONS.iter().find(|d| d.key == key) else {
            assert!(i[2].is_null(), "{key} has a drawing the port lacks");
            continue;
        };
        let hex = |v: &Value| u32::from_str_radix(v.as_str().unwrap().trim_start_matches('#'), 16).unwrap();
        assert_eq!(def.field, [hex(&i[2][0]), hex(&i[2][1])], "{key}");
        let bezel = match i[3].as_str().unwrap() {
            "iron" => Bezel::Iron,
            "brass" => Bezel::Brass,
            "gold" => Bezel::Gold,
            "obsidian" => Bezel::Obsidian,
            _ => Bezel::Silver,
        };
        assert_eq!(def.bezel, bezel, "{key}");
    }
}

#[test]
fn name_laws_match_the_js() {
    let Some(fx) = fixture() else { return };
    let n = &fx["names"];
    assert_eq!(f(&n["consts"][0]), BUBBLE_MS);
    for a in n["alpha"].as_array().unwrap() {
        assert!((bubble_alpha(f(&a[0]), BUBBLE_MS) - f(&a[1])).abs() < 1e-9, "{a}");
    }
    for t in n["text"].as_array().unwrap() {
        assert_eq!(bubble_said(t[0].as_str().unwrap()), t[1].as_str().unwrap());
    }
    for c in n["cone"].as_array().unwrap() {
        assert!((name_cone_target(c[0].as_f64(), false) - f(&c[1])).abs() < 1e-9, "{c}");
    }
    for s in n["step"].as_array().unwrap() {
        assert!((name_cone_step(Some(f(&s[0])), f(&s[1]), f(&s[2])) - f(&s[3])).abs() < 1e-9, "{s}");
    }
}

#[test]
fn pickup_feed_matches_the_js() {
    let Some(fx) = fixture() else { return };
    let p = &fx["pickups"];
    for w in p["words"].as_array().unwrap() {
        let (gold, name, count) = (w[0].as_bool().unwrap(), w[1].as_str().unwrap(), w[2].as_u64().unwrap() as u32);
        assert_eq!(pickup_card_text(gold, name, count), w[3].as_str().unwrap());
        assert_eq!(pickup_count_text(gold, count), w[4].as_str().unwrap());
    }
    let mut q = PickupQueue::default();
    for s in p["steps"].as_array().unwrap() {
        let now = f(&s[1]);
        if s[0] == "push" {
            let list = s[2].as_array().unwrap().iter().map(|e| PickupEntry {
                key: e["key"].as_str().unwrap().into(),
                name: e["key"].as_str().unwrap().into(),
                count: e["count"].as_u64().unwrap() as u32,
                ..PickupEntry::default()
            });
            q.push(list.collect(), now);
        } else {
            q.tick(now);
        }
        let got: Vec<(String, u32, u32, bool)> =
            q.standing(now).into_iter().map(|c| (c.entry.key, c.entry.count, c.bumps, c.fading)).collect();
        let want: Vec<(String, u32, u32, bool)> = s[3]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| {
                (
                    c[0].as_str().unwrap().into(),
                    c[1].as_u64().unwrap() as u32,
                    c[2].as_u64().unwrap() as u32,
                    c[3].as_bool().unwrap(),
                )
            })
            .collect();
        assert_eq!(got, want, "{s}");
    }
    for l in p["layouts"].as_array().unwrap() {
        let heights: Vec<f64> = l[3].as_array().unwrap().iter().map(f).collect();
        let base = l[0].as_f64().unwrap_or(f64::NAN);
        let got = pickup_feed_layout(base, f(&l[1]), f(&l[2]), &heights, f(&l[4]));
        assert_eq!(got, (f(&l[5]["top"]), l[5]["shown"].as_u64().unwrap() as usize), "{l}");
    }
}

#[test]
fn loot_banners_match_the_js() {
    let Some(fx) = fixture() else { return };
    let b = &fx["banners"];
    let mut q = BannerQueue::default();
    for s in b["steps"].as_array().unwrap() {
        if s[0] == "push" {
            let list = s[1].as_array().unwrap().iter().map(|e| {
                let tier = Rarity::from_key(e["tier"].as_str().unwrap()).unwrap();
                let mut x = BannerEntry::item(e["key"].as_str().unwrap(), tier, "n", "k", "", 1);
                x.big = e["big"].as_bool().unwrap();
                x
            });
            q.push(list.collect());
        } else {
            let held = s[1][1].as_bool().unwrap();
            q.tick(f(&s[1][0]), &|_| held);
        }
        let got: Vec<(String, u32, u32, Option<f64>)> =
            q.standing().iter().map(|c| (c.entry.key.clone(), c.entry.count, c.bumps, c.out_ms)).collect();
        let want: Vec<(String, u32, u32, Option<f64>)> = s[2]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| {
                (
                    c[0].as_str().unwrap().into(),
                    c[1].as_u64().unwrap() as u32,
                    c[2].as_u64().unwrap() as u32,
                    c[3].as_f64(),
                )
            })
            .collect();
        assert_eq!(got, want, "{s}");
        let pending: Vec<(String, u32)> = q.pending().iter().map(|c| (c.entry.key.clone(), c.entry.count)).collect();
        let want: Vec<(String, u32)> = s[3]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| (c[0].as_str().unwrap().into(), c[1].as_u64().unwrap() as u32))
            .collect();
        assert_eq!(pending, want, "{s}");
    }
    for l in b["layouts"].as_array().unwrap() {
        let notice = l[1].as_array().map(|n| (f(&n[0]), f(&n[1])));
        let heights: Vec<f64> = l[3].as_array().unwrap().iter().map(f).collect();
        let got = banner_layout(f(&l[0]), notice, f(&l[2]), &heights, 10.0, 8.0);
        assert_eq!(got, (f(&l[4]["top"]), l[4]["shown"].as_u64().unwrap() as usize), "{l}");
    }
    for h in b["honours"].as_array().unwrap() {
        let got = honour_entry(h[0] == "aura", h[1].as_str().unwrap());
        match h[2].as_array() {
            None => assert!(got.is_none(), "{h}"),
            Some(w) => {
                let e = got.unwrap();
                assert_eq!(
                    (e.name.as_str(), e.kicker.as_str(), e.sub.as_str()),
                    (w[0].as_str().unwrap(), w[1].as_str().unwrap(), w[2].as_str().unwrap())
                );
                assert_eq!(e.tier, Some(Rarity::Gilded));
                assert!(close(e.honour.unwrap().rgba, rgba(&w[4])), "{h}");
            }
        }
    }
}

#[test]
fn board_words_match_the_js() {
    let Some(fx) = fixture() else { return };
    let b = &fx["board"];
    let read = BoardRead {
        town: "Daggerfall".into(),
        rumour: vec![" The king is ill. ".into(), "".into(), "Rats.".into()],
        bounty_line: true,
        gate: Some(("Gate".into(), "A gate.".into())),
        sd: Some(("Deep".into(), "Found.".into())),
        notices: vec![Card { key: "notice:n1".into(), subject: "Patch".into(), body: "b".into(), ..Card::default() }],
        notes: Some(vec![]),
    };
    let (news, _) = notice_cards(&read);
    let want: Vec<&Value> =
        b["cards"].as_array().unwrap().iter().filter(|c| !c[0].as_str().unwrap().starts_with("note:")).collect();
    assert_eq!(news.len(), want.len());
    for (c, w) in news.iter().zip(want) {
        let seal = match w[1].as_str().unwrap() {
            "town" => Seal::Town,
            "bounty" => Seal::Bounty,
            _ => Seal::Server,
        };
        assert_eq!(
            (c.key.as_str(), c.seal, c.subject.as_str(), c.body.as_str()),
            (w[0].as_str().unwrap(), seal, w[2].as_str().unwrap(), w[3].as_str().unwrap())
        );
    }
    for l in b["left"].as_array().unwrap() {
        assert_eq!(time_left_text(1_000_000.0 + f(&l[0]), 1_000_000.0), l[1].as_str().unwrap());
    }
    for s in b["snippet"].as_array().unwrap() {
        assert_eq!(snippet_of(s[0].as_str().unwrap(), 4), s[1].as_str().unwrap());
    }
    for (k, seal) in [
        ("town", Seal::Town),
        ("bounty", Seal::Bounty),
        ("server", Seal::Server),
        ("player", Seal::Player),
        ("guild", Seal::Guild),
    ] {
        assert_eq!(b["seals"][k].as_str().unwrap(), seal.words());
    }
    let w = &b["words"];
    for (k, mine) in [
        ("reading", words::READING),
        ("stale", words::STALE),
        ("closed", words::CLOSED),
        ("slow", words::SLOW),
        ("noNotes", words::NO_NOTES),
        ("news", words::NEWS),
        ("notes", words::NOTES),
        ("writsShut", words::WRITS_SHUT),
        ("writsSlow", words::WRITS_SLOW),
        ("writsReading", words::WRITS_READING),
        ("noRecruits", words::NO_RECRUITS),
        ("hidden", words::HIDDEN),
        ("guestAnswer", words::GUEST_ANSWER),
        ("pinTip", words::PIN_TIP),
        ("noticeTip", words::NOTICE_TIP),
    ] {
        assert_eq!(w[k].as_str().unwrap(), mine, "{k}");
    }
    assert_eq!(b["writsNone"].as_str().unwrap(), words::writs_none("Wayrest"));
    let empty =
        [GuildBoardEmpty::NoGuild, GuildBoardEmpty::Shut, GuildBoardEmpty::Slow, GuildBoardEmpty::None("HND".into())];
    for (e, w) in empty.iter().zip(b["guildEmpty"].as_array().unwrap()) {
        assert_eq!(e.words(), w.as_str().unwrap());
    }
    let law = &b["law"];
    let days: Vec<u32> = law["days"].as_array().unwrap().iter().map(|d| d.as_u64().unwrap() as u32).collect();
    assert_eq!(days, NOTE_DAYS);
    assert_eq!(law["noticeDays"].as_u64().unwrap() as u32, NOTICE_DAYS_MAX);
    assert_eq!(law["subject"].as_u64().unwrap() as usize, NOTE_SUBJECT_MAX);
    assert_eq!(law["body"].as_u64().unwrap() as usize, NOTE_BODY_MAX);
    assert_eq!(law["lines"].as_u64().unwrap() as usize, NOTE_LINES_MAX);
    for (bt, mine) in law["buttons"].as_array().unwrap().iter().zip(NOTE_BUTTONS) {
        assert_eq!((bt[0].as_str().unwrap(), bt[1].as_str().unwrap()), mine);
    }
    assert_eq!(law["bounty"].as_str().unwrap(), BOUNTY_BOARD_LINE);
    assert_eq!(b["guideTitle"].as_str().unwrap(), CHAPTER_GUIDE_TITLE);
}

fn font() -> Font {
    let glyphs = vec![FntGlyph { width: 5, data: vec![] }; 240];
    Font { fnt: FntFile { fixed_width: 6, fixed_height: 7, glyphs }, tex: TexId(0) }
}

struct Board {
    me: Me,
}

impl NoticeState for Board {
    fn town(&self) -> String {
        "Daggerfall".into()
    }
    fn board(&self) -> BoardRead {
        let note = Note { id: "p1".into(), button: Some("party".into()), ..Note::default() };
        let card = Card {
            key: "note:p1".into(),
            seal: Seal::Player,
            subject: "LFG".into(),
            body: "Crypt run tonight.".into(),
            from: Some("Mack".into()),
            note: Some(note),
            ..Card::default()
        };
        BoardRead { town: "Daggerfall".into(), notes: Some(vec![card]), ..BoardRead::default() }
    }
    fn notes_read(&self) -> NotesRead {
        NotesRead::Read
    }
    fn me(&self) -> Me {
        self.me
    }
    fn shown(&self) -> [bool; 5] {
        [true, true, false, true, false]
    }
    fn now_s(&self) -> f64 {
        0.0
    }
}

#[test]
fn notice_window_presses() {
    let font = font();
    let me = Me { can_pin: true, live: 0, max: 3, registered: true, ..Me::default() };
    let s = Board { me };
    let mut w = NoticeWindow::default();
    let y = |r: usize| CONTENT[1] + r as f64 * ROW_H + 2.0;
    let right = CONTENT[0] + CONTENT[2] - 4.0;
    assert_eq!(w.tabs(&s), [NoticeTab::Notices, NoticeTab::Work, NoticeTab::Market, NoticeTab::Guilds]);
    // the head line "1 note pinned here - yours up: 0 of 3" answers nothing; "Pin a note" under it opens the form
    assert_eq!(w.click(&s, &font, right, y(0)), NoticeIntent::None);
    assert_eq!(w.click(&s, &font, right, y(1)), NoticeIntent::View);
    assert_eq!(w.view, NoticeView::Pin);
    assert_eq!(w.click(&s, &font, CONTENT[0] + 10.0, y(2)), NoticeIntent::Edit(Field::Subject));
    assert_eq!(w.key_down(&s, &font, "Escape"), NoticeIntent::View);
    assert_eq!(w.view, NoticeView::Board);
    // head, Pin a note, Players' notes (1), the note's subject: opens it large
    assert_eq!(w.click(&s, &font, CONTENT[0] + 10.0, y(3)), NoticeIntent::View);
    assert!(matches!(&w.view, NoticeView::Read(c) if c.key == "note:p1"));
    // the head line, subject, body, meta, then its answer and, past a blank row, Report
    assert_eq!(w.click(&s, &font, right, y(4)), NoticeIntent::Answer("note:p1".into()));
    assert_eq!(w.click(&s, &font, right, y(6)), NoticeIntent::Report("note:p1".into()));
    assert_eq!(w.key_down(&s, &font, "Escape"), NoticeIntent::View);
    assert_eq!(w.key_down(&s, &font, "Escape"), NoticeIntent::Close);
    // the Market tab is another screen's
    assert_eq!(w.click(&s, &font, 10.0, 15.0 + 2.0 * 11.0 + 2.0), NoticeIntent::Tab(NoticeTab::Market));
}
