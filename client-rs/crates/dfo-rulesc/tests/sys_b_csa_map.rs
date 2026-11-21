//! The boat's sea chart against the JS: conformance/fixtures/rulesc/b_csa_map.json.

mod common;

use common::{f, num};
use dfo_rulesc::systems::come_sail_away::map as m;
use serde_json::{json, Value};

fn fit(v: &Value) -> m::Fit {
    if v.is_null() {
        m::Fit::default()
    } else {
        m::Fit { ox: f(&v["ox"]), oy: f(&v["oy"]), ppu: f(&v["ppu"]) }
    }
}

fn p2(v: &Value) -> [f64; 2] {
    [f(&v[0]), f(&v[1])]
}

fn screen(v: &Value) -> m::Rect {
    let g = |k: &str| v.get(k).map_or(0.0, f);
    m::Rect { x: g("x"), y: g("y"), w: g("width"), h: g("height") }
}

fn rect(v: &Value) -> m::Rect {
    m::Rect { x: f(&v["x"]), y: f(&v["y"]), w: f(&v["w"]), h: f(&v["h"]) }
}

fn rect_out(r: m::Rect) -> Value {
    json!({ "x": num(r.x), "y": num(r.y), "w": num(r.w), "h": num(r.h) })
}

fn marker(v: &Value) -> m::Marker {
    m::Marker {
        position: p2(&v["position"]),
        label: v["label"].as_str().unwrap().into(),
        color: v["color"].clone(),
        sheet: v.get("sheet").and_then(Value::as_str).map(str::to_string),
    }
}

#[test]
fn csa_map() {
    // the fixture's made bitmap (no game bytes): each index from its column and row
    let bitmap: Vec<u8> = (0..320 * 200).map(|i| (((i % 320) * 31 + (i / 320) * 17) % 256) as u8).collect();
    let color_of = |i: u8| [i, 255 - i, ((u32::from(i) * 7) % 256) as u8];
    common::check("b_csa_map.json", 400, |name, a| match name {
        "mapSheetAt" => {
            let p = a.get(1).and_then(Value::as_array).map(|p| (f(&p[0]), f(&p[1])));
            json!(m::map_sheet_at(p, &fit(&a[0])))
        }
        "tamrielCrossAt" => {
            let r = m::Rect { x: 10.0, y: 20.0, w: 800.0, h: 500.0 };
            Value::Array(m::tamriel_cross_at(p2(&a[1]), r, &fit(&a[0])).iter().map(|x| num(*x)).collect())
        }
        "mapRect" => rect_out(m::map_rect(screen(&a[0]), p2(&a[1]))),
        "sheetRect" => rect_out(m::sheet_rect(screen(&a[0]), p2(&a[1]), a[2].as_str())),
        "guiMouse" => Value::Array(m::gui_mouse(f(&a[0]), p2(&a[1])).iter().map(|x| num(*x)).collect()),
        "mapPixelUnder" => Value::Array(m::map_pixel_under(rect(&a[0]), p2(&a[1])).iter().map(|x| num(*x)).collect()),
        "guiRectContains" => json!(m::gui_rect_contains(rect(&a[0]), p2(&a[1]))),
        "savedMarker" => m::saved_marker(&marker(&a[0])),
        "markerOn" => json!(m::marker_on(&marker(&a[0]), p2(&a[1]), a[2].as_str())),
        "markerDistance" => num(m::marker_distance(&marker(&a[0]), p2(&a[1]), a[2].as_str())),
        "dayOfMonthWithSuffix" => json!(m::day_of_month_with_suffix(f(&a[0]))),
        "markerLabel" => json!(m::marker_label(p2(&a[0]), a[1].as_str().unwrap(), a[2].as_str().unwrap())),
        "csFloatString" => json!(m::cs_float_string(f(&a[0]))),
        "labels" => json!([m::MAP_MARKER_MODE_LABELS, m::MAP_HELP_LINES]),
        "travelMapPicture" => {
            let p = m::travel_map_picture(&bitmap, 320, &color_of, f(&a[0]) as usize, f(&a[1]) as usize);
            json!([p.width, p.height, p.data])
        }
        "tamrielMapPicture" => {
            let p = m::tamriel_map_picture(&bitmap[..36], 9, 4, &color_of);
            json!([p.width, p.height, p.data])
        }
        "mapOverlayDraws" => {
            let o = &a[1];
            let g = |k: &str| f(&o[k]);
            let ov = m::Overlay {
                screen_rect: screen(&o["screenRect"]),
                screen: p2(&o["screen"]),
                scale: p2(&o["scale"]),
                mouse: p2(&o["mouse"]),
                unscaled_time: g("unscaledTime"),
                showing_position: o["showingPosition"] == true,
                pixel: p2(&o["pixel"]),
                markers: o["markers"].as_array().unwrap().iter().map(marker).collect(),
                marker_mode: g("markerMode") as usize,
                opacity: g("opacity"),
                line_thickness: g("lineThickness"),
                marker_thickness: g("markerThickness"),
                outline_thickness: g("outlineThickness"),
                marker_thickness_raw: g("markerThicknessRaw"),
                click_range: g("clickRange"),
            };
            json!(m::map_overlay_draws(&ov, &fit(&a[0])))
        }
        _ => panic!("unknown case {name}"),
    });
}
