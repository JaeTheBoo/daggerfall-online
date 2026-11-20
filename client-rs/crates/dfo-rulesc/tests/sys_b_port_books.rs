//! The port's own books against the JS: conformance/fixtures/rulesc/b_port_books.json.

mod common;

use dfo_rulesc::systems::port_books as p;
use serde_json::{json, Value};

#[test]
fn port_books() {
    common::check("b_port_books.json", 20, |name, a| {
        let id = a.first().and_then(Value::as_i64).unwrap_or(0);
        match name {
            "isPortBook" => json!(p::is_port_book(id)),
            "portBookTitle" => json!(p::port_book_title(id)),
            "portBookBytes" => json!(p::port_book_bytes(id)),
            "portBookPrice" => json!(p::port_book_price(id)),
            "portBookIds" => json!(p::PORT_BOOKS.iter().map(|b| b.id).collect::<Vec<_>>()),
            _ => panic!("unknown case {name}"),
        }
    });
}
