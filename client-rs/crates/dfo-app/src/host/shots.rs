//! The screenshot gallery on disk (src/systems/shotGallery.js over dfo-ui-frame `gallery`): PrintScreen keeps the frame, fitted
//! within FULL_EDGE, and a thumbnail THUMB_W wide, in the config folder's `shots/` as `<id>.png` and `<id>-thumb.png`
//! with `index.json` holding the records' fields. The gallery's rules (the cap, the order, the loading pick) are
//! dfo-ui-frame's; the encoding and the store are this host's.

use std::path::PathBuf;

use dfo_ui_frame::gallery::{fit_within, Gallery, Kept, ShotRecord, FULL_EDGE, THUMB_W};
use serde_json::{json, Value};

pub struct Shots {
    pub gallery: Gallery,
    dir: Option<PathBuf>,
}

/// `rgba` (`w` x `h`) resampled to `nw` x `nh` by the nearest pixel.
fn resample(rgba: &[u8], w: u32, h: u32, nw: u32, nh: u32) -> Vec<u8> {
    let mut out = Vec::with_capacity((nw * nh * 4) as usize);
    for y in 0..nh {
        let sy = (y as u64 * h as u64 / nh as u64) as u32;
        for x in 0..nw {
            let sx = (x as u64 * w as u64 / nw as u64) as u32;
            let i = ((sy * w + sx) * 4) as usize;
            out.extend_from_slice(&[rgba[i], rgba[i + 1], rgba[i + 2], 255]);
        }
    }
    out
}

// shortcut: PNG, not the JS's JPEG (q 0.86 / 0.72): no JPEG encoder in the workspace; add one if the files grow.
fn png(rgba: &[u8], w: u32, h: u32) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut enc = png::Encoder::new(&mut out, w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().ok()?.write_image_data(rgba).ok()?;
    Some(out)
}

impl Shots {
    /// The gallery kept in `dir` (None: in memory only, as the JS falls back when its database will not open).
    pub fn open(dir: Option<PathBuf>) -> Shots {
        let rows = dir.as_ref().and_then(|d| std::fs::read(d.join("index.json")).ok());
        let rows: Vec<Value> = rows.and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        let read = |name: String| dir.as_ref().and_then(|d| std::fs::read(d.join(name)).ok()).unwrap_or_default();
        let records = rows
            .iter()
            .filter_map(|r| {
                let id = r["id"].as_u64()?;
                Some(ShotRecord {
                    id,
                    at: r["at"].as_f64().unwrap_or(0.0),
                    place: r["place"].as_str().unwrap_or("").into(),
                    w: r["w"].as_f64().unwrap_or(0.0),
                    h: r["h"].as_f64().unwrap_or(0.0),
                    loading: r["loading"].as_bool().unwrap_or(true),
                    blob: read(format!("{id}.png")),
                    thumb: read(format!("{id}-thumb.png")),
                })
            })
            .collect();
        Shots { gallery: Gallery::from_records(records), dir }
    }

    /// PrintScreen: the frame `rgba` (`w` x `h`) at `place`, taken at `at` (ms since the epoch).
    pub fn take(&mut self, rgba: &[u8], w: u32, h: u32, place: &str, at: f64) -> Option<Kept> {
        let (fw, fh) = fit_within(w as f64, h as f64, FULL_EDGE);
        let full = png(&resample(rgba, w, h, fw as u32, fh as u32), fw as u32, fh as u32)?;
        let th = ((THUMB_W * fh / fw).round() as u32).max(1);
        let thumb = png(&resample(rgba, w, h, THUMB_W as u32, th), THUMB_W as u32, th)?;
        let kept = self.gallery.keep(at, place, fw, fh, full, thumb);
        if let (Kept::Id(_), Some(dir)) = (kept, &self.dir) {
            let _ = std::fs::create_dir_all(dir);
            for r in self.gallery.list() {
                let blob = dir.join(format!("{}.png", r.id));
                if !blob.exists() {
                    let _ = std::fs::write(&blob, &r.blob);
                    let _ = std::fs::write(dir.join(format!("{}-thumb.png", r.id)), &r.thumb);
                }
            }
            self.save_index();
        }
        Some(kept)
    }

    fn save_index(&self) {
        let Some(dir) = &self.dir else { return };
        let rows: Vec<Value> = self
            .gallery
            .list()
            .iter()
            .map(|r| json!({"id": r.id, "at": r.at, "place": r.place, "w": r.w, "h": r.h, "loading": r.loading}))
            .collect();
        let _ = std::fs::write(dir.join("index.json"), Value::Array(rows).to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shot_is_kept_fitted_and_read_back() {
        let dir = std::env::temp_dir().join(format!("dfo-shots-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut s = Shots::open(Some(dir.clone()));
        let rgba = vec![200u8; 4000 * 1000 * 4];
        assert_eq!(s.take(&rgba, 4000, 1000, "Daggerfall", 5.0), Some(Kept::Id(1)));
        let r = &s.gallery.list()[0];
        assert_eq!((r.w, r.h), (1920.0, 480.0));
        let back = Shots::open(Some(dir.clone()));
        assert_eq!(back.gallery.count(), 1);
        assert_eq!(back.gallery.get(1).map(|r| (r.place.as_str(), r.blob.len() > 8)), Some(("Daggerfall", true)));
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// shotsPane.js renderShotsPane's reads: `listShots()` (newest first), `GALLERY_MAX`, the key, `loadingWordsKey()`,
/// `optionPath('feat:loading-screen')` and `SHOT_DOWNLOAD_PREF`, as the pane's [`dfo_ui_panes::shots::ShotsData`].
// shortcut: not mounted - the menu's Screenshots body rect is private to dfo-ui-enhanced enhanced_menu; mount the
// ShotsPane sheet once that crate answers the section body's rect.
#[allow(dead_code)]
pub fn shots_data(
    gallery: &Gallery,
    key: Option<String>,
    loading: dfo_ui_panes::shots::LoadingWords,
    loading_path: &str,
    download: bool,
) -> dfo_ui_panes::shots::ShotsData {
    let shots = gallery
        .list()
        .into_iter()
        .map(|r| {
            let (y, m, d, ..) = crate::hosts::staff3::staff_draw::civil_local((r.at / 1000.0).floor() as i64);
            dfo_ui_panes::shots::Shot {
                id: r.id,
                place: r.place,
                day: (d as u32, m as u32, y as i32),
                w: r.w as u32,
                h: r.h as u32,
                loading: r.loading,
            }
        })
        .collect();
    dfo_ui_panes::shots::ShotsData {
        shots,
        max: dfo_ui_frame::loading::GALLERY_MAX,
        key,
        loading,
        loading_path: loading_path.into(),
        download,
        said: None,
    }
}

#[cfg(test)]
mod shots_data_tests {
    use super::*;

    #[test]
    fn the_pane_reads_the_gallery_newest_first() {
        let mut g = Gallery::default();
        for at in [1.0e12, 1.7e12] {
            let _ = g.keep(at, "Daggerfall", 8.0, 4.0, Vec::new(), Vec::new());
        }
        let d = shots_data(&g, Some("F12".into()), Default::default(), "Options > Loading", true);
        assert_eq!(d.shots.len(), 2);
        assert!(d.shots[0].day.2 >= 2023, "{:?}", d.shots[0]);
        assert_eq!(d.max, dfo_ui_frame::loading::GALLERY_MAX);
    }
}
