//! The party ping's caption (`src/systems/party/partyPingCaption.js`): the name a look points at (a foe, a door, a
//! chest, a person, another player), so the mark can say it. The picks themselves (the foe and activation rays, the
//! crowd's) are the host's, through [`CaptionPicks`]; this is the naming and the race between them.

use crate::jstext::is_js_space;
use crate::party_ping::RayCollider;

/// `clean(s)`: white space runs one space, all but `[\w .'-]` taken out, trimmed, at most 48.
pub fn clean(s: Option<&str>) -> String {
    let mut collapsed = String::new();
    let mut space = false;
    for c in s.unwrap_or("").chars() {
        if is_js_space(c) {
            if !space {
                collapsed.push(' ');
            }
            space = true;
        } else {
            collapsed.push(c);
            space = false;
        }
    }
    let kept: String = collapsed.chars().filter(|&c| c.is_ascii_alphanumeric() || "_ .'-".contains(c)).collect();
    kept.trim_matches(' ').chars().take(48).collect()
}

/// The foe a look hits (activate.js pickFoeHit): its own proper name (a champion's), the display name of its kind
/// (enemyDisplayName), whether it is an elite, and the distance.
#[derive(Clone, Debug, PartialEq)]
pub struct FoeHit {
    pub proper: Option<String>,
    pub display: String,
    pub elite: bool,
    pub distance: f64,
}

/// An action object a look hits, as the caption names it: an action door, or a searchable's kind name
/// (searchables.js SEARCH_KINDS' name; none for a kind without one) and its lock.
#[derive(Clone, Debug, PartialEq)]
pub struct ObjectHit {
    pub door: bool,
    /// `searchableKind(modelIdNum)` is not null.
    pub searchable: bool,
    pub kind_name: Option<String>,
    pub lock: Option<f64>,
    pub distance: f64,
}

/// A walking person or a player near the look, already named.
#[derive(Clone, Debug, PartialEq)]
pub struct CrowdHit {
    pub name: Option<String>,
    pub elite: bool,
    pub dist: f64,
}

/// What the look hits among the activatables: the look's own targets named by its `name`, or the room's objects.
#[derive(Clone, Debug, PartialEq)]
pub enum ActHit {
    /// `look.name(act.key)`.
    Look {
        title: Option<String>,
        distance: f64,
    },
    Object(ObjectHit),
}

/// The caption's subject: its name, whether an elite, and how far.
#[derive(Clone, Debug, PartialEq)]
pub struct Subject {
    pub name: String,
    pub elite: bool,
    pub dist: f64,
}

/// `objectName(o)`: "Door", a searchable's name ("Locked " when locked), else none.
pub fn object_name(o: &ObjectHit) -> Option<String> {
    if o.door {
        return Some("Door".into());
    }
    if !o.searchable {
        return None;
    }
    let locked = o.lock.unwrap_or(0.0) > 0.0;
    Some(format!("{}{}", if locked { "Locked " } else { "" }, o.kind_name.as_deref().unwrap_or("Object")))
}

/// `pingSubject(eye, dir, src)` once the host has made its picks: the nearest of the foe, the activatable and the
/// crowd (a tie keeps that order). `has_collider` false is the JS's missing collider: nothing.
pub fn ping_subject(
    has_collider: bool,
    foe: Option<&FoeHit>,
    act: Option<&ActHit>,
    crowd: &[CrowdHit],
) -> Option<Subject> {
    if !has_collider {
        return None;
    }
    let mut found = Vec::new();
    if let Some(f) = foe.filter(|f| f.distance.is_finite()) {
        let own = f.proper.as_deref().filter(|p| !p.is_empty());
        let name = clean(Some(match own {
            Some(p) => p.strip_prefix("The ").unwrap_or(p),
            None => &f.display,
        }));
        if !name.is_empty() {
            found.push(Subject { name, elite: f.elite, dist: f.distance });
        }
    }
    match act {
        Some(ActHit::Look { title, distance }) => {
            let title = clean(title.as_deref());
            if !title.is_empty() && distance.is_finite() {
                found.push(Subject { name: title, elite: false, dist: *distance });
            }
        }
        Some(ActHit::Object(o)) => {
            if let Some(name) = object_name(o).filter(|n| !n.is_empty()) {
                if o.distance.is_finite() {
                    found.push(Subject { name, elite: false, dist: o.distance });
                }
            }
        }
        None => {}
    }
    for c in crowd {
        let name = clean(c.name.as_deref());
        if !name.is_empty() && c.dist.is_finite() {
            found.push(Subject { name, elite: c.elite, dist: c.dist });
        }
    }
    // a stable sort by distance, as Array.prototype.sort is
    found.sort_by(|a, b| a.dist.partial_cmp(&b.dist).unwrap_or(std::cmp::Ordering::Equal));
    found.into_iter().next()
}

/// The two crowd picks the host makes (townTalk.js nearestPerson and socialPick.js pickPeerInFront), each with its
/// namer's answer for the record it found.
pub trait CaptionPicks {
    /// The nearest walking person under the look: its distance and name.
    fn nearest_person(&mut self, eye: [f64; 3], dir: [f64; 3]) -> Option<(f64, Option<String>)>;
    /// The other player in front within `reach`: its distance and name.
    fn peer_in_front(&mut self, eye: [f64; 3], dir: [f64; 3], reach: f64) -> Option<(f64, Option<String>)>;
}

/// `pingCrowd(eye, dir, reach, ...)`: a person within reach and a player, each hidden by a solid in front of them.
pub fn ping_crowd(
    eye: [f64; 3],
    dir: [f64; 3],
    reach: f64,
    picks: &mut dyn CaptionPicks,
    collider: Option<&mut dyn RayCollider>,
) -> Vec<CrowdHit> {
    let mut collider = collider;
    let mut blocked = |d: f64| match collider.as_mut() {
        Some(c) => {
            let w = c.raycast(eye, dir, d);
            w.is_finite() && w < d - 0.05
        }
        None => false,
    };
    let mut out = Vec::new();
    if let Some((distance, name)) = picks.nearest_person(eye, dir) {
        if distance <= reach && !blocked(distance) {
            let name = clean(name.as_deref());
            if !name.is_empty() {
                out.push(CrowdHit { name: Some(name), elite: false, dist: distance });
            }
        }
    }
    if let Some((distance, name)) = picks.peer_in_front(eye, dir, reach) {
        if !blocked(distance) {
            let name = clean(name.as_deref());
            if !name.is_empty() {
                out.push(CrowdHit { name: Some(name), elite: false, dist: distance });
            }
        }
    }
    out
}
