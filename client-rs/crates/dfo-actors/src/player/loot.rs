//! `src/player/lootStack.js`: the pile of bodies one ray passes through, and one loot window over all of it. The pick
//! is always the nearest body; the pile it fronts is noted for the window's tabs and the plaque's count.

/// One hit under the ray: the host's key, the distance along the ray and the reach the arm needs.
#[derive(Clone, Debug, PartialEq)]
pub struct RayPick {
    pub key: String,
    pub distance: f64,
    pub reach: f64,
}

/// A target in a pick's list: its key, and whether its producer calls it a body.
#[derive(Clone, Debug, PartialEq)]
pub struct StackTarget {
    pub key: String,
    pub body: bool,
}

/// `bodyStack(first, targets, nearest)`: the front body, then each body behind it on the ray inside its own reach,
/// nearest first. `nearest` is the ray's own nearest-hit pick over a narrowed list.
pub fn body_stack(
    first: Option<&RayPick>,
    targets: &[StackTarget],
    nearest: &mut dyn FnMut(&[StackTarget]) -> Option<RayPick>,
) -> Vec<RayPick> {
    let Some(first) = first else { return Vec::new() };
    let mut out = vec![first.clone()];
    let mut rest: Vec<StackTarget> = targets.iter().filter(|t| t.body && t.key != first.key).cloned().collect();
    while !rest.is_empty() {
        let Some(hit) = nearest(&rest) else { break };
        if hit.distance.is_nan() || hit.reach.is_nan() || hit.distance > hit.reach {
            break;
        }
        let before = rest.len();
        rest.retain(|t| t.key != hit.key);
        let stuck = rest.len() == before;
        out.push(hit);
        // a pick outside the list never shrinks it: the JS walks forever, this stops after it
        if stuck {
            break;
        }
    }
    out
}

/// One body in the loot window's tabs.
#[derive(Clone, Debug, PartialEq)]
pub struct PileBody {
    pub key: String,
    pub name: String,
    pub count: f64,
}

/// The pool's word on a body: its name and how many things it holds.
#[derive(Clone, Debug, PartialEq)]
pub struct BodyWord {
    pub name: String,
    pub count: f64,
}

/// The module state: the last pile a pick stood, nearest first (`_seen`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LootStack {
    seen: Option<Vec<String>>,
}

impl LootStack {
    /// `noteBodyStack`: answers `first` unchanged and notes the pile it fronts. A list with no body leaves the note.
    pub fn note_body_stack(
        &mut self,
        first: Option<RayPick>,
        targets: &[StackTarget],
        nearest: &mut dyn FnMut(&[StackTarget]) -> Option<RayPick>,
    ) -> Option<RayPick> {
        if !targets.iter().any(|t| t.body) {
            return first;
        }
        let front = first.as_ref().filter(|f| targets.iter().any(|t| t.body && t.key == f.key));
        let stack = if front.is_some() { body_stack(front, targets, nearest) } else { Vec::new() };
        self.seen = if stack.len() < 2 { None } else { Some(stack.into_iter().map(|h| h.key).collect()) };
        first
    }

    /// `bodyPile(key)`: the pile `key` fronts, or `[key]` alone.
    pub fn body_pile(&self, key: &str) -> Vec<String> {
        match &self.seen {
            Some(s) if s.first().is_some_and(|k| k == key) => s.clone(),
            _ => vec![key.to_string()],
        }
    }

    /// `lootPile(key, { keys, describe })`'s tabs: the bodies this client can open (and the one open), or None for a
    /// body alone. `keys` is the pile carried from tab to tab. A tab press is `pile_opens`.
    pub fn loot_pile(
        &self,
        key: &str,
        keys: Option<&[String]>,
        describe: &mut dyn FnMut(&str) -> Option<BodyWord>,
    ) -> Option<(Vec<PileBody>, Vec<String>)> {
        let all: Vec<String> = keys.map_or_else(|| self.body_pile(key), <[String]>::to_vec);
        let mut bodies = Vec::new();
        for k in &all {
            let d = describe(k);
            if d.is_some() || k == key {
                let (name, count) = d.map_or((String::new(), 0.0), |d| (d.name, d.count));
                bodies.push(PileBody { key: k.clone(), name, count });
            }
        }
        (bodies.len() >= 2).then_some((bodies, all))
    }

    /// `bodyStackMark(key)`: the pile's size for the plaque, or None for a body alone or no body.
    pub fn body_stack_mark(&self, key: &str) -> Option<usize> {
        self.seen.as_ref().filter(|s| s.iter().any(|k| k == key)).map(Vec::len)
    }

    /// `resetBodyStack`.
    pub fn reset(&mut self) {
        self.seen = None;
    }

    /// The note, read (`_bodyStackStateForTests`).
    pub fn seen(&self) -> Option<&[String]> {
        self.seen.as_deref()
    }
}

/// `lootPile`'s `open(k)`: a tab onto another body of the pile opens it; the one open, or a stranger, does nothing.
pub fn pile_opens(current: &str, bodies: &[PileBody], k: &str) -> bool {
    k != current && bodies.iter().any(|b| b.key == k)
}
