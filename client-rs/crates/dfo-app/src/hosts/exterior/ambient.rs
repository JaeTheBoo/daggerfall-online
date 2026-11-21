//! The wildlife (src/scenes/ambientLifeHost.js `frame`): who stands (dfo-hosts ambient_cast) read every
//! AL_CAST_EVERY_S, then dfo-hosts' AmbientLife stepped over the place's ground and its instances handed out.

use dfo_audio::made::Mulberry32;
use dfo_hosts::ambient::{ambient_cast, wildlife_density, wildlife_word, Cast, CastInput, NO_CAST};
use dfo_hosts::ambient_motion::{AmbientLife, AmbientWorld, Env};
use dfo_hosts::weather::Weather;
use dfo_scene::build::EYE_HEIGHT;

use super::{HostFrame, HostOut};

/// src/scenes/ambientLifeHost.js AL_CAST_EVERY_S: game seconds between two reads of who stands.
pub const AL_CAST_EVERY_S: f64 = 0.5;

/// The place's world as the creatures read it (ambientLifeHost.js benchWorld).
struct PlaceWorld<'a, 'b>(&'a HostFrame<'b>);

impl AmbientWorld for PlaceWorld<'_, '_> {
    fn ground(&self, x: f64, z: f64) -> f64 {
        self.0.ground_at(x, z).unwrap_or(f64::NEG_INFINITY)
    }
    fn wet(&self, x: f64, z: f64) -> bool {
        // shortcut: water is the sea sheet's top only (no tile read), until the ground hands its water tiles out
        match (self.0.sea, self.0.ground_at(x, z)) {
            (Some(s), Some(g)) => g < f64::from(s),
            (_, None) => true,
            _ => false,
        }
    }
    fn roof(&self, _x: f64, _z: f64, _top: f64) -> f64 {
        // shortcut: no collider seam reaches the hosts, so no roofs; perches wait for one
        f64::NEG_INFINITY
    }
}

pub struct AmbientHost {
    pub life: AmbientLife,
    pub cast: Cast,
    cast_wait: f64,
    dice: Mulberry32,
}

impl Default for AmbientHost {
    fn default() -> Self {
        AmbientHost { life: AmbientLife::default(), cast: NO_CAST, cast_wait: 0.0, dice: Mulberry32::new(0x0a1f_e5ed) }
    }
}

impl AmbientHost {
    pub fn frame(&mut self, f: &HostFrame, out: &mut HostOut) {
        let d = if f.enhanced && f.outside { wildlife_density(None, f.pref("pref:ambientLife", true)) } else { 0.0 };
        if d <= 0.0 {
            if self.life.live() > 0 {
                self.life.clear();
            }
            return;
        }
        let feet = [f.eye[0], f.ground_at(f.eye[0], f.eye[2]).unwrap_or(f.eye[1] - EYE_HEIGHT), f.eye[2]];
        let world = PlaceWorld(f);
        let dice = &mut self.dice;
        let mut random = || dice.next_f64();
        let mut e = Env { world: &world, random: &mut random };
        self.life.survey(feet, &e);
        self.cast_wait -= f.dt.max(0.0);
        if self.cast_wait <= 0.0 {
            self.cast_wait = AL_CAST_EVERY_S;
            let weather = Weather::from_word(&f.view.weather).unwrap_or(Weather::Sunny);
            // shortcut: `heard` is the world's own word (weatherFront.js soundWeather is not applied here)
            self.cast = ambient_cast(CastInput {
                minute_of_day: f64::from(f.view.minute),
                weather: wildlife_word(weather, weather),
                climate: f.view.climate.map_or(0, i32::from),
                winter: f.view.winter.unwrap_or(false),
                town: self.life.town(),
                coast: self.life.coast,
                density: d,
            });
        }
        self.life.step(f.dt, feet, &self.cast, &mut e);
        out.creatures = self.life.write();
    }
}
