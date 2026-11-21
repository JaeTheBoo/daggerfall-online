//! `src/poi/poiText.js`: the POI editor's and approver's sentences, in English (the text core's base words; the
//! other languages are the text core's tables, not ported here): a law problem, a glTF refusal or warning, a mesh's
//! or a picture's refusal, a change a submission makes, a pack refused, and where a problem is.
//!
//! The patterns are the JS's, word for word, said by the ICU subset the text core speaks: `{x}`, `{x, number}`
//! (en-US: grouped, at most three decimals, halves away from zero), `plural` (English: one for 1) and `select`.

use super::js::{self, num_str};
use serde_json::{json, Value};

const PROBLEM: &[(&str, &str)] = &[
    ("not-object", "This is not a POI document."),
    ("not-json", "The document cannot be written out."),
    ("too-large", "The document is too large ({bytes, number} bytes; at most {max, number})."),
    ("version", "Made for another version of the editor."),
    ("id", "Its id is malformed."),
    ("name", "Give it a name of up to {max} characters."),
    ("about", "The description is too long (at most {max} characters)."),
    ("tags", "At most {max} tags."),
    ("tag", "A tag is 1 to {max} characters."),
    ("missing", "Its place on the map is missing."),
    ("px", "It stands off the map, east or west."),
    ("py", "It stands off the map, north or south."),
    ("in-pixel", "Its spot is outside its map square."),
    ("height", "It stands too high or too low (at most {max} m)."),
    ("ground", "Choose how it stands: on the ground, or at a fixed height."),
    ("quat", "Its rotation is not valid."),
    ("size", "Its size is between {min} and {max}."),
    ("parts-none", "Add at least one part."),
    ("parts-many", "At most {max} parts."),
    ("key", "A part's key is malformed."),
    ("key-twice", "Two parts share the key {key}."),
    ("part-name", "A part's name is too long (at most {max} characters)."),
    ("mesh-ref", "A part names no model."),
    ("offset", "It is too far from the POI's origin (at most {max} m)."),
    ("scale", "Each side's scale is between {min} and {max}."),
    ("collide", "Choose whether it is solid."),
    ("bool", "A switch is neither on nor off."),
    ("materials", "A part has 1 to {max} materials."),
    ("texture-ref", "A material names a picture wrongly."),
    ("color4", "A color is out of range."),
    ("color3", "A light's color is out of range."),
    ("emissive-color", "A glow's color is between 0 and {max}."),
    ("alpha", "Choose opaque, cutout or see-through."),
    ("cutoff", "A cutout's threshold is between 0 and 1."),
    ("wrap", "Choose repeat, clamp or mirror for each side of a picture."),
    ("filter", "Choose smooth or pixelated."),
    ("uv", "A picture's placement is out of range."),
    ("unknown", "It holds a field the editor does not know."),
    ("lights", "At most {max} lights."),
    ("radius", "A light reaches between {min} and {max} m."),
    ("intensity", "A light's strength is between 0 and {max}."),
    ("label", "The map label is too long (at most {max} characters)."),
    ("not-uploaded", "A model or picture it names has not been uploaded."),
    ("not-a-mesh", "It names a picture where a model belongs."),
    ("not-a-texture", "It names a model where a picture belongs."),
    ("material-count", "Its model has {want, plural, one {# material} other {# materials}}; the part has {have}."),
    ("budget-triangles", "It draws too many triangles ({have, number}; at most {max, number}). Simplify a model, or stand fewer parts."),
    ("budget-vertices", "Its parts hold too many vertices together ({have, number}; at most {max, number}). Simplify a model, or stand fewer parts."),
    ("budget-bytes", "Its models and pictures are too large together ({have, number} MB; at most {max, number} MB)."),
    ("budget-pixels", "Its pictures are too large together ({have, number} megapixels; at most {max, number}). Use smaller pictures, or fewer."),
    ("budget-reach", "It reaches too far from its place ({have, number} m; at most {max, number} m)."),
];

const GLTF: &[(&str, &str)] = &[
    ("not-gltf", "This is not a glTF 2.0 file."),
    ("not-gltf2", "This glTF file is not version 2.0. Export it again as glTF 2.0."),
    ("glb-chunk", "This .glb file is damaged: a part of it is missing or cut short."),
    ("glb-no-json", "This .glb file has no scene in it."),
    ("glb-no-bin", "This .glb file is missing its binary data."),
    ("data-uri", "A file embedded in this model cannot be read."),
    ("compressed", "This model is compressed ({ext}). Export it again with compression off."),
    ("extension", "This model needs {ext}, which the editor does not support."),
    ("file-missing", "This model needs the file {uri}. Choose it together with the .gltf."),
    ("missing", "This model refers to {what, select, accessor {an accessor} bufferView {a buffer view} buffer {a buffer} image {an image} texture {a texture} node {a node} skin {a skin} joint {a joint} vertex {a vertex} other {a piece of itself}} that is not there."),
    ("past-end", "This model's data is cut short: {what, select, accessor {an accessor} bufferView {a buffer view} other {a piece of it}} runs past its end."),
    ("node-cycle", "This model's node tree loops back on itself."),
    ("accessor-type", "This model stores a mesh attribute in a form glTF does not allow."),
    ("too-large", "This model is too large to import. Simplify it, or import it in pieces."),
    ("node-parents", "An object in this model's node tree has two parents."),
    ("too-many-parts", "This model has {n, number} objects, and a POI holds at most {max} parts. Make it one part, or import it in pieces."),
    ("malformed", "This model's file is damaged or does not follow glTF 2.0. Export it again."),
];

const GLTF_WARN: &[(&str, &str)] = &[
    ("points-lines", "Points and lines were left out: only triangles are imported."),
    ("no-positions", "A mesh with no positions was left out."),
    ("vertex-colours", "Vertex colors were not imported: bake them into a texture."),
    ("maps", "Normal, occlusion and metal/roughness maps were left out: the game does not draw them."),
    ("skin", "A skinned model was imported in its saved pose."),
    ("animation", "Animations were not imported."),
    ("camera-light", "Cameras and lights in the file were left out: add lights in the editor."),
    ("no-uvs", "A textured material's mesh has no UVs: unwrap it in the UV editor."),
    ("emission-uv-set", "A glow map uses a second UV set; it is drawn with the first."),
    ("image-format", "A picture that is not PNG, JPEG or WebP was left out."),
    (
        "emission-transform",
        "A glow map is placed or repeated differently from its picture; it is drawn as the picture is.",
    ),
    ("instancing", "Objects repeated by GPU instancing were imported once each. Export again with GPU instancing off."),
    ("extension-ignored", "This model uses {ext}, which the editor does not read: what it adds was left out."),
];

const MESH: &[(&str, &str)] = &[
    ("too-many-vertices", "A part has too many vertices (at most {max, number}). Split it, or simplify it."),
    ("too-many-indices", "A part has too many triangles (at most {max, number}). Split it, or simplify it."),
    ("too-many-submeshes", "A part has too many materials (at most {max})."),
    ("too-large", "A part is too large (at most {max} m from its origin)."),
    ("too-many-bytes", "A part's model is too large a file."),
    ("not-finite", "A part's model holds an invalid number (NaN or infinity). Export it again."),
    ("index-range", "A part's model names a vertex it does not have. Export it again."),
];

const IMAGE: &[(&str, &str)] = &[
    ("not-an-image", "Not a PNG, JPEG or WebP picture."),
    ("size", "The picture has no width or height."),
    ("too-large", "The picture is more than {max} pixels on a side."),
    ("too-many-bytes", "The picture is too large a file."),
    ("jpeg", "The JPEG file is damaged."),
    ("webp", "The WebP file is damaged."),
];

const DIFF: &[(&str, &str)] = &[
    (
        "new",
        "A new POI: {parts, plural, one {# part} other {# parts}}, {lights, plural, one {# light} other {# lights}}.",
    ),
    ("retire", "Takes it out of the world."),
    ("name", "Renamed from \"{from}\" to \"{to}\"."),
    ("about", "Its description changed."),
    // tags: worded in code
    ("moved", "Moved {m, number} m."),
    // ground: worded in code
    ("turned", "Turned {deg, number}°."),
    ("sized", "Resized from {from, number} to {to, number}."),
    ("part-added", "Part added: {name}."),
    ("part-removed", "Part taken away: {name}."),
    ("part-changed", "Part {name}: {what}."),
    ("lights", "Its lights changed ({from} to {to})."),
    // marker: worded in code
];

const PACK: &[(&str, &str)] = &[
    ("pack-not-a-pack", "This is not a POI pack."),
    ("pack-version", "This pack was made by another version of the editor."),
    ("pack-too-large", "This pack holds too much to read at once."),
    ("pack-bad-poi", "A POI in the pack is not valid ({name})."),
    ("pack-bad-entry", "A library entry in the pack is not valid ({name})."),
    ("pack-asset-hash", "A model or picture in the pack is not what its name says."),
    ("pack-asset-bad", "A model or picture in the pack is damaged."),
    ("pack-missing-asset", "The pack names a model or picture it does not carry."),
    ("pack-poi-twice", "The pack holds two POIs under one id ({name})."),
    ("pack-entry-twice", "The pack holds two library entries under one id ({name})."),
];

const PART_WHAT: &[(&str, &str)] = &[
    ("model", "its model"),
    ("moved", "moved"),
    ("turned", "turned"),
    ("sized", "resized"),
    ("materials", "its materials"),
    ("solidity", "its solidity or shadow"),
    ("name", "its name"),
];

/// `formatNumber` for en-US: grouped thousands, at most three decimals, a tie rounded away from zero.
pub fn format_number(x: f64) -> String {
    if !x.is_finite() {
        return num_str(x);
    }
    let a = x.abs();
    let mut s = format!("{a:.3}");
    // `{:.3}` rounds an exact tie to even; Intl takes the larger
    let exact = format!("{a:.1100}");
    if let Some(dot) = exact.find('.') {
        let tail = &exact[dot + 4..];
        if tail.starts_with('5') && tail[1..].bytes().all(|c| c == b'0') {
            let up = (a * 1000.0).trunc() + 1.0;
            // the whole number's own digits: a division by 1000 could land a hair off
            let digits = format!("{up:.0}");
            let (i, f) = digits.split_at(digits.len().saturating_sub(3));
            s = format!("{}.{f:0>3}", if i.is_empty() { "0" } else { i });
        }
    }
    let (int, frac) = s.split_once('.').unwrap_or((&s, ""));
    let frac = frac.trim_end_matches('0');
    let mut grouped = String::new();
    for (k, c) in int.chars().enumerate() {
        if k > 0 && (int.len() - k) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(c);
    }
    let sign = if x.is_sign_negative() { "-" } else { "" };
    if frac.is_empty() {
        format!("{sign}{grouped}")
    } else {
        format!("{sign}{grouped}.{frac}")
    }
}

/// A pattern said with `args` (a JS object): the ICU subset `t` speaks, English plural rules.
pub fn format_message(pattern: &str, args: &Value) -> String {
    let p: Vec<char> = pattern.chars().collect();
    let mut i = 0;
    message(&p, &mut i, args, None)
}

fn message(p: &[char], i: &mut usize, args: &Value, pound: Option<&str>) -> String {
    let mut s = String::new();
    while *i < p.len() {
        match p[*i] {
            '}' => break,
            '{' => {
                *i += 1;
                s += &argument(p, i, args, pound);
            }
            '#' if pound.is_some() => {
                s += pound.unwrap_or("#");
                *i += 1;
            }
            '\'' if p.get(*i + 1) == Some(&'\'') => {
                s.push('\'');
                *i += 2;
            }
            c => {
                s.push(c);
                *i += 1;
            }
        }
    }
    s
}

fn word(p: &[char], i: &mut usize) -> String {
    while *i < p.len() && p[*i].is_whitespace() {
        *i += 1;
    }
    let start = *i;
    while *i < p.len() && !matches!(p[*i], ',' | '}' | '{') && !p[*i].is_whitespace() {
        *i += 1;
    }
    let w: String = p[start..*i].iter().collect();
    while *i < p.len() && p[*i].is_whitespace() {
        *i += 1;
    }
    w
}

/// One `{...}` after its opening brace, through its closing one.
fn argument(p: &[char], i: &mut usize, args: &Value, pound: Option<&str>) -> String {
    let name = word(p, i);
    let value = args.get(&name);
    if p.get(*i) == Some(&'}') {
        *i += 1;
        return value.map_or(format!("{{{name}}}"), |v| js::to_string(Some(v)));
    }
    *i += 1; // ','
    let kind = word(p, i);
    if kind == "number" {
        while *i < p.len() && p[*i] != '}' {
            *i += 1;
        }
        *i += 1;
        let n = js::to_number(value);
        return if n.is_finite() { format_number(n) } else { js::to_string(value) };
    }
    *i += 1; // ','
    let mut options: Vec<(String, String)> = Vec::new();
    let n = js::to_number(value);
    let shown = num_str(n);
    loop {
        let key = word(p, i);
        if key.is_empty() || p.get(*i) != Some(&'{') {
            break;
        }
        *i += 1;
        let body = message(p, i, args, if kind == "select" { pound } else { Some(&shown) });
        *i += 1;
        options.push((key, body));
    }
    *i += 1;
    let pick = |k: &str| options.iter().find(|(o, _)| o == k).map(|(_, b)| b.clone());
    let chosen = if kind == "select" {
        pick(&js::to_string(value))
    } else {
        pick(&format!("={shown}")).or_else(|| pick(if n.abs() == 1.0 { "one" } else { "other" }))
    };
    chosen.or_else(|| pick("other")).unwrap_or_default()
}

fn find(table: &[(&str, &'static str)], code: &str) -> Option<&'static str> {
    table.iter().find(|(c, _)| *c == code).map(|(_, p)| *p)
}

/// `unknownCode`.
fn unknown_code(code: &str) -> String {
    format_message("Something is wrong ({code}).", &json!({ "code": code }))
}

fn said(table: &[(&str, &'static str)], code: &str, args: &Value) -> String {
    find(table, code).map_or_else(|| unknown_code(code), |p| format_message(p, args))
}

fn code_of(v: &Value) -> String {
    js::to_string(v.get("code"))
}

/// `problemText`: a law problem's sentence (`{ code, ...args }`).
pub fn problem_text(p: &Value) -> String {
    let code = code_of(p);
    let n = |k: &str| js::to_number(p.get(k));
    match code.as_str() {
        // a number JSON cannot carry (NaN where an argument is missing) is said as the JS says it
        "budget-bytes" => format!(
            "Its models and pictures are too large together ({} MB; at most {} MB).",
            format_number((n("have") / 1048576.0).ceil()),
            format_number((n("max") / 1048576.0).floor())
        ),
        "budget-pixels" => format!(
            "Its pictures are too large together ({} megapixels; at most {}). Use smaller pictures, or fewer.",
            format_number((n("have") / 1e6).ceil()),
            format_number((n("max") / 1e6).floor())
        ),
        _ => said(PROBLEM, &code, p),
    }
}

/// `gltfErrorText`: a glTF refusal's sentence.
pub fn gltf_error_text(code: &str, args: &Value) -> String {
    said(GLTF, code, args)
}

/// `gltfWarningText`: a glTF warning's sentence.
pub fn gltf_warning_text(code: &str, args: &Value) -> String {
    said(GLTF_WARN, code, args)
}

/// `POI_MESH_LIMITS` (src/poi/poiMesh.js): the bounds a mesh's refusal names.
pub const POI_MESH_VERTICES: f64 = 262_144.0;
pub const POI_MESH_INDICES: f64 = 3.0 * 1_048_576.0;
pub const POI_MESH_SUBMESHES: f64 = 64.0;
pub const POI_MESH_EXTENT: f64 = 2048.0;

/// `meshErrorText`: a mesh's refusal, its limit by name; any other code a damaged model.
pub fn mesh_error_text(code: &str) -> String {
    let max = match code {
        "too-many-vertices" => json!(POI_MESH_VERTICES),
        "too-many-indices" => json!(POI_MESH_INDICES / 3.0),
        "too-many-submeshes" => json!(POI_MESH_SUBMESHES),
        "too-large" => json!(POI_MESH_EXTENT),
        _ => Value::Null,
    };
    let args = if max.is_null() { json!({}) } else { json!({ "max": max }) };
    find(MESH, code).map_or_else(|| "A part's model is malformed.".to_string(), |p| format_message(p, &args))
}

/// `diffText`: a change a submission makes (`{ code, ...args }`, poi::diff's `to_json`).
pub fn diff_text(c: &Value) -> String {
    let code = code_of(c);
    match code.as_str() {
        "tags" => {
            let tags: Vec<String> = c
                .get("tags")
                .and_then(Value::as_array)
                .map_or(vec![], |a| a.iter().map(|t| js::to_string(Some(t))).collect());
            let to = tags.join(", ");
            if to.is_empty() {
                "Its tags were all taken off.".into()
            } else {
                format_message("Its tags are now: {to}.", &json!({ "to": to }))
            }
        }
        "ground" if js::string(c.get("to")) == Some("snap") => "Now stands on the ground.".into(),
        "ground" => "Now stands at a fixed height.".into(),
        "part-changed" => {
            let what: Vec<String> = c.get("what").and_then(Value::as_array).map_or(vec![], |a| {
                a.iter()
                    .map(|w| {
                        let w = js::to_string(Some(w));
                        find(PART_WHAT, &w).map_or(w, str::to_string)
                    })
                    .collect()
            });
            let name = c.get("name").cloned().unwrap_or(Value::Null);
            format_message("Part {name}: {what}.", &json!({ "name": name, "what": what.join(", ") }))
        }
        "marker" if !js::truthy(c.get("show")) => "Its mark on the map: hidden.".into(),
        "marker" if js::truthy(c.get("label")) => format_message("Its mark on the map: shown, \"{label}\".", c),
        "marker" => "Its mark on the map: shown, with no label.".into(),
        _ => said(DIFF, &code, c),
    }
}

/// `packErrorText`: a pack refused (`{ code, ...args }`).
pub fn pack_error_text(r: &Value) -> String {
    said(PACK, &code_of(r), r)
}

/// `imageErrorText`: a picture's refusal (poi::image's error word).
pub fn image_error_text(code: &str) -> String {
    said(IMAGE, code, &json!({ "max": super::image::POI_IMAGE_SIDE }))
}

/// The leading `<head>[<digits>]` of `path` (anchored at the start), its number.
fn indexed(path: &str, head: &str) -> Option<f64> {
    let rest = path.strip_prefix(head)?.strip_prefix('[')?;
    let end = rest.find(']')?;
    let d = &rest[..end];
    (!d.is_empty() && d.bytes().all(|c| c.is_ascii_digit())).then(|| d.parse::<f64>().unwrap_or(f64::NAN))
}

/// `problemWhere`: where a problem is, as the builder sees it ("Part Roof · material 2", "Light 3"), or `""` for
/// the POI itself. A part is named by its name, else its key, from `doc`.
pub fn problem_where(path: &str, doc: Option<&Value>) -> String {
    let mut bits: Vec<String> = Vec::new();
    if let Some(k) = indexed(path, "parts") {
        let part = doc.and_then(|d| d.get("parts")).and_then(|ps| ps.get(k as usize));
        let name = part.and_then(|p| {
            let n = p.get("name");
            if js::truthy(n) {
                n
            } else {
                p.get("key")
            }
        });
        bits.push(match name.filter(|n| js::truthy(Some(n))) {
            Some(n) => format!("Part {}", js::to_string(Some(n))),
            None => format!("Part {}", num_str(k + 1.0)),
        });
        if let Some(at) = path.find(".materials[") {
            if let Some(m) = indexed(&path[at + 1..], "materials") {
                bits.push(format!("material {}", num_str(m + 1.0)));
            }
        }
    }
    if let Some(k) = indexed(path, "lights") {
        bits.push(format!("Light {}", num_str(k + 1.0)));
    }
    if let Some(k) = indexed(path, "tags") {
        bits.push(format!("Tag {}", num_str(k + 1.0)));
    }
    if path == "thumb" {
        bits.push("Its library picture".into());
    }
    bits.join(" · ")
}
