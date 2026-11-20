//! A guild's heraldry as a swatch (src/ui/heraldrySwatch.js): its small shield beside a guild's tag, in the siege HUD
//! and in the Chronicle. The picture is [`super::shield_image`]; the words a reader gets are heraldryText. A face asked
//! every frame repaints only when the arms change ([`paint_swatch`]). Where a face finds the arms: [`HeraldryLookup`]
//! over dfo-netrest's heraldryIndex, and which guild a Chronicle row is about: [`chronicle_guild_of`].

use dfo_netrest::side::heraldry::{arms_named, heraldry_index, Herald};
use dfo_scene::naval::flag::{heraldry_of, Arms};
use dfo_ui::image::UiImage;
use serde_json::Value;

use super::{heraldry_key, heraldry_text, js_round, shield_image, shield_svg};

/// HERALDRY_SWATCH_CLASS.
pub const HERALDRY_SWATCH_CLASS: &str = "dfherald";
/// HERALDRY_SWATCH_PX: a swatch's width in the text it stands in.
pub const HERALDRY_SWATCH_PX: u32 = 14;

/// encodeURIComponent.
fn uri_component(s: &str) -> String {
    let keep = |b: u8| b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b);
    s.bytes().map(|b| if keep(b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

/// heraldrySwatchSrc: the swatch's shield as a data: URI, or '' for none.
pub fn heraldry_swatch_src(heraldry: &Arms) -> String {
    let svg = shield_svg(heraldry, HERALDRY_SWATCH_PX as f64);
    if svg.is_empty() {
        String::new()
    } else {
        format!("data:image/svg+xml;charset=utf-8,{}", uri_component(&svg))
    }
}

/// The picture a swatch shows (the JS's `<img>`): its shield, its words, whether it shows, and the arms last painted.
#[derive(Clone, Debug, Default)]
pub struct Swatch {
    /// The shield's width, pixels; its height is 1.04 of it, rounded.
    pub size: u32,
    pub image: Option<UiImage>,
    pub alt: String,
    pub title: String,
    pub shown: bool,
    painted: Option<String>,
}

impl Swatch {
    /// The picture's height (the `<img>`'s height attribute).
    pub fn height(&self) -> u32 {
        js_round(self.size as f64 * 1.04) as u32
    }
}

/// paintSwatch: paints `img` with `heraldry`, or hides it for none; only a change of arms repaints. Whether it shows.
pub fn paint_swatch(img: &mut Swatch, heraldry: &Arms) -> bool {
    let h = heraldry_of(heraldry);
    let key = h.as_ref().map_or(String::new(), heraldry_key);
    if img.painted.as_deref() == Some(key.as_str()) {
        return h.is_some();
    }
    img.painted = Some(key);
    match &h {
        Some(h) => {
            img.image = shield_image(h, img.size);
            img.alt = heraldry_text(h);
            img.title = heraldry_text(h);
        }
        None => img.alt.clear(),
    }
    img.shown = h.is_some();
    h.is_some()
}

/// heraldrySwatch: a guild's swatch `size` pixels wide, or None for a guild with no arms.
pub fn heraldry_swatch(heraldry: &Arms, size: u32) -> Option<Swatch> {
    heraldry_of(heraldry)?;
    let mut img = Swatch { size, ..Swatch::default() };
    paint_swatch(&mut img, heraldry);
    Some(img)
}

/// A heraldry row (heraldryOf's JSON) as [`Arms`].
pub fn arms_of(v: &Value) -> Arms {
    let s = |k: &str| v.get(k).and_then(Value::as_str).map(str::to_string);
    Arms {
        field: s("field").unwrap_or_default(),
        border: s("border").unwrap_or_default(),
        device: s("device").unwrap_or_default(),
        division: s("division"),
        field2: s("field2"),
        charge: s("charge"),
    }
}

/// heraldryLookup: the index by tag, built again only when the sources change. The JS compares the sources by
/// object; here by value.
#[derive(Default)]
pub struct HeraldryLookup {
    seen: Vec<Value>,
    index: Vec<(String, Herald)>,
}

impl HeraldryLookup {
    /// `(tag, name)`: the guild's arms, or None; with `name` (a Chronicle row's guild as it was that day), only
    /// where the guild holding the tag now bears that name too.
    pub fn arms(&mut self, sources: &[Value], tag: &str, name: Option<Option<&str>>) -> Option<Arms> {
        if tag.is_empty() {
            return None;
        }
        if self.seen != sources {
            self.seen = sources.to_vec();
            self.index = heraldry_index(sources);
        }
        arms_named(&self.index, tag, name).map(arms_of)
    }
}

/// The guild each Chronicle row's line names first, where it is not `guild`.
fn chronicle_first(kind: &str) -> &'static str {
    match kind {
        "contested" => "a",
        "siege-forfeit" => "against",
        "siege-void" => "holder",
        "fealty-sworn" | "fealty-tribute" | "fealty-lapsed" => "vassal",
        "fealty-broken" => "breaker",
        _ => "guild",
    }
}

/// chronicleGuildOf: the guild a Chronicle row is about (`{ name, tag }` as it was that day), or None for a row that
/// names none.
pub fn chronicle_guild_of(row: &Value) -> Option<&Value> {
    let kind = row.get("kind").and_then(Value::as_str).unwrap_or("");
    let d = row.get("data")?;
    // a void Tourney's line names neither guild
    if kind == "siege-void" && d.get("battle").and_then(Value::as_str) == Some("tourney") {
        return None;
    }
    // a voided battle names the holder it went back to, if any, never its attacker
    let g = if kind == "siege-voided" {
        let restored = d.get("restored").is_some_and(|r| match r {
            Value::Null | Value::Bool(false) => false,
            Value::Number(n) => n.as_f64().is_some_and(|n| n != 0.0),
            Value::String(s) => !s.is_empty(),
            _ => true,
        });
        if restored {
            d.get("holder")
        } else {
            None
        }
    } else {
        d.get(chronicle_first(kind))
    }?;
    g.get("tag").and_then(Value::as_str).filter(|t| !t.is_empty()).map(|_| g)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn wolf() -> Arms {
        Arms { field: "azure".into(), border: "gold".into(), device: "wolf".into(), ..Arms::default() }
    }

    #[test]
    fn the_src_is_the_shield_as_a_uri() {
        let src = heraldry_swatch_src(&wolf());
        assert!(src.starts_with("data:image/svg+xml;charset=utf-8,%3Csvg%20xmlns%3D%22http%3A%2F%2F"));
        assert_eq!(heraldry_swatch_src(&Arms::default()), "");
    }

    #[test]
    fn a_swatch_paints_only_a_change() {
        let mut s = heraldry_swatch(&wolf(), 14).unwrap();
        assert!(s.shown);
        assert_eq!((s.height(), s.title.as_str()), (15, "Azure bordered Gold, a Wolf"));
        assert_eq!(s.image.as_ref().map(|i| (i.width, i.height)), Some((14, 15)));
        s.image = None;
        assert!(paint_swatch(&mut s, &wolf()));
        assert!(s.image.is_none(), "the same arms are not painted again");
        assert!(!paint_swatch(&mut s, &Arms::default()));
        assert!(!s.shown && s.alt.is_empty());
        assert!(heraldry_swatch(&Arms::default(), 14).is_none());
    }

    #[test]
    fn the_lookup_finds_arms_by_tag_and_name() {
        let src = vec![
            json!({ "tag": "WLF", "name": "Wolves", "heraldry": { "field": "azure", "border": "gold", "device": "wolf" } }),
        ];
        let mut l = HeraldryLookup::default();
        assert_eq!(l.arms(&src, "WLF", None), Some(wolf()));
        assert_eq!(l.arms(&src, "WLF", Some(Some("Wolves"))), Some(wolf()));
        assert_eq!(l.arms(&src, "WLF", Some(Some("Bears"))), None);
        assert_eq!(l.arms(&src, "", None), None);
    }

    #[test]
    fn a_chronicle_row_names_its_guild() {
        let g = json!({ "name": "Wolves", "tag": "WLF" });
        assert_eq!(chronicle_guild_of(&json!({ "kind": "seat-taken", "data": { "guild": g } })), Some(&g));
        assert_eq!(
            chronicle_guild_of(&json!({ "kind": "contested", "data": { "a": g, "guild": {"tag": "X"} } })),
            Some(&g)
        );
        assert_eq!(
            chronicle_guild_of(&json!({ "kind": "siege-void", "data": { "battle": "tourney", "holder": g } })),
            None
        );
        assert_eq!(
            chronicle_guild_of(&json!({ "kind": "siege-voided", "data": { "restored": true, "holder": g } })),
            Some(&g)
        );
        assert_eq!(chronicle_guild_of(&json!({ "kind": "siege-voided", "data": { "holder": g, "guild": g } })), None);
        assert_eq!(chronicle_guild_of(&json!({ "kind": "fealty-broken", "data": { "breaker": { "tag": "" } } })), None);
    }
}
