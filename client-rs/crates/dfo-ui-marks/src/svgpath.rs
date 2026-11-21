//! SVG path data flattened to polygon rings, for the crate's drawn art (heraldry, the province map's marks): the
//! commands the art uses (M L H V C Q A Z, absolute and relative), each subpath a ring of points. Curves are cut into
//! short chords; a ring's fill follows dfo-ui-world's [`Canvas`](dfo_ui_world::canvas::Canvas) non-zero rule.

use dfo_ui_world::canvas::Pt;

/// One subpath: its points and whether it was closed.
#[derive(Debug, Clone, PartialEq)]
pub struct Sub {
    pub pts: Vec<Pt>,
    pub closed: bool,
}

fn tokens(d: &str) -> Vec<Result<char, f64>> {
    let mut out = Vec::new();
    let b = d.as_bytes();
    let mut i = 0;
    while i < b.len() {
        let c = b[i] as char;
        if c.is_ascii_alphabetic() && c != 'e' && c != 'E' {
            out.push(Ok(c));
            i += 1;
        } else if c.is_ascii_digit() || c == '-' || c == '+' || c == '.' {
            let start = i;
            i += 1;
            let mut dot = c == '.';
            while i < b.len() {
                let ch = b[i] as char;
                if ch.is_ascii_digit() {
                    i += 1;
                } else if ch == '.' && !dot {
                    dot = true;
                    i += 1;
                } else if (ch == 'e' || ch == 'E') && i + 1 < b.len() {
                    i += 1;
                    if b[i] == b'-' || b[i] == b'+' {
                        i += 1;
                    }
                } else {
                    break;
                }
            }
            if let Ok(v) = d[start..i].parse::<f64>() {
                out.push(Err(v));
            }
        } else {
            i += 1;
        }
    }
    out
}

const STEPS: usize = 16;

fn arc(out: &mut Vec<Pt>, p0: Pt, (rx, ry, phi_deg, large, sweep): (f64, f64, f64, bool, bool), p1: Pt) {
    let (mut rx, mut ry) = (rx.abs(), ry.abs());
    if rx == 0.0 || ry == 0.0 || p0 == p1 {
        out.push(p1);
        return;
    }
    let phi = phi_deg.to_radians();
    let (c, s) = (phi.cos(), phi.sin());
    let (dx, dy) = ((p0.0 - p1.0) / 2.0, (p0.1 - p1.1) / 2.0);
    let (x1, y1) = (c * dx + s * dy, -s * dx + c * dy);
    let l = x1 * x1 / (rx * rx) + y1 * y1 / (ry * ry);
    if l > 1.0 {
        rx *= l.sqrt();
        ry *= l.sqrt();
    }
    let num = rx * rx * ry * ry - rx * rx * y1 * y1 - ry * ry * x1 * x1;
    let den = rx * rx * y1 * y1 + ry * ry * x1 * x1;
    let mut k = (num / den).max(0.0).sqrt();
    if large == sweep {
        k = -k;
    }
    let (cx1, cy1) = (k * rx * y1 / ry, -k * ry * x1 / rx);
    let (cx, cy) = (c * cx1 - s * cy1 + (p0.0 + p1.0) / 2.0, s * cx1 + c * cy1 + (p0.1 + p1.1) / 2.0);
    let ang = |ux: f64, uy: f64| uy.atan2(ux);
    let t0 = ang((x1 - cx1) / rx, (y1 - cy1) / ry);
    let t1 = ang((-x1 - cx1) / rx, (-y1 - cy1) / ry);
    let mut dt = t1 - t0;
    let tau = std::f64::consts::TAU;
    if sweep && dt < 0.0 {
        dt += tau;
    } else if !sweep && dt > 0.0 {
        dt -= tau;
    }
    let n = ((dt.abs() / tau * 48.0).ceil() as usize).max(4);
    for i in 1..=n {
        let t = t0 + dt * i as f64 / n as f64;
        let (ex, ey) = (rx * t.cos(), ry * t.sin());
        out.push((c * ex - s * ey + cx, s * ex + c * ey + cy));
    }
}

/// `d` as rings, each point mapped through `f` (the caller's transform).
pub fn flatten(d: &str, f: &dyn Fn(Pt) -> Pt) -> Vec<Sub> {
    let toks = tokens(d);
    let mut subs: Vec<Sub> = Vec::new();
    let mut cur: Vec<Pt> = Vec::new();
    let (mut pen, mut start) = ((0.0, 0.0), (0.0, 0.0));
    let mut cmd = 'M';
    let mut i = 0;
    let num = |i: &mut usize| -> Option<f64> {
        match toks.get(*i) {
            Some(Err(v)) => {
                *i += 1;
                Some(*v)
            }
            _ => None,
        }
    };
    let flush = |subs: &mut Vec<Sub>, cur: &mut Vec<Pt>, closed: bool| {
        if cur.len() > 1 {
            subs.push(Sub { pts: cur.iter().map(|&p| f(p)).collect(), closed });
        }
        cur.clear();
    };
    while i < toks.len() {
        if let Ok(c) = toks[i] {
            cmd = c;
            i += 1;
            if c == 'Z' || c == 'z' {
                flush(&mut subs, &mut cur, true);
                pen = start;
                continue;
            }
        }
        let rel = cmd.is_ascii_lowercase();
        let base = if rel { pen } else { (0.0, 0.0) };
        match cmd.to_ascii_uppercase() {
            'M' => {
                let (Some(x), Some(y)) = (num(&mut i), num(&mut i)) else { break };
                flush(&mut subs, &mut cur, false);
                pen = (base.0 + x, base.1 + y);
                start = pen;
                cur.push(pen);
                // further pairs are line-tos
                cmd = if rel { 'l' } else { 'L' };
            }
            'L' => {
                let (Some(x), Some(y)) = (num(&mut i), num(&mut i)) else { break };
                pen = (base.0 + x, base.1 + y);
                cur.push(pen);
            }
            'H' => {
                let Some(x) = num(&mut i) else { break };
                pen = (if rel { pen.0 + x } else { x }, pen.1);
                cur.push(pen);
            }
            'V' => {
                let Some(y) = num(&mut i) else { break };
                pen = (pen.0, if rel { pen.1 + y } else { y });
                cur.push(pen);
            }
            'C' => {
                let v: Vec<f64> = (0..6).filter_map(|_| num(&mut i)).collect();
                if v.len() < 6 {
                    break;
                }
                let p0 = pen;
                let (c1, c2, p3) =
                    ((base.0 + v[0], base.1 + v[1]), (base.0 + v[2], base.1 + v[3]), (base.0 + v[4], base.1 + v[5]));
                for k in 1..=STEPS {
                    let t = k as f64 / STEPS as f64;
                    let u = 1.0 - t;
                    let (a, b, c, d) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
                    cur.push((a * p0.0 + b * c1.0 + c * c2.0 + d * p3.0, a * p0.1 + b * c1.1 + c * c2.1 + d * p3.1));
                }
                pen = p3;
            }
            'Q' => {
                let v: Vec<f64> = (0..4).filter_map(|_| num(&mut i)).collect();
                if v.len() < 4 {
                    break;
                }
                let (p0, c1, p2) = (pen, (base.0 + v[0], base.1 + v[1]), (base.0 + v[2], base.1 + v[3]));
                for k in 1..=STEPS {
                    let t = k as f64 / STEPS as f64;
                    let u = 1.0 - t;
                    let (a, b, c) = (u * u, 2.0 * u * t, t * t);
                    cur.push((a * p0.0 + b * c1.0 + c * p2.0, a * p0.1 + b * c1.1 + c * p2.1));
                }
                pen = p2;
            }
            'A' => {
                let v: Vec<f64> = (0..7).filter_map(|_| num(&mut i)).collect();
                if v.len() < 7 {
                    break;
                }
                let p1 = (base.0 + v[5], base.1 + v[6]);
                arc(&mut cur, pen, (v[0], v[1], v[2], v[3] != 0.0, v[4] != 0.0), p1);
                pen = p1;
            }
            _ => {
                i += 1;
            }
        }
    }
    flush(&mut subs, &mut cur, false);
    subs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_and_relative_moves() {
        let s = flatten("M8 4 H92 V46 h-10 v4 Z M1 1 l2 0 l0 2", &|p| p);
        assert_eq!(s.len(), 2);
        assert_eq!(s[0].pts, vec![(8.0, 4.0), (92.0, 4.0), (92.0, 46.0), (82.0, 46.0), (82.0, 50.0)]);
        assert!(s[0].closed && !s[1].closed);
        assert_eq!(s[1].pts, vec![(1.0, 1.0), (3.0, 1.0), (3.0, 3.0)]);
    }

    #[test]
    fn a_circle_of_two_arcs_has_its_radius() {
        // src/ui/heraldryArt.js circle(50, 50, 10)
        let s = flatten("M40 50 a10 10 0 1 0 20 0 a10 10 0 1 0 -20 0 Z", &|p| p);
        assert_eq!(s.len(), 1);
        for p in &s[0].pts {
            assert!(((p.0 - 50.0).hypot(p.1 - 50.0) - 10.0).abs() < 1e-9, "{p:?}");
        }
        // and the curve ends where it says
        let c = flatten("M0 0 C10 0 10 10 20 10", &|p| (p.0 * 2.0, p.1));
        assert_eq!(*c[0].pts.last().unwrap(), (40.0, 10.0));
        let q = flatten("M0 0 Q10 10 20 0", &|p| p);
        assert_eq!((q[0].pts[8], *q[0].pts.last().unwrap()), ((10.0, 5.0), (20.0, 0.0)));
    }
}
