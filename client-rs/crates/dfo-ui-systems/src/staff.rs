//! The staff view's tags over players (the display side of `src/scenes/staffViewHost.js`): tags near one another on
//! the screen merged into one box (a count's chip), the words under a tag's name, and the key a dismissed flag is kept
//! by. Which players carry a flag, what the panel's worker says and who may see the view are the service's; the tag
//! plates themselves are drawn by the staff tags overlay.

/// `STAFF_TAGS_MAX`, `STAFF_OW_TAGS_MAX`: the tags at most in a town (the pose fan's cap) and in the Overworld.
pub const STAFF_OW_TAGS_MAX: usize = 256;
/// `STAFF_TAGS_ASK_MS`: how often the panel's flags are asked again while the view is on (ms).
pub const STAFF_TAGS_ASK_MS: f64 = 60_000.0;
/// `STAFF_FIND_WAIT_MS`: how long a tag's click waits for the hub's search (ms).
pub const STAFF_FIND_WAIT_MS: f64 = 5000.0;
/// `STAFF_LINES_MAX`: an Admin's monster lines at most, a frame.
pub const STAFF_LINES_MAX: usize = 200;
/// `STAFF_CROWD_PX`: tags this near one another on the screen are one box (px).
pub const STAFF_CROWD_PX: f64 = 28.0;
/// `STAFF_TAG_HEAD_M`: a tag stands this far over a player's feet (m).
pub const STAFF_TAG_HEAD_M: f64 = 2.1;
/// `DISMISSED_FLAGS_MAX`: the most dismissed flags one device keeps.
pub const DISMISSED_FLAGS_MAX: usize = 500;

/// A tag's member: its id, the name and the words under it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TagMember {
    pub id: String,
    pub name: String,
    pub line: String,
}

/// A box on the screen: a lone tag or a crowd's chip (`key` "crowd:<lead id>"), centred over `x`, its bottom on `y`.
#[derive(Clone, Debug, PartialEq)]
pub struct TagGroup {
    pub key: String,
    pub x: f64,
    pub y: f64,
    pub members: Vec<TagMember>,
}

// A tag's box as src/ui/staffTags.js draws it (12 px pixel font, padded plate), estimated, never measured.
const TAG_CHAR_PX: f64 = 7.0;
const TAG_LINE_PX: f64 = 15.0;
const TAG_PAD_PX: f64 = 12.0;
const CROWD_WORDS_CHARS: f64 = 13.0;

fn chars(s: &str) -> f64 {
    s.encode_utf16().count() as f64
}

fn tag_box(g: &TagGroup) -> (f64, f64) {
    if g.members.len() > 1 {
        let digits = g.members.len().to_string().len() as f64;
        return (TAG_CHAR_PX * (digits + CROWD_WORDS_CHARS) + TAG_PAD_PX, TAG_LINE_PX + 6.0);
    }
    let m = &g.members[0];
    let lines = if m.line.is_empty() { 1.0 } else { 2.0 };
    (TAG_CHAR_PX * chars(&m.name).max(chars(&m.line)) + TAG_PAD_PX, TAG_LINE_PX * lines + 6.0)
}

fn touching(a: &TagGroup, b: &TagGroup) -> bool {
    let (aw, ah) = tag_box(a);
    let (bw, bh) = tag_box(b);
    (a.x - b.x).abs() * 2.0 < aw + bw && (a.y - ah / 2.0 - (b.y - bh / 2.0)).abs() * 2.0 < ah + bh
}

/// `crowded`: tags (screen point, member) in the order given, the nearest first: each joins the first box within
/// STAFF_CROWD_PX, then boxes that would still touch merge into the one that leads until none does.
pub fn crowded(tagged: Vec<([f64; 2], TagMember)>) -> Vec<TagGroup> {
    let mut groups: Vec<TagGroup> = Vec::new();
    for (p, m) in tagged {
        match groups.iter_mut().find(|o| (o.x - p[0]).hypot(o.y - p[1]) <= STAFF_CROWD_PX) {
            Some(g) => g.members.push(m),
            None => groups.push(TagGroup { key: m.id.clone(), x: p[0], y: p[1], members: vec![m] }),
        }
    }
    let mut merged = true;
    while merged {
        merged = false;
        let mut i = 0;
        while i < groups.len() {
            let mut j = i + 1;
            while j < groups.len() {
                if touching(&groups[i], &groups[j]) {
                    let g = groups.remove(j);
                    groups[i].members.extend(g.members);
                    merged = true;
                } else {
                    j += 1;
                }
            }
            i += 1;
        }
    }
    for g in &mut groups {
        if g.members.len() > 1 {
            g.key = format!("crowd:{}", g.key);
        }
    }
    groups
}

/// A player's flag from the panel: its level (None: none), why, and whether the account is watched.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StaffFlag {
    pub level: Option<String>,
    pub why: String,
    pub watch: bool,
}

/// `staffTagWords`: the words under a tag's name: the flag's reason, WATCH, the monsters near, concealed.
pub fn staff_tag_words(flag: Option<&StaffFlag>, monsters: u32, concealed: bool) -> String {
    let mut out: Vec<String> = Vec::new();
    if let Some(f) = flag {
        if f.level.as_deref().is_some_and(|l| !l.is_empty()) && !f.why.is_empty() {
            out.push(f.why.clone());
        }
        if f.watch {
            out.push("WATCH".into());
        }
    }
    if monsters > 0 {
        out.push(format!("{monsters} monster{}", if monsters == 1 { "" } else { "s" }));
    }
    if concealed {
        out.push("concealed".into());
    }
    out.join(" · ")
}

/// `staffFlagKey`: what a flag says as one string; a dismissal holds while it says the same.
pub fn staff_flag_key(f: &StaffFlag) -> String {
    format!("{}|{}|{}", f.level.as_deref().unwrap_or(""), u8::from(f.watch), f.why)
}

/// The line said when a tag's click finds no account (`name` empty: unnamed).
pub fn no_account_text(name: &str) -> String {
    if name.is_empty() {
        "Staff view: no account found for that player - not followed.".into()
    } else {
        format!("Staff view: no account found for {name} - not followed.")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(id: &str, name: &str) -> TagMember {
        TagMember { id: id.into(), name: name.into(), line: String::new() }
    }

    #[test]
    fn near_tags_merge_into_a_chip() {
        let g = crowded(vec![
            ([100.0, 100.0], m("a", "Ada")),
            ([110.0, 100.0], m("b", "Bo")),
            ([400.0, 100.0], m("c", "Cy")),
        ]);
        assert_eq!(g.len(), 2);
        assert_eq!(g[0].key, "crowd:a");
        assert_eq!(g[1].key, "c");
        let f = StaffFlag { level: Some("red".into()), why: "gold".into(), watch: true };
        assert_eq!(staff_tag_words(Some(&f), 1, true), "gold · WATCH · 1 monster · concealed");
        assert_eq!(staff_flag_key(&f), "red|1|gold");
    }
}
