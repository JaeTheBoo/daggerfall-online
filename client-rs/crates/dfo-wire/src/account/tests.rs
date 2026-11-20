//! The account module held to `conformance/fixtures/account/routes.json`, which `conformance/account.fixture.mjs`
//! records off the real service and the JS client.

use super::*;
use serde::de::DeserializeOwned;

fn fixture() -> Value {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../conformance/fixtures/account/routes.json"
    );
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("{path}: {e} (run `node conformance/account.fixture.mjs`)"));
    serde_json::from_str(&text).expect("routes.json is JSON")
}

fn routes(doc: &Value) -> &Vec<Value> {
    doc["routes"].as_array().expect("routes")
}

fn ok_status(s: u64) -> bool {
    (200..300).contains(&s)
}

/// Parse `v` as `T` and write it back: the same JSON, or an error saying how it differs.
fn round_trip<T: Serialize + DeserializeOwned>(v: &Value) -> Result<(), String> {
    let t: T = serde_json::from_value(v.clone()).map_err(|e| format!("parse: {e}"))?;
    let back = serde_json::to_value(&t).map_err(|e| format!("write: {e}"))?;
    if &back == v {
        Ok(())
    } else {
        Err(format!("round trip differs:\n  was {v}\n  now {back}"))
    }
}

type Check = fn(&Value) -> Result<(), String>;

/// The typed routes: (route name, request body type, answer body type). A route with no request check sends no JSON
/// body (a GET, a DELETE, or raw save bytes).
fn typed() -> Vec<(&'static str, Option<Check>, Check)> {
    vec![
        (
            "openGuest",
            Some(round_trip::<GuestRequest>),
            round_trip::<SessionAnswer>,
        ),
        (
            "register",
            Some(round_trip::<RegisterRequest>),
            round_trip::<RegisterAnswer>,
        ),
        (
            "login",
            Some(round_trip::<LoginRequest>),
            round_trip::<SessionAnswer>,
        ),
        (
            "recover",
            Some(round_trip::<RecoverRequest>),
            round_trip::<RecoverAnswer>,
        ),
        (
            "logout",
            Some(round_trip::<LogoutRequest>),
            round_trip::<LogoutAnswer>,
        ),
        (
            "changePassword",
            Some(round_trip::<PasswordRequest>),
            round_trip::<OkAnswer>,
        ),
        (
            "setEmail",
            Some(round_trip::<EmailRequest>),
            round_trip::<EmailAnswer>,
        ),
        ("readAccount", None, round_trip::<AccountRead>),
        (
            "mintIdentity",
            Some(round_trip::<TokenRequest>),
            round_trip::<TokenAnswer>,
        ),
        ("realmList", None, round_trip::<RealmList>),
        (
            "realmCreate",
            Some(round_trip::<RealmCreateRequest>),
            round_trip::<RealmLease>,
        ),
        (
            "realmJoin",
            Some(round_trip::<RealmIdRequest>),
            round_trip::<RealmLease>,
        ),
        (
            "realmLeave",
            Some(round_trip::<RealmLeaveRequest>),
            round_trip::<RealmLeaveAnswer>,
        ),
        ("realmPut", None, round_trip::<RealmPutAnswer>),
        (
            "realmLineages",
            Some(round_trip::<DoorRead>),
            round_trip::<RealmLineages>,
        ),
        (
            "realmUnions",
            Some(round_trip::<DoorRead>),
            round_trip::<RealmUnions>,
        ),
        ("cloudList", None, round_trip::<CloudList>),
        (
            "pushSlot",
            Some(round_trip::<SlotCardRequest>),
            round_trip::<SlotCardAnswer>,
        ),
        ("removeCloudSlot", None, round_trip::<OkAnswer>),
        ("inboxCall", None, round_trip::<Inbox>),
        (
            "sendCall",
            Some(round_trip::<SendLetterRequest>),
            round_trip::<SendLetterAnswer>,
        ),
        (
            "readCall",
            Some(round_trip::<LetterIdRequest>),
            round_trip::<ReadLetterAnswer>,
        ),
        (
            "deleteCall",
            Some(round_trip::<LetterIdRequest>),
            round_trip::<DeleteLetterAnswer>,
        ),
        (
            "accountMarket.read",
            Some(round_trip::<MarketReadRequest>),
            round_trip::<Value>,
        ),
        (
            "accountMarket.vendors",
            Some(round_trip::<MarketVendorsRequest>),
            round_trip::<MarketVendors>,
        ),
        (
            "accountMarks.balance",
            Some(round_trip::<DoorRead>),
            round_trip::<MarksBalance>,
        ),
    ]
}

#[test]
fn routes_match_the_fixture_one_for_one() {
    let doc = fixture();
    let fx = routes(&doc);
    assert_eq!(
        ROUTES.len(),
        fx.len(),
        "ROUTES and routes.json name a different number of routes"
    );
    for (r, f) in ROUTES.iter().zip(fx) {
        let want = (
            f["name"].as_str(),
            f["method"].as_str(),
            f["path"].as_str(),
            f["auth"].as_str(),
        );
        let auth = serde_json::to_value(r.auth).expect("auth");
        let method = serde_json::to_value(r.method).expect("method");
        assert_eq!(
            (Some(r.name), method.as_str(), Some(r.path), auth.as_str()),
            want
        );
    }
    let mut seen = std::collections::HashSet::new();
    for r in ROUTES {
        assert!(
            seen.insert((r.method, r.path)),
            "{} {} twice",
            r.path,
            r.name
        );
        assert_eq!(
            route(r.name).map(|x| (x.method, x.path)),
            Some((r.method, r.path)),
            "name {} is not unique",
            r.name
        );
    }
}

#[test]
fn typed_routes_round_trip_every_sample() {
    let doc = fixture();
    let mut checked = 0;
    for (name, req, res) in typed() {
        let f = routes(&doc)
            .iter()
            .find(|f| f["name"] == name)
            .unwrap_or_else(|| panic!("{name} is not in routes.json"));
        for s in f["samples"].as_array().expect("samples") {
            let status = s["status"].as_u64().expect("status");
            if let (Some(req), false) = (req, s["request"].is_null()) {
                match req(&s["request"]) {
                    Ok(()) => checked += 1,
                    // a body the typed request refuses is one the service refused too
                    Err(e) => assert!(!ok_status(status), "{name}: a {status} request: {e}"),
                }
            }
            if ok_status(status) && !s["response"].is_null() {
                res(&s["response"]).unwrap_or_else(|e| panic!("{name}: answer: {e}"));
                checked += 1;
            }
        }
    }
    assert!(checked >= 60, "only {checked} bodies checked");
}

#[test]
fn refusal_of_matches_call_on_every_refused_sample() {
    let doc = fixture();
    let mut n = 0;
    for f in routes(&doc) {
        for s in f["samples"].as_array().expect("samples") {
            let Some(js) = s.get("refusal") else { continue };
            let status = u16::try_from(s["status"].as_u64().expect("status")).expect("a status");
            let got = serde_json::to_value(refusal_of(status, &s["response"])).expect("refusal");
            assert_eq!(&got, js, "{} {}: {}", f["method"], f["path"], s["response"]);
            serde_json::from_value::<Refusal>(js.clone())
                .expect("call's refusal reads as a Refusal");
            n += 1;
        }
    }
    assert!(n >= 200, "only {n} refusals checked");
}

#[test]
fn refusal_of_matches_call_on_bodies_the_service_never_sends() {
    let doc = fixture();
    let cases = doc["envelopes"].as_array().expect("envelopes");
    assert!(cases.len() >= 10);
    for c in cases {
        let status = u16::try_from(c["status"].as_u64().expect("status")).expect("a status");
        let got = serde_json::to_value(refusal_of(status, &c["body"])).expect("refusal");
        assert_eq!(got, c["js_result"], "{}", c["body_text"]);
    }
}

#[test]
fn malformed_bodies_are_refused_by_the_service_and_the_types() {
    let doc = fixture();
    let checks = typed();
    let cases = doc["invalid"].as_array().expect("invalid");
    assert!(!cases.is_empty());
    for c in cases {
        let path = c["path"].as_str().expect("path");
        let r = ROUTES
            .iter()
            .find(|r| r.path == path && r.method == Method::Post)
            .unwrap_or_else(|| panic!("{path}"));
        let (_, req, _) = checks
            .iter()
            .find(|(n, _, _)| *n == r.name)
            .unwrap_or_else(|| panic!("{} is not typed", r.name));
        let req = req.expect("a typed request");
        assert!(
            !ok_status(c["status"].as_u64().expect("status")),
            "the service took {path} {}",
            c["request"]
        );
        assert!(
            req(&c["request"]).is_err(),
            "the typed {} request took {}",
            r.name,
            c["request"]
        );
    }
}

#[test]
fn no_secret_value_is_in_the_fixture() {
    // the tokens and secrets in the fixture are placeholders: no value of one is ever written there
    let text = serde_json::to_string(&fixture()).expect("json");
    for k in ["secret", "token", "password", "recoveryCodes"] {
        let needle = format!("\"{k}\":\"");
        for (i, _) in text.match_indices(&needle) {
            let rest = &text[i + needle.len()..];
            assert!(
                rest.starts_with(&format!("<{k}>")),
                "a {k} value is in routes.json"
            );
        }
    }
}

#[test]
fn js_rules_at_the_edges() {
    // Number.isSafeInteger: 1.0 parses as 1; 2^53 and fractions are not safe
    assert_eq!(safe_int(Some(&serde_json::json!(1.0))), Some(1));
    assert_eq!(safe_int(Some(&serde_json::json!(i64::MIN))), None);
    assert_eq!(
        safe_int(Some(&serde_json::json!(9_007_199_254_740_992_i64))),
        None
    );
    assert_eq!(
        safe_int(Some(&serde_json::json!(-9_007_199_254_740_991_i64))),
        Some(-MAX_SAFE_INTEGER)
    );
    assert_eq!(safe_int(Some(&serde_json::json!(2.5))), None);
    assert_eq!(safe_int(Some(&serde_json::json!("3"))), None);
    // trim: JS trims U+FEFF and keeps U+0085, the reverse of Rust's char::is_whitespace
    let r = refusal_of(
        403,
        &serde_json::json!({ "error": "banned", "until": 5, "reason": "\u{feff} a \u{85}" }),
    );
    assert_eq!(r.reason.as_deref(), Some("a \u{85}"));
    // a pair is never split: the cut stops before it
    let long = format!("{}\u{1F600}", "a".repeat(BAN_REASON_MAX - 1));
    assert_eq!(
        utf16_prefix(&long, BAN_REASON_MAX),
        "a".repeat(BAN_REASON_MAX - 1)
    );
    assert!(handle_shape_ok("Lattymoy"));
    assert!(!handle_shape_ok("La"));
    assert!(!handle_shape_ok("1abc"));
    assert!(!handle_shape_ok("Ab c"));
    assert!(handle_shape_ok(&format!(
        "A{}",
        "b".repeat(HANDLE_MAX_LEN - 1)
    )));
    assert!(!handle_shape_ok(&format!(
        "A{}",
        "b".repeat(HANDLE_MAX_LEN)
    )));
}

#[test]
fn typed_requests_have_a_field_for_every_key_the_handler_reads() {
    let doc = fixture();
    let mut missing = Vec::new();
    for (name, req, _) in typed() {
        let Some(req) = req else { continue };
        let f = routes(&doc)
            .iter()
            .find(|f| f["name"] == name)
            .expect("typed route in routes.json");
        let Some(sample) = f["samples"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|s| s["status"].as_u64().is_some_and(ok_status) && s["request"].is_object())
        else {
            continue;
        };
        for key in f["request_keys"].as_array().expect("request_keys") {
            let key = key.as_str().expect("a key is a string");
            let mut body = sample["request"].clone();
            let Some(o) = body.as_object_mut() else {
                continue;
            };
            if o.contains_key(key) {
                continue;
            }
            o.insert(key.to_owned(), Value::Null);
            if req(&body).is_err_and(|e| e.contains("unknown field")) {
                missing.push(format!("{name}.{key}"));
            }
        }
    }
    assert!(
        missing.is_empty(),
        "the handler reads keys the type refuses: {missing:?}"
    );
}
