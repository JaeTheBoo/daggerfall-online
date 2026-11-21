//! src/world/deepWater/deepWaterTransients.js `TransientObjectTracker`: the list a deep-water spawner keeps of what it
//! stood (the fish, the foes, the sunken loot) and the four things it does with it. An object is a handle; the host
//! answers whether it is gone (Unity's `== null`), where it is, and destroys it.

/// What the tracker asks of the world about one of its objects.
pub trait Transients<O> {
    /// Unity's `== null`: killed, picked up, or destroyed from outside.
    fn destroyed(&self, o: &O) -> bool;
    /// Its world position.
    fn position(&self, o: &O) -> [f64; 3];
    /// Object.Destroy.
    fn destroy(&mut self, o: &O);
}

/// TransientObjectTracker.
#[derive(Debug, Clone, PartialEq)]
pub struct Tracker<O> {
    pub objects: Vec<O>,
}

impl<O> Default for Tracker<O> {
    fn default() -> Self {
        Self { objects: Vec::new() }
    }
}

impl<O> Tracker<O> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn count(&self) -> usize {
        self.objects.len()
    }

    /// Add: a live object joins the list (a None does not).
    pub fn add(&mut self, o: Option<O>) {
        if let Some(o) = o {
            self.objects.push(o);
        }
    }

    /// Clear: every live object destroyed now, last first, and the list emptied.
    pub fn clear(&mut self, w: &mut dyn Transients<O>) {
        for o in self.objects.iter().rev() {
            if !w.destroyed(o) {
                w.destroy(o);
            }
        }
        self.objects.clear();
    }

    /// Release: every object handed to the destroy queue, last first, and the list emptied.
    pub fn release(&mut self, mut queue_destroy: impl FnMut(O)) {
        while let Some(o) = self.objects.pop() {
            queue_destroy(o);
        }
    }

    /// Prune: the dead dropped and the far destroyed (flat distance past `max_flat_distance`), last first; then, while
    /// more than `max_count` remain, the farthest (the first dead one found wins outright).
    pub fn prune(&mut self, w: &mut dyn Transients<O>, player: [f64; 3], max_flat_distance: f64, max_count: f64) {
        let max_count = max_count.max(0.0);
        let max_sq = max_flat_distance * max_flat_distance;
        let flat_sq = |w: &dyn Transients<O>, o: &O| {
            let p = w.position(o);
            let (dx, dz) = (p[0] - player[0], p[2] - player[2]);
            dx * dx + dz * dz
        };
        let mut i = self.objects.len();
        while i > 0 {
            i -= 1;
            if w.destroyed(&self.objects[i]) {
                self.objects.remove(i);
                continue;
            }
            if flat_sq(w, &self.objects[i]) > max_sq {
                w.destroy(&self.objects[i]);
                self.objects.remove(i);
            }
        }
        while self.objects.len() as f64 > max_count {
            let (mut far, mut far_sq) = (None, -1.0);
            for (i, o) in self.objects.iter().enumerate() {
                if w.destroyed(o) {
                    far = Some(i);
                    break;
                }
                let d = flat_sq(w, o);
                if d > far_sq {
                    far_sq = d;
                    far = Some(i);
                }
            }
            let Some(far) = far else { break };
            if !w.destroyed(&self.objects[far]) {
                w.destroy(&self.objects[far]);
            }
            self.objects.remove(far);
        }
    }
}
