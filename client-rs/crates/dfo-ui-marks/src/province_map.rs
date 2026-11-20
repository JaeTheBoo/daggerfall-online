//! The provinces of Tamriel traced off the chargen map, ported from `src/ui/provinceMap.js`: each race's province
//! (its pixels in the 320 x 200 map's index picture) as outline rings, where its name sits (the pixel deepest
//! inside it), and the inland part no race claims (the Imperial Province, which no one is from).
//!
//! The rings are what the JS writes as an SVG path (`d`); [`ProvinceShape::d`] gives the same string, and
//! [`crate::svgpath::flatten`] reads it back for a fill.

/// The map picture's size.
pub const MAP_W: usize = 320;
pub const MAP_H: usize = 200;

/// RACE_TEMPLATES' ids and keys.
pub const RACES: [(u8, &str); 8] = [
    (1, "Breton"),
    (2, "Redguard"),
    (3, "Nord"),
    (4, "DarkElf"),
    (5, "HighElf"),
    (6, "WoodElf"),
    (7, "Khajiit"),
    (8, "Argonian"),
];

/// `PROVINCE_NAMES`: the place each people is from.
pub fn province_name(key: &str) -> &'static str {
    match key {
        "Breton" => "High Rock",
        "Redguard" => "Hammerfell",
        "Nord" => "Skyrim",
        "DarkElf" => "Morrowind",
        "HighElf" => "Sumurset Isle",
        "WoodElf" => "Valenwood",
        "Khajiit" => "Elsweyr",
        "Argonian" => "Black Marsh",
        _ => "Imperial Province",
    }
}

/// One traced province: its race id (0 the inert Imperial Province), key, name, rings, label point, how far its
/// label sits from its edge, and its pixels.
#[derive(Debug, Clone, PartialEq)]
pub struct ProvinceShape {
    pub id: u8,
    pub key: &'static str,
    pub name: &'static str,
    pub inert: bool,
    pub rings: Vec<Vec<(i32, i32)>>,
    pub label: (f64, f64),
    pub clearance: i32,
    pub pixels: usize,
}

impl ProvinceShape {
    /// The rings as the JS's SVG path.
    pub fn d(&self) -> String {
        self.rings
            .iter()
            .map(|r| format!("M{}Z", r.iter().map(|(x, y)| format!("{x} {y}")).collect::<Vec<_>>().join("L")))
            .collect()
    }
}

/// `traceMask`: the mask's outline as rings (the inside on the left of each), corners only.
pub fn trace_mask(inside: &[bool], w: usize, h: usize) -> Vec<Vec<(i32, i32)>> {
    // the edges from each corner, in the order the JS Map first saw each corner
    let mut order: Vec<(i32, i32)> = Vec::new();
    let mut edges: std::collections::HashMap<(i32, i32), Vec<(i32, i32)>> = std::collections::HashMap::new();
    let mut push = |a: (i32, i32), b: (i32, i32)| {
        edges
            .entry(a)
            .or_insert_with(|| {
                order.push(a);
                Vec::new()
            })
            .push(b);
    };
    let at = |x: usize, y: usize| inside[y * w + x];
    for y in 0..h {
        for x in 0..w {
            if !at(x, y) {
                continue;
            }
            let (xi, yi) = (x as i32, y as i32);
            if y == 0 || !at(x, y - 1) {
                push((xi + 1, yi), (xi, yi));
            }
            if x == 0 || !at(x - 1, y) {
                push((xi, yi), (xi, yi + 1));
            }
            if y == h - 1 || !at(x, y + 1) {
                push((xi, yi + 1), (xi + 1, yi + 1));
            }
            if x == w - 1 || !at(x + 1, y) {
                push((xi + 1, yi + 1), (xi + 1, yi));
            }
        }
    }
    let mut loops: Vec<Vec<(i32, i32)>> = Vec::new();
    for start in order {
        while let Some(mut cur) = edges.get_mut(&start).and_then(Vec::pop) {
            let mut lp = vec![start];
            for _ in 0..w * h * 4 {
                lp.push(cur);
                if cur == start {
                    break;
                }
                match edges.get_mut(&cur).and_then(Vec::pop) {
                    Some(n) => cur = n,
                    None => break,
                }
            }
            loops.push(lp);
        }
    }
    let mut out = Vec::new();
    for lp in loops {
        if lp.len() < 4 {
            continue;
        }
        let mut pts = vec![lp[0]];
        for i in 1..lp.len() - 1 {
            let p = pts[pts.len() - 1];
            let (c, n) = (lp[i], lp[i + 1]);
            let straight = (p.0 == c.0 && c.0 == n.0) || (p.1 == c.1 && c.1 == n.1);
            if !straight {
                pts.push(c);
            }
        }
        out.push(pts);
    }
    out
}

/// `labelPoint`: the pixel farthest (chamfer distance) from the mask's edge, its centre, and that distance; ties
/// keep the last found scanning up from the bottom right.
pub fn label_point(inside: &[bool], w: usize, h: usize) -> (f64, f64, i32) {
    const BIG: i32 = 1 << 20;
    let mut d: Vec<i32> = inside.iter().map(|&v| if v { BIG } else { 0 }).collect();
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            if d[i] == 0 {
                continue;
            }
            let mut b = d[i];
            if y > 0 {
                b = b.min(d[i - w] + 1);
            }
            if x > 0 {
                b = b.min(d[i - 1] + 1);
            }
            if y > 0 && x > 0 {
                b = b.min(d[i - w - 1] + 1);
            }
            if y > 0 && x < w - 1 {
                b = b.min(d[i - w + 1] + 1);
            }
            d[i] = b;
        }
    }
    let (mut bx, mut by, mut bd) = (0, 0, -1);
    for y in (0..h).rev() {
        for x in (0..w).rev() {
            let i = y * w + x;
            if d[i] == 0 {
                continue;
            }
            let mut b = d[i];
            if y < h - 1 {
                b = b.min(d[i + w] + 1);
            }
            if x < w - 1 {
                b = b.min(d[i + 1] + 1);
            }
            if y < h - 1 && x < w - 1 {
                b = b.min(d[i + w + 1] + 1);
            }
            if y < h - 1 && x > 0 {
                b = b.min(d[i + w - 1] + 1);
            }
            d[i] = b;
            if b > bd {
                (bd, bx, by) = (b, x, y);
            }
        }
    }
    (bx as f64 + 0.5, by as f64 + 0.5, bd)
}

/// `seaIndices`: a palette index is sea where its blue beats its red and green by more than 8.
pub fn sea_indices(palette: &dyn Fn(u8) -> [u8; 3]) -> [bool; 256] {
    let mut sea = [false; 256];
    for (i, s) in sea.iter_mut().enumerate() {
        let [r, g, b] = palette(i as u8);
        *s = b as i32 > r as i32 + 8 && b as i32 > g as i32 + 8;
    }
    sea
}

/// `inlandRemainder`: the largest patch of land no race claims that does not touch the map's edge.
pub fn inland_remainder(
    data: &[u8],
    w: usize,
    h: usize,
    picture: &[u8],
    sea: &[bool; 256],
) -> Option<(Vec<bool>, usize)> {
    if picture.is_empty() || picture.len() != data.len() {
        return None;
    }
    let open: Vec<bool> = (0..w * h).map(|i| data[i] == 0 && !sea[picture[i] as usize]).collect();
    let mut seen = vec![false; w * h];
    let mut best: Option<Vec<usize>> = None;
    for start in 0..w * h {
        if !open[start] || seen[start] {
            continue;
        }
        let (mut stack, mut cells, mut edge) = (vec![start], Vec::new(), false);
        seen[start] = true;
        while let Some(i) = stack.pop() {
            cells.push(i);
            let (x, y) = (i % w, i / w);
            if x == 0 || y == 0 || x == w - 1 || y == h - 1 {
                edge = true;
            }
            let near = [
                (x > 0).then(|| i - 1),
                (x < w - 1).then(|| i + 1),
                (y > 0).then(|| i - w),
                (y < h - 1).then(|| i + w),
            ];
            for k in near.into_iter().flatten() {
                if open[k] && !seen[k] {
                    seen[k] = true;
                    stack.push(k);
                }
            }
        }
        if edge || best.as_ref().is_some_and(|b| cells.len() <= b.len()) {
            continue;
        }
        best = Some(cells);
    }
    let best = best?;
    let mut mask = vec![false; w * h];
    for &i in &best {
        mask[i] = true;
    }
    Some((mask, best.len()))
}

/// `traceProvinces`: every race's province found in `data` (the map's race index per pixel), the inland remainder
/// first when the map's picture and palette are given.
pub fn trace_provinces(data: &[u8], w: usize, h: usize, picture: Option<(&[u8], &[bool; 256])>) -> Vec<ProvinceShape> {
    let mut out = Vec::new();
    if data.is_empty() {
        return out;
    }
    for (id, key) in RACES {
        let inside: Vec<bool> = data.iter().map(|&v| v == id).collect();
        let pixels = inside.iter().filter(|&&v| v).count();
        if pixels == 0 {
            continue;
        }
        let (lx, ly, clearance) = label_point(&inside, w, h);
        out.push(ProvinceShape {
            id,
            key,
            name: province_name(key),
            inert: false,
            rings: trace_mask(&inside, w, h),
            label: (lx, ly),
            clearance,
            pixels,
        });
    }
    if let Some((mask, pixels)) = picture.and_then(|(p, sea)| inland_remainder(data, w, h, p, sea)) {
        let (lx, ly, clearance) = label_point(&mask, w, h);
        out.insert(
            0,
            ProvinceShape {
                id: 0,
                key: "Imperial",
                name: "Imperial Province",
                inert: true,
                rings: trace_mask(&mask, w, h),
                label: (lx, ly),
                clearance,
                pixels,
            },
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn traces_match_the_js() {
        // the JS's answer for this map (node, src/ui/provinceMap.js traceProvinces)
        let (w, h) = (8, 6);
        let mut data = vec![0u8; w * h];
        for y in 0..4 {
            for x in 0..4 {
                data[y * w + x] = 1;
            }
        }
        data[w + 1] = 0;
        for y in 2..6 {
            data[y * w + 6] = 3;
        }
        data[5 * w + 5] = 3;
        let p = trace_provinces(&data, w, h, None);
        assert_eq!(p.len(), 2);
        assert_eq!(p[0].d(), "M1 0L0 0L0 4L4 4L4 0ZM1 1L2 1L2 2L1 2Z");
        assert_eq!((p[0].label, p[0].clearance, p[0].pixels), ((3.5, 3.5), 1, 15));
        assert_eq!(p[1].d(), "M7 2L6 2L6 5L5 5L5 6L7 6Z");
        assert_eq!((p[1].label, p[1].clearance, p[1].pixels, p[1].name), ((6.5, 5.5), 1, 5, "Skyrim"));
    }

    #[test]
    fn the_inland_remainder_is_the_land_off_the_edge() {
        let (w, h) = (5, 5);
        let data = vec![0u8; w * h];
        let mut pic = vec![1u8; w * h];
        pic[12] = 2; // land in the middle, sea round it
        let sea = sea_indices(&|i| if i == 1 { [0, 0, 200] } else { [100, 100, 100] });
        let p = trace_provinces(&data, w, h, Some((&pic, &sea)));
        assert_eq!(p.len(), 1);
        assert!(p[0].inert);
        assert_eq!((p[0].pixels, p[0].label), (1, (2.5, 2.5)));
    }
}
