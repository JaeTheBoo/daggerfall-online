//! dfo-ui-desk's windows in the app: the bank's purchase window, the spell icon picker, the item maker, a peer's
//! social menu, the spyglass, the lockpick, the Wyrd Sister, the shipyard, a peer's profile card, the stats card, a
//! revenant's sky and the PvP spell menu. Each reads its state from the [`Feed`] and answers its presses as
//! requests; the world decides what they come to.

use dfo_intent::Player;
use dfo_ui::hud::Art;
use dfo_ui::image::{load_img_art, UiImage};
use dfo_ui::{Quads, TexId};
use dfo_ui_desk::bank::{BankPurchaseWindow, PurchaseArt, PurchaseRequest};
use dfo_ui_desk::captain::{CaptainLaw, CaptainSky, CaptainSkyData};
use dfo_ui_desk::iconpicker::{SpellIconPicker, CLASSIC_ICONS_HEADER};
use dfo_ui_desk::itemmaker::{ItemMakerArt, ItemMakerWindow, MakerRequest};
use dfo_ui_desk::lockpick::{LockRequest, LockpickWindow};
use dfo_ui_desk::profile::{ProfileRequest, ProfileWindow};
use dfo_ui_desk::pvpmenu::{draw_drop_bar, PvpMenuRequest, PvpSpellMenu};
use dfo_ui_desk::shipyard::{ShipyardRequest, ShipyardWindow};
use dfo_ui_desk::sky::{SkyRequest, SkyWindow};
use dfo_ui_desk::social::{SocialMenu, SocialRequest};
use dfo_ui_desk::spyglass::{tube_image, SpyglassView};
use dfo_ui_desk::stats::{StatsCard, StatsHits};
use dfo_ui_desk::wyrd::{WyrdRequest, WyrdWindow};
use dfo_ui_panes::cards::coven::{CovenRequest, CovenWindow, COVEN_IMG};
use dfo_ui_world::gate::Hud;
use dfo_ui_world::kit::upload_image;

use super::{arena2_palette, arena2_read, ask, req, Feed, Out, PCtx, PEv, Panel, PanelId};

pub fn make(id: PanelId, f: &Feed, _p: &Player) -> Option<Box<dyn Panel>> {
    Some(match id {
        PanelId::Bank if f.bank.is_some() => {
            let ships = f.bank.as_ref().is_some_and(|b| b.0);
            Box::new(Bank { win: BankPurchaseWindow::new(ships), art: None, tried: false })
        }
        PanelId::IconPicker => {
            Box::new(Picker { win: SpellIconPicker::new(CLASSIC_ICONS_HEADER), icons: None, tried: false })
        }
        PanelId::ItemMaker if f.item_maker.is_some() => {
            Box::new(Maker { win: ItemMakerWindow::default(), art: None, tried: false })
        }
        PanelId::PeerMenu => {
            let (name, peer, acts) = f.peer_menu.as_ref()?;
            let mut m = SocialMenu::default();
            m.show(name, peer, acts, true);
            Box::new(PeerMenu(m))
        }
        PanelId::Spyglass if f.glass.is_some() => Box::new(Glass { view: SpyglassView::default(), tube: None }),
        PanelId::Lockpick => {
            let l = f.lock.as_ref()?;
            Box::new(Lock(LockpickWindow::new(&l.what, &l.difficulty, l.seed, l.gentle), 0))
        }
        PanelId::Wyrd if f.wyrd.is_some() => Box::new(Wyrd(WyrdWindow::default(), Vec::new())),
        PanelId::Shipyard if f.shipyard.is_some() => Box::new(Shipyard(ShipyardWindow::default(), Vec::new())),
        PanelId::Profile => {
            let (peer, view) = f.profile_card.as_ref()?;
            let mut card = ProfileWindow::default();
            card.show(peer, view.clone());
            Box::new(Profile(card))
        }
        PanelId::Stats if f.stats_card.is_some() => {
            let mut card = StatsCard::default();
            card.flipped = true;
            Box::new(Stats(card, None))
        }
        PanelId::Sky if f.sky.is_some() => Box::new(Sky(None)),
        PanelId::Captain if f.captain.is_some() => Box::new(Captain(None, Vec::new())),
        PanelId::Coven if f.coven => Box::new(Coven(CovenWindow::default(), false, Vec::new())),
        PanelId::PvpMenu if f.pvp_kit.is_some() => {
            let mut m = PvpSpellMenu::default();
            m.open_menu();
            Box::new(Pvp(m, None))
        }
        _ => return None,
    })
}

/// The lockpick's door: what is locked, how hard, its key's seed and whether the gentle rule holds.
#[derive(Debug, Clone, PartialEq)]
pub struct LockDoor {
    pub what: String,
    pub difficulty: String,
    pub seed: u32,
    pub gentle: bool,
    pub view: dfo_ui_desk::lockpick::LockView,
    /// The machine's last answer and its count, for the window's words and moment (`answered`).
    pub answer: Option<(u32, dfo_ui_desk::lockpick::Answer)>,
}

fn sent<R: std::fmt::Debug>(id: PanelId, rs: Vec<R>, close: impl Fn(&R) -> bool) -> Out {
    let mut out = Out::None;
    for r in rs {
        out = if close(&r) { Out::SendClose(req(id, &r)) } else { Out::Send(req(id, &r)) };
    }
    out
}

struct Bank {
    win: BankPurchaseWindow,
    art: Option<PurchaseArt>,
    tried: bool,
}

impl Panel for Bank {
    fn id(&self) -> PanelId {
        PanelId::Bank
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some((_, rows)) = c.feed.bank.as_ref() else { return Out::Close };
        let n = rows.len();
        let r = match ev {
            PEv::Key { code, .. } => self.win.key(code, n),
            PEv::Down { v: Some((x, y)), right: false, .. } => self.win.click(x, y, n),
            PEv::Move { v: Some((_, y)), .. } => {
                self.win.hover(y, false, n);
                PurchaseRequest::None
            }
            PEv::Up { .. } => {
                self.win.release();
                PurchaseRequest::None
            }
            PEv::Wheel { dy, .. } => {
                self.win.wheel(dy, n);
                PurchaseRequest::None
            }
            _ => PurchaseRequest::None,
        };
        match r {
            PurchaseRequest::None => Out::None,
            PurchaseRequest::Close => Out::Close,
            r => Out::Send(req(PanelId::Bank, &r)),
        }
    }
    fn frame(&mut self, dt: f64, _c: &PCtx) -> Out {
        self.win.tick(dt);
        Out::None
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, up: &mut dyn FnMut(&UiImage) -> TexId) {
        let Some((_, rows)) = c.feed.bank.as_ref() else { return };
        if !self.tried {
            self.tried = true;
            self.art = arena2_palette().and_then(|pal| {
                let mut img = |n: &str| load_img_art(&arena2_read, &pal, n, up).ok();
                Some(PurchaseArt { base: img("BANK01I0.IMG")?, arrows: img("BANK01I1.IMG").zip(img("BANK01I2.IMG")) })
            });
        }
        if let Some(art) = &self.art {
            // shortcut: the house or ship model's preview is not drawn in its rect; upgrade with the model pass.
            let _preview = self.win.draw(q, art, c.font, rows, c.w, c.h, 0.0);
        }
    }
}

struct Picker {
    win: SpellIconPicker,
    icons: Option<Art>,
    tried: bool,
}

impl Panel for Picker {
    fn id(&self) -> PanelId {
        PanelId::IconPicker
    }
    fn input(&mut self, ev: PEv, _c: &PCtx) -> Out {
        match ev {
            PEv::Key { code, .. } => self.win.key(code),
            PEv::Down { v: Some((x, y)), right: false, .. } => self.win.click(x, y),
            PEv::Move { v: Some((x, y)), .. } => self.win.hover(x, y, false),
            PEv::Up { .. } => self.win.release(),
            PEv::Wheel { dy, .. } => self.win.wheel(dy.signum()),
            _ => {}
        }
        match self.win.closed {
            // `Some(None)` keeps the old icon: nothing to ask
            Some(Some(i)) => Out::SendClose(ask(PanelId::IconPicker, "Pick", vec![i.to_string()])),
            Some(None) => Out::Close,
            None => Out::None,
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, up: &mut dyn FnMut(&UiImage) -> TexId) {
        if !self.tried {
            self.tried = true;
            self.icons = arena2_palette().and_then(|pal| load_img_art(&arena2_read, &pal, "ICON00I0.IMG", up).ok());
        }
        self.win.draw(q, Some(c.font), self.icons, c.w, c.h);
    }
}

struct Maker {
    win: ItemMakerWindow,
    art: Option<ItemMakerArt>,
    tried: bool,
}

impl Panel for Maker {
    fn id(&self) -> PanelId {
        PanelId::ItemMaker
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(s) = c.feed.item_maker.as_deref() else { return Out::Close };
        let r = match ev {
            PEv::Key { code, .. } => self.win.key(code),
            PEv::Down { v: Some((x, y)), right: false, .. } => Some(self.win.click(s, x, y)),
            PEv::Move { v: Some((x, y)), .. } => {
                self.win.hover(x, y);
                None
            }
            PEv::Wheel { dy, .. } => {
                self.win.wheel(s, PEv::dir(dy));
                None
            }
            _ => None,
        };
        match r {
            None | Some(MakerRequest::None) | Some(MakerRequest::Scrolled) => Out::None,
            Some(MakerRequest::Close) => Out::Close,
            Some(r) => Out::Send(req(PanelId::ItemMaker, &r)),
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, up: &mut dyn FnMut(&UiImage) -> TexId) {
        let Some(s) = c.feed.item_maker.as_deref() else { return };
        if !self.tried {
            self.tried = true;
            self.art = arena2_palette().and_then(|pal| {
                let mut img = |n: &str| load_img_art(&arena2_read, &pal, n, up).ok();
                Some(ItemMakerArt { base: img("ITEM00I0.IMG")?, tabs: img("ITEM01I0.IMG")?, boxes: None })
            });
        }
        if let Some(art) = &self.art {
            // shortcut: FONT0004's row words are drawn in the window's own font; upgrade when PCtx carries both.
            self.win.draw(q, art, s, c.w, c.h, c.font, c.font);
        }
    }
}

struct PeerMenu(SocialMenu);

impl Panel for PeerMenu {
    fn id(&self) -> PanelId {
        PanelId::PeerMenu
    }
    fn input(&mut self, ev: PEv, _c: &PCtx) -> Out {
        let rs: Vec<SocialRequest> = match ev {
            PEv::Key { code, .. } => self.0.key(code, false).into_iter().collect(),
            PEv::Move { x, y, .. } => {
                self.0.pointer_move(x, y);
                Vec::new()
            }
            PEv::Down { x, y, right: false, .. } => self.0.press(x, y),
            _ => Vec::new(),
        };
        let mut out = Out::None;
        for r in rs {
            out = match r {
                SocialRequest::Act(a) => Out::SendClose(ask(PanelId::PeerMenu, &a.k, vec![a.peer])),
                SocialRequest::Closed => Out::Close,
                SocialRequest::Opened => out,
            };
        }
        out
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        self.0.draw(q, c.font, Hud::new(c.w, c.h));
    }
}

struct Glass {
    view: SpyglassView,
    tube: Option<((u32, u32), Art)>,
}

impl Panel for Glass {
    fn id(&self) -> PanelId {
        PanelId::Spyglass
    }
    fn input(&mut self, ev: PEv, _c: &PCtx) -> Out {
        match ev {
            PEv::Key { code: "Escape", .. } => Out::Close,
            PEv::Down { x, y, .. } => match self.view.press(x, y) {
                Some(r) => Out::Send(req(PanelId::Spyglass, &r)),
                None => Out::None,
            },
            _ => Out::None,
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, up: &mut dyn FnMut(&UiImage) -> TexId) {
        let Some((model, keys)) = c.feed.glass.as_ref() else { return };
        let size = (c.w as u32, c.h as u32);
        if self.tube.is_none_or(|(s, _)| s != size) {
            self.tube = Some((size, upload_image(&tube_image(size.0, size.1, true), up)));
        }
        let tube = self.tube.map(|t| t.1);
        self.view.draw(q, c.font, Hud::new(c.w, c.h), [0.0, 0.0, c.w, c.h], tube, model, keys, false, false);
    }
}

struct Lock(LockpickWindow, u32);

impl Panel for Lock {
    fn id(&self) -> PanelId {
        PanelId::Lockpick
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(l) = c.feed.lock.as_ref() else { return Out::Close };
        let rs: Vec<LockRequest> = match ev {
            PEv::Key { code, .. } => self.0.key(&l.view, code, false).into_iter().collect(),
            PEv::Move { x, y, .. } => self.0.pointer_move(&l.view, x, y).into_iter().collect(),
            PEv::Down { x, y, right: false, .. } => self.0.click(&l.view, x, y),
            _ => Vec::new(),
        };
        sent(PanelId::Lockpick, rs, |r| *r == LockRequest::Leave)
    }
    fn frame(&mut self, dt: f64, c: &PCtx) -> Out {
        self.0.tick(dt);
        // a new answer of the machine: its words and moment, and a break or an open told the door (`deps.onAnswer`)
        let Some(l) = c.feed.lock.as_ref() else { return Out::None };
        match l.answer {
            Some((n, a)) if n != self.1 => {
                self.1 = n;
                sent(PanelId::Lockpick, self.0.answered(&l.view, a).into_iter().collect(), |_| false)
            }
            _ => Out::None,
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, up: &mut dyn FnMut(&UiImage) -> TexId) {
        if let Some(l) = c.feed.lock.as_ref() {
            self.0.draw(q, c.font, &l.view, c.w, c.h, c.now, up);
        }
    }
}

struct Wyrd(WyrdWindow, dfo_ui_desk::wyrd::WyrdHits);

impl Panel for Wyrd {
    fn id(&self) -> PanelId {
        PanelId::Wyrd
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(s) = c.feed.wyrd.as_deref() else { return Out::Close };
        let r = match ev {
            PEv::Key { code, .. } => self.0.key(code),
            PEv::Down { x, y, right: false, .. } => {
                WyrdWindow::hit_at(&self.1, x, y).and_then(|hit| self.0.press(s, hit))
            }
            _ => None,
        };
        match r {
            Some(WyrdRequest::Close) => Out::Close,
            Some(r) => Out::Send(req(PanelId::Wyrd, &r)),
            None => Out::None,
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        if let Some(s) = c.feed.wyrd.as_deref() {
            let built = self.0.build(s, c.font);
            self.1 = self.0.draw(q, c.font, s, &built, c.w, c.h);
        }
    }
}

struct Shipyard(ShipyardWindow, dfo_ui_desk::shipyard::YardHits);

impl Panel for Shipyard {
    fn id(&self) -> PanelId {
        PanelId::Shipyard
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(s) = c.feed.shipyard.as_deref() else { return Out::Close };
        let built = self.0.build(s, c.font);
        let r = match ev {
            PEv::Key { code, ch, .. } => self.0.key(code, ch),
            PEv::Down { x, y, right: false, .. } => {
                ShipyardWindow::hit_at(&self.1, x, y).and_then(|hit| self.0.press(s, &built, hit, c.now * 1000.0))
            }
            _ => None,
        };
        match r {
            Some(ShipyardRequest::Exit) => Out::Close,
            Some(r) => Out::Send(req(PanelId::Shipyard, &r)),
            None => Out::None,
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        if let Some(s) = c.feed.shipyard.as_deref() {
            let built = self.0.build(s, c.font);
            self.1 = self.0.draw(q, c.font, s, &built, c.w, c.h);
        }
    }
}

struct Profile(ProfileWindow);

impl Panel for Profile {
    fn id(&self) -> PanelId {
        PanelId::Profile
    }
    fn input(&mut self, ev: PEv, _c: &PCtx) -> Out {
        let r = match ev {
            PEv::Key { code, .. } => self.0.key(code, false),
            PEv::Down { x, y, right: false, .. } => match self.0.click(x, y) {
                Some(r) => r,
                // a press outside the card closes it
                None => return Out::Close,
            },
            _ => None,
        };
        match r {
            Some(ProfileRequest::Close) => Out::Close,
            Some(r) => Out::SendClose(req(PanelId::Profile, &r)),
            None if !self.0.is_open() => Out::Close,
            None => Out::None,
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        self.0.draw(q, c.font, c.w, c.h);
    }
}

struct Stats(StatsCard, Option<StatsHits>);

/// The stats card's place: the paperdoll's flip side, 420 x 560 centred.
fn stats_rect(w: f64, h: f64) -> [f64; 4] {
    let (cw, ch) = (420.0_f64.min(w - 16.0), 560.0_f64.min(h - 16.0));
    [((w - cw) / 2.0).floor(), ((h - ch) / 2.0).floor(), cw, ch]
}

impl Panel for Stats {
    fn id(&self) -> PanelId {
        PanelId::Stats
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        match ev {
            PEv::Key { code: "Escape", .. } => Out::Close,
            PEv::Down { x, y, right: false, .. } => {
                if let Some(h) = &self.1 {
                    self.0.click(h, x, y, c.now * 1000.0);
                }
                Out::None
            }
            PEv::Wheel { dy, .. } => {
                self.0.wheel(dy);
                Out::None
            }
            _ => Out::None,
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        if let Some(s) = c.feed.stats_card.as_ref() {
            self.1 = Some(self.0.draw(q, c.font, s, stats_rect(c.w, c.h), c.w, c.h));
        }
    }
}

struct Sky(Option<SkyWindow>);

impl Panel for Sky {
    fn id(&self) -> PanelId {
        PanelId::Sky
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(s) = c.feed.sky.as_deref() else { return Out::Close };
        let win = self.0.get_or_insert_with(|| SkyWindow::new(s, c.w, c.h, false));
        let r = match ev {
            PEv::Key { code, .. } => win.key(s, code),
            PEv::Down { x, y, right, .. } => win.pointer_down(s, x, y, right),
            PEv::Move { x, y, .. } => {
                win.pointer_move(s, x, y);
                None
            }
            PEv::Up { x, y, .. } => win.pointer_up(s, x, y),
            PEv::Wheel { dy, x, y } => {
                win.wheel(x, y, dy);
                None
            }
            PEv::Lost => {
                win.cancel();
                None
            }
            _ => None,
        };
        match r {
            Some(SkyRequest::Close) => Out::Close,
            Some(SkyRequest::Click) | None => Out::None,
            Some(r) => Out::Send(req(PanelId::Sky, &r)),
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, up: &mut dyn FnMut(&UiImage) -> TexId) {
        let Some(s) = c.feed.sky.as_deref() else { return };
        let win = self.0.get_or_insert_with(|| SkyWindow::new(s, c.w, c.h, false));
        win.draw(q, c.font, s, up);
    }
}

/// src/systems/naval/captainTree.js's law (dfo-sysb), which the captain's sky asks for its holds, ways and sums.
pub struct SysbLaw;

impl CaptainLaw for SysbLaw {
    fn held(&self, ids: &[String], points: i64) -> Vec<String> {
        let pts = if points == i64::MAX { f64::INFINITY } else { points as f64 };
        captain_tree::held_stars(&serde_json::json!(ids), pts).into_iter().map(String::from).collect()
    }
    fn way_to(&self, held: &[String], id: &str) -> Option<Vec<String>> {
        captain_tree::way_to(&serde_json::json!(held), id).map(|w| w.into_iter().map(String::from).collect())
    }
    fn takes_back(&self, held: &[String], id: &str) -> Vec<String> {
        captain_tree::takes_back(&serde_json::json!(held), id).into_iter().map(String::from).collect()
    }
    fn star_stats(&self, held: &[String]) -> Vec<(String, f64)> {
        let s = captain_tree::star_stats(&serde_json::json!(held));
        captain_tree::CAPTAIN_STATS.iter().zip(s).map(|(k, v)| (k.to_string(), v)).collect()
    }
}

use dfo_sysb::naval::captain_tree;

/// The sky's stars and lines from dfo-sysb's captain tree, with the captain's level and the ledger's tree.
pub fn captain_data(captain: dfo_ui_desk::captain::CaptainInfo, committed: Vec<String>) -> CaptainSkyData {
    use dfo_ui_desk::captain::CaptainStar;
    use dfo_ui_world::firmament::NodeKind;
    let kind = |k: &str| match k {
        "start" => NodeKind::Start,
        "notable" => NodeKind::Notable,
        "keystone" => NodeKind::Keystone,
        _ => NodeKind::Small,
    };
    CaptainSkyData {
        stars: captain_tree::captain_stars()
            .iter()
            .map(|st| CaptainStar {
                id: st.id.into(),
                sec: st.sec.into(),
                kind: kind(st.kind),
                x: st.pos[0],
                y: st.pos[1],
                stats: st.stats.iter().map(|(k, v)| (k.to_string(), *v)).collect(),
            })
            .collect(),
        edges: captain_tree::captain_edges().into_iter().map(|(a, b)| (a.into(), b.into())).collect(),
        captain,
        committed,
    }
}

/// The captain's stars (the ship's captain window): the revenant sky's window over the captain tree; a commit goes to
/// the ledger as `setTree`, and the ledger's new tree answers the window.
struct Captain(Option<SkyWindow>, Vec<String>);

impl Panel for Captain {
    fn id(&self) -> PanelId {
        PanelId::Captain
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(d) = c.feed.captain.as_ref() else { return Out::Close };
        let s = CaptainSky::new(d.clone(), &SysbLaw);
        let win = self.0.get_or_insert_with(|| SkyWindow::new(&s, c.w, c.h, false));
        let r = match ev {
            PEv::Key { code, .. } => win.key(&s, code),
            PEv::Down { x, y, right, .. } => win.pointer_down(&s, x, y, right),
            PEv::Move { x, y, .. } => {
                win.pointer_move(&s, x, y);
                None
            }
            PEv::Up { x, y, .. } => win.pointer_up(&s, x, y),
            PEv::Wheel { dy, x, y } => {
                win.wheel(x, y, dy);
                None
            }
            PEv::Lost => {
                win.cancel();
                None
            }
            _ => None,
        };
        match r {
            Some(SkyRequest::Close) => Out::Close,
            Some(SkyRequest::Commit(ids)) => Out::Send(ask(PanelId::Captain, "setTree", ids)),
            Some(SkyRequest::Click) | None => Out::None,
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, up: &mut dyn FnMut(&UiImage) -> TexId) {
        let Some(d) = c.feed.captain.as_ref() else { return };
        let s = CaptainSky::new(d.clone(), &SysbLaw);
        let win = self.0.get_or_insert_with(|| SkyWindow::new(&s, c.w, c.h, false));
        // The ledger's tree moved: the window's commit is answered.
        if self.1 != d.committed {
            if !self.1.is_empty() {
                win.committed(&s, Ok(d.committed.clone()));
            }
            self.1 = d.committed.clone();
        }
        win.draw(q, c.font, &s, up);
    }
}

struct Pvp(PvpSpellMenu, Option<Vec<Art>>);

impl Pvp {
    /// ICON00I0's spell icons, each cut alone (the spellbook's `spellIconUrl`).
    fn icons(up: &mut dyn FnMut(&UiImage) -> TexId) -> Vec<Art> {
        let Some(pal) = arena2_palette() else { return Vec::new() };
        let Some(bytes) = arena2_read("ICON00I0.IMG") else { return Vec::new() };
        let Ok(img) = dfo_assets::img::ImgFile::load(&bytes, "ICON00I0.IMG", Some(pal)) else { return Vec::new() };
        let Some(sheet) = dfo_ui::image::img_rgba(&img) else { return Vec::new() };
        (0..69)
            .filter_map(|i| {
                let [sx, sy, sw, sh] = dfo_ui::spellbook::spell_icon_rect(sheet.width as f64, i)?.map(|v| v as u32);
                let mut rgba = Vec::with_capacity((sw * sh * 4) as usize);
                for y in sy..sy + sh {
                    let at = ((y * sheet.width + sx) * 4) as usize;
                    rgba.extend_from_slice(&sheet.rgba[at..at + (sw * 4) as usize]);
                }
                let pic = UiImage { width: sw, height: sh, rgba };
                Some(Art { tex: up(&pic), w: sw as f64, h: sh as f64 })
            })
            .collect()
    }
}

impl Panel for Pvp {
    fn id(&self) -> PanelId {
        PanelId::PvpMenu
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(v) = c.feed.pvp_kit.as_ref() else { return Out::Close };
        let rs = match ev {
            PEv::Key { code, .. } => self.0.key(code),
            PEv::Down { x, y, right: false, .. } => self.0.press(v, x, y, true),
            PEv::Up { x, y, right: false, .. } => self.0.press(v, x, y, false),
            _ => Vec::new(),
        };
        sent(PanelId::PvpMenu, rs, |r| *r == PvpMenuRequest::Close)
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, up: &mut dyn FnMut(&UiImage) -> TexId) {
        let Some(v) = c.feed.pvp_kit.as_ref() else { return };
        let icons = self.1.get_or_insert_with(|| Pvp::icons(up));
        let icon = |i: i64| icons.get(i as usize).copied();
        self.0.draw(q, c.font, v, c.w, c.h, &icon);
        // the panel's own drop bar while it is open: the app's hot bar has no PvP set to draw it
        // shortcut: the bar's ten slots are drawn empty (no PvP set in the feed); upgrade when the hot bar has one.
        draw_drop_bar(q, c.font, c.w, c.h, &[], &icon);
    }
}

/// The witches' coven popup (uib-panesc): its presses go out as `coven` asks; the summoning's and the quest's answer
/// boxes are the host's.
struct Coven(CovenWindow, bool, Vec<dfo_audio::cues::Cue>);

impl Panel for Coven {
    fn id(&self) -> PanelId {
        PanelId::Coven
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let r = match ev {
            PEv::Key { code, .. } => self.0.key_down(code, c.mods()),
            PEv::Down { v: Some((x, y)), right: false, .. } => self.0.click(x, y),
            _ => None,
        };
        // Every press but Escape and Enter plays ButtonClick.
        let quiet = matches!(ev, PEv::Key { code: "Escape" | "Enter" | "NumpadEnter", .. });
        if r.is_some() && !quiet {
            self.2.push(crate::sound::click());
        }
        match r {
            Some(CovenRequest::Exit) => Out::Close,
            Some(r) => Out::Send(dfo_intent::Intent::Ui(r.ask())),
            None => Out::None,
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, up: &mut dyn FnMut(&UiImage) -> TexId) {
        if !self.1 {
            self.1 = true;
            self.0.art = arena2_palette().and_then(|pal| load_img_art(&arena2_read, &pal, COVEN_IMG, up).ok());
        }
        self.0.draw(q, c.w, c.h, c.font);
    }
    fn sounds(&mut self) -> Vec<dfo_audio::cues::Cue> {
        std::mem::take(&mut self.2)
    }
}
