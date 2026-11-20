//! The light an entity holds in hand, and who hears it change (`src/systems/lightSource.js`).

use serde_json::Value;

/// A listener: the entity's id, the light now and the light before.
pub type LightListener = Box<dyn FnMut(u64, &Value, &Value) -> Result<(), String>>;

/// The listeners, and whether a fault was said yet (only the first is).
#[derive(Default)]
pub struct LightSource {
    listeners: Vec<(u64, LightListener)>,
    next: u64,
    fault_said: bool,
}

impl LightSource {
    /// `setLightSource(entity, item)`: writes `entity.lightSource` (null for none); every listener hears a change. A
    /// listener that fails is skipped. Answers the first fault's words when this call said it.
    pub fn set(&mut self, id: u64, entity: &mut Value, item: &Value) -> Option<String> {
        let obj = entity.as_object_mut()?;
        let was = obj.get("lightSource").cloned().unwrap_or(Value::Null);
        obj.insert("lightSource".into(), item.clone());
        if same(&was, item) {
            return None;
        }
        let mut said = None;
        for (_, f) in self.listeners.iter_mut() {
            if let Err(e) = f(id, item, &was) {
                if !self.fault_said {
                    self.fault_said = true;
                    said = Some(format!("[light-source] a listener threw and was skipped: {e}"));
                }
            }
        }
        said
    }

    /// `addLightSourceListener(f)`: answers the key `remove` takes.
    pub fn add(&mut self, f: LightListener) -> u64 {
        self.next += 1;
        self.listeners.push((self.next, f));
        self.next
    }

    /// The unsubscribe `addLightSourceListener` returns.
    pub fn remove(&mut self, key: u64) {
        self.listeners.retain(|(k, _)| *k != key);
    }

    /// `lightSourceListenerCount()`.
    pub fn count(&self) -> usize {
        self.listeners.len()
    }
}

/// `was === now` for two lights: null equals null; two items are the same only as the same value here, which the
/// caller's records stand in for (an item is one object in the JS).
fn same(a: &Value, b: &Value) -> bool {
    a == b
}
