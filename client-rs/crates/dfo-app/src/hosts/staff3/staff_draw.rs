//! pkg-staff draw: what the staff hosts leave in [`StaffDraw`] painted over the view, in the JS's order:
//! - the saddle along the bottom of my view (src/player/dragonSaddle.js `draw`, from src/scenes/staffDragonHost.js);
//! - the staff view's tags and the picked player's menu (src/ui/staffTags.js createStaffTags, from
//!   src/scenes/staffViewHost.js);
//! - the pilot's boss bar (src/ui/staffPilotBar.js pilotBarModel, from src/scenes/staffPilotHost.js `frame`);
//! - the freeze notice (src/ui/freezeScreen.js createFreezeScreen, from src/scenes/staffFreezeHost.js).
//!
//! The follow eye (src/scenes/staffFollowHost.js `frame`) is the camera: [`follow_camera`].
//! Nothing here decides who is staff: the draw follows the hosts' state, which follows the server's words.

use std::path::{Path, PathBuf};

use dfo_intent::Pose;
use dfo_render::Gpu;
use dfo_ui::image::UiImage;
use dfo_ui::text::Font;
use dfo_ui::{Quad, Quads, TexId, FULL_UV};
use dfo_ui_enhanced::webfont::WebFaces;
use dfo_ui_frame::staff::{Freeze, FreezeScreen};
use dfo_ui_hud::staff_pilot::pilot_bar_model;
use dfo_ui_hud::staff_tags::{Group, Member, MenuRow, StaffTags};
use dfo_ui_world::gate::{draw_boss_bar, Hud};

use crate::hosts::combat::staff::{StaffDraw, StaffFeed, TagMenu};

/// src/systems/staffDragon.js SADDLE_PICTURES under src/characters/dwarvenDragon.js DWARVEN_DRAGON_ART.
// shortcut: read from the source tree beside the crate, the brass look only; ship the art with the app and add the
// Aetherbright's palette (src/player/dragonSaddle.js `turn`) when the dragon's looks reach the Rust client.
fn saddle_path(i: usize) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../public/art/dwarven-dragon")
        .join(format!("{}.png", dfo_events::dragon::staff_dragon::SADDLE_PICTURES[i]))
}

/// The pictures once loaded: (texture, width, height) for at rest and firing.
type SaddleArt = [(TexId, f64, f64); 2];

#[derive(Default)]
pub struct StaffPainter {
    freeze: FreezeScreen,
    /// The tags' state; the input wires its presses (`press`, `hover`).
    pub tags: StaffTags,
    faces: Option<WebFaces>,
    saddle: Option<SaddleArt>,
    /// src/player/dragonSaddle.js `asked`: a failed load is asked again at the next draw.
    saddle_failed: bool,
    menu_shown: Option<TagMenu>,
}

/// The follow's camera stands in for mine while it holds the page (staffFollowHost.js `frame`'s eye).
pub fn follow_camera(draw: &StaffDraw) -> Option<Pose> {
    draw.follow_eye
}

/// src/ui/freezeScreen.js `show`'s until words: the hub's `untilText` (net/staffChat.js frozenUntilText) less its
/// "Frozen " and ".", which the screen's own line puts back.
// shortcut: UTC, not the host's toLocaleString; use the system's zone when a local-time crate joins the workspace.
pub fn until_words(until: f64) -> String {
    let t = dfo_powers::staff::chat::frozen_until_text(until, utc_text);
    t.trim_start_matches("Frozen ").trim_end_matches('.').to_string()
}

fn utc_text(secs: f64) -> String {
    let s = secs.max(0.0) as i64;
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
    format!("{y:04}-{m:02}-{d:02} {:02}:{:02} UTC", rem / 3600, rem % 3600 / 60)
}

/// The draw's tags in the HUD's shape; a member's urgency is its account's flag (net/staffHook.js validTags).
pub fn tag_groups(draw: &StaffDraw, feed: &StaffFeed) -> Vec<Group> {
    let level_of = |id: &str| {
        feed.tagged
            .iter()
            .find(|t| t.id == id)
            .and_then(|t| t.sub.as_ref())
            .and_then(|s| feed.flags.get(s))
            .and_then(|f| f.level.clone())
            .unwrap_or_default()
    };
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
                    level: level_of(&m.id),
                })
                .collect(),
        })
        .collect()
}

/// The picked player's menu rows (staffTags.js `menu`): one row a staff act, the host's words as labels.
pub fn menu_rows(m: &TagMenu) -> Vec<MenuRow> {
    m.rows.iter().map(|r| MenuRow { label: (*r).to_string(), menu: Vec::new() }).collect()
}

impl StaffPainter {
    /// Paint the frame's staff layers into `out` (window pixels `view`). `covered`: a panel stands over the view, so the
    /// saddle is not painted (dragonSaddle.js DRAGON-POV `_covered`).
    #[allow(clippy::too_many_arguments)]
    pub fn paint(
        &mut self,
        out: &mut Quads,
        draw: &StaffDraw,
        feed: &StaffFeed,
        font: &Font,
        view: (f64, f64),
        covered: bool,
        up: &mut dyn FnMut(&UiImage) -> TexId,
    ) {
        let (w, h) = view;
        // staffDragonHost.js `draw`: the saddle, its firing picture after a volley.
        if let (Some(firing), false) = (draw.saddle, covered) {
            if self.saddle.is_none() && !self.saddle_failed {
                self.saddle = load_saddle(up);
                self.saddle_failed = self.saddle.is_none();
            }
            if let Some(art) = &self.saddle {
                let (tex, aw, ah) = art[usize::from(firing)];
                let sh = ah * w / aw.max(1.0);
                // shortcut: no horseOffsetHeight (hud/hudLarge.js) lift; add it when the large HUD's band is ported here.
                out.push(Quad { tex: Some(tex), x: 0.0, y: h - sh, w, h: sh, uv: FULL_UV, color: [1.0; 4] });
            }
        } else if draw.saddle.is_none() {
            self.saddle_failed = false;
        }
        // staffViewHost.js: the tags and the menu.
        if draw.menu != self.menu_shown {
            match &draw.menu {
                Some(m) => self.tags.open_menu(&m.name, menu_rows(m), None),
                None => self.tags.shut(),
            }
            self.menu_shown = draw.menu.clone();
        }
        let groups = tag_groups(draw, feed);
        if !groups.is_empty() || draw.menu.is_some() {
            self.tags.draw(out, font, &groups, 0, &[], view);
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

    /// A press on the freeze notice's Copy (the input routes it to the clipboard).
    pub fn freeze_click(&self, x: f64, y: f64) -> Option<dfo_ui_frame::staff::StaffOut> {
        self.freeze.click(x, y)
    }

    /// Draw the staff layers straight to `target` through the UI renderer.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_to(
        &mut self,
        gpu: &Gpu,
        target: &dfo_render::wgpu::TextureView,
        size: (u32, u32),
        ui: &mut dfo_ui::gpu::UiRenderer,
        font: &Font,
        draw: &StaffDraw,
        feed: &StaffFeed,
        covered: bool,
    ) {
        let mut q = Quads::new();
        let view = (f64::from(size.0), f64::from(size.1));
        let mut up = |img: &UiImage| ui.upload(gpu, img.width, img.height, &img.rgba);
        self.paint(&mut q, draw, feed, font, view, covered, &mut up);
        if !q.is_empty() {
            ui.draw(gpu, target, size.0, size.1, &q, None);
        }
    }
}

fn load_saddle(up: &mut dyn FnMut(&UiImage) -> TexId) -> Option<SaddleArt> {
    let mut one = |i: usize| {
        let img = crate::panels::decode_png(&saddle_path(i)).ok()?;
        Some((up(&img), f64::from(img.width), f64::from(img.height)))
    };
    Some([one(0)?, one(1)?])
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_ui_systems::staff::{TagGroup, TagMember};

    #[test]
    fn until_reads_a_date_or_for_good() {
        assert_eq!(until_words(0.0), "until 1970-01-01 00:00 UTC");
        assert_eq!(until_words(86400.0 * 365.0 + 3661.0), "until 1971-01-01 01:01 UTC");
        assert!(until_words(1e15).starts_with("for good"));
    }

    #[test]
    fn a_flagged_member_wears_its_flag_level() {
        let mut feed = StaffFeed::default();
        feed.tagged.push(crate::hosts::combat::staff::Tagged {
            id: "s1".into(),
            sub: Some("acct".into()),
            ..Default::default()
        });
        feed.flags.insert(
            "acct".into(),
            dfo_ui_systems::staff::StaffFlag { level: Some("high".into()), why: String::new(), watch: false },
        );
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
    }
}
