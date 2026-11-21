//! The plan of a ship's deck (src/ui/deckPlanWindow.js, opened by src/scenes/deckPlanDoor.js from the Fleet page's
//! Deck): her open deck from above, the fittings set on it picked, placed, dragged, turned and removed, and the layout
//! saved through the Fleet's act `deck` (fleetHost.js), which the save's Fleet ledger keeps.

use std::collections::HashMap;

use dfo_intent::{Intent, Player, UiAsk};
use dfo_rulesd::systems::naval::deck::NavalDeck;
use dfo_scene::naval::deck_fittings::Fitting;
use dfo_scenerules::ui::top::deck_plan_window::{place_refusal, Placed};
use dfo_ui::image::UiImage;
use dfo_ui::{Quads, TexId};
use dfo_ui_enhanced::sheet::{Sheet, View};
use dfo_ui_panes::deckplan::{paint, DeckGrid, DeckHit, DeckPlanWindow, DeckRequest, DeckWords, PlanView};

use super::{Feed, Out, PCtx, PEv, Panel, PanelId};

/// What the door hands the plan: her number and label, her hull's deck, her fittings as set, each fitting's box.
#[derive(Clone)]
pub struct DeckPlanFeed {
    pub uid: String,
    pub name: String,
    pub deck: NavalDeck,
    pub fittings: Vec<Fitting>,
    pub foot: HashMap<u32, [f64; 2]>,
}

impl DeckPlanFeed {
    fn grid(&self) -> DeckGrid {
        let g = &self.deck.g;
        DeckGrid { nx: g.nx, nz: g.nz, cell: g.cell, min_x: g.min_x, min_z: g.min_z, y: g.y.clone() }
    }
    fn foot(&self, m: u32) -> Option<[f64; 2]> {
        self.foot.get(&m).copied()
    }
    /// deckPlanWindow.js placeRefusal over her deck: why `me` cannot stand where it is among `others`.
    fn refusal(&self, me: &Fitting, others: &[Fitting]) -> Option<String> {
        let placed = |f: &Fitting| Placed { m: f.m, x: f.x, z: f.z, yaw: f.yaw as f64 };
        let others: Vec<Placed> = others.iter().map(placed).collect();
        place_refusal(&|x, z| self.deck.walkable(x, z), [me.x, me.z], &others, Some(&placed(me)), &|m| self.foot(m))
    }
}

/// The Fleet's act `deck` for ship `uid` (fleetHost.js act(uid, 'deck', list)): her number, then each fitting as
/// "m x z yaw".
pub fn deck_ask(uid: &str, list: &[Fitting]) -> Intent {
    let mut args = vec![uid.to_string()];
    args.extend(list.iter().map(|f| format!("{} {} {} {}", f.m, f.x, f.z, f.yaw)));
    Intent::Ui(UiAsk { screen: "fleet".into(), verb: "deck".into(), args })
}

pub fn make(id: PanelId, f: &Feed, _p: &Player) -> Option<Box<dyn Panel>> {
    let d = f.deck_plan.as_ref().filter(|_| id == PanelId::DeckPlan)?;
    let words = DeckWords::default();
    Some(Box::new(DeckPlan { win: DeckPlanWindow::new(d.fittings.clone(), &words), words, sheet: Sheet::new() }))
}

struct DeckPlan {
    win: DeckPlanWindow,
    words: DeckWords,
    sheet: Sheet<DeckHit>,
}

impl DeckPlan {
    /// The plan's frame on this window and the canvas point under a screen point.
    fn plan_at(v: &View, d: &DeckPlanFeed, x: f64, y: f64) -> (PlanView, f64, f64) {
        let r = DeckPlanWindow::plan_rect(v);
        (PlanView::new(&d.grid(), r.w, r.h), x - r.x, y - r.y)
    }

    fn out(&mut self, r: Option<DeckRequest>, d: &DeckPlanFeed) -> Out {
        match r {
            Some(DeckRequest::Close) => Out::Close,
            Some(DeckRequest::Save(list)) => Out::Send(deck_ask(&d.uid, &list)),
            None => Out::None,
        }
    }
}

impl Panel for DeckPlan {
    fn id(&self) -> PanelId {
        PanelId::DeckPlan
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let (Some(d), Some(art)) = (c.feed.deck_plan.as_ref(), c.enh) else { return Out::Close };
        let v = View::new(c.w, c.h, c.dress, art.fonts(c.dress));
        let check = |me: &Fitting, others: &[Fitting]| d.refusal(me, others);
        let foot = |m: u32| d.foot(m);
        match ev {
            PEv::Key { code, .. } => {
                let r = self.win.key(code, &check, &self.words);
                self.out(r, d)
            }
            PEv::Wheel { dy, .. } => {
                self.win.wheel(&v, dy);
                Out::None
            }
            PEv::Down { x, y, right: false, .. } => match self.sheet.hit_at(x, y) {
                Some(DeckHit::Plan) => {
                    let (view, sx, sy) = Self::plan_at(&v, d, x, y);
                    self.win.press(&view, sx, sy, &foot, &check, &self.words);
                    Out::None
                }
                Some(h) => {
                    let r = self.win.hit(&h, &check, &self.words);
                    self.out(r, d)
                }
                None => Out::None,
            },
            PEv::Move { x, y, .. } => {
                let (view, sx, sy) = Self::plan_at(&v, d, x, y);
                self.win.drag(&view, sx, sy, &check);
                Out::None
            }
            PEv::Up { .. } => {
                self.win.drop_drag();
                Out::None
            }
            _ => Out::None,
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, up: &mut dyn FnMut(&UiImage) -> TexId) {
        let (Some(d), Some(art)) = (c.feed.deck_plan.as_ref(), c.enh) else { return };
        let v = View::new(c.w, c.h, c.dress, art.fonts(c.dress));
        let r = DeckPlanWindow::plan_rect(&v);
        let grid = d.grid();
        let view = PlanView::new(&grid, r.w, r.h);
        let (w, h) = (r.w.max(1.0) as u32, r.h.max(1.0) as u32);
        let picture = paint(&grid, &view, &self.win, &|m| d.foot(m), w, h);
        let tex = up(&picture.image());
        self.sheet = self.win.sheet(&v, Some(tex), &view, &d.name, &self.words);
        art.paint(q, c.dress, &self.sheet);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_saved_layout_goes_out_as_the_fleets_deck_act_for_her() {
        let list = [Fitting { m: 41815, x: 0.5, z: -1.0, yaw: 3 }];
        let Intent::Ui(a) = deck_ask("7", &list) else { panic!("an ask") };
        assert_eq!((a.screen.as_str(), a.verb.as_str()), ("fleet", "deck"));
        assert_eq!(a.args, vec!["7".to_string(), "41815 0.5 -1 3".to_string()]);
    }
}
