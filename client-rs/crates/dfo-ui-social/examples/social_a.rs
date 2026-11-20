//! `cargo run -p dfo-ui-social --example social_a -- [out-dir] [version]`: the online talk screens with sample state,
//! drawn offscreen as `<out-dir>/social-<screen>-v<version>.png`: the chat shut and open (with the channel menu and a
//! roster row's menu), the social panel's Friends, Party and Letters tabs, the invitation toast, the party HUD with
//! real portraits, and the Companions page. Needs ARENA2 (`sh tools/fetch-data.sh`).
mod shared;
use dfo_assets::palette::DfPalette;
use dfo_ui::hud::Art;
use dfo_ui::image::load_cif_arts;
use dfo_ui::Quads;
use dfo_ui_social::chat::{
    fill, Channel, ChatLine, ChatPanel, ChatState, ChatTab, LineKind, Roster, RosterRow, RowAction, CHAT_TABS,
};
use dfo_ui_social::companions::{CompanionState, CompanionsPage, Crewman, Destination, Sheet, Standing, Sworn};
use dfo_ui_social::party::{draw_party, Effect, Mate, PartyHudState, Pose, Seat};
use dfo_ui_social::social::{
    Asker, BoxState, Friend, Invitation, Journey, Letter, MailState, Member, MemberPose, OpenLetter, Party,
    SocialPanel, SocialState, SocialTab,
};

struct Log {
    open: bool,
}
impl ChatState for Log {
    fn tabs(&self) -> Vec<ChatTab> {
        CHAT_TABS
            .iter()
            .map(|(id, label, hint)| ChatTab {
                id: id.to_string(),
                label: label.to_string(),
                hint: hint.to_string(),
                place: (*id == "region").then(|| "Daggerfall".into()),
                unread: match *id {
                    "trade" => 3,
                    "party" => 1,
                    _ => 0,
                },
                pings: u32::from(*id == "party"),
                shown: !matches!(*id, "lang" | "guild" | "lfg"),
            })
            .collect()
    }
    fn active(&self) -> String {
        "world".into()
    }
    fn lines(&self, tab: &str) -> Vec<ChatLine> {
        let l = |seq, time: &str, name: &str, text: &str| ChatLine {
            seq,
            tab: tab.into(),
            time: time.into(),
            id: format!("acct-{name}"),
            name: name.into(),
            text: text.into(),
            ..ChatLine::default()
        };
        match tab {
            "world" => vec![
                ChatLine { system: true, ..l(1, "19:58", "", "Welcome! Type /help for chat commands.") },
                l(2, "19:59", "Brisienna", "Anyone heading to Wayrest tonight?"),
                ChatLine { mine: true, ..l(3, "20:00", "Sir Mcmobdon", "I am, meet at the Rusty Relic.") },
                ChatLine { kind: LineKind::Me, ..l(4, "20:01", "Brisienna", "*nods and checks her map*") },
                ChatLine { kind: LineKind::Roll, ..l(5, "20:01", "Gortwog", "rolls 2d6+3: 11") },
                ChatLine { ping: true, ..l(6, "20:02", "Gortwog", "@Sir Mcmobdon bring the dwarven axe, we need it for the vault") },
                ChatLine { red: true, ..l(7, "20:03", "Server", "The server restarts in 10 minutes.") },
                l(8, "20:04", "Hilda", "This is a long line that wraps under its own name so the list shows how words flow onto a second row"),
            ],
            "trade" => vec![l(9, "20:05", "Merchant", "selling a dwarven axe")],
            _ => vec![],
        }
    }
    fn peek(&self) -> Vec<(ChatLine, f64)> {
        let mut out: Vec<(ChatLine, f64)> =
            self.lines("world").into_iter().rev().take(4).rev().map(|l| (l, 1.0)).collect();
        out[0].1 = 0.4;
        out
    }
    fn status(&self) -> String {
        if self.open {
            String::new()
        } else {
            "Online: 12 players".into()
        }
    }
    fn roster(&self) -> Option<Roster> {
        let row = |n: &str, me: bool, guild: &str| RosterRow {
            id: format!("acct-{n}-{guild}"),
            name: n.into(),
            me,
            guild: guild.into(),
        };
        let rows = vec![
            row("Brisienna", false, "<Blades>"),
            row("Gortwog", false, ""),
            row("Hilda", false, ""),
            row("Hilda", false, "<Mages>"),
            row("Sir Mcmobdon", true, ""),
            row("A very long character name indeed", false, ""),
        ];
        Some(Roster { all: rows.clone(), rows, total: 12, label: "Online".into() })
    }
    fn row_actions(&self, _peer: &str) -> Vec<RowAction> {
        vec![
            RowAction { label: "Add friend".into(), enabled: true, why: String::new() },
            RowAction { label: "Invite to party".into(), enabled: false, why: "the party is full".into() },
            RowAction { label: "Report".into(), enabled: true, why: String::new() },
        ]
    }
    fn channels(&self) -> Option<Vec<Channel>> {
        Some(vec![
            Channel {
                id: "trade".into(),
                name: "Trade".into(),
                hint: "Buying, selling and swapping".into(),
                joined: true,
            },
            Channel { id: "lfg".into(), name: "LFG".into(), hint: "Looking for a group".into(), joined: false },
        ])
    }
    fn social_pending(&self) -> Option<u32> {
        Some(2)
    }
    fn name_color(&self, id: &str) -> Option<[f64; 4]> {
        id.starts_with("acct-Brisienna").then_some([0x73 as f64 / 255.0, 1.0, 0x73 as f64 / 255.0, 1.0])
    }
}

struct Hub;
const NOW: f64 = 10_000_000.0;
impl SocialState for Hub {
    fn now(&self) -> f64 {
        NOW
    }
    fn me(&self) -> String {
        "me".into()
    }
    fn requests_in(&self) -> Vec<Asker> {
        vec![Asker { acct: "g".into(), name: "Gortwog".into() }]
    }
    fn requests_out(&self) -> Vec<Asker> {
        vec![Asker { acct: "h".into(), name: "Hilda".into() }]
    }
    fn friends(&self) -> Vec<Friend> {
        vec![
            Friend { acct: "b".into(), name: "Brisienna".into(), online: true, seen: None },
            Friend { acct: "c".into(), name: "Cyrus".into(), online: false, seen: Some(NOW - 300_000.0) },
            Friend { acct: "d".into(), name: "Dagoth".into(), online: false, seen: None },
        ]
    }
    fn in_my_party(&self, acct: &str) -> bool {
        acct == "b"
    }
    fn invite_state(&self, f: &Friend) -> (bool, String) {
        if !f.online {
            (false, "offline".into())
        } else if f.acct == "b" {
            (false, "already in your party".into())
        } else {
            (true, String::new())
        }
    }
    fn party(&self) -> Option<Party> {
        let m = |acct: &str, name: &str, online, pose: Option<MemberPose>| Member {
            acct: acct.into(),
            name: name.into(),
            online,
            pose,
        };
        let pose = |h, loc: &str| MemberPose { h, hm: 60.0, loc: loc.into(), level: Some(14) };
        Some(Party {
            leader: "me".into(),
            members: vec![
                m("me", "Sir Mcmobdon", true, Some(pose(60.0, "Daggerfall"))),
                m("b", "Brisienna", true, Some(pose(21.0, "Privateer's Hold"))),
                m("e", "Ebonheart", false, None),
            ],
        })
    }
    fn leads(&self) -> bool {
        true
    }
    fn can_lead(&self) -> bool {
        true
    }
    fn invites(&self) -> Vec<Invitation> {
        vec![Invitation {
            party: "p2".into(),
            from: "Gortwog".into(),
            members: vec!["Gortwog".into(), "Hilda".into()],
            expires: NOW + 98_000.0,
        }]
    }
    fn mentor_note(&self) -> String {
        "You are mentoring: your level counts as the party's.".into()
    }
    fn journey(&self) -> Option<Journey> {
        Some(Journey {
            leader_role: true,
            leader: "Sir Mcmobdon".into(),
            outdoors: true,
            hub: true,
            ..Journey::default()
        })
    }
}

struct Box1;
impl MailState for Box1 {
    fn state(&self) -> BoxState {
        BoxState::Ready
    }
    fn letters(&self) -> Vec<Letter> {
        vec![
            Letter {
                id: "1".into(),
                from: "Brisienna".into(),
                subject: "The Rusty Relic".into(),
                read: false,
                age: "5 min ago".into(),
                reply_ok: true,
            },
            Letter {
                id: "2".into(),
                from: "Developers".into(),
                subject: "Welcome to the beta".into(),
                read: true,
                age: "3 days ago".into(),
                reply_ok: false,
            },
        ]
    }
    fn max(&self) -> usize {
        50
    }
    fn opened(&self, id: &str) -> Option<OpenLetter> {
        let l = self.letters().into_iter().find(|l| l.id == id)?;
        Some(OpenLetter {
            letter: l,
            title: Some("Agent of the Blades".into()),
            body: "Meet me at the Rusty Relic.\nCome alone.".into(),
        })
    }
}

struct Hud {
    faces: Vec<Art>,
}
impl PartyHudState for Hud {
    fn seats(&self) -> Vec<Seat> {
        let pose = |h: f64, loc: &str, px| Pose {
            h,
            hm: 60.0,
            f: 40.0,
            fm: 50.0,
            m: 10.0,
            mm: 30.0,
            loc: loc.into(),
            px,
            ..Pose::default()
        };
        vec![
            Seat {
                acct: "b".into(),
                name: "Brisienna".into(),
                online: true,
                pose: Some(pose(21.0, "Daggerfall", 1)),
                face: self.faces.first().copied(),
                hit: true,
                effects: vec![
                    Effect { word: "Shield".into(), rounds: Some(4), debuff: false },
                    Effect { word: "Poison".into(), rounds: Some(2), debuff: true },
                ],
                ..Seat::default()
            },
            Seat {
                acct: "g".into(),
                name: "Gortwog gro-Nagorm the Elder".into(),
                online: true,
                pose: Some(Pose { kind: 1, ..pose(58.0, "Privateer's Hold", 9) }),
                face: self.faces.get(1).copied(),
                ..Seat::default()
            },
            Seat { acct: "n".into(), name: "Newcomer".into(), online: true, pose: None, ..Seat::default() },
            Seat {
                acct: "e".into(),
                name: "Ebonheart".into(),
                online: false,
                seen: Some(NOW - 7_200_000.0),
                face: self.faces.get(2).copied(),
                ..Seat::default()
            },
        ]
    }
    fn size(&self) -> usize {
        5
    }
    fn leader(&self) -> String {
        "b".into()
    }
    fn here(&self) -> Option<Pose> {
        Some(Pose { px: 1, ..Pose::default() })
    }
    fn mates(&self) -> Vec<Mate> {
        vec![Mate {
            key: "m1".into(),
            name: "Hilda Moyle".into(),
            role: "Bosun".into(),
            h: 12.0,
            hm: 40.0,
            ..Mate::default()
        }]
    }
    fn now(&self) -> f64 {
        NOW
    }
}

struct Retinue;
impl CompanionState for Retinue {
    fn with_you(&self) -> Vec<Sworn> {
        vec![Sworn {
            id: "r1".into(),
            name: "Grubnak".into(),
            rank: "II".into(),
            mood: Some("Loyal hound".into()),
            kind: Some("Orc".into()),
            standing: Standing::With,
            health: Some((31.0, 40.0)),
            loyalty: Some((72, "Loyal".into())),
            art: Some("Its art: a war cry that steadies you".into()),
            stars: "Level 4 - 2 stars to set".into(),
            stars_left: true,
            carries: 2,
            ..Sworn::default()
        }]
    }
    fn away(&self) -> Vec<Sworn> {
        vec![Sworn {
            id: "r2".into(),
            name: "Vex".into(),
            rank: "I".into(),
            kind: Some("Nightblade".into()),
            standing: Standing::Resting,
            away_line: "Recovering - 5 hours".into(),
            stars: "Level 2 - no stars to set yet".into(),
            call_refusal: Some("It is still hurt".into()),
            ..Sworn::default()
        }]
    }
    fn crew(&self) -> Vec<Crewman> {
        vec![Crewman { name: "Hilda Moyle".into(), role: "Bosun".into() }]
    }
    fn used(&self) -> usize {
        2
    }
    fn retinue(&self) -> usize {
        2
    }
    fn ventures(&self) -> Vec<(String, String, String)> {
        vec![("plunder".into(), "Plunder".into(), "gold and goods".into())]
    }
    fn destinations(&self, _id: &str) -> Vec<Destination> {
        vec![
            Destination { key: "skyrim".into(), line: "Skyrim - 3 days, danger II".into(), odds: "Fair 45%".into() },
            Destination { key: "elsweyr".into(), line: "Elsweyr - 5 days, danger IV".into(), odds: "Poor 20%".into() },
        ]
    }
    fn has_stars(&self) -> bool {
        true
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let dir = args.next().unwrap_or_else(|| "/home/user/wt2/reports".into());
    let ver = args.next().unwrap_or_else(|| "1".into());
    let mut kit = shared::Kit::new()?;
    let (w, h) = (shared::W as f64, shared::H as f64);
    let world = |q: &mut Quads| fill(q, [0.0, 0.0, w, h], [0.22, 0.27, 0.3, 1.0]);
    let pal = DfPalette::from_file(&kit.read("ART_PAL.COL").ok_or("no ART_PAL.COL")?, "ART_PAL.COL")?;
    let mut faces = Vec::new();
    for (name, rec) in [("FACE00I0.CIF", 3), ("FACE04I0.CIF", 1), ("FACE02I0.CIF", 5)] {
        let read = |n: &str| kit.read(n);
        let mut ups = Vec::new();
        let arts = load_cif_arts(&read, &pal, name, &mut |p| {
            ups.push(p.clone());
            dfo_ui::TexId(0)
        })?;
        let pic = &ups[rec.min(arts.len() - 1)];
        let tex = kit.upload(pic);
        faces.push(Art { tex, w: pic.width as f64, h: pic.height as f64 });
    }
    let mut shots: Vec<(String, Quads)> = Vec::new();

    let mut chat = ChatPanel::default();
    let mut q = Quads::new();
    world(&mut q);
    chat.draw(&mut q, &Log { open: false }, &kit.f3, w, h);
    shots.push(("chat-closed".into(), q));
    chat.open = true;
    chat.input = "On my way, give me a minute".into();
    let mut q = Quads::new();
    world(&mut q);
    chat.draw(&mut q, &Log { open: true }, &kit.f3, w, h);
    shots.push(("chat-open".into(), q));
    chat.channels_open = true;
    chat.menu_for = Some("acct-Gortwog-".into());
    chat.input.clear();
    let mut q = Quads::new();
    world(&mut q);
    chat.draw(&mut q, &Log { open: true }, &kit.f3, w, h);
    shots.push(("chat-menus".into(), q));
    chat.channels_open = false;
    chat.menu_for = None;
    chat.search = "hil".into();
    let mut q = Quads::new();
    world(&mut q);
    chat.draw(&mut q, &Log { open: true }, &kit.f3, w, h);
    shots.push(("chat-search".into(), q));

    for (tab, name) in [(SocialTab::Friends, "friends"), (SocialTab::Party, "party"), (SocialTab::Letters, "letters")] {
        let mut p = SocialPanel::default();
        p.tab = tab;
        let mut q = Quads::new();
        p.draw(&mut q, &Hub, Some(&Box1), true, w, h, &kit.f3);
        shots.push((format!("social-{name}"), q));
    }
    let mut p = SocialPanel::default();
    p.write_to(Some(("Brisienna", "Re: The Rusty Relic", Some("b"))));
    p.type_text("I will be there.\nBring the map.");
    let mut q = Quads::new();
    p.draw(&mut q, &Hub, Some(&Box1), true, w, h, &kit.f3);
    shots.push(("social-write".into(), q));
    let mut q = Quads::new();
    world(&mut q);
    p.draw_toast(&mut q, &Hub, w, h, &kit.f3);
    shots.push(("social-toast".into(), q));

    let hud = Hud { faces };
    let mut q = Quads::new();
    world(&mut q);
    draw_party(&mut q, &hud, &kit.f3, w, false);
    shots.push(("partyhud".into(), q));

    let mut page = CompanionsPage::default();
    page.sheet = Some(("r1".into(), Sheet::Errand));
    let mut q = Quads::new();
    page.draw(&mut q, &Retinue, w, h, &kit.f3);
    shots.push(("companions".into(), q));

    for (name, q) in shots {
        kit.shoot(&format!("{dir}/social-{name}-v{ver}.png"), &q)?;
    }
    Ok(())
}
