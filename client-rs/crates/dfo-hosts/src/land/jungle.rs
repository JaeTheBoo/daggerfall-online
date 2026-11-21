//! The jungle's air (src/scenes/jungleHost.js): the haze that thickens deep in a jungle and the canopy that darkens
//! the light under it, stepped each frame and handed to the renderer as its uniforms and the fog's colour. The jungle
//! field and the haze's and canopy's laws are dfo-terrain::jungle's and dfo-scene::jungle::canopy's; where the eye is
//! (its pixel and its place in it) and the ground under it come in from the streaming host.

use dfo_scene::jungle::canopy::{canopy_fog, canopy_leaves, canopy_share, canopy_under, CanopyState};
use dfo_terrain::jungle::haze::{
    fog_color_with, haze_day_factor, haze_drift, haze_share, haze_sky_uniform, haze_uniforms, haze_weather_factor,
    step_haze, HazeState, DENSITY, LAYER,
};
use dfo_terrain::sampler::TERRAIN_SIZE as PIXEL_M;

/// An eye placed in the map: its pixel and its pixel-local x and z.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Where {
    pub px: i32,
    pub py: i32,
    pub lx: f64,
    pub lz: f64,
}

impl Where {
    /// The place in the world's own frame (x east, z north as negative pixel rows).
    pub fn abs(&self) -> (f64, f64) {
        (self.px as f64 * PIXEL_M + self.lx, -(self.py as f64) * PIXEL_M + self.lz)
    }
}

/// One frame's reading for the haze.
pub struct HazeIn<'a> {
    pub fog_color: [f64; 3],
    pub fog_factor: Option<f64>,
    /// The eye in the scene, and (where the travel view follows a traveller) the focus the haze is read about.
    pub eye: [f64; 3],
    pub focus: [f64; 3],
    pub eye_at: Where,
    pub focus_at: Where,
    pub dt: f64,
    /// Minute of the day.
    pub minute: f64,
    pub weather: &'a str,
    pub wind: Option<[f64; 2]>,
    /// The jungle's depth at the focus (jungleNine and jungleDepthAt), None outside any jungle's field.
    pub depth: Option<f64>,
    /// The canopy field's depth at the eye, None where no canopy stands.
    pub canopy_depth: Option<f64>,
    /// The eye's height over the ground under it (the canopy fades as one climbs out of it).
    pub over_ground: f64,
    /// The ground under the focus as the haze lies on it (src/scenes/jungleHost.js groundUnder), scene height.
    pub ground_under: f64,
    /// The floating origin's height (the scene's compensation).
    pub cy: f64,
}

/// What the renderer and the sky take this frame.
#[derive(Clone, Debug, PartialEq)]
pub struct HazeOut {
    pub fog_color: [f64; 3],
    /// The haze's uniforms, None when it is off.
    pub haze: Option<[f32; 8]>,
    /// The sky's haze uniform, None when it is off.
    pub sky_haze: Option<[f32; 4]>,
    /// The canopy's leaves for the sky, None with no canopy over the eye.
    pub canopy: Option<[f32; 4]>,
}

/// The jungle host's state between frames.
#[derive(Clone, Debug, Default)]
pub struct JungleView {
    pub haze_on: bool,
    pub canopy_on: bool,
    pub haze: HazeState,
    pub canopy: CanopyState,
    pub uniforms: [f32; 8],
    clock: f64,
}

impl JungleView {
    /// `createJungleHost`: `haze` the haze's switch; `canopy` whether a canopy field is read (zones that name one).
    pub fn new(haze: bool, canopy: bool) -> Self {
        Self { haze_on: haze, canopy_on: canopy, ..Default::default() }
    }

    fn canopied(&self, c: Option<[f64; 3]>) -> ([f64; 3], Option<[f32; 4]>, bool) {
        match c {
            Some(c) if self.canopy.w > 0.0 => {
                let f = canopy_fog(c, self.canopy.w).map(|v| v as f64);
                (f, Some(canopy_leaves(self.canopy.w, f)), true)
            }
            Some(c) => (c, None, false),
            None => ([0.0; 3], None, false),
        }
    }

    fn off(&mut self, fog: [f64; 3]) -> HazeOut {
        self.haze.share = 0.0;
        self.haze.primed = false;
        self.uniforms = [0.0; 8];
        let (c, canopy, _) = self.canopied(Some(fog));
        HazeOut { fog_color: c, haze: None, sky_haze: None, canopy }
    }

    /// `haze`: a frame's step. Answers the fog's colour and the uniforms to hand on.
    pub fn frame(&mut self, f: &HazeIn) -> HazeOut {
        if self.canopy_on {
            let target = f.canopy_depth.map_or(0.0, |d| canopy_share(d) * canopy_under(f.over_ground));
            let (x, z) = f.eye_at.abs();
            self.canopy.step(f.dt, [x, f.eye[1], z], target);
        }
        if !self.haze_on {
            return self.off(f.fog_color);
        }
        self.clock += f.dt.clamp(0.0, 1.0);
        let share = f.depth.map_or(0.0, haze_share);
        if share <= 0.0 && self.haze.share < 1e-4 {
            return self.off(f.fog_color);
        }
        let (ax, az) = f.focus_at.abs();
        let density = DENSITY
            * haze_day_factor(f.minute / 60.0)
            * haze_weather_factor(f.weather)
            * haze_drift(ax, az, self.clock, f.wind);
        let floor = f.ground_under + LAYER - f.cy;
        step_haze(&mut self.haze, f.dt, [ax, f.focus[1] - f.cy, az], share, density, floor);
        let mut u = haze_uniforms(&self.haze);
        u[1] = (u[1] as f64 + f.cy) as f32;
        self.uniforms = u;
        let on = u[4] != 0.0;
        let colour = fog_color_with(f.fog_color, f.fog_factor, &u, f.focus[1]).map(|v| v as f64);
        let (colour, canopy, _) = self.canopied(Some(colour));
        HazeOut {
            fog_color: if on { colour } else { f.fog_color },
            haze: on.then_some(u),
            sky_haze: on.then(|| haze_sky_uniform(colour, &u, f.focus[1])),
            canopy,
        }
    }
}
