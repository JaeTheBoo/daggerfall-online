//! The family tree's layout (`src/systems/legacy/tree.js`), a pure function of the record: every generation a row,
//! a member and each spouse they have had side by side, their children hung beneath. Units are slots.

use super::jsv::{self, g, Value};
use serde_json::json;

struct Tree<'a> {
    people: &'a [Value],
    spouse_memo: Vec<(Value, Vec<usize>)>,
    width_memo: Vec<(Value, f64)>,
    placed: Vec<Value>,
    nodes: Vec<Value>,
    couples: Vec<Value>,
    families: Vec<Value>,
}

fn id_of(p: &Value) -> Value {
    g(Some(p), "id").cloned().unwrap_or(Value::Null)
}

fn find<T: Clone>(m: &[(Value, T)], k: &Value) -> Option<T> {
    m.iter().find(|(x, _)| jsv::strict_eq(Some(x), Some(k))).map(|(_, v)| v.clone())
}

impl Tree<'_> {
    fn by_id(&self, id: Option<&Value>) -> Option<usize> {
        jsv::last_ix(self.people, id)
    }
    fn is_member(&self, i: usize) -> bool {
        jsv::kind(&self.people[i]) == "member"
    }
    fn is_placed(&self, id: &Value) -> bool {
        self.placed.iter().any(|x| jsv::strict_eq(Some(x), Some(id)))
    }
    fn spouses_of(&mut self, p: usize) -> Vec<usize> {
        let pid = id_of(&self.people[p]);
        if let Some(l) = find(&self.spouse_memo, &pid) {
            return l;
        }
        let pv = &self.people[p];
        let mut out: Vec<usize> = Vec::new();
        let add = |q: usize, out: &mut Vec<usize>| {
            if !out.contains(&q) {
                out.push(q);
            }
        };
        for (qi, q) in self.people.iter().enumerate() {
            if !jsv::strict_eq(g(Some(q), "id"), Some(&pid))
                && jsv::strict_eq(g(Some(q), "spouse"), Some(&pid))
                && (!self.is_member(qi) || jsv::strict_eq(g(Some(pv), "spouse"), g(Some(q), "id")))
            {
                add(qi, &mut out);
            }
        }
        let sp = g(Some(pv), "spouse");
        if !jsv::nullish(sp) {
            if let Some(s) = self.by_id(sp) {
                add(s, &mut out);
            }
        }
        for id in jsv::list(Some(pv), "children") {
            if let Some(c) = self.by_id(Some(id)) {
                for pid2 in jsv::list(Some(&self.people[c]), "parents") {
                    if let Some(q) = self.by_id(Some(pid2)) {
                        if !jsv::strict_eq(g(Some(&self.people[q]), "id"), Some(&pid)) && !self.is_member(q) {
                            add(q, &mut out);
                        }
                    }
                }
            }
        }
        let people = self.people;
        out.sort_by(|&a, &b| {
            let d = jsv::n0(g(Some(&people[a]), "wedAt")) - jsv::n0(g(Some(&people[b]), "wedAt"));
            let d = if d == 0.0 { jsv::n(g(Some(&people[a]), "id")) - jsv::n(g(Some(&people[b]), "id")) } else { d };
            d.partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal)
        });
        self.spouse_memo.push((pid, out.clone()));
        out
    }
    fn kids_of(&self, p: usize) -> Vec<usize> {
        let pid = id_of(&self.people[p]);
        let mut ids: Vec<&Value> = Vec::new();
        for id in jsv::list(Some(&self.people[p]), "children") {
            if !ids.iter().any(|x| jsv::strict_eq(Some(x), Some(id))) {
                ids.push(id);
            }
        }
        let mut out: Vec<usize> = ids
            .into_iter()
            .filter_map(|id| self.by_id(Some(id)))
            .filter(|&c| jsv::strict_eq(jsv::list(Some(&self.people[c]), "parents").first(), Some(&pid)))
            .collect();
        let people = self.people;
        out.sort_by(|&a, &b| {
            (jsv::n(g(Some(&people[a]), "id")) - jsv::n(g(Some(&people[b]), "id")))
                .partial_cmp(&0.0)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        out
    }
    fn width(&mut self, p: usize, seen: &mut Vec<Value>) -> f64 {
        let pid = id_of(&self.people[p]);
        if let Some(w) = find(&self.width_memo, &pid) {
            return w;
        }
        if seen.iter().any(|x| jsv::strict_eq(Some(x), Some(&pid))) {
            return 1.0;
        }
        seen.push(pid.clone());
        let own = 1.0 + self.spouses_of(p).len() as f64;
        let mut sum = 0.0;
        for c in self.kids_of(p) {
            sum += self.width(c, seen);
        }
        let w = jsv::max(own, sum);
        match self.width_memo.iter_mut().find(|(x, _)| jsv::strict_eq(Some(x), Some(&pid))) {
            Some(slot) => slot.1 = w,
            None => self.width_memo.push((pid, w)),
        }
        w
    }
    fn put(&mut self, id: Value, x: f64, y: Option<&Value>) {
        self.placed.push(id.clone());
        let mut n = json!({ "id": id, "x": jsv::num(x) });
        if let Some(y) = y {
            jsv::set(&mut n, "y", y.clone());
        }
        self.nodes.push(n);
    }
    fn place(&mut self, p: usize, x0: f64) -> f64 {
        let pid = id_of(&self.people[p]);
        if self.is_placed(&pid) {
            return 0.0;
        }
        let ss: Vec<usize> =
            self.spouses_of(p).into_iter().filter(|&s| !self.is_placed(&id_of(&self.people[s]))).collect();
        let w = self.width(p, &mut Vec::new());
        let own = 1.0 + ss.len() as f64;
        let mut at = x0 + (w - own) / 2.0;
        let gen = g(Some(&self.people[p]), "gen").cloned();
        let mut row: Vec<usize> = ss[..ss.len().saturating_sub(1)].to_vec();
        row.push(p);
        row.extend(ss.last());
        for q in row {
            let qid = id_of(&self.people[q]);
            self.put(qid, at, gen.as_ref());
            at += 1.0;
        }
        for &q in &ss {
            self.couples.push(json!({ "a": pid, "b": id_of(&self.people[q]) }));
        }
        let kids: Vec<usize> =
            self.kids_of(p).into_iter().filter(|&c| !self.is_placed(&id_of(&self.people[c]))).collect();
        let mut groups: Vec<(Value, Vec<usize>)> = Vec::new();
        for s in self.spouses_of(p) {
            let k = id_of(&self.people[s]);
            if find(&groups, &k).is_none() {
                groups.push((k, Vec::new()));
            }
        }
        if find(&groups, &Value::Null).is_none() {
            groups.push((Value::Null, Vec::new()));
        }
        for c in kids {
            let other = jsv::list(Some(&self.people[c]), "parents")
                .iter()
                .find(|id| !jsv::strict_eq(Some(id), Some(&pid)))
                .filter(|v| !v.is_null())
                .cloned()
                .unwrap_or(Value::Null);
            match groups.iter_mut().find(|(x, _)| jsv::strict_eq(Some(x), Some(&other))) {
                Some(slot) => slot.1.push(c),
                None => groups.push((other, vec![c])),
            }
        }
        let mut cx = x0;
        for (other, list) in groups {
            if list.is_empty() {
                continue;
            }
            for &c in &list {
                self.place(c, cx);
                cx += self.width(c, &mut Vec::new());
            }
            let parents = if other.is_null() { json!([pid]) } else { json!([pid, other]) };
            let children: Vec<Value> = list.iter().map(|&c| id_of(&self.people[c])).collect();
            self.families.push(json!({ "parents": parents, "children": children }));
        }
        w
    }
}

/// `layoutTree(family)`: `{ nodes, couples, families, width, depth }`.
pub fn layout_tree(family: &Value) -> Value {
    let people = jsv::list(Some(family), "people");
    let mut t = Tree {
        people,
        spouse_memo: Vec::new(),
        width_memo: Vec::new(),
        placed: Vec::new(),
        nodes: Vec::new(),
        couples: Vec::new(),
        families: Vec::new(),
    };
    let mut roots: Vec<usize> =
        (0..people.len()).filter(|&i| jsv::list(Some(&people[i]), "parents").is_empty() && t.is_member(i)).collect();
    roots.sort_by(|&a, &b| {
        let d = jsv::n(g(Some(&people[a]), "gen")) - jsv::n(g(Some(&people[b]), "gen"));
        let d = if d == 0.0 || d.is_nan() {
            jsv::n(g(Some(&people[a]), "id")) - jsv::n(g(Some(&people[b]), "id"))
        } else {
            d
        };
        d.partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut x = 0.0;
    for r in roots {
        if t.is_placed(&id_of(&people[r])) {
            continue;
        }
        x += t.place(r, x);
    }
    for p in people {
        let id = id_of(p);
        if !t.is_placed(&id) {
            t.put(id, x, g(Some(p), "gen"));
            x += 1.0;
        }
    }
    let depth = t.nodes.iter().fold(0.0, |m, n| jsv::max(m, jsv::n(g(Some(n), "y")))) + 1.0;
    json!({
        "nodes": t.nodes,
        "couples": t.couples,
        "families": t.families,
        "width": jsv::num(jsv::max(1.0, x)),
        "depth": jsv::num(depth),
    })
}
