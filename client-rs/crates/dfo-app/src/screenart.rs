//! The classic screens' pictures and the world data their maps read, loaded from ARENA2 into the screens' own
//! [`UiRenderer`]: the fonts, the message box, each window's IMG, the travel map's art and places, the paper doll, the
//! item icons and the automap's top view. The windows themselves are dfo-ui's; screens.rs drives them.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use dfo_assets::cifrci::CifRciFile;
use dfo_assets::fnt::FntFile;
use dfo_assets::img::ImgFile;
use dfo_assets::maps::{longitude_latitude_to_map_pixel, MapsFile};
use dfo_assets::palette::DfPalette;
use dfo_assets::texture::{tex_name, TextureFile};
use dfo_render::{wgpu, Gpu, SceneData};
use dfo_scene::build::read_arena2;
use dfo_ui::automap::{rasterize_plan, AutomapArt, PlanTri, PlanView};
use dfo_ui::charsheet::CharSheetArt;
use dfo_ui::gpu::UiRenderer;
use dfo_ui::hud::Art;
use dfo_ui::image::{bitmap_rgba, load_cif_arts, load_img_art, UiImage};
use dfo_ui::inventory::InventoryArt;
use dfo_ui::msgbox::MsgBoxArt;
use dfo_ui::paperdoll::{compose, Body, Layer};
use dfo_ui::text::{build_font_atlas, Font};
use dfo_ui::travelmap::{self, TravelMapArt, TravelMapState, LOCATION_PIXEL_COLOR_INDICES};
use dfo_ui::TexId;

/// The automap panel's picture: the panel (318x169 native) at three times its size.
pub const PLAN_W: u32 = 318 * 3;
pub const PLAN_H: u32 = 169 * 3;
/// The top view's pixels a metre.
const PLAN_SCALE: f64 = 6.0;

pub struct ScreenArt {
    pub ui: UiRenderer,
    arena2: PathBuf,
    palette: DfPalette,
    fmap: DfPalette,
    /// FONT0000..FONT0004.
    pub fonts: Vec<Font>,
    pub boxes: MsgBoxArt,
    pub title: Art,
    pub menu: Art,
    pub pause: Art,
    pub sheet: CharSheetArt,
    pub inventory: InventoryArt,
    /// The bag's picture on the inventory's local target panel (INVE16I0.CIF).
    pub container: Option<Art>,
    pub automap: AutomapArt,
    pub travel: TravelMapArt,
    pub logbook: Art,
    pub spellbook: Art,
    pub book: Art,
    /// The composed paper doll (110x184).
    pub doll: Option<TexId>,
    /// Item pictures by TEXTURE archive and record; None for one that would not load.
    pub icons: HashMap<(u16, u16), Option<Art>>,
    /// The travel map's region pages, by name.
    pages: HashMap<String, Art>,
    /// The travel map's places, read on its first opening.
    pub world: Option<TravelWorld>,
    /// The automap's top view of the place, made when the automap opens.
    pub plan: Option<TexId>,
}

impl ScreenArt {
    pub fn load(gpu: &Gpu, format: wgpu::TextureFormat, arena2: &Path) -> Result<ScreenArt, String> {
        let mut ui = UiRenderer::new(gpu, format);
        let read = |name: &str| read_arena2(arena2, name).ok();
        let mut up = |p: &UiImage| ui.upload(gpu, p.width, p.height, &p.rgba);
        let palette = DfPalette::from_file(&read_arena2(arena2, "ART_PAL.COL")?, "ART_PAL.COL").map_err(|e| e.0)?;
        let fmap = DfPalette::from_file(&read_arena2(arena2, "FMAP_PAL.COL")?, "FMAP_PAL.COL").map_err(|e| e.0)?;
        let font = |i: usize, up: &mut dyn FnMut(&UiImage) -> TexId| -> Result<Font, String> {
            let fnt = FntFile::load(&read_arena2(arena2, &format!("FONT000{i}.FNT"))?).map_err(|e| e.0)?;
            let (w, h, rgba) = build_font_atlas(&fnt);
            Ok(Font { tex: up(&UiImage { width: w, height: h, rgba }), fnt })
        };
        let fonts = (0..5).map(|i| font(i, &mut up)).collect::<Result<Vec<_>, _>>()?;
        let img = |name: &str, p: &DfPalette, up: &mut dyn FnMut(&UiImage) -> TexId| load_img_art(&read, p, name, up);
        let pal = &palette;
        let boxes = MsgBoxArt {
            slices: load_cif_arts(&read, pal, "SPOP.RCI", &mut up)?,
            buttons: load_cif_arts(&read, pal, "BUTTONS.RCI", &mut up)?,
        };
        let picker = ImgFile::load(&read_arena2(arena2, "TRAV0I01.IMG")?, "TRAV0I01.IMG", Some(pal.clone()))
            .map_err(|e| e.to_string())?;
        let travel = TravelMapArt {
            overworld: img("TRAV0I00.IMG", pal, &mut up)?,
            find_at: img("TRAV0I03.IMG", pal, &mut up)?,
            filter_on: img("TRAV01I0.IMG", pal, &mut up)?,
            filter_off: img("TRAV01I1.IMG", pal, &mut up)?,
            down: img("TRAVAI05.IMG", pal, &mut up)?,
            up: img("TRAVBI05.IMG", pal, &mut up)?,
            right: img("TRAVCI05.IMG", pal, &mut up)?,
            left: img("TRAVDI05.IMG", pal, &mut up)?,
            border: img("MBRD00I0.IMG", pal, &mut up)?,
            picker: picker.bitmap(0, 0).cloned().ok_or("TRAV0I01.IMG has no picture")?,
            dot_colors: LOCATION_PIXEL_COLOR_INDICES.map(|i| fmap.get(i)),
            flash: fmap.get(244),
            confirm_rows: Vec::new(),
            not_found_rows: Vec::new(),
        };
        let doll = sample_doll(&read, pal).map(|d| up(&d)).map_err(|e| eprintln!("dfo-app: no paper doll ({e})")).ok();
        Ok(ScreenArt {
            title: img("TITL00I0.IMG", pal, &mut up)?,
            menu: img("PICK03I0.IMG", pal, &mut up)?,
            pause: img("OPTN00I0.IMG", pal, &mut up)?,
            sheet: CharSheetArt {
                sheet: img("INFO00I0.IMG", pal, &mut up)?,
                spinner: img("CHAR02I1.IMG", pal, &mut up).ok(),
            },
            inventory: InventoryArt {
                base: img("INVE00I0.IMG", pal, &mut up)?,
                selected: img("INVE01I0.IMG", pal, &mut up)?,
                info: img("ITEM00I0.IMG", pal, &mut up).ok(),
                arrows: Some((img("INVE06I0.IMG", pal, &mut up)?, img("INVE07I0.IMG", pal, &mut up)?)),
                font4: font(4, &mut up)?,
            },
            container: load_cif_arts(&read, pal, "INVE16I0.CIF", &mut up).ok().and_then(|c| c.get(9).copied()),
            automap: AutomapArt {
                background: img("AMAP00I0.IMG", pal, &mut up)?,
                compass: img("COMPASS.IMG", pal, &mut up)?,
                compass_box: img("COMPBOX.IMG", pal, &mut up)?,
            },
            logbook: img("LGBK00I0.IMG", pal, &mut up)?,
            spellbook: img("SPBK00I0.IMG", pal, &mut up)?,
            book: img("BOOK00I0.IMG", pal, &mut up)?,
            doll,
            fonts,
            boxes,
            travel,
            icons: HashMap::new(),
            pages: HashMap::new(),
            world: None,
            plan: None,
            arena2: arena2.to_path_buf(),
            palette,
            fmap,
            ui,
        })
    }

    /// FONT0003, the screens' text face.
    pub fn font(&self) -> &Font {
        &self.fonts[3]
    }

    /// A classic book's face by the book's font number (1..=5 are FONT0000..FONT0004); FONT0003 otherwise.
    pub fn book_font(&self, n: i32) -> &Font {
        if (1..=5).contains(&n) {
            &self.fonts[n as usize - 1]
        } else {
            self.font()
        }
    }

    /// A book in ARENA2's books folder, by file name, matched without case.
    pub fn read_book(&self, name: &str) -> Result<Vec<u8>, String> {
        let dir = find(&self.arena2, "BOOKS").ok_or("ARENA2 has no BOOKS folder")?;
        std::fs::read(find(&dir, name).ok_or_else(|| format!("no book {name}"))?).map_err(|e| e.to_string())
    }

    /// Each of `icons`' pictures uploaded once (an item's TEXTURE archive and record).
    pub fn load_icons(&mut self, gpu: &Gpu, icons: impl Iterator<Item = (u16, u16)>) {
        for key in icons {
            if self.icons.contains_key(&key) {
                continue;
            }
            let pic = icon_rgba(&self.arena2, &self.palette, key);
            let art = pic.map(|p| Art {
                tex: self.ui.upload(gpu, p.width, p.height, &p.rgba),
                w: p.width as f64,
                h: p.height as f64,
            });
            self.icons.insert(key, art.map_err(|e| eprintln!("dfo-app: no icon {key:?} ({e})")).ok());
        }
    }

    /// The travel map's open page, uploaded once (FMAP_PAL.COL).
    pub fn page(&mut self, gpu: &Gpu, name: &str) -> Option<Art> {
        if !self.pages.contains_key(name) {
            let read = |n: &str| read_arena2(&self.arena2, n).ok();
            let ui = &mut self.ui;
            let art = load_img_art(&read, &self.fmap, name, &mut |p| ui.upload(gpu, p.width, p.height, &p.rgba));
            self.pages.insert(name.to_owned(), art.map_err(|e| eprintln!("dfo-app: no page {name} ({e})")).ok()?);
        }
        self.pages.get(name).copied()
    }

    /// The travel map's places, read from MAPS.BSA on its first opening; `player` is the player's Bay pixel.
    pub fn open_world(&mut self, player: Option<(i32, i32)>) -> Result<&mut TravelWorld, String> {
        if self.world.is_none() {
            self.world = Some(TravelWorld::read(&self.arena2)?);
        }
        let w = self.world.as_mut().expect("just read");
        w.player = player;
        Ok(w)
    }

    /// The automap's top view of `scene` about `eye`. Inside, what stands above the eye is cut away, as the classic
    /// automap slices a dungeon's level; outside, the roofs show.
    pub fn make_plan(&mut self, gpu: &Gpu, scene: &SceneData, eye: [f32; 3], inside: bool) {
        let slice = if inside { eye[1] as f64 } else { f64::MAX };
        let view = PlanView { centre: (eye[0] as f64, eye[2] as f64), scale: PLAN_SCALE, yaw_deg: 0.0, slice_y: slice };
        let pic = rasterize_plan(&plan_tris(scene, eye[1]), view, PLAN_W, PLAN_H);
        self.plan = Some(self.ui.upload(gpu, pic.width, pic.height, &pic.rgba));
    }
}

/// A file or folder in `dir`, matched without case.
fn find(dir: &Path, name: &str) -> Option<PathBuf> {
    std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(name))
        .map(|e| e.path())
}

fn icon_rgba(arena2: &Path, palette: &DfPalette, (archive, record): (u16, u16)) -> Result<UiImage, String> {
    let name = tex_name(archive as u32);
    let bytes = read_arena2(arena2, &name)?;
    let t = TextureFile::load(&bytes, &name, Some(palette.clone())).map_err(|e| e.to_string())?;
    let bmp = t.bitmap(record as i32, 0).map_err(|e| e.to_string())?.unwrap_or_default();
    Ok(bitmap_rgba(&bmp, palette, Some(0)))
}

/// The paper doll from the Breton body set: the backdrop, the clothed body and the first head.
// shortcut: one race's body and no worn layers; compose the player's race and gear when the seam carries them.
fn sample_doll(read: &dyn Fn(&str) -> Option<Vec<u8>>, pal: &DfPalette) -> Result<UiImage, String> {
    let file = |name: &str| {
        ImgFile::load(&read(name).ok_or(name.to_string())?, name, Some(pal.clone())).map_err(|e| e.to_string())
    };
    let layer = |name: &str| -> Result<Layer, String> {
        let f = file(name)?;
        let (x, y) = f.image_offset();
        Ok(Layer { bmp: f.bitmap(0, 0).cloned().unwrap_or_default(), off: (x as i32, y as i32), dye: None, slot: None })
    };
    let bg = file("SCBG00I0.IMG")?;
    let (nude, clothed) = (layer("BODY00I0.IMG")?, layer("BODY00I1.IMG")?);
    let bytes = read("FACE00I0.CIF").ok_or("FACE00I0.CIF")?;
    let face = CifRciFile::load(&bytes, "FACE00I0.CIF", Some(pal.clone())).map_err(|e| e.to_string())?;
    let (fx, fy) = face.offset(0);
    let bmp = face.bitmap(0, 0).map_err(|e| e.to_string())?.unwrap_or_default();
    let head = Layer { bmp, off: (fx as i32, fy as i32), dye: None, slot: None };
    let body = Body { background: bg.bitmap(0, 0), nude: &nude, clothed: &clothed, head: &head };
    Ok(compose(pal, &body, None, &[], false, false, false).image)
}

/// The scene's floors and roofs seen from above: each triangle that is not a wall, placed by its mesh's model
/// matrix and shaded lighter the higher it stands over the eye's floor.
pub fn plan_tris(scene: &SceneData, eye_y: f32) -> Vec<PlanTri> {
    let mut out = Vec::new();
    for mesh in &scene.meshes {
        let m = mesh.model;
        let at = |i: u32| {
            let p = &mesh.positions[i as usize * 3..i as usize * 3 + 3];
            std::array::from_fn::<f32, 3, _>(|r| m[r] * p[0] + m[4 + r] * p[1] + m[8 + r] * p[2] + m[12 + r])
        };
        for t in mesh.indices.chunks_exact(3) {
            let [a, b, c] = [at(t[0]), at(t[1]), at(t[2])];
            let (u, v) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
            let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
            let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            // A wall stands near upright; a pitched roof (45 degrees) is kept.
            if len == 0.0 || n[1].abs() / len < 0.25 {
                continue;
            }
            let y = (a[1] + b[1] + c[1]) / 3.0;
            // The floor under the eye at 0.5, a roof two storeys up at full colour.
            let k = (0.5 + (y - eye_y + 1.7) / 12.0).clamp(0.35, 1.0);
            let rgb = [176.0, 150.0, 110.0].map(|v: f32| (v * k).min(255.0) as u8);
            let xz = [a, b, c].map(|p| (p[0] as f64, p[2] as f64));
            out.push(PlanTri { xz, y: y as f64, rgb, visited: true });
        }
    }
    out
}

/// A region's places as shown, each with its pixel.
type Places = Vec<(String, (i32, i32))>;

/// The travel map's view of MAPS.BSA, read once: every Bay pixel's politic index and every region's places.
pub struct TravelWorld {
    /// BAY-OWN: the classic map's pages are the Bay's (1000 x 500 pixels), so is POLITIC.PAK.
    politic: Vec<i32>,
    places: HashMap<(i32, i32), travelmap::Place>,
    names: HashMap<i32, Places>,
    /// Each region's place by its map table row: its pixel.
    pixels: HashMap<(i32, usize), (i32, i32)>,
    pub player: Option<(i32, i32)>,
}

/// BAY-OWN: POLITIC.PAK's width and height.
const BAY_W: i32 = 1000;
const BAY_H: i32 = 500;

impl TravelWorld {
    fn read(arena2: &Path) -> Result<TravelWorld, String> {
        let [m, c, p] = crate::places::maps_bytes(arena2)?;
        let maps = MapsFile::new(&m, &c, &p).map_err(|e| e.0)?;
        let politic =
            (0..BAY_H).flat_map(|y| (0..BAY_W).map(move |x| (x, y))).map(|(x, y)| maps.politic_index(x, y)).collect();
        let (mut places, mut names, mut pixels) = (HashMap::new(), HashMap::<i32, Vec<_>>::new(), HashMap::new());
        for r in 0..maps.region_count() {
            let Ok(reg) = maps.region(r) else { continue };
            for (i, e) in reg.map_table.iter().enumerate() {
                let px = longitude_latitude_to_map_pixel(e.longitude as i32, e.latitude as i32);
                let name = reg.map_names[i].clone();
                // shortcut: every place shows as discovered; the seam carries no discovered set yet.
                places.insert(
                    px,
                    travelmap::Place {
                        map_index: i,
                        location_type: e.location_type,
                        discovered: true,
                        name: name.clone(),
                    },
                );
                names.entry(r as i32).or_default().push((name, px));
                pixels.insert((r as i32, i), px);
            }
        }
        Ok(TravelWorld { politic, places, names, pixels, player: None })
    }

    /// The pixel of a region's place by its map table row: where a travel request goes.
    pub fn pixel_of(&self, region: i32, map_index: usize) -> Option<(i32, i32)> {
        self.pixels.get(&(region, map_index)).copied()
    }
}

impl TravelMapState for TravelWorld {
    fn politic(&self, x: i32, y: i32) -> i32 {
        if (0..BAY_W).contains(&x) && (0..BAY_H).contains(&y) {
            self.politic[(y * BAY_W + x) as usize]
        } else {
            0
        }
    }
    fn place_at(&self, x: i32, y: i32) -> Option<travelmap::Place> {
        self.places.get(&(x, y)).cloned()
    }
    fn player_pixel(&self) -> Option<(i32, i32)> {
        self.player
    }
    fn region_places(&self, region: i32) -> Vec<(String, (i32, i32))> {
        self.names.get(&region).cloned().unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_render::{MeshData, IDENTITY};

    #[test]
    fn the_plan_keeps_floors_and_drops_walls() {
        // A floor quad's two triangles at y 0 and one wall triangle standing up.
        let positions = vec![0., 0., 0., 1., 0., 0., 1., 0., 1., 0., 0., 1., 0., 0., 0., 0., 2., 0., 1., 0., 0.];
        let mut model = IDENTITY;
        model[12] = 10.0; // moved 10 m east
        let mesh = MeshData {
            normals: vec![0.0; positions.len()],
            uvs: vec![0.0; positions.len() / 3 * 2],
            positions,
            indices: vec![0, 1, 2, 0, 2, 3, 4, 5, 6],
            draws: vec![],
            model,
        };
        let tris = plan_tris(&SceneData { meshes: vec![mesh], billboards: vec![] }, 1.7);
        assert_eq!(tris.len(), 2, "the wall is left out");
        assert_eq!(tris[0].xz[0], (10.0, 0.0), "placed by the model matrix");
    }
}
