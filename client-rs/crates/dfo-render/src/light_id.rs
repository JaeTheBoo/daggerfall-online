//! Port of src/render/lightId.js: a light is somebody's light. A frame's light list holds each light's place and
//! range (a vec4) and, beside it, its identity, so the shadow pass can tell a light that moved from a new one. The
//! identity is the producer's record's: named the first time it is packed, kept while the record lives, and taken
//! over on purpose by a copy that stands for the same light (`adopt`). Where JS hangs the identity on the record's
//! hidden symbol, a Rust producer keeps a [`LightTag`] in its record.

use std::cell::Cell;
use std::sync::atomic::{AtomicU64, Ordering};

/// No identity: an anonymous list's (raw vec4s, the empty list) - the pass names such a light by its place.
pub const NO_LIGHT_ID: f64 = 0.0;

static SEQ: AtomicU64 = AtomicU64::new(0);
fn next_id() -> u64 {
    SEQ.fetch_add(1, Ordering::Relaxed) + 1
}

/// A light record's identity, named the first time it is asked.
#[derive(Debug, Default)]
pub struct LightTag(Cell<u64>);

impl LightTag {
    pub fn new() -> Self {
        Self::default()
    }
    /// `lightIdOf`: the identity, the same for as long as the tag lives.
    pub fn id(&self) -> u64 {
        if self.0.get() == 0 {
            self.0.set(next_id());
        }
        self.0.get()
    }
    /// `relight`: the record stands for another light from now on (a pooled record handed to a new burst).
    pub fn relight(&self) {
        self.0.set(next_id());
    }
    /// `adoptLight`: the record stands for `src`'s light (a pool's entry for its lantern).
    pub fn adopt(&self, src: &LightTag) {
        self.0.set(src.id());
    }
}

/// A light as a producer hands it over.
pub trait LightRecord {
    fn place(&self) -> [f32; 3];
    fn range(&self) -> f32;
    fn tag(&self) -> &LightTag;
}

/// `lightList(n)`: `n` lights' vec4s [x, y, z, range] and, riding them, their identities (`None`: an anonymous list).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LightList {
    pub data: Vec<f32>,
    pub ids: Option<Vec<f64>>,
}

impl LightList {
    pub fn new(n: usize) -> Self {
        Self { data: vec![0.0; n * 4], ids: Some(vec![NO_LIGHT_ID; n]) }
    }
    /// An anonymous list over raw vec4s.
    pub fn anonymous(data: Vec<f32>) -> Self {
        Self { data, ids: None }
    }
    pub fn len(&self) -> usize {
        self.data.len() / 4
    }
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
    /// `packLight`: the seam - light `l` at `i`, its place, `range` (its own when `None`) and its identity.
    pub fn pack(&mut self, i: usize, l: &impl LightRecord, range: Option<f32>) {
        let p = l.place();
        self.data[i * 4..i * 4 + 4].copy_from_slice(&[p[0], p[1], p[2], range.unwrap_or_else(|| l.range())]);
        if let Some(ids) = &mut self.ids {
            ids[i] = l.tag().id() as f64;
        }
    }
    /// `copyLights`: `count` lights of `src` from `from` into this list at `at`, their vec4s and their identities
    /// (none for an anonymous list's).
    pub fn copy_from(&mut self, at: usize, src: &LightList, from: usize, count: usize) {
        self.data[at * 4..(at + count) * 4].copy_from_slice(&src.data[from * 4..(from + count) * 4]);
        if let Some(ids) = &mut self.ids {
            for j in 0..count {
                ids[at + j] = src.ids.as_ref().map_or(NO_LIGHT_ID, |s| s[from + j]);
            }
        }
    }
    /// `lightListView`: the first `n` lights as a list of their own.
    pub fn view(&self, n: usize) -> LightList {
        LightList { data: self.data[..n * 4].to_vec(), ids: self.ids.as_ref().map(|i| i[..n].to_vec()) }
    }
    /// `lightIdsOf`: the identities a list carries, or None (an anonymous list).
    pub fn ids_of(&self) -> Option<&[f64]> {
        self.ids.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Glow {
        at: [f32; 3],
        range: f32,
        tag: LightTag,
    }
    impl LightRecord for Glow {
        fn place(&self) -> [f32; 3] {
            self.at
        }
        fn range(&self) -> f32 {
            self.range
        }
        fn tag(&self) -> &LightTag {
            &self.tag
        }
    }

    #[test]
    fn a_light_keeps_its_identity_as_it_moves() {
        let mut g = Glow { at: [1.0, 2.0, 3.0], range: 5.0, tag: LightTag::new() };
        let mut a = LightList::new(2);
        a.pack(0, &g, None);
        g.at = [4.0, 5.0, 6.0];
        a.pack(1, &g, Some(9.0));
        assert_eq!(a.data, vec![1.0, 2.0, 3.0, 5.0, 4.0, 5.0, 6.0, 9.0]);
        let ids = a.ids_of().unwrap();
        assert_eq!(ids[0], ids[1]);
        assert_ne!(ids[0], NO_LIGHT_ID);
    }

    #[test]
    fn relight_and_adopt_move_an_identity_on_purpose() {
        let (src, copy) = (LightTag::new(), LightTag::new());
        copy.adopt(&src);
        assert_eq!(copy.id(), src.id());
        let before = copy.id();
        copy.relight();
        assert_ne!(copy.id(), before);
    }

    #[test]
    fn copies_carry_identities_and_anonymous_lists_none() {
        let g = Glow { at: [0.0; 3], range: 1.0, tag: LightTag::new() };
        let mut a = LightList::new(1);
        a.pack(0, &g, None);
        let mut b = LightList::new(3);
        b.copy_from(1, &a, 0, 1);
        b.copy_from(2, &LightList::anonymous(vec![7.0; 4]), 0, 1);
        assert_eq!(b.ids_of().unwrap(), &[NO_LIGHT_ID, g.tag.id() as f64, NO_LIGHT_ID]);
        assert_eq!(&b.data[8..], &[7.0; 4]);
        assert_eq!(b.view(2).len(), 2);
        assert_eq!(LightList::anonymous(vec![]).ids_of(), None);
    }
}
