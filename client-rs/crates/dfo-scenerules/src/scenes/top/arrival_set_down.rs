//! What a restored room can no longer hold, set down where the player arrives (`src/scenes/arrivalSetDown.js`): a chest record
//! no chest of this visit stands for, and a pile that furniture now stands on.

use serde_json::Value;

use crate::js::{t, truthy};

/// `BURIED_RAY_M`: how far a pile looks for the solid it lies inside.
pub const BURIED_RAY_M: f64 = 3.0;
const LEVEL_RAYS: [[f64; 3]; 4] = [[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 0.0, -1.0]];

/// A collider's `raycastHit(from, dir, max)`: `Some((dist, back))`, or None for no hit.
pub type RayHit<'a> = dyn FnMut([f64; 3], [f64; 3], f64) -> Option<(f64, bool)> + 'a;

fn met_from_behind(ray: &mut RayHit<'_>, from: [f64; 3], dir: [f64; 3]) -> bool {
    matches!(ray(from, dir, BURIED_RAY_M), Some((d, true)) if d.is_finite())
}

/// `insideSolid(collider, pos)`: the ray up meets a face from behind, and three of the four level rays do.
pub fn inside_solid(ray: &mut RayHit<'_>, pos: [f64; 3]) -> bool {
    if !met_from_behind(ray, [pos[0], pos[1] + 0.05, pos[2]], [0.0, 1.0, 0.0]) {
        return false;
    }
    LEVEL_RAYS.iter().filter(|d| met_from_behind(ray, [pos[0], pos[1] + 0.15, pos[2]], **d)).count() >= 3
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Said {
    Chest,
    Buried,
}

/// `createArrivalSetDown`'s held list.
#[derive(Clone, Debug, Default)]
pub struct ArrivalSetDown {
    held: Vec<(Vec<Value>, Option<Said>)>,
}

/// `items.map((it) => ({ ...it }))`: an object's own fields; a spread of null or a number is `{}`.
fn copies(items: &[Value]) -> Vec<Value> {
    items
        .iter()
        .map(|it| match it {
            Value::Object(_) => it.clone(),
            Value::Array(a) => Value::Object(a.iter().enumerate().map(|(i, v)| (i.to_string(), v.clone())).collect()),
            _ => Value::Object(serde_json::Map::new()),
        })
        .collect()
}

fn pos_of(p: &Value) -> [f64; 3] {
    let at = |i: usize| p.get("pos").and_then(|v| v.get(i)).map_or(f64::NAN, |v| crate::js::to_number(Some(v)));
    [at(0), at(1), at(2)]
}

impl ArrivalSetDown {
    /// `reset()`: a room's restore begins.
    pub fn reset(&mut self) {
        self.held.clear();
    }

    /// `hold(items, { crate })`: what a chest that stands no more held; a crate's things are set down unsaid.
    pub fn hold(&mut self, items: &[Value], crate_: bool) {
        if !items.is_empty() {
            self.held.push((copies(items), (!crate_).then_some(Said::Chest)));
        }
    }

    /// `unburied(piles, collider)`: the piles lying inside a solid are held for the arrival; the rest answered.
    /// A scene's own container keeps its place. `ray` None answers the piles whole.
    pub fn unburied(&mut self, piles: Vec<Value>, ray: Option<&mut RayHit<'_>>) -> Vec<Value> {
        let Some(ray) = ray else { return piles };
        piles
            .into_iter()
            .filter(|p| {
                let items = p.get("items").and_then(Value::as_array).filter(|a| !a.is_empty());
                let Some(items) = items else { return true };
                if truthy(p.get("container")) || !inside_solid(ray, pos_of(p)) {
                    return true;
                }
                self.held.push((copies(items), Some(Said::Buried)));
                false
            })
            .collect()
    }

    /// `land(feet)`: everything held set down at `feet` (`drop_pile`), each kind said once; answers how many kinds.
    pub fn land(
        &mut self,
        feet: [f64; 3],
        drop_pile: &mut dyn FnMut(&[Value], [f64; 3]),
        say: &mut dyn FnMut(String),
    ) -> usize {
        let (mut chest, mut buried) = (false, false);
        for (items, said) in std::mem::take(&mut self.held) {
            drop_pile(&items, feet);
            match said {
                Some(Said::Chest) => chest = true,
                Some(Said::Buried) => buried = true,
                None => {}
            }
        }
        if chest {
            say(t(
                "interior.setDown.chest",
                "A chest that stood here is gone. What it held was set down at your feet.",
                &Value::Null,
            ));
        }
        if buried {
            say(t(
                "interior.setDown.buried",
                "Furniture now stands where you left some things. They were set down at your feet.",
                &Value::Null,
            ));
        }
        usize::from(chest) + usize::from(buried)
    }
}
