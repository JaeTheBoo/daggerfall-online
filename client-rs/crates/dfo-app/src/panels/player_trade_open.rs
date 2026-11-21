//! The player trade window (src/ui/playerTradeDoor.js createPlayerTradeWindow over
//! src/ui/enhanced/enhancedPlayerTrade.js): dfo-ui-enhanced's player_trade sheet, drawn from the feed's frame
//! (netfeed_open.rs fill_trade_window), its presses sent as the session's own acts (`trade.offer`, `trade.remove`,
//! `trade.gold`, `trade.lock`, `trade.unlock`, `trade.confirm`, `trade.cancel`). The session decides every outcome.
//!
//! shortcut: one press picks a row (no double-click), and Offer offers the whole stack (no how-many field); upgrade
//! when the detail strip's count field is wired.

use dfo_ui::widgets::{FieldAct, TextInput};
use dfo_ui::Quads;
use dfo_ui_enhanced::goods::common::Key;
use dfo_ui_enhanced::goods::player_trade::{self, Detail, PlayerTradeData, PlayerTradeRequest as R, Side};
use dfo_ui_enhanced::sheet::{Sheet, View};

use super::{ask, Out, PCtx, PEv, Panel, PanelId, TexId, UiImage};

/// The gold box's most digits.
const GOLD_MAX: usize = 9;

pub struct PlayerTrade {
    tab: usize,
    picked: Option<(u64, Side)>,
    gold: Option<TextInput>,
    last: Sheet<R>,
}

pub fn make() -> PlayerTrade {
    PlayerTrade { tab: 0, picked: None, gold: None, last: Sheet::new() }
}

fn send(verb: &str, arg: String) -> Out {
    Out::Send(ask(PanelId::PlayerTrade, verb, vec![arg]))
}

impl PlayerTrade {
    /// The feed's frame with this window's own page, pick and gold text.
    fn data(&self, c: &PCtx) -> Option<PlayerTradeData> {
        let mut d = (*c.feed.player_trade.as_ref()?.1).clone();
        d.tab = self.tab;
        if let Some(g) = &self.gold {
            d.my_gold = g.text.clone();
        }
        d.selected = self.picked.and_then(|(id, side)| {
            let list = match side {
                Side::Pack => &d.pack,
                Side::Offer => &d.offer,
                Side::Theirs => &d.theirs,
            };
            let line = list.iter().find(|l| l.id == id)?.clone();
            Some((id, side, Detail { line, ..Detail::default() }))
        });
        Some(d)
    }

    fn press(&mut self, r: R, d: &PlayerTradeData) -> Out {
        match r {
            R::Tab(i) => self.tab = i,
            R::Row { id, side } => self.picked = Some((id, side)),
            R::DetailClose => self.picked = None,
            R::Offer => {
                let Some((id, _, det)) = &d.selected else { return Out::None };
                let n = det.line.stack.unwrap_or(1).max(1);
                self.picked = None;
                return send("trade.offer", format!("{id}:{n}"));
            }
            R::Remove => {
                let Some((id, _, _)) = &d.selected else { return Out::None };
                let id = *id;
                self.picked = None;
                return send("trade.remove", id.to_string());
            }
            R::Gold => self.gold = Some(TextInput::new(&d.my_gold, GOLD_MAX)),
            R::Cancel => return send("trade.cancel", "-".into()),
            R::Close => return Out::Close,
            R::Lock if d.my_lock => return send("trade.unlock", "-".into()),
            R::Lock => return send("trade.lock", "-".into()),
            R::Confirm => return send("trade.confirm", "-".into()),
            R::Inside => {}
        }
        Out::None
    }
}

impl Panel for PlayerTrade {
    fn id(&self) -> PanelId {
        PanelId::PlayerTrade
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(d) = self.data(c) else { return Out::Close };
        if let (Some(g), PEv::Key { code, ch, .. }) = (self.gold.as_mut(), &ev) {
            let ch = ch.filter(|c| c.is_ascii_digit());
            match g.key(code, ch) {
                Some(FieldAct::Submit(t)) => {
                    self.gold = None;
                    return send("trade.gold", t.trim().parse::<i64>().unwrap_or(0).to_string());
                }
                Some(FieldAct::Cancel) => self.gold = None,
                None => {}
            }
            return Out::None;
        }
        match ev {
            PEv::Key { code: "Escape", .. } => match player_trade::key(&d, Key::Back) {
                Some(r) => self.press(r, &d),
                None => Out::None,
            },
            PEv::Down { x, y, right: false, .. } => {
                self.gold = None;
                match self.last.hit_at(x, y) {
                    Some(r) => self.press(r, &d),
                    None => Out::None,
                }
            }
            _ => Out::None,
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        let (Some(art), Some(d)) = (c.enh, self.data(c)) else { return };
        let v = View::new(c.w, c.h, c.dress, art.fonts(c.dress));
        let s = player_trade::sheet(&v, &d);
        art.paint(q, c.dress, &s);
        self.last = s;
    }
}
