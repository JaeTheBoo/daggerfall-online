//! src/net/herald/heraldCard.js: the heralds' one Discord card. Pure and the relay's; nothing here fetches.
//!
//! Full paths of the JS this module ports: `src/net/herald/heraldCard.js`.

use serde_json::{json, Map, Value};

use super::util::js_num_str;
use crate::js::is_safe_integer;

/// src/net/herald/heraldCard.js `HERALD_FAMILIES`: each event's card - key, author line, edge colour, thread setting.
pub const HERALD_FAMILIES: [(&str, &str, u32, &str); 5] = [
    ("gate", "Dagon's Breach", 0xe2554c, "gateThread"),
    ("serpent", "The Sea Serpent", 0x3fd6c6, "serpentThread"),
    ("abyss", "The Abyss Dungeon", 0xe8b24a, "sdThread"),
    ("spire", "The Battlespire", 0xffd56a, "egThread"),
    ("ketch", "The Sky-Ketch", 0x7cc4ff, "ktThread"),
];
/// src/net/herald/heraldCard.js `HERALD_CONTENT_MAX`.
pub const HERALD_CONTENT_MAX: usize = 2000;
/// src/net/herald/heraldCard.js `HERALD_TITLE_MAX`.
pub const HERALD_TITLE_MAX: usize = 256;
/// src/net/herald/heraldCard.js `HERALD_TEXT_MAX`.
pub const HERALD_TEXT_MAX: usize = 4096;
/// src/net/herald/heraldCard.js `HERALD_FIELDS_MAX`.
pub const HERALD_FIELDS_MAX: usize = 25;
/// src/net/herald/heraldCard.js `HERALD_FIELD_NAME_MAX`.
pub const HERALD_FIELD_NAME_MAX: usize = 256;
/// src/net/herald/heraldCard.js `HERALD_FIELD_VALUE_MAX`.
pub const HERALD_FIELD_VALUE_MAX: usize = 1024;
/// src/net/herald/heraldCard.js `HERALD_FOOTER_MAX`.
pub const HERALD_FOOTER_MAX: usize = 2048;
/// src/net/herald/heraldCard.js `HERALD_EMBED_MAX`: the whole embed's bound.
pub const HERALD_EMBED_MAX: usize = 6000;
/// src/net/wire.js `NAME_MAX`.
const NAME_MAX: usize = 24;

fn family(key: &str) -> Option<&'static (&'static str, &'static str, u32, &'static str)> {
    HERALD_FAMILIES.iter().find(|f| f.0 == key)
}

/// JS `String(v ?? '')` for the plain JSON values.
fn js_string(v: Option<&Value>) -> String {
    match v {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Bool(b)) => b.to_string(),
        Some(Value::Number(n)) => js_num_str(n.as_f64().unwrap_or(f64::NAN)),
        Some(Value::Array(a)) => a.iter().map(|x| js_string(Some(x))).collect::<Vec<_>>().join(","),
        Some(Value::Object(_)) => "[object Object]".into(),
    }
}

fn u16_len(s: &str) -> usize {
    s.encode_utf16().count()
}

/// The first `n` UTF-16 units of `s` (a cut inside a pair keeps a replacement character).
fn u16_slice(s: &str, n: usize) -> String {
    String::from_utf16_lossy(&s.encode_utf16().take(n).collect::<Vec<_>>())
}

/// src/net/herald/heraldCard.js `heraldCss`: a family's colour as a stylesheet writes it.
pub fn herald_css(fam: &str) -> String {
    format!("#{:06x}", family(fam).map_or(0, |f| f.2))
}

fn webhook_ok(s: &str) -> bool {
    let Some(rest) = s.strip_prefix("https://") else { return false };
    let rest = rest.strip_prefix("ptb.").or_else(|| rest.strip_prefix("canary.")).unwrap_or(rest);
    let Some(rest) = rest.strip_prefix("discord") else { return false };
    let rest = rest.strip_prefix("app").unwrap_or(rest);
    let Some(rest) = rest.strip_prefix(".com/api") else { return false };
    let mut rest = rest;
    if let Some(v) = rest.strip_prefix("/v") {
        let d = v.bytes().take_while(u8::is_ascii_digit).count();
        if (1..=2).contains(&d) {
            rest = &v[d..];
        }
    }
    let Some(rest) = rest.strip_prefix("/webhooks/") else { return false };
    let Some((id, token)) = rest.split_once('/') else { return false };
    (1..=20).contains(&id.len())
        && id.bytes().all(|b| b.is_ascii_digit())
        && (1..=128).contains(&token.len())
        && token.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

fn snowflake_ok(s: &str) -> bool {
    (15..=21).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit())
}

/// src/net/herald/heraldCard.js `heraldWebhook`: the channel's webhook, or None.
pub fn herald_webhook(raw: Option<&Value>) -> Option<String> {
    let s = js_string(raw);
    let s = super::util::js_trim(&s);
    webhook_ok(s).then(|| s.to_string())
}

/// src/net/herald/heraldCard.js `heraldRole`: the role a post pings, or None.
pub fn herald_role(raw: Option<&Value>) -> Option<String> {
    let s = js_string(raw);
    let s = super::util::js_trim(&s);
    snowflake_ok(s).then(|| s.to_string())
}

/// src/net/herald/heraldCard.js `heraldThread`: a family's thread, or None.
pub fn herald_thread(raw: Option<&Value>) -> Option<String> {
    herald_role(raw)
}

/// src/net/herald/heraldCard.js `heraldPostUrl`: the webhook, into a thread when one is named.
pub fn herald_post_url(hook: &str, thread: Option<&str>) -> String {
    match thread {
        Some(t) if !t.is_empty() => format!("{hook}?thread_id={t}"),
        _ => hook.to_string(),
    }
}

/// src/net/herald/heraldCard.js `heraldName`: a name as a post says it - never a hyphen first, at most NAME_MAX.
pub fn herald_name(n: Option<&Value>) -> String {
    let kept: String = js_string(n).chars().filter(|c| c.is_ascii_alphanumeric() || " '-".contains(*c)).collect();
    // only spaces survive the filter, so `\s+` is a run of them
    let mut one = String::new();
    for c in kept.chars() {
        if !(c == ' ' && one.ends_with(' ')) {
            one.push(c);
        }
    }
    let lead = one.trim().trim_start_matches(['-', ' ']);
    lead.chars().take(NAME_MAX).collect::<String>().trim().to_string()
}

/// src/net/herald/heraldCard.js `heraldStamp`: an instant as Discord draws it in each reader's own time.
pub fn herald_stamp(ms: f64, style: &str) -> String {
    format!("<t:{}:{style}>", js_num_str((ms / 1000.0).floor()))
}

/// src/net/herald/heraldCard.js `heraldWhen`: "14:32 (in 15 minutes)".
pub fn herald_when(ms: f64) -> String {
    format!("{} ({})", herald_stamp(ms, "t"), herald_stamp(ms, "R"))
}

/// src/net/herald/heraldCard.js `heraldList`: "Ann", "Ann and Bran", "Ann, Bran and Cid".
pub fn herald_list(xs: &[String]) -> String {
    match xs {
        [] => String::new(),
        [one] => one.clone(),
        [head @ .., last] => format!("{} and {last}", head.join(", ")),
    }
}

/// src/net/herald/heraldCard.js `heraldWho`: the names a post may say, and how many more of the `n` who fought.
pub fn herald_who(names: Option<&Value>, n: Option<&Value>) -> String {
    let mut shown: Vec<String> = names
        .and_then(Value::as_array)
        .map(|a| a.iter().map(|x| herald_name(Some(x))).filter(|s| !s.is_empty()).collect())
        .unwrap_or_default();
    if shown.is_empty() {
        return String::new();
    }
    let n = n.map_or(Some(0.0), Value::as_f64).filter(|x| is_safe_integer(*x));
    let others = n.map_or(0.0, |n| (n - shown.len() as f64).max(0.0));
    if others != 0.0 {
        shown.push(format!("{} other{}", js_num_str(others), if others == 1.0 { "" } else { "s" }));
    }
    herald_list(&shown)
}

/// src/net/herald/heraldCard.js `clip`: a string held to `max` UTF-16 units, cut with an ellipsis.
fn clip(v: &str, max: usize) -> String {
    if u16_len(v) > max {
        format!("{}\u{2026}", u16_slice(v, max.saturating_sub(1)))
    } else {
        v.to_string()
    }
}

/// src/net/herald/heraldCard.js `heraldEmbedSize`: the characters a card's embed counts against HERALD_EMBED_MAX.
pub fn herald_embed_size(body: &Value) -> usize {
    let e = &body["embeds"][0];
    let mut n = [&e["title"], &e["description"], &e["footer"]["text"], &e["author"]["name"]]
        .iter()
        .map(|s| u16_len(&js_string(Some(s))))
        .sum::<usize>();
    if let Some(fields) = e["fields"].as_array() {
        n += fields
            .iter()
            .map(|f| u16_len(&js_string(Some(&f["name"]))) + u16_len(&js_string(Some(&f["value"]))))
            .sum::<usize>();
    }
    n
}

fn truthy(v: Option<&Value>) -> bool {
    crate::peer::util::truthy(v)
}

/// src/net/herald/heraldCard.js `heraldCard`: a Discord webhook body - one embed in the family's colour, content only when it pings.
/// `o` is the JS options object: `family`, `moment`, `title`, `text`, `fields` (`[name, value, inline?]`), `role`, `ping`.
pub fn herald_card(o: &Value) -> Value {
    let fam = o["family"].as_str().and_then(family).unwrap_or(&HERALD_FAMILIES[0]);
    let r = herald_role(o.get("role"));
    let mut shown: Vec<Value> = Vec::new();
    let fields = o.get("fields").and_then(Value::as_array).cloned().unwrap_or_default();
    for f in &fields {
        let (name, value) = (f.get(0), f.get(1));
        let inline = f.get(2).cloned().unwrap_or(Value::Bool(true));
        let (vs, ns) = (js_string(value), js_string(name));
        if !super::util::js_trim(&vs).is_empty() && !super::util::js_trim(&ns).is_empty() {
            shown.push(json!({"name": clip(&ns, HERALD_FIELD_NAME_MAX), "value": clip(&vs, HERALD_FIELD_VALUE_MAX), "inline": inline}));
        }
    }
    let mut embed = Map::new();
    embed.insert("author".into(), json!({"name": fam.1}));
    let title = clip(&js_string(o.get("title")), HERALD_TITLE_MAX);
    embed.insert("title".into(), json!(title));
    embed.insert("color".into(), json!(fam.2));
    if truthy(o.get("text")) {
        embed.insert("description".into(), json!(clip(&js_string(o.get("text")), HERALD_TEXT_MAX)));
    }
    if !shown.is_empty() {
        shown.truncate(HERALD_FIELDS_MAX);
        embed.insert("fields".into(), Value::Array(shown));
    }
    embed.insert("footer".into(), json!({"text": clip(&js_string(o.get("moment")), HERALD_FOOTER_MAX)}));
    let size = |e: &Map<String, Value>| herald_embed_size(&json!({"embeds": [e]}));
    let over = size(&embed) as f64 - HERALD_EMBED_MAX as f64;
    if over > 0.0 {
        if let Some(d) = embed.get("description").and_then(Value::as_str).filter(|d| !d.is_empty()) {
            let keep = (u16_len(d) as f64 - over).max(1.0) as usize;
            let cut = clip(d, keep);
            embed.insert("description".into(), json!(cut));
        }
    }
    while size(&embed) > HERALD_EMBED_MAX {
        let Some(Value::Array(fs)) = embed.get_mut("fields") else { break };
        if fs.is_empty() {
            break;
        }
        fs.pop();
        if fs.is_empty() {
            embed.remove("fields");
        }
    }
    let mut body = Map::new();
    body.insert("embeds".into(), json!([embed]));
    body.insert("allowed_mentions".into(), r.as_ref().map_or(json!({"parse": []}), |r| json!({"roles": [r]})));
    if let Some(r) = r {
        let ping = if truthy(o.get("ping")) { js_string(o.get("ping")) } else { title };
        body.insert("content".into(), json!(clip(&format!("<@&{r}> {ping}"), HERALD_CONTENT_MAX)));
    }
    Value::Object(body)
}
