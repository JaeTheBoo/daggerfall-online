//! The land past the Bay from the player's own map of Tamriel (src/ui/tamrielTrace.js `loadTamrielTrace`, then
//! src/world/tamriel/tamrielLand.js `provinceKeyAt` and tamrielFrame.js `bayToPicture`): TAMRIEL2.IMG and TMAP00I0.IMG
//! traced (dfo-ui-intro `tamriel_trace`), the trace's smooth law (dfo-terrain `LandLaw`), and the fit the streamed
//! ground's continent bake was made with, so the province a place reads is the one its ground stands on. The aurora's
//! place rule (skyrimAurora.js) reads it as its [`AuroraLand`].
//!
//! Departures, named: the trace is made afresh each run (no IndexedDB cache), and the Waterfront canal is not cut from
//! the land (tamrielGeography.js's authored city is not in the app).

use std::path::Path;

use dfo_assets::img::ImgFile;
use dfo_assets::palette::DfPalette;
use dfo_hosts::land::skyrim_aurora::AuroraLand;
use dfo_terrain::tamriel_land::{Fit, LandLaw, Trace};
use dfo_ui_intro::tamriel_trace::{sea_indices, trace_tamriel_picture};

pub struct TamrielTrace {
    pub law: LandLaw,
    pub fit: Fit,
    /// pkg-worldhosts: the trace itself and its lakes (dfo-terrain `picture_lakes`), which the places past the Bay
    /// stand on (world/tamriel_places.rs).
    pub trace: Trace,
    pub lakes: Vec<u8>,
}

impl TamrielTrace {
    /// The trace off the game's data at `arena2` (the Niben opened to the sea, as the world reads it), on the fit of
    /// the continent's bake.
    pub fn load(arena2: &Path) -> Result<Self, String> {
        let read = |name: &str| dfo_scene::build::read_arena2(arena2, name);
        let art = DfPalette::from_file(&read("ART_PAL.COL")?, "ART_PAL.COL").map_err(|e| e.0)?;
        let picture = ImgFile::load(&read("TMAP00I0.IMG")?, "TMAP00I0.IMG", Some(art.clone())).map_err(|e| e.0)?;
        let picker = ImgFile::load(&read("TAMRIEL2.IMG")?, "TAMRIEL2.IMG", Some(art.clone())).map_err(|e| e.0)?;
        // the painting's own palette, where it names one (the given one stands otherwise)
        let own = picture.palette_name();
        let pal = read(own).ok().and_then(|b| DfPalette::from_file(&b, own).ok()).unwrap_or(art);
        let blue = sea_indices(&|i| [pal.red(i), pal.green(i), pal.blue(i)]);
        let (pk, pc) = picker.bitmap(0, 0).zip(picture.bitmap(0, 0)).ok_or("the map of Tamriel has no picture")?;
        let t = trace_tamriel_picture(&pk.data, &pc.data, pk.width as usize, pk.height as usize, &blue, true)
            .ok_or("the two pictures do not share a grid")?;
        let trace = Trace { w: t.w, h: t.h, land: t.land, province: t.province };
        let (ox, oy, ppu) = dfo_terrain::continent::Continent::load_default()?.fit;
        let lakes = dfo_terrain::tamriel_land::picture_lakes(&trace);
        Ok(TamrielTrace { law: LandLaw::new(&trace), fit: Fit { ox, oy, ppu }, trace, lakes })
    }

    /// The province under Bay pixel (px, py)'s centre (provinceKeyAt over bayToPicture), None at sea.
    #[cfg(test)]
    pub fn province_of_pixel(&self, px: i32, py: i32) -> Option<&'static str> {
        let (x, y) = self.fit.bay_to_picture(f64::from(px) + 0.5, f64::from(py) + 0.5);
        self.law.province_key_at(x, y)
    }
}

impl AuroraLand for TamrielTrace {
    fn province_key_at(&self, x: f64, y: f64) -> Option<&str> {
        self.law.province_key_at(x, y)
    }
    fn bay_to_picture(&self, x: f64, y: f64) -> (f64, f64) {
        self.fit.bay_to_picture(x, y)
    }
    /// The trace stands whole from its load: one version.
    fn version(&self) -> u64 {
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_trace_names_the_provinces_on_the_bay_and_past_it() {
        let Some(a) = dfo_assets::arena2_path() else { return };
        let started = std::time::Instant::now();
        let Ok(t) = TamrielTrace::load(&a).map_err(|e| eprintln!("tamriel trace: {e}, skipped")) else { return };
        eprintln!("tamriel trace: loaded in {:?}", started.elapsed());
        // Daggerfall's pixel is High Rock's; past the Bay, Skyrim north, Morrowind east and Hammerfell south
        assert_eq!(t.province_of_pixel(207, 213), Some("HighRock"));
        assert_eq!(t.province_of_pixel(1600, -300), Some("Skyrim"));
        assert_eq!(t.province_of_pixel(2600, 150), Some("Morrowind"));
        assert_eq!(t.province_of_pixel(1000, 700), Some("Hammerfell"));
        assert_eq!(t.province_of_pixel(-300, 300), None, "the sea west of the Bay");
    }
}
