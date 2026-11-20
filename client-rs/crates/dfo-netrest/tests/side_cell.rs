//! The cell tree held to the JS: every case of `conformance/fixtures/netrest/side_cell.json`.

mod common;
use common::{check, f, num};

use dfo_netrest::side::cell_tree::{self as ct, CellLaw, Dwell, TreeMove};
use serde_json::{json, Value};

const MIN_CASES: usize = 400;

fn s(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}
fn nums(a: Option<[f64; 4]>) -> Value {
    a.map_or(Value::Null, |a| json!([num(a[0]), num(a[1]), num(a[2]), num(a[3])]))
}
fn pairs(v: &Value) -> Vec<(String, f64)> {
    match v {
        Value::Array(a) => a.iter().map(|p| (s(&p[0]).to_string(), f(&p[1]))).collect(),
        Value::Object(m) => m.iter().map(|(k, t)| (k.clone(), f(t))).collect(),
        _ => vec![],
    }
}
fn tree_v(t: Option<ct::CellTree>) -> Value {
    t.map_or(Value::Null, |t| t.to_value())
}

#[test]
fn side_cell() {
    check("side_cell.json", MIN_CASES, |name, args| match name {
        "cell.consts" => json!([ct::CELL_LEVEL_MAX, ct::TREE_NODES_MAX, {"v": 1, "base": 0, "split": [], "joined": []},
            (0..=4).map(ct::node_size).collect::<Vec<_>>()]),
        "cell.node" => {
            let k = s(&args[0]);
            let p = ct::parse_node(k).map_or(Value::Null, |n| json!({"L": n.l, "nx": num(n.nx), "ny": num(n.ny)}));
            let b = ct::node_bounds(k)
                .map_or(Value::Null, |b| json!({"x0": num(b[0]), "y0": num(b[1]), "x1": num(b[2]), "y1": num(b[3])}));
            json!([
                p,
                ct::node_level_of(k),
                b,
                nums(ct::cells_of_node(k)),
                ct::parent_node(k),
                ct::child_nodes(k),
                ct::parse_node(k).is_some()
            ])
        }
        "cell.holdsCell" => json!(ct::node_holds_cell(s(&args[0]), s(&args[1]))),
        "cell.holds" => json!(ct::node_holds(s(&args[0]), f(&args[1]), f(&args[2]))),
        "cell.at" => {
            let (l, x, y) = (f(&args[0]) as i32, f(&args[1]), f(&args[2]));
            json!([ct::node_at(l, x, y), ct::cell_node_key(l, x, y)])
        }
        "cell.read" => tree_v(ct::read_tree(Some(&args[0]))),
        "cell.seed" => ct::cell_seed_of(Some(&args[0])).map_or(Value::Null, num),
        "cell.seedTree" => tree_v(ct::seed_tree(f(&args[0]))),
        "cell.grow" => {
            let mut tree = ct::seed_tree(f(&args[0])).unwrap();
            let mut out = Vec::new();
            for st in args[1].as_array().unwrap() {
                let fine = s(&st[0]);
                let m = &st[1];
                let list = |v: &Value| v.as_array().unwrap().iter().map(|k| s(k).to_string()).collect::<Vec<_>>();
                let kind = if s(&m["kind"]) == "split" { "split" } else { "merge" };
                let mv = TreeMove { kind, from: list(&m["from"]), to: list(&m["to"]) };
                let leaf = ct::leaf_of(&tree, fine).unwrap();
                let next = ct::tree_after(&tree, &mv);
                out.push(json!([
                    leaf,
                    ct::is_leaf(&tree, &leaf),
                    ct::is_reached(&tree, &leaf),
                    ct::is_split(&tree, &leaf),
                    ct::is_l0_tree(&tree),
                    tree_v(next.clone())
                ]));
                if let Some(n) = next {
                    tree = n;
                }
            }
            Value::Array(out)
        }
        "cell.due" => {
            let tree = ct::read_tree(Some(&args[0])).unwrap();
            let dwell = Dwell { over: pairs(&args[2]["over"]), under: pairs(&args[2]["under"]) };
            let law = CellLaw {
                split_at: f(&args[5]["splitAt"]),
                split_dwell_ms: f(&args[5]["splitDwellMs"]),
                merge_at: f(&args[5]["mergeAt"]),
                merge_dwell_ms: f(&args[5]["mergeDwellMs"]),
            };
            let (mv, d) = ct::cell_move_due(&tree, &pairs(&args[1]), &dwell, &pairs(&args[3]), f(&args[4]), &law);
            let mv = mv.map_or(Value::Null, |m: TreeMove| json!({"kind": m.kind, "from": m.from, "to": m.to}));
            json!({"move": mv, "dwell": ct::dwell_value(&d)})
        }
        "cell.part" => {
            let px: Vec<Option<(f64, f64)>> =
                args[0].as_array().unwrap().iter().map(|p| p.as_array().map(|a| (f(&a[0]), f(&a[1])))).collect();
            let targets: Vec<String> = args[1].as_array().unwrap().iter().map(|t| s(t).to_string()).collect();
            let (by, rest) = ct::partition_rows(&px, &targets);
            json!([by.into_iter().map(|(t, l)| json!([t, l])).collect::<Vec<_>>(), rest])
        }
        _ => panic!("unknown case {name}"),
    });
}
