//! dfo-ui-world's windows in the app: the held map's sheets (see [`super::heldmap`]), the travel popup and the
//! journey's control strip, the ether chart, the wild zone map, the plunder, yard and fleet pages, the Elite Breach's
//! board, start, panel and recap, the Firmament, and the builder's POI editor, library, review, history and UV pages.
//! Every window here takes window pixels and DOM key codes, as the JS's do.

use dfo_intent::{Intent, Player};
use dfo_ui::image::UiImage;
use dfo_ui::native::native_metrics;
use dfo_ui::page::{Page, PageHit, PageView};
use dfo_ui::{Quads, TexId};
use dfo_ui_panes::refit::FigureheadPanel;
use dfo_ui_world::elitegates::{EgBoardWindow, EgPanel, EgRecap, EgStartWindow, StartRequest};
use dfo_ui_world::etherchart::{ChartRequest, EtherChartWindow};
use dfo_ui_world::firmament::{FirmamentRequest, FirmamentWindow};
use dfo_ui_world::fleet::{FleetPage, FleetPress, FleetRequest};
use dfo_ui_world::naval::plunder::{PlunderRequest, PlunderWindow};
use dfo_ui_world::naval::yard::{YardRequest, YardWindow};
use dfo_ui_world::naval::ActPage;
use dfo_ui_world::poi::editor::{PoiEditor, PoiRequest};
use dfo_ui_world::poi::library::{library_hit, library_page, LibraryRequest};
use dfo_ui_world::poi::review::{history_page, review_hit, review_page, HistoryRequest, ReviewRequest};
use dfo_ui_world::poi::uv::{uv_key, uv_page, UvRequest};
use dfo_ui_world::travel::control::{ControlRequest, TravelControl};
use dfo_ui_world::travel::pace::{draw_pace, pace_hit};
use dfo_ui_world::travel::popup::{PopupRequest, TravelPopup};
use dfo_ui_world::wild::zone::{legend_hit, paint_zone_map, zone_legend, zone_map_view, LegendRequest};

use super::{ask, req, Feed, Out, PCtx, PEv, Panel, PanelId};

pub fn make(id: PanelId, f: &Feed, p: &Player) -> Option<Box<dyn Panel>> {
    Some(match id {
        PanelId::HeldMap | PanelId::HeldTown | PanelId::HeldDungeon => return super::heldmap::make(id, f, p),
        PanelId::TravelPopup if f.popup.is_some() => Box::new(Popup(TravelPopup::new(true, false))),
        PanelId::Journey if f.pace.is_some() => {
            let mut c = TravelControl::default();
            c.show();
            Box::new(Journey(c))
        }
        PanelId::EtherChart => Box::new(Chart(EtherChartWindow::new(&f.chart.as_deref()?.word()))),
        PanelId::WildZone if f.wild.is_some() => Box::new(Wild(Page::default())),
        PanelId::Plunder if f.plunder.is_some() => Box::new(Plunder(PlunderWindow::default())),
        PanelId::Yard if f.yard.is_some() => Box::new(Yard(YardWindow::default())),
        PanelId::Fleet if f.fleet.is_some() => Box::new(Fleet(FleetPage::default(), FigureheadPanel::default(), None)),
        PanelId::EgBoard if f.eg_board.is_some() => Box::new(Board(EgBoardWindow::default())),
        PanelId::EgStart if f.eg_start.is_some() => Box::new(Start(EgStartWindow::default())),
        PanelId::EgPanel if f.eg_panel.is_some() => Box::new(Breach(EgPanel::default())),
        PanelId::EgRecap if f.eg_recap.is_some() => Box::new(RecapPanel(EgRecap::default())),
        PanelId::Firmament if f.firmament.is_some() => Box::new(Firmament(FirmamentWindow::new(1.0, 1.0), false)),
        PanelId::PoiEditor if f.poi.is_some() => Box::new(Poi(PoiEditor::default(), Page::default())),
        PanelId::PoiLibrary if f.library.is_some() => Box::new(Pages(id, Page::default())),
        PanelId::PoiReview if f.review.is_some() => Box::new(Pages(id, Page::default())),
        PanelId::PoiHistory if f.history.is_some() => Box::new(Pages(id, Page::default())),
        PanelId::PoiUv if f.uv.is_some() => Box::new(Pages(id, Page::default())),
        _ => return None,
    })
}

/// A request sent, or the window shut.
fn send_or_close<R: std::fmt::Debug>(id: PanelId, r: Option<R>, close: impl Fn(&R) -> bool) -> Out {
    match r {
        Some(r) if close(&r) => Out::Close,
        Some(r) => Out::Send(req(id, &r)),
        None => Out::None,
    }
}

/// The page kit's press, key or wheel on `v`.
fn page_hit(page: &mut Page, v: &PageView, ev: PEv) -> Option<PageHit> {
    match ev {
        PEv::Key { code, .. } => page.key(v, code),
        PEv::Down { v: Some((x, y)), right: false, .. } => page.hit(v, x, y),
        PEv::Wheel { dy, .. } => {
            page.scroll_by(v, PEv::dir(dy));
            None
        }
        _ => None,
    }
}

struct Popup(TravelPopup);

impl Panel for Popup {
    fn id(&self) -> PanelId {
        PanelId::TravelPopup
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(s) = c.feed.popup.as_deref() else { return Out::Close };
        let r = match ev {
            PEv::Key { code, .. } => self.0.key(code, None, s),
            PEv::KeyUp(_) => self.0.key_up(None),
            PEv::Down { v: Some((x, y)), right: false, .. } => self.0.click(x, y, s),
            PEv::Move { v: Some((x, y)), .. } => {
                self.0.hover(x, y);
                None
            }
            PEv::Wheel { dy, .. } => {
                self.0.wheel(PEv::dir(dy), s);
                None
            }
            _ => None,
        };
        popup_out(r)
    }
    fn frame(&mut self, dt: f64, c: &PCtx) -> Out {
        match c.feed.popup.as_deref() {
            Some(s) => popup_out(self.0.tick(dt, s)),
            None => Out::Close,
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        if let Some(s) = c.feed.popup.as_deref() {
            self.0.draw(q, native_metrics(c.w, c.h), c.font, None, Some(c.boxes), s);
        }
    }
}

fn popup_out(r: Option<PopupRequest>) -> Out {
    match r {
        None => Out::None,
        Some(PopupRequest::Exit) => Out::Close,
        // The choice goes; the quote stays with the world, which priced it.
        Some(PopupRequest::Travel { choice, .. }) => {
            Out::SendClose(ask(PanelId::TravelPopup, "Travel", vec![format!("{choice:?}")]))
        }
        Some(r) => Out::Send(req(PanelId::TravelPopup, &r)),
    }
}

/// The journey's control strip and its pace dials, while a journey runs.
struct Journey(TravelControl);

impl Panel for Journey {
    fn id(&self) -> PanelId {
        PanelId::Journey
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(s) = c.feed.pace.as_deref() else { return Out::Close };
        let (r, pace) = match ev {
            PEv::Key { code, own, .. } => (self.0.key(code, own), None),
            PEv::Down { v: Some((x, y)), right: false, .. } => match pace_hit(x, y, s) {
                Some(p) => (None, Some(p)),
                None => (self.0.click(x, y), None),
            },
            _ => (None, None),
        };
        if let Some(p) = pace {
            return Out::Send(req(PanelId::Journey, &p));
        }
        match r {
            None | Some(ControlRequest::Swallowed) => Out::None,
            Some(ControlRequest::OpenMap) => Out::Classic(crate::screens::Screen::Travel),
            Some(r) => Out::Send(req(PanelId::Journey, &r)),
        }
    }
    fn frame(&mut self, dt: f64, c: &PCtx) -> Out {
        if let Some(s) = c.feed.pace.as_deref() {
            self.0.set_rate(self.0.rate, s.on_road());
        }
        self.0.tick(dt);
        Out::None
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        let m = native_metrics(c.w, c.h);
        self.0.draw(q, m, c.font, None);
        if let Some(s) = c.feed.pace.as_deref() {
            draw_pace(q, m, c.font, s);
        }
    }
}

/// The ether chart, at sea past the Veil: the map keys close it again, O the Overworld.
struct Chart(EtherChartWindow);

impl Panel for Chart {
    fn id(&self) -> PanelId {
        PanelId::EtherChart
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(s) = c.feed.chart.as_deref() else { return Out::Close };
        let (w, h) = (c.w, c.h);
        let r = match ev {
            PEv::Key { code, own, .. } => self.0.key(s, code, own, w, h),
            PEv::Down { x, y, right: false, .. } => self.0.press(s, x, y, w, h),
            PEv::Move { x, y, .. } => {
                self.0.moved(s, c.font, x, y, w, h);
                None
            }
            PEv::Up { x, y, .. } => {
                self.0.release(s, c.font, x, y, w, h);
                None
            }
            // The chart reads a line notch as 40 pixels.
            PEv::Wheel { dy, x, y } => {
                self.0.wheel(dy, x, y, w, h);
                None
            }
            PEv::Lost => {
                self.0.cancel();
                None
            }
            _ => None,
        };
        match r {
            None => Out::None,
            Some(ChartRequest::Close) => Out::Close,
            Some(r) => Out::SendClose(req(PanelId::EtherChart, &r)),
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, up: &mut dyn FnMut(&UiImage) -> TexId) {
        if let Some(s) = c.feed.chart.as_deref() {
            self.0.draw(q, s, c.font, c.w, c.h, up);
        }
    }
}

/// The wild zone map with its legend at the right.
struct Wild(Page);

/// The legend's side panel, pixels (the JS's side panel's width).
const LEGEND_W: f64 = dfo_ui_world::wild::zone::ZONE_LEGEND_W;

impl Panel for Wild {
    fn id(&self) -> PanelId {
        PanelId::WildZone
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(w) = c.feed.wild.as_ref() else { return Out::Close };
        let v = zone_legend(w.legend, w.words.as_ref());
        // The legend is drawn in its own box at the window's right: presses there are its, shifted to its frame.
        let ev = match ev {
            PEv::Down { x, y, right, .. } => {
                let (lx, ly) = (x - (c.w - LEGEND_W), y);
                let v = dfo_ui::native::point_to_native(native_metrics(LEGEND_W, c.h), lx, ly);
                PEv::Down { v, x: lx, y: ly, right }
            }
            e => e,
        };
        if let PEv::Key { code: "Escape", .. } = ev {
            return Out::Close;
        }
        match page_hit(&mut self.0, &v, ev).and_then(|hit| legend_hit(w.legend, &v, hit)) {
            Some(LegendRequest::Back) => Out::Close,
            Some(r) => Out::Send(req(PanelId::WildZone, &r)),
            None => Out::None,
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, up: &mut dyn FnMut(&UiImage) -> TexId) {
        let Some(wf) = c.feed.wild.as_ref() else { return };
        let (w, h) = (c.w, c.h);
        if let Some(view) = zone_map_view(&wf.mask, w, h, LEGEND_W) {
            let mut canvas = dfo_ui_world::canvas::Canvas::new(w as u32, h as u32);
            canvas.clear(dfo_ui_world::town::sheet::PAPER);
            let measure = |t: &str, size: f64| dfo_ui::text::measure_text(&c.font.fnt, t) * size / 11.0;
            let labels = paint_zone_map(&mut canvas, &view, &wf.mask, &wf.ink, &wf.places, 2.5, &measure);
            let art = dfo_ui_world::kit::upload_image(&canvas.image(), up);
            dfo_ui_world::kit::draw_art(q, art, ONE, [0.0, 0.0, w, h]);
            for (p, (x, y), size) in labels {
                dfo_ui::text::draw_text(q, c.font, &p.name, x, y, size / 11.0, [0.15, 0.1, 0.05, 1.0]);
            }
        }
        let legend = zone_legend(wf.legend, wf.words.as_ref());
        let mut lq = Quads::new();
        self.0.draw(&mut lq, &legend, LEGEND_W, h, c.font);
        q.extend(lq.into_iter().map(|mut quad| {
            quad.x += w - LEGEND_W;
            quad
        }));
    }
}

/// Window pixels as they are.
const ONE: dfo_ui::native::Metrics = dfo_ui::native::Metrics { s: 1.0, ox: 0.0, oy: 0.0 };

struct Plunder(PlunderWindow);

impl Panel for Plunder {
    fn id(&self) -> PanelId {
        PanelId::Plunder
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(s) = c.feed.plunder.as_deref() else { return Out::Close };
        let built = self.0.build(s, c.font);
        let r = match ev {
            PEv::Key { code, .. } => self.0.key(&built, code),
            e => page_hit(&mut self.0.page, &built.view, e).and_then(|hit| self.0.press(&built, hit, s.raid())),
        };
        match r {
            Some(PlunderRequest::Exit(_)) => Out::SendClose(req(PanelId::Plunder, r.as_ref().expect("an exit"))),
            r => send_or_close(PanelId::Plunder, r, |_| false),
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        if let Some(s) = c.feed.plunder.as_deref() {
            let built = self.0.build(s, c.font);
            self.0.page.draw(q, &built.view, c.w, c.h, c.font);
        }
    }
}

struct Yard(YardWindow);

impl Panel for Yard {
    fn id(&self) -> PanelId {
        PanelId::Yard
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(s) = c.feed.yard.as_deref() else { return Out::Close };
        let built = self.0.build(s, c.font);
        let r = match ev {
            PEv::Key { code, .. } => self.0.key(&built, code),
            e => page_hit(&mut self.0.page, &built.view, e).and_then(|hit| self.0.press(s, &built, hit)),
        };
        match r {
            // the tab shown goes up: the harbourmaster's has the sea's boards read (seaSeasonHost.js office)
            Some(t @ YardRequest::Tab(_)) => Out::Send(req(PanelId::Yard, &t)),
            Some(YardRequest::Exit(_)) => Out::SendClose(req(PanelId::Yard, r.as_ref().expect("an exit"))),
            r => send_or_close(PanelId::Yard, r, |_| false),
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        if let Some(s) = c.feed.yard.as_deref() {
            let built = self.0.build(s, c.font);
            self.0.page.draw(q, &built.view, c.w, c.h, c.font);
        }
    }
}

/// The Fleet page and her carving's panel (src/ui/fleetPage.js with src/ui/figureheadPanel.js): the panel's rows
/// stand under the card's acts, as the page's own panels, her carving's picture on the rows left blank above them.
struct Fleet(FleetPage, FigureheadPanel, Option<((usize, i64), UiImage)>);

/// The blank rows the carving's picture stands on, and its width (virtual pixels; the JS draws it 120 CSS px wide).
const CARVING_PIC_ROWS: usize = 5;
const CARVING_PIC_W: f64 = 60.0;

impl Fleet {
    /// The page built, the carving's rows put under the Figurehead button's row: the page and, while the panel is
    /// open, the ship's uid, the carving she wears, the first carving row and how many rows it holds.
    fn built(&self, s: &dyn dfo_ui_world::fleet::FleetState, c: &PCtx) -> (ActPage<FleetPress>, Option<Carving>) {
        let mut built = self.0.build(s, c.font);
        let Some(uid) = self.1.open.clone() else { return (built, None) };
        let is_button = |r: &Option<FleetPress>| matches!(r, Some(FleetPress::Ask(FleetRequest::Figurehead { uid: u })) if *u == uid);
        let Some(at) = built.acts.iter().position(|row| row.iter().any(is_button)) else { return (built, None) };
        let (worn, paint) = c.feed.fleet_carvings.get(&uid).copied().unwrap_or((0, 0));
        let rows = self.1.rows(worn).rows;
        let n = rows.len();
        let blank = std::iter::repeat_with(dfo_ui::page::Row::default).take(CARVING_PIC_ROWS);
        built.view.rows.splice(at + 1..at + 1, blank.chain(rows));
        built.acts.splice(at + 1..at + 1, std::iter::repeat_with(Vec::new).take(CARVING_PIC_ROWS + n));
        let pic = at + 1;
        (built, Some(Carving { uid, worn, paint, pic, first: pic + CARVING_PIC_ROWS, n }))
    }
}

/// The carving panel's place in the built page.
struct Carving {
    uid: String,
    worn: usize,
    paint: i64,
    /// The picture's first blank row.
    pic: usize,
    first: usize,
    n: usize,
}

/// `carvingSvg(chosen, paint)`: the carving in the ship paints (shipLivery.js SHIP_PAINTS past none), None for none.
fn carving_image(n: usize, paint: i64) -> Option<UiImage> {
    use dfo_scene::ships::ship_livery_art::SHIP_PAINTS;
    let paints: Vec<[f64; 3]> = SHIP_PAINTS[1..].iter().flatten().map(|c| c.map(f64::from)).collect();
    Some(dfo_ui_panes::refit::carving_picture(n, paint, &paints, 240)?.image())
}

impl Panel for Fleet {
    fn id(&self) -> PanelId {
        PanelId::Fleet
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(s) = c.feed.fleet.as_deref() else { return Out::Close };
        let (built, carving) = self.built(s, c);
        if let PEv::Key { code: "Escape", .. } = ev {
            return Out::Close;
        }
        let hit = match ev {
            PEv::Key { code, ch, .. } => match self.0.type_key(code, ch) {
                Some(r) => return send_or_close(PanelId::Fleet, Some(r), |_| false),
                None => self.0.page.key(&built.view, code),
            },
            e => page_hit(&mut self.0.page, &built.view, e),
        };
        // a press on the carving's rows is its panel's; the page's own rows sit past them
        if let (Some(PageHit::Cell { row, cell, .. }), Some(k)) = (hit, carving.as_ref()) {
            if (k.first..k.first + k.n).contains(&row) {
                return match self.1.press(&k.uid, k.worn, row - k.first, cell) {
                    Some(r) => Out::Send(Intent::Ui(r.ask())),
                    None => Out::None,
                };
            }
        }
        let r = hit.and_then(|hit| self.0.press(s, &built, hit));
        if let Some(FleetRequest::Figurehead { uid }) = &r {
            self.1.toggle(uid);
            return Out::None;
        }
        // a panel the page opened shuts the carving's (fleetPage.js carvingShut)
        if self.0.open.is_some() {
            self.1.shut();
        }
        send_or_close(PanelId::Fleet, r, |_| false)
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, up: &mut dyn FnMut(&UiImage) -> TexId) {
        if let Some(s) = c.feed.fleet.as_deref() {
            let (built, carving) = self.built(s, c);
            let m = self.0.page.draw(q, &built.view, c.w, c.h, c.font);
            let Some(k) = carving else { return };
            let chosen = (self.1.chosen(k.worn), k.paint);
            if self.2.as_ref().is_none_or(|(key, _)| *key != chosen) {
                self.2 = carving_image(chosen.0, chosen.1).map(|img| (chosen, img));
            }
            let Some((_, img)) = self.2.as_ref() else { return };
            use dfo_ui::page::{CONTENT, RAIL, ROW_H};
            let left = if built.view.tabs.is_empty() { RAIL[0] + 2.0 } else { CONTENT[0] };
            let y = CONTENT[1] + (k.pic as f64 - self.0.page.scroll as f64) * ROW_H;
            let h = (CARVING_PIC_W * f64::from(img.height) / f64::from(img.width).max(1.0))
                .min(CARVING_PIC_ROWS as f64 * ROW_H);
            let w = h * f64::from(img.width) / f64::from(img.height).max(1.0);
            let quad = dfo_ui::Quad {
                tex: Some(up(img)),
                x: m.ox + (left + 4.0) * m.s,
                y: m.oy + y * m.s,
                w: w * m.s,
                h: h * m.s,
                uv: dfo_ui::FULL_UV,
                color: dfo_ui::WHITE,
            };
            let clip = [m.ox + left * m.s, m.oy + CONTENT[1] * m.s, CONTENT[2] * m.s, CONTENT[3] * m.s];
            q.extend(dfo_ui::clip_quad(quad.soft(), clip));
        }
    }
}

struct Board(EgBoardWindow);

impl Panel for Board {
    fn id(&self) -> PanelId {
        PanelId::EgBoard
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(s) = c.feed.eg_board.as_deref() else { return Out::Close };
        let r = match ev {
            PEv::Key { code, .. } => self.0.key(s, c.font, code),
            PEv::Down { v: Some((x, y)), right: false, .. } => self.0.press(s, c.font, x, y),
            _ => None,
        };
        // Its tabs are the board's own; Close is its only request.
        match r {
            Some(dfo_ui_world::elitegates::BoardRequest::Close) => Out::Close,
            _ => Out::None,
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        if let Some(s) = c.feed.eg_board.as_deref() {
            self.0.draw(q, s, c.w, c.h, c.font);
        }
    }
}

struct Start(EgStartWindow);

impl Panel for Start {
    fn id(&self) -> PanelId {
        PanelId::EgStart
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(s) = c.feed.eg_start.as_deref() else { return Out::Close };
        let r = match ev {
            PEv::Key { code, .. } => self.0.key(s, c.font, code),
            PEv::Down { v: Some((x, y)), right: false, .. } => self.0.press(s, c.font, x, y),
            _ => None,
        };
        match r {
            Some(StartRequest::Cancel) => Out::SendClose(req(PanelId::EgStart, &StartRequest::Cancel)),
            Some(StartRequest::Boards) => Out::Open(PanelId::EgBoard),
            Some(StartRequest::Open { .. }) => Out::SendClose(req(PanelId::EgStart, r.as_ref().expect("open"))),
            r => send_or_close(PanelId::EgStart, r, |_| false),
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        if let Some(s) = c.feed.eg_start.as_deref() {
            self.0.draw(q, s, c.w, c.h, c.font);
        }
    }
}

struct Breach(EgPanel);

impl Panel for Breach {
    fn id(&self) -> PanelId {
        PanelId::EgPanel
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(m) = c.feed.eg_panel.as_ref() else { return Out::Close };
        if let PEv::Key { code: "Escape", .. } = ev {
            return Out::Close;
        }
        let r = match ev {
            PEv::Key { code, .. } => self.0.key(m, c.font, code),
            PEv::Down { v: Some((x, y)), right: false, .. } => self.0.press(m, c.font, x, y),
            _ => None,
        };
        send_or_close(PanelId::EgPanel, r, |_| false)
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        if let Some(m) = c.feed.eg_panel.as_ref() {
            self.0.draw(q, m, c.w, c.h, c.font);
        }
    }
}

struct RecapPanel(EgRecap);

impl Panel for RecapPanel {
    fn id(&self) -> PanelId {
        PanelId::EgRecap
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(r) = c.feed.eg_recap.as_ref() else { return Out::Close };
        let a = match ev {
            PEv::Key { code, .. } => self.0.key(r, c.font, code),
            PEv::Down { v: Some((x, y)), right: false, .. } => self.0.press(r, c.font, x, y),
            _ => None,
        };
        if a.is_some() {
            Out::SendClose(ask(PanelId::EgRecap, "Close", Vec::new()))
        } else {
            Out::None
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        if let Some(r) = c.feed.eg_recap.as_ref() {
            self.0.draw(q, r, c.w, c.h, c.font);
        }
    }
}

/// The Firmament; Accept and Respec ask the player first in the app's box. The window takes its size at its first
/// draw (`fitted`).
struct Firmament(FirmamentWindow, bool);

impl Panel for Firmament {
    fn id(&self) -> PanelId {
        PanelId::Firmament
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(s) = c.feed.firmament.as_deref() else { return Out::Close };
        let r = match ev {
            PEv::Key { code, .. } => self.0.key(s, code),
            PEv::Down { x, y, right, .. } => self.0.pointer_down(s, x, y, right),
            PEv::Move { x, y, .. } => {
                self.0.pointer_move(s, x, y);
                None
            }
            PEv::Up { x, y, .. } => self.0.pointer_up(s, x, y),
            PEv::Wheel { dy, x, y } => {
                self.0.wheel(x, y, dy);
                None
            }
            PEv::Lost => {
                self.0.cancel();
                None
            }
            _ => None,
        };
        match r {
            None => Out::None,
            Some(FirmamentRequest::Close) => Out::Close,
            Some(FirmamentRequest::Accept) => {
                Out::Confirm { tag: "accept", rows: vec!["Set these stars in the sky?".into()] }
            }
            Some(FirmamentRequest::Respec) => {
                Out::Confirm { tag: "respec", rows: vec!["Clear every star you hold?".into()] }
            }
            // pkg-panels-acct: openShare's box: the code to copy, and a pasted one loaded (firmamentWindow.js loadBuild)
            Some(FirmamentRequest::Share) => {
                Out::Field { tag: "build", label: "Build code".into(), value: s.build_code().unwrap_or_default() }
            } // pkg-panels-acct
            Some(r) => Out::Send(req(PanelId::Firmament, &r)),
        }
    }
    fn answered(&mut self, tag: &'static str, _text: String, _c: &PCtx) -> Out {
        if tag == "build" {
            return Out::Send(super::ask_named("firmament", "Load", vec![_text]));
            // pkg-panels-acct
        }
        let r = if tag == "accept" { FirmamentRequest::Accept } else { FirmamentRequest::Respec };
        Out::Send(req(PanelId::Firmament, &r))
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, up: &mut dyn FnMut(&UiImage) -> TexId) {
        let Some(s) = c.feed.firmament.as_deref() else { return };
        if !self.1 {
            self.0 = FirmamentWindow::new(c.w, c.h);
            self.0.fit();
            self.1 = true;
        }
        self.0.draw(q, c.font, s, up);
    }
}

struct Poi(PoiEditor, Page);

impl Panel for Poi {
    fn id(&self) -> PanelId {
        PanelId::PoiEditor
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let Some(s) = c.feed.poi.as_deref() else { return Out::Close };
        let built = self.0.build(s);
        let r = match ev {
            PEv::Key { code, .. } => PoiEditor::key(code).or_else(|| {
                let hit = self.1.key(&built.view, code)?;
                self.0.hit(&built, hit)
            }),
            e => page_hit(&mut self.1, &built.view, e).and_then(|hit| self.0.hit(&built, hit)),
        };
        match r {
            Some(PoiRequest::Library) => Out::Open(PanelId::PoiLibrary),
            Some(PoiRequest::Approvals) => Out::Open(PanelId::PoiReview),
            Some(PoiRequest::History) => Out::Open(PanelId::PoiHistory),
            // the host reads the part's mesh first, then opens the UV window (hosts/staff3 poi_uv)
            Some(PoiRequest::Select(_) | PoiRequest::Tool(_) | PoiRequest::EditUvs(_)) => {
                Out::Send(req(PanelId::PoiEditor, r.as_ref().expect("a press")))
            }
            r => send_or_close(PanelId::PoiEditor, r, |r| matches!(r, PoiRequest::Close)),
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        if let Some(s) = c.feed.poi.as_deref() {
            self.1.draw(q, &self.0.build(s).view, c.w, c.h, c.font);
        }
    }
}

/// The POI editor's library, review, history and UV pages: a page each, back to the editor on Close.
struct Pages(PanelId, Page);

impl Pages {
    fn view(&self, f: &Feed) -> Option<PageView> {
        Some(match self.0 {
            PanelId::PoiLibrary => library_page(f.library.as_deref()?).view,
            PanelId::PoiReview => review_page(f.review.as_deref()?).view,
            PanelId::PoiHistory => history_page(f.history.as_deref()?).view,
            _ => uv_page(f.uv.as_deref()?).view,
        })
    }
}

/// Back to the editor, or shut.
fn back_to_editor(f: &Feed) -> Out {
    if f.poi.is_some() {
        Out::Open(PanelId::PoiEditor)
    } else {
        Out::Close
    }
}

impl Panel for Pages {
    fn id(&self) -> PanelId {
        self.0
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let f = c.feed;
        let id = self.0;
        match id {
            PanelId::PoiLibrary => {
                let Some(s) = f.library.as_deref() else { return Out::Close };
                let b = library_page(s);
                match page_hit(&mut self.1, &b.view, ev).and_then(|h| library_hit(&b, h)) {
                    Some(LibraryRequest::Close) => back_to_editor(f),
                    Some(LibraryRequest::EditQuery) => {
                        Out::Field { tag: "find", label: "Find".into(), value: s.query().into() }
                    }
                    r => send_or_close(id, r, |_| false),
                }
            }
            PanelId::PoiReview => {
                let Some(s) = f.review.as_deref() else { return Out::Close };
                let b = review_page(s);
                match page_hit(&mut self.1, &b.view, ev).and_then(|h| review_hit(&b, h, ReviewRequest::Close)) {
                    Some(ReviewRequest::Close) => back_to_editor(f),
                    r => send_or_close(id, r, |_| false),
                }
            }
            PanelId::PoiHistory => {
                let Some(s) = f.history.as_deref() else { return Out::Close };
                let b = history_page(s);
                match page_hit(&mut self.1, &b.view, ev).and_then(|h| review_hit(&b, h, HistoryRequest::Close)) {
                    Some(HistoryRequest::Close) => back_to_editor(f),
                    r => send_or_close(id, r, |_| false),
                }
            }
            _ => {
                let Some(s) = f.uv.as_deref() else { return Out::Close };
                let b = uv_page(s);
                let r = match ev {
                    PEv::Key { code, .. } => uv_key(code, false),
                    e => page_hit(&mut self.1, &b.view, e).and_then(|h| b.act(h)),
                };
                match r {
                    Some(UvRequest::Cancel) => back_to_editor(f),
                    r => send_or_close(id, r, |_| false),
                }
            }
        }
    }
    fn answered(&mut self, _tag: &'static str, text: String, _c: &PCtx) -> Out {
        Out::Send(ask(self.0, "Query", vec![text]))
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        if let Some(v) = self.view(c.feed) {
            self.1.draw(q, &v, c.w, c.h, c.font);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_carving_is_drawn_in_her_paint_and_none_draws_nothing() {
        let gilt = carving_image(1, 0).expect("a dragon");
        let red = carving_image(1, 1).expect("a dragon");
        assert!(gilt.width > 0 && gilt.height > 0);
        assert_ne!(gilt.rgba, red.rgba, "her accent paints it");
        assert!(carving_image(0, 0).is_none());
    }
}
