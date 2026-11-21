//! The HUD's DFO layers, drawn over the world each frame no window covers it: the chat's peek and the letters'
//! toast, the party cards, the names over the peers, the pickup feed, the loot banners, the professions' toasts and
//! reticle, the revenants' voice cards, the Super dungeon's, the starfall's and the ketch's cards and bars, the
//! travel view's marks, the wild marks, the helm's readout, the gate's bars and cards and the Elite Breach's HUD.

use dfo_intent::{LootArrival, Pickup};
use dfo_ui::hud::Art;
use dfo_ui::image::UiImage;
use dfo_ui::native::native_metrics;
use dfo_ui::{Quads, TexId};
use dfo_ui_social::chat::ChatPanel;
use dfo_ui_social::loot_banner::{honour_entry, BannerEntry, BannerSound, LootBanners};
use dfo_ui_social::names::{HeardLine, NameLayer};
use dfo_ui_social::party::draw_party;
use dfo_ui_social::pickup::{FeedBand, PickupEntry, PickupFeed, Rarity};
use dfo_ui_social::social::SocialPanel;
use dfo_ui_systems::professions::hud::ProfHud;
use dfo_ui_systems::professions::reticle::draw_reticle;
use dfo_ui_systems::revenant::RevenantCards;
use dfo_ui_systems::{ketch, starfall, superdungeon as sd};
use dfo_ui_world::elitegates as eg;
use dfo_ui_world::gate;
use dfo_ui_world::kit::{draw_art, upload_image};
use dfo_ui_world::naval::hud as naval;
use dfo_ui_world::travel::paths::{JunctionMap, JunctionSettings};
use dfo_ui_world::travel::view::TravelViewHud;
use dfo_ui_world::wild::marks::draw_wild_marks;

use super::{PCtx, Skin};

#[derive(Default)]
pub struct Layers {
    /// The chat panel: open it takes the input (the Chat window), shut its peek draws here.
    pub chat: ChatPanel,
    /// The social panel's toast (a new letter) while the panel is shut.
    toast: SocialPanel,
    pub names: NameLayer,
    pub pickups: PickupFeed,
    pub banners: LootBanners,
    pub prof: ProfHud,
    pub voices: RevenantCards,
    travel: TravelViewHud,
    /// The Overworld's forecast line (overworldForecastHost.js `line`), said in the travel view's sky slot when the
    /// view's own frame brings none.
    pub forecast: String,
    spire: eg::SpireHudView,
    junction: JunctionMap,
    junction_art: Option<Art>,
    /// The Enhanced travel panel's disc under the junction map, and whether it is the Plus one.
    junction_disc: Option<(bool, Art)>,
    /// The last frame's step, ms, for the banners' clock.
    dt_ms: f64,
    /// The banners' landing sounds this frame.
    pub sounds: Vec<BannerSound>,
    /// The quads the chat's peek and the party list drew this frame (the movable HUD's `chat` and `party` pieces).
    pub chat_run: std::ops::Range<usize>,
    pub party_run: std::ops::Range<usize>,
    /// The town panel and its presses since the host last read them.
    pub town: dfo_ui_hud::town_panel::TownPanel,
    pub town_presses: Vec<dfo_ui_hud::town_panel::TownPress>,
}

impl Layers {
    /// The world's pickups: the feed's cards.
    pub fn pickup(&mut self, list: &[Pickup], now_ms: f64) {
        let entry = |p: &Pickup| {
            if p.gold {
                PickupEntry::gold(p.count)
            } else {
                PickupEntry::item(&p.name, p.rarity.as_deref().and_then(Rarity::from_key), p.count)
            }
        };
        self.pickups.push(list.iter().map(entry).collect(), now_ms);
    }

    /// New pieces for the loot banner; a rarity it does not know is no banner.
    pub fn loot(&mut self, list: &[LootArrival]) {
        let entry = |a: &LootArrival| {
            let tier = Rarity::from_key(&a.tier)?;
            Some(BannerEntry::item(&a.key, tier, &a.name, &a.kicker, &a.sub, a.count))
        };
        self.banners.queue.push(list.iter().filter_map(entry).collect());
    }

    /// An honour won: its banner.
    pub fn honour(&mut self, aura: bool, key: &str) {
        self.banners.queue.push(honour_entry(aura, key).into_iter().collect());
    }

    /// The Spire HUD's button under window `(x, y)`, as last drawn.
    pub fn spire_hit(&self, x: f64, y: f64) -> Option<eg::SpireRequest> {
        self.spire.hit(x, y)
    }

    /// A line said near the player: a bubble over the speaker.
    pub fn said(&mut self, id: &str, text: &str, now_ms: f64) {
        self.names.hear(&HeardLine { id: id.into(), text: text.into(), at: now_ms, ..HeardLine::default() });
    }

    /// Once a frame: the clocks, and what the feed hands over once (toasts, a banner, voice cards).
    pub fn frame(&mut self, dt: f64, feed: &mut super::Feed, covered: bool) {
        self.dt_ms = dt * 1000.0;
        for (text, keep) in feed.prof_toasts.drain(..) {
            self.prof.toast(&text, keep);
        }
        if let Some(b) = feed.prof_banner.take() {
            self.prof.banner(&b);
        }
        for v in feed.voices.drain(..) {
            self.voices.show(v, false);
        }
        self.prof.frame(dt);
        self.voices.tick(self.dt_ms, covered);
        if let Some(s) = feed.chat.as_deref() {
            self.chat.follow(s);
        }
    }

    pub fn draw(&mut self, q: &mut Quads, c: &PCtx, up: &mut dyn FnMut(&UiImage) -> TexId) {
        let (w, h, font, f) = (c.w, c.h, c.font, c.feed);
        let s = native_metrics(w, h).s;
        let now_ms = c.now * 1000.0;
        let from = q.len();
        if let Some(p) = f.party.as_deref() {
            draw_party(q, p, font, w, false);
        }
        self.party_run = from..q.len();
        let color = |id: &str| f.social.as_deref().and_then(|_| f.chat.as_deref()?.name_color(id));
        self.names.draw(q, font, &f.names, now_ms, s, &color);
        // The feed stands between the crosshair's plaque and the HUD's foot.
        // shortcut: the band's edges are fixed shares of the window; the JS reads its crosshair plaque and HUD block.
        let band = FeedBand { centre_x: w / 2.0, base: h * 0.58, upper: h * 0.5 + 12.0 * s, lower: h - 40.0 * s };
        self.pickups.draw(q, font, band, now_ms, s);
        let held = |_: &BannerEntry| true;
        if let Some(sound) = self.banners.frame(q, font, self.dt_ms, w, h, s, None, &held) {
            self.sounds.push(sound);
        }
        let from = q.len();
        if let Some(chat) = f.chat.as_deref() {
            self.chat.draw(q, chat, font, w, h);
        }
        self.chat_run = from..q.len();
        if let (Some(social), Some(mail)) = (f.social.as_deref(), f.mail.as_deref()) {
            if mail.unread() > 0 {
                self.toast.draw_toast(q, social, w, h, font);
            }
        }
        self.prof.draw(q, w, h, s, font);
        if let Some(v) = &f.town_panel {
            self.town.draw(q, font, v, (w, h), (w / 2.0, 52.0));
        }
        if let Some(a) = &f.act {
            draw_reticle(q, a, w / 2.0, h / 2.0, s, h, font, None);
        }
        self.voices.draw(q, w, h, font);
        if let Some(t) = &f.combat_feel {
            draw_combat_feel(q, t, font, s);
        }
        let mut top = 0.0;
        if let Some((v, carrying)) = &f.ketch {
            let r = ketch::draw_ketch_hud(q, &ketch::ketch_hud_model(v, *carrying), w, h, font);
            top = r[1] + r[3];
        }
        if let Some(t) = &f.star_tracker {
            starfall::draw_star_tracker(q, t, top, w, h, font);
        }
        let bar = f
            .warden
            .as_ref()
            .and_then(|(ws, end)| ketch::warden_bar_model(ws, now_ms, *end))
            .or_else(|| f.star_master.as_ref().map(|b| starfall::star_bar_model(b, now_ms)))
            .or_else(|| f.remnant.as_ref().and_then(|r| sd::remnant_bar_model(r, now_ms)));
        if let Some(b) = bar {
            sd::draw_boss_bar(q, &b, w, h, font);
        }
        if let Some(card) = &f.sd_title {
            sd::draw_title_card(q, card, w, h, font);
        }
        if let Some((stone, aspect, trials)) = &f.sd_marks {
            sd::draw_marks_card(q, stone, aspect, trials, w, h, font);
        }
        if let Some(view) = &f.travel_view {
            let with_sky;
            let view = if view.sky.is_empty() && !self.forecast.is_empty() {
                with_sky = dfo_ui_world::travel::view::ViewFrame { sky: self.forecast.clone(), ..view.clone() };
                &with_sky
            } else {
                view
            };
            self.travel.draw(q, view, w, h, native_metrics(w, h), font);
        }
        if let Some(j) = &f.junction {
            if self.junction.update(j.at, j.direction, &j.settings, j.marked, j.roads.as_ref())
                || self.junction_art.is_none()
            {
                // shortcut: each redraw uploads a new 100 px picture (the UI renderer frees none); it redraws only when
                // the pixel or heading changes. Upgrade when UiRenderer can rewrite a texture in place.
                self.junction_art = Some(upload_image(&self.junction.image(), up));
            }
            let m = native_metrics(w, h);
            let [x, y, rw, rh] = junction_place(c.skin, &j.settings, w, h);
            // Window pixels as the native rect the art draws in.
            let at = [(x - m.ox) / m.s, (y - m.oy) / m.s, rw / m.s, rh / m.s];
            if c.skin.is_enhanced() {
                let plus = c.skin.is_plus();
                if self.junction_disc.is_none_or(|(p, _)| p != plus) {
                    self.junction_disc = Some((plus, upload_image(&junction_disc(plus), up)));
                }
                if let Some((_, disc)) = self.junction_disc {
                    draw_art(q, disc, m, at);
                }
            } else if let Some(bg) = j.settings.background {
                dfo_ui::native::draw_rect(q, m, at[0], at[1], at[2], at[3], bg.map(|v| v as f64 / 255.0));
            }
            if let Some(art) = self.junction_art {
                draw_art(q, art, m, at);
            }
        }
        draw_wild_marks(q, font, &f.wild_marks, false, s);
        if let Some(n) = f.naval.as_deref() {
            if let Some(m) = n.model() {
                let text = naval::naval_hud_text(&m, &naval::Keys::default(), false);
                naval::draw_naval_hud(q, font, &text, naval::HudView { w, h, scale: s });
            }
        }
        let gh = gate::Hud::new(w, h);
        if let Some((text, brass)) = &f.gate_banner {
            gate::draw_gate_banner(q, font, gh, text, *brass);
        }
        if let Some(b) = &f.gate_bar {
            gate::draw_boss_bar(q, font, gh, b);
        }
        if let Some(v) = f.gate_ground.as_ref().and_then(gate::ground_view_model) {
            gate::draw_ground_view(q, font, gh, &v);
        }
        if let Some(t) = &f.gate_title {
            gate::draw_title_card(q, font, gh, t);
        }
        if let Some(m) = &f.gate_marks {
            gate::draw_marks_card(q, font, gh, m);
        }
        if let Some((label, k)) = &f.veil {
            gate::draw_veil_label(q, font, gh, label, *k);
        }
        if let Some(m) = &f.eg_hud {
            eg::draw_eg_hud(q, font, gh, m);
        }
        if let Some(m) = &f.spire {
            self.spire.draw(q, font, gh, m);
        }
        if let Some(m) = f.eg_fall.as_ref().and_then(|fall| eg::eg_fall_model(fall, now_ms, false)) {
            eg::draw_eg_fall(q, font, gh, &m);
        }
        let _ = up;
    }
}

/// Where the junction map stands, window pixels: on the classic HUD the native rect TravelOptions' settings give
/// (src/ui/travel/travelJunctionMap.js); under the Enhanced skins the travel panel's disc (`.travelpanel-junction`: 160 px, 22 px in
/// from the right, 96 px down; under Plus it stands alone under the compass at `--tp-top`; 108 px on a narrow window).
fn junction_place(skin: Skin, st: &JunctionSettings, w: f64, h: f64) -> [f64; 4] {
    if !skin.is_enhanced() {
        let m = native_metrics(w, h);
        let [x, y, rw, rh] = JunctionMap::rect(st);
        return [m.ox + x * m.s, m.oy + y * m.s, rw * m.s, rh * m.s];
    }
    let (size, right) = if w <= 760.0 { (108.0, 12.0) } else { (160.0, 22.0) };
    let top = if skin.is_plus() { 18.0 + 28.0 + 20.0 } else { 96.0 };
    [w - right - size, top, size, size]
}

/// The Enhanced panel's disc: its dark ground and its rim (a thin brass line; Plus's carved brass ring).
fn junction_disc(plus: bool) -> UiImage {
    const N: u32 = 160;
    let (ground, rim, rim_w) = if plus {
        ([14, 16, 19, 214], [192, 138, 62, 255], 3.0)
    } else {
        ([14, 16, 19, 184], [192, 138, 62, 102], 1.5)
    };
    let r = N as f64 / 2.0;
    let rgba = (0..N * N)
        .flat_map(|i| {
            let (x, y) = ((i % N) as f64 + 0.5 - r, (i / N) as f64 + 0.5 - r);
            let d = (x * x + y * y).sqrt();
            if d > r {
                [0; 4]
            } else if d > r - rim_w {
                rim
            } else {
                ground
            }
        })
        .collect();
    UiImage { width: N, height: N, rgba }
}

/// src/ui/combatFeelReadout.js's box: the readout's lines over a dark plate in the top-left corner, 8 px in.
fn draw_combat_feel(q: &mut Quads, text: &str, font: &dfo_ui::text::Font, s: f64) {
    let line = (f64::from(font.fnt.fixed_height) + 2.0) * s;
    let wide = text.lines().map(|l| dfo_ui::text::measure_text(&font.fnt, l)).fold(0.0, f64::max) * s;
    let n = text.lines().count() as f64;
    let (x, y, pad) = (8.0, 8.0, 4.0 * s);
    let plate = [14.0 / 255.0, 16.0 / 255.0, 19.0 / 255.0, 0.65];
    q.push(dfo_ui::Quad {
        tex: None,
        x,
        y,
        w: wide + 2.0 * pad,
        h: n * line + 2.0 * pad,
        uv: dfo_ui::FULL_UV,
        color: plate,
    });
    let ink = [233.0 / 255.0, 228.0 / 255.0, 217.0 / 255.0, 1.0];
    for (i, l) in text.lines().enumerate() {
        dfo_ui::text::draw_text(q, font, l, x + pad, y + pad + i as f64 * line, s, ink);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::feed::{Feed, Junction};
    use dfo_ui_enhanced::skin::{Dress, Skin};
    use dfo_ui_world::travel::paths::{DotPlace, SectionSource};

    struct Road;
    impl SectionSource for Road {
        fn paths_at(&self, _: i64, y: i64, kind: usize) -> u8 {
            if kind == 0 && y == 0 {
                0b0001_0001
            } else {
                0
            }
        }
        fn location_at(&self, _: i64, _: i64) -> Option<DotPlace> {
            None
        }
        fn color_of(&self, _: u32) -> Option<u32> {
            None
        }
    }

    #[test]
    fn the_junction_map_draws_at_a_fork_and_uploads_only_when_it_moves() {
        let at =
            |x| Junction { at: (x, 0), direction: 1, marked: 0, settings: Default::default(), roads: Box::new(Road) };
        let mut feed = Feed { junction: Some(at(0)), ..Feed::default() };
        let (player, icons) = (dfo_intent::Player::default(), Default::default());
        let mut layers = Layers::default();
        let mut uploads = 0;
        let mut draw = |layers: &mut Layers, feed: &Feed| {
            let c = PCtx::bare(feed, &player, &icons, Dress::new(Skin::Classic, None));
            let mut q = Quads::new();
            layers.draw(&mut q, &c, &mut |_| {
                uploads += 1;
                TexId(9)
            });
            q.iter().any(|q| q.tex == Some(TexId(9)))
        };
        assert!(draw(&mut layers, &feed));
        assert!(draw(&mut layers, &feed));
        feed.junction = Some(at(1));
        assert!(draw(&mut layers, &feed));
        feed.junction = None;
        assert!(!draw(&mut layers, &feed));
        assert_eq!(uploads, 2, "the same pixel and heading reuse the picture");
    }
    #[test]
    fn the_forecast_line_fills_the_travel_views_sky_slot() {
        let (player, icons) = (dfo_intent::Player::default(), Default::default());
        let view = dfo_ui_world::travel::view::ViewFrame { where_: "Daggerfall".into(), ..Default::default() };
        let feed = Feed { travel_view: Some(view), ..Feed::default() };
        let mut layers = Layers::default();
        // the view's bar at the window's top: a line taller for each line it says
        let bar = |layers: &mut Layers| {
            let c = PCtx::bare(&feed, &player, &icons, Dress::new(Skin::Classic, None));
            let mut q = Quads::new();
            layers.draw(&mut q, &c, &mut |_| TexId(1));
            q.iter().filter(|q| q.x == 0.0 && q.y == 0.0 && q.tex.is_none()).map(|q| q.h).fold(0.0, f64::max)
        };
        let bare = bar(&mut layers);
        layers.forecast = "Rain ahead".into();
        assert!(bar(&mut layers) > bare, "the sky's line stands in the bar");
    }
    #[test]
    fn the_combat_feel_readout_stands_on_its_plate_in_the_corner_while_measured() {
        let (player, icons) = (dfo_intent::Player::default(), Default::default());
        let mut layers = Layers::default();
        let plated = |layers: &mut Layers, feed: &Feed| {
            let c = PCtx::bare(feed, &player, &icons, Dress::new(Skin::Classic, None));
            let mut q = Quads::new();
            layers.draw(&mut q, &c, &mut |_| TexId(9));
            q.iter().any(|q| q.tex.is_none() && (q.x, q.y) == (8.0, 8.0) && q.color[3] == 0.65)
        };
        assert!(!plated(&mut layers, &Feed::default()));
        let feed = Feed { combat_feel: Some("rtt 40 ms\nframe 16 ms".into()), ..Feed::default() };
        assert!(plated(&mut layers, &feed));
    }
}
