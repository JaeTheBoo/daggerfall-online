//! Holds a sigil's and a set's words and card model to the JS: `conformance/sigils.fixture.mjs` writes the stages and
//! the sets (`sigils.json`) and the JS's answers (`cases.json`); each must come out the same here.

use std::path::PathBuf;

use dfo_items::js::number;
use dfo_items::sigils::{
    set_rise_line, sigil_lines, sigil_progress_text, sigil_rise_line, sigil_view, SigilSession,
    SIGILS_JSON,
};
use dfo_items::{Item, ItemRules};
use serde_json::{json, Value};

fn fixture(path: &str) -> Value {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../conformance/fixtures/sigils")
        .join(path);
    let text = std::fs::read_to_string(&p)
        .unwrap_or_else(|e| panic!("{}: {e} (run node conformance/run-all.mjs)", p.display()));
    serde_json::from_str(&text).expect("fixture JSON")
}

fn item(wire: &str) -> Item {
    Item::from_value(&serde_json::from_str(wire).expect("item JSON")).expect("an object")
}

fn opt(x: Option<f64>) -> Value {
    x.map_or(Value::Null, number)
}

#[test]
fn embedded_sigils_are_the_fixtures() {
    let embedded: Value = serde_json::from_str(SIGILS_JSON).expect("data/sigils.json");
    assert!(
        embedded == fixture("sigils.json"),
        "data/sigils.json is not conformance/fixtures/sigils/sigils.json: copy it over"
    );
}

#[test]
fn a_sigil_reads_as_the_js() {
    let cases = fixture("cases.json");
    let mut bad = Vec::new();
    for c in cases["sigils"].as_array().expect("sigils") {
        let session = SigilSession {
            online: true,
            renown: c["renown"].as_i64(),
            dueling: false,
        };
        let s: Value = serde_json::from_str(c["sigil"].as_str().expect("sigil")).expect("JSON");
        let it = Item::from_value(&json!({ "group": "Weapons", "templateIndex": 120, "sigil": s }))
            .expect("an object");
        let v = sigil_view(&it, &session);
        let view = v.as_ref().map_or(Value::Null, |v| {
            json!({
                "rank": v.rank, "stage": v.stage, "dormant": v.dormant, "held": v.held, "name": v.name,
                "pct": number(v.pct), "full": opt(v.full), "xp": number(v.xp), "from": number(v.from),
                "to": opt(v.to), "next": v.next, "frac": number(v.frac), "party": number(v.party),
                "unlock": opt(v.unlock), "stages": v.stages.iter().map(|(g, a)| json!([g, a])).collect::<Vec<_>>(),
                "blow": v.blow, "set": v.set,
            })
        });
        let got = [
            ("lines", json!(sigil_lines(&it, &session))),
            ("view", view),
            ("progress", json!(sigil_progress_text(v.as_ref()))),
        ];
        for (k, g) in got {
            if g != c[k] {
                bad.push(format!(
                    "{k} of {s} at {}: got {g} want {}",
                    c["renown"], c[k]
                ));
            }
        }
    }
    for r in cases["rises"].as_array().expect("rises") {
        let session = SigilSession {
            online: true,
            renown: r[0].as_i64(),
            dueling: false,
        };
        let got: Vec<Option<String>> = (0..6)
            .map(|k| sigil_rise_line("Longsword", k, &session))
            .collect();
        if json!(got) != r[1] {
            bad.push(format!("rise at {}: got {got:?} want {}", r[0], r[1]));
        }
    }
    assert!(
        bad.is_empty(),
        "{} differ:\n{}",
        bad.len(),
        bad[..bad.len().min(25)].join("\n")
    );
}

#[test]
fn a_worn_set_reads_as_the_js() {
    let cases = fixture("cases.json");
    let rules = ItemRules::default();
    let mut bad = Vec::new();
    for c in cases["sets"].as_array().expect("sets") {
        let slots: Vec<Option<Item>> = c["slots"]
            .as_array()
            .expect("slots")
            .iter()
            .map(|s| s.as_str().map(item))
            .collect();
        let carried = item(c["carried"].as_str().expect("carried"));
        let session = SigilSession {
            online: c["online"].as_bool().expect("online"),
            renown: c["renown"].as_i64(),
            dueling: c["dueling"].as_bool().expect("dueling"),
        };
        for a in c["asks"].as_array().expect("asks") {
            let it = match a["slot"].as_i64() {
                Some(s) if s >= 0 => slots[s as usize].as_ref().expect("a worn piece"),
                _ => &carried,
            };
            let recorded = rules
                .set_id_of(it)
                .and_then(|id| c["recorded"][id].as_i64())
                .unwrap_or(-1);
            let card = rules
                .set_card_view(it, &slots, &session, recorded)
                .map_or(Value::Null, |v| {
                    let st = &v.state;
                    json!({
                        "id": st.set.id, "name": st.set.name, "prince": st.set.prince, "role": st.set.role,
                        "colour": st.set.colour, "aetheric": st.set.aetheric, "count": st.count, "of": 9,
                        "places": v.places, "worn": v.worn, "stage": st.stage,
                        "stageName": if st.stage < 0 { Value::Null } else { json!(st.stage_name) },
                        "heldPiece": v.held_slot, "renownNext": opt(st.renown_next), "sleep": v.sleep,
                        "tiers": st.tiers.iter().map(|t| json!([t.awake, t.text, t.full, t.brief, opt(t.recover)])).collect::<Vec<_>>(),
                        "catchUp": v.catch_up.as_ref().map(|c| json!({ "stage": c.stage, "name": c.name, "mult": number(c.mult) })),
                        "pieces": v.pieces,
                    })
                });
            let got = [
                ("card", card),
                (
                    "lines",
                    json!(rules.set_lines(it, &slots, &session, recorded)),
                ),
                ("sigilLines", json!(rules.set_sigil_lines(it, &session))),
            ];
            for (k, g) in got {
                if g != a[k] {
                    bad.push(format!(
                        "{k} of slot {}: got {g}\n  want {}",
                        a["slot"], a[k]
                    ));
                }
            }
        }
        for r in c["rises"].as_array().expect("rises") {
            let id = r[0].as_str().expect("id");
            let got: Vec<Option<String>> = (0..6).map(|k| set_rise_line(id, k, &session)).collect();
            if json!(got) != r[1] {
                bad.push(format!("set rise {id}: got {got:?} want {}", r[1]));
            }
        }
    }
    assert!(
        bad.is_empty(),
        "{} differ:\n{}",
        bad.len(),
        bad[..bad.len().min(20)].join("\n")
    );
}
