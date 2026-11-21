//! The mods' billboard scale tables (src/world/billboardXml.js): each vendor's `[scaleX, scaleY]` by archive and record
//! (frame 0), the last live registrant that names a record answering, and a size scaled by it. The registry is a value
//! here, not the JS's module state.

use serde_json::Value;

/// A registrant: its vendor, its table (`{ archive: { record: [x, y] } }`) and its switch.
pub struct BillboardEntry {
    pub vendor: String,
    pub table: Value,
    pub is_on: Box<dyn Fn() -> bool>,
}

/// The registry and its generation (bumped by every registration and every one let go).
#[derive(Default)]
pub struct BillboardXml {
    pub entries: Vec<BillboardEntry>,
    pub generation: u64,
}

impl BillboardXml {
    /// registerBillboardXml: a vendor's table, registered or replaced in place.
    pub fn register(&mut self, vendor: &str, table: Value, is_on: Box<dyn Fn() -> bool>) {
        let e = BillboardEntry { vendor: vendor.into(), table, is_on };
        match self.entries.iter().position(|r| r.vendor == vendor) {
            Some(i) => self.entries[i] = e,
            None => self.entries.push(e),
        }
        self.generation += 1;
    }

    /// unregisterBillboardXml.
    pub fn unregister(&mut self, vendor: &str) {
        if let Some(i) = self.entries.iter().position(|r| r.vendor == vendor) {
            self.entries.remove(i);
            self.generation += 1;
        }
    }

    /// billboardXmlScaleOf: the last live registrant's own entry for a record, or none.
    pub fn scale_of(&self, archive: Option<i64>, record: Option<i64>) -> Option<&Value> {
        let (a, r) = (archive?, record?);
        self.entries.iter().rev().find_map(|e| {
            let s = e.table.get(a.to_string())?.get(r.to_string())?;
            (!s.is_null() && (e.is_on)()).then_some(s)
        })
    }

    /// billboardXmlScale: the scale as `(x, y)`, or none.
    pub fn scale(&self, archive: Option<i64>, record: Option<i64>) -> Option<(f64, f64)> {
        let s = self.scale_of(archive, record)?;
        Some((s[0].as_f64().unwrap_or(f64::NAN), s[1].as_f64().unwrap_or(f64::NAN)))
    }

    /// applyBillboardXml: a `(w, h)` size scaled, or as it was.
    pub fn apply(&self, archive: Option<i64>, record: Option<i64>, size: Option<(f64, f64)>) -> Option<(f64, f64)> {
        match (self.scale(archive, record), size) {
            (Some((x, y)), Some((w, h))) => Some((w * x, h * y)),
            _ => size,
        }
    }
}
