//! The quest escorts' face column (`src/ui/hud/hudEscortFaces.js`, DFU's HUDEscortingNPCFaces.cs): the face record a
//! person or foe makes, which picture file and record a face draws, the column's layout and start, a face's Morrowind
//! head key, and the faces list the save carries. The textures and the drawing are the drawing thread's.

use serde_json::{json, Map, Value};

use crate::js::to_int32;

pub const ESCORT_FACE_COUNT: f64 = 10.0;
pub const ESCORT_MAX_FACES: usize = 3;
pub const FACTION_FACE_FILE: &str = "FACES.CIF";
pub const FACTION_CHILDREN_FACE_FILE: &str = "KIDS00I0.CIF";
pub const FACTION_EXTRA_FACE_FILE: &str = "TFAC00I0.RCI";
pub const ESCORT_START_X: f64 = 8.0;
pub const ESCORT_START_Y: f64 = 36.0;
pub const ESCORT_SPACE_Y: f64 = 40.0;
pub const ESCORT_SPACE_Y_SPECIAL: f64 = 50.0;
pub const ESCORT_SPECIAL_FACE_SIZE: f64 = 48.0;
pub const ESCORT_TOUCH_AIR: f64 = 8.0;
pub const ESCORT_MEASURE_EVERY: u32 = 30;
/// FactionFile.FactionIDs.Children.
pub const CHILDREN_FACTION_ID: f64 = 514.0;
/// `RACES` (src/systems/races.js), 1-based.
const RACES: [(&str, f64); 8] = [
    ("Breton", 1.0),
    ("Redguard", 2.0),
    ("Nord", 3.0),
    ("DarkElf", 4.0),
    ("HighElf", 5.0),
    ("WoodElf", 6.0),
    ("Khajiit", 7.0),
    ("Argonian", 8.0),
];
const MALE: f64 = 0.0;
const FEMALE: f64 = 1.0;

fn or_null(v: Option<&Value>) -> Value {
    v.filter(|x| !x.is_null()).cloned().unwrap_or(Value::Null)
}

/// `createFaceDetailsPerson(person, { getFactionData, roll })`: the person's face record. A fixed NPC takes its
/// faction's face (`faction_face` reads the raw id, `?? 0`); a child's face is one of two variants of its gender by
/// `roll` (a uniform in [0, 1)).
pub fn create_face_details_person(person: &Value, faction_face: &impl Fn(&Value) -> Option<Value>, roll: f64) -> Value {
    let fid = person.get("factionData").and_then(|f| f.get("id")).filter(|v| !v.is_null());
    let is_child = fid.map_or(Some(0.0), Value::as_f64) == Some(CHILDREN_FACTION_ID);
    let mut face = Map::new();
    // a field the person lacks is left out, as JSON.stringify leaves an undefined out
    let mut put = |k: &str, v: Option<&Value>| {
        if let Some(v) = v {
            face.insert(k.into(), v.clone());
        }
    };
    put("questUID", person.get("parentQuest").and_then(|q| q.get("uid")));
    put("targetPerson", Some(&or_null(person.get("symbol").and_then(|s| s.get("original")))));
    put("targetFoe", Some(&Value::Null));
    put("targetRace", person.get("race"));
    put("gender", person.get("gender"));
    put("isChild", Some(&Value::Bool(is_child)));
    put("faceIndex", person.get("faceIndex"));
    put("factionFaceIndex", Some(&json!(-1)));
    if crate::js::truthy(person.get("isIndividualNPC")) {
        if let Some(fd) = faction_face(fid.unwrap_or(&json!(0))).filter(|v| crate::js::truthy(Some(v))) {
            match fd.get("face") {
                Some(f) => face.insert("factionFaceIndex".into(), f.clone()),
                None => face.remove("factionFaceIndex"),
            };
        }
    }
    if is_child {
        let offset = if (roll * 2.0).floor() == 0.0 { 0.0 } else { 2.0 };
        // `variantOffset + face.gender` as JS adds: a string (or an object's text) joins, anything else adds as a number
        let index = match person.get("gender") {
            Some(g @ (Value::String(_) | Value::Array(_) | Value::Object(_))) => {
                Value::String(format!("{}{}", crate::js::number_to_string(offset), crate::js::template_string(Some(g))))
            }
            g => crate::js::number(offset + crate::js::to_number(g)),
        };
        face.insert("faceIndex".into(), index);
    }
    Value::Object(face)
}

/// `createFaceDetailsFoe(foe, roll)`: a foe's face is always a Breton's, its portrait `roll` over ESCORT_FACE_COUNT.
pub fn create_face_details_foe(foe: &Value, roll: f64) -> Value {
    let mut face = Map::new();
    // `foe.parentQuest.uid` and `foe.gender` as they are: one the foe lacks stays undefined (left out)
    if let Some(uid) = foe.get("parentQuest").and_then(|q| q.get("uid")) {
        face.insert("questUID".into(), uid.clone());
    }
    face.insert("targetPerson".into(), Value::Null);
    face.insert("targetFoe".into(), or_null(foe.get("symbol").and_then(|s| s.get("original"))));
    face.insert("targetRace".into(), json!(1));
    if let Some(g) = foe.get("gender") {
        face.insert("gender".into(), g.clone());
    }
    face.insert("isChild".into(), Value::Bool(false));
    face.insert("faceIndex".into(), crate::js::number((roll * ESCORT_FACE_COUNT).floor()));
    face.insert("factionFaceIndex".into(), json!(-1));
    Value::Object(face)
}

/// Which picture a face draws.
#[derive(Debug, Clone, PartialEq)]
pub struct FaceImage {
    pub file: String,
    pub record: Value,
    /// The fixed 48x48 panel.
    pub special: bool,
}

/// `resolveFaceImage(face)`: a faction face 0..60 from FACES.CIF, 61..502 from TFAC00I0.RCI; else a child's from
/// KIDS00I0.CIF, an adult's from the race's heads - a Redguard's, or a Breton's for every other race.
pub fn resolve_face_image(face: &Value) -> FaceImage {
    let ff = face.get("factionFaceIndex");
    let ffn = crate::js::to_number(ff);
    // a missing index compares as NaN, a null one as 0
    if (0.0..=60.0).contains(&ffn) {
        return FaceImage { file: FACTION_FACE_FILE.into(), record: or_null(ff), special: true };
    }
    if ffn > 60.0 && ffn <= 502.0 {
        return FaceImage { file: FACTION_EXTRA_FACE_FILE.into(), record: or_null(ff), special: true };
    }
    let redguard = face.get("targetRace").and_then(Value::as_f64) == Some(2.0);
    let file = if crate::js::truthy(face.get("isChild")) {
        FACTION_CHILDREN_FACE_FILE.to_string()
    } else {
        let male = face.get("gender").and_then(Value::as_f64) == Some(MALE);
        // src/systems/races.js: headsMale FACE0nI0.CIF, headsFemale FACE1nI0.CIF, n the race's art index
        format!("FACE{}{}I0.CIF", if male { 0 } else { 1 }, if redguard { 1 } else { 0 })
    };
    FaceImage { file, record: or_null(face.get("faceIndex")), special: false }
}

/// One face's place in the column.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FacePlace {
    pub x: f64,
    pub y: f64,
    pub enabled: bool,
}

/// `layoutEscortFaces(sizes, startY)`: the faces' places from their heights (None while the art has not landed).
/// Faces past ESCORT_MAX_FACES are disabled; a face taller than ESCORT_SPACE_Y advances by ESCORT_SPACE_Y_SPECIAL.
pub fn layout_escort_faces(heights: &[Option<f64>], start_y: f64) -> Vec<FacePlace> {
    let mut y = start_y;
    heights
        .iter()
        .enumerate()
        .map(|(k, h)| {
            if k >= ESCORT_MAX_FACES {
                return FacePlace { x: 0.0, y: 0.0, enabled: false };
            }
            let at = FacePlace { x: ESCORT_START_X, y, enabled: true };
            y += if ESCORT_SPACE_Y < h.unwrap_or(0.0) { ESCORT_SPACE_Y_SPECIAL } else { ESCORT_SPACE_Y };
            at
        })
        .collect()
}

/// `escortStartY({ clearPx, scale })`: the column's start in the classic's units - DFU's 36, or below the touch
/// layer's top row (`clear_px` canvas pixels, the air included) where that row reaches lower.
pub fn escort_start_y(clear_px: f64, scale: f64) -> f64 {
    let s = if scale.is_finite() && scale > 0.0 { scale } else { 1.0 };
    let c = if clear_px.is_nan() { 0.0 } else { clear_px };
    crate::js::max(ESCORT_START_Y, (c / s).ceil())
}

/// `escortHeadKey(face)`: the Morrowind head's texture key for an adult's race face, or None for a child, a fixed
/// NPC's painted face, or while no head data is attached (`stamp` is headDataStamp's answer).
pub fn escort_head_key(face: &Value, stamp: &Value) -> Option<String> {
    if !crate::js::truthy(Some(face)) || crate::js::truthy(face.get("isChild")) {
        return None;
    }
    if crate::js::to_number(face.get("factionFaceIndex")) >= 0.0 {
        return None;
    }
    if !crate::js::truthy(Some(stamp)) {
        return None;
    }
    let race_v = face.get("targetRace").and_then(Value::as_f64);
    let race = RACES.iter().find(|r| Some(r.1) == race_v).map_or("Breton", |r| r.0);
    let female = face.get("gender").and_then(Value::as_f64) == Some(FEMALE);
    let index = to_int32(crate::js::to_number(face.get("faceIndex")));
    Some(format!(
        "mwhead#escort#{race}|{}|{index}|{}",
        if female { "female" } else { "male" },
        crate::js::template_string(Some(stamp))
    ))
}

/// The faces list the save carries, and the quest actions that change it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EscortFaces {
    pub faces: Vec<Value>,
}

impl EscortFaces {
    /// `addEscortFace(resource, roll)`: a foe's face or a person's.
    pub fn add(&mut self, resource: &Value, faction_face: &impl Fn(&Value) -> Option<Value>, roll: f64) {
        let face = if crate::js::truthy(resource.get("isFoe")) {
            create_face_details_foe(resource, roll)
        } else {
            create_face_details_person(resource, faction_face, roll)
        };
        self.faces.push(face);
    }

    /// `dropEscortFace(resource)`: drop the faces of its quest and symbol (a foe's by targetFoe, a person's by
    /// targetPerson).
    pub fn drop(&mut self, resource: &Value) {
        // `resource.parentQuest.uid` as it is: an undefined uid matches a face's undefined one
        let uid = resource.get("parentQuest").and_then(|q| q.get("uid"));
        let sym = or_null(resource.get("symbol").and_then(|s| s.get("original")));
        let field = if crate::js::truthy(resource.get("isFoe")) { "targetFoe" } else { "targetPerson" };
        let eq = crate::js::strict_eq;
        self.faces.retain(|f| !(eq(f.get("questUID"), uid) && eq(f.get(field), Some(&sym))));
    }

    /// `escortQuestEnded(quest)`: the sweep of an ended quest's faces.
    pub fn quest_ended(&mut self, uid: &Value) {
        self.faces.retain(|f| !crate::js::strict_eq(f.get("questUID"), Some(uid)));
    }

    /// `getEscortFacesSaveData()`: the faces whose quest the machine still holds.
    pub fn save_data(&self, quest_gone: &impl Fn(&Value) -> bool) -> Vec<Value> {
        self.faces.iter().filter(|f| !quest_gone(&or_null(f.get("questUID")))).cloned().collect()
    }

    /// `restoreEscortFacesSaveData(faces)`: a save without the block (null) clears the column.
    pub fn restore(&mut self, faces: Option<&[Value]>) {
        self.faces = faces.map(<[Value]>::to_vec).unwrap_or_default();
    }
}
