//! A whole race character as one face list, ported from src/characters/raceCharacter.js: the neutral body in the
//! race's ramp, the hair and head features, and the beast races' tail and scales or fur.

use std::collections::BTreeMap;

use super::hair::{build_hair, hair_ramp};
use super::neutral::{build_neutral_body, BodyOpts};
use super::palettes::palettes;
use super::pieces::{Face, Rgb};
use super::scales::{build_body_fur, build_body_scales};
use super::tail::build_tail;

/// A Khajiit fur's coat and belly ramps.
type CoatBelly<'a> = (&'a [Rgb], &'a [Rgb]);

/// src/characters/raceCharacter.js MORPHS.
pub const MORPHS: [&str; 4] = ["Human", "Elf", "Khajiit", "Argonian"];

/// src/characters/raceCharacter.js raceOfArchive: a deterministic spread of a people archive over the four morphologies.
pub fn race_of_archive(archive: i32) -> &'static str {
    MORPHS[archive.rem_euclid(MORPHS.len() as i32) as usize]
}

/// buildRaceCharacter's opts: the tone index, the hair style and the hair tone (brown, black, blonde).
#[derive(Clone, Debug)]
pub struct RaceOpts {
    pub tone: usize,
    pub hair_style: String,
    pub hair_tone: usize,
}

impl Default for RaceOpts {
    fn default() -> Self {
        RaceOpts { tone: 0, hair_style: "short".into(), hair_tone: 0 }
    }
}

/// src/characters/raceCharacter.js buildRaceCharacter: `boot` is the ramp sampled from the sprite's feet.
pub fn build_race_character(race: &str, boot: &[Rgb], o: &RaceOpts) -> Vec<Face> {
    let p = palettes();
    let hair_named = || hair_ramp(["brown", "black", "blonde"][o.hair_tone % 3]).unwrap();
    let (body_ramp, hair_color, fur): (&[Rgb], &[Rgb], Option<CoatBelly>) = match race {
        "Khajiit" => {
            let f = &p.khajiit[o.tone % p.khajiit.len()];
            (&f.coat, &f.coat, Some((&f.coat, &f.belly)))
        }
        "Argonian" => {
            let r = &p.argonian[o.tone % p.argonian.len()].ramp;
            (r, r, None)
        }
        "Elf" => (&p.elf[o.tone % p.elf.len()].ramp, hair_named(), None),
        _ => (&p.human[o.tone % p.human.len()].ramp, hair_named(), None),
    };
    let ramps = BTreeMap::from([("skin".to_string(), body_ramp.to_vec()), ("boot".to_string(), boot.to_vec())]);
    let body = build_neutral_body(&ramps, &BodyOpts::default());
    let mut faces = body.clone();
    faces.extend(build_hair(hair_color, race, Some(body_ramp), &o.hair_style));
    if let Some((coat, belly)) = fur {
        faces.extend(build_tail(coat, "khajiit"));
        faces.extend(build_body_fur(&body, Some(coat), Some(belly), "all"));
    } else if race == "Argonian" {
        faces.extend(build_tail(body_ramp, "argonian"));
        faces.extend(build_body_scales(&body, body_ramp));
    }
    faces
}
