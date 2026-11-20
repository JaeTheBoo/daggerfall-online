//! The shop's law, the server's post and the private report's heads, held to the JS: every case of
//! `conformance/fixtures/netrest/laws_c_1.json and laws_c_2.json`.

mod common;
use common::{check, f, num, tagged};

use dfo_netrest::laws::{post as po, report as rp, shop as sh};
use serde_json::{json, Value};

const MIN_CASES: usize = 2500;

fn jn(v: &Value) -> f64 {
    tagged(v).or_else(|| v.as_f64()).unwrap_or(f64::NAN)
}
fn ware_v(w: &sh::Ware) -> Value {
    json!({"id": w.id, "kind": w.kind, "key": w.key, "category": w.category, "price": w.price, "cents": w.cents, "bit": w.bit,
        "preAlpha": w.pre_alpha, "tier": w.tier, "gives": w.gives, "alone": w.alone, "cash": w.cash, "aurum": w.aurum})
}
fn nan_or(x: f64) -> Value {
    if x.is_nan() {
        json!("NaN")
    } else {
        json!(x)
    }
}
fn on_sales(k: usize) -> Vec<&'static str> {
    match k {
        0 => vec![],
        1 => sh::SHOP_WARES.iter().map(|w| w.id).collect(),
        2 => vec!["kill:pyre", "kill:ashen", "aura:eternal"],
        _ => vec!["portal:runic", "glyph:oblivion"],
    }
}
fn obj(m: Option<serde_json::Map<String, Value>>) -> Value {
    m.map_or(Value::Null, Value::Object)
}

#[test]
fn laws_c() {
    for file in ["laws_c_1.json", "laws_c_2.json"] {
        check(file, MIN_CASES, |name, a| {
            match name {
        "sh.tables" => json!({
            "wares": sh::SHOP_WARES.iter().map(ware_v).collect::<Vec<_>>(),
            "names": sh::SHOP_WARE_NAME.iter().map(|(k, v)| json!([k, v])).collect::<Vec<_>>(),
            "kinds": sh::SHOP_KIND_NAME.iter().map(|(k, v)| json!([k, v])).collect::<Vec<_>>(),
            "cats": sh::SHOP_CATEGORIES,
            "tiers": sh::SHOP_TIERS,
            "consts": [sh::SHOP_CURRENCY, sh::SHOP_MIN_CENTS, sh::SHOP_CHECKOUT_MS, sh::SHOP_PRICE_CAP, sh::SHOP_AURUM_PER_DOLLAR,
                sh::SHOP_AURUM_CAP, sh::SHOP_MIN_PRICE, sh::shop_bits_all()],
        }),
        "sh.byId" => json!(sh::shop_ware_by_id(a[0].as_str()).map(|w| w.id)),
        "sh.closure" => json!(sh::shop_closure(a[0].as_str())),
        "sh.worth" => num(sh::shop_worth(a[0].as_str())),
        "sh.heldIdOk" => json!(sh::shop_held_id_ok(a[0].as_str().unwrap_or(""))),
        "sh.heldOf" => json!(sh::shop_held_of(f(&a[0]))),
        "sh.heldDirect" => json!(sh::shop_held_direct(&a[0])),
        "sh.lostOf" => json!(sh::shop_lost_of(&a[0])),
        "sh.heldIds" => json!(sh::shop_held_ids(&a[0])),
        "sh.keysOf" => json!(sh::shop_keys_of(&a[0], a[1].as_str().unwrap_or(""))),
        "sh.owns" => json!(sh::shop_owns(&a[0], a[1].as_str())),
        "sh.priceFor" => json!(sh::shop_price_for(&a[0], a[1].as_str())),
        "sh.creditOf" => json!(sh::shop_credit_of(&a[0], a[1].as_str())),
        "sh.onSale" => json!(sh::shop_on_sale_of(a[0].as_str())),
        "sh.when" => num(sh::shop_when_of(a[0].as_str(), a[1] == true)),
        "sh.featured" => Value::Array(
            sh::shop_featured_of(a[0].as_str())
                .iter()
                .map(|e| {
                    let mut v = json!({"id": e.id, "fromMs": nan_or(e.from_ms), "toMs": nan_or(e.to_ms), "limited": e.limited});
                    if e.bad {
                        v["bad"] = json!(true);
                    }
                    v
                })
                .collect(),
        ),
        "sh.featuredNow" => {
            let list = sh::shop_featured_of(a[0].as_str());
            json!(sh::shop_featured_now(&list, jn(&a[1])).iter().map(|e| e.id).collect::<Vec<_>>())
        }
        "sh.sellable" => {
            let list = sh::shop_featured_of(a[2].as_str());
            let w = sh::shop_ware_by_id(a[0].as_str());
            json!(sh::shop_sellable(w, &on_sales(a[1].as_u64().unwrap_or(0) as usize), &list, jn(&a[3])))
        }
        "sh.dropped" => {
            let list = sh::shop_featured_of(a[1].as_str());
            json!(sh::shop_dropped(sh::shop_ware_by_id(a[0].as_str()), &list, jn(&a[2])))
        }
        "sh.onSales" => json!([on_sales(0), on_sales(1), on_sales(2), on_sales(3)]),
        "sh.priceText" => json!(sh::shop_price_text(jn(&a[0]))),
        "sh.orderId" => json!(sh::shop_order_id_ok(a[0].as_str().unwrap_or(""))),
        "sh.batch" => json!(sh::shop_receipt_batch(a[0].as_str().unwrap_or(""))),
        "sh.card" => sh::shop_card_of(&a[0]).map_or(Value::Null, |c| {
            json!({"on": c.on, "featured": c.featured, "wares": c.wares.iter().map(|w| json!({
                "id": w.id, "sale": w.sale, "held": w.held, "buy": w.buy, "cents": w.cents, "price": w.price, "deal": w.deal,
                "until": w.until, "limited": w.limited})).collect::<Vec<_>>()})
        }),
        "po.consts" => {
            json!([po::POST_SENDER, po::POST_BOX_MAX, po::POST_SUBJECT_MAX, po::POST_BODY_MAX, po::POST_POLL_MS])
        }
        "po.idOk" => json!(po::post_id_ok(a[0].as_str().unwrap_or(""))),
        "po.batchOk" => json!(po::post_batch_ok(a[0].as_str().unwrap_or(""))),
        "po.itemHead" => po::post_item_head(&a[0]).unwrap_or(Value::Null),
        "po.head" => obj(po::post_head(&a[0])),
        "po.whole" => obj(po::post_whole(&a[0])),
        "po.unclaimed" => json!(po::unclaimed_of(a[0].as_array().map_or(&[][..], |v| v.as_slice()))),
        "rp.consts" => json!([
            rp::REPORT_KINDS,
            rp::REPORT_STATES,
            rp::REPORT_SUBJECT_MIN,
            rp::REPORT_SUBJECT_MAX,
            rp::REPORT_WORDS_MIN,
            rp::REPORT_WORDS_MAX,
            rp::REPORT_BODY_BYTES,
            rp::REPORT_SEND_MAX,
            rp::REPORT_WINDOW_S,
            rp::REPORT_OPEN_MAX,
            rp::REPORT_MINE_MAX,
            rp::REPORT_INBOX_MAX,
            rp::REPORT_INBOX_PAGES
        ]),
        "rp.idOk" => json!(rp::report_id_ok(a[0].as_str().unwrap_or(""))),
        "rp.ridOk" => json!(rp::report_rid_ok(a[0].as_str().unwrap_or(""))),
        "rp.charsOf" => json!(rp::chars_of(a[0].as_str().unwrap_or(""))),
        "rp.context" => obj(rp::report_context_of(&a[0])),
        "rp.head" => obj(rp::report_head(&a[0])),
        "rp.inbox" => obj(rp::report_inbox_head(&a[0])),
        "rp.whole" => obj(rp::report_whole(&a[0])),
        _ => panic!("unknown case {name}"),
    }
        });
    }
}
