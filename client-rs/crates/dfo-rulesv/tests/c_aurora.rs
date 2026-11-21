//! world/tamriel/skyrimAurora.js against the JS (conformance/rulesv/c_aurora.mjs), on the land the fixture wrote.
mod common;

use std::cell::{Cell, RefCell};

use common::{cases, check, f, num};
use serde_json::{json, Value};

use dfo_rulesv::aurora_sky::*;

/// The land as the fixture wrote it: the half-cell grid, and per pixel case its theatre, its picture point and the
/// sea scan's probes in order (each answered in turn, the last at the point it was asked at).
struct Land {
    grid: Vec<u8>,
    theatre: i32,
    picture: (f64, f64),
    probes: RefCell<std::vec::IntoIter<u8>>,
    last: Option<(f64, f64)>,
    seen: Cell<Option<(f64, f64)>>,
}

fn theatre_of(letter: u8) -> i32 {
    i32::from(letter) - 98
}

impl AuroraLand for Land {
    fn theatre_at(&self, _px: f64, _py: f64) -> i32 {
        self.theatre
    }
    fn theatre_at_picture(&self, x: f64, y: f64) -> i32 {
        let on_grid =
            (x - 0.25) % 0.5 == 0.0 && (y - 0.25) % 0.5 == 0.0 && x >= 0.0 && y >= 0.0 && x < 320.0 && y < 200.0;
        if on_grid && self.probes.borrow().len() == 0 {
            let (i, j) = (((x - 0.25) / 0.5) as usize, ((y - 0.25) / 0.5) as usize);
            return theatre_of(self.grid[j * 640 + i]);
        }
        self.seen.set(Some((x, y)));
        theatre_of(self.probes.borrow_mut().next().expect("a probe past the JS's scan"))
    }
    fn bay_to_picture(&self, _x: f64, _y: f64) -> (f64, f64) {
        self.picture
    }
    fn land_version(&self) -> u64 {
        0
    }
}

fn pair(v: &Value) -> (f64, f64) {
    (f(&v[0]), f(&v[1]))
}

fn aurora(a: Aurora) -> Value {
    json!({ "weight": num(a.weight), "hang": num(a.hang) })
}

#[test]
fn aurora_sky() {
    let all = cases("c_aurora.json");
    let grid = all.iter().find(|c| c[0] == "land").unwrap()[2].as_str().unwrap().as_bytes().to_vec();
    let rows_land = Land {
        grid: grid.clone(),
        theatre: -1,
        picture: (0.0, 0.0),
        probes: RefCell::new(Vec::new().into_iter()),
        last: None,
        seen: Cell::new(None),
    };
    check("c_aurora.json", 800, |name, a| match name {
        "land" => all.iter().find(|c| c[0] == "land").unwrap()[2].clone(),
        "skyrimRows" => {
            let (n, s) = AuroraSky::default().skyrim_rows(&rows_land);
            json!([num(n), num(s)])
        }
        "night" => {
            let m = f(&a[0]);
            let night = aurora_night(m);
            json!({ "night": num(night), "base": num(aurora_night_base(night)), "strength": num(aurora_night_strength(m)), "dark": num(aurora_dark(m)) })
        }
        "clear" => num(aurora_clear(f(&a[0]), a[1] == true)),
        "roll" => num(aurora_roll(f(&a[0]), f(&a[1]))),
        "pixel" => {
            let at = &a[0];
            let land = Land {
                grid: grid.clone(),
                theatre: f(&a[1]) as i32,
                picture: pair(&a[2]),
                probes: RefCell::new(a[3].as_str().unwrap().as_bytes().to_vec().into_iter()),
                last: (!a[4].is_null()).then(|| pair(&a[4])),
                seen: Cell::new(None),
            };
            let at = AuroraAt {
                px: f(&at["px"]),
                py: f(&at["py"]),
                minute_of_day: f(&at["minuteOfDay"]),
                sky_minutes: f(&at["skyMinutes"]),
                cover: f(&at["cover"]),
                night_sky: at["nightSky"] == true,
                decks: at["decks"] == true,
            };
            // each answer from a fresh page, as the JS's caches keyed on this pixel give the same
            let theatre = AuroraSky::default().sky_theatre_at(&land, at.px, at.py);
            assert_eq!(land.probes.borrow().len(), 0, "the sea scan stopped short of the JS's");
            assert_eq!(land.seen.get(), land.last, "the sea scan's last probe stood elsewhere");
            let fresh = || {
                *land.probes.borrow_mut() = a[3].as_str().unwrap().as_bytes().to_vec().into_iter();
                AuroraSky::default()
            };
            let lat = fresh().aurora_latitude(&land, at.px, at.py);
            let s = fresh().aurora_sky(&land, &at);
            let t = fresh().aurora_target(&land, &at);
            json!({ "theatre": theatre, "lat": lat.map(num), "sky": aurora(s), "target": aurora(t) })
        }
        other => panic!("unknown case {other}"),
    });
}
