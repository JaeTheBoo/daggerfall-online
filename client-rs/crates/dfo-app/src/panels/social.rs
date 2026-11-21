//! dfo-ui-social's windows in the app: the chat, the social panel, the companions page, the notice board with its
//! Market and Seat tabs, the Sigil Broker, the stable, the family window, the account card, the save window, the
//! credits and character creation. Each reads its state from the [`Feed`] and answers its presses as requests.

use dfo_intent::Player;
use dfo_ui::image::UiImage;
use dfo_ui::{Quads, TexId};
use dfo_ui_social::account::{AccountCard, AccountRequest};
use dfo_ui_social::broker::{BrokerIntent, BrokerWindow};
use dfo_ui_social::chargen::{ChargenRequest, ChargenScreen};
use dfo_ui_social::chargen_art::ChargenArt;
use dfo_ui_social::chat::{ChatPanel, ChatRequest, LinePress};
use dfo_ui_social::chat_safety::StaffPress;

/// The screen name the line menus' requests go to (the world's chat safety host).
const CHAT_SAFETY: &str = "chatSafety";
use dfo_ui_social::companions::{CompanionRequest, CompanionsPage};
use dfo_ui_social::credits::{CreditsPage, CreditsRequest};
use dfo_ui_social::family::{FamilyIntent, FamilyWindow};
use dfo_ui_social::holdings::{HoldingsIntent, StablePage};
use dfo_ui_social::market::{MarketIntent, MarketTab};
use dfo_ui_social::notices::{Field, NoticeIntent, NoticeTab, NoticeWindow};
use dfo_ui_social::save::{SaveMode, SaveRequest, SaveWindow};
use dfo_ui_social::seat::{SeatIntent, SeatTab};
use dfo_ui_social::social::{GuildHead, SocialPanel, SocialRequest};

use super::{req, Feed, Out, PCtx, PEv, Panel, PanelId};
use crate::screens::Screen;

/// The window `id` over the feed's state, if this crate has it and the feed has its state.
pub fn make(id: PanelId, f: &Feed, _p: &Player) -> Option<Box<dyn Panel>> {
    Some(match id {
        PanelId::Chat if f.chat.is_some() => Box::new(Chat),
        PanelId::Social if f.social.is_some() => Box::new(Social(SocialPanel::default(), None)),
        PanelId::Companions if f.companions.is_some() => Box::new(Companions(CompanionsPage::default())),
        PanelId::Notice if f.notice.is_some() => Box::new(Notice(NoticeWindow::default())),
        PanelId::Market if f.market.is_some() => Box::new(Market(MarketTab::default())),
        PanelId::Seat if f.seat.is_some() => Box::new(Seat(SeatTab::default())),
        PanelId::Broker if f.broker.is_some() => Box::new(Broker(BrokerWindow::default())),
        PanelId::Stable if f.stable.is_some() => Box::new(Stable(StablePage::default())),
        PanelId::Family if f.family.is_some() => Box::new(Family(FamilyWindow::default())),
        PanelId::Account if f.account.is_some() => Box::new(Account(AccountCard::default())),
        PanelId::Save => {
            let s = f.save.as_deref()?;
            Box::new(Save(SaveWindow::new(SaveMode::Save, s, true)))
        }
        PanelId::Credits if f.credits.is_some() => Box::new(Credits(CreditsPage::default())),
        PanelId::Chargen if f.chargen.is_some() => Box::new(Chargen { win: ChargenScreen::default(), art: None }),
        _ => return None,
    })
}

/// A press's request to the world, or nothing for `None`.
fn send<R: std::fmt::Debug + PartialEq>(id: PanelId, r: R, none: R) -> Out {
    if r == none {
        Out::None
    } else {
        Out::Send(req(id, &r))
    }
}

/// The chat: the panel itself lives on the HUD's layer (its peek draws while it is shut); this is it open.
struct Chat;

impl Panel for Chat {
    fn id(&self) -> PanelId {
        PanelId::Chat
    }
    fn input(&mut self, _ev: PEv, _c: &PCtx) -> Out {
        // The host hands the chat's input to the layer's panel ([`super::Panels::input`]).
        Out::None
    }
    fn draw(&mut self, _q: &mut Quads, _c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {}
}

/// The open chat's answer to one input, on the layer's own panel.
pub fn chat_input(chat: &mut ChatPanel, ev: PEv, c: &PCtx) -> Out {
    let Some(s) = c.feed.chat.as_deref() else { return Out::Close };
    let r = match ev {
        PEv::Key { code, ch, .. } => {
            let r = chat.key_down(s, code);
            // The field takes what the key types (winit's text reaches it as a Text event as well).
            if let (ChatRequest::None, Some(ch), true) = (&r, ch, chat.open) {
                if !ch.is_control() {
                    chat.type_text(&ch.to_string());
                }
            }
            r
        }
        PEv::Down { x, y, right: false, .. } => chat.click(s, c.font, c.w, c.h, x, y),
        PEv::Wheel { dy, .. } => {
            chat.wheel(PEv::dir(dy));
            ChatRequest::None
        }
        _ => ChatRequest::None,
    };
    match r {
        ChatRequest::None | ChatRequest::Open => Out::None,
        ChatRequest::Close => Out::Close,
        ChatRequest::Social => Out::Open(PanelId::Social),
        // A line goes to the line parser (src/net/chatCommands.js), on the net thread's side.
        ChatRequest::Send { .. } => Out::SendClose(req(PanelId::Chat, &r)),
        // A line menu's row is the chat safety host's (src/scenes/chatSafetyHost.js): the ban with a reason is typed in the field.
        ChatRequest::Line(LinePress::Staff(StaffPress::BanWithReason { field })) => {
            chat.input = field;
            Out::None
        }
        ChatRequest::Line(LinePress::Staff(p)) => Out::Send(super::req_named(CHAT_SAFETY, &p)),
        ChatRequest::Line(p) => Out::Send(super::req_named(CHAT_SAFETY, &p)),
        r => Out::Send(req(PanelId::Chat, &r)),
    }
}

/// The social panel and its crest as last uploaded (the arms' key and the picture).
struct Social(SocialPanel, Option<(String, TexId)>);

/// `GUILD_HERALDRY_NONE_TEXT`: the head's words for a guild with no arms.
const NO_ARMS_TEXT: &str = "Your guild has no arms yet.";

/// The Guild tab's head for `g`: its name, its arms in words (`heraldryText`) and its crest, drawn and uploaded once
/// per arms.
fn guild_head(
    g: &dfo_intent::Guild,
    crest: &mut Option<(String, TexId)>,
    up: &mut dyn FnMut(&UiImage) -> TexId,
) -> GuildHead {
    use dfo_scene::naval::flag::{heraldry_of, Arms};
    let arms = g.arms.as_ref().and_then(|a| {
        heraldry_of(&Arms {
            field: a.field.clone(),
            border: a.border.clone(),
            device: a.device.clone(),
            division: a.division.clone(),
            field2: a.field2.clone(),
            charge: a.charge.clone(),
        })
    });
    let key = format!("{arms:?}");
    if crest.as_ref().is_none_or(|(k, _)| *k != key) {
        let h = arms.as_ref().map(|a| dfo_ui_marks::heraldry::Heraldry {
            field: a.field.clone(),
            border: a.border.clone(),
            device: Some(a.device.clone()),
            division: a.division.clone(),
            field2: a.field2.clone(),
            charge: a.charge.clone(),
        });
        // drawn at twice the 76 px it shows at, so it shrinks sharp
        *crest = Some((key, up(&dfo_ui_marks::guild_look::draw_guild_crest(h.as_ref(), 152))));
    }
    let words = arms.as_ref().map(dfo_ui_cards::heraldry::heraldry_text).filter(|t| !t.is_empty());
    GuildHead {
        name: g.name.clone(),
        arms: words.unwrap_or_else(|| NO_ARMS_TEXT.into()),
        crest: crest.as_ref().map(|c| c.1),
        field: arms.as_ref().and_then(|a| dfo_ui_marks::heraldry::colour_of(&a.field)).map(|c| [c[0], c[1], c[2]]),
    }
}

impl Panel for Social {
    fn id(&self) -> PanelId {
        PanelId::Social
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(s) = c.feed.social.as_deref() else { return Out::Close };
        let (mail, guild) = (c.feed.mail.as_deref(), c.player.guild.is_some());
        let r = match ev {
            PEv::Key { code, ch, .. } => {
                let r = self.0.key_down(s, mail, guild, code);
                if let (SocialRequest::None, Some(ch)) = (&r, ch) {
                    self.0.type_text(&ch.to_string());
                }
                r
            }
            PEv::Down { v: Some((x, y)), right: false, .. } => self.0.click(s, mail, guild, x, y),
            PEv::Wheel { dy, .. } => {
                self.0.wheel(s, mail, guild, PEv::dir(dy));
                SocialRequest::None
            }
            _ => SocialRequest::None,
        };
        match r {
            SocialRequest::None => Out::None,
            SocialRequest::Close => Out::Close,
            SocialRequest::OpenGuild => Out::Classic(Screen::Guild),
            r => Out::Send(req(PanelId::Social, &r)),
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, up: &mut dyn FnMut(&UiImage) -> TexId) {
        if let Some(s) = c.feed.social.as_deref() {
            self.0.guild_head = c.player.guild.as_ref().map(|g| guild_head(g, &mut self.1, up));
            self.0.draw(q, s, c.feed.mail.as_deref(), c.player.guild.is_some(), c.w, c.h, c.font);
        }
    }
}

struct Companions(CompanionsPage);

impl Panel for Companions {
    fn id(&self) -> PanelId {
        PanelId::Companions
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(s) = c.feed.companions.as_deref() else { return Out::Close };
        let r = match ev {
            PEv::Key { code, .. } => self.0.key_down(s, code),
            PEv::Down { v: Some((x, y)), right: false, .. } => self.0.click(s, x, y),
            PEv::Wheel { dy, .. } => {
                self.0.wheel(s, PEv::dir(dy));
                CompanionRequest::None
            }
            _ => CompanionRequest::None,
        };
        match r {
            CompanionRequest::Close => Out::Close,
            r => send(PanelId::Companions, r, CompanionRequest::None),
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        if let Some(s) = c.feed.companions.as_deref() {
            self.0.draw(q, s, c.w, c.h, c.font);
        }
    }
}

struct Notice(NoticeWindow);

/// The draft field `f` of the form the window shows.
fn draft_field(w: &mut NoticeWindow, f: Field) -> &mut String {
    let d = match w.view {
        dfo_ui_social::notices::NoticeView::GuildPin => &mut w.guild_draft,
        dfo_ui_social::notices::NoticeView::Notice => &mut w.notice_draft,
        _ => &mut w.draft,
    };
    match f {
        Field::Subject => &mut d.subject,
        Field::Body | Field::NoticeDays => &mut d.body,
    }
}

impl Panel for Notice {
    fn id(&self) -> PanelId {
        PanelId::Notice
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(s) = c.feed.notice.as_deref() else { return Out::Close };
        let r = match ev {
            PEv::Key { code, .. } => self.0.key_down(s, c.font, code),
            PEv::Down { v: Some((x, y)), right: false, .. } => self.0.click(s, c.font, x, y),
            PEv::Wheel { dy, .. } => {
                self.0.wheel(s, c.font, PEv::dir(dy));
                NoticeIntent::None
            }
            _ => NoticeIntent::None,
        };
        match r {
            NoticeIntent::Close => Out::Close,
            // The Market, Vendors and Seat tabs are other windows in the board's place.
            NoticeIntent::Tab(NoticeTab::Market) => Out::Open(PanelId::Market),
            NoticeIntent::Tab(NoticeTab::Seat) => Out::Open(PanelId::Seat),
            NoticeIntent::Tab(NoticeTab::Vendors) => Out::Send(req(PanelId::Notice, &r)),
            NoticeIntent::Tab(_) | NoticeIntent::View => Out::None,
            // noticeWindow.js deliverCraft -> craftWritHost.js deliver: the craftWrit host's Deliver // pkg-panels-open
            NoticeIntent::DeliverCraft(id) => Out::Send(super::ask_named("craftWrit", "Deliver", vec![id])), // pkg-panels-open
            NoticeIntent::Edit(Field::NoticeDays) => {
                let value = self.0.notice_draft.days.to_string();
                Out::Field { tag: "days", label: "Days".into(), value }
            }
            NoticeIntent::Edit(f) => {
                let (tag, label) = if f == Field::Subject { ("subject", "Subject") } else { ("body", "Words") };
                Out::Field { tag, label: label.into(), value: draft_field(&mut self.0, f).clone() }
            }
            r => send(PanelId::Notice, r, NoticeIntent::None),
        }
    }
    fn answered(&mut self, tag: &'static str, text: String, _c: &PCtx) -> Out {
        match tag {
            "days" => self.0.notice_draft.days = text.trim().parse().unwrap_or(self.0.notice_draft.days),
            "subject" => *draft_field(&mut self.0, Field::Subject) = text,
            _ => *draft_field(&mut self.0, Field::Body) = text,
        }
        Out::None
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        if let Some(s) = c.feed.notice.as_deref() {
            self.0.draw(q, s, c.w, c.h, c.font);
        }
    }
}

/// Back to the board a tab opened from, or shut.
fn back_to_board(c: &PCtx) -> Out {
    if c.feed.notice.is_some() {
        Out::Open(PanelId::Notice)
    } else {
        Out::Close
    }
}

struct Market(MarketTab);

impl Panel for Market {
    fn id(&self) -> PanelId {
        PanelId::Market
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(s) = c.feed.market.as_deref() else { return Out::Close };
        let r = match ev {
            PEv::Key { code, .. } => self.0.key_down(s, code),
            PEv::Down { v: Some((x, y)), right: false, .. } => self.0.click(s, x, y),
            PEv::Wheel { dy, .. } => {
                self.0.wheel(s, PEv::dir(dy));
                MarketIntent::None
            }
            _ => MarketIntent::None,
        };
        match r {
            MarketIntent::Close => back_to_board(c),
            MarketIntent::EditQuery => Out::Field { tag: "find", label: "Find".into(), value: s.query(self.0.q.view) },
            r => send(PanelId::Market, r, MarketIntent::None),
        }
    }
    fn answered(&mut self, _tag: &'static str, text: String, _c: &PCtx) -> Out {
        // The book keeps the search's words (src/net/marketBook.js); the page reads again from its first.
        self.0.q.page = 0;
        Out::Send(super::ask(PanelId::Market, "Search", vec![text]))
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        if let Some(s) = c.feed.market.as_deref() {
            self.0.draw(q, s, c.w, c.h, c.font);
        }
    }
}

struct Seat(SeatTab);

impl Panel for Seat {
    fn id(&self) -> PanelId {
        PanelId::Seat
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(s) = c.feed.seat.as_deref() else { return Out::Close };
        let r = match ev {
            PEv::Key { code, .. } => self.0.key_down(s, code),
            PEv::Down { v: Some((x, y)), right: false, .. } => self.0.click(s, x, y),
            PEv::Wheel { dy, .. } => {
                self.0.wheel(s, PEv::dir(dy));
                SeatIntent::None
            }
            _ => SeatIntent::None,
        };
        match r {
            SeatIntent::Close => back_to_board(c),
            r => send(PanelId::Seat, r, SeatIntent::None),
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        if let Some(s) = c.feed.seat.as_deref() {
            self.0.draw(q, s, c.w, c.h, c.font);
        }
    }
}

struct Broker(BrokerWindow);

impl Panel for Broker {
    fn id(&self) -> PanelId {
        PanelId::Broker
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(s) = c.feed.broker.as_deref() else { return Out::Close };
        let r = match ev {
            PEv::Key { code, .. } => self.0.key_down(s, code),
            // A press off the window (the scrim) closes it, as the JS's does.
            PEv::Down { v: None, .. } => BrokerIntent::Close,
            PEv::Down { v: Some((x, y)), right: false, .. } => self.0.click(s, x, y),
            PEv::Wheel { dy, .. } => {
                self.0.wheel(s, PEv::dir(dy));
                BrokerIntent::None
            }
            _ => BrokerIntent::None,
        };
        match r {
            BrokerIntent::Close => Out::Close,
            r => send(PanelId::Broker, r, BrokerIntent::None),
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        if let Some(s) = c.feed.broker.as_deref() {
            self.0.draw(q, s, c.w, c.h, c.font);
        }
    }
}

struct Stable(StablePage);

impl Panel for Stable {
    fn id(&self) -> PanelId {
        PanelId::Stable
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(s) = c.feed.stable.as_deref() else { return Out::Close };
        let r = match ev {
            PEv::Key { code, .. } => self.0.key_down(s, code),
            PEv::Down { v: Some((x, y)), right: false, .. } => self.0.click(s, x, y),
            PEv::Wheel { dy, .. } => {
                self.0.wheel(s, PEv::dir(dy));
                HoldingsIntent::None
            }
            _ => HoldingsIntent::None,
        };
        match r {
            HoldingsIntent::Close => Out::Close,
            // The new name is typed in the app's field; the page's Save name sends it.
            HoldingsIntent::Rename => {
                Out::Field { tag: "name", label: "The horse's name".into(), value: String::new() }
            }
            r => send(PanelId::Stable, r, HoldingsIntent::None),
        }
    }
    fn answered(&mut self, _tag: &'static str, text: String, _c: &PCtx) -> Out {
        self.0.renaming = false;
        Out::Send(super::ask(PanelId::Stable, "SaveName", vec![text]))
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        if let Some(s) = c.feed.stable.as_deref() {
            self.0.draw(q, s, c.w, c.h, c.font);
        }
    }
}

struct Family(FamilyWindow);

impl Panel for Family {
    fn id(&self) -> PanelId {
        PanelId::Family
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(s) = c.feed.family.as_deref() else { return Out::Close };
        let r = match ev {
            PEv::Key { code, .. } => self.0.key_down(s, code),
            // The tree pans under a drag; a press that did not move is a click, on its release.
            PEv::Down { v: Some((x, y)), right: false, .. } => {
                self.0.pointer_down(s, x, y);
                FamilyIntent::None
            }
            PEv::Move { v: Some((x, y)), .. } => {
                self.0.pointer_move(x, y);
                FamilyIntent::None
            }
            PEv::Up { v, right: false, .. } => match (self.0.pointer_up(), v) {
                (false, Some((x, y))) => self.0.click(s, x, y),
                _ => FamilyIntent::None,
            },
            PEv::Lost => {
                self.0.pointer_up();
                FamilyIntent::None
            }
            PEv::Wheel { dy, x, y } => {
                if let Some((vx, vy)) = native_of(c, x, y) {
                    self.0.wheel(s, PEv::dir(dy), vx, vy);
                }
                FamilyIntent::None
            }
            _ => FamilyIntent::None,
        };
        match r {
            FamilyIntent::Close => Out::Close,
            r => send(PanelId::Family, r, FamilyIntent::None),
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        if let Some(s) = c.feed.family.as_deref() {
            self.0.draw(q, s, c.w, c.h, c.font);
        }
    }
}

/// The native point of window pixels `(x, y)`.
pub fn native_of(c: &PCtx, x: f64, y: f64) -> Option<(f64, f64)> {
    dfo_ui::native::point_to_native(dfo_ui::native::native_metrics(c.w, c.h), x, y)
}

struct Account(AccountCard);

impl Panel for Account {
    fn id(&self) -> PanelId {
        PanelId::Account
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(s) = c.feed.account.as_deref() else { return Out::Close };
        let r = match ev {
            PEv::Key { code, ch, .. } => self.0.key_down(s, c.font, code, ch),
            PEv::Down { v: Some((x, y)), right: false, .. } => self.0.click(s, c.font, x, y),
            PEv::Wheel { dy, .. } => {
                self.0.wheel(s, c.font, PEv::dir(dy));
                AccountRequest::None
            }
            _ => AccountRequest::None,
        };
        match r {
            AccountRequest::Close => Out::Close,
            // Secrets stay off the request's words: the account flow takes the card's values itself.
            AccountRequest::Submit(_) => Out::Send(super::ask(PanelId::Account, "Submit", Vec::new())),
            r => send(PanelId::Account, r, AccountRequest::None),
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        if let Some(s) = c.feed.account.as_deref() {
            self.0.draw(q, s, c.w, c.h, c.font);
        }
    }
}

struct Save(SaveWindow);

impl Panel for Save {
    fn id(&self) -> PanelId {
        PanelId::Save
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(s) = c.feed.save.as_deref() else { return Out::Close };
        let r = match ev {
            PEv::Key { code, ch, .. } => self.0.key_down(s, code, ch),
            PEv::Down { v: Some((x, y)), right: false, .. } => self.0.click(s, x, y, c.now * 1000.0),
            PEv::Wheel { dy, .. } => {
                self.0.wheel(s, PEv::dir(dy));
                SaveRequest::None
            }
            _ => SaveRequest::None,
        };
        save_out(r)
    }
    fn frame(&mut self, _dt: f64, _c: &PCtx) -> Out {
        save_out(self.0.tick())
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        if let Some(s) = c.feed.save.as_deref() {
            self.0.draw(q, s, c.boxes, c.w, c.h, c.font);
        }
    }
}

fn save_out(r: SaveRequest) -> Out {
    match r {
        SaveRequest::Close => Out::Close,
        r => send(PanelId::Save, r, SaveRequest::None),
    }
}

struct Credits(CreditsPage);

impl Panel for Credits {
    fn id(&self) -> PanelId {
        PanelId::Credits
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(s) = c.feed.credits.as_deref() else { return Out::Close };
        let r = match ev {
            PEv::Key { code, .. } => self.0.key_down(s, c.font, code),
            PEv::Down { v: Some((x, y)), right: false, .. } => self.0.click(s, c.font, x, y),
            PEv::Wheel { dy, .. } => {
                self.0.wheel(s, c.font, PEv::dir(dy));
                CreditsRequest::None
            }
            _ => CreditsRequest::None,
        };
        match r {
            CreditsRequest::Close => Out::Close,
            r => send(PanelId::Credits, r, CreditsRequest::None),
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        if let Some(s) = c.feed.credits.as_deref() {
            self.0.draw(q, s, c.w, c.h, c.font);
        }
    }
}

/// Character creation: the chargen session's view, its art read from ARENA2 at the first draw.
struct Chargen {
    win: ChargenScreen,
    art: Option<ChargenArt>,
}

impl Panel for Chargen {
    fn id(&self) -> PanelId {
        PanelId::Chargen
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(v) = c.feed.chargen.as_ref() else { return Out::Close };
        let r = match ev {
            PEv::Key { code, ch, .. } => self.win.key_down(v, code, ch),
            PEv::Down { v: Some((x, y)), right: false, .. } => {
                self.win.hit(v, self.art.as_ref().map(|a| &a.picker), x, y)
            }
            PEv::Wheel { dy, .. } => self.win.wheel(v, PEv::dir(dy)),
            _ => ChargenRequest::None,
        };
        // Every step is the session's to take, Back out of the first one too.
        send(PanelId::Chargen, r, ChargenRequest::None)
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, up: &mut dyn FnMut(&UiImage) -> TexId) {
        let Some(v) = c.feed.chargen.as_ref() else { return };
        if self.art.is_none() {
            if let Some(pal) = super::arena2_palette() {
                let art = ChargenArt::load(&super::arena2_read, &pal, up);
                self.art = art.map_err(|e| eprintln!("dfo-app: no chargen art ({e})")).ok();
            }
        }
        if let Some(art) = &self.art {
            self.win.draw(q, art, v, c.w, c.h, c.font);
        }
    }
}
