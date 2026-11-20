//! The account routes, the stored identity, the private run and the refusal table held to the JS:
//! `conformance/net.account2.mjs` called every route's JS function with sample arguments over a fake fetch and kept
//! each request (fixtures/net/account2.json). The same arguments go to the route's builder here, and through its door
//! when it has one, and the url, method, headers, body, answer and the session kept after must match.

use dfo_net::account::{
    account_refusal_text, name_why_text, refusals, service_base, service_base_for, Answer, Failure,
    Request, PRIVATE_NO_SERVICE,
};
use dfo_net::account_io::{
    private_server, private_subject, Account, PrivateMinter, SignIn, Transport,
};
use dfo_net::account_routes::{ask_by_name, Door, Who};
use dfo_net::identity::{
    adopt_identity, forget_session, issued_identity, keep_session, stored_session, MemStorage,
    Storage, StoredSignIn, SESSION_KEY,
};
use dfo_net::js::stringify;
use futures_util::future::{BoxFuture, FutureExt};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

fn fixture() -> Value {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../conformance/fixtures/net/account2.json");
    let text = std::fs::read_to_string(&p)
        .unwrap_or_else(|e| panic!("{}: {e} (run conformance/net.account2.mjs)", p.display()));
    serde_json::from_str(&text).expect("fixture is JSON")
}

fn num(v: &Value) -> Value {
    match v {
        Value::Number(n) => json!(n.as_f64()),
        Value::Array(a) => Value::Array(a.iter().map(num).collect()),
        Value::Object(m) => Value::Object(m.iter().map(|(k, x)| (k.clone(), num(x))).collect()),
        x => x.clone(),
    }
}

/// Answers every request with one scripted answer (None: the fetch throws), keeping each in the fixture's shape.
struct Wire {
    answer: Option<(u16, Value)>,
    sent: Mutex<Vec<Value>>,
}

fn sent_of(req: &Request) -> Value {
    let headers: Vec<Value> = req.headers.iter().map(|(k, v)| json!([k, v])).collect();
    json!({"url": req.url, "method": req.method, "headers": headers, "body": req.body, "keepalive": req.keepalive})
}

struct WireRef(Arc<Wire>);

impl Transport for WireRef {
    fn send(&self, req: Request) -> BoxFuture<'static, Result<Answer, Failure>> {
        self.0.sent.lock().unwrap().push(sent_of(&req));
        let r = match &self.0.answer {
            Some((status, body)) => Ok(Answer {
                status: *status,
                headers: vec![],
                body: Some(body.clone()),
            }),
            None => Err(Failure::Network),
        };
        async move { r }.boxed()
    }
}

fn wire(answer: Option<(u16, Value)>) -> Arc<Wire> {
    Arc::new(Wire {
        answer,
        sent: Mutex::new(Vec::new()),
    })
}

fn account(base: &str, w: &Arc<Wire>) -> Account {
    Account::new(
        Arc::new(WireRef(w.clone())),
        base.into(),
        Arc::new(|| 1_790_000_000_000.0),
        Box::new(|| 0.5),
    )
}

fn store_with(session: Option<&str>) -> MemStorage {
    let s = MemStorage::new();
    if let Some(raw) = session {
        s.set(SESSION_KEY, raw);
    }
    s
}

#[tokio::test(start_paused = true)]
async fn every_route_sends_what_its_js_sends() {
    let f = fixture();
    let base = f["base"].as_str().unwrap();
    let session = stringify(&f["session"]);
    let mut seen = std::collections::HashSet::new();
    for rec in f["routes"].as_array().unwrap() {
        let name = rec["name"].as_str().unwrap();
        let case = rec["case"].as_str().unwrap();
        let ctx = format!("{name} [{case}] {}", rec["args"]);
        seen.insert(name.to_string());
        let args: Vec<Value> = rec["args"].as_array().unwrap().clone();
        let built = ask_by_name(name, &args).unwrap_or_else(|| panic!("{ctx}: no builder"));
        let js_sent = rec["sent"].as_array().unwrap();
        // the JS threw before anything left: so must the builder
        if rec["threw"].is_string() && js_sent.is_empty() {
            assert!(
                built.is_err(),
                "{ctx}: the JS threw ({}), the builder did not",
                rec["threw"]
            );
            continue;
        }
        let ask = built.unwrap_or_else(|_| panic!("{ctx}: the builder threw, the JS did not"));
        assert_eq!(ask.route, name, "{ctx}");
        let w = wire(Some(if case == "auth" {
            (401, json!({"error": "auth"}))
        } else {
            (200, json!({"ok": 1}))
        }));
        let acct = account(base, &w);
        let store = store_with((case != "nosession").then_some(session.as_str()));
        let who = match ask.door {
            Door::Session { .. } => Who::Stored(&store),
            _ => Who::Secret(Some("sec-1")),
        };
        let res = ask.send(&acct, who).await;
        let sent = w.sent.lock().unwrap().clone();
        match ask.door {
            Door::Call | Door::Session { .. } => {
                assert_eq!(json!(sent), json!(js_sent), "{ctx}: sent");
                let want = rec
                    .get("res")
                    .cloned()
                    .unwrap_or(json!({"ok": true, "data": {"ok": 1}, "status": 200}));
                assert_eq!(num(&res), num(&want), "{ctx}: answer");
                let after = rec.get("after").cloned().unwrap_or_else(|| {
                    if case == "nosession" {
                        Value::Null
                    } else {
                        json!(session)
                    }
                });
                assert_eq!(
                    json!(store.get(SESSION_KEY)),
                    after,
                    "{ctx}: the session kept after"
                );
            }
            _ => {
                // a door not ported: the ask says what it sends, and sends nothing
                assert!(
                    sent.is_empty() && res["unsent"] == true,
                    "{ctx}: a door not ported sent"
                );
                let js = &js_sent[0];
                let mut url = js["url"].as_str().unwrap().to_string();
                if name == "realmFetch" {
                    // no gunzip here: the save is asked for as text, never `?enc=gzip`
                    url = url
                        .strip_suffix("?enc=gzip")
                        .expect("the JS asks packed")
                        .to_string();
                }
                assert_eq!(format!("{base}{}", ask.path), url, "{ctx}: url");
                assert_eq!(ask.method, js["method"], "{ctx}: method");
                let body = ask.body.as_ref().map(stringify).or(ask.raw.clone());
                // a body of bytes (a packed save, an asset) is the JS's alone
                if !js["body"]
                    .as_str()
                    .is_some_and(|b| b.starts_with('<') && b.ends_with(" bytes>"))
                {
                    assert_eq!(json!(body), js["body"], "{ctx}: body");
                }
                let extra: Vec<Value> = js["headers"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter(|h| h[0].as_str().unwrap().starts_with("x-realm-"))
                    // fetch sends a header's value as String(value)
                    .map(|h| match &h[1] {
                        Value::String(_) => h.clone(),
                        v => json!([h[0], stringify(v)]),
                    })
                    .collect();
                let mine: Vec<Value> = ask.headers.iter().map(|(k, v)| json!([k, v])).collect();
                assert_eq!(mine, extra, "{ctx}: the door's headers");
            }
        }
    }
    for r in dfo_wire::account::ROUTES {
        assert!(seen.contains(r.name), "{}: never driven", r.name);
        assert!(ask_by_name(r.name, &[]).is_some(), "{}: no builder", r.name);
    }
}

#[test]
fn the_stored_identity_matches_the_js() {
    let f = fixture();
    let id = &f["identity"];
    for c in id["stored"].as_array().unwrap() {
        let s = store_with(c["raw"].as_str());
        assert_eq!(
            json!(stored_session(&s)),
            c["session"],
            "storedSession {}",
            c["raw"]
        );
    }
    for c in id["kept"].as_array().unwrap() {
        let s = MemStorage::new();
        let ret = keep_session(&s, &c["who"]);
        assert_eq!(
            json!(ret),
            c["ret"].clone().as_bool().map_or(json!(false), Value::from),
            "keepSession {}",
            c["who"]
        );
        assert_eq!(
            json!(s.get(SESSION_KEY)),
            c["after"],
            "keepSession {}",
            c["who"]
        );
    }
    for c in id["adopted"].as_array().unwrap() {
        let s = store_with(c["was"].as_str());
        let ret = adopt_identity(&s, &c["who"]);
        let ctx = format!("adoptIdentity {} <- {}", c["was"], c["who"]);
        assert_eq!(
            json!(ret),
            c["ret"].as_bool().map_or(json!(false), Value::from),
            "{ctx}"
        );
        assert_eq!(json!(s.get(SESSION_KEY)), c["after"], "{ctx}");
    }
    for c in id["forgot"].as_array().unwrap() {
        let s = store_with(c["was"].as_str());
        assert_eq!(json!(forget_session(&s, None)), c["ret"]);
        assert_eq!(json!(s.get(SESSION_KEY)), c["after"]);
    }
    for c in id["issued"].as_array().unwrap() {
        let data = &c["data"];
        let who = issued_identity(data);
        assert_eq!(
            stringify(&who),
            stringify(&c["who"]),
            "the issued identity of {data}"
        );
        assert_eq!(
            json!(name_why_text(&who)),
            c["line"],
            "nameWhyText of {data}"
        );
        let store: Arc<dyn Storage> = Arc::new(store_with(Some(
            r#"{"id":"a1","name":"Ada","kind":"account","sessionId":"s1","secret":"sec-1","glyphs":["old"],"aura":"radiance","nameAsAt":10}"#,
        )));
        let heard = Arc::new(Mutex::new(Vec::new()));
        let h2 = heard.clone();
        let sign = StoredSignIn::new(store.clone(), None, Box::new(|| None))
            .on_issued(Box::new(move |w| h2.lock().unwrap().push(w.clone())));
        sign.issued(data, "sec-1");
        assert_eq!(
            json!(store.get(SESSION_KEY)),
            c["after"],
            "adopted from {data}"
        );
        assert_eq!(
            json!(*heard.lock().unwrap()),
            json!([c["who"]]),
            "heard from {data}"
        );
    }
}

#[tokio::test]
async fn the_private_run_matches_the_js() {
    let f = fixture();
    let p = &f["private"];
    assert_eq!(p["noService"], PRIVATE_NO_SERVICE);
    assert_eq!(
        service_base_for(Some("https://acct.test"), true),
        PRIVATE_NO_SERVICE
    );
    for c in p["mints"].as_array().unwrap() {
        let answer = c["answer"]
            .as_object()
            .map(|a| (a["status"].as_u64().unwrap() as u16, a["body"].clone()));
        let w = wire(answer);
        let name = c["name"].clone();
        let m = PrivateMinter::new(
            c["url"].as_str().unwrap(),
            Arc::new(WireRef(w.clone())),
            Box::new(|| "p0123456789abcdef01234567".into()),
            Box::new(move || name.clone()),
        );
        let tok = m.mint().await;
        assert_eq!(
            json!(*w.sent.lock().unwrap()),
            c["sent"],
            "private mint {c}"
        );
        assert_eq!(json!(tok), c["tok"], "private mint {c}");
    }
    for c in p["subjects"].as_array().unwrap() {
        let s = MemStorage::new();
        if let Some(k) = c["kept"].as_str() {
            s.set("dfo.privateSubject", k);
        }
        let bytes: Vec<u8> = c["bytes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|b| b.as_u64().unwrap() as u8)
            .collect();
        let made = private_subject(&s, bytes.try_into().unwrap());
        assert_eq!(made, c["made"], "privateSubject {c}");
        assert_eq!(json!(s.get("dfo.privateSubject")), c["after"]);
    }
    for c in p["servers"].as_array().unwrap() {
        assert_eq!(
            json!(private_server(c["url"].as_str().unwrap())),
            c["server"]["url"],
            "privateServer {c}"
        );
    }
    for c in p["bases"].as_array().unwrap() {
        let stored = match &c["stored"] {
            Value::Null => None,
            Value::String(s) => Some(s.clone()),
            v => Some(stringify(v)),
        };
        assert_eq!(
            service_base(stored.as_deref()),
            c["base"],
            "serviceBase {c}"
        );
    }
}

#[test]
fn the_refusals_are_the_js_table() {
    let f = fixture();
    let r = &f["refusals"];
    let mine: Vec<Value> = refusals::REFUSALS
        .iter()
        .map(|(k, v)| json!([k, v]))
        .collect();
    assert_eq!(json!(mine), r["table"], "REFUSALS");
    let why: Vec<Value> = refusals::NAME_WHY_TEXT
        .iter()
        .map(|(k, v)| json!([k, v]))
        .collect();
    assert_eq!(json!(why), r["nameWhy"], "NAME_WHY_TEXT");
    for c in r["texts"].as_array().unwrap() {
        assert_eq!(
            account_refusal_text(c["word"].as_str().unwrap()),
            c["text"],
            "accountRefusalText {c}"
        );
    }
    for c in r["nameWhys"].as_array().unwrap() {
        assert_eq!(
            json!(name_why_text(&c["who"])),
            c["line"],
            "nameWhyText {c}"
        );
    }
}
