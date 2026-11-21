//! Port of src/ui/packArt.js: a worn UI pack's picture on the GPU. Every classic art loader asks here before it
//! uploads its own decode of the ARENA2 file: the pack's PNG for that picture (dfo-ui `ui_pack`'s index), decoded top
//! row first and uploaded once per renderer. The caller keeps the classic width and height as the logical size.
//! A picture the pack does not carry, or one that does not load, answers `None` and the classic art stands: a missing
//! file must never cost a player a window.
// shortcut: the JS uploads pack art smooth (LINEAR); dfo-ui's UiRenderer has one nearest sampler, so a 3x pack picture
// at a non-integer scale aliases. Give UiRenderer a linear sampler per texture when a pack is worn in the app.

use std::collections::HashMap;
use std::path::PathBuf;

use dfo_ui::image::UiImage;
use dfo_ui::ui_pack::PackIndex;
use dfo_ui::TexId;

use crate::panels::decode_png_bytes;

/// One renderer's pack textures: the pack's folder, its index, and each path's upload (or `None`, kept, for one that
/// did not load). Keep one beside each `UiRenderer`, as the JS keeps one map a renderer.
pub struct PackArt {
    root: PathBuf,
    index: PackIndex,
    cache: HashMap<String, Option<TexId>>,
}

impl PackArt {
    pub fn new(root: PathBuf, index: PackIndex) -> PackArt {
        PackArt { root, index, cache: HashMap::new() }
    }

    /// `packTexture`: the texture for a pack path, uploaded once; `None` for no path or a file that did not load.
    pub fn texture(&mut self, path: Option<&str>, upload: &mut dyn FnMut(&UiImage) -> TexId) -> Option<TexId> {
        let path = path?;
        if let Some(t) = self.cache.get(path) {
            return *t;
        }
        let got = std::fs::read(self.root.join(path)).map_err(|e| e.to_string()).and_then(|b| decode_png_bytes(&b));
        let tex = match got {
            Ok(px) => Some(upload(&px)),
            Err(e) => {
                eprintln!("[ui pack] {path} did not load - the classic art stands: {e}");
                None
            }
        };
        self.cache.insert(path.to_string(), tex);
        tex
    }

    /// `packImgTexture`: the pack's picture for an IMG.
    pub fn img(&mut self, name: &str, upload: &mut dyn FnMut(&UiImage) -> TexId) -> Option<TexId> {
        let path = self.index.img_path(name).map(str::to_string);
        self.texture(path.as_deref(), upload)
    }

    /// `packCifRciTexture`: one CIF/RCI record's frame.
    pub fn cif_rci(
        &mut self,
        file: &str,
        record: u32,
        frame: u32,
        upload: &mut dyn FnMut(&UiImage) -> TexId,
    ) -> Option<TexId> {
        let path = self.index.cif_rci_path(file, record, frame).map(str::to_string);
        self.texture(path.as_deref(), upload)
    }

    /// `packColourTexture`: a save window colour texture.
    pub fn colour(&mut self, name: &str, upload: &mut dyn FnMut(&UiImage) -> TexId) -> Option<TexId> {
        let path = self.index.colour_path(name).map(str::to_string);
        self.texture(path.as_deref(), upload)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_ui::ui_pack::pack_index;

    fn png_2x1() -> Vec<u8> {
        let mut out = Vec::new();
        let mut e = png::Encoder::new(&mut out, 2, 1);
        e.set_color(png::ColorType::Rgba);
        e.set_depth(png::BitDepth::Eight);
        e.write_header().unwrap().write_image_data(&[255, 0, 0, 255, 0, 0, 255, 128]).unwrap();
        out
    }

    #[test]
    fn a_picture_uploads_once_and_a_missing_one_answers_none() {
        let dir = std::env::temp_dir().join(format!("dfo-pack-art-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("Img")).unwrap();
        std::fs::write(dir.join("Img/INVE00I0.IMG.png"), png_2x1()).unwrap();
        let files = ["Img/INVE00I0.IMG.png", "Img/GONE.IMG.png"];
        let mut art = PackArt::new(dir.clone(), pack_index(&files));
        let mut uploads = Vec::new();
        let mut up = |p: &UiImage| {
            uploads.push((p.width, p.height, p.rgba[7]));
            TexId(7)
        };
        assert_eq!(art.img("inve00i0.img", &mut up), Some(TexId(7)));
        assert_eq!(art.img("INVE00I0.IMG", &mut up), Some(TexId(7)), "kept: not uploaded again");
        assert_eq!(art.img("GONE.IMG", &mut up), None, "listed but missing: the classic art stands");
        assert_eq!(art.img("NOPE.IMG", &mut up), None, "not in the pack");
        assert_eq!(uploads, vec![(2, 1, 128)], "decoded top row first, its alpha kept");
        std::fs::remove_dir_all(&dir).ok();
    }
}
