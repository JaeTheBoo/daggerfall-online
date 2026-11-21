//! The map's quest marks (`src/ui/quest/questMarks.js`): the lens's quests gathered by the map pixel their target
//! stands on, each mark's label and tip cut to size, a host's mark list read back bounded, and the key a redraw
//! compares. Where a pixel is (`pixelOf`) is the host's world lookup; past the Bay it is the world pixel.

use serde_json::{json, Value};

use crate::js::{
    from_units, int_v, is_js_space, num_v, number, number_to_string, slice_units, str_or_empty, strict_eq, t, truthy,
    units,
};
use crate::ui::top::event_map_marks::MarkBox;

pub const QUEST_LEGEND_TEXT: &str = "Quest";
pub const QUEST_MARK_LIFT: f64 = 17.0;
pub const QUEST_TIP_LINES: usize = 5;
pub const QUEST_TIP_TEXT: usize = 80;
pub const QUEST_LABEL_MAX: usize = 120;

/// `remainWords(s)` (src/ui/quest/questRail.js): days and hours, hours and minutes, or minutes (at least one).
pub fn remain_words(s: f64) -> String {
    let d = (s / 86400.0).floor();
    let h = ((s % 86400.0) / 3600.0).floor();
    let m = ((s % 3600.0) / 60.0).floor();
    if d > 0.0 {
        return if h != 0.0 && !h.is_nan() {
            t(
                "quest.remain.daysHours",
                "{d, plural, one {# day} other {# days}} {h, plural, one {# hour} other {# hours}}",
                &json!({ "d": d, "h": h }),
            )
        } else {
            t("quest.remain.days", "{d, plural, one {# day} other {# days}}", &json!({ "d": d }))
        };
    }
    if h > 0.0 {
        return if m != 0.0 && !m.is_nan() {
            t("quest.remain.hoursMin", "{h, plural, one {# hour} other {# hours}} {m} min", &json!({ "h": h, "m": m }))
        } else {
            t("quest.remain.hours", "{h, plural, one {# hour} other {# hours}}", &json!({ "h": h }))
        };
    }
    t("quest.remain.min", "{m} min", &json!({ "m": crate::js::max(1.0, m) }))
}

/// `timeLeftWords(s)` (src/ui/quest/questRail.js): "2 days 3 hours left".
pub fn time_left_words(s: f64) -> String {
    t("quest.remain.left", "{time} left", &json!({ "time": remain_words(s) }))
}

/// `fitHead(head, tail, max)`: `head - tail` in at most `max` code units, the head cut at a word with an ellipsis.
pub fn fit_head(head: &str, tail: &str, max: usize) -> String {
    let tail_u = units(tail).len();
    let room = max as f64 - if tail.is_empty() { 0.0 } else { (tail_u + 3) as f64 };
    let mut h = head.to_string();
    let hu = units(&h);
    if hu.len() as f64 > room {
        let from = crate::js::max(0.0, room - 1.0) as usize;
        let cut = hu[..hu.len().min(from + 1)].iter().rposition(|&c| c == u16::from(b' ')).map_or(-1.0, |i| i as f64);
        let end = if cut > room / 2.0 { cut } else { crate::js::max(0.0, room - 1.0) };
        // slice(0, -1): a negative end counts back from the head's end
        let end = if end < 0.0 { crate::js::max(0.0, hu.len() as f64 + end) } else { end } as usize;
        let kept = from_units(&hu[..end.min(hu.len())]);
        let trimmed = kept.trim_end_matches(|c: char| is_js_space(c) || ",;:/-".contains(c));
        h = format!("{trimmed}\u{2026}");
    }
    if tail.is_empty() {
        h
    } else if h.is_empty() {
        tail.to_string()
    } else {
        format!("{h} - {tail}")
    }
}

fn or_value<'a>(a: Option<&'a Value>, b: Option<&'a Value>) -> String {
    match a.filter(|v| truthy(Some(v))) {
        Some(v) => str_or_empty(Some(v)),
        None => str_or_empty(b),
    }
}

/// A quest on a mark: its title, clock, tracked, building and where.
type Row = (String, Option<f64>, bool, Option<String>, String);

/// `questMapMarks(views, trackedId, pixelOf)`: one mark per map pixel, its quests the tracked first.
pub fn quest_map_marks(views: &Value, tracked_id: &Value, pixel_of: &dyn Fn(&Value) -> Option<Value>) -> Vec<Value> {
    struct At {
        px: f64,
        py: f64,
        town: String,
        place_name: Value,
        quests: Vec<Row>,
        tracked: bool,
    }
    let mut marks: Vec<(String, At)> = Vec::new();
    for v in views.as_array().into_iter().flatten() {
        let Some(find) = v.get("target").and_then(|t| t.get("find")).filter(|f| truthy(Some(f))) else { continue };
        let Some(p) = pixel_of(find) else { continue };
        let (Some(x), Some(y)) = (int_v(p.get("x")), int_v(p.get("y"))) else { continue };
        let key = format!("{},{}", number_to_string(x), number_to_string(y));
        let id = v.get("id");
        let tracked = id.is_some_and(|i| !i.is_null()) && strict_eq(id, Some(tracked_id));
        let words = v.get("words");
        let loc = find.get("locationName");
        let i = match marks.iter().position(|(k, _)| *k == key) {
            Some(i) => i,
            None => {
                let at = At {
                    px: x,
                    py: y,
                    town: or_value(words.and_then(|w| w.get("town")), loc),
                    place_name: loc.cloned().unwrap_or(Value::Null),
                    quests: Vec::new(),
                    tracked: false,
                };
                marks.push((key, at));
                marks.len() - 1
            }
        };
        let at = &mut marks[i].1;
        let building =
            v.get("target").and_then(|t| t.get("buildingName")).filter(|b| !b.is_null()).map(|b| str_or_empty(Some(b)));
        at.quests.push((
            str_or_empty(v.get("title")),
            num_v(v.get("clockSeconds")),
            tracked,
            building,
            or_value(words.and_then(|w| w.get("where")), loc),
        ));
        at.tracked |= tracked;
    }
    let left = |c: Option<f64>| c.filter(|s| s.is_finite()).map_or(String::new(), time_left_words);
    marks
        .into_iter()
        .map(|(_, m)| {
            let mut quests = m.quests;
            quests.sort_by_key(|q| std::cmp::Reverse(q.2));
            let titles: Vec<&str> = quests.iter().map(|q| q.0.as_str()).filter(|s| !s.is_empty()).collect();
            let one = quests.len() == 1;
            let place = if one { quests[0].4.clone() } else { m.town.clone() };
            let line_of = |q: &Row| {
                let head = match &q.3 {
                    Some(b) => format!("{} ({b})", q.0),
                    None => q.0.clone(),
                };
                fit_head(&head, &left(q.1), QUEST_TIP_TEXT)
            };
            let room = QUEST_TIP_LINES - 1;
            let listed = if quests.len() <= room { &quests[..] } else { &quests[..room - 1] };
            let more = quests.len() - listed.len();
            let tip = if one {
                let lines: Vec<String> =
                    [fit_head(&place, "", QUEST_TIP_TEXT), left(quests[0].1)].into_iter().filter(|s| !s.is_empty()).collect();
                json!({ "title": fit_head(titles.first().copied().unwrap_or(QUEST_LEGEND_TEXT), "", QUEST_TIP_TEXT), "lines": lines })
            } else {
                let mut lines = vec![fit_head(&place, "", QUEST_TIP_TEXT)];
                lines.extend(listed.iter().map(line_of));
                if more > 0 {
                    lines.push(t("quest.mark.more", "+{n} more", &json!({ "n": more })));
                }
                json!({ "title": t("quest.mark.many", "{n, plural, one {# quest} other {# quests}}", &json!({ "n": quests.len() })), "lines": lines })
            };
            json!({
                "key": format!("quest:{},{}", number_to_string(m.px), number_to_string(m.py)),
                "px": number(m.px),
                "py": number(m.py),
                "tracked": m.tracked,
                "placeName": m.place_name,
                "label": if titles.is_empty() { place.clone() } else { fit_head(&titles.join(" / "), &place, QUEST_LABEL_MAX) },
                "tip": tip,
                "quests": quests.iter().map(|q| json!({ "title": q.0, "left": left(q.1) })).collect::<Vec<_>>(),
            })
        })
        .collect()
}

/// `readQuestMarks(fn, size, frame)`: a host's quest marks read inside the box, every field bounded.
pub fn read_quest_marks(list: &Value, b: MarkBox) -> Vec<Value> {
    let mut out = Vec::new();
    for m in list.as_array().into_iter().flatten() {
        if !m.is_object() {
            continue;
        }
        let (Some(px), Some(py)) = (int_v(m.get("px")), int_v(m.get("py"))) else { continue };
        if px < b.x0 || py < b.y0 || px >= b.x0 + b.w || py >= b.y0 + b.h {
            continue;
        }
        let quests: Vec<Value> = m
            .get("quests")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .take(12)
            .map(|q| {
                json!({
                    "title": slice_units(&str_or_empty(q.get("title")), QUEST_TIP_TEXT),
                    "left": slice_units(&str_or_empty(q.get("left")), 40),
                })
            })
            .collect();
        let key = match m.get("key") {
            None | Some(Value::Null) => format!("quest:{},{}", number_to_string(px), number_to_string(py)),
            Some(k) => crate::js::value_to_string(k),
        };
        out.push(json!({
            "key": key,
            "px": number(px),
            "py": number(py),
            "x": number(px + 0.5),
            "y": number(py + 0.5),
            "tracked": truthy(m.get("tracked")),
            "label": slice_units(&str_or_empty(m.get("label")), QUEST_LABEL_MAX),
            "placeName": slice_units(&str_or_empty(m.get("placeName")), QUEST_LABEL_MAX),
            "tip": m.get("tip").cloned().unwrap_or(Value::Null),
            "quests": quests,
            "lift": number(QUEST_MARK_LIFT),
        }));
    }
    out
}

/// `questMarksKey(marks)`: the read marks as one string.
pub fn quest_marks_key(marks: &[Value]) -> String {
    marks
        .iter()
        .map(|m| {
            format!(
                "{}@{},{}|{}|{}",
                m["key"].as_str().unwrap_or(""),
                number_to_string(m["px"].as_f64().unwrap_or(f64::NAN)),
                number_to_string(m["py"].as_f64().unwrap_or(f64::NAN)),
                u8::from(m["tracked"].as_bool().unwrap_or(false)),
                m["label"].as_str().unwrap_or("")
            )
        })
        .collect::<Vec<_>>()
        .join(";")
}
