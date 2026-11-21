//! Shots of dfo-ui-marks' drawn pictures at 960x600, one PNG each, to set beside the JS shots
//! (`client-rs/conformance/shots/uib/marks-*.js`).
//! `cargo run -p dfo-ui-marks --example marks -- <out-dir> [<shot> ...] [--tag v2_]`: the named shots only, else
//! every one; `--tag` prefixes the shot's name so a retry never overwrites.
mod common;

use common::Shots;
use dfo_ui::image::UiImage;
use dfo_ui::{Quad, Quads, FULL_UV};
use dfo_ui_marks::aurum::draw_aurum;
use dfo_ui_marks::guild_look::draw_guild_crest;
use dfo_ui_marks::heraldry::{draw_banner, draw_shield, Heraldry};

fn arms() -> Vec<Heraldry> {
    let h = |f: &str, b: &str, d: &str, div: Option<&str>, f2: Option<&str>, ch: Option<&str>| Heraldry {
        field: f.into(),
        border: b.into(),
        device: Some(d.into()),
        division: div.map(Into::into),
        field2: f2.map(Into::into),
        charge: ch.map(Into::into),
    };
    vec![
        h("azure", "gold", "wolf", None, None, None),
        h("crimson", "argent", "lion", Some("pale"), Some("gold"), None),
        h("gold", "crimson", "stag", Some("chevron"), Some("azure"), Some("argent")),
        h("argent", "azure", "boar", Some("saltire"), Some("crimson"), None),
    ]
}

fn put(s: &mut Shots, q: &mut Quads, img: &UiImage, x: f64, y: f64) {
    let tex = s.upload(img);
    q.push(Quad { tex: Some(tex), x, y, w: img.width as f64, h: img.height as f64, uv: FULL_UV, color: [1.0; 4] });
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut s = Shots::new()?;
    let args: Vec<String> = std::env::args().skip(2).collect();
    let tag = args.iter().position(|a| a == "--tag").and_then(|i| args.get(i + 1)).cloned().unwrap_or_default();
    let only: Vec<&String> = args.iter().filter(|a| !a.starts_with("--") && **a != tag).collect();
    let want = |n: &str| only.is_empty() || only.iter().any(|o| *o == n);

    if want("heraldry") {
        let mut q = Vec::new();
        for (i, h) in arms().iter().enumerate() {
            put(&mut s, &mut q, &draw_shield(h, 160), 40.0 + i as f64 * 220.0, 40.0);
            put(&mut s, &mut q, &draw_banner(Some(h), 60), 90.0 + i as f64 * 220.0, 300.0);
        }
        s.save(&format!("{tag}uib-rs-marks-heraldry"), &q)?;
    }
    if want("aurum") {
        let mut q = Vec::new();
        for (i, n) in [0, 500, 1000, 2000, 5000].into_iter().enumerate() {
            put(&mut s, &mut q, &draw_aurum(n, 160), 20.0 + i as f64 * 186.0, 220.0);
        }
        s.save(&format!("{tag}uib-rs-marks-aurum"), &q)?;
    }
    if want("crest") {
        let mut q = Vec::new();
        let a = arms();
        for (i, h) in [None, Some(&a[0]), Some(&a[1])].into_iter().enumerate() {
            put(&mut s, &mut q, &draw_guild_crest(h, 152), 120.0 + i as f64 * 260.0, 224.0);
        }
        s.save(&format!("{tag}uib-rs-marks-crest"), &q)?;
    }
    Ok(())
}
