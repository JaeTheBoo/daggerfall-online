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

/// The place's world as the creatures read it (ambientLifeHost.js streamedWorld): the walk ground (the sea's top
/// over a carved sea), the sea and the lakes' water tiles, and the place's collider's roofs.
struct PlaceWorld<'a, 'b>(&'a HostFrame<'b>, Option<&'a dfo_motor::collider::Collider>);

/// ambientLifeHost.js colliderRoof's reach.
const ROOF_REACH: f64 = 160.0;

impl AmbientWorld for PlaceWorld<'_, '_> {
    fn ground(&self, x: f64, z: f64) -> f64 {
        match (self.0.ground_at(x, z), self.0.sea) {
            (Some(g), Some(s)) => g.max(f64::from(s)),
            (Some(g), None) => g,
            (None, _) => f64::NEG_INFINITY,
        }
    }
    fn wet(&self, x: f64, z: f64) -> bool {
        let Some(g) = self.0.ground_at(x, z) else { return true };
        if self.0.sea.is_some_and(|s| g < f64::from(s)) {
            return true;
        }
        // groundSampleAt's tile, isOutdoorWaterTile (terrainSurface.js)
        let tile = self.0.loaded.and_then(|l| l.ground.as_ref()).and_then(|g| g.tile_at(x, z));
        tile.is_some() && dfo_motor::exterior::player_tile_map_index(tile) == dfo_motor::exterior::WATER_TILE_INDEX
    }
    fn roof(&self, x: f64, z: f64, top: f64) -> f64 {
        // colliderRoof: the first mesh a ray down from `top` meets
        let d = self.1.map_or(f64::INFINITY, |c| c.raycast([x, top, z], [0.0, -1.0, 0.0], ROOF_REACH, false));
        if d.is_finite() {
            top - d
        } else {
            f64::NEG_INFINITY
        }
    }
}

pub struct AmbientHost {
    pub life: AmbientLife,
    pub cast: Cast,
    cast_wait: f64,
    dice: Mulberry32,
    // pkg-worldhosts-passes
    /// The front under the enhanced sky (exterior.js weatherFront, seed 7), for the word the ear hears.
    front: dfo_travel::weather_front::WeatherFront,
    clock_s: f64,
    /// The sky's wind model (shared.js windModel, seed 7), for the front's arrival.
    wind: dfo_rulesl::wind_model::WindModel,
    /// The land's weather map (set by the client with the aurora's), and its intensity here at a whole minute.
    pub weather: Option<crate::hosts::scenes3::snow_feed::LandWeather>,
    peak: Option<(f64, f64)>,
    /// The place's collider, baked again when the place changes (the roofs and perches).
    collider: Option<dfo_motor::collider::Collider>,
    baked: Option<Option<dfo_intent::Place>>,
}

impl Default for AmbientHost {
    fn default() -> Self {
        AmbientHost {
            life: AmbientLife::default(),
            cast: NO_CAST,
            cast_wait: 0.0,
            dice: Mulberry32::new(0x0a1f_e5ed),
            front: dfo_travel::weather_front::WeatherFront::new(7.0),
            clock_s: 0.0,
            wind: dfo_rulesl::wind_model::WindModel::new(7.0),
            weather: None,
            peak: None,
            collider: None,
            baked: None,
        }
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
        if self.baked.as_ref() != Some(&f.view.place) {
            self.baked = Some(f.view.place.clone());
            self.collider = f.loaded.map(|l| crate::hosts::dungeon::collider_of(&l.scene));
        }
        let world = PlaceWorld(f, self.collider.as_ref());
        let dice = &mut self.dice;
        let mut random = || dice.next_f64();
        let mut e = Env { world: &world, random: &mut random };
        self.life.survey(feet, &e);
        // exterior.js: fx = weatherFront.tick(...), ambientWord = enhancedFront ? soundWeather(fx, weather) : weather.
        // The arrival is the sky's (shared.js frontArrival: windModel.arrival()) on the shared clock's minutes.
        self.clock_s += f.dt.max(0.0);
        let sky_minutes = dfo_events::starfall::night::sky_classic_minutes(f.wall_ms);
        self.wind.tick(sky_minutes, &f.view.weather, None, 0.0);
        // The peak is the weather map's intensity at the player on its lane (weatherSim.js currentWeatherIntensity),
        // read once a whole minute. The front runs off the law's lane (law off, the word its own system).
        let on_map = f.pref("enhancedEnvironments", true) && f.pref("weatherEvents", true);
        let minute = sky_minutes.floor();
        let peak = match (self.weather.filter(|_| on_map), f.where_at(f.eye[0], f.eye[2])) {
            (Some(lw), Some(w)) => {
                if self.peak.is_none_or(|(m, _)| m != minute) {
                    let (x, z) =
                        dfo_travel::weather_field::field_of_pixel_local(f64::from(w.px), f64::from(w.py), w.lx, w.lz);
                    self.peak = Some((minute, lw.map.weather_at(x, z, minute, None, None).intensity));
                }
                self.peak.map(|p| p.1)
            }
            _ => None,
        };
        let sample = self.front.tick(&dfo_travel::weather_front::FrontTick {
            dt: f.dt.max(0.0),
            weather: &f.view.weather,
            system: &f.view.weather,
            arrival: self.wind.arrival(),
            now_minutes: sky_minutes,
            tsec: self.clock_s,
            jump: false,
            peak,
            law: false,
            share: 0.0,
        });
        let heard = dfo_travel::weather_front::sound_weather(sample.rain, sample.shown, &f.view.weather);
        self.cast_wait -= f.dt.max(0.0);
        if self.cast_wait <= 0.0 {
            self.cast_wait = AL_CAST_EVERY_S;
            let weather = Weather::from_word(&f.view.weather).unwrap_or(Weather::Sunny);
            let heard = Weather::from_word(heard).unwrap_or(weather);
            self.cast = ambient_cast(CastInput {
                minute_of_day: f64::from(f.view.minute),
                weather: wildlife_word(heard, weather),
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
