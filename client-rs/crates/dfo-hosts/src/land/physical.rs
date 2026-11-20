//! Physical items in the scene (src/scenes/physicalItemsLayer.js), the layer's own display duties: the pseudo-archive
//! its pictures go up under, the press box's least size, the picture's retries, and the pictures held per renderer,
//! counted across every host's layer so one host's teardown never frees another's. The proxies' law (sizes, scatter,
//! the fall, the rarity rim: src/systems/physicalItems.js) and the take through the pack are other homes'.

use std::collections::HashMap;

/// The pseudo-archive the pictures go up under.
pub const PI_ICON_ARCHIVE: u32 = 38161;
/// A proxy's key on the ray: the ground pool's one-item pile.
pub const PI_KEY_PREFIX: &str = "droppedLoot:pi";
/// The press box's least half-width and height (m).
pub const PI_BOX_MIN_HALF: f64 = 0.2;
pub const PI_BOX_MIN_H: f64 = 0.25;
/// The Morrowind picture's size, texels on its longer side.
pub const PI_MW_PX: u32 = 64;
/// A picture that did not come is asked again after 5 s, 10 s, 20 s, then not until a build moves.
pub const PI_RETRY_MS: f64 = 5000.0;
pub const PI_RETRY_MAX: u32 = 3;

/// The wait before a picture's next ask, after `tries` asks: None once PI_RETRY_MAX is spent.
pub fn retry_after(tries: u32) -> Option<f64> {
    (tries < PI_RETRY_MAX).then(|| PI_RETRY_MS * 2f64.powi(tries as i32))
}

/// A picture's record key: its source's key and its cut box.
pub fn picture_record(key: &str, x: u32, y: u32, w: u32, h: u32) -> String {
    format!("{key}@{x},{y},{w},{h}")
}

/// What the renderer must do with a picture when a proxy takes or lets it go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextureAct {
    None,
    Upload,
    Release,
}

/// The pictures held, by record: how many proxies stand in each (one renderer's count, across every layer).
#[derive(Debug, Default)]
pub struct TextureHolds(HashMap<String, u32>);

impl TextureHolds {
    /// `holdTexture`: one more proxy stands in `record`; upload where the renderer's cache lacks it (`cached` None:
    /// unknown, then the first hold uploads).
    pub fn hold(&mut self, record: &str, cached: Option<bool>) -> TextureAct {
        let n = self.0.entry(record.to_string()).or_insert(0);
        *n += 1;
        if cached == Some(false) || (cached.is_none() && *n == 1) {
            TextureAct::Upload
        } else {
            TextureAct::None
        }
    }
    /// `letTexture`: a proxy lets `record` go; the last one releases it.
    pub fn let_go(&mut self, record: &str) -> TextureAct {
        let Some(n) = self.0.get_mut(record) else { return TextureAct::None };
        if *n > 1 {
            *n -= 1;
            return TextureAct::None;
        }
        self.0.remove(record);
        TextureAct::Release
    }
    /// `heldTextureCount`.
    pub fn count(&self, record: &str) -> u32 {
        self.0.get(record).copied().unwrap_or(0)
    }
}
