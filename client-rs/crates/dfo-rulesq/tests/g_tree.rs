//! src/scenes/treeHost.js treeKind's fall (felled, frame, refused, dropped) against the JS
//! (conformance/dfo-rulesq/g_tree.mjs). The host's batches are kept here as the JS stub renderer makes them.
mod common;

use std::collections::{HashMap, VecDeque};

use common::{check, f};
use dfo_rulesq::tree_fall::{LogsAsk, LogsLaid, TreeFalls};
use serde_json::{json, Value};

/// The forest group's centres every entry shares.
const CENTRES: [[f64; 3]; 3] = [[1.0, 0.0, 2.0], [5.0, 1.0, -3.0], [0.0, 0.0, 0.0]];

struct Batch {
    tag: String,
    at: [f64; 3],
    tip: Option<[f64; 3]>,
}

#[derive(Default)]
struct Host {
    made: u64,
    batches: HashMap<u64, Batch>,
    /// each entry's batches in order
    lists: [Vec<u64>; 2],
    log: Vec<Value>,
}

impl Host {
    fn make(&mut self, entry: usize, record: u32, at: [f64; 3]) -> u64 {
        let id = self.made;
        self.made += 1;
        self.batches.insert(id, Batch { tag: format!("504/{record}#{id}"), at, tip: None });
        self.lists[entry].push(id);
        id
    }

    fn drop_batch(&mut self, id: u64) {
        for l in &mut self.lists {
            l.retain(|&b| b != id);
        }
        self.log.push(json!(["gone", self.batches[&id].tag]));
    }
}

fn v3(v: &Value) -> [f64; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}

fn replay(entries: &[Value], ops: &[Value]) -> Value {
    let tr: Vec<[f64; 3]> = entries.iter().map(|e| v3(&e[0])).collect();
    let base: Vec<f64> = entries.iter().map(|e| f(&e[1])).collect();
    let mut falls = TreeFalls::new();
    let mut h = Host::default();
    let mut pending: VecDeque<LogsAsk> = VecDeque::new();
    let mut out = Vec::new();
    for op in ops {
        h.log.clear();
        match op[0].as_str().unwrap() {
            "fell" => {
                let e = op[1].as_u64().unwrap() as usize;
                let centre = CENTRES.get(op[2].as_u64().unwrap() as usize).copied();
                let hh = &mut h;
                let got =
                    falls.felled(op[3].as_str().unwrap(), e as u64, centre, tr[e], v3(&op[4]), base[e], &mut |c| {
                        hh.make(e, 1, c)
                    });
                let tip = got.as_ref().map(|g| {
                    h.batches.get_mut(&g.batch).unwrap().tip = Some(g.tip);
                    g.tip
                });
                if let Some(ask) = got.and_then(|g| g.logs) {
                    pending.push_back(ask);
                }
                out.push(json!([tip, h.log]));
            }
            "tex" => {
                let ask = pending.pop_front();
                let had = ask.is_some();
                if let Some(ask) = ask {
                    let e = ask.entry as usize;
                    let hh = &mut h;
                    if let LogsLaid::Gone(b) = falls.logs_arrived(ask, Some(40.0), &mut |at| hh.make(e, 31, at)) {
                        h.drop_batch(b);
                    }
                }
                let laid: Vec<Value> = (0..2)
                    .flat_map(|e| {
                        h.lists[e]
                            .iter()
                            .filter(|b| h.batches[b].tag.starts_with("504/31"))
                            .map(move |b| (e, b))
                            .collect::<Vec<_>>()
                    })
                    .map(|(e, b)| json!([e, "504/31", h.batches[b].at]))
                    .collect();
                out.push(json!([had, laid, h.log]));
            }
            "frame" => {
                let gone_entry = op[3].as_i64().unwrap();
                let fr = falls.frame(f(&op[1]), v3(&op[2]), &|en| (en as i64 != gone_entry).then(|| tr[en as usize]));
                for (b, angle) in fr.tips {
                    h.batches.get_mut(&b).unwrap().tip.as_mut().unwrap()[2] = angle;
                }
                for b in fr.gone {
                    h.drop_batch(b);
                }
                let tips: Vec<Value> = (0..2)
                    .flat_map(|e| {
                        h.lists[e].iter().filter_map(|b| h.batches[b].tip.map(|t| json!([e, t[2]]))).collect::<Vec<_>>()
                    })
                    .collect();
                out.push(json!([tips, vec!["logs"; fr.logs_taken], h.log]));
            }
            "refused" => {
                // the JS refuses a key that is no string
                if let Some(key) = op[1].as_str() {
                    for b in falls.refused(key) {
                        h.drop_batch(b);
                    }
                }
                out.push(json!([h.log]));
            }
            _ => {
                falls.dropped(op[1].as_u64().unwrap());
                out.push(json!([h.log]));
            }
        }
    }
    Value::Array(out)
}

#[test]
fn g_tree() {
    check("g_tree.json", 60, |name, args| {
        assert_eq!(name, "script");
        replay(args[0].as_array().unwrap(), args[1].as_array().unwrap())
    });
}
