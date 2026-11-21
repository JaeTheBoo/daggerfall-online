//! The guild window's words and the logo's picture (src/ui/guild/guildShopPage.js, src/ui/guild/guildShopText.js, src/ui/guild/guildRequestNodes.js,
//! src/ui/guild/guildLogoPage.js, src/ui/guild/guildLogoPick.js, src/ui/guild/guildLogoImages.js). dfo-ui's `guild::GuildWindow` draws the pages; this file
//! makes their rows: each ware's name, look, state and why Buy is shut, the request rows' "sent N days ago", the logo
//! card's lines, and the picked logo cut to a square. Buying and sending are the service's.

use dfo_ui::guild::{LogoView, Ware};

use crate::card::thousands;

pub const GUILD_LOGO_FEE: i64 = 2_500;
pub const GUILD_LOGO_SIDE: u32 = 128;
pub const GUILD_LOGO_SIDE_MIN: u32 = 64;
pub const GUILD_LOGO_MAX_BYTES: usize = 48 * 1024;
pub const GUILD_LOGO_FILE_MAX: u64 = 8 * 1024 * 1024;
pub const GUILD_LOGO_ACCEPT: &str = "image/png,image/webp,image/jpeg,image/gif";
pub const GUILD_REQUESTS_MAX: usize = 3;
pub const GUILD_LOGO_TEXT: &str = "Your guild can show its own picture in place of the device on its shield. \
A moderator checks each picture on Discord first.";

/// `marksText`.
pub fn marks_text(n: i64) -> String {
    format!("{} silver", thousands(n))
}

/// `guildWareName`.
pub fn guild_ware_name(key: &str) -> &'static str {
    match key {
        "insigniaarmlet" => "Insignia Armlet",
        "guildcrest" => "Guild Crest",
        "guildsails" => "Guild Sailcloth",
        "banker" => "Guild Banker",
        "standard" => "Heraldic Standard",
        "crestplaque" => "Crest Plaque",
        "throne" => "Guildmaster's Seat",
        "wartable" => "War Table",
        "weaponrack" => "Weapon Rack",
        "brazier" => "Guild Brazier",
        _ => "a ware",
    }
}

/// `guildWareLook`.
pub fn guild_ware_look(key: &str) -> &'static str {
    match key {
        "insigniaarmlet" => {
            "Your guild's arms on a gilded band round one upper arm. An Aura Armory piece for the arms slot."
        }
        "guildcrest" => "Your guild's arms in your portrait, where other players see your face.",
        "guildsails" => "Patterned sails for every ship on your account, with your guild's arms on them.",
        "banker" => "A banker's counter for the hall. Members press it to open the guild vault.",
        "standard" => "A tall pole with the guild's banner, for the hall.",
        "crestplaque" => "The guild's arms on a wooden shield for the hall's wall.",
        "throne" => "A high-backed seat with the guild's arms on its back. One to a guild.",
        "wartable" => "A long table with a map of Tamriel and markers on it.",
        "weaponrack" => "A rack of swords and spears under the guild's arms.",
        "brazier" => "An iron brazier that burns and lights the hall.",
        _ => "",
    }
}

/// `guildShopKindName`.
pub fn guild_shop_kind_name(kind: &str) -> &'static str {
    match kind {
        "armory" => "Aura Armory",
        "icon" => "Portrait",
        "sails" => "Ships",
        "furniture" => "Hall furniture",
        _ => "",
    }
}

/// `guildWarePayerText`.
pub fn guild_ware_payer_text(for_hall: bool) -> &'static str {
    if for_hall {
        "From the silver treasury"
    } else {
        "From your own silver"
    }
}

/// `guildStockText`: `left` none is unread.
pub fn guild_stock_text(ware_key: &str, left: Option<u32>) -> String {
    match left {
        None => "From the guild's stock".into(),
        Some(n) if n > 0 => format!("From the guild's stock: {n} left"),
        Some(_) => format!(
            "Every {} the guild owns is set down. Buy another on the guild's Shop page.",
            guild_ware_name(ware_key)
        ),
    }
}

/// `guildWareUseText`: where a bought ware shows.
pub fn guild_ware_use_text(key: &str) -> &'static str {
    match key {
        "insigniaarmlet" => "Wear it from the Aura Armory, in the arms slot.",
        "guildcrest" => "Choose it as your portrait icon in your profile.",
        "guildsails" => "Choose a pattern on a ship's Paint panel in the Fleet.",
        _ => "Set it down in the guild hall with the decor tool.",
    }
}

/// The shop's read, as the service answers it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ShopFacts {
    pub open: bool,
    pub marks: i64,
    pub guild_marks: i64,
    pub buys_for_guild: bool,
    /// Only the guildmaster's rank holds the shop power.
    pub master_only: bool,
}

/// One ware as the service lists it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct WareFacts {
    pub key: String,
    pub kind: String,
    /// Paid from the silver treasury, for the hall.
    pub for_hall: bool,
    pub price: i64,
    pub held: bool,
    pub owned: u32,
    pub max: u32,
    pub placed: u32,
}

/// `guildWareWhy`: why Buy is shut (the server checks again).
pub fn guild_ware_why(shop: &ShopFacts, w: &WareFacts) -> Option<&'static str> {
    if !shop.open {
        return Some("silver is closed");
    }
    if !w.for_hall {
        if w.held {
            return None;
        }
        return (shop.marks < w.price).then_some("not enough silver");
    }
    if !shop.buys_for_guild {
        return Some(if shop.master_only { "the guildmaster buys these" } else { "not your rank's" });
    }
    if w.owned >= w.max {
        return Some("the guild owns the most it may");
    }
    (shop.guild_marks < w.price).then_some("the silver treasury is short")
}

/// `guildWareState`.
pub fn guild_ware_state(w: &WareFacts) -> String {
    if !w.for_hall {
        return if w.held {
            format!("You own this. {}", guild_ware_use_text(&w.key))
        } else {
            "Bought once, for every character on your account.".into()
        };
    }
    format!("The guild owns {} of {}. {} set down.", w.owned, w.max, w.placed)
}

/// A ware's row for dfo-ui's Shop page; `busy` while an answer is awaited.
pub fn ware_row(shop: &ShopFacts, w: &WareFacts, busy: bool) -> Ware {
    let why = guild_ware_why(shop, w).map(String::from).or_else(|| busy.then(|| "a moment".into()));
    Ware {
        key: w.key.clone(),
        name: guild_ware_name(&w.key).into(),
        for_hall: w.for_hall,
        state: guild_ware_state(w),
        price: marks_text(w.price),
        held: !w.for_hall && w.held,
        why,
    }
}

/// `guildAskedText`: "sent today", "sent 1 day ago", "sent 3 days ago".
pub fn guild_asked_text(at_s: f64, now_ms: f64) -> String {
    let days = ((now_ms / 1000.0 - at_s) / 86_400.0).floor().max(0.0) as i64;
    match days {
        0 => "sent today".into(),
        1 => "sent 1 day ago".into(),
        n => format!("sent {n} days ago"),
    }
}

/// A join request the reader sent (the Ask to join list): the guild's name and tag, the character, when.
#[derive(Debug, Clone, PartialEq)]
pub struct MyRequest {
    pub name: String,
    pub tag: String,
    pub mine: bool,
    pub at_s: f64,
}

/// `guildAskNodes`' rows: this character's requests first, each "Name [TAG]" and when.
pub fn ask_rows(reqs: &[MyRequest], now_ms: f64) -> Vec<(String, String)> {
    let mut all: Vec<&MyRequest> = reqs.iter().collect();
    all.sort_by_key(|q| !q.mine);
    all.iter()
        .map(|q| {
            let asked = guild_asked_text(q.at_s, now_ms);
            let sub = if q.mine { asked } else { format!("{asked} - another character") };
            (format!("{} [{}]", q.name, q.tag), sub)
        })
        .collect()
}

/// Why Send request is shut: a tag of 2 to 4 letters or digits, at most 3 requests.
pub fn ask_why(tag: &str, sent: usize, busy: bool) -> Option<String> {
    let t = tag.trim();
    if busy {
        Some("a moment".into())
    } else if !(2..=4).contains(&t.len()) || !t.chars().all(|c| c.is_ascii_alphanumeric()) {
        Some("a tag of 2 to 4 letters or digits".into())
    } else if sent >= GUILD_REQUESTS_MAX {
        Some(format!("{GUILD_REQUESTS_MAX} requests at most"))
    } else {
        None
    }
}

/// The logo as the guild book reads it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LogoFacts {
    pub approved: bool,
    pub under_review: bool,
    /// The reader's rank may send and take down.
    pub may: bool,
    pub master_only: bool,
}

/// `guildLogoNodes`' state words and buttons, for dfo-ui's Logo page.
pub fn logo_view(f: &LogoFacts) -> LogoView {
    let mut lines = Vec::new();
    if f.approved {
        lines.push("Approved. It shows on the guild's shields, banners, armlets, sails and hall pieces.".to_string());
    }
    if f.under_review {
        lines.push(format!(
            "A new logo is under review. Its fee of {} is held until a moderator decides.",
            marks_text(GUILD_LOGO_FEE)
        ));
    } else if !f.may {
        lines.push(
            if f.master_only { "The guildmaster sends a logo." } else { "Your rank does not send a logo." }.into(),
        );
    } else {
        lines.push(format!(
            "A square picture works best. It is cut to a square and made {GUILD_LOGO_SIDE} pixels across."
        ));
    }
    LogoView {
        state: lines.join(" "),
        can_send: f.may && !f.under_review,
        can_withdraw: f.may && f.under_review,
        can_take_down: f.may && f.approved,
        picture: None,
    }
}

/// Why a picked logo cannot be sent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogoError {
    /// The file could not be read as a picture.
    Unread,
    /// More than 8 MB.
    File,
    /// Shorter than 64 pixels a side.
    Side,
    /// Too many bytes after the cut.
    Bytes,
}

/// `pickGuildLogo` after the caller decoded the file: the middle square, resized to 128 (box-filtered), as PNG
/// bytes no larger than 48 KB. The JS's WebP fallbacks are not tried: a PNG of 128x128 that is too large is refused.
pub fn pick_guild_logo(file_size: u64, rgba: &[u8], w: u32, h: u32) -> Result<Vec<u8>, LogoError> {
    if file_size > GUILD_LOGO_FILE_MAX {
        return Err(LogoError::File);
    }
    if rgba.len() != (w * h * 4) as usize {
        return Err(LogoError::Unread);
    }
    let side = w.min(h);
    if side < GUILD_LOGO_SIDE_MIN {
        return Err(LogoError::Side);
    }
    let (x0, y0) = ((w - side) as f64 / 2.0, (h - side) as f64 / 2.0);
    let n = GUILD_LOGO_SIDE;
    let k = side as f64 / n as f64;
    let mut out = vec![0u8; (n * n * 4) as usize];
    for oy in 0..n {
        for ox in 0..n {
            let (sx0, sy0) = ((x0 + ox as f64 * k) as u32, (y0 + oy as f64 * k) as u32);
            let (sx1, sy1) =
                (((x0 + (ox + 1) as f64 * k) as u32).max(sx0 + 1), ((y0 + (oy + 1) as f64 * k) as u32).max(sy0 + 1));
            let mut acc = [0u32; 4];
            let mut cnt = 0;
            for sy in sy0..sy1.min(h) {
                for sx in sx0..sx1.min(w) {
                    let i = ((sy * w + sx) * 4) as usize;
                    for c in 0..4 {
                        acc[c] += rgba[i + c] as u32;
                    }
                    cnt += 1;
                }
            }
            let o = ((oy * n + ox) * 4) as usize;
            for c in 0..4 {
                out[o + c] = (acc[c] / cnt.max(1)) as u8;
            }
        }
    }
    let mut png_bytes = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut png_bytes, n, n);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut wr = enc.write_header().map_err(|_| LogoError::Unread)?;
        wr.write_image_data(&out).map_err(|_| LogoError::Unread)?;
    }
    if png_bytes.len() > GUILD_LOGO_MAX_BYTES {
        return Err(LogoError::Bytes);
    }
    Ok(png_bytes)
}

/// `guildLogoImages`: each approved logo fetched once; `version` grows when one lands, so painted arms redraw.
#[derive(Debug, Default)]
pub struct LogoCache {
    entries: std::collections::HashMap<String, Option<bool>>,
    pub version: u32,
}

impl LogoCache {
    /// The logo id is wanted: true the first time (the caller fetches it), false after.
    pub fn want(&mut self, id: &str) -> bool {
        if id.is_empty() || self.entries.contains_key(id) {
            return false;
        }
        self.entries.insert(id.into(), None);
        true
    }

    /// The fetch answered.
    pub fn landed(&mut self, id: &str, ok: bool) {
        self.entries.insert(id.into(), Some(ok));
        if ok {
            self.version += 1;
        }
    }

    pub fn ready(&self, id: &str) -> bool {
        self.entries.get(id) == Some(&Some(true))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ware_words() {
        let shop = ShopFacts { open: true, marks: 100, guild_marks: 5000, buys_for_guild: true, master_only: true };
        let crest = WareFacts { key: "guildcrest".into(), price: 400, ..WareFacts::default() };
        assert_eq!(guild_ware_why(&shop, &crest), Some("not enough silver"));
        let r = ware_row(&shop, &crest, false);
        assert_eq!((r.name.as_str(), r.price.as_str()), ("Guild Crest", "400 silver"));
        let brazier =
            WareFacts { key: "brazier".into(), for_hall: true, price: 1200, owned: 2, max: 2, ..WareFacts::default() };
        assert_eq!(guild_ware_why(&shop, &brazier), Some("the guild owns the most it may"));
        assert_eq!(guild_ware_state(&brazier), "The guild owns 2 of 2. 0 set down.");
        assert_eq!(marks_text(2500), "2,500 silver");
        assert_eq!(guild_asked_text(0.0, 86_400_000.0 * 3.5), "sent 3 days ago");
        assert_eq!(ask_why("AB!", 0, false).as_deref(), Some("a tag of 2 to 4 letters or digits"));
    }

    #[test]
    fn a_logo_is_cut_square() {
        let (w, h) = (100, 64);
        let rgba = vec![200u8; (w * h * 4) as usize];
        let png = pick_guild_logo(10, &rgba, w, h).unwrap();
        assert_eq!(&png[1..4], b"PNG");
        assert_eq!(pick_guild_logo(10, &rgba[..64 * 63 * 4], 64, 63), Err(LogoError::Side));
        let mut c = LogoCache::default();
        assert!(c.want("ab"));
        assert!(!c.want("ab"));
        c.landed("ab", true);
        assert!(c.ready("ab") && c.version == 1);
    }
}
