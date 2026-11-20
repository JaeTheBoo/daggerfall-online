//! src/scenes/staffViewHost.js's rules: the staff view's tag words and how near tags merge into one box.

/// `STAFF_CROWD_PX`: tags this near on the screen start as one box.
pub const STAFF_CROWD_PX: f64 = 28.0;
const TAG_CHAR_PX: f64 = 7.0;
const TAG_LINE_PX: f64 = 15.0;
const TAG_PAD_PX: f64 = 12.0;
const CROWD_WORDS_CHARS: f64 = 13.0;

/// `staffTagWords`: a tag's words - the flag's reason (where it has a level), WATCH, the monsters and concealed.
pub fn staff_tag_words(flag_why: Option<&str>, watch: bool, monsters: f64, concealed: bool) -> String {
    let n = crate::js::number_to_string(monsters);
    let m =
        if monsters > 0.0 { format!("{n} monster{}", if monsters == 1.0 { "" } else { "s" }) } else { String::new() };
    [flag_why.unwrap_or(""), if watch { "WATCH" } else { "" }, &m, if concealed { "concealed" } else { "" }]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" \u{b7} ")
}

/// A tag for `crowded`: the member's id, name and words, at screen point (x, y).
#[derive(Clone, Debug, PartialEq)]
pub struct StaffTag {
    pub id: String,
    pub name: String,
    pub line: String,
    pub x: f64,
    pub y: f64,
}

/// A box of tags: its key (`crowd:<id>` for several), where it stands and its members (indexes into the tags).
#[derive(Clone, Debug, PartialEq)]
pub struct TagGroup {
    pub key: String,
    pub x: f64,
    pub y: f64,
    pub members: Vec<usize>,
}

fn utf16_len(s: &str) -> f64 {
    s.encode_utf16().count() as f64
}

fn tag_box(g: &TagGroup, tags: &[StaffTag]) -> (f64, f64) {
    if g.members.len() > 1 {
        let digits = g.members.len().to_string().len() as f64;
        return (TAG_CHAR_PX * (digits + CROWD_WORDS_CHARS) + TAG_PAD_PX, TAG_LINE_PX + 6.0);
    }
    let m = &tags[g.members[0]];
    let lines = if m.line.is_empty() { 1.0 } else { 2.0 };
    (TAG_CHAR_PX * utf16_len(&m.name).max(utf16_len(&m.line)) + TAG_PAD_PX, TAG_LINE_PX * lines + 6.0)
}

fn touching(a: &TagGroup, b: &TagGroup, tags: &[StaffTag]) -> bool {
    let (aw, ah) = tag_box(a, tags);
    let (bw, bh) = tag_box(b, tags);
    (a.x - b.x).abs() * 2.0 < aw + bw && (a.y - ah / 2.0 - (b.y - bh / 2.0)).abs() * 2.0 < ah + bh
}

/// `crowded`: tags within `STAFF_CROWD_PX` as one box (in the order given), then every box that would still touch
/// merged into the one that leads, until none does.
pub fn crowded(tags: &[StaffTag]) -> Vec<TagGroup> {
    let mut groups: Vec<TagGroup> = Vec::new();
    for (i, t) in tags.iter().enumerate() {
        match groups.iter_mut().find(|g| crate::js::jsmath::hypot2(g.x - t.x, g.y - t.y) <= STAFF_CROWD_PX) {
            Some(g) => g.members.push(i),
            None => groups.push(TagGroup { key: t.id.clone(), x: t.x, y: t.y, members: vec![i] }),
        }
    }
    let mut merged = true;
    while merged {
        merged = false;
        let mut i = 0;
        while i < groups.len() {
            let mut j = i + 1;
            while j < groups.len() {
                if touching(&groups[i], &groups[j], tags) {
                    let gone = groups.remove(j);
                    groups[i].members.extend(gone.members);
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
