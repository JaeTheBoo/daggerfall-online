//! The held map (the Enhanced skin's one map, src/ui/map): the world sheet on the TravelMap key, the town sheet on
//! the AutoMap key in a town and the dungeon sheet on it inside, as src/ui/travel/travelMapDoor.js, src/ui/town/townMapDoor.js and
//! src/ui/automap/automapDoor.js open them while `heldMapWorn()`. The same key or Escape lowers the sheet. The art is the JS's own
//! public/art/held-map.png; the ink, the town and the plan come from the feed and the place.

use super::imperial_plan::imperial_city_plan;
use dfo_intent::Player;
use dfo_ui::hud::Art;
use dfo_ui::image::UiImage;
use dfo_ui::{Quads, TexId};
use dfo_ui_world::automapsheet::{draw_labels, draw_strip_words, AutomapSheet};
use dfo_ui_world::canvas::Canvas;
use dfo_ui_world::heldmap::{
    extend_cuffs, key_thumb_pixels, FindEntry, HeldMap, HeldMapState, HeldPick, HeldRequest, TravelOpts, CUFF_BAND,
    HAND_CHROMA, PAPER, THUMB_GROW, THUMB_ZONES,
};
use dfo_ui_world::ink::Limits;
use dfo_ui_world::ink::{ink_names, paint_caret, paint_ink_static, pen, to_paper, InkOpts};
use dfo_ui_world::inkplan::{draw_floor_strip, floor_strip_layout, paint_plan, FloorMarks};
use dfo_ui_world::kit::upload_image;
use dfo_ui_world::mapui::{draw_strip, font_measure, strip_hit, strip_layout, MapContext, MapScale, Sheet, SheetSlot};
use dfo_ui_world::town::imperial::ImperialSheet;
use dfo_ui_world::town::sheet::{TownBlock, TownSheet};
use dfo_ui_world::town::SheetView;

#[path = "heldwp.rs"]
mod heldwp;

use super::{req, Feed, Out, PCtx, PEv, Panel, PanelId};

pub fn make(id: PanelId, f: &Feed, _p: &Player) -> Option<Box<dyn Panel>> {
    let ok = has_state(id, f);
    let plain = match (id, f.plan.as_ref()) {
        (PanelId::HeldDungeon, Some((plan, _, _, me))) => NoWorld(plan_frame(plan), *me),
        _ => NoWorld([0.0, 0.0, 1.0, 1.0], None),
    };
    ok.then(|| {
        Box::new(Held {
            id,
            win: None,
            art: None,
            tried: false,
            sheet: None,
            ic: None,
            plain,
            amap: None,
            wp: Default::default(),
            drag: None,
        }) as Box<dyn Panel>
    })
}

/// src/ui/quest/questMarks.js on the sheet (src/ui/ink/inkMap.js `paintQuestMark`): one gold diamond a place the journal's quests stand at,
/// `QUEST_MARK_LIFT` above it and tied to it, filled with the pen's ink for the followed quest.
fn quest_marks(canvas: &mut Canvas, view: dfo_ui_world::ink::View, f: &Feed) {
    use dfo_ui_world::ink::pen;
    const LIFT: f64 = 17.0;
    const GOLD: [f64; 4] = [0xc9 as f64 / 255.0, 0x96 as f64 / 255.0, 0x2c as f64 / 255.0, 1.0];
    // src/scenes/world.js questPixel: the Find's own pixel where the rules set one, else the maps' place by name
    let pixel_of = |find: &dfo_ui_marks::quest::Find| {
        find.world_pixel.or_else(|| f.find_pixels.iter().find(|(k, _)| k == find).map(|(_, p)| *p))
    };
    for m in dfo_ui_marks::quest::quest_map_marks(&f.quests, f.tracked_quest.as_deref(), &pixel_of) {
        let (x, y) = to_paper(view, m.px as f64 + 0.5, m.py as f64 + 0.5);
        let (cy, r) = (y - LIFT, 6.0);
        canvas.stroke(&[(x, y - 5.0), (x, cy + r)], 1.0, pen::SOFT);
        let ring = [(x, cy - r), (x + r, cy), (x, cy + r), (x - r, cy), (x, cy - r)];
        if m.tracked {
            canvas.fill_poly(&ring[..4], pen::LINE);
        }
        canvas.stroke(&ring, 2.4, pen::LINE);
        canvas.stroke(&ring, 1.4, GOLD);
    }
}

/// The feed holds what the sheet draws from (it can go while the sheet is up: the sheet then draws nothing).
fn has_state(id: PanelId, f: &Feed) -> bool {
    match id {
        PanelId::HeldMap => f.held.is_some() && f.ink.is_some(),
        PanelId::HeldTown => f.town.is_some() && f.town_map.is_some(),
        PanelId::HeldDungeon => f.plan.is_some() || f.automap.is_some(),
        _ => false,
    }
}

/// held-map.png cut as the JS cuts it: the hands' sprite, the thumbs over the paper, the paper's own rect.
struct HeldArt {
    raw: UiImage,
    sprite: Art,
    thumbs: Vec<Art>,
    paper_src: [f64; 4],
}

/// The JS's art folder, beside client-rs.
// shortcut: read from the source tree at run time; a packaged client ships the picture beside the binary.
fn art_path() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../public/art/held-map.png")
}

fn load_art(up: &mut dyn FnMut(&UiImage) -> TexId) -> Option<HeldArt> {
    let mut raw = super::decode_png(&art_path()).map_err(|e| eprintln!("dfo-app: no held map art ({e})")).ok()?;
    let (aw, ah) = (raw.width as usize, raw.height as usize);
    extend_cuffs(&mut raw.rgba, aw, ah, CUFF_BAND, 128);
    let sprite = upload_image(&raw, up);
    let thumbs = THUMB_ZONES
        .iter()
        .enumerate()
        .map(|(i, z)| {
            let (x0, y0) = ((z[0] * aw as f64) as usize, (z[2] * ah as f64) as usize);
            let (zw, zh) = (((z[1] - z[0]) * aw as f64) as usize, ((z[3] - z[2]) * ah as f64) as usize);
            let mut px = Vec::with_capacity(zw * zh * 4);
            for y in y0..y0 + zh {
                px.extend_from_slice(&raw.rgba[(y * aw + x0) * 4..(y * aw + x0 + zw) * 4]);
            }
            key_thumb_pixels(&mut px, zw, zh, i == 1, HAND_CHROMA, THUMB_GROW);
            upload_image(&UiImage { width: zw as u32, height: zh as u32, rgba: px }, up)
        })
        .collect();
    let paper_src = [
        PAPER[0] * aw as f64,
        PAPER[2] * ah as f64,
        (PAPER[1] - PAPER[0]) * aw as f64,
        (PAPER[3] - PAPER[2]) * ah as f64,
    ];
    Some(HeldArt { raw, sprite, thumbs, paper_src })
}

/// The Maps row's stored choice: `auto`, else a positive scale.
fn map_scale_of(v: &str) -> MapScale {
    match v.parse::<f64>() {
        Ok(n) if n.is_finite() && n > 0.0 => MapScale::Fixed(n),
        _ => MapScale::Auto,
    }
}

/// A sub-rect of a picture scaled to `w x h` (nearest).
fn crop_scaled(img: &UiImage, r: [f64; 4], w: u32, h: u32) -> UiImage {
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let sx = ((r[0] + (x as f64 + 0.5) / w as f64 * r[2]) as u32).min(img.width - 1);
            let sy = ((r[1] + (y as f64 + 0.5) / h as f64 * r[3]) as u32).min(img.height - 1);
            let i = ((sy * img.width + sx) * 4) as usize;
            rgba.extend_from_slice(&img.rgba[i..i + 4]);
        }
    }
    UiImage { width: w, height: h, rgba }
}

/// The world sheet's state for the town and dungeon sheets, which have no world ink of their own: the sheet's frame
/// (the dungeon's plan, so the first layout shows it whole) and the player on it.
#[derive(Clone, Copy)]
struct NoWorld([f64; 4], Option<(f64, f64, f64)>);

impl HeldMapState for NoWorld {
    fn frame(&self) -> [f64; 4] {
        self.0
    }
    fn player(&self) -> Option<(f64, f64, f64)> {
        self.1
    }
    fn pick_at(&self, _x: f64, _y: f64, _reach: f64) -> Option<HeldPick> {
        None
    }
    fn hover_at(&self, _x: f64, _y: f64, _reach: f64) -> Option<String> {
        None
    }
    fn find_rows(&self) -> Vec<FindEntry> {
        Vec::new()
    }
    fn trip_words(&self, _pick: &HeldPick, _opts: TravelOpts) -> Vec<String> {
        Vec::new()
    }
    fn teleporting(&self) -> bool {
        false
    }
}

struct Held {
    id: PanelId,
    /// Made at the first draw, at the window's size.
    win: Option<HeldMap>,
    art: Option<HeldArt>,
    tried: bool,
    /// The town sheet and its view, made from the place's town map.
    sheet: Option<(TownSheet, SheetView)>,
    /// The Imperial City's sheet, for a capital slice (src/ui/imperialSheet.js).
    ic: Option<(ImperialSheet, SheetView)>,
    plain: NoWorld,
    /// The dungeon's automap sheet, framed once from the feed's rows.
    amap: Option<AutomapSheet>,
    /// The world sheet's waypoints and their right-click box (heldwp.rs).
    wp: heldwp::HeldWaypoints,
    /// The town sheet's drag: the last pointer, window pixels.
    drag: Option<(f64, f64)>,
}

/// The sheet's state: the world's for the world sheet, else the plain frame.
fn state<'a>(id: PanelId, f: &'a Feed, plain: &'a NoWorld) -> &'a dyn HeldMapState {
    match (id, f.held.as_deref()) {
        (PanelId::HeldMap, Some(s)) => s,
        _ => plain,
    }
}

impl Panel for Held {
    fn id(&self) -> PanelId {
        self.id
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let plain = self.plain;
        let s = state(self.id, c.feed, &plain);
        let Some(win) = self.win.as_mut() else { return Out::None };
        // heldMap.js `_waypointContext`: the box takes the keys and presses while it is up.
        if self.wp.menu.is_some() {
            let a = match ev {
                PEv::Key { code, ch, .. } => self.wp.key(code, ch),
                PEv::Down { x, y, .. } => self.wp.press(x, y),
                _ => None,
            };
            return a.map_or(Out::None, |a| Out::Send(dfo_intent::Intent::Ui(a)));
        }
        if let (PanelId::HeldMap, PEv::Down { x, y, right: true, .. }) = (self.id, &ev) {
            if let Some(pp) = win.paper_point(*x, *y) {
                // the paper point at the paint's scale: the sheet paints at the paper's own pixels
                let k = win.ui_scale();
                self.wp.context(*x, *y, (pp.0 * k, pp.1 * k), win.view);
            }
            return Out::None;
        }
        // mapStrip.js `stripHit` (heldMap.js's press arm): a tab of the strip puts its sheet up, where the place has it.
        if let PEv::Down { x, y, right: false, .. } = ev {
            let p = win.stage().paper();
            if win.paper_point(x, y).is_some() {
                let slot: SheetSlot = SheetSlot::new(strip_context(self.id), None, None);
                let layout = strip_layout(&slot, p.w.round(), Some(&font_measure(c.font)), false);
                if let Some(tab) = strip_hit(&layout, x - p.x, y - p.y) {
                    let to = match tab {
                        Sheet::World => PanelId::HeldMap,
                        Sheet::Town => PanelId::HeldTown,
                        Sheet::Automap => PanelId::HeldDungeon,
                    };
                    return if to != self.id && has_state(to, c.feed) { Out::Open(to) } else { Out::None };
                }
            }
        }
        // heldMap.js: the map moves under the pen - drag to pan, wheel to zoom (`_zoomBy(exp(-dy * 0.0012))`), on the
        // town sheet as on the world's.
        let held = match (self.ic.as_mut(), self.sheet.as_mut()) {
            (Some((ic, view)), _) => Some((ic.size(), view)),
            (None, Some((sheet, view))) => Some((sheet.size(), view)),
            _ => None,
        };
        if let (PanelId::HeldTown, Some(((sw, sh), view))) = (self.id, held) {
            let paper = win.stage().paper();
            let min = (paper.w / sw).min(paper.h / sh);
            match ev {
                PEv::Wheel { dy, x, y } if win.paper_point(x, y).is_some() => {
                    let (px, py) = ((x - paper.x), (y - paper.y));
                    let (mx, my) = view.to_map(px, py);
                    let scale = (view.scale * (-dy * 0.0012).exp()).clamp(min, dfo_ui_world::town::sheet::SCALE_MAX);
                    *view = SheetView { ox: mx - px / scale, oy: my - py / scale, scale };
                    return Out::None;
                }
                PEv::Down { x, y, right: false, .. }
                    if win.paper_point(x, y).is_some() && win.press(x, y, s).is_none() =>
                {
                    self.drag = Some((x, y));
                    return Out::None;
                }
                PEv::Move { x, y, .. } if self.drag.is_some() => {
                    let (lx, ly) = self.drag.unwrap_or((x, y));
                    view.ox -= (x - lx) / view.scale;
                    view.oy -= (y - ly) / view.scale;
                    self.drag = Some((x, y));
                    return Out::None;
                }
                PEv::Up { .. } | PEv::Lost if self.drag.is_some() => {
                    self.drag = None;
                    return Out::None;
                }
                _ => {}
            }
        }
        let r = match ev {
            PEv::Key { code, ch, own } => {
                let r = win.key(code, own, s);
                if let (None, Some(ch), true) = (&r, ch, win.find_focus) {
                    win.text(ch, s);
                }
                r
            }
            PEv::Down { x, y, right: false, .. } => win.press(x, y, s),
            PEv::Move { x, y, .. } => {
                win.moved(x, y, s);
                None
            }
            PEv::Up { x, y, .. } => {
                win.release(x, y, s);
                None
            }
            PEv::Wheel { dy, x, y } => {
                win.wheel(x, y, dy, s);
                None
            }
            PEv::Lost => {
                win.cancel();
                None
            }
            _ => None,
        };
        held_out(self.id, r)
    }
    fn frame(&mut self, dt: f64, c: &PCtx) -> Out {
        let plain = self.plain;
        let s = state(self.id, c.feed, &plain);
        let r = self.win.as_mut().and_then(|w| w.tick(dt, s));
        held_out(self.id, r)
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, up: &mut dyn FnMut(&UiImage) -> TexId) {
        if !self.tried {
            self.tried = true;
            self.art = load_art(up);
        }
        let plain = self.plain;
        let s = state(self.id, c.feed, &plain);
        let win = self.win.get_or_insert_with(|| HeldMap::new(c.w, c.h, MapScale::Auto));
        // the Map text and icons row (mapScale.js), read each frame so a change takes at once
        win.scale_pref = map_scale_of(c.store.get("Prefs/mapScale", "auto"));
        let Some(art) = self.art.as_ref() else { return };
        if !has_state(self.id, c.feed) {
            return;
        }
        let p = win.stage().paper();
        let (pw, ph) = (p.w.round().max(1.0) as u32, p.h.round().max(1.0) as u32);
        let mut canvas = Canvas::from_image(&crop_scaled(&art.raw, art.paper_src, pw, ph));
        let mut names = Vec::new();
        let at = dfo_ui::native::Metrics { s: 1.0, ox: p.x, oy: p.y };
        let context = match self.id {
            PanelId::HeldMap => {
                let model = c.feed.ink.as_ref().expect("checked by has_state");
                paint_ink_static(&mut canvas, model, win.view, InkOpts { keep_ground: true, ..InkOpts::default() });
                if let Some((x, y, yaw)) = s.player() {
                    let (px, py) = to_paper(win.view, x, y);
                    paint_caret(&mut canvas, px, py, yaw, pen::PLAYER);
                }
                quest_marks(&mut canvas, win.view, c.feed);
                self.wp.paint(&mut canvas, win.view);
                if let Some(sel) = &win.selected {
                    let (sx, sy) = to_paper(win.view, sel.pixel.0 as f64 + 0.5, sel.pixel.1 as f64 + 0.5);
                    canvas.stroke_circle((sx, sy), 9.0, 1.6, pen::SELECT);
                }
                let k = win.name_scale();
                let measure = |t: &str, _size: f64, _city: bool| dfo_ui::text::measure_text(&c.font.fnt, t) * k;
                let regions = &c.feed.region_names;
                let n = ink_names(model, win.view, (pw as f64, ph as f64), false, &measure, &|r| {
                    regions.get(r as usize).filter(|s| !s.is_empty()).cloned()
                });
                names = n.names;
                names.extend(
                    n.regions.into_iter().map(|(t, (x, y))| (t.clone(), (x - measure(&t, 0.0, false) / 2.0, y))),
                );
                MapContext::Wilderness
            }
            PanelId::HeldTown if c.feed.town_map.as_ref().is_some_and(|t| t.imperial_slice.is_some()) => {
                let town = c.feed.town.as_deref().expect("checked by has_state");
                let (sheet, view) = self.ic.get_or_insert_with(|| {
                    let t = c.feed.town_map.as_ref().expect("checked above");
                    let slice = TownSheet::new(t.width as i32, t.height as i32, town_blocks(t));
                    let sheet = ImperialSheet::new(t.imperial_slice.unwrap_or(0), slice, imperial_city_plan());
                    let paper = (pw as f64, ph as f64);
                    let view = sheet.find_me(paper, None, town).unwrap_or_else(|| {
                        let (w, h) = sheet.size();
                        SheetView::centred_on(w / 2.0, h / 2.0, (paper.0 / w).min(paper.1 / h) * 0.9, paper)
                    });
                    (sheet, view)
                });
                sheet.paint(&mut canvas, view, (c.now * 0.8).fract(), town);
                MapContext::Town
            }
            PanelId::HeldTown => {
                let town = c.feed.town.as_deref().expect("checked by has_state");
                let (sheet, view) = self.sheet.get_or_insert_with(|| {
                    let t = c.feed.town_map.as_ref().expect("checked by has_state");
                    let sheet = TownSheet::new(t.width as i32, t.height as i32, town_blocks(t));
                    let paper = (pw as f64, ph as f64);
                    let view = sheet.find_me(paper, None, town).unwrap_or_else(|| {
                        let (w, h) = sheet.size();
                        SheetView::centred_on(w / 2.0, h / 2.0, (paper.0 / w).min(paper.1 / h) * 0.9, paper)
                    });
                    (sheet, view)
                });
                sheet.paint(&mut canvas, view, (c.now * 0.8).fract(), town);
                MapContext::Town
            }
            _ if c.feed.automap.is_some() => {
                let feed = c.feed.automap.as_ref().expect("checked above");
                let feet = feed.world.player.map(|(f, _)| f[1]);
                let sheet = self.amap.get_or_insert_with(|| AutomapSheet::new(feed.rows.clone(), feet));
                let limits = Limits {
                    map_w: sheet.size().0,
                    map_h: sheet.size().1,
                    paper_w: pw as f64,
                    paper_h: ph as f64,
                    map_x0: 0.0,
                    map_y0: 0.0,
                };
                // shortcut: the sheet stands at its home view (the player centred); the held map's pan and zoom do
                // not reach it yet. Upgrade with the sheet's own drag and wheel.
                let view = sheet.home_view(&feed.world, &limits);
                let measure = font_measure(c.font);
                let mut labels = sheet.paint_static(&mut canvas, &feed.world, view, 30.0, &[], Some(&measure));
                labels.extend(sheet.paint_overlay(&mut canvas, &feed.world, view, (c.now * 0.8).fract()));
                let paper = upload_image(&canvas.image(), up);
                win.draw(q, Some(art.sprite), paper, &art.thumbs, &[], c.font, s);
                draw_labels(q, c.font, &labels, at);
                if let Some(st) = sheet.strip() {
                    draw_strip_words(q, c.font, st, at);
                }
                let slot: SheetSlot = SheetSlot::new(MapContext::Dungeon, None, None);
                draw_strip(q, c.font, &strip_layout(&slot, pw as f64, Some(&measure), false), at);
                return;
            }
            _ => {
                let (plan, floors, live, me) = c.feed.plan.as_ref().expect("checked by has_state");
                paint_plan(&mut canvas, plan, win.view, *me, false);
                let marks = FloorMarks { you: Some(*live), reserve_top: 30.0, ..FloorMarks::default() };
                let fs = floor_strip_layout(floors, *live, pw as f64, Some(&font_measure(c.font)), &marks);
                let paper = upload_image(&canvas.image(), up);
                win.draw(q, Some(art.sprite), paper, &art.thumbs, &[], c.font, s);
                draw_floor_strip(q, c.font, &fs, at);
                let slot: SheetSlot = SheetSlot::new(MapContext::Dungeon, None, None);
                draw_strip(q, c.font, &strip_layout(&slot, pw as f64, Some(&font_measure(c.font)), false), at);
                return;
            }
        };
        let paper = upload_image(&canvas.image(), up);
        win.draw(q, Some(art.sprite), paper, &art.thumbs, &names, c.font, s);
        if let (Some((sheet, _)), Some(town)) = (self.sheet.as_mut(), c.feed.town.as_deref()) {
            sheet.draw_labels(q, c.font, p.x, p.y, 1.0, town);
        }
        if let Some((sheet, view)) = self.ic.as_ref() {
            sheet.draw_labels(q, c.font, view, p.x, p.y, 1.0);
        }
        let slot: SheetSlot = SheetSlot::new(context, None, None);
        draw_strip(q, c.font, &strip_layout(&slot, pw as f64, Some(&font_measure(c.font)), false), at);
        self.wp.draw(q, c);
    }
}

/// The place each held sheet is opened from (the strip's offer).
/// The town map's blocks, one per laid cell.
fn town_blocks(t: &crate::places::TownMap) -> Vec<TownBlock> {
    (0..t.width * t.height)
        .filter(|i| !t.cells[*i].is_empty())
        .map(|i| TownBlock {
            x: (i % t.width) as i32,
            y: (i / t.width) as i32,
            auto_map: t.cells[i].clone(),
            landmarks: Vec::new(),
        })
        .collect()
}

fn strip_context(id: PanelId) -> MapContext {
    match id {
        PanelId::HeldTown => MapContext::Town,
        PanelId::HeldDungeon => MapContext::Dungeon,
        _ => MapContext::Wilderness,
    }
}

fn held_out(id: PanelId, r: Option<HeldRequest>) -> Out {
    match r {
        None => Out::None,
        Some(HeldRequest::Closed) => Out::Close,
        Some(r @ HeldRequest::Travel { .. }) => Out::SendClose(req(id, &r)),
        Some(r) => Out::Send(req(id, &r)),
    }
}

/// The plan's extent `[x0, y0, w, h]` in plan cells, a cell of margin round it.
fn plan_frame(plan: &dfo_ui_world::inkplan::Plan) -> [f64; 4] {
    let pts = || plan.chains.iter().flatten();
    let (x0, y0) = pts().fold((f64::MAX, f64::MAX), |(a, b), p| (a.min(p.0), b.min(p.1)));
    let (x1, y1) = pts().fold((f64::MIN, f64::MIN), |(a, b), p| (a.max(p.0), b.max(p.1)));
    if x1 <= x0 || y1 <= y0 {
        return [0.0, 0.0, 1.0, 1.0];
    }
    [x0 - 1.0, y0 - 1.0, x1 - x0 + 2.0, y1 - y0 + 2.0]

}

#[cfg(test)]
mod tests {
    use dfo_ui_world::mapui::MapScale;

    #[test]
    fn the_maps_row_reads_auto_or_its_scale() {
        assert_eq!(super::map_scale_of("auto"), MapScale::Auto);
        assert_eq!(super::map_scale_of("1.5"), MapScale::Fixed(1.5));
        assert_eq!(super::map_scale_of("-1"), MapScale::Auto);
    }
}
