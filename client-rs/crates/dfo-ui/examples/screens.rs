//! `cargo run -p dfo-ui --example screens -- <out-dir> <prefix>`: the classic screens with sample state, drawn
//! offscreen over dfo-render's empty frame and written as `<prefix>-<screen>.png`. Needs ARENA2
//! (`sh tools/fetch-data.sh`). The paper doll here is a sample composite (backdrop, clothed body, head), not the game's
//! doll compositor.
use dfo_assets::cifrci::CifRciFile;
use dfo_assets::fnt::FntFile;
use dfo_assets::img::ImgFile;
use dfo_assets::palette::DfPalette;
use dfo_assets::texture::TextureFile;
use dfo_render::{Camera, Gpu, Lighting, Renderer, OFFSCREEN_FORMAT};
use dfo_ui::charsheet::{CharSheet, CharSheetArt, CharSheetState, Rollout, SkillRow};
use dfo_ui::gpu::{offscreen_target, read_rgba, UiRenderer};
use dfo_ui::hud::Art;
use dfo_ui::image::{bitmap_rgba, load_cif_arts, load_img_art, UiImage};
use dfo_ui::inventory::{InventoryArt, InventoryState, InventoryWindow, ItemCell, Mode, Tab};
use dfo_ui::menu::{PauseState, PauseWindow, StartWindow, TitleScreen};
use dfo_ui::msgbox::MsgBoxArt;
use dfo_ui::talk::{ChoiceOption, ChoiceWindow, TalkWindow};
use dfo_ui::text::{build_font_atlas, Font};
use dfo_ui::{Quads, TexId};

const W: u32 = 960;
const H: u32 = 600;

struct Sheet {
    doll: TexId,
    rollout: bool,
}

impl CharSheetState for Sheet {
    fn name(&self) -> String {
        "Mara Selvane".into()
    }
    fn race(&self) -> String {
        "Breton".into()
    }
    fn class_name(&self) -> String {
        "Spellsword".into()
    }
    fn level(&self) -> i32 {
        7
    }
    fn gold(&self) -> i64 {
        1240
    }
    fn fatigue(&self) -> (i32, i32) {
        (88, 120)
    }
    fn health(&self) -> (i32, i32) {
        (41, 63)
    }
    fn encumbrance(&self) -> (i32, i32) {
        (38, 165)
    }
    fn stats(&self) -> [(i32, i32); 8] {
        [(55, 55), (62, 62), (48, 50), (57, 57), (50, 50), (60, 55), (45, 45), (52, 52)]
    }
    fn doll(&self) -> Option<TexId> {
        Some(self.doll)
    }
    fn skills(&self, page: usize) -> Vec<SkillRow> {
        let names: &[&str] = match page {
            1 => &["Long Blade", "Destruction", "Block"],
            2 => &["Alteration", "Restoration", "Dodging"],
            3 => &["Hand-to-Hand", "Etiquette", "Mercantile", "Medical", "Running", "Stealth"],
            _ => &[
                "Archery",
                "Axe",
                "Backstabbing",
                "Blunt Weapon",
                "Climbing",
                "Critical Strike",
                "Daedric",
                "Dragonish",
                "Giantish",
                "Harpy",
                "Impish",
                "Jumping",
                "Lockpicking",
                "Mysticism",
                "Nymph",
                "Orcish",
                "Pickpocket",
                "Short Blade",
                "Spriggan",
                "Streetwise",
                "Swimming",
                "Centaurian",
                "Thaumaturgy",
            ],
        };
        names
            .iter()
            .enumerate()
            .map(|(i, n)| SkillRow {
                name: n.to_string(),
                value: 20 + (i as i32 * 7) % 40,
                recently_increased: i == 1,
                mastered: i == 0,
            })
            .collect()
    }
    fn hand_to_hand(&self, page: usize) -> Option<String> {
        (page == 3).then(|| "Hand-to-Hand dmg: 1-3".to_string())
    }
    fn skill_footer(&self, _page: usize) -> Vec<(char, String)> {
        vec![('M', "Master Skills: off  (M)".into())]
    }
    fn rollout(&self) -> Option<Rollout> {
        self.rollout.then_some(Rollout {
            working: [56, 62, 50, 57, 50, 55, 45, 52],
            base: [55, 62, 50, 57, 50, 55, 45, 52],
            pool: 3,
            cursor: 0,
        })
    }
}

struct Bag {
    doll: TexId,
    icons: Vec<Art>,
    container: Art,
}

impl InventoryState for Bag {
    fn local_items(&self, _tab: Tab) -> Vec<ItemCell> {
        let tint = [[0.0, 0.25, 0.0, 0.5], [0.6, 0.5, 0.0, 0.5]];
        (0..6)
            .map(|i| ItemCell {
                icon: self.icons.get(i % self.icons.len()).copied(),
                background: if i < 2 { Some(tint[i]) } else { None },
                stack: if i == 3 { 12 } else { 1 },
            })
            .collect()
    }
    fn remote_items(&self) -> Vec<ItemCell> {
        vec![ItemCell { icon: self.icons.last().copied(), background: None, stack: 3 }]
    }
    fn using_wagon(&self) -> bool {
        false
    }
    fn doll(&self) -> Option<TexId> {
        Some(self.doll)
    }
    fn armor_labels(&self) -> Option<[i32; 7]> {
        Some([0, 2, 2, 5, 0, 1, 1])
    }
    fn accessory(&self, slot: usize) -> Option<Art> {
        (slot == 4).then(|| self.icons[0])
    }
    fn local_target(&self) -> (Option<Art>, String) {
        (Some(self.container), "38/165".into())
    }
    fn remote_target(&self) -> (Option<Art>, String) {
        (None, String::new())
    }
    fn info_rows(&self) -> Option<Vec<String>> {
        Some(vec!["Steel Longsword".into(), "Weight: 5 kg".into()])
    }
}

struct Opts;

impl PauseState for Opts {
    fn sound_volume(&self) -> f64 {
        0.7
    }
    fn music_volume(&self) -> f64 {
        0.4
    }
    fn quality_level(&self) -> i32 {
        3
    }
    fn large_hud(&self) -> bool {
        false
    }
    fn head_bobbing(&self) -> bool {
        true
    }
    fn version(&self) -> String {
        "DFO Online sample".into()
    }
}

/// A sample doll: the race backdrop's sub-rect, the clothed body and the first head, each at its offset less
/// paperDollOrigin (200, 8).
fn sample_doll(read: &dyn Fn(&str) -> Option<Vec<u8>>, pal: &DfPalette) -> Result<UiImage, String> {
    let (dw, dh) = (110usize, 184usize);
    let mut out = vec![0u8; dw * dh * 4];
    let mut blit = |pic: &UiImage, ox: i32, oy: i32| {
        for y in 0..pic.height as i32 {
            for x in 0..pic.width as i32 {
                let (tx, ty) = (x + ox, y + oy);
                let s = ((y as u32 * pic.width + x as u32) * 4) as usize;
                if tx < 0 || ty < 0 || tx >= dw as i32 || ty >= dh as i32 || pic.rgba[s + 3] == 0 {
                    continue;
                }
                let d = (ty as usize * dw + tx as usize) * 4;
                out[d..d + 4].copy_from_slice(&pic.rgba[s..s + 4]);
            }
        }
    };
    let img = |name: &str| -> Result<(UiImage, (i16, i16)), String> {
        let f =
            ImgFile::load(&read(name).ok_or(name.to_string())?, name, Some(pal.clone())).map_err(|e| e.to_string())?;
        Ok((bitmap_rgba(f.bitmap(0, 0).ok_or(name.to_string())?, &f.palette, Some(0)), f.image_offset()))
    };
    let (bg, _) = img("SCBG00I0.IMG")?;
    blit(&bg, -8, -7);
    let (body, (bx, by)) = img("BODY00I1.IMG")?;
    blit(&body, bx as i32 - 200, by as i32 - 8);
    let bytes = read("FACE00I0.CIF").ok_or("FACE00I0.CIF")?;
    let face = CifRciFile::load(&bytes, "FACE00I0.CIF", Some(pal.clone())).map_err(|e| e.to_string())?;
    let (fx, fy) = face.offset(0);
    let head = bitmap_rgba(&face.bitmap(0, 0).map_err(|e| e.to_string())?.unwrap_or_default(), &face.palette, Some(0));
    blit(&head, fx as i32 - 200, fy as i32 - 8);
    Ok(UiImage { width: dw as u32, height: dh as u32, rgba: out })
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let dir = args.next().ok_or("usage: screens <out-dir> <prefix>")?;
    let prefix = args.next().unwrap_or_else(|| "screens".into());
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
    let doll_pic = sample_doll(&read, &pal)?;
    let doll = up(&doll_pic);
    let mut icons = Vec::new();
    for (archive, record) in [(234, 12), (234, 5), (234, 21), (245, 3), (216, 4), (210, 6)] {
        let name = format!("TEXTURE.{archive}");
        let bytes = read(&name).ok_or(name.clone())?;
        let t = TextureFile::load(&bytes, &name, Some(pal.clone()))?;
        let bmp = t.bitmap(record, 0)?.unwrap_or_default();
        let pic = bitmap_rgba(&bmp, &pal, Some(0));
        icons.push(Art { tex: up(&pic), w: pic.width as f64, h: pic.height as f64 });
    }
    let containers = load_cif_arts(&read, &pal, "INVE16I0.CIF", &mut up)?;

    let title = TitleScreen { art: Some(img("TITL00I0.IMG", &mut up)?) };
    let start = StartWindow { art: Some(img("PICK03I0.IMG", &mut up)?) };
    let mut pause = PauseWindow::new(img("OPTN00I0.IMG", &mut up)?);
    let sheet_art = CharSheetArt { sheet: img("INFO00I0.IMG", &mut up)?, spinner: Some(img("CHAR02I1.IMG", &mut up)?) };
    let inv_art = InventoryArt {
        base: img("INVE00I0.IMG", &mut up)?,
        selected: img("INVE01I0.IMG", &mut up)?,
        info: Some(img("ITEM00I0.IMG", &mut up)?),
        arrows: Some((img("INVE06I0.IMG", &mut up)?, img("INVE07I0.IMG", &mut up)?)),
        font4: f4,
    };
    let (w, h) = (W as f64, H as f64);
    let s = 3.0;
    let mut shots: Vec<(&str, Quads)> = Vec::new();
    let mut q = Quads::new();
    title.draw(&mut q, w, h);
    shots.push(("title", q));
    let mut q = Quads::new();
    start.draw(&mut q, w, h);
    shots.push(("menu", q));
    let mut q = Quads::new();
    pause.draw(&mut q, &Opts, w, h, &f3, Some(&boxes));
    shots.push(("pause", q));
    pause.click(&Opts, 85.0 + 110.0, 45.0, || vec!["Are you sure you want to quit?".into()]);
    let mut q = Quads::new();
    pause.draw(&mut q, &Opts, w, h, &f3, Some(&boxes));
    shots.push(("pause-quit", q));
    let mut sheet = CharSheet::default();
    let mut q = Quads::new();
    sheet.draw(&mut q, &sheet_art, &Sheet { doll, rollout: true }, w, h, &f3);
    shots.push(("charsheet", q));
    sheet.page = 4;
    let mut q = Quads::new();
    sheet.draw(&mut q, &sheet_art, &Sheet { doll, rollout: false }, w, h, &f3);
    shots.push(("charsheet-skills", q));
    let mut inv = InventoryWindow { tab: Tab::Weapons, mode: Mode::Info, ..Default::default() };
    let bag = Bag { doll, icons, container: containers[9] };
    let mut q = Quads::new();
    inv.draw(&mut q, &inv_art, &bag, w, h, &f3);
    shots.push(("inventory", q));
    let mut q = Quads::new();
    TalkWindow { text: "Greetings, traveller. The roads past Daggerfall are dangerous at night, and the guards say a band of brigands waits by the old bridge.".into() }.draw(&mut q, &f3, w, h, s);
    shots.push(("talk", q));
    // the classic talk screen as conformance/shots/uia/talk-classic.js mounts it
    {
        use dfo_ui::native_talk::{draw_talk, Category, Entry, TalkArt, TalkView, TALK_BASE_IMG};
        use dfo_ui::native_talk::{TALK_CATEGORIES_IMG, TALK_HIGHLIGHT_IMG};
        let art = TalkArt {
            base: img(TALK_BASE_IMG, &mut up)?,
            categories: Some(img(TALK_CATEGORIES_IMG, &mut up)?),
            highlighted: Some(img(TALK_HIGHLIGHT_IMG, &mut up)?),
            portrait: None,
        };
        let entry = |t: &str, question| Entry { text: t.into(), question };
        let mut v = TalkView {
            npc_name: "Lady Brisienna".into(),
            question: "Where is the Daggerfall Fighters Guild hall?".into(),
            tone: 1,
            category: Category::People,
            topics: [
                "Castle Daggerfall",
                "The Daggerfall Fighters Guild hall by the docks",
                "Lord Castellian",
                "Mynisera",
            ]
            .map(String::from)
            .to_vec(),
            selected: Some(1),
            conversation: vec![
                entry("Greetings, stranger. What brings you to Daggerfall on this cold morning?", false),
                entry("Where is Castle Daggerfall?", true),
                entry("Castle Daggerfall is in the north of the city, beyond the great gate.", false),
            ],
            conversation_selected: Some(2),
            copied: vec![0],
            ..TalkView::default()
        };
        let mut q = Quads::new();
        draw_talk(&mut q, &f3, &art, &mut v, w, h);
        shots.push(("talk-classic", q));
    }
    let opt = |c: &str, l: &str| ChoiceOption { code: c.into(), label: l.into() };
    let mut q = Quads::new();
    ChoiceWindow::new(
        vec!["You are charged with Assault.".into(), "How do you plead?".into()],
        vec![opt("KeyG", "G - guilty"), opt("KeyN", "N - not guilty")],
    )
    .draw(&mut q, &f3, w, h, s, Some(&boxes));
    shots.push(("choice", q));
    let mut q = Quads::new();
    ChoiceWindow::new(vec!["The shop is closed.".into(), "Come back in the morning.".into()], vec![]).draw(
        &mut q,
        &f3,
        w,
        h,
        s,
        Some(&boxes),
    );
    shots.push(("notice", q));

    let mut renderer = Renderer::new(&gpu, OFFSCREEN_FORMAT);
    for (name, quads) in shots {
        let target = offscreen_target(&gpu, W, H);
        let view = target.create_view(&Default::default());
        renderer.render(&gpu, &view, W, H, &Camera::new(w as f32 / h as f32), &Lighting::default());
        ui.draw(&gpu, &view, W, H, &quads, None);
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
