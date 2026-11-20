//! The escorting NPC faces, ported from `src/ui/hud/hudEscortFaces.js` (DFU's HUDEscortingNPCFaces.cs): the portrait
//! column a quest escort pins to the top-left of the screen. The app loads each face's art (by [`FaceArt`]) and hands
//! it to [`EscortFaces::draw`]; a face whose art has not landed is skipped, never fatal.
//!
//! The column anchors to the screen's own origin, not the letterboxed 320x200 panel (DFU adds the panel to the parent
//! panel), scaled by the HUD scale.

use dfo_ui::hud::Art;
use dfo_ui::native::draw_img_crop;
use dfo_ui::Quads;

use crate::kit::PX;

/// `faceCount`: the foe portrait roll's range.
pub const ESCORT_FACE_COUNT: u32 = 10;
/// `maxFaces`.
pub const ESCORT_MAX_FACES: usize = 3;
pub const FACTION_FACE_FILE: &str = "FACES.CIF";
pub const FACTION_CHILDREN_FACE_FILE: &str = "KIDS00I0.CIF";
pub const FACTION_EXTRA_FACE_FILE: &str = "TFAC00I0.RCI";
pub const ESCORT_START_X: f64 = 8.0;
pub const ESCORT_START_Y: f64 = 36.0;
pub const ESCORT_SPACE_Y: f64 = 40.0;
pub const ESCORT_SPACE_Y_SPECIAL: f64 = 50.0;
/// The special panel's size: the 64x64 RCI record is stretched into 48x48.
pub const ESCORT_SPECIAL_FACE_SIZE: f64 = 48.0;
/// Air between the touch layer's top row and the first face, in CSS pixels.
pub const ESCORT_TOUCH_AIR: f64 = 8.0;
/// `FactionFile.FactionIDs.Children`.
pub const CHILDREN_FACTION_ID: i32 = 514;
/// RACES ids (src/systems/races.js).
pub const RACE_BRETON: i32 = 1;
pub const RACE_REDGUARD: i32 = 2;
/// GENDERS (src/characters/nameHelper.js).
pub const GENDER_MALE: i32 = 0;
pub const GENDER_FEMALE: i32 = 1;

/// `FaceDetails`, as it rides the save envelope.
#[derive(Debug, Clone, PartialEq)]
pub struct FaceDetails {
    pub quest_uid: u64,
    pub target_person: Option<String>,
    pub target_foe: Option<String>,
    pub target_race: i32,
    pub gender: i32,
    pub is_child: bool,
    pub face_index: i32,
    pub faction_face_index: i32,
}

/// The quest person a face is made from.
#[derive(Debug, Clone, PartialEq)]
pub struct EscortPerson {
    pub quest_uid: u64,
    pub symbol: Option<String>,
    pub race: i32,
    pub gender: i32,
    pub faction_id: i32,
    pub face_index: i32,
    pub is_individual_npc: bool,
    /// The fixed NPC's faction's face (FACTION.TXT), when it is an individual.
    pub faction_face: Option<i32>,
}

/// `createFaceDetailsPerson`. `roll` is a uniform draw in `0..1` (the child variant).
pub fn face_details_person(p: &EscortPerson, roll: f64) -> FaceDetails {
    let mut face = FaceDetails {
        quest_uid: p.quest_uid,
        target_person: p.symbol.clone(),
        target_foe: None,
        target_race: p.race,
        gender: p.gender,
        is_child: p.faction_id == CHILDREN_FACTION_ID,
        face_index: p.face_index,
        faction_face_index: -1,
    };
    if p.is_individual_npc {
        if let Some(f) = p.faction_face {
            face.faction_face_index = f;
        }
    }
    if face.is_child {
        face.face_index = if (roll * 2.0).floor() == 0.0 { 0 } else { 2 } + face.gender;
    }
    face
}

/// `createFaceDetailsFoe`: always a Breton face, the portrait `roll * faceCount`.
pub fn face_details_foe(quest_uid: u64, symbol: Option<String>, gender: i32, roll: f64) -> FaceDetails {
    FaceDetails {
        quest_uid,
        target_person: None,
        target_foe: symbol,
        target_race: RACE_BRETON,
        gender,
        is_child: false,
        face_index: (roll * f64::from(ESCORT_FACE_COUNT)).floor() as i32,
        faction_face_index: -1,
    }
}

/// Which file and record a face draws, and whether it is the fixed 48x48 special.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FaceArt {
    pub file: String,
    pub record: i32,
    pub special: bool,
}

/// `resolveFaceImage`: faction faces 0..60 from FACES.CIF, 61..502 from TFAC00I0.RCI, else a child's KIDS00I0.CIF or
/// the race's heads (only Redguard and Breton: every other race reads as Breton).
pub fn resolve_face_image(face: &FaceDetails) -> FaceArt {
    let f = face.faction_face_index;
    if (0..=60).contains(&f) {
        return FaceArt { file: FACTION_FACE_FILE.into(), record: f, special: true };
    }
    if f > 60 && f <= 502 {
        return FaceArt { file: FACTION_EXTRA_FACE_FILE.into(), record: f, special: true };
    }
    let art_index = if face.target_race == RACE_REDGUARD { 1 } else { 0 };
    let file = if face.is_child {
        FACTION_CHILDREN_FACE_FILE.to_string()
    } else if face.gender == GENDER_MALE {
        format!("FACE{art_index:02}I0.CIF")
    } else {
        format!("FACE1{art_index}I0.CIF")
    };
    FaceArt { file, record: face.face_index, special: false }
}

/// One shown face: its art pick, its art once landed, its size and its place.
pub type Shown = (FaceArt, Option<Art>, Option<(f64, f64)>, Placed);

/// One placed face: its spot (classic units) and whether it is shown.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placed {
    pub x: f64,
    pub y: f64,
    pub enabled: bool,
}

/// `layoutEscortFaces`: faces past `maxFaces` are disabled; each advances the column by `spaceY`, or `spaceYSpecial`
/// when it is taller than `spaceY`. A face with no size yet advances by `spaceY`.
pub fn layout_escort_faces(sizes: &[Option<(f64, f64)>], start_y: f64) -> Vec<Placed> {
    let mut y = start_y;
    sizes
        .iter()
        .enumerate()
        .map(|(i, size)| {
            if i >= ESCORT_MAX_FACES {
                return Placed { x: 0.0, y: 0.0, enabled: false };
            }
            let p = Placed { x: ESCORT_START_X, y, enabled: true };
            y += if ESCORT_SPACE_Y < size.map_or(0.0, |s| s.1) { ESCORT_SPACE_Y_SPECIAL } else { ESCORT_SPACE_Y };
            p
        })
        .collect()
}

/// `escortStartY`: DFU's 36 unless the touch layer's top row (`clear_px`, its bottom plus the air, in window pixels)
/// reaches lower.
pub fn escort_start_y(clear_px: f64, scale: f64) -> f64 {
    let s = if scale.is_finite() && scale > 0.0 { scale } else { 1.0 };
    ESCORT_START_Y.max((clear_px / s).ceil())
}

/// The quest bridge's answers: a quest set aside (its faces hidden, kept) or gone from the machine (never drawn, not
/// saved).
pub trait QuestWatch {
    fn away(&self, uid: u64) -> bool;
    fn gone(&self, uid: u64) -> bool;
}

/// No quest machine: every face shows.
pub struct NoWatch;
impl QuestWatch for NoWatch {
    fn away(&self, _: u64) -> bool {
        false
    }
    fn gone(&self, _: u64) -> bool {
        false
    }
}

/// The one panel's faces.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EscortFaces {
    pub faces: Vec<FaceDetails>,
    /// Where the column starts (classic units).
    pub start_y: f64,
}

impl EscortFaces {
    pub fn new() -> EscortFaces {
        EscortFaces { faces: Vec::new(), start_y: ESCORT_START_Y }
    }
    /// `addEscortFace`.
    pub fn add(&mut self, face: FaceDetails) {
        self.faces.push(face);
    }
    /// `dropEscortFace`: by quest and symbol (the person's symbol for a person, the foe's for a foe).
    pub fn drop_face(&mut self, quest_uid: u64, symbol: Option<&str>, foe: bool) {
        self.faces.retain(|f| {
            let s = if foe { f.target_foe.as_deref() } else { f.target_person.as_deref() };
            !(f.quest_uid == quest_uid && s == symbol)
        });
    }
    /// `clearEscortFaces`.
    pub fn clear(&mut self) {
        self.faces.clear();
    }
    /// `escortQuestEnded`: every face of that quest goes.
    pub fn quest_ended(&mut self, quest_uid: u64) {
        self.faces.retain(|f| f.quest_uid != quest_uid);
    }
    /// `getEscortFacesSaveData`: a face whose quest is gone is not saved.
    pub fn save_data(&self, watch: &dyn QuestWatch) -> Vec<FaceDetails> {
        self.faces.iter().filter(|f| !watch.gone(f.quest_uid)).cloned().collect()
    }
    /// `restoreEscortFacesSaveData`: a save without the block clears the panel.
    pub fn restore(&mut self, faces: Option<Vec<FaceDetails>>) {
        self.faces = faces.unwrap_or_default();
    }

    /// The shown column: each face's art, its size (when it landed) and its place.
    pub fn column(&self, watch: &dyn QuestWatch, art: &dyn Fn(&FaceArt) -> Option<Art>) -> Vec<Shown> {
        let shown: Vec<FaceArt> = self
            .faces
            .iter()
            .filter(|f| !watch.away(f.quest_uid) && !watch.gone(f.quest_uid))
            .map(resolve_face_image)
            .collect();
        let arts: Vec<Option<Art>> = shown.iter().map(art).collect();
        let sizes: Vec<Option<(f64, f64)>> = shown
            .iter()
            .zip(&arts)
            .map(|(fa, a)| {
                if fa.special {
                    Some((ESCORT_SPECIAL_FACE_SIZE, ESCORT_SPECIAL_FACE_SIZE))
                } else {
                    a.map(|a| (a.w, a.h))
                }
            })
            .collect();
        let placed = layout_escort_faces(&sizes, self.start_y);
        shown.into_iter().zip(arts).zip(sizes).zip(placed).map(|(((f, a), s), p)| (f, a, s, p)).collect()
    }

    /// `drawEscortFaces`: each shown face whose art landed, at `hud_scale` window pixels a classic pixel.
    pub fn draw(&self, out: &mut Quads, watch: &dyn QuestWatch, art: &dyn Fn(&FaceArt) -> Option<Art>, hud_scale: f64) {
        for (_, a, size, place) in self.column(watch, art) {
            let (Some(a), Some((w, h))) = (a, size) else { continue };
            if !place.enabled {
                continue;
            }
            let s = hud_scale;
            draw_img_crop(out, a, PX, [0.0, 0.0, a.w, a.h], [place.x * s, place.y * s, w * s, h * s]);
        }
    }

    /// `escortFacesBottom`: how far down the drawn column reaches (classic units), 0 with no face drawn.
    pub fn bottom(&self, watch: &dyn QuestWatch, art: &dyn Fn(&FaceArt) -> Option<Art>) -> f64 {
        self.column(watch, art)
            .into_iter()
            .filter(|(_, a, s, p)| a.is_some() && s.is_some() && p.enabled)
            .map(|(_, _, s, p)| p.y + s.map_or(0.0, |s| s.1))
            .fold(0.0, f64::max)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn face(faction_face_index: i32, race: i32, gender: i32, child: bool) -> FaceDetails {
        FaceDetails {
            quest_uid: 1,
            target_person: Some("_a_".into()),
            target_foe: None,
            target_race: race,
            gender,
            is_child: child,
            face_index: 3,
            faction_face_index,
        }
    }

    #[test]
    fn faces_resolve_as_dfu() {
        assert_eq!(
            resolve_face_image(&face(5, 1, 0, false)),
            FaceArt { file: "FACES.CIF".into(), record: 5, special: true }
        );
        assert_eq!(resolve_face_image(&face(61, 1, 0, false)).file, "TFAC00I0.RCI");
        assert_eq!(resolve_face_image(&face(-1, RACE_REDGUARD, GENDER_FEMALE, false)).file, "FACE11I0.CIF");
        assert_eq!(resolve_face_image(&face(-1, 7, GENDER_MALE, false)).file, "FACE00I0.CIF");
        assert_eq!(resolve_face_image(&face(-1, 1, 0, true)).file, "KIDS00I0.CIF");
    }

    #[test]
    fn the_column_steps_and_stops_at_three() {
        let p = layout_escort_faces(&[Some((48.0, 48.0)), None, Some((30.0, 39.0)), Some((1.0, 1.0))], 36.0);
        assert_eq!(p.iter().map(|p| p.y).collect::<Vec<_>>(), [36.0, 86.0, 126.0, 0.0]);
        assert!(!p[3].enabled);
        assert_eq!(escort_start_y(150.0, 3.0), 50.0);
        assert_eq!(escort_start_y(0.0, 1.0), 36.0);
    }

    #[test]
    fn a_child_takes_a_variant() {
        let p = EscortPerson {
            quest_uid: 9,
            symbol: None,
            race: 1,
            gender: GENDER_FEMALE,
            faction_id: CHILDREN_FACTION_ID,
            face_index: 7,
            is_individual_npc: false,
            faction_face: None,
        };
        assert_eq!(face_details_person(&p, 0.2).face_index, 1);
        assert_eq!(face_details_person(&p, 0.7).face_index, 3);
        assert_eq!(face_details_foe(1, None, 0, 0.99).face_index, 9);
    }
}
