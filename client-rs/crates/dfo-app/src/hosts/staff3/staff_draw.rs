//! pkg-staff draw: what the staff hosts leave in [`StaffDraw`] painted over the view, in the JS's order:
//! - the saddle along the bottom of my view (src/player/dragonSaddle.js `draw`, from src/scenes/staffDragonHost.js);
//! - the staff view's tags, flag lines and the picked player's menu (src/ui/staffTags.js createStaffTags, from
//!   src/scenes/staffViewHost.js `frame`);
//! - the pilot's boss bar (src/ui/staffPilotBar.js pilotBarModel, from src/scenes/staffPilotHost.js `frame`);
//! - the freeze notice (src/ui/freezeScreen.js createFreezeScreen, from src/scenes/staffFreezeHost.js).
//!
//! The follow eye (src/scenes/staffFollowHost.js `frame`) is the camera: [`follow_camera`]. [`StaffPainter::press`]
//! turns a press on what is drawn into the staff hosts' requests; the server checks each one.
//! Nothing here decides who is staff: the draw follows the hosts' state, which follows the server's words.

use std::path::{Path, PathBuf};

use dfo_intent::{Intent, Pose};
use dfo_render::Gpu;
use dfo_ui::image::UiImage;
use dfo_ui::text::Font;
use dfo_ui::{Quad, Quads, TexId, FULL_UV};
use dfo_ui_cards::staff_flat_map::{flat_hit, flat_layout, FlatRequest, FlatView};
use dfo_ui_enhanced::webfont::WebFaces;
use dfo_ui_frame::staff::{Freeze, FreezeScreen, StaffOut};
use dfo_ui_hud::staff_pilot::pilot_bar_model;
use dfo_ui_hud::staff_tags::{Group, Member, MenuRow, StaffLine, StaffTagPress, StaffTags};
use dfo_ui_systems::staff::{STAFF_LINES_MAX, STAFF_TAG_HEAD_M};
use dfo_ui_world::gate::{draw_boss_bar, Hud};

use crate::hosts::combat::ask;
use crate::hosts::combat::staff::{StaffDraw, StaffFeed, TagMenu};

/// src/scenes/staffViewHost.js `STAFF_TAGS_MAX` (net/wire.js POSE_FAN_MAX).
pub const STAFF_TAGS_MAX: usize = dfo_wire::relay::limits::POSE_FAN_MAX as usize;

/// src/systems/staffDragon.js SADDLE_PICTURES under src/characters/dwarvenDragon.js DWARVEN_DRAGON_ART.
// shortcut: read from the source tree beside the crate; ship the art with the app when it is packaged.
fn saddle_path(i: usize) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../public/art/dwarven-dragon")
        .join(format!("{}.png", dfo_events::dragon::staff_dragon::SADDLE_PICTURES[i]))
}

/// The pictures once loaded: (texture, width, height) for at rest and firing.
type SaddleArt = [(TexId, f64, f64); 2];

/// What the frame's staff layers stand on besides the hosts' draw.
pub struct StaffScene<'a> {
    pub draw: &'a StaffDraw,
    pub feed: &'a StaffFeed,
    /// The ridden dragon's look (staffDragon.js dragonRideLook: 1 the Aetherbright).
    pub look: f64,
    /// src/ui/hud/hudLarge.js horseOffsetHeight: the large HUD's lift ([`horse_offset_height`]).
    pub lift: f64,
    /// A panel stands over the view (dragonSaddle.js `_covered`).
    pub covered: bool,
    /// The eye in the scene's frame, as the tagged feet stand.
    pub eye: [f64; 3],
    /// World to window pixels, None behind the eye.
    pub project: &'a dyn Fn([f64; 3]) -> Option<[f64; 2]>,
}

/// What a press on the staff layers asks.
#[derive(Debug, Clone, PartialEq)]
pub enum StaffPress {
    /// A request the staff input claims (`staff-view pick`, `staff-flat pick`, `staff-menu act`).
    Ask(Intent),
    /// The flat map's region step (staffFlatMapHost.js `onRegion`).
    Region(i32),
    /// The flat map's Close (staffFlatMapHost.js `toggle`).
    CloseFlat,
    /// The freeze notice's Copy (freezeScreen.js `copy`).
    Copy(String),
    /// Taken by the layers, nothing asked.
    Taken,
}

#[derive(Default)]
pub struct StaffPainter {
    freeze: FreezeScreen,
    tags: StaffTags,
    faces: Option<WebFaces>,
    /// The brass's [0] and the Aetherbright's [1] (dragonSaddle.js `arts`).
    saddle: [Option<SaddleArt>; 2],
    menu_shown: Option<TagMenu>,
    menu_rows: Vec<MenuRow>,
}

/// The follow's camera stands in for mine while it holds the page (staffFollowHost.js `frame`'s eye).
pub fn follow_camera(draw: &StaffDraw) -> Option<Pose> {
    draw.follow_eye
}

/// src/ui/hud/hudLarge.js horseOffsetHeight: the last drawn large HUD bar's height when the large HUD and its horse
/// offset are on, else 0. `bar_h` is None while no large bar is drawn.
pub fn horse_offset_height(bar_h: Option<f64>, large_hud: bool, offset_horse: bool) -> f64 {
    match bar_h {
        Some(h) if large_hud && offset_horse => h.trunc(),
        _ => 0.0,
    }
}

/// src/ui/freezeScreen.js `show`'s until words: net/staffChat.js frozenUntilText less its "Frozen " and ".", which
/// the screen's own line puts back. The time is the host's (toLocaleString, en-US).
pub fn until_words(until: f64) -> String {
    let t = dfo_powers::staff::chat::frozen_until_text(until, local_text);
    t.trim_start_matches("Frozen ").trim_end_matches('.').to_string()
}

/// Broken-down time: year, month, day, hour, minute, second.
pub(crate) type Civil = (i64, i64, i64, i64, i64, i64);

fn civil_utc(s: i64) -> Civil {
    let (days, rem) = (s.div_euclid(86400), s.rem_euclid(86400));
    // Howard Hinnant's civil_from_days.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    (y, m, d, rem / 3600, rem % 3600 / 60, rem % 60)
}

#[cfg(unix)]
pub(crate) fn civil_local(s: i64) -> Civil {
    let t: libc::time_t = s as libc::time_t;
    // SAFETY: localtime_r writes only into `tm`, which lives on this frame; a null answer falls back to UTC.
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    let ok = unsafe { !libc::localtime_r(&t, &mut tm).is_null() };
    if !ok {
        return civil_utc(s);
    }
    let i = |v: libc::c_int| i64::from(v);
    (i(tm.tm_year) + 1900, i(tm.tm_mon) + 1, i(tm.tm_mday), i(tm.tm_hour), i(tm.tm_min), i(tm.tm_sec))
}

/// Windows: the zone's offset as it stands now (GetTimeZoneInformation).
// shortcut: today's offset, not the one at `s`; a freeze across a daylight-saving change reads an hour off.
#[cfg(windows)]
pub(crate) fn civil_local(s: i64) -> Civil {
    use windows_sys::Win32::System::Time::{GetTimeZoneInformation, TIME_ZONE_INFORMATION};
    // SAFETY: GetTimeZoneInformation writes only into `tzi`, which lives on this frame.
    let mut tzi: TIME_ZONE_INFORMATION = unsafe { std::mem::zeroed() };
    let id = unsafe { GetTimeZoneInformation(&mut tzi) };
    if id == u32::MAX {
        return civil_utc(s);
    }
    // TIME_ZONE_ID_DAYLIGHT is 2; the bias is minutes west of UTC.
    let bias = tzi.Bias + if id == 2 { tzi.DaylightBias } else { tzi.StandardBias };
    civil_utc(s - i64::from(bias) * 60)
}

#[cfg(not(any(unix, windows)))]
pub(crate) fn civil_local(s: i64) -> Civil {
    civil_utc(s)
}

/// `toLocaleString()` in en-US: `M/D/YYYY, h:mm:ss AM`.
fn locale_text((y, m, d, hh, mm, ss): Civil) -> String {
    let (h12, half) = (if hh % 12 == 0 { 12 } else { hh % 12 }, if hh < 12 { "AM" } else { "PM" });
    format!("{m}/{d}/{y}, {h12}:{mm:02}:{ss:02} {half}")
}

fn local_text(secs: f64) -> String {
    locale_text(civil_local(secs.max(0.0) as i64))
}

/// The draw's tags in the HUD's shape; a member's urgency is its account's flag (staffViewHost.js `frame`'s `level`).
pub fn tag_groups(draw: &StaffDraw, feed: &StaffFeed) -> Vec<Group> {
    draw.tags
        .iter()
        .map(|g| Group {
            key: g.key.clone(),
            x: g.x,
            y: g.y,
            members: g
                .members
                .iter()
                .map(|m| Member {
                    id: m.id.clone(),
                    name: m.name.clone(),
                    line: m.line.clone(),
                    level: level_of(feed, &m.id),
                })
                .collect(),
        })
        .collect()
}

fn level_of(feed: &StaffFeed, id: &str) -> String {
    feed.tagged
        .iter()
        .find(|t| t.id == id)
        .and_then(|t| t.sub.as_ref())
        .and_then(|s| feed.flags.get(s))
        .and_then(|f| f.level.clone())
        .unwrap_or_default()
}

/// staffViewHost.js `flagLines` with `lineOf`: from the screen's middle to each flagged player in front of the eye (a
/// flag with a level is a review line), STAFF_LINES_MAX at most.
// shortcut: the ground's flag lines only; an Admin's Overworld monster lines (staffViewHost.js `frame`'s monsterLines)
// wait on the Overworld travel view, which the app does not run yet (src/scenes/travelViewMarks.js marks).
pub fn flag_lines(
    feed: &StaffFeed,
    project: &dyn Fn([f64; 3]) -> Option<[f64; 2]>,
    view: (f64, f64),
) -> Vec<(f64, f64, f64, f64, StaffLine)> {
    let mut segs = Vec::new();
    for t in &feed.tagged {
        if segs.len() >= STAFF_LINES_MAX {
            break;
        }
        if level_of(feed, &t.id).is_empty() {
            continue;
        }
        if let Some([x, y]) = project([t.feet[0], t.feet[1] + STAFF_TAG_HEAD_M, t.feet[2]]) {
            segs.push((view.0 / 2.0, view.1 / 2.0, x, y, StaffLine::Review));
        }
    }
    segs
}

/// staffViewHost.js `frame`'s `near.length - STAFF_TAGS_MAX`: the tagged players whose heads stand within the
/// nameplate distance of the eye, past the cap.
// shortcut: NAMEPLATE_DIST (net/staffHook.js); take the panel's `tags().dist` when the hook keeps it.
pub fn more_count(feed: &StaffFeed, eye: [f64; 3]) -> usize {
    let dist = dfo_powers::staff::hook::NAMEPLATE_DIST;
    let near = feed
        .tagged
        .iter()
        .filter(|t| {
            let h = [t.feet[0], t.feet[1] + STAFF_TAG_HEAD_M, t.feet[2]];
            (h[0] - eye[0]).hypot(h[1] - eye[1]).hypot(h[2] - eye[2]) <= dist
        })
        .count();
    near.saturating_sub(STAFF_TAGS_MAX)
}

/// The picked player's menu rows (staffTags.js `menu`): one row a staff act, the host's words as labels.
pub fn menu_rows(m: &TagMenu) -> Vec<MenuRow> {
    m.rows.iter().map(|r| MenuRow { label: (*r).to_string(), menu: Vec::new() }).collect()
}

/// The flat map's layout as its sheet draws it (hosts/scenes3/draw.rs FlatSheet).
fn flat_hits(v: &FlatView, view: (f64, f64), font: &Font, x: f64, y: f64) -> Option<FlatRequest> {
    flat_hit(&flat_layout(v, view.0, view.1, font), x, y)
}

impl StaffPainter {
    /// Paint the frame's staff layers into `out` (window pixels `view`).
    pub fn paint(
        &mut self,
        out: &mut Quads,
        s: &StaffScene,
        font: &Font,
        view: (f64, f64),
        up: &mut dyn FnMut(&UiImage) -> TexId,
    ) {
        let (w, h) = view;
        let (draw, feed) = (s.draw, s.feed);
        // staffDragonHost.js `draw`: the saddle, its firing picture after a volley; dragonSaddle.js asks a failed load
        // again at the next draw.
        if let (Some(firing), false) = (draw.saddle, s.covered) {
            let k = usize::from(s.look == 1.0);
            if self.saddle[k].is_none() {
                self.saddle[k] = load_saddle(k == 1, up);
            }
            if let Some(art) = &self.saddle[k] {
                let (tex, aw, ah) = art[usize::from(firing)];
                let sh = ah * w / aw.max(1.0);
                out.push(Quad { tex: Some(tex), x: 0.0, y: h - sh - s.lift, w, h: sh, uv: FULL_UV, color: [1.0; 4] });
            }
        }
        // staffViewHost.js: the tags, their lines and the menu.
        if draw.menu != self.menu_shown {
            match &draw.menu {
                Some(m) => {
                    self.menu_rows = menu_rows(m);
                    self.tags.open_menu(&m.name, self.menu_rows.clone(), None);
                }
                None => self.tags.shut(),
            }
            self.menu_shown = draw.menu.clone();
        }
        let groups = tag_groups(draw, feed);
        let lines = if groups.is_empty() { Vec::new() } else { flag_lines(feed, s.project, view) };
        if !groups.is_empty() || draw.menu.is_some() {
            self.tags.draw(out, font, &groups, more_count(feed, s.eye), &lines, view);
        }
        // staffPilotHost.js `frame`: the bar while I steer.
        if draw.pilot_bar.is_some() {
            if let Some((bar, _)) =
                feed.boss.as_ref().and_then(|(n, hp, max, dead)| pilot_bar_model(n, *hp, *max, *dead))
            {
                draw_boss_bar(out, font, Hud::new(w, h), &bar);
            }
        }
        // staffFreezeHost.js: the freeze notice on top.
        let faces = self.faces.get_or_insert_with(|| WebFaces::load(up));
        let f = match &draw.freeze {
            Some((until, reason, invite)) => Freeze {
                until: *until,
                until_text: until_words(*until),
                reason: reason.clone(),
                invite: invite.clone(),
            },
            None => Freeze::default(),
        };
        self.freeze.draw(out, &faces.title, &faces.body, &f, w);
    }

    /// The pointer moved: a crowd under it opens its list (staffTags.js `crowdRows` on hover).
    pub fn hover(&mut self, x: f64, y: f64) {
        self.tags.hover(x, y);
    }

    /// A press at window pixels, topmost layer first: the flat map's sheet (over everything while open), the freeze
    /// notice's Copy, then the tags and their menu. None when no staff layer is under it.
    pub fn press(
        &mut self,
        x: f64,
        y: f64,
        flat: Option<&FlatView>,
        font: &Font,
        view: (f64, f64),
    ) -> Option<StaffPress> {
        if let Some(v) = flat {
            // staffFlatMapHost.js `choose`, `onRegion`, `toggle`
            return Some(match flat_hits(v, view, font, x, y) {
                Some(FlatRequest::Pick(id)) => StaffPress::Ask(ask("staff-flat", "pick", vec![id])),
                Some(FlatRequest::Region(by)) => StaffPress::Region(by),
                Some(FlatRequest::Close) => StaffPress::CloseFlat,
                None => StaffPress::Taken,
            });
        }
        if let Some(StaffOut::CopyInvite(t)) = self.freeze.click(x, y) {
            return Some(StaffPress::Copy(t));
        }
        let held = self.tags.holds(x, y);
        match self.tags.press(x, y) {
            // staffViewHost.js `pick`
            Some(StaffTagPress::Pick(id)) => Some(StaffPress::Ask(ask("staff-view", "pick", vec![id]))),
            // staffFollowHost.js `menu`'s row run
            Some(StaffTagPress::Run(path)) => {
                let row = path.first().and_then(|&i| self.menu_rows.get(i)).map(|r| r.label.clone())?;
                Some(StaffPress::Ask(ask("staff-menu", "act", vec![row])))
            }
            None if held => Some(StaffPress::Taken),
            None => None,
        }
    }

    /// Draw the staff layers straight to `target` through the UI renderer.
    pub fn draw_to(
        &mut self,
        gpu: &Gpu,
        target: &dfo_render::wgpu::TextureView,
        size: (u32, u32),
        ui: &mut dfo_ui::gpu::UiRenderer,
        font: &Font,
        s: &StaffScene,
    ) {
        let mut q = Quads::new();
        let view = (f64::from(size.0), f64::from(size.1));
        let mut up = |img: &UiImage| ui.upload(gpu, img.width, img.height, &img.rgba);
        self.paint(&mut q, s, font, view, &mut up);
        if !q.is_empty() {
            ui.draw(gpu, target, size.0, size.1, &q, None);
        }
    }
}

/// src/player/dragonSaddle.js `loadArt`: both pictures or none; the Aetherbright's are the brass's PNGs under the
/// turned palette (characters/dwarvenDragonShiny.js aetherbrightPng).
fn load_saddle(aether: bool, up: &mut dyn FnMut(&UiImage) -> TexId) -> Option<SaddleArt> {
    let mut one = |i: usize| {
        let bytes = std::fs::read(saddle_path(i)).ok()?;
        let bytes = if aether { dfo_mobiles::dragon_shiny::aetherbright_png(&bytes) } else { bytes };
        let img = crate::panels::decode_png_bytes(&bytes).ok()?;
        Some((up(&img), f64::from(img.width), f64::from(img.height)))
    };
    Some([one(0)?, one(1)?])
}

/// Copy `text` to the system clipboard through the platform's own tool (freezeScreen.js `copy`'s
/// navigator.clipboard.writeText). False when no tool took it.
// shortcut: the platform's clipboard command, no clipboard crate; take one if the window grows a clipboard.
pub fn copy_to_clipboard(text: &str) -> bool {
    use std::io::Write;
    let tools: &[(&str, &[&str])] = if cfg!(target_os = "macos") {
        &[("pbcopy", &[])]
    } else if cfg!(windows) {
        &[("clip", &[])]
    } else {
        &[("wl-copy", &[]), ("xclip", &["-selection", "clipboard"]), ("xsel", &["--clipboard", "--input"])]
    };
    tools.iter().any(|(cmd, args)| {
        let child = std::process::Command::new(cmd)
            .args(*args)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn();
        let Ok(mut child) = child else { return false };
        let wrote = child.stdin.take().is_some_and(|mut i| i.write_all(text.as_bytes()).is_ok());
        wrote && child.wait().is_ok_and(|s| s.success())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hosts::combat::staff::Tagged;
    use dfo_ui_systems::staff::{StaffFlag, TagGroup, TagMember};

    fn flagged_feed() -> StaffFeed {
        let mut feed = StaffFeed::default();
        feed.tagged.push(Tagged { id: "s1".into(), sub: Some("acct".into()), ..Default::default() });
        feed.tagged.push(Tagged { id: "s2".into(), ..Default::default() });
        feed.flags.insert("acct".into(), StaffFlag { level: Some("high".into()), why: String::new(), watch: false });
        feed
    }

    #[test]
    fn the_until_words_read_a_local_time_or_for_good() {
        assert_eq!(locale_text(civil_utc(86400 * 365 + 13 * 3600 + 61)), "1/1/1971, 1:01:01 PM");
        assert_eq!(locale_text(civil_utc(0)), "1/1/1970, 12:00:00 AM");
        assert!(until_words(1e15).starts_with("for good"));
        assert!(until_words(0.0).starts_with("until "));
    }

    #[test]
    fn the_saddle_lifts_only_over_a_large_hud_with_its_offset_on() {
        assert_eq!(horse_offset_height(Some(41.7), true, true), 41.0);
        assert_eq!(horse_offset_height(Some(41.7), true, false), 0.0);
        assert_eq!(horse_offset_height(None, true, true), 0.0);
    }

    #[test]
    fn a_flagged_member_wears_its_flag_level_and_a_review_line() {
        let feed = flagged_feed();
        let draw = StaffDraw {
            tags: vec![TagGroup {
                key: "s1".into(),
                x: 1.0,
                y: 2.0,
                members: vec![TagMember { id: "s1".into(), name: "A".into(), line: String::new() }],
            }],
            ..Default::default()
        };
        assert_eq!(tag_groups(&draw, &feed)[0].members[0].level, "high");
        let lines = flag_lines(&feed, &|_| Some([5.0, 6.0]), (100.0, 50.0));
        assert_eq!(lines, vec![(50.0, 25.0, 5.0, 6.0, StaffLine::Review)]);
        assert!(flag_lines(&feed, &|_| None, (100.0, 50.0)).is_empty(), "behind the eye: no line");
        assert_eq!(more_count(&feed, [0.0; 3]), 0);
        let mut crowd = StaffFeed {
            tagged: (0..40).map(|i| Tagged { id: i.to_string(), ..Default::default() }).collect(),
            ..Default::default()
        };
        crowd.tagged[0].feet = [500.0, 0.0, 0.0];
        assert_eq!(more_count(&crowd, [0.0; 3]), 39 - STAFF_TAGS_MAX, "a far player is not near");
    }
}
