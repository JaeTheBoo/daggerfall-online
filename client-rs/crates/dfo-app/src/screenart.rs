//! The classic screens' pictures and the world data their maps read, loaded from ARENA2 into the screens' own
//! [`UiRenderer`]: the fonts, the message box, each window's IMG, the travel map's art and places, the player's paper
//! doll, the item icons, the spellbook's icon sheets, the automap's top view and its player marker (the disc and
//! ARCH3D mesh 99900, the arrow). The windows themselves are dfo-ui's; screens.rs drives them.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use dfo_assets::arch3d::Arch3dFile;
use dfo_assets::fnt::FntFile;
use dfo_assets::img::ImgFile;
use dfo_assets::maps::{longitude_latitude_to_map_pixel, MapsFile};
use dfo_assets::palette::DfPalette;
use dfo_assets::texture::{tex_name, TextureFile};
use dfo_intent::{Look, Player};
use dfo_render::{wgpu, Gpu, SceneData};
pub use dfo_scene::build::read_arena2;
use dfo_ui::automap::{
    build_exterior_layout, rasterize_plan, view_layout, AutomapArt, LayoutBlock, PlanTri, PlanView, ViewMode,
    CLASSIC_COLOURS,
};
use dfo_ui::automapcam::{disc_image, stamp_image, MarkerArt, STAMP_PX};
use dfo_ui::charsheet::CharSheetArt;
use dfo_ui::gpu::UiRenderer;
use dfo_ui::hud::Art;
use dfo_ui::image::{load_cif_arts, load_img_art, UiImage};
use dfo_ui::inventory::InventoryArt;
use dfo_ui::msgbox::MsgBoxArt;
use dfo_ui::paperdoll::Doll;
use dfo_ui::spellbook::{ICON_SHEET, MASK_SHEET};
use dfo_ui::text::{build_font_atlas, Font};
use dfo_ui::trade::{TradeArt, TradeMode};
use dfo_ui::travelmap::{self, TravelMapArt, TravelMapState, LOCATION_PIXEL_COLOR_INDICES};
use dfo_ui::TexId;

use crate::places::TownMap;

/// The automap panel's picture: the panel (318x169 native) at three times its size.
pub const PLAN_W: u32 = 318 * 3;
pub const PLAN_H: u32 = 169 * 3;
/// ARCH3D's player arrow (the automap marker's mesh).
const ARROW_MESH: u32 = 99900;
/// The trade window's modes, each with its action panel's art.
const TRADE_MODES: [TradeMode; 5] =
    [TradeMode::Buy, TradeMode::Sell, TradeMode::SellMagic, TradeMode::Repair, TradeMode::Identify];

/// The shop popups' panels.
pub struct ShopArt {
    pub merchant: Art,
    pub repair: Art,
    pub guild: Art,
    pub guild_member: Art,
}

/// The automap's player marker: the disc, the arrow's top-view triangles and its stamp at the last angle.
pub struct MarkerParts {
    disc: TexId,
    arrow: Vec<[(f64, f64); 3]>,
    stamp: Option<(f64, TexId, f64)>,
}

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
    /// The bag's picture on the inventory's local target panel, and the ground pile's on its remote one
    /// (INVE16I0.CIF's Backpack and Ground).
    pub container: Option<Art>,
    pub ground: Option<Art>,
    pub automap: AutomapArt,
    pub travel: TravelMapArt,
    pub logbook: Art,
    pub spellbook: Art,
    pub book: Art,
    /// The player's composed paper doll (110x184), its layers for `slot_at`, and what it shows.
    pub doll: Option<TexId>,
    pub doll_layout: Option<Doll>,
    doll_shown: Option<(String, bool, u8, Vec<Look>)>,
    /// ICON00I0 and MASK04I0, the spellbook's icon sheets.
    pub spell_sheets: (Option<Art>, Option<Art>),
    /// CNFG00I0 and CNFG00I1, the controls window.
    pub controls: (Art, Option<Art>),
    pub shop: ShopArt,
    pub trade: TradeArt,
    trade_actions: Vec<(TradeMode, Art)>,
    pub marker: MarkerParts,
    /// Item pictures by TEXTURE archive and record; None for one that would not load.
    pub icons: HashMap<crate::itemart::IconKey, Option<(Art, dfo_ui::itemicon::Cut)>>,
    /// The travel map's region pages, by name.
    pages: HashMap<String, Art>,
    /// The travel map's places, read on its first opening.
    pub world: Option<TravelWorld>,
    /// The automap's top view of the place at its camera's view; the place's floors and roofs from above, read
    /// when the automap opens.
    pub plan: Option<TexId>,
    plan_view: Option<PlanView>,
    plan_tris: Vec<PlanTri>,
    /// A town's layout picture (the town map), drawn in the plan's stead.
    layout: Option<UiImage>,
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
        let arrow = arrow_tris(&read).map_err(|e| eprintln!("dfo-app: no automap arrow ({e})")).unwrap_or_default();
        let inventory_art = |up: &mut dyn FnMut(&UiImage) -> TexId| -> Result<InventoryArt, String> {
            Ok(InventoryArt {
                base: img("INVE00I0.IMG", pal, up)?,
                selected: img("INVE01I0.IMG", pal, up)?,
                info: img("ITEM00I0.IMG", pal, up).ok(),
                arrows: Some((img("INVE06I0.IMG", pal, up)?, img("INVE07I0.IMG", pal, up)?)),
                font4: font(4, up)?,
            })
        };
        let mut trade_actions = Vec::new();
        for m in TRADE_MODES {
            trade_actions.push((m, img(m.action_art(), pal, &mut up)?));
        }
        let containers = load_cif_arts(&read, pal, "INVE16I0.CIF", &mut up).ok();
        Ok(ScreenArt {
            title: img("TITL00I0.IMG", pal, &mut up)?,
            menu: img("PICK03I0.IMG", pal, &mut up)?,
            pause: img("OPTN00I0.IMG", pal, &mut up)?,
            sheet: CharSheetArt {
                sheet: img("INFO00I0.IMG", pal, &mut up)?,
                spinner: img("CHAR02I1.IMG", pal, &mut up).ok(),
            },
            inventory: inventory_art(&mut up)?,
            trade: TradeArt {
                inventory: inventory_art(&mut up)?,
                cost: img("SHOP00I0.IMG", pal, &mut up)?,
                action: None,
            },
            trade_actions,
            spell_sheets: (img(ICON_SHEET, pal, &mut up).ok(), img(MASK_SHEET, pal, &mut up).ok()),
            controls: (img("CNFG00I0.IMG", pal, &mut up)?, img("CNFG00I1.IMG", pal, &mut up).ok()),
            shop: ShopArt {
                merchant: img(dfo_ui::shops::MERCHANT_IMG, pal, &mut up)?,
                repair: img(dfo_ui::shops::REPAIR_IMG, pal, &mut up)?,
                guild: img(dfo_ui::shops::GUILD_IMG, pal, &mut up)?,
                guild_member: img(dfo_ui::shops::GUILD_MEMBER_IMG, pal, &mut up)?,
            },
            marker: MarkerParts { disc: up(&disc_image(64)), arrow, stamp: None },
            container: containers.as_ref().and_then(|c| c.get(9).copied()),
            ground: containers.as_ref().and_then(|c| c.get(2).copied()),
            automap: AutomapArt {
                background: img("AMAP00I0.IMG", pal, &mut up)?,
                compass: img("COMPASS.IMG", pal, &mut up)?,
                compass_box: img("COMPBOX.IMG", pal, &mut up)?,
            },
            logbook: img("LGBK00I0.IMG", pal, &mut up)?,
            spellbook: img("SPBK00I0.IMG", pal, &mut up)?,
            book: img("BOOK00I0.IMG", pal, &mut up)?,
            doll: None,
            doll_layout: None,
            doll_shown: None,
            fonts,
            boxes,
            travel,
            icons: HashMap::new(),
            pages: HashMap::new(),
            world: None,
            plan: None,
            plan_view: None,
            plan_tris: Vec::new(),
            layout: None,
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

    /// Each of `icons`' pictures uploaded once (an item's TEXTURE archive and record, dyed), with its opaque part.
    pub fn load_icons(&mut self, gpu: &Gpu, icons: impl Iterator<Item = crate::itemart::IconKey>) {
        for key in icons {
            if self.icons.contains_key(&key) {
                continue;
            }
            let pic = icon_rgba(&self.arena2, &self.palette, key);
            let art = pic.map(|p| {
                let tex = self.ui.upload(gpu, p.width, p.height, &p.rgba);
                (Art { tex, w: p.width as f64, h: p.height as f64 }, dfo_ui::itemicon::Cut::of(&p))
            });
            self.icons.insert(key, art.map_err(|e| eprintln!("dfo-app: no icon {key:?} ({e})")).ok());
        }
    }

    /// The spell icons, ICON00I0's 16px squares (`spell_icon_rect`) each uploaded on its own; None where the sheet
    /// would not load.
    pub fn spell_icons(&mut self, gpu: &Gpu) -> Vec<Option<TexId>> {
        use dfo_ui_enhanced::goods::art::{spell_icon_rect, SPELL_ICON_COUNT};
        let Some(sheet) = read_arena2(&self.arena2, ICON_SHEET)
            .ok()
            .and_then(|b| ImgFile::load(&b, ICON_SHEET, Some(self.palette.clone())).ok())
            .and_then(|i| dfo_ui::image::img_rgba(&i))
        else {
            return vec![None; SPELL_ICON_COUNT as usize];
        };
        (0..SPELL_ICON_COUNT)
            .map(|n| {
                let [x, y, w, h] = spell_icon_rect(n)?.map(|v| v as u32);
                if x + w > sheet.width || y + h > sheet.height {
                    return None;
                }
                let at = |r: u32| ((y + r) * sheet.width + x) as usize * 4;
                let rgba: Vec<u8> = (0..h).flat_map(|r| sheet.rgba[at(r)..at(r) + w as usize * 4].to_vec()).collect();
                Some(self.ui.upload(gpu, w, h, &rgba))
            })
            .collect()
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

    /// The travel map's places, read from MAPS.BSA on its first opening; `player` is the player's Bay pixel, `marks`
    /// the world's circles.
    pub fn open_world(
        &mut self,
        player: Option<(i32, i32)>,
        marks: Vec<travelmap::MapMark>,
    ) -> Result<&mut TravelWorld, String> {
        if self.world.is_none() {
            self.world = Some(TravelWorld::read(&self.arena2)?);
        }
        let w = self.world.as_mut().expect("just read");
        w.player = player;
        w.marks = marks;
        // pkg-winrows-mapyards: the day's zone halls the summaries answer (mapPlacesHost.js wildActiveNow)
        let now =
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_millis() as f64);
        w.map_places.tick_halls(now);
        // pkg-winrows-mapyards end
        // pkg-winrows-ether2: the captain's charts the isles' places read (mapPlacesHost.js tvEtherKnown)
        w.map_places.charted = crate::map_places::charted_keys();
        Ok(w)
    }

    /// The automap's source: the place's floors and roofs from above (`scene` about the eye's height), read when the
    /// automap opens; its picture is made at the camera's first view.
    /// `seen`, inside a dungeon: the meshes the reveal has seen; the plan draws only those (automapWindow.js draws
    /// the record's revealed models). None draws every mesh.
    pub fn make_plan(
        &mut self,
        scene: &SceneData,
        eye_y: f32,
        town: Option<&TownMap>,
        mode: ViewMode,
        seen: Option<&std::collections::HashSet<usize>>,
    ) {
        self.layout = town.map(|t| town_layout(t, mode));
        self.plan_tris = match (&self.layout, seen) {
            (Some(_), _) => Vec::new(),
            (None, Some(k)) => plan_tris_of(scene, eye_y, &|i| k.contains(&i)),
            (None, None) => plan_tris(scene, eye_y),
        };
        self.plan_view = None;
    }

    /// The top view at `view` (a view for a [`PLAN_H`]-pixel picture), made again only when the view moved.
    pub fn plan_at(&mut self, gpu: &Gpu, view: PlanView) -> Option<TexId> {
        if self.plan_view != Some(view) {
            let pic = match &self.layout {
                Some(l) => view_layout(l, view, PLAN_W, PLAN_H),
                None => rasterize_plan(&self.plan_tris, view, PLAN_W, PLAN_H),
            };
            self.plan = Some(self.ui.upload(gpu, pic.width, pic.height, &pic.rgba));
            self.plan_view = Some(view);
        }
        self.plan
    }

    /// The marker's art with the arrow stamped at `rad` (made again when the angle changed).
    pub fn marker_at(&mut self, gpu: &Gpu, rad: f64) -> MarkerArt {
        let m = &mut self.marker;
        if m.stamp.is_none_or(|(r, _, _)| (r - rad).abs() > 1e-3) {
            let s = stamp_image(&m.arrow, STAMP_PX, rad);
            m.stamp = Some((rad, self.ui.upload(gpu, s.image.width, s.image.height, &s.image.rgba), s.units));
        }
        let (_, stamp, units) = m.stamp.expect("just stamped");
        MarkerArt { disc: m.disc, stamp, units }
    }

    /// The trade window's action panel for `mode`.
    pub fn set_trade_mode(&mut self, mode: TradeMode) {
        self.trade.action = self.trade_actions.iter().find(|(m, _)| *m == mode).map(|(_, a)| *a);
    }

    /// The player's doll, composed again when the race, body or worn pieces changed.
    pub fn update_doll(&mut self, gpu: &Gpu, p: &Player) {
        let key = crate::doll::doll_key(p);
        if self.doll_shown.as_ref() == Some(&key) {
            return;
        }
        let read = |name: &str| read_arena2(&self.arena2, name).ok();
        match crate::doll::compose_player(&read, &self.palette, p) {
            Ok(d) => {
                self.doll = Some(self.ui.upload(gpu, d.image.width, d.image.height, &d.image.rgba));
                self.doll_layout = Some(d);
            }
            Err(e) => eprintln!("dfo-app: no paper doll ({e})"),
        }
        self.doll_shown = Some(key);
    }
}

/// Mesh 99900's triangles seen from above, in the scene's frame (dfMeshToModel: x east, z north).
fn arrow_tris(read: &dyn Fn(&str) -> Option<Vec<u8>>) -> Result<Vec<[(f64, f64); 3]>, String> {
    let bytes = read("ARCH3D.BSA").ok_or("no ARCH3D.BSA")?;
    let mut arch = Arch3dFile::new(&bytes).map_err(|e| e.0)?;
    let i = arch.record_index(ARROW_MESH).ok_or("no mesh 99900")?;
    let mesh = arch.mesh(i).map_err(|e| e.0)?;
    let m = dfo_scene::mesh::model_mesh(&mesh, |_, _| (1.0, 1.0));
    let at = |i: u32| (m.positions[i as usize * 3] as f64, m.positions[i as usize * 3 + 2] as f64);
    Ok(m.indices.chunks_exact(3).map(|t| [at(t[0]), at(t[1]), at(t[2])]).collect())
}

/// A file or folder in `dir`, matched without case.
fn find(dir: &Path, name: &str) -> Option<PathBuf> {
    std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(name))
        .map(|e| e.path())
}

pub(crate) fn icon_rgba(
    arena2: &Path,
    palette: &DfPalette,
    (archive, record, dye): crate::itemart::IconKey,
) -> Result<UiImage, String> {
    let name = tex_name(archive as u32);
    let bytes = read_arena2(arena2, &name)?;
    let t = TextureFile::load(&bytes, &name, Some(palette.clone())).map_err(|e| e.to_string())?;
    let bmp = dfo_ui::itemicon::icon_bitmap(&t, record as i32, dye).ok_or("no such record")?;
    Ok(dfo_ui::itemicon::icon_rgba(&bmp, palette))
}

/// The town map's picture in view `mode`, DFU's quarter colours.
fn town_layout(t: &TownMap, mode: ViewMode) -> UiImage {
    let cells = t.cells.iter().enumerate();
    let blocks: Vec<LayoutBlock> =
        cells.map(|(i, c)| LayoutBlock { x: i % t.width.max(1), y: i / t.width.max(1), auto_map: c }).collect();
    build_exterior_layout(t.width, t.height, &blocks, mode, CLASSIC_COLOURS)
}

/// The scene's floors and roofs seen from above: each triangle that is not a wall, placed by its mesh's model
/// matrix and shaded lighter the higher it stands over the eye's floor.
pub fn plan_tris(scene: &SceneData, eye_y: f32) -> Vec<PlanTri> {
    plan_tris_of(scene, eye_y, &|_| true)
}

/// [`plan_tris`] over the meshes `keep` names by index.
pub fn plan_tris_of(scene: &SceneData, eye_y: f32, keep: &dyn Fn(usize) -> bool) -> Vec<PlanTri> {
    let mut out = Vec::new();
    for (_, mesh) in scene.meshes.iter().enumerate().filter(|(i, _)| keep(*i)) {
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
    /// Each place's discovery key and MAPS.BSA's baked Discovered bit, by pixel.
    keys: HashMap<(i32, i32), (u32, bool)>,
    /// The character's discovered set (Player::discovered); None: every place shows.
    pub known: Option<std::collections::HashSet<u32>>,
    names: HashMap<i32, Places>,
    /// Each region's place by its map table row: its pixel.
    pixels: HashMap<(i32, usize), (i32, i32)>,
    pub player: Option<(i32, i32)>,
    /// The world's circles on the Bay's pages.
    pub marks: Vec<travelmap::MapMark>,
    /// pkg-worldhosts: the map places' host (mapPlacesHost.js tvPlaceSummary), whose answer names a place and says
    /// whether it is known.
    map_places: crate::map_places::MapPlaces,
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
        let mut keys = HashMap::new();
        for r in 0..maps.region_count() {
            let Ok(reg) = maps.region(r) else { continue };
            for (i, e) in reg.map_table.iter().enumerate() {
                let px = longitude_latitude_to_map_pixel(e.longitude as i32, e.latitude as i32);
                let name = reg.map_names[i].clone();
                // discovery.js discoveryKeyOf: a Bay id keeps its low 20 bits
                keys.insert(px, ((e.map_id as u32) & 0xfffff, e.discovered));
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
        let map_places = crate::map_places::MapPlaces::load(arena2);
        Ok(TravelWorld {
            politic,
            places,
            keys,
            known: None,
            names,
            pixels,
            player: None,
            marks: Vec::new(),
            map_places,
        })
    }

    /// The pixel of a region's place by its map table row: where a travel request goes.
    pub fn pixel_of(&self, region: i32, map_index: usize) -> Option<(i32, i32)> {
        self.pixels.get(&(region, map_index)).copied()
    }

    /// The name of a region's place by its map table row: the teleport popup's destination.
    pub fn name_of(&self, region: i32, map_index: usize) -> Option<String> {
        let px = self.pixel_of(region, map_index)?;
        self.names.get(&region)?.iter().find(|(_, p)| *p == px).map(|(n, _)| n.clone())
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
    /// travelMapWindow.js checkLocationDiscovered: the character's set (discovery.js hasDiscoveredLocationId) or the
    /// baked MapTable bit; with no set every place shows.
    // shortcut: the guild-hall ids (isHallMapId) are not told apart; they have no Bay map row today.
    fn place_at(&self, x: i32, y: i32) -> Option<travelmap::Place> {
        // pkg-winrows-ether2: past the Veil an isle's port or ruin is its own place, listed once known
        let Some(mut p) = self.places.get(&(x, y)).cloned() else {
            let s = self.map_places.summary_known(f64::from(x), f64::from(y), false, self.known.as_ref())?;
            let isle = matches!(s.of, dfo_ruleso::map_places::SummaryOf::Ether);
            return isle.then(|| travelmap::Place {
                map_index: s.location_index as usize,
                location_type: s.location_type.map_or(0, |t| t as u32),
                discovered: true,
                name: s.name,
            });
        };
        if let (Some(known), Some(&(key, baked))) = (&self.known, self.keys.get(&(x, y))) {
            p.discovered = baked || known.contains(&key);
        }
        // pkg-worldhosts: the place as tvPlaceSummary names it, and known only where it answers
        let s = self.map_places.summary_known(f64::from(x), f64::from(y), false, self.known.as_ref());
        match s {
            Some(s) => (p.name, p.discovered) = (s.name, true),
            None if dfo_ruleso::map_places::MapPlacesHost::bay_row(&self.map_places, f64::from(x), f64::from(y))
                .is_some() =>
            {
                p.discovered = false
            }
            None => {}
        }
        // pkg-worldhosts end
        Some(p)
    }
    fn player_pixel(&self) -> Option<(i32, i32)> {
        self.player
    }
    fn region_places(&self, region: i32) -> Vec<(String, (i32, i32))> {
        self.names.get(&region).cloned().unwrap_or_default()
    }
    fn marks(&self) -> Vec<travelmap::MapMark> {
        self.marks.clone()
    }
}

/// The world's circles as the Bay's pages draw them: BAY-OWN, a circle past the Bay has no classic page.
pub fn bay_marks(marks: &[dfo_intent::MapMark]) -> Vec<travelmap::MapMark> {
    let rgb = |k| match k {
        dfo_intent::MapMarkKind::Bounty => travelmap::BOUNTY_DOT_RGB,
        dfo_intent::MapMarkKind::Revenant => travelmap::REVENANT_DOT_RGB,
    };
    marks
        .iter()
        .filter(|m| m.r > 0.0 && dfo_terrain::in_bay(m.cx as i32, m.cy as i32))
        .map(|m| travelmap::MapMark { cx: m.cx, cy: m.cy, r: m.r, rgb: rgb(m.kind) })
        .collect()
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
        let unseen = plan_tris_of(&SceneData { meshes: vec![mesh.clone()], billboards: vec![] }, 1.7, &|_| false);
        assert!(unseen.is_empty(), "an unrevealed mesh draws nothing");
        let tris = plan_tris(&SceneData { meshes: vec![mesh], billboards: vec![] }, 1.7);
        assert_eq!(tris.len(), 2, "the wall is left out");
        assert_eq!(tris[0].xz[0], (10.0, 0.0), "placed by the model matrix");
    }
}

#[cfg(test)]
mod town_map {
    use super::*;
    use dfo_intent::Place;

    /// The town map's buildings lie where the town's roofs stand: the layout bytes are not mirrored.
    #[test]
    fn the_town_map_lies_under_the_roofs() {
        let Some(a) = dfo_assets::arena2_path() else { return };
        let place = Place::Exterior { px: i32::MAX, py: 0, region: "Daggerfall".into(), location: "Arkbridge".into() };
        let l = crate::places::load(&a, &place, false).unwrap();
        let t = l.town.clone().expect("a town's map");
        let ground = l.scene.meshes.iter().flat_map(|m| m.positions.chunks(3).map(|p| p[1])).fold(f32::MAX, f32::min);
        let roofs: Vec<PlanTri> = plan_tris(&l.scene, 0.0).into_iter().filter(|p| p.y > ground as f64 + 3.0).collect();
        let k = dfo_scene::build::RMB_SIDE / 64.0;
        let (w, h) = (t.width as f64 * 64.0, t.height as f64 * 64.0);
        let centre = (t.origin[0] as f64 + w * k / 2.0, t.origin[1] as f64 + h * k / 2.0);
        let plan = rasterize_plan(
            &roofs,
            PlanView { centre, scale: 1.0 / k, yaw_deg: 0.0, slice_y: f64::INFINITY },
            w as u32,
            h as u32,
        );
        let view = PlanView { centre: (0.0, 0.0), scale: 1.0, yaw_deg: 0.0, slice_y: f64::INFINITY };
        let map = view_layout(&town_layout(&t, ViewMode::Original), view, w as u32, h as u32);
        let (mut both, mut any) = (0, 0);
        for i in 0..(w * h) as usize {
            let (p, q) = (plan.rgba[i * 4 + 3] > 0, map.rgba[i * 4 + 3] > 0);
            both += (p && q) as i32;
            any += (p || q) as i32;
        }
        // 0.77 as laid; a block mirrored either way falls under 0.2
        assert!(both as f64 / any as f64 > 0.6, "{both} of {any}");
    }
}
