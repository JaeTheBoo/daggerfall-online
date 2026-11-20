//! The gathering host's display side (src/scenes/gatherHost.js): which node the crosshair is on, the nodes the compass
//! and the glow mark, the Overworld's group marks, the act's hold on the mouse, and the lines the HUD says. The yields,
//! the plans, the acts' outcomes and the counting are the server's and the profession law's (dfo-trades); the words a
//! profession or a material is called by come in through the caller's closures.
// `!(a < b)` keeps the JS's NaN arm: a NaN distance is not within the line.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use dfo_motor::jsmath;

/// NODE_REACH: player/activate.js DEFAULT_ACTIVATION_DISTANCE, 128 units (metres).
pub const NODE_REACH: f64 = 128.0 * 0.025;
/// A node within this many degrees of the crosshair is aimed at.
pub const NODE_AIM_DEG: f64 = 12.0;
/// The ranks a banner marks.
pub const BANNER_RANKS: [u32; 4] = [25, 50, 75, 100];
/// A press the cast passed on is handed back within this long (ms).
pub const CAST_HANDBACK_MS: f64 = 1000.0;
/// The compass marks nodes within this many metres, the nearest NODE_MARK_MAX of them.
pub const NODE_MARK_M: f64 = 150.0;
pub const NODE_MARK_MAX: usize = 16;
/// A node's glow footprint where its kind names none: metres across and up.
pub const NODE_MARK_SIZE: MarkSize = MarkSize { w: 1.8, h: 1.3, reach: None };
/// The Overworld's groups: within GROUP_M of the player, the nearest GROUP_MAX, read again every GROUP_REFRESH_MS.
pub const GROUP_M: f64 = 3000.0;
pub const GROUP_MAX: usize = 12;
pub const GROUP_REFRESH_MS: f64 = 500.0;
/// A group's mark stands this far over its node (m).
pub const GROUP_LIFT_M: f64 = 2.0;
/// The stood pixels walked for the marks: those within this many metres.
pub const MARK_WALK_M: f64 = 256.0;
/// The Overworld marks this many single nodes (a Prospector's veins) beside the groups.
pub const OW_ONE_MAX: usize = 24;
/// The over-weight line is said at most once in this long (ms).
pub const OVER_SAID_MS: f64 = 10_000.0;
/// The day's chip stays this long after an act or a look (s).
pub const CHIP_S: f64 = 6.0;
/// A node's aim point sits this far up its base where its kind names no lift.
pub const DEFAULT_LIFT: f64 = 0.3;

pub const ACT_STOPPED_LINE: &str = "The gathering stopped early. Nothing was taken.";
pub const ACT_GONE_LINE: &str = "This spot is gone for now, so the gathering stopped. Nothing was taken.";
pub const KEPT_LINE: &str = "The counting-house is slow to answer. Your gathering is kept and will be counted.";
pub const KEPT_SIGNED_OUT_LINE: &str =
    "You are signed out. Your gathering is kept for ten minutes, and counted once you sign in.";
pub const LAPSED_LINE: &str = "A gathering the counting-house never answered has lapsed and was not counted.";

/// A mark's footprint about a node's base (`w` across, `h` up) and how far off it is marked.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MarkSize {
    pub w: f64,
    pub h: f64,
    pub reach: Option<f64>,
}

/// What an act needs of the mouse (ACT_POINTER).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pointer {
    /// The cursor is held free (the Basket's glints stand about the crosshair).
    Cursor,
    /// The look aims the act: a freed cursor is taken back.
    Look,
}

/// `actPointer`: what an act's machine (`kind`) needs of the mouse, or None. A gently played act needs nothing, but
/// the net's throw still lands where the look sends it.
pub fn act_pointer(kind: &str, gentle: bool) -> Option<Pointer> {
    if gentle && kind != "fish" {
        return None;
    }
    match kind {
        "basket" => Some(Pointer::Cursor),
        "mine" | "trace" | "fish" => Some(Pointer::Look),
        _ => None,
    }
}

/// `groupLabel`: a group's words, the profession's name and its count today ("Mining ×5").
pub fn group_label(profession_name: &str, n: usize) -> String {
    format!("{profession_name} \u{d7}{n}")
}

/// What a kind's plan says (the parts `needLine` reads).
#[derive(Clone, Debug, Default)]
pub struct PlanWords<'a> {
    pub ready: bool,
    pub rest: Option<&'a str>,
    pub verb: &'a str,
    /// The rank the node needs, when a rank is what is short.
    pub needs_rank: Option<i64>,
    pub profession_name: &'a str,
}

/// `needLine`: what E says at a node that cannot be worked, with the player's own rank where a rank is short.
pub fn need_line(plan: Option<&PlanWords>, own_rank: impl Fn() -> i64) -> String {
    let Some(p) = plan else { return String::new() };
    let rest = match p.rest {
        Some(r) if !p.ready && !r.is_empty() => r,
        _ => return String::new(),
    };
    if rest == "being counted" {
        return "That gathering is being counted.".into();
    }
    let own = match p.needs_rank {
        Some(_) => format!(" - your {} is {}", p.profession_name, own_rank()),
        None => String::new(),
    };
    format!("{}: {rest}{own}", p.verb)
}

/// A harvest's goods, as `storesLine` reads them.
#[derive(Clone, Debug, Default)]
pub struct Goods<'a> {
    pub qty: f64,
    pub material: &'a str,
    pub gem: Option<&'a str>,
    pub extra: Option<&'a str>,
    pub extra_qty: f64,
}

/// `storesLine`: a harvest's goods in one line. `label(key, n)` is profItems.js materialCountLabel; `where_words` is
/// bagLaw.js goodsWhere's line; `extra_stored` its extraStored (a body's meat went to the Stores, the rest to the bag).
pub fn stores_line(d: &Goods, label: impl Fn(&str, f64) -> String, where_words: &str, extra_stored: bool) -> String {
    let mut goods = vec![format!("{} {}", js_num(d.qty), label(d.material, d.qty))];
    if let Some(gem) = d.gem.filter(|g| !g.is_empty()) {
        let g = label(gem, 1.0);
        let an = g.chars().next().is_some_and(|c| "aeiouAEIOU".contains(c));
        goods.push(format!("{} {g}", if an { "an" } else { "a" }));
    }
    let xn = if d.extra_qty.is_finite() && d.extra_qty != 0.0 { d.extra_qty } else { 1.0 };
    let extra = d
        .extra
        .filter(|e| !e.is_empty())
        .map(|e| format!("{}{}", if xn > 1.0 { format!("{} ", js_num(xn)) } else { String::new() }, label(e, xn)));
    let stored = extra.is_some() && extra_stored;
    if let (Some(e), false) = (&extra, stored) {
        goods.push(e.clone());
    }
    let said = and_list(&goods);
    let tail = match (&extra, stored) {
        (Some(e), true) => format!(", and {e} to your Stores"),
        _ => String::new(),
    };
    format!("+{said} {where_words}{tail}")
}

/// `leftWords`: what a carried harvest left where it was gathered ("1 Ruby and 2 Oak Logs"). `lost` is the answer's
/// `put.lost`, or the harvest's own material and `put.left` where it names none.
pub fn left_words(lost: &[(&str, f64)], label: impl Fn(&str, f64) -> String) -> String {
    let parts: Vec<String> = lost.iter().map(|(k, n)| format!("{} {}", js_num(*n), label(k, *n))).collect();
    and_list(&parts)
}

/// `storesWhereLine`: where the Stores are, said with a session's first harvest; `carry_line` is bagLaw.js
/// BAG_WORDS.where, said instead when the goods went into the bag.
pub fn stores_where_line(key: Option<&str>, carrying: bool, carry_line: &str) -> String {
    if carrying {
        return carry_line.into();
    }
    let k = key.filter(|k| !k.is_empty()).map(|k| format!(" {k} opens your Professions.")).unwrap_or_default();
    format!("Gathered goods go straight to your Stores, under Holdings in the pause menu.{k}")
}

/// `wrapDeg`: an angle in (-180, 180].
pub fn wrap_deg(d: f64) -> f64 {
    let mut x = d % 360.0;
    if x > 180.0 {
        x -= 360.0;
    }
    if x <= -180.0 {
        x += 360.0;
    }
    x
}

/// `aimAt`: where the crosshair is on a node's face, the view's bearing from the node's centre in degrees: `yaw` to the
/// right, `pitch` up. `view` is the view's (yaw, pitch) in degrees.
pub fn aim_at(eye: [f64; 3], at: [f64; 3], view: (f64, f64)) -> (f64, f64) {
    let (dx, dy, dz) = (at[0] - eye[0], at[1] - eye[1], at[2] - eye[2]);
    let yaw = (jsmath::atan2(dx, dz) * 180.0) / std::f64::consts::PI;
    let pitch = (jsmath::atan2(dy, jsmath::hypot2(dx, dz)) * 180.0) / std::f64::consts::PI;
    (wrap_deg(view.0 - yaw), view.1 - pitch)
}

/// A node `findTarget` weighs: its aim point in the scene (its base plus its lift), how high its glow stands (the
/// kind's mark `h`), its reach, whether it is loose (a body: reached by straight distance) and whether it yields to
/// any other node in the cone (a cast).
#[derive(Clone, Copy, Debug)]
pub struct Aimable {
    pub at: [f64; 3],
    pub lift: f64,
    pub mark_h: f64,
    pub reach: f64,
    pub loose: bool,
    pub yields: bool,
}

/// One node in the aim cone, as `findTarget` sorts them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seen {
    pub index: usize,
    pub ang: f64,
    /// Where the look's ray meets the node's upright (the point the clear-sight ray goes to).
    pub at: [f64; 3],
    /// The node's bearing below or above the eye, degrees.
    pub pitch: f64,
}

/// `findTarget`'s cone: the nodes in reach within NODE_AIM_DEG of the look, a node that yields last, then nearest the
/// look first. The host takes the first whose clear-sight ray (eye to `at`) its collider lets through.
pub fn aim_cone(eye: [f64; 3], dir: [f64; 3], nodes: &[Aimable]) -> Vec<Seen> {
    let dl = match jsmath::hypot3(dir[0], dir[1], dir[2]) {
        l if l != 0.0 && !l.is_nan() => l,
        _ => 1.0,
    };
    let mut seen = Vec::new();
    for (index, n) in nodes.iter().enumerate() {
        let w = n.at;
        let (dx, dy, dz) = (w[0] - eye[0], w[1] - eye[1], w[2] - eye[2]);
        let r = n.reach;
        let out = if n.loose { jsmath::hypot3(dx, dy, dz) > r } else { jsmath::hypot2(dx, dz) > r || dy.abs() > r };
        if out {
            continue;
        }
        let top = jsmath::max(n.lift, n.mark_h);
        let run = dir[0] * dx + dir[2] * dz;
        let up = if run > 0.0 {
            jsmath::max(dy - n.lift, jsmath::min(dy - n.lift + top, (dir[1] * (dx * dx + dz * dz)) / run))
        } else {
            dy
        };
        let d = match jsmath::hypot3(dx, up, dz) {
            l if l != 0.0 && !l.is_nan() => l,
            _ => 1.0,
        };
        let cos = (dx * dir[0] + up * dir[1] + dz * dir[2]) / (d * dl);
        let ang = jsmath::max(-1.0, jsmath::min(1.0, cos)).acos() * (180.0 / std::f64::consts::PI);
        if ang < NODE_AIM_DEG {
            let pitch = jsmath::atan2(dy, jsmath::hypot2(dx, dz)) * (180.0 / std::f64::consts::PI);
            seen.push((n.yields, Seen { index, ang, at: [w[0], eye[1] + up, w[2]], pitch }));
        }
    }
    seen.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.ang.partial_cmp(&b.1.ang).unwrap_or(std::cmp::Ordering::Equal)));
    seen.into_iter().map(|(_, s)| s).collect()
}

/// A node offered to the marks: its base in the scene and its kind's mark (None: never marked).
#[derive(Clone, Copy, Debug)]
pub struct MarkCandidate {
    pub at: [f64; 3],
    pub mark: Option<MarkSize>,
}

/// One compass and glow mark: the candidate's index, its base, footprint, ground distance and reach.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NodeMark {
    pub index: usize,
    pub at: [f64; 3],
    pub w: f64,
    pub h: f64,
    pub d: f64,
    pub reach: f64,
}

/// `marks`: the nodes standing within their reach of `pos` on the ground, nearest first, at most `max` (NODE_MARK_MAX,
/// or a kind's wider `markReach`).
pub fn node_marks(pos: [f64; 3], nodes: &[MarkCandidate], max: usize) -> Vec<NodeMark> {
    let mut out: Vec<NodeMark> = nodes
        .iter()
        .enumerate()
        .filter_map(|(index, n)| {
            let m = n.mark?;
            let reach = m.reach.unwrap_or(NODE_MARK_M);
            let d = jsmath::hypot2(n.at[0] - pos[0], n.at[2] - pos[2]);
            (d <= reach).then_some(NodeMark { index, at: n.at, w: m.w, h: m.h, d, reach })
        })
        .collect();
    out.sort_by(|a, b| a.d.partial_cmp(&b.d).unwrap_or(std::cmp::Ordering::Equal));
    out.truncate(max);
    out
}

/// A node offered to the Overworld's groups: its pixel, that pixel's translation now, its place in the pixel, its
/// profession, its key, and `one` - the words its kind marks it alone by (a Prospector's vein), or None.
#[derive(Clone, Debug)]
pub struct GroupNode {
    pub pixel: (i32, i32),
    pub translation: [f64; 3],
    pub local: [f64; 3],
    pub profession: String,
    pub key: String,
    pub one: Option<String>,
}

/// One Overworld mark: `gather:<pixel>:<profession>` for a group, `gather:one:<node key>` for a single node.
#[derive(Clone, Debug, PartialEq)]
pub struct GroupMark {
    pub key: String,
    pub at: [f64; 3],
    pub label: String,
    /// `gather <profession>`: the mark's kind (its colour is the profession's compass colour, ui/nodeMarks.js).
    pub kind: String,
    pub profession: String,
    /// How far off, km.
    pub dist: f64,
}

/// `overworldGroups`: each profession's nodes on a stood pixel as one mark at the node nearest their middle, with
/// their count; the nearest GROUP_MAX within GROUP_M, then the nearest OW_ONE_MAX single nodes. Every other single node
/// rides its pixel's group. `name(profession)` is professionLaw.js professionName. The marks stand GROUP_LIFT_M over
/// their node, placed by the translation each node carries.
pub fn overworld_groups(pos: [f64; 3], nodes: &[GroupNode], name: impl Fn(&str) -> String) -> Vec<GroupMark> {
    struct Group<'a> {
        key: String,
        profession: &'a str,
        nodes: Vec<&'a GroupNode>,
        x: f64,
        z: f64,
    }
    let mut groups: Vec<Group> = Vec::new();
    let mut ones: Vec<(f64, &GroupNode, GroupMark)> = Vec::new();
    let mut joined: Vec<&GroupNode> = Vec::new();
    for n in nodes {
        if let Some(one) = &n.one {
            let d = jsmath::hypot2(n.local[0] + n.translation[0] - pos[0], n.local[2] + n.translation[2] - pos[2]);
            ones.push((
                d,
                n,
                GroupMark {
                    key: format!("gather:one:{}", n.key),
                    at: [0.0; 3],
                    label: one.clone(),
                    kind: format!("gather {}", n.profession),
                    profession: n.profession.clone(),
                    dist: d / 1000.0,
                },
            ));
        } else {
            joined.push(n);
        }
    }
    ones.sort_by(|a, b| {
        a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal).then_with(|| {
            if a.2.key < b.2.key {
                std::cmp::Ordering::Less
            } else {
                std::cmp::Ordering::Greater
            }
        })
    });
    let mut kept = 0;
    while kept < ones.len() && kept < OW_ONE_MAX && ones[kept].0 <= GROUP_M {
        kept += 1;
    }
    // The ones past the kept rejoin their pixel's group, after the others, in their sorted order (the JS's splice).
    let rejoin: Vec<&GroupNode> = ones[kept..].iter().map(|o| o.1).collect();
    ones.truncate(kept);
    for n in joined.into_iter().chain(rejoin) {
        let key = format!("{},{}:{}", n.pixel.0, n.pixel.1, n.profession);
        let g = match groups.iter().position(|g| g.key == key) {
            Some(i) => &mut groups[i],
            None => {
                groups.push(Group { key, profession: &n.profession, nodes: Vec::new(), x: 0.0, z: 0.0 });
                groups.last_mut().unwrap()
            }
        };
        g.nodes.push(n);
        g.x += n.local[0];
        g.z += n.local[2];
    }
    let mut all: Vec<(f64, GroupMark, [f64; 3], [f64; 3])> = Vec::new();
    for g in &groups {
        let len = g.nodes.len() as f64;
        let (cx, cz) = (g.x / len, g.z / len);
        let mut at = g.nodes[0];
        let mut best = f64::INFINITY;
        for n in &g.nodes {
            let e = jsmath::hypot2(n.local[0] - cx, n.local[2] - cz);
            if e < best {
                best = e;
                at = n;
            }
        }
        let tr = at.translation;
        let d = jsmath::hypot2(at.local[0] + tr[0] - pos[0], at.local[2] + tr[2] - pos[2]);
        if !(d <= GROUP_M) {
            continue;
        }
        let mark = GroupMark {
            key: format!("gather:{}", g.key),
            at: [0.0; 3],
            label: group_label(&name(g.profession), g.nodes.len()),
            kind: format!("gather {}", g.profession),
            profession: g.profession.to_string(),
            dist: d / 1000.0,
        };
        all.push((d, mark, at.local, tr));
    }
    all.sort_by(|a, b| {
        a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal).then_with(|| {
            if a.1.key < b.1.key {
                std::cmp::Ordering::Less
            } else {
                std::cmp::Ordering::Greater
            }
        })
    });
    all.truncate(GROUP_MAX);
    let lifted = |local: [f64; 3], tr: [f64; 3]| [local[0] + tr[0], local[1] + tr[1] + GROUP_LIFT_M, local[2] + tr[2]];
    let mut out: Vec<GroupMark> = all
        .into_iter()
        .map(|(_, mut m, local, tr)| {
            m.at = lifted(local, tr);
            m
        })
        .collect();
    out.extend(ones.into_iter().map(|(_, n, mut m)| {
        m.at = lifted(n.local, n.translation);
        m
    }));
    out
}

/// "a, b and c": the JS's `slice(0, -1).join(', ') and last`.
fn and_list(parts: &[String]) -> String {
    match parts {
        [] => String::new(),
        [one] => one.clone(),
        [head @ .., last] => format!("{} and {last}", head.join(", ")),
    }
}

/// A count as the JS prints it in a template (an integer without a decimal point).
fn js_num(n: f64) -> String {
    if n.fract() == 0.0 && n.abs() < 1e21 {
        format!("{}", n as i64)
    } else {
        format!("{n}")
    }
}
