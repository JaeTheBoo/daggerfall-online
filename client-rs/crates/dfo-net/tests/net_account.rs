//! The account client held to the JS: `conformance/net.account.mjs` recorded accountClient.js `call` and
//! accountTokenMinter over a fake fetch, storage and clock (fixtures/net/account.json). The same answers go to
//! [`Account`] and [`Minter`] here, and every request sent, every result, the busy gate, the bookmark, the pass, the
//! token, the minter's word and its cool must match.

use dfo_net::account::{Answer, Failure, Heard, Request};
use dfo_net::account_io::{Account, Minter, SignIn, Transport};
use futures_util::future::{BoxFuture, FutureExt};
use serde_json::{json, Map, Value};
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

fn fixture(name: &str) -> Value {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../conformance/fixtures/net")
        .join(name);
    let text = std::fs::read_to_string(&p)
        .unwrap_or_else(|e| panic!("{}: {e} (run node conformance/run-all.mjs)", p.display()));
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

/// Answers each request with the next scripted answer, keeping what was sent in the fixture's shape.
#[derive(Default)]
struct Script {
    answers: Mutex<VecDeque<Value>>,
    sent: Mutex<Vec<Value>>,
}

struct Wire(Arc<Script>);

impl Transport for Wire {
    fn send(&self, req: Request) -> BoxFuture<'static, Result<Answer, Failure>> {
        let me = &self.0;
        let headers: Map<String, Value> = req
            .headers
            .iter()
            .map(|(k, v)| (k.to_string(), json!(v)))
            .collect();
        me.sent.lock().unwrap().push(json!({"url": req.url, "method": req.method, "headers": headers, "body": req.body, "keepalive": req.keepalive}));
        let a = me
            .answers
            .lock()
            .unwrap()
            .pop_front()
            .expect("an answer scripted");
        let r = match a["fail"].as_str() {
            Some("TimeoutError") => Err(Failure::Timeout),
            Some(_) => Err(Failure::Network),
            None => Ok(Answer {
                status: a["status"].as_u64().unwrap() as u16,
                headers: a["headers"]
                    .as_object()
                    .map(|h| {
                        h.iter()
                            .map(|(k, v)| (k.to_lowercase(), v.as_str().unwrap().to_string()))
                            .collect()
                    })
                    .unwrap_or_default(),
                body: a.get("body").cloned(),
            }),
        };
        async move { r }.boxed()
    }
}

struct Page {
    script: Arc<Script>,
    clock: Arc<Mutex<f64>>,
    drawn: Arc<Mutex<usize>>,
    account: Account,
}

fn page(base: &str, rands: Vec<f64>) -> Page {
    let script = Arc::new(Script::default());
    let clock = Arc::new(Mutex::new(0.0));
    let drawn = Arc::new(Mutex::new(0usize));
    let (c2, d2) = (clock.clone(), drawn.clone());
    let rand = Box::new(move || {
        let mut i = d2.lock().unwrap();
        let v = rands
            .get(*i)
            .copied()
            .unwrap_or_else(|| panic!("more draws than the JS made"));
        *i += 1;
        v
    });
    let account = Account::new(
        Arc::new(Wire(script.clone())),
        base.into(),
        Arc::new(move || *c2.lock().unwrap()),
        rand,
    );
    Page {
        script,
        clock,
        drawn,
        account,
    }
}

impl Page {
    fn at(&self, t: f64, answers: impl IntoIterator<Item = Value>) {
        *self.clock.lock().unwrap() = t;
        self.script.sent.lock().unwrap().clear();
        let mut q = self.script.answers.lock().unwrap();
        q.clear();
        q.extend(answers);
    }
    fn sent(&self) -> Value {
        json!(*self.script.sent.lock().unwrap())
    }
}

#[tokio::test(start_paused = true)]
async fn account_calls_match_the_js() {
    let f = fixture("account.json");
    let base = f["base"].as_str().unwrap();
    let rands: Vec<f64> = f["calls"]["rands"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_f64().unwrap())
        .collect();
    let n_rands = rands.len();
    let p = page(base, rands);
    for (i, rec) in f["calls"]["steps"].as_array().unwrap().iter().enumerate() {
        let step = &rec["step"];
        p.at(
            1_000_000.0 + step["at"].as_f64().unwrap(),
            step.get("answer").cloned(),
        );
        let body = step.get("body").filter(|b| !b.is_null());
        let started = tokio::time::Instant::now();
        let res = p
            .account
            .call(
                step["secret"].as_str(),
                step["path"].as_str().unwrap(),
                body,
                step["keepalive"].as_bool().unwrap_or(false),
            )
            .await;
        let held = started.elapsed().as_millis() as f64;
        let ctx = format!("call {i} {step}");
        assert_eq!(num(&p.sent()), num(&rec["sent"]), "{ctx}: sent");
        assert_eq!(num(&res), num(&rec["res"]), "{ctx}: result");
        let holds: Vec<f64> = rec["holds"]
            .as_array()
            .unwrap()
            .iter()
            .map(|h| h.as_f64().unwrap())
            .collect();
        assert_eq!(holds.iter().sum::<f64>(), held, "{ctx}: held");
        let st = p.account.state();
        let probe = step["secret"].as_str().unwrap_or("sec-2");
        assert_eq!(
            json!(st.busy_until()),
            num(&rec["busyUntil"]),
            "{ctx}: busy"
        );
        assert_eq!(
            json!(st.bookmark_for(Some(probe))),
            rec["mark"],
            "{ctx}: bookmark"
        );
        assert_eq!(json!(st.pass_for(Some(probe))), rec["pass"], "{ctx}: pass");
        drop(st);
        let heard: Vec<Value> = p
            .account
            .state()
            .take_heard()
            .into_iter()
            .filter_map(|h| match h {
                Heard::HomeOrder(o) => Some(json!({"home": o})),
                Heard::DiscordAgain => Some(json!({"discord": true})),
                _ => None,
            })
            .collect();
        assert_eq!(json!(heard), rec["heard"], "{ctx}: heard");
    }
    assert_eq!(*p.drawn.lock().unwrap(), n_rands, "every draw the JS made");
}

struct Stored {
    secret: Mutex<Option<String>>,
    named: Mutex<Option<String>>,
}

impl SignIn for Stored {
    fn secret(&self) -> Option<String> {
        self.secret.lock().unwrap().clone()
    }
    fn named(&self) -> Option<String> {
        self.named.lock().unwrap().clone()
    }
    fn forget(&self) {
        *self.secret.lock().unwrap() = None;
    }
}

#[tokio::test(start_paused = true)]
async fn token_minters_match_the_js() {
    let f = fixture("account.json");
    let base = f["base"].as_str().unwrap();
    for sc in f["minters"].as_array().unwrap() {
        let name = sc["name"].as_str().unwrap();
        let rands: Vec<f64> = sc["rands"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_f64().unwrap())
            .collect();
        let n_rands = rands.len();
        let p = page(base, rands);
        let who = Arc::new(Stored {
            secret: Mutex::new(Some("sec-m".into())),
            named: Mutex::new(sc["character"].as_str().map(str::to_string)),
        });
        let m = Minter::new(p.account.clone(), who.clone());
        for (i, rec) in sc["records"].as_array().unwrap().iter().enumerate() {
            let step = &rec["step"];
            p.at(
                5_000_000.0 + step["at"].as_f64().unwrap(),
                step["answers"].as_array().cloned().unwrap_or_default(),
            );
            let room = step["room"].as_str();
            let ret = match step["op"].as_str().unwrap() {
                "mint" => json!(m.mint(room).await),
                "two" => {
                    let rooms = step["rooms"].as_array().unwrap();
                    let (a, b) = tokio::join!(m.mint(rooms[0].as_str()), m.mint(rooms[1].as_str()));
                    json!([a, b])
                }
                "opened" => {
                    m.opened(room.unwrap(), step["tok"].as_str().unwrap());
                    Value::Null
                }
                "unopened" => {
                    m.unopened(room.unwrap(), step["tok"].as_str().unwrap());
                    Value::Null
                }
                "holds" => json!(m.holds(room)),
                "ahead" => {
                    let went = m.ahead(room, step["within"].as_f64().unwrap_or(0.0));
                    m.settle().await;
                    json!(went)
                }
                "forget" => {
                    m.forget();
                    Value::Null
                }
                "named" => {
                    *who.named.lock().unwrap() = step["named"].as_str().map(str::to_string);
                    Value::Null
                }
                op => panic!("unknown step {op}"),
            };
            let ctx = format!("{name}: step {i} {step}");
            assert_eq!(num(&p.sent()), num(&rec["sent"]), "{ctx}: sent");
            assert_eq!(ret, rec["ret"], "{ctx}: answer");
            assert_eq!(json!(m.last_why()), rec["lastWhy"], "{ctx}: lastWhy");
            assert_eq!(json!(m.cool_ms()), num(&rec["coolMs"]), "{ctx}: coolMs");
            assert_eq!(
                json!(p.account.state().busy_until()),
                num(&rec["busyUntil"]),
                "{ctx}: busy"
            );
            assert_eq!(
                json!(who.secret().is_some()),
                rec["signedIn"],
                "{ctx}: signed in"
            );
        }
        assert_eq!(
            *p.drawn.lock().unwrap(),
            n_rands,
            "{name}: every draw the JS made"
        );
    }
}
