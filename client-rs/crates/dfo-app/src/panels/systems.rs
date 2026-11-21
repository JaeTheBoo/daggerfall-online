//! dfo-ui-systems' windows in the app: the professions, the collections, the wardrobe counter, the reforge and the
//! temple's lift, the decor panel, the rest window, the bounty board and its payday notice, the quest lines, the
//! revenants and Fate, the growth tab, the founding choice and the succession.

use dfo_intent::Player;
use dfo_ui::image::{load_img_art, UiImage};
use dfo_ui::{Quads, TexId};
use dfo_ui_systems::bounty::{BountyBoard, BountyRequest, PaydayWindow};
use dfo_ui_systems::collections::{CollRequest, CollectionsWindow};
use dfo_ui_systems::decor::{DecorPanel, DecorRequest};
use dfo_ui_systems::growth::{GrowthRequest, GrowthTab};
use dfo_ui_systems::legacy::{LegacyRequest, ModelChoice, SuccessionWindow};
use dfo_ui_systems::professions::{ProfRequest, ProfTab, ProfessionsWindow};
use dfo_ui_systems::questlines::{QlJournal, QlRequest};
use dfo_ui_systems::reforge::{ReforgeRequest, ReforgeWindow};
use dfo_ui_systems::rest::{RestArt, RestRequest, RestWindow};
use dfo_ui_systems::revenant::{FateRequest, FateWindow, RevenantsPage};
use dfo_ui_systems::wardrobe::{WardrobeRequest, WardrobeWindow};

use super::{arena2_palette, arena2_read, ask, req, Feed, Out, PCtx, PEv, Panel, PanelId};

pub fn make(id: PanelId, f: &Feed, _p: &Player) -> Option<Box<dyn Panel>> {
    Some(match id {
        PanelId::PackPick => Box::new(super::packpick_open::make()), // pkg-panels-open
        PanelId::PlayerTrade if f.player_trade.is_some() => Box::new(super::player_trade_open::make()), // pkg-panels-open
        PanelId::Professions if f.professions.is_some() => {
            // At a station the key lands on the Crafting page (src/ui/professions/profPages.js professionsKeyAt).
            let at_station = f.professions.as_deref().is_some_and(|s| s.station_here());
            let tab = if at_station { ProfTab::Crafting } else { ProfTab::Professions };
            Box::new(Professions(ProfessionsWindow::open(tab, None)))
        }
        PanelId::Collections if f.collections.is_some() => Box::new(Collections(CollectionsWindow::default())),
        PanelId::Wardrobe if f.wardrobe.is_some() => Box::new(Wardrobe(WardrobeWindow::default())),
        PanelId::Reforge | PanelId::Lift if f.reforge.is_some() => Box::new(Reforge(id, ReforgeWindow::default())),
        PanelId::Decor if f.decor.is_some() => Box::new(Decor(DecorPanel::default())),
        PanelId::Rest if f.rest.is_some() => Box::new(Rest {
            win: RestWindow::new(Some("KeyR".into())),
            art: None,
            tried: false,
            host: Default::default(),
        }),
        PanelId::Bounty if f.bounty.is_some() => Box::new(Bounty(BountyBoard::default())),
        PanelId::Payday if f.payday.is_some() => Box::new(Payday(PaydayWindow::default())),
        PanelId::Questlines if f.questlines.is_some() => Box::new(Questlines(QlJournal::default())),
        PanelId::Revenants if f.revenants.is_some() => Box::new(Revenants(RevenantsPage::default())),
        PanelId::Fate if f.fate.is_some() => Box::new(Fate(FateWindow::default())),
        PanelId::Growth if f.growth.is_some() => Box::new(Growth(GrowthTab::new("growth"))),
        PanelId::Legacy if f.legacy.is_some() => Box::new(Legacy(ModelChoice::default())),
        PanelId::Succession if f.succession.is_some() => Box::new(Succession(SuccessionWindow::default())),
        _ => return None,
    })
}

/// A press's request, `close` shutting the window and `none` asking nothing.
fn out<R: std::fmt::Debug + PartialEq>(id: PanelId, r: R, none: R, close: R) -> Out {
    if r == close {
        Out::Close
    } else if r == none {
        Out::None
    } else {
        Out::Send(req(id, &r))
    }
}

struct Professions(ProfessionsWindow);

impl Panel for Professions {
    fn id(&self) -> PanelId {
        PanelId::Professions
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(s) = c.feed.professions.as_deref() else { return Out::Close };
        let r = match ev {
            PEv::Key { code, .. } => self.0.key_down(s, c.font, code),
            PEv::Down { v: Some((x, y)), right: false, .. } => self.0.click(s, c.font, x, y),
            PEv::Wheel { dy, .. } => {
                self.0.wheel(s, c.font, PEv::dir(dy));
                ProfRequest::None
            }
            _ => ProfRequest::None,
        };
        match r {
            ProfRequest::EditSearch => Out::Field { tag: "find", label: "Find".into(), value: String::new() },
            r => out(PanelId::Professions, r, ProfRequest::None, ProfRequest::Close),
        }
    }
    fn answered(&mut self, _tag: &'static str, text: String, _c: &PCtx) -> Out {
        self.0.set_query(&text);
        Out::None
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        if let Some(s) = c.feed.professions.as_deref() {
            self.0.draw(q, s, c.w, c.h, c.font);
        }
    }
}

struct Collections(CollectionsWindow);

impl Panel for Collections {
    fn id(&self) -> PanelId {
        PanelId::Collections
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(s) = c.feed.collections.as_deref() else { return Out::Close };
        let r = match ev {
            PEv::Key { code, .. } => self.0.key_down(s, code),
            PEv::Down { v: Some((x, y)), right: false, .. } => self.0.click(s, x, y),
            PEv::Wheel { dy, .. } => {
                self.0.wheel(s, PEv::dir(dy));
                CollRequest::None
            }
            _ => CollRequest::None,
        };
        match r {
            CollRequest::Part(_) => Out::None,
            r => out(PanelId::Collections, r, CollRequest::None, CollRequest::Close),
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        if let Some(s) = c.feed.collections.as_deref() {
            self.0.draw(q, s, c.w, c.h, c.font);
        }
    }
}

struct Wardrobe(WardrobeWindow);

impl Panel for Wardrobe {
    fn id(&self) -> PanelId {
        PanelId::Wardrobe
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(s) = c.feed.wardrobe.as_deref() else { return Out::Close };
        let r = match ev {
            PEv::Key { code, .. } => self.0.key_down(s, code),
            PEv::Down { v: Some((x, y)), right: false, .. } => self.0.click(s, x, y),
            _ => WardrobeRequest::None,
        };
        match r {
            // A try-on is the counter's own preview (the state's `preview`): nothing goes to the world.
            WardrobeRequest::Try { .. } => Out::None,
            r => out(PanelId::Wardrobe, r, WardrobeRequest::None, WardrobeRequest::Close),
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        if let Some(s) = c.feed.wardrobe.as_deref() {
            self.0.draw(q, s, c.w, c.h, c.font);
        }
    }
}

/// The Mages Guild's Identify service (the reforge) and the temple's Lift Curse: one window, the state's pages.
struct Reforge(PanelId, ReforgeWindow);

impl Panel for Reforge {
    fn id(&self) -> PanelId {
        self.0
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(s) = c.feed.reforge.as_deref() else { return Out::Close };
        let r = match ev {
            PEv::Key { code, .. } => self.1.key_down(s, code),
            PEv::Down { v: Some((x, y)), right: false, .. } => self.1.click(s, x, y),
            _ => ReforgeRequest::None,
        };
        match r {
            ReforgeRequest::Page(_) | ReforgeRequest::Pick { .. } => Out::None,
            r => out(self.0, r, ReforgeRequest::None, ReforgeRequest::Close),
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        if let Some(s) = c.feed.reforge.as_deref() {
            self.1.draw(q, s, c.w, c.h, c.font);
        }
    }
}

struct Decor(DecorPanel);

impl Panel for Decor {
    fn id(&self) -> PanelId {
        PanelId::Decor
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(s) = c.feed.decor.as_deref() else { return Out::Close };
        let r = match ev {
            PEv::Key { code, .. } => self.0.key_down(s, code),
            PEv::Down { v: Some((x, y)), right: false, .. } => self.0.click(s, x, y),
            _ => DecorRequest::None,
        };
        match r {
            DecorRequest::Mode(_) | DecorRequest::Select(_) | DecorRequest::Sort(_) => Out::None,
            r => out(PanelId::Decor, r, DecorRequest::None, DecorRequest::Close),
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        if let Some(s) = c.feed.decor.as_deref() {
            self.0.draw(q, s, c.w, c.h, c.font);
        }
    }
}

/// The rest window: its art (REST00I0, REST01I0, REST02I0) read at its first draw.
struct Rest {
    win: RestWindow,
    art: Option<RestArt>,
    tried: bool,
    /// The session's host (rest_open.rs). // pkg-panels-open
    host: super::rest_open::RestHost,
}

impl Panel for Rest {
    fn id(&self) -> PanelId {
        PanelId::Rest
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(s) = c.feed.rest.as_deref() else { return Out::Close };
        let s = &super::rest_open::Hosted(s, self.host.hours()); // pkg-panels-open
        let r = match ev {
            PEv::Key { code, .. } => self.win.key_down(s, code),
            PEv::KeyUp(code) => self.win.key_up(code),
            PEv::Down { v: Some((x, y)), right: false, .. } => self.win.click(s, self.art.as_ref(), x, y),
            _ => RestRequest::None,
        };
        self.host.answer(&mut self.win, &r); // pkg-panels-open
        match r {
            RestRequest::Close | RestRequest::Finished => Out::SendClose(req(PanelId::Rest, &r)),
            r => out(PanelId::Rest, r, RestRequest::None, RestRequest::Close),
        }
    }
    fn frame(&mut self, dt: f64, c: &PCtx) -> Out {
        // pkg-panels-open: restWindow.js tick, the session's clock
        let v = c.feed.rest.as_deref().and_then(|s| s.vitals());
        match self.host.frame(dt, v, &mut self.win) {
            Some(r @ RestRequest::Finished) => Out::SendClose(req(PanelId::Rest, &r)),
            _ => Out::None,
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, up: &mut dyn FnMut(&UiImage) -> TexId) {
        let Some(s) = c.feed.rest.as_deref() else { return };
        let s = &super::rest_open::Hosted(s, self.host.hours()); // pkg-panels-open
        if !self.tried {
            self.tried = true;
            self.art = arena2_palette().and_then(|pal| {
                let mut img = |n: &str| load_img_art(&arena2_read, &pal, n, up).ok();
                Some(RestArt {
                    base: img("REST00I0.IMG")?,
                    hours_past: img("REST01I0.IMG")?,
                    hours_remaining: img("REST02I0.IMG")?,
                })
            });
        }
        self.win.draw(q, s, self.art.as_ref(), Some(c.boxes), c.font, c.w, c.h, c.skin.is_enhanced());
    }
}

struct Bounty(BountyBoard);

impl Panel for Bounty {
    fn id(&self) -> PanelId {
        PanelId::Bounty
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(s) = c.feed.bounty.as_deref() else { return Out::Close };
        let r = match ev {
            PEv::Key { code, .. } => self.0.key_down(s, c.font, code),
            PEv::Down { v: Some((x, y)), right: false, .. } => self.0.click(s, c.font, x, y),
            _ => BountyRequest::None,
        };
        match r {
            BountyRequest::Pick => Out::None,
            r => out(PanelId::Bounty, r, BountyRequest::None, BountyRequest::Close),
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        if let Some(s) = c.feed.bounty.as_deref() {
            self.0.draw(q, s, c.w, c.h, c.font);
        }
    }
}

struct Payday(PaydayWindow);

impl Panel for Payday {
    fn id(&self) -> PanelId {
        PanelId::Payday
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(n) = c.feed.payday.as_ref() else { return Out::Close };
        let closes = match ev {
            PEv::Key { code, .. } => self.0.key_down(code),
            PEv::Down { v: Some((x, y)), right: false, .. } => self.0.click(n, c.font, x, y),
            _ => false,
        };
        if closes {
            Out::Close
        } else {
            Out::None
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        if let Some(n) = c.feed.payday.as_ref() {
            self.0.draw(q, n, c.w, c.h, c.font);
        }
    }
}

struct Questlines(QlJournal);

impl Panel for Questlines {
    fn id(&self) -> PanelId {
        PanelId::Questlines
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(s) = c.feed.questlines.as_deref() else { return Out::Close };
        let r = match ev {
            PEv::Key { code, .. } => self.0.key_down(s, c.font, code),
            PEv::Down { v: Some((x, y)), right: false, .. } => self.0.click(s, c.font, x, y),
            PEv::Wheel { dy, .. } => {
                self.0.wheel(s, c.font, PEv::dir(dy));
                QlRequest::None
            }
            _ => QlRequest::None,
        };
        match r {
            QlRequest::Select(_) => Out::None,
            r => out(PanelId::Questlines, r, QlRequest::None, QlRequest::Close),
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        if let Some(s) = c.feed.questlines.as_deref() {
            self.0.draw(q, s, c.w, c.h, c.font);
        }
    }
}

struct Revenants(RevenantsPage);

impl Panel for Revenants {
    fn id(&self) -> PanelId {
        PanelId::Revenants
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(s) = c.feed.revenants.as_deref() else { return Out::Close };
        let closes = match ev {
            PEv::Key { code, .. } => self.0.key_down(s, c.font, code),
            PEv::Down { v: Some((x, y)), right: false, .. } => self.0.click(s, c.font, x, y),
            PEv::Wheel { dy, .. } => {
                self.0.wheel(s, c.font, PEv::dir(dy));
                false
            }
            _ => false,
        };
        if closes {
            Out::Close
        } else {
            Out::None
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        if let Some(s) = c.feed.revenants.as_deref() {
            self.0.draw(q, s, c.w, c.h, c.font);
        }
    }
}

struct Fate(FateWindow);

impl Panel for Fate {
    fn id(&self) -> PanelId {
        PanelId::Fate
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(f) = c.feed.fate.as_ref() else { return Out::Close };
        let r = match ev {
            PEv::Key { code, .. } => self.0.key_down(f, code),
            PEv::Down { v: Some((x, y)), right: false, .. } => self.0.click(f, c.font, x, y),
            _ => FateRequest::None,
        };
        match r {
            FateRequest::Pick(_) => Out::None,
            FateRequest::Leave => Out::SendClose(req(PanelId::Fate, &r)),
            r => out(PanelId::Fate, r, FateRequest::None, FateRequest::None),
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        if let Some(f) = c.feed.fate.as_ref() {
            self.0.draw(q, f, c.w, c.h, c.font);
        }
    }
}

struct Growth(GrowthTab);

impl Panel for Growth {
    fn id(&self) -> PanelId {
        PanelId::Growth
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(s) = c.feed.growth.as_deref() else { return Out::Close };
        let r = match ev {
            PEv::Key { code, .. } => self.0.key_down(s, c.font, code),
            PEv::Down { v: Some((x, y)), right: false, .. } => self.0.click(s, c.font, x, y),
            PEv::Wheel { dy, .. } => {
                self.0.wheel(s, c.font, PEv::dir(dy));
                GrowthRequest::None
            }
            _ => GrowthRequest::None,
        };
        match r {
            GrowthRequest::Section(_) => Out::None,
            // The level-up rollout and the Firmament are windows of their own.
            GrowthRequest::OpenFirmament => Out::Open(PanelId::Firmament),
            GrowthRequest::OpenLevel => Out::Classic(crate::screens::Screen::LevelUp),
            r => out(PanelId::Growth, r, GrowthRequest::None, GrowthRequest::Close),
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        if let Some(s) = c.feed.growth.as_deref() {
            self.0.draw(q, s, c.w, c.h, c.font);
        }
    }
}

/// The founding choice at character creation (src/systems/chargenSession.js legacyModelScreen).
struct Legacy(ModelChoice);

impl Panel for Legacy {
    fn id(&self) -> PanelId {
        PanelId::Legacy
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some((opts, online)) = c.feed.legacy.as_ref() else { return Out::Close };
        let r = match ev {
            PEv::Key { code, .. } => self.0.key_down(opts, code),
            PEv::Down { v: Some((x, y)), right: false, .. } => self.0.click(opts, *online, c.font, x, y),
            _ => LegacyRequest::None,
        };
        legacy_out(PanelId::Legacy, r)
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        if let Some((opts, online)) = c.feed.legacy.as_ref() {
            self.0.draw(q, opts, *online, c.w, c.h, c.font);
        }
    }
}

fn legacy_out(id: PanelId, r: LegacyRequest) -> Out {
    match r {
        LegacyRequest::Model(m) => Out::SendClose(ask(id, "Model", vec![m.into()])),
        LegacyRequest::End => Out::SendClose(req(id, &r)),
        r => out(id, r, LegacyRequest::None, LegacyRequest::Close),
    }
}

/// The succession (src/scenes/legacyHost.js through src/ui/legacy/legacyDoor.js).
struct Succession(SuccessionWindow);

impl Panel for Succession {
    fn id(&self) -> PanelId {
        PanelId::Succession
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(s) = c.feed.succession.as_ref() else { return Out::Close };
        let r = match ev {
            PEv::Key { code, .. } => self.0.key_down(s, c.font, code, c.shift),
            PEv::Down { v: Some((x, y)), right: false, .. } => self.0.click(s, c.font, x, y),
            _ => LegacyRequest::None,
        };
        legacy_out(PanelId::Succession, r)
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        if let Some(s) = c.feed.succession.as_ref() {
            self.0.draw(q, s, c.w, c.h, c.font);
        }
    }
}
