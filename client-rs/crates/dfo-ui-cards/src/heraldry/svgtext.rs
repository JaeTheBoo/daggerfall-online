//! SVG text to RGBA: the small subset the heraldry builders write (elements, double-quoted attributes, no text), read
//! into dfo-ui-systems' SVG nodes and painted with its painter. That painter draws a square, so a tall or wide picture
//! is painted in a square box and cut down; a nested `<svg>` becomes a group with its viewBox as a transform.

use std::collections::HashMap;

use dfo_ui::image::UiImage;
use dfo_ui_systems::icons::svg::{render, Node};

fn unescape(s: &str) -> String {
    s.replace("&quot;", "\"").replace("&lt;", "<").replace("&gt;", ">").replace("&#39;", "'").replace("&amp;", "&")
}

/// Reads the elements of `text`; None when the tags do not nest.
pub fn parse(text: &str) -> Option<Node> {
    let mut stack: Vec<Node> = vec![Node { tag: String::new(), attrs: HashMap::new(), kids: Vec::new() }];
    let mut rest = text;
    while let Some(open) = rest.find('<') {
        rest = &rest[open + 1..];
        let end = rest.find('>')?;
        let tag = &rest[..end];
        rest = &rest[end + 1..];
        if tag.starts_with('?') || tag.starts_with('!') {
            continue;
        }
        if let Some(name) = tag.strip_prefix('/') {
            let done = stack.pop()?;
            if done.tag != name.trim() {
                return None;
            }
            stack.last_mut()?.kids.push(done);
            continue;
        }
        let closed = tag.ends_with('/');
        let body = tag.trim_end_matches('/');
        let name_end = body.find(char::is_whitespace).unwrap_or(body.len());
        let mut node = Node { tag: body[..name_end].to_string(), attrs: HashMap::new(), kids: Vec::new() };
        let mut a = &body[name_end..];
        while let Some(eq) = a.find('=') {
            let key = a[..eq].trim().to_string();
            let after = a[eq + 1..].trim_start();
            let q = after.chars().next()?;
            let close = after[1..].find(q)?;
            node.attrs.insert(key, unescape(&after[1..1 + close]));
            a = &after[close + 2..];
        }
        if closed {
            stack.last_mut()?.kids.push(node);
        } else {
            stack.push(node);
        }
    }
    let mut root = stack.pop()?;
    if !stack.is_empty() || root.kids.len() != 1 {
        return None;
    }
    root.kids.pop()
}

fn nums(s: &str) -> Vec<f64> {
    s.split(|c: char| c == ',' || c.is_whitespace()).filter_map(|t| t.parse().ok()).collect()
}

fn num(n: &Node, k: &str) -> Option<f64> {
    n.attrs.get(k).and_then(|v| v.trim().trim_end_matches("px").parse().ok())
}

/// The meet fit of a `vw` by `vh` viewBox in a `w` by `h` box: scale and the centring offsets.
fn meet(vw: f64, vh: f64, w: f64, h: f64) -> (f64, f64, f64) {
    let s = (w / vw).min(h / vh);
    (s, (w - vw * s) / 2.0, (h - vh * s) / 2.0)
}

/// A nested `<svg x y width height viewBox>` as a `<g>` (its overflow is not clipped).
fn flatten(n: &mut Node, root: bool) {
    n.kids.iter_mut().for_each(|k| flatten(k, false));
    if root || n.tag != "svg" {
        return;
    }
    let (x, y) = (num(n, "x").unwrap_or(0.0), num(n, "y").unwrap_or(0.0));
    let mut t = format!("translate({x} {y})");
    if let (Some(w), Some(h), Some(vb)) = (num(n, "width"), num(n, "height"), n.attrs.get("viewBox").map(|v| nums(v))) {
        if let [vx, vy, vw, vh] = vb[..] {
            let (s, ox, oy) = meet(vw, vh, w, h);
            t = format!("translate({} {}) scale({s}) translate({} {})", x + ox, y + oy, -vx, -vy);
        }
    }
    n.tag = "g".into();
    n.attrs.retain(|k, _| !matches!(k.as_str(), "x" | "y" | "width" | "height" | "viewBox" | "xmlns"));
    n.attrs.insert("transform".into(), t);
}

/// Paints SVG text at its own `width` by `height` (viewBox fitted, centred), as straight-alpha RGBA.
pub fn paint(text: &str) -> Option<UiImage> {
    let mut svg = parse(text)?;
    let vb = svg.attrs.get("viewBox").map(|v| nums(v)).filter(|v| v.len() == 4)?;
    let (w, h) = (num(&svg, "width").unwrap_or(vb[2]), num(&svg, "height").unwrap_or(vb[3]));
    let (pw, ph) = (w.round().max(1.0) as u32, h.round().max(1.0) as u32);
    flatten(&mut svg, true);
    let (s, ox, oy) = meet(vb[2], vb[3], w, h);
    let side = pw.max(ph);
    // the painter's square: a viewBox `side / s` units wide, shifted so the fit's offsets land where the browser puts them
    let units = side as f64 / s;
    svg.attrs.insert("viewBox".into(), format!("{} {} {units} {units}", vb[0] - ox / s, vb[1] - oy / s));
    let sq = render(&svg, side)?;
    let mut rgba = Vec::with_capacity((pw * ph * 4) as usize);
    for row in 0..ph {
        let at = (row * side * 4) as usize;
        rgba.extend_from_slice(&sq.rgba[at..at + (pw * 4) as usize]);
    }
    Some(UiImage { width: pw, height: ph, rgba })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_reads_into_nodes() {
        let n = parse("<svg viewBox=\"0 0 4 2\"><defs><clipPath id=\"c\"><path d=\"M0 0\"/></clipPath></defs><rect x=\"1\" fill=\"#a&amp;b\"/></svg>").unwrap();
        assert_eq!(n.tag, "svg");
        assert_eq!(n.kids.len(), 2);
        assert_eq!(n.kids[0].kids[0].kids[0].attrs["d"], "M0 0");
        assert_eq!(n.kids[1].attrs["fill"], "#a&b");
        assert!(parse("<svg><g></svg>").is_none());
    }

    #[test]
    fn a_wide_picture_keeps_its_shape() {
        let img = paint("<svg viewBox=\"0 0 20 10\" width=\"40\" height=\"20\"><rect x=\"10\" y=\"0\" width=\"10\" height=\"10\" fill=\"#ff0000\"/></svg>").unwrap();
        assert_eq!((img.width, img.height), (40, 20));
        let px = |x: u32, y: u32| img.rgba[((y * 40 + x) * 4) as usize..][..4].to_vec();
        assert_eq!(px(5, 10)[3], 0);
        assert_eq!(px(30, 10), vec![255, 0, 0, 255]);
    }

    #[test]
    fn a_nested_svg_is_fitted() {
        let img = paint("<svg viewBox=\"0 0 10 10\" width=\"10\" height=\"10\"><svg x=\"5\" y=\"0\" width=\"5\" height=\"5\" viewBox=\"0 0 1 1\"><rect width=\"1\" height=\"1\" fill=\"#00ff00\"/></svg></svg>").unwrap();
        let px = |x: u32, y: u32| img.rgba[((y * 10 + x) * 4) as usize..][..4].to_vec();
        assert_eq!(px(7, 2), vec![0, 255, 0, 255]);
        assert_eq!(px(2, 2)[3], 0);
        assert_eq!(px(7, 7)[3], 0);
    }
}
