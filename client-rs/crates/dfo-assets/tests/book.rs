//! Every BOOKS/BOK#####.TXT reads the same header, price and page tokens as src/formats/bookFile.js
//! (conformance/assets/book.mjs).
mod canon;
mod common;
use dfo_assets::book::{message_to_book_filename, BookFile};

#[test]
fn every_book_matches_the_js_reader() {
    let Some((arena2, fx)) = common::fixture("book") else {
        eprintln!("skipped: no ARENA2 or no fixture (node conformance/run-all.mjs)");
        return;
    };
    let dir = std::fs::read_dir(&arena2)
        .unwrap()
        .filter_map(|e| e.ok())
        .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case("BOOKS"))
        .unwrap()
        .path();
    let books = fx["books"].as_object().unwrap();
    assert_eq!(books.len(), 90);
    for (name, want) in books {
        let bytes = common::read_arena2(&dir, name);
        let b = BookFile::load(&bytes);
        if want.get("error").is_some() {
            assert!(b.is_err(), "{name}");
            continue;
        }
        let b = b.unwrap();
        assert_eq!(b.title, want["title"].as_str().unwrap(), "{name}");
        assert_eq!(b.author, want["author"].as_str().unwrap(), "{name}");
        assert_eq!(b.is_naughty, want["isNaughty"].as_bool().unwrap(), "{name}");
        assert_eq!(b.price as u64, want["headerPrice"].as_u64().unwrap(), "{name}");
        assert_eq!(b.price_seed as u64, want["seed"].as_u64().unwrap(), "{name}");
        // The JS reader's classic price is one DFRandom draw from that seed, 300..=800: pinned here for the rules.
        let next = b.price_seed.wrapping_mul(1103515245).wrapping_add(12345);
        assert_eq!((((next >> 16) & 0x7fff) % 501 + 300) as u64, want["price"].as_u64().unwrap(), "{name}");
        assert_eq!(b.page_count as u64, want["pageCount"].as_u64().unwrap(), "{name}");
        assert_eq!(serde_json::to_value(&b.page_offsets).unwrap(), want["pageOffsets"], "{name}");
        for (i, h) in want["pages"].as_array().unwrap().iter().enumerate() {
            assert_eq!(canon::canon_hash(&b.page_tokens(i).unwrap()), h.as_str().unwrap(), "{name} page {i}");
        }
        assert!(b.page_tokens(b.page_count as usize).is_err());
    }
    let names: Vec<String> = [0, 7, 0x1ff, 111].into_iter().map(message_to_book_filename).collect();
    assert_eq!(serde_json::to_value(names).unwrap(), fx["filenames"]);
}
