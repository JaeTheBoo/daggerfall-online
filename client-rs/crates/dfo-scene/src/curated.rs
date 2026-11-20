//! Port of src/world/dungeon/curatedRecords.js, its shipped list: the curated delve blocks' records (src/assets/delve/,
//! the lab's export), read in number order and checked as the JS checks them - number 0 (the lab's draft) never ships,
//! and an id or a number twice stops the list by name. The record law itself (curatedBlocks.js curatedRecordError)
//! and the lab's draft are not ported: the host splices what these records say.

use serde::Deserialize;
use std::sync::OnceLock;

/// A piece a record takes out of its base block: a model, a marker or a flat, at a place within `r`.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Drop {
    pub model: Option<u32>,
    pub marker: Option<String>,
    pub flat: Option<[u32; 2]>,
    pub at: [f64; 3],
    pub r: f64,
}
/// A piece a record adds: a model, a flat (archive, record) or a light.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Add {
    pub model: Option<u32>,
    pub flat: Option<[u32; 2]>,
    pub light: Option<u32>,
    pub at: [f64; 3],
}
/// A site's anchor: its kind, its place, its reach and its vault.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Anchor {
    pub kind: String,
    pub at: [f64; 3],
    pub r: f64,
    pub vault: Option<[f64; 3]>,
}
/// One curated block: its id and number, the RDB it is made from, the dungeon types it stands in, and its edits.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct CuratedRecord {
    pub id: String,
    pub n: u32,
    pub base: String,
    pub types: Vec<u32>,
    #[serde(default)]
    pub drop: Vec<Drop>,
    #[serde(default)]
    pub add: Vec<Add>,
    #[serde(default)]
    pub anchors: Vec<Anchor>,
}

/// The shipped records' files, in the JS's list order.
const SOURCES: [&str; 4] = [
    include_str!("../../../../src/assets/delve/crypt-hall.json"),
    include_str!("../../../../src/assets/delve/mine-gallery.json"),
    include_str!("../../../../src/assets/delve/desecrated-chapel.json"),
    include_str!("../../../../src/assets/delve/throne-hall.json"),
];

/// checkedRecords: each record parsed and checked against the ones before it; the first refusal by name.
pub fn checked_records(sources: &[&str]) -> Result<Vec<CuratedRecord>, String> {
    let mut out: Vec<CuratedRecord> = Vec::new();
    for s in sources {
        let rec: CuratedRecord = serde_json::from_str(s).map_err(|e| format!("curated block ?: {e}"))?;
        let why = if rec.n == 0 {
            Some("n: 0 is the lab's draft")
        } else if out.iter().any(|r| r.id == rec.id) {
            Some("id: twice")
        } else if out.iter().any(|r| r.n == rec.n) {
            Some("n: twice")
        } else {
            None
        };
        if let Some(why) = why {
            return Err(format!("curated block {}: {why}", rec.id));
        }
        out.push(rec);
    }
    Ok(out)
}

/// CURATED_RECORDS: the blocks that ship.
pub fn curated_records() -> &'static [CuratedRecord] {
    static R: OnceLock<Vec<CuratedRecord>> = OnceLock::new();
    R.get_or_init(|| checked_records(&SOURCES).expect("the shipped curated records check"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_four_ship_the_mine_gallery_second() {
        let r = curated_records();
        assert_eq!(
            r.iter().map(|x| x.id.as_str()).collect::<Vec<_>>(),
            ["crypt-hall", "mine-gallery", "desecrated-chapel", "throne-hall"]
        );
        let mine = &r[1];
        assert_eq!((mine.n, mine.base.as_str(), &mine.types[..]), (2, "W0000016.RDB", &[5u32][..]));
        assert_eq!(mine.drop[2].marker.as_deref(), Some("enemy"));
        assert_eq!(mine.add[11].light, Some(5));
        assert_eq!(mine.anchors[0].vault, Some([6.2, 32.0, 16.0]));
    }

    #[test]
    fn a_draft_or_a_twin_is_refused_by_name() {
        let a = r#"{"id":"a","n":1,"base":"x","types":[]}"#;
        assert_eq!(
            checked_records(&[r#"{"id":"d","n":0,"base":"x","types":[]}"#]).unwrap_err(),
            "curated block d: n: 0 is the lab's draft"
        );
        assert_eq!(checked_records(&[a, a]).unwrap_err(), "curated block a: id: twice");
        assert_eq!(
            checked_records(&[a, r#"{"id":"b","n":1,"base":"x","types":[]}"#]).unwrap_err(),
            "curated block b: n: twice"
        );
    }
}
