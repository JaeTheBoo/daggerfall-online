//! The guild shop and a guild's own logo (`src/net/guild/guildShopLaw.js`, `src/net/guild/guildLogoLaw.js`): what the shop sells,
//! who pays, what each costs, and the logo's shape and address. The account service sells and reviews; the client
//! shows the window and checks a file before it sends it.

use dfo_sheet::js::{is_safe_integer, to_int32};

/// Who pays for a ware: the buyer's own silver, or the guild's silver treasury.
pub const GUILD_SHOP_PAYERS: [&str; 2] = ["account", "guild"];
/// The shop's sections, in the window's order.
pub const GUILD_SHOP_KINDS: [&str; 4] = ["armory", "icon", "sails", "furniture"];

/// One ware. An account ware has a `bit` on `players.guild_wares`; a guild ware a `max` and the `model` it sets down.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuildWare {
    pub key: &'static str,
    pub kind: &'static str,
    pub payer: &'static str,
    /// Silver.
    pub price: i64,
    pub bit: Option<i32>,
    pub max: Option<i64>,
    pub model: Option<i64>,
}

const fn account(key: &'static str, kind: &'static str, price: i64, bit: i32) -> GuildWare {
    GuildWare { key, kind, payer: "account", price, bit: Some(bit), max: None, model: None }
}
const fn guild(key: &'static str, price: i64, max: i64, model: i64) -> GuildWare {
    GuildWare { key, kind: "furniture", payer: "guild", price, bit: None, max: Some(max), model: Some(model) }
}

/// Every ware, in the window's order.
pub const GUILD_SHOP_WARES: [GuildWare; 10] = [
    account("insigniaarmlet", "armory", 1_500, 1),
    account("guildcrest", "icon", 600, 2),
    account("guildsails", "sails", 1_200, 4),
    guild("banker", 6_000, 2, 864300),
    guild("standard", 1_500, 6, 864301),
    guild("crestplaque", 800, 8, 864302),
    guild("throne", 4_000, 1, 864303),
    guild("wartable", 3_000, 2, 864304),
    guild("weaponrack", 1_200, 6, 864305),
    guild("brazier", 900, 8, 864306),
];

/// What a new name costs, and a logo's review, in silver from the guild's treasury.
pub const GUILD_RENAME_SILVER: i64 = 2_500;
pub const GUILD_LOGO_FEE: i64 = 2_500;

/// `GUILD_SHOP_KEYS`.
pub fn guild_shop_keys() -> Vec<&'static str> {
    GUILD_SHOP_WARES.iter().map(|w| w.key).collect()
}

/// `GUILD_FURNITURE_MODELS`.
pub fn guild_furniture_models() -> Vec<i64> {
    GUILD_SHOP_WARES.iter().filter_map(|w| w.model).collect()
}

/// `guildWareOf(key)`.
pub fn guild_ware_of(key: &str) -> Option<&'static GuildWare> {
    GUILD_SHOP_WARES.iter().find(|w| w.key == key)
}

/// `guildWaresHeld(bits)`: the account wares a `players.guild_wares` value holds (`None` for a non-number).
pub fn guild_wares_held(bits: Option<f64>) -> Vec<&'static str> {
    let b = bits.filter(|&b| is_safe_integer(b)).map_or(0, to_int32);
    GUILD_SHOP_WARES
        .iter()
        .filter(|w| w.payer == "account" && w.bit.is_some_and(|bit| b & bit != 0))
        .map(|w| w.key)
        .collect()
}

/// `guildWareOfModel(model)`: the guild ware a placed model is.
pub fn guild_ware_of_model(model: Option<f64>) -> Option<&'static GuildWare> {
    let m = model?;
    GUILD_SHOP_WARES.iter().find(|w| w.model.is_some_and(|x| x as f64 == m))
}

/// `guildWareRoom(w, owned)`: whether a guild that owns `owned` of a ware may buy one more.
pub fn guild_ware_room(w: &GuildWare, owned: f64) -> bool {
    w.payer == "guild" && is_safe_integer(owned) && owned >= 0.0 && w.max.is_some_and(|m| owned < m as f64)
}

/// A logo's side bounds, its usual side, and its most bytes.
pub const GUILD_LOGO_SIDE_MIN: f64 = 64.0;
pub const GUILD_LOGO_SIDE_MAX: f64 = 256.0;
pub const GUILD_LOGO_SIDE: f64 = 128.0;
pub const GUILD_LOGO_MAX_BYTES: f64 = 48.0 * 1024.0;
/// The request's most bytes: the picture in base64 and the rest of the body.
pub const GUILD_LOGO_BODY_MAX: i64 = 66_560;
/// The least time between two logos a guild sends, seconds.
pub const GUILD_LOGO_GAP_S: i64 = 15 * 60;
/// Where the service serves a logo.
pub const GUILD_LOGO_PATH: &str = "/v1/guilds/logo/";

fn logo_id_ok(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// `guildLogoUrl(base, id)`: a logo's address under the service's origin, or `None` for no logo.
pub fn guild_logo_url(base: Option<&str>, id: Option<&str>) -> Option<String> {
    let id = id.filter(|i| logo_id_ok(i))?;
    let base = base.unwrap_or("");
    let base = base.strip_suffix('/').unwrap_or(base);
    Some(format!("{base}{GUILD_LOGO_PATH}{id}"))
}

/// `guildLogoPathOf(path)`: the logo id a path names.
pub fn guild_logo_path_of(path: &str) -> Option<&str> {
    path.strip_prefix(GUILD_LOGO_PATH).filter(|id| logo_id_ok(id))
}

/// The image sniffer's answer for a picture (`poiImageMetaOf`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LogoMeta {
    /// The sniffer could not read it.
    pub error: bool,
    pub format: String,
    pub w: f64,
    pub h: f64,
}

/// `guildLogoShapeOf(meta, bytes)`: `(media type, side)` for a square PNG or WebP inside the bounds, else the
/// refusal's code.
pub fn guild_logo_shape_of(meta: Option<&LogoMeta>, bytes: f64) -> Result<(&'static str, f64), &'static str> {
    if !is_safe_integer(bytes) || bytes < 1.0 || bytes > GUILD_LOGO_MAX_BYTES {
        return Err("logo-bytes");
    }
    let meta = meta.filter(|m| !m.error).ok_or("logo-type")?;
    let kind = match meta.format.as_str() {
        "png" => "image/png",
        "webp" => "image/webp",
        _ => return Err("logo-type"),
    };
    if meta.w != meta.h {
        return Err("logo-square");
    }
    if meta.w < GUILD_LOGO_SIDE_MIN || meta.w > GUILD_LOGO_SIDE_MAX {
        return Err("logo-side");
    }
    Ok((kind, meta.w))
}
