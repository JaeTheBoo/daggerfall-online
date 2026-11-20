//! `cargo run -p dfo-ui --example ui3 -- <out-dir> <prefix>`: the round-three screens with sample state, drawn
//! offscreen and written as `<prefix>-<screen>.png`: the paper doll in gear, the spellbook's icons, the automap's
//! player marker, the controls window, the shop popups, the trade window, and the page-kit screens (settings, guild,
//! vendor, level-up) with the quest tracker and notices. Needs ARENA2 (`sh tools/fetch-data.sh`).
use dfo_assets::cifrci::CifRciFile;
use dfo_assets::fnt::FntFile;
use dfo_assets::img::ImgFile;
use dfo_assets::palette::DfPalette;
use dfo_assets::texture::TextureFile;
use dfo_render::{Gpu, OFFSCREEN_FORMAT};
use dfo_ui::automap::{draw_window_marked, AutomapArt, Marked, PlanView};
use dfo_ui::automapcam::{disc_image, marker_rad, stamp_image, MarkerArt, STAMP_PX};
use dfo_ui::controls::{ControlsState, ControlsWindow, KeyTint};
use dfo_ui::gpu::{offscreen_target, read_rgba, UiRenderer};
use dfo_ui::guild::{GuildState, GuildWindow, LogoView, RanksView, ShopView, Ware};
use dfo_ui::hud::Art;
use dfo_ui::image::{bitmap_rgba, load_cif_arts, load_img_art, UiImage};
use dfo_ui::inventory::{InventoryArt, ItemCell, Tab};
use dfo_ui::levelup::{AttrRow, LevelUpState, LevelUpWindow};
use dfo_ui::msgbox::MsgBoxArt;
use dfo_ui::native::{draw_backdrop, native_metrics, BLACK};
use dfo_ui::paperdoll::{compose, doll_plan, item_layer, Body, ItemGroup, Layer, WornPiece};
use dfo_ui::quest::{draw_quest_tracker, Notices, TrackerFrame};
use dfo_ui::settings::{SettingsState, SettingsWindow, Widget};
use dfo_ui::shops::{GuildPopupState, GuildServiceWindow, MerchantRepairWindow, MerchantServiceWindow, ShopRows};
use dfo_ui::spellbook::{SpellIcons, SpellRow, Spellbook, ICON_SHEET, MASK_SHEET};
use dfo_ui::text::{build_font_atlas, Font};
use dfo_ui::trade::{TradeArt, TradeMode, TradeState, TradeWindow};
use dfo_ui::vendor::{Trader, VendorLine, VendorState, VendorTab, VendorWindow};
use dfo_ui::{Quads, TexId};

const W: u32 = 960;
const H: u32 = 600;

struct Keys;
impl ControlsState for Keys {
    fn label(&self, action: &str) -> String {
        match action {
            "MoveForwards" => "W".into(),
            "MoveBackwards" => "S".into(),
            "MoveLeft" => "A".into(),
            "MoveRight" => "D".into(),
            "Jump" => "Space".into(),
            _ => action.chars().next().map(String::from).unwrap_or_default(),
        }
    }
    fn tint(&self, action: &str) -> KeyTint {
        if action == "Jump" {
            KeyTint::Internal
        } else {
            KeyTint::Plain
        }
    }
    fn is_bound(&self, _action: &str) -> bool {
        true
    }
    fn using_primary(&self) -> bool {
        true
    }
    fn dupes_ok(&self) -> bool {
        false
    }
    fn internal_dupes(&self) -> bool {
        true
    }
    fn remove_rows(&self, _action: &str) -> Vec<String> {
        vec![]
    }
}

struct Hall;
impl GuildPopupState for Hall {
    fn member(&self) -> bool {
        true
    }
    fn service_label(&self) -> String {
        "Training".into()
    }
    fn service_key(&self) -> Option<char> {
        Some('T')
    }
    fn reforge(&self) -> bool {
        true
    }
    fn lift(&self) -> bool {
        false
    }
    fn heal_curse(&self) -> bool {
        true
    }
}

struct Shelf {
    icons: Vec<Art>,
}
impl TradeState for Shelf {
    fn mode(&self) -> TradeMode {
        TradeMode::Buy
    }
    fn local_items(&self, _tab: Tab) -> Vec<ItemCell> {
        self.icons.iter().take(3).map(|a| ItemCell { icon: Some(*a), background: None, stack: 1 }).collect()
    }
    fn remote_items(&self) -> Vec<ItemCell> {
        self.icons.iter().map(|a| ItemCell { icon: Some(*a), background: None, stack: 1 }).collect()
    }
    fn cost(&self) -> i64 {
        345
    }
    fn gold(&self) -> i64 {
        1240
    }
    fn local_target(&self) -> (Option<Art>, String) {
        (None, "38/165".into())
    }
    fn remote_target(&self) -> (Option<Art>, String) {
        (None, String::new())
    }
}

struct Store;
impl SettingsState for Store {
    fn label(&self, item: &str) -> String {
        item.rsplit(['/', ':']).next().unwrap_or(item).into()
    }
    fn widget(&self, item: &str) -> Widget {
        match item {
            "Video/VSync" => Widget::Switch(true),
            "Video/FieldOfView" => Widget::Step("65".into()),
            i if i.starts_with("preset:") => Widget::Open("Pick".into()),
            i if i.starts_with("feat:") => Widget::Step("100%".into()),
            _ => Widget::Step("On".into()),
        }
    }
    fn help(&self, _item: &str) -> String {
        "How wide the view is, in degrees.".into()
    }
}

struct Book;
impl GuildState for Book {
    fn guild_name(&self) -> String {
        "The Iron Oath".into()
    }
    fn shop(&self) -> Result<ShopView, String> {
        let ware = |name: &str, price: &str, held: bool, why: Option<&str>| Ware {
            key: name.into(),
            name: name.into(),
            for_hall: !held,
            state: if held { "Owned".into() } else { "The hall has 0".into() },
            price: price.into(),
            held,
            why: why.map(String::from),
        };
        Ok(ShopView {
            open: true,
            marks: 120,
            guild_marks: 900,
            wares: vec![
                ware("Banner of the Oath", "300 marks", false, None),
                ware("Oak Table", "80 marks", false, Some("Your rank may not buy hall furniture.")),
                ware("Guild Tabard", "40 marks", true, None),
            ],
        })
    }
    fn ranks(&self) -> RanksView {
        RanksView::default()
    }
    fn requests(&self) -> (Vec<String>, bool) {
        (vec![], false)
    }
    fn logo(&self) -> LogoView {
        LogoView::default()
    }
    fn foot(&self) -> String {
        "You bought a Guild Tabard.".into()
    }
}

struct Market;
impl VendorState for Market {
    fn traders(&self) -> Result<Vec<Trader>, String> {
        let p = |n: &str, m: &str| VendorLine { name: n.into(), meta: m.into() };
        Ok(vec![Trader {
            town: "Daggerfall".into(),
            pieces: vec![
                p("Dwarven Longsword", "whole - 900 gold - 3d left"),
                p("Silver Ring", "whole - 140 gold - 5h left"),
            ],
        }])
    }
    fn sold(&self) -> Vec<VendorLine> {
        vec![VendorLine { name: "Elven Dagger".into(), meta: "you got 380 gold - 2h ago".into() }]
    }
    fn takings(&self) -> (String, bool) {
        ("Takings waiting: 380 gold".into(), true)
    }
    fn search(&self) -> (String, String, Vec<(VendorLine, bool)>) {
        (String::new(), String::new(), vec![])
    }
    fn waypoint(&self) -> Option<String> {
        None
    }
}

struct Roll;
impl LevelUpState for Roll {
    fn crown(&self) -> String {
        "You have risen to level 8".into()
    }
    fn rows(&self) -> Vec<AttrRow> {
        let names = ["Strength", "Intelligence", "Willpower", "Agility", "Endurance", "Personality", "Speed", "Luck"];
        names
            .iter()
            .enumerate()
            .map(|(i, n)| AttrRow {
                label: n.to_string(),
                value: 50 + i as i32,
                live: if i == 1 { 60 } else { 50 + i as i32 },
                delta: if i == 0 { 2 } else { 0 },
                can_raise: true,
                can_lower: i == 0,
                capped: false,
            })
            .collect()
    }
    fn pool(&self) -> i32 {
        3
    }
    fn all_maxed(&self) -> bool {
        false
    }
    fn vitals(&self) -> Vec<(String, String)> {
        vec![("Health".into(), "+9".into()), ("Magicka".into(), "+4".into())]
    }
    fn ribbon(&self) -> Vec<String> {
        vec!["Long Blade 42 -> 43".into(), "Block 30 -> 31".into()]
    }
}

fn load_texture<'a>((bytes, name): &'a (Vec<u8>, String), pal: &DfPalette) -> Result<TextureFile<'a>, String> {
    TextureFile::load(bytes, name, Some(pal.clone())).map_err(|e| e.to_string())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let dir = args.next().ok_or("usage: ui3 <out-dir> <prefix>")?;
    let prefix = args.next().unwrap_or_else(|| "ui3".into());
    let arena2 = dfo_assets::arena2_path().ok_or("no ARENA2 (sh tools/fetch-data.sh, or set ARENA2_PATH)")?;
    let read = move |name: &str| -> Option<Vec<u8>> {
        let hit = std::fs::read_dir(&arena2)
            .ok()?
            .flatten()
            .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(name))?;
        std::fs::read(hit.path()).ok()
    };
    let gpu = Gpu::headless()?;
    let mut ui = UiRenderer::new(&gpu, OFFSCREEN_FORMAT);
    let mut up = |p: &UiImage| ui.upload(&gpu, p.width, p.height, &p.rgba);
    let pal = DfPalette::from_file(&read("ART_PAL.COL").ok_or("no ART_PAL.COL")?, "ART_PAL.COL")?;
    let font = |name: &str, up: &mut dyn FnMut(&UiImage) -> TexId| -> Result<Font, String> {
        let fnt = FntFile::load(&read(name).ok_or(name.to_string())?).map_err(|e| e.to_string())?;
        let (w, h, rgba) = build_font_atlas(&fnt);
        Ok(Font { tex: up(&UiImage { width: w, height: h, rgba }), fnt })
    };
    let f3 = font("FONT0003.FNT", &mut up)?;
    let f4 = font("FONT0004.FNT", &mut up)?;
    let img = |name: &str, up: &mut dyn FnMut(&UiImage) -> TexId| load_img_art(&read, &pal, name, up);
    let boxes = MsgBoxArt {
        slices: load_cif_arts(&read, &pal, "SPOP.RCI", &mut up)?,
        buttons: load_cif_arts(&read, &pal, "BUTTONS.RCI", &mut up)?,
    };
    let tex_bytes = |archive: i32| -> Result<(Vec<u8>, String), String> {
        let name = format!("TEXTURE.{archive:03}");
        Ok((read(&name).ok_or(name.clone())?, name))
    };
    let mut icons = Vec::new();
    for (archive, record) in [(234, 12), (234, 5), (234, 21), (245, 3), (216, 4), (210, 6)] {
        let bytes = tex_bytes(archive)?;
        let bmp = load_texture(&bytes, &pal)?.bitmap(record, 0)?.unwrap_or_default();
        let pic = bitmap_rgba(&bmp, &pal, Some(0));
        icons.push(Art { tex: up(&pic), w: pic.width as f64, h: pic.height as f64 });
    }
    let (w, h) = (W as f64, H as f64);
    let m = native_metrics(w, h);
    let mut shots: Vec<(&str, Quads)> = Vec::new();

    // the paper doll in gear: a Breton man in an iron cuirass, greaves, a cloak, a longsword and a kite shield
    let piece = |group, template_index, archive, record, variants, draw_order, material, slot| WornPiece {
        group,
        template_index,
        template_archive: archive,
        template_record: record,
        variants,
        draw_order,
        material,
        variant: 0,
        dye: None,
        equip_slot: slot,
        either_hand: false,
        artifact_record: None,
        no_layer: false,
    };
    let worn = vec![
        piece(ItemGroup::Armor, 102, 245, 3, 5, 50, 0x200, 18),
        piece(ItemGroup::Armor, 104, 245, 10, 7, 30, 0x200, 23),
        piece(ItemGroup::MensClothing, 154, 239, 21, 6, 90, 0, 14),
        piece(ItemGroup::Weapons, 120, 234, 12, 0, 100, 3, 19),
        piece(ItemGroup::Armor, 111, 245, 35, 0, 110, 0x200, 21),
    ];
    let plan = doll_plan(&worn, false, 2);
    let mut layers = Vec::new();
    for (slot, image) in &plan.items {
        if let Some(l) = item_layer(&load_texture(&tex_bytes(image.archive)?, &pal)?, *slot, image) {
            layers.push(l);
        }
    }
    let cloak = match &plan.cloak {
        Some((slot, image)) => item_layer(&load_texture(&tex_bytes(image.archive)?, &pal)?, *slot, image),
        None => None,
    };
    let layer = |name: &str| -> Result<Layer, String> {
        let f =
            ImgFile::load(&read(name).ok_or(name.to_string())?, name, Some(pal.clone())).map_err(|e| e.to_string())?;
        let (x, y) = f.image_offset();
        Ok(Layer { bmp: f.bitmap(0, 0).cloned().unwrap_or_default(), off: (x as i32, y as i32), dye: None, slot: None })
    };
    let bg = ImgFile::load(&read("SCBG00I0.IMG").ok_or("SCBG")?, "SCBG00I0.IMG", Some(pal.clone()))?;
    let (nude, clothed) = (layer("BODY00I0.IMG")?, layer("BODY00I1.IMG")?);
    let face_bytes = read("FACE00I0.CIF").ok_or("FACE00I0.CIF")?;
    let face = CifRciFile::load(&face_bytes, "FACE00I0.CIF", Some(pal.clone()))?;
    let (fx, fy) = face.offset(0);
    let head =
        Layer { bmp: face.bitmap(0, 0)?.unwrap_or_default(), off: (fx as i32, fy as i32), dye: None, slot: None };
    let body = Body { background: bg.bitmap(0, 0), nude: &nude, clothed: &clothed, head: &head };
    let doll = compose(&pal, &body, cloak.as_ref(), &layers, plan.chest_covered, plan.legs_covered, false);
    let dt = up(&doll.image);
    let mut q = Quads::new();
    draw_backdrop(&mut q, w, h, BLACK);
    dfo_ui::native::draw_img(&mut q, Art { tex: dt, w: 110.0, h: 184.0 }, m, 105.0, 8.0);
    shots.push(("doll-gear", q));

    // the spellbook with the selected spell's icons
    let fx2 = |a: &str, b: &str| (a.to_string(), b.to_string());
    let rows: Vec<SpellRow> = [("Fireball", 18), ("Heal", 9), ("Shock", 12)]
        .iter()
        .map(|(n, c)| SpellRow {
            name: n.to_string(),
            cost: *c,
            dim: false,
            effects: [fx2("Damage", "Health"), Default::default(), Default::default()],
            undeletable: None,
        })
        .collect();
    let sheet = img(ICON_SHEET, &mut up)?;
    let mask = img(MASK_SHEET, &mut up)?;
    let mut book = Spellbook::new(false, &rows);
    let mut q = Quads::new();
    draw_backdrop(&mut q, w, h, BLACK);
    let spbk = img("SPBK00I0.IMG", &mut up)?;
    let icons3 = SpellIcons::from_sheets(Some(sheet), Some(mask), 12, 3, 0);
    book.draw(&mut q, &rows, Some(spbk), icons3, (25, 40), &f3, Some(&boxes), m);
    shots.push(("spellbook-icons", q));

    // the automap's player marker on an empty plan (a wedge stands in for the arrow mesh)
    let view = PlanView { centre: (0.0, 0.0), scale: 1.5, yaw_deg: 30.0, slice_y: 0.0 };
    let yaw = 0.6;
    let wedge = [[(0.0, 1.0), (-0.6, -0.8), (0.0, -0.4)], [(0.0, 1.0), (0.0, -0.4), (0.6, -0.8)]];
    let stamp = stamp_image(&wedge, STAMP_PX, marker_rad(yaw, &view));
    let art = MarkerArt { disc: up(&disc_image(64)), stamp: up(&stamp.image), units: stamp.units * 10.0 };
    let amap = AutomapArt {
        background: img("AMAP00I0.IMG", &mut up)?,
        compass: img("COMPASS.IMG", &mut up)?,
        compass_box: img("COMPBOX.IMG", &mut up)?,
    };
    let mut q = Quads::new();
    draw_backdrop(&mut q, w, h, BLACK);
    let marked = Marked { view, at: (0.0, 0.0), yaw, art };
    draw_window_marked(&mut q, &amap, m, Some([0.2, 0.2, 0.2, 1.0]), None, None, 30.0, "", &f3, Some(marked));
    shots.push(("automap-marker", q));

    // the controls window
    let mut controls = ControlsWindow::new(img("CNFG00I0.IMG", &mut up)?, Some(img("CNFG00I1.IMG", &mut up)?));
    let mut q = Quads::new();
    controls.draw(&mut q, &Keys, w, h, &f3, Some(&boxes));
    shots.push(("controls", q));

    // the shop popups
    let rows = ShopRows { portal: Some("Portal Stone".into()), wardrobe: Some("Wardrobe".into()) };
    let merchant = MerchantServiceWindow { art: Some(img("GNRC01I0.IMG", &mut up)?), label: "Sell".into(), rows };
    let mut q = Quads::new();
    merchant.draw(&mut q, w, h, &f3);
    shots.push(("merchant", q));
    let repair = MerchantRepairWindow { art: img("REPR01I0.IMG", &mut up)?, rows: ShopRows::default() };
    let mut q = Quads::new();
    repair.draw(&mut q, w, h, &f3);
    shots.push(("repair", q));
    let mut guild_popup = GuildServiceWindow {
        art: img("GILD00I0.IMG", &mut up)?,
        member_art: img("GILD01I0.IMG", &mut up)?,
        boxes: Default::default(),
    };
    let mut q = Quads::new();
    guild_popup.draw(&mut q, &Hall, w, h, &f3, Some(&boxes));
    shots.push(("guild-popup", q));

    // the trade window, buying
    let tart = TradeArt {
        inventory: InventoryArt {
            base: img("INVE00I0.IMG", &mut up)?,
            selected: img("INVE01I0.IMG", &mut up)?,
            info: Some(img("ITEM00I0.IMG", &mut up)?),
            arrows: Some((img("INVE06I0.IMG", &mut up)?, img("INVE07I0.IMG", &mut up)?)),
            font4: f4,
        },
        cost: img("SHOP00I0.IMG", &mut up)?,
        action: Some(img(TradeMode::Buy.action_art(), &mut up)?),
    };
    let mut trade = TradeWindow::new(TradeMode::Buy);
    let mut q = Quads::new();
    trade.draw(&mut q, &tart, &Shelf { icons }, w, h, &f3, Some(&boxes));
    shots.push(("trade", q));

    // the page-kit screens
    let mut settings = SettingsWindow::default();
    settings.selected = Some("Video/FieldOfView");
    let mut q = Quads::new();
    settings.draw(&mut q, &Store, w, h, &f3);
    shots.push(("settings", q));
    let mut guild = GuildWindow::default();
    let mut q = Quads::new();
    guild.draw(&mut q, &Book, w, h, &f3);
    shots.push(("guild", q));
    let mut vendor = VendorWindow::default();
    vendor.tab = VendorTab::Mine;
    let mut q = Quads::new();
    vendor.draw(&mut q, &Market, w, h, &f3);
    shots.push(("vendor", q));
    let mut level = LevelUpWindow::default();
    let mut q = Quads::new();
    level.draw(&mut q, &Roll, w, h, &f3);
    shots.push(("levelup", q));

    // the quest tracker and the herald's notices on an empty HUD
    let frame = TrackerFrame {
        title: "The Rusty Relic".into(),
        main: true,
        pinned: true,
        opening: "Meet Lady Brisienna at the Rusty Relic.".into(),
        where_: "Daggerfall, Daggerfall".into(),
        note: String::new(),
        time: "Main Quest - 2 days left".into(),
        urgent: false,
    };
    let mut herald = Notices::herald();
    herald.push(1, vec!["New quest".into(), "Rats in Privateer's Hold".into()]);
    herald.push(2, vec!["Quest done".into(), "The Rusty Relic".into()]);
    let mut q = Quads::new();
    let bottom = draw_quest_tracker(&mut q, Some(&frame), w, h, &f3).unwrap_or(2.0);
    herald.draw(&mut q, m, &f3, bottom + 30.0);
    shots.push(("quest", q));

    for (name, quads) in shots {
        let target = offscreen_target(&gpu, W, H);
        let view = target.create_view(&Default::default());
        ui.draw(&gpu, &view, W, H, &quads, Some(dfo_render::wgpu::Color::BLACK));
        let rgba = read_rgba(&gpu, &target);
        let path = format!("{dir}/{prefix}-{name}.png");
        let mut enc = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(&path)?), W, H);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header()?.write_image_data(&rgba)?;
        println!("wrote {path} ({} quads)", quads.len());
    }
    Ok(())
}
