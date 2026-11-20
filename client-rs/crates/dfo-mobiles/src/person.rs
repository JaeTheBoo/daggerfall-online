//! A townsperson's billboard, ported from src/characters/mobile/mobilePerson.js (DFU MobilePersonBillboard): the
//! move wheel (records 0-4, mirrored like the monsters', 4 fps) and the idle record (5, a guard's 15, 1 fps). Where
//! the person walks is the server's; this is only the picture.

use crate::size::RecordSizes;
use crate::unit::{mobile_orientation, Pick};

pub const PERSON_MOVE_FPS: f64 = 4.0;
pub const PERSON_IDLE_FPS: f64 = 1.0;
pub const PERSON_IDLE_RECORD: u16 = 5;
pub const PERSON_GUARD_IDLE_RECORD: u16 = 15;
pub const GUARD_TEXTURE: u16 = 399;
pub const MOVE_RECORDS: [u16; 8] = [0, 1, 2, 3, 4, 3, 2, 1];
pub const MOVE_FLIPS: [bool; 8] = [false, false, false, false, false, true, true, true];

/// SetPerson's archives: (race, male variants, female variants).
pub const PERSON_TEXTURES: [(&str, [u16; 4], [u16; 4]); 3] = [
    ("Redguard", [381, 382, 383, 384], [395, 396, 397, 398]),
    ("Nord", [387, 388, 389, 390], [392, 393, 451, 452]),
    ("Breton", [385, 386, 391, 394], [453, 454, 455, 456]),
];

/// A walker's archive by race, gender and outfit variant (0..3). A race Daggerfall draws no walker for wears
/// Breton, as the JS's tables fall back.
pub fn person_archive(race: &str, female: bool, variant: usize) -> u16 {
    let row = PERSON_TEXTURES
        .iter()
        .find(|r| r.0 == race)
        .unwrap_or(&PERSON_TEXTURES[2]);
    (if female { row.2 } else { row.1 })[variant % 4]
}

/// One townsperson's picture clock.
#[derive(Clone, Debug)]
pub struct PersonSprite {
    pub archive: u16,
    pub guard: bool,
    sizes: RecordSizes,
    idle: bool,
    frame: i64,
    timer: f64,
}

impl PersonSprite {
    pub fn new(archive: u16, sizes: RecordSizes) -> PersonSprite {
        PersonSprite {
            archive,
            guard: archive == GUARD_TEXTURE,
            sizes,
            idle: false,
            frame: 0,
            timer: 0.0,
        }
    }

    /// One update. `idle` is the server's word that the person stands (the politeness gate); `yaw` its facing.
    /// Each switch between walking and standing starts the new cycle at its first frame.
    pub fn update(
        &mut self,
        dt: f64,
        idle: bool,
        yaw: f64,
        feet: [f64; 3],
        camera: [f64; 3],
    ) -> Pick {
        if idle != self.idle {
            self.idle = idle;
            self.frame = 0;
            self.timer = 0.0;
        }
        // A non-finite dt would never leave the clock's loop.
        let dt = if dt.is_finite() { dt } else { 0.0 };
        let fps = if idle {
            PERSON_IDLE_FPS
        } else {
            PERSON_MOVE_FPS
        };
        self.timer += dt;
        while self.timer >= 1.0 / fps {
            self.timer -= 1.0 / fps;
            self.frame += 1;
        }
        let (record, flip) = if idle {
            (
                if self.guard {
                    PERSON_GUARD_IDLE_RECORD
                } else {
                    PERSON_IDLE_RECORD
                },
                false,
            )
        } else {
            let o = mobile_orientation(yaw, feet, camera);
            (MOVE_RECORDS[o], MOVE_FLIPS[o])
        };
        let n = self.sizes.frame_count(record).max(1) as i64;
        Pick {
            record,
            frame: (self.frame % n) as i32,
            flip,
        }
    }
}
