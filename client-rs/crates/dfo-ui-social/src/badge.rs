//! A player's title and glyphs as the classic face draws them (`src/ui/playerBadge.js`): each title's words, its one
//! colour or its gradient and edge, each glyph's mark (a character FONT0003 has) and colour, in the vocabulary's own
//! order. The name over a head ([`crate::names`]), the loot banner's honours ([`crate::loot_banner`]) and any card that
//! shows a title read these tables, so a title's paint has one home here as it has in the JS.
//!
//! The tables were taken from the JS modules (`conformance/assets/social_b.mjs` checks them against it). Departures:
//! the DOM faces' SVG glyph shapes, flame and metal plates and CSS paints are not drawn; the classic face's stand-ins
//! (a mark per glyph, a gradient a letter at a time) are what this crate draws. A seat or chapter title's words come
//! worded off its claim by the caller (`src/net/townSeatLaw.js` / `src/net/npcChapterLaw.js` stay with the society crate).

use dfo_ui::text::{draw_text, measure_text, Font};
use dfo_ui::Quads;

/// One title of the vocabulary.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TitleDef {
    pub key: &'static str,
    /// Its plain words (a seat or chapter title's words before its claim names a place).
    pub text: &'static str,
    pub rgba: Option<[f64; 4]>,
    /// Left to right along the word; empty for a one-colour title.
    pub gradient: &'static [[f64; 4]],
    /// The edge a gradient title is read against, where it is not its own colour.
    pub edge: Option<[f64; 4]>,
}

/// One glyph of the vocabulary.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlyphDef {
    pub key: &'static str,
    /// The classic face's stand-in: one character the font has.
    pub mark: &'static str,
    pub rgba: Option<[f64; 4]>,
}

/// The titles worded off a seat's claim (`SEAT_TITLES`) and off a chapter's (`CHAPTER_TITLES`).
pub const SEAT_TITLES: &[&str] = &["warden", "protector", "crowned", "keeper", "champion"];
pub const CHAPTER_TITLES: &[&str] = &["chaptermaster", "chapterofficer", "formermaster", "highmaster", "seasonmaster"];

/// `TITLES` with each one's words, colour, gradient stops and edge (`titleBadge` with no seat claim).
pub const TITLES: &[TitleDef] = &[
    TitleDef { key: "founder", text: "Founder", rgba: Some([1.0, 0.784, 0.29, 1.0]), gradient: &[], edge: None },
    TitleDef { key: "developer", text: "Developer", rgba: Some([0.886, 0.271, 0.227, 1.0]), gradient: &[], edge: None },
    TitleDef {
        key: "dungeonmaster",
        text: "Dungeon Master",
        rgba: Some([1.0, 0.549, 0.102, 1.0]),
        gradient: &[],
        edge: None,
    },
    TitleDef { key: "disciple", text: "Disciple", rgba: Some([0.369, 0.784, 0.722, 1.0]), gradient: &[], edge: None },
    TitleDef { key: "apostle", text: "Apostle", rgba: Some([0.616, 0.486, 0.941, 1.0]), gradient: &[], edge: None },
    TitleDef {
        key: "hierophant",
        text: "Hierophant",
        rgba: Some([0.91, 0.451, 0.749, 1.0]),
        gradient: &[],
        edge: None,
    },
    TitleDef {
        key: "shadowfang",
        text: "Shadow Fang",
        rgba: Some([0.827, 0.098, 0.235, 1.0]),
        gradient: &[[0.051, 0.027, 0.035, 1.0], [0.827, 0.098, 0.235, 1.0]],
        edge: None,
    },
    TitleDef {
        key: "penitent",
        text: "Penitent",
        rgba: Some([1.0, 0.843, 0.0, 1.0]),
        gradient: &[[1.0, 0.843, 0.0, 1.0], [1.0, 0.953, 0.839, 1.0], [0.529, 0.808, 0.922, 1.0]],
        edge: Some([0.0, 0.0, 0.0, 1.0]),
    },
    TitleDef {
        key: "gatebreaker",
        text: "Gatebreaker",
        rgba: Some([1.0, 0.42, 0.08, 1.0]),
        gradient: &[[0.62, 0.05, 0.07, 1.0], [1.0, 0.42, 0.08, 1.0], [1.0, 0.82, 0.32, 1.0]],
        edge: Some([0.0, 0.0, 0.0, 1.0]),
    },
    TitleDef { key: "herald", text: "Herald", rgba: Some([0.31, 0.49, 1.0, 1.0]), gradient: &[], edge: None },
    TitleDef { key: "warden", text: "Warden", rgba: Some([0.769, 0.549, 0.29, 1.0]), gradient: &[], edge: None },
    TitleDef { key: "protector", text: "Protector", rgba: Some([0.58, 0.365, 0.851, 1.0]), gradient: &[], edge: None },
    TitleDef { key: "crowned", text: "Crowned", rgba: Some([1.0, 0.886, 0.541, 1.0]), gradient: &[], edge: None },
    TitleDef { key: "keeper", text: "Keeper", rgba: Some([0.471, 0.706, 0.443, 1.0]), gradient: &[], edge: None },
    TitleDef { key: "champion", text: "Champion", rgba: Some([0.851, 0.867, 0.89, 1.0]), gradient: &[], edge: None },
    TitleDef {
        key: "grandchampion",
        text: "Grand Champion",
        rgba: Some([0.804, 0.498, 0.196, 1.0]),
        gradient: &[],
        edge: None,
    },
    TitleDef {
        key: "arenachampion",
        text: "Arena Champion",
        rgba: Some([0.557, 0.776, 0.247, 1.0]),
        gradient: &[],
        edge: None,
    },
    TitleDef {
        key: "aegis",
        text: "Aegis of Oblivion",
        rgba: Some([0.698, 0.302, 1.0, 1.0]),
        gradient: &[[0.439, 0.188, 0.878, 1.0], [0.698, 0.302, 1.0, 1.0], [0.925, 0.863, 1.0, 1.0]],
        edge: Some([0.0, 0.0, 0.0, 1.0]),
    },
    TitleDef { key: "primarch", text: "Primarch", rgba: Some([0.847, 0.812, 0.682, 1.0]), gradient: &[], edge: None },
    TitleDef {
        key: "crystalfist",
        text: "Crystal Fist",
        rgba: Some([0.639, 0.286, 0.643, 1.0]),
        gradient: &[],
        edge: None,
    },
    TitleDef {
        key: "hourbreaker",
        text: "Hourbreaker",
        rgba: Some([0.91, 0.753, 0.376, 1.0]),
        gradient: &[[0.71, 0.525, 0.184, 1.0], [0.91, 0.753, 0.376, 1.0], [1.0, 0.945, 0.769, 1.0]],
        edge: None,
    },
    TitleDef {
        key: "hoursfirst",
        text: "Hour's First",
        rgba: Some([0.902, 0.553, 0.443, 1.0]),
        gradient: &[[0.902, 0.553, 0.443, 1.0], [1.0, 0.851, 0.659, 1.0], [1.0, 0.969, 0.918, 1.0]],
        edge: Some([0.0, 0.0, 0.0, 1.0]),
    },
    TitleDef {
        key: "iliacchampion",
        text: "Iliac Champion",
        rgba: Some([0.239, 0.608, 0.82, 1.0]),
        gradient: &[],
        edge: None,
    },
    TitleDef {
        key: "chaptermaster",
        text: "Chapter Master",
        rgba: Some([0.498, 0.698, 0.898, 1.0]),
        gradient: &[],
        edge: None,
    },
    TitleDef {
        key: "chapterofficer",
        text: "Chapter Councillor",
        rgba: Some([0.659, 0.769, 0.867, 1.0]),
        gradient: &[],
        edge: None,
    },
    TitleDef {
        key: "formermaster",
        text: "Former Master",
        rgba: Some([0.604, 0.627, 0.659, 1.0]),
        gradient: &[],
        edge: None,
    },
    TitleDef {
        key: "highmaster",
        text: "High Master",
        rgba: Some([0.365, 0.612, 0.925, 1.0]),
        gradient: &[],
        edge: None,
    },
    TitleDef {
        key: "seasonmaster",
        text: "Season Master",
        rgba: Some([0.435, 0.561, 0.722, 1.0]),
        gradient: &[],
        edge: None,
    },
    TitleDef { key: "ilovelamp", text: "I Love Lamp", rgba: Some([1.0, 0.698, 0.376, 1.0]), gradient: &[], edge: None },
    TitleDef {
        key: "grandmaster",
        text: "Grandmaster",
        rgba: Some([0.706, 0.22, 0.824, 1.0]),
        gradient: &[],
        edge: None,
    },
    TitleDef {
        key: "coilbreaker",
        text: "Coilbreaker",
        rgba: Some([0.122, 0.682, 0.549, 1.0]),
        gradient: &[[0.165, 0.561, 0.651, 1.0], [0.122, 0.682, 0.549, 1.0], [0.847, 0.976, 0.937, 1.0]],
        edge: Some([0.0, 0.0, 0.0, 1.0]),
    },
    TitleDef {
        key: "spirewalker",
        text: "Spirewalker",
        rgba: Some([0.62, 0.659, 0.8, 1.0]),
        gradient: &[],
        edge: None,
    },
    TitleDef {
        key: "beaconlighter",
        text: "Beacon-Lighter",
        rgba: Some([1.0, 0.902, 0.62, 1.0]),
        gradient: &[],
        edge: None,
    },
    TitleDef { key: "kynbane", text: "Kynbane", rgba: Some([0.69, 0.157, 0.118, 1.0]), gradient: &[], edge: None },
    TitleDef {
        key: "unfallen",
        text: "The Unfallen",
        rgba: Some([0.902, 0.882, 0.812, 1.0]),
        gradient: &[],
        edge: None,
    },
    TitleDef {
        key: "lonebeacon",
        text: "The Lone Beacon",
        rgba: Some([0.788, 0.894, 1.0, 1.0]),
        gradient: &[],
        edge: None,
    },
    TitleDef {
        key: "battlemage",
        text: "Battlemage of the Spire",
        rgba: Some([0.31, 0.4, 0.769, 1.0]),
        gradient: &[],
        edge: None,
    },
    TitleDef {
        key: "wellheadwalker",
        text: "Wellhead-Walker",
        rgba: Some([0.941, 0.416, 0.208, 1.0]),
        gradient: &[],
        edge: None,
    },
    TitleDef {
        key: "mastergallery",
        text: "Master of the Galleries",
        rgba: Some([0.788, 0.647, 0.353, 1.0]),
        gradient: &[],
        edge: None,
    },
    TitleDef {
        key: "mastercairn",
        text: "Master of the Cairn",
        rgba: Some([0.541, 0.859, 0.89, 1.0]),
        gradient: &[],
        edge: None,
    },
    TitleDef {
        key: "mastershade",
        text: "Master of the Shade",
        rgba: Some([0.424, 0.373, 0.682, 1.0]),
        gradient: &[],
        edge: None,
    },
    TitleDef {
        key: "masterwellhead",
        text: "Master of the Wellhead",
        rgba: Some([0.831, 0.333, 0.165, 1.0]),
        gradient: &[],
        edge: None,
    },
    TitleDef {
        key: "spirechampion",
        text: "Spire Champion",
        rgba: Some([0.275, 0.839, 0.549, 1.0]),
        gradient: &[],
        edge: None,
    },
    TitleDef {
        key: "spirefirst",
        text: "First of the Spire",
        rgba: Some([0.992, 0.886, 0.816, 1.0]),
        gradient: &[],
        edge: None,
    },
    TitleDef {
        key: "wikimaid",
        text: "WikiMaid",
        rgba: Some([0.765, 0.565, 1.0, 1.0]),
        gradient: &[[0.616, 0.361, 1.0, 1.0], [0.765, 0.565, 1.0, 1.0], [1.0, 0.722, 0.871, 1.0]],
        edge: Some([0.0, 0.0, 0.0, 1.0]),
    },
    TitleDef {
        key: "doorwarden",
        text: "Doorwarden",
        rgba: Some([0.91, 0.251, 0.047, 1.0]),
        gradient: &[],
        edge: None,
    },
    TitleDef { key: "covenbane", text: "Covenbane", rgba: Some([0.816, 0.667, 0.063, 1.0]), gradient: &[], edge: None },
    TitleDef { key: "weirwalker", text: "Weirwalker", rgba: Some([0.122, 0.373, 1.0, 1.0]), gradient: &[], edge: None },
    TitleDef {
        key: "hourwitness",
        text: "Witness of the Hour",
        rgba: Some([0.678, 0.647, 0.188, 1.0]),
        gradient: &[],
        edge: None,
    },
    TitleDef {
        key: "satakalwitness",
        text: "Satakal's Witness",
        rgba: Some([0.071, 0.722, 0.722, 1.0]),
        gradient: &[],
        edge: None,
    },
    TitleDef { key: "starwarden", text: "Starwarden", rgba: Some([0.471, 0.314, 1.0, 1.0]), gradient: &[], edge: None },
    TitleDef {
        key: "witchwarden",
        text: "Witchwarden",
        rgba: Some([0.49, 0.839, 0.329, 1.0]),
        gradient: &[[0.18, 0.4, 0.157, 1.0], [0.49, 0.839, 0.329, 1.0], [0.835, 0.976, 0.69, 1.0]],
        edge: Some([0.0, 0.0, 0.0, 1.0]),
    },
    TitleDef {
        key: "hearthkeeper",
        text: "Hearthkeeper",
        rgba: Some([1.0, 0.745, 0.431, 1.0]),
        gradient: &[],
        edge: None,
    },
    TitleDef { key: "skyfarer", text: "Skyfarer", rgba: Some([0.345, 0.847, 1.0, 1.0]), gradient: &[], edge: None },
    TitleDef {
        key: "nirnrootsage",
        text: "Nirnroot Sage",
        rgba: Some([0.478, 1.0, 0.69, 1.0]),
        gradient: &[[0.18, 0.62, 0.341, 1.0], [0.478, 1.0, 0.69, 1.0], [0.886, 0.941, 0.91, 1.0]],
        edge: Some([0.0, 0.0, 0.0, 1.0]),
    },
    TitleDef {
        key: "bloodhound",
        text: "Bloodhound",
        rgba: Some([0.682, 0.388, 0.259, 1.0]),
        gradient: &[],
        edge: None,
    },
    TitleDef { key: "beastbane", text: "Beastbane", rgba: Some([0.529, 0.118, 0.176, 1.0]), gradient: &[], edge: None },
    TitleDef {
        key: "grandhuntsman",
        text: "Grand Huntsman",
        rgba: Some([0.435, 0.541, 0.224, 1.0]),
        gradient: &[],
        edge: None,
    },
    TitleDef {
        key: "huntlegend",
        text: "Legend of the Hunt",
        rgba: Some([0.835, 0.718, 0.529, 1.0]),
        gradient: &[],
        edge: None,
    },
    TitleDef {
        key: "mastermining",
        text: "Master Miner",
        rgba: Some([0.541, 0.353, 0.165, 1.0]),
        gradient: &[],
        edge: None,
    },
    TitleDef {
        key: "masterlogging",
        text: "Master Woodcutter",
        rgba: Some([0.765, 0.835, 0.294, 1.0]),
        gradient: &[],
        edge: None,
    },
    TitleDef {
        key: "masterherbalism",
        text: "Master Herbalist",
        rgba: Some([0.906, 0.529, 0.906, 1.0]),
        gradient: &[],
        edge: None,
    },
    TitleDef {
        key: "masterhunting",
        text: "Master Hunter",
        rgba: Some([1.0, 0.435, 0.565, 1.0]),
        gradient: &[],
        edge: None,
    },
    TitleDef {
        key: "masterfishing",
        text: "Master Fisher",
        rgba: Some([0.235, 0.706, 1.0, 1.0]),
        gradient: &[],
        edge: None,
    },
    TitleDef {
        key: "mastersmithing",
        text: "Master Smith",
        rgba: Some([0.494, 0.518, 0.565, 1.0]),
        gradient: &[],
        edge: None,
    },
    TitleDef {
        key: "masterbuilding",
        text: "Master Builder",
        rgba: Some([0.706, 0.6, 0.518, 1.0]),
        gradient: &[],
        edge: None,
    },
    TitleDef {
        key: "masteroutfitting",
        text: "Master Outfitter",
        rgba: Some([0.835, 0.529, 0.612, 1.0]),
        gradient: &[],
        edge: None,
    },
    TitleDef {
        key: "masterprovisioning",
        text: "Master Provisioner",
        rgba: Some([0.918, 0.624, 0.235, 1.0]),
        gradient: &[],
        edge: None,
    },
    TitleDef {
        key: "masterenchanting",
        text: "Master Enchanter",
        rgba: Some([0.435, 0.459, 0.882, 1.0]),
        gradient: &[],
        edge: None,
    },
    TitleDef {
        key: "serpenthunter",
        text: "Serpent Hunter",
        rgba: Some([0.2, 0.835, 0.706, 1.0]),
        gradient: &[],
        edge: None,
    },
    TitleDef {
        key: "deepbane",
        text: "Bane of the Deep",
        rgba: Some([0.118, 0.353, 0.553, 1.0]),
        gradient: &[],
        edge: None,
    },
    TitleDef {
        key: "genesis",
        text: "Genesis",
        rgba: Some([0.839, 0.722, 1.0, 1.0]),
        gradient: &[[0.247, 0.388, 1.0, 1.0], [0.561, 0.357, 1.0, 1.0], [0.839, 0.722, 1.0, 1.0]],
        edge: Some([0.0, 0.0, 0.0, 1.0]),
    },
    TitleDef { key: "wyrmrider", text: "Wyrm Rider", rgba: Some([1.0, 0.906, 0.651, 1.0]), gradient: &[], edge: None },
    TitleDef {
        key: "firstwyrmrider",
        text: "First Wyrm Rider",
        rgba: Some([1.0, 0.91, 0.627, 1.0]),
        gradient: &[],
        edge: None,
    },
    TitleDef {
        key: "aetherrider",
        text: "Aether Rider",
        rgba: Some([0.788, 0.949, 1.0, 1.0]),
        gradient: &[],
        edge: None,
    },
    TitleDef {
        key: "firstaetherrider",
        text: "First Aether Rider",
        rgba: Some([0.91, 0.984, 1.0, 1.0]),
        gradient: &[],
        edge: None,
    },
    TitleDef {
        key: "dawnbringer",
        text: "Dawnbringer",
        rgba: Some([0.929, 0.765, 0.141, 1.0]),
        gradient: &[[1.0, 0.478, 0.18, 1.0], [0.929, 0.765, 0.141, 1.0], [1.0, 0.953, 0.769, 1.0]],
        edge: Some([0.0, 0.0, 0.0, 1.0]),
    },
    TitleDef {
        key: "voidwalker",
        text: "Voidwalker",
        rgba: Some([0.996, 0.824, 0.996, 1.0]),
        gradient: &[[0.416, 0.169, 0.851, 1.0], [0.655, 0.482, 1.0, 1.0], [0.976, 0.929, 0.988, 1.0]],
        edge: Some([0.0, 0.0, 0.0, 1.0]),
    },
    TitleDef {
        key: "eternalchampion",
        text: "Eternal Champion",
        rgba: Some([0.988, 0.729, 0.612, 1.0]),
        gradient: &[[0.765, 0.071, 0.169, 1.0], [1.0, 0.788, 0.302, 1.0], [0.988, 0.729, 0.612, 1.0]],
        edge: Some([0.0, 0.0, 0.0, 1.0]),
    },
    TitleDef {
        key: "tremorborn",
        text: "Tremor-Born",
        rgba: Some([0.576, 0.553, 0.424, 1.0]),
        gradient: &[[0.576, 0.553, 0.424, 1.0], [0.788, 0.588, 0.227, 1.0], [0.953, 0.843, 0.541, 1.0]],
        edge: Some([0.0, 0.0, 0.0, 1.0]),
    },
    TitleDef {
        key: "heartwaker",
        text: "Heart-Waker",
        rgba: Some([0.624, 0.976, 0.988, 1.0]),
        gradient: &[[0.788, 0.588, 0.227, 1.0], [0.247, 0.722, 1.0, 1.0], [0.624, 0.976, 0.988, 1.0]],
        edge: Some([0.0, 0.0, 0.0, 1.0]),
    },
    TitleDef {
        key: "numidiumecho",
        text: "Echo of Numidium",
        rgba: Some([0.988, 0.929, 0.376, 1.0]),
        gradient: &[[0.788, 0.588, 0.227, 1.0], [0.988, 0.929, 0.376, 1.0], [0.624, 0.976, 0.988, 1.0]],
        edge: Some([0.0, 0.0, 0.0, 1.0]),
    },
    TitleDef {
        key: "coldharbour",
        text: "Blood of Coldharbour",
        rgba: Some([0.784, 0.071, 0.478, 1.0]),
        gradient: &[[0.82, 0.122, 0.227, 1.0], [0.784, 0.071, 0.478, 1.0], [0.659, 0.455, 0.878, 1.0]],
        edge: Some([0.0, 0.0, 0.0, 1.0]),
    },
];

/// `GLYPHS` in the vocabulary's order, with the classic face's mark and colour.
pub const GLYPHS: &[GlyphDef] = &[
    GlyphDef { key: "sprout", mark: "+", rgba: Some([0.42, 0.82, 0.36, 1.0]) },
    GlyphDef { key: "dev", mark: "*", rgba: Some([0.886, 0.271, 0.227, 1.0]) },
    GlyphDef { key: "mod", mark: "#", rgba: Some([0.29, 0.565, 0.886, 1.0]) },
    GlyphDef { key: "dm", mark: "&", rgba: Some([1.0, 0.549, 0.102, 1.0]) },
    GlyphDef { key: "disciple", mark: "~", rgba: Some([0.369, 0.784, 0.722, 1.0]) },
    GlyphDef { key: "apostle", mark: "^", rgba: Some([0.616, 0.486, 0.941, 1.0]) },
    GlyphDef { key: "hierophant", mark: "!", rgba: Some([0.91, 0.451, 0.749, 1.0]) },
    GlyphDef { key: "shadowfang", mark: ">", rgba: Some([0.827, 0.098, 0.235, 1.0]) },
    GlyphDef { key: "penitent", mark: "|", rgba: Some([1.0, 0.843, 0.0, 1.0]) },
    GlyphDef { key: "herald", mark: "<", rgba: Some([0.31, 0.49, 1.0, 1.0]) },
    GlyphDef { key: "tower", mark: "=", rgba: Some([0.769, 0.549, 0.29, 1.0]) },
    GlyphDef { key: "crownDF", mark: "D", rgba: Some([0.231, 0.435, 0.847, 1.0]) },
    GlyphDef { key: "crownWR", mark: "W", rgba: Some([0.702, 0.149, 0.18, 1.0]) },
    GlyphDef { key: "crownSN", mark: "S", rgba: Some([0.831, 0.627, 0.09, 1.0]) },
    GlyphDef { key: "laurel", mark: "@", rgba: Some([0.557, 0.776, 0.247, 1.0]) },
    GlyphDef { key: "aegis", mark: "O", rgba: Some([0.698, 0.302, 1.0, 1.0]) },
    GlyphDef { key: "primarch", mark: "t", rgba: Some([0.847, 0.812, 0.682, 1.0]) },
    GlyphDef { key: "crystalfist", mark: "\\", rgba: Some([0.639, 0.286, 0.643, 1.0]) },
    GlyphDef { key: "wikimaid", mark: "V", rgba: Some([0.765, 0.565, 1.0, 1.0]) },
    GlyphDef { key: "nirnrootsage", mark: "Y", rgba: Some([0.478, 1.0, 0.69, 1.0]) },
    GlyphDef { key: "crownSK", mark: "K", rgba: Some([0.902, 0.902, 0.902, 1.0]) },
    GlyphDef { key: "crownMW", mark: "M", rgba: Some([0.49, 0.122, 0.122, 1.0]) },
    GlyphDef { key: "crownSU", mark: "U", rgba: Some([0.498, 0.702, 0.902, 1.0]) },
    GlyphDef { key: "crownVW", mark: "L", rgba: Some([0.122, 0.498, 0.498, 1.0]) },
    GlyphDef { key: "crownEW", mark: "E", rgba: Some([0.769, 0.416, 0.106, 1.0]) },
    GlyphDef { key: "crownBM", mark: "B", rgba: Some([0.353, 0.243, 0.133, 1.0]) },
    GlyphDef { key: "crownCY", mark: "C", rgba: Some([0.478, 0.247, 0.627, 1.0]) },
    GlyphDef { key: "origin", mark: "Q", rgba: Some([0.839, 0.722, 1.0, 1.0]) },
    GlyphDef { key: "oblivion", mark: "X", rgba: Some([1.0, 0.294, 0.169, 1.0]) },
    GlyphDef { key: "gatesigil", mark: "n", rgba: Some([0.765, 0.071, 0.169, 1.0]) },
    GlyphDef { key: "gearcrown", mark: "m", rgba: Some([0.788, 0.588, 0.227, 1.0]) },
    GlyphDef { key: "tonalfork", mark: "y", rgba: Some([0.271, 0.8, 0.859, 1.0]) },
    GlyphDef { key: "cog", mark: "0", rgba: Some([0.788, 0.588, 0.227, 1.0]) },
    GlyphDef { key: "coldharbour", mark: "R", rgba: Some([0.659, 0.455, 0.878, 1.0]) },
];

/// `AURA_TEXT` with the title whose paint each aura's word wears (`AURA_PAINT`).
pub const AURAS: &[(&str, &str, &str)] = &[
    ("dagonfire", "Dagon's Fire", "gatebreaker"),
    ("oblivionward", "Oblivion Ward", "aegis"),
    ("radiance", "Golden Radiance", "primarch"),
    ("shadowcloak", "Holo Shadow Cloak", "shadowfang"),
    ("seraphwings", "Seraph Wings", "founder"),
    ("resonance", "Crystal Resonance", "crystalfist"),
    ("turninghour", "The Turning Hour", "hourbreaker"),
    ("firsthour", "The First Hour", "hoursfirst"),
    ("maelstrom", "The Maelstrom", "coilbreaker"),
    ("beaconlight", "Beaconlight", "kynbane"),
    ("burningstair", "The Burning Stair", "wellheadwalker"),
    ("firstlight", "Firstlight", "spirefirst"),
    ("lilacwarren", "Lilac Warren", "wikimaid"),
    ("witchfire", "Witchfire", "witchwarden"),
    ("eternal", "Eternal", "genesis"),
    ("sagesmoke", "Sage's Smoke", "nirnrootsage"),
    ("dominion", "Daedric Dominion", "eternalchampion"),
    ("aetherium", "Aetherium Coil", "heartwaker"),
    ("gildedcoil", "Gilded Coil", "numidiumecho"),
    ("aetherwings", "Aetherium Wings", "heartwaker"),
    ("vampirichaze", "Vampiric Haze", "coldharbour"),
];

/// A title as it is worn: its definition and the words to draw.
#[derive(Debug, Clone, PartialEq)]
pub struct TitleBadge {
    pub def: &'static TitleDef,
    pub text: String,
}

/// `titleBadge`: the title `key` worn, or `None` for a word the vocabulary does not name. `claim_words` is a seat or
/// chapter title's words off its claim, when the caller can say them; every other title ignores it.
pub fn title_badge(key: &str, claim_words: Option<&str>) -> Option<TitleBadge> {
    let def = TITLES.iter().find(|t| t.key == key)?;
    let claimed = SEAT_TITLES.contains(&key) || CHAPTER_TITLES.contains(&key);
    let text = claim_words.filter(|w| claimed && !w.is_empty()).unwrap_or(def.text);
    Some(TitleBadge { def, text: text.into() })
}

/// `glyphBadges`: the glyphs worn, in the vocabulary's order whatever order `keys` came in; unknown keys are dropped.
pub fn glyph_badges<S: AsRef<str>>(keys: &[S]) -> Vec<&'static GlyphDef> {
    GLYPHS.iter().filter(|g| keys.iter().any(|k| k.as_ref() == g.key)).collect()
}

/// `glyphMarks`: the classic face's run of marks.
pub fn glyph_marks<S: AsRef<str>>(keys: &[S]) -> String {
    glyph_badges(keys).iter().map(|g| g.mark).collect()
}

/// An aura's words and the title whose paint they wear (`AURA_TEXT`, `AURA_PAINT`).
pub fn aura(key: &str) -> Option<(&'static str, &'static str)> {
    AURAS.iter().find(|a| a.0 == key).map(|a| (a.1, a.2))
}

/// `gradientAt`: a gradient's colour at `t` along it (0 the first stop, 1 the last).
pub fn gradient_at(stops: &[[f64; 4]], t: f64) -> Option<[f64; 4]> {
    match stops.len() {
        0 => None,
        1 => Some(stops[0]),
        n => {
            let t = if t.is_finite() { t.clamp(0.0, 1.0) } else { 0.0 };
            let f = t * (n - 1) as f64;
            let i = (f.floor() as usize).min(n - 2);
            let (a, b, k) = (stops[i], stops[i + 1], f - i as f64);
            Some([0, 1, 2, 3].map(|c| a[c] + (b[c] - a[c]) * k))
        }
    }
}

/// A title's one colour for a face that takes a single tint: the gradient's middle where it has one.
pub fn title_tint(def: &TitleDef) -> [f64; 4] {
    if def.gradient.len() > 1 {
        gradient_at(def.gradient, 0.5).unwrap_or([1.0; 4])
    } else {
        def.rgba.unwrap_or([1.0; 4])
    }
}

/// The text the bitmap font can draw: the few marks the JS words use outside ASCII get the classic face's stand-ins
/// (the font draws anything past 127 as `?`).
pub fn bitmap_text(s: &str) -> String {
    s.replace('×', "x").replace("\u{2620} ", "").replace('\u{2620}', "").replace('\u{2605}', "*")
}

/// The classic face's title (`drawNamePoints`): a one-colour title in its colour; a gradient title a letter at a time
/// at its place along the word, over a run of its edge one pixel down and right. Window pixels; answers the width.
pub fn draw_title(out: &mut Quads, font: &Font, badge: &TitleBadge, x: f64, y: f64, scale: f64) -> f64 {
    let text = bitmap_text(&badge.text);
    let def = badge.def;
    if def.gradient.len() < 2 {
        return draw_text(out, font, &text, x, y, scale, def.rgba.unwrap_or([1.0; 4]));
    }
    let off = scale.round().max(1.0);
    let edge = def.edge.or(def.rgba).unwrap_or([1.0; 4]);
    draw_text(out, font, &text, x + off, y + off, scale, edge);
    let letters: Vec<char> = text.chars().collect();
    let mut cx = x;
    for (i, ch) in letters.iter().enumerate() {
        let t = if letters.len() > 1 { i as f64 / (letters.len() - 1) as f64 } else { 0.0 };
        let tint = gradient_at(def.gradient, t).unwrap_or([1.0; 4]);
        cx += draw_text(out, font, &ch.to_string(), cx, y, scale, tint);
    }
    measure_text(&font.fnt, &text) * scale
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles_and_glyphs() {
        let f = title_badge("founder", None).unwrap();
        assert_eq!(f.text, "Founder");
        assert_eq!(f.def.rgba, Some([1.0, 0.784, 0.29, 1.0]));
        assert!(title_badge("nobody", None).is_none());
        assert_eq!(title_badge("warden", Some("Warden of Daggerfall")).unwrap().text, "Warden of Daggerfall");
        assert_eq!(title_badge("founder", Some("ignored")).unwrap().text, "Founder");
        // the vocabulary's order, never the wire's
        assert_eq!(glyph_marks(&["mod", "sprout", "bogus"]), "+#");
        assert_eq!(aura("dagonfire"), Some(("Dagon's Fire", "gatebreaker")));
        for g in GLYPHS {
            let c = g.mark.chars().next().unwrap() as u32;
            assert!((33..=126).contains(&c) && g.mark.len() == 1, "{} is outside the font", g.key);
        }
    }

    #[test]
    fn gradients() {
        let s = [[0.0, 0.0, 0.0, 1.0], [1.0, 1.0, 1.0, 1.0], [0.0, 0.5, 1.0, 1.0]];
        assert_eq!(gradient_at(&s, 0.0), Some(s[0]));
        assert_eq!(gradient_at(&s, 1.0), Some(s[2]));
        assert_eq!(gradient_at(&s, 0.25), Some([0.5, 0.5, 0.5, 1.0]));
        assert_eq!(gradient_at(&s, 9.0), Some(s[2]));
        assert_eq!(gradient_at(&[], 0.5), None);
        let sf = title_badge("shadowfang", None).unwrap();
        assert_eq!(sf.def.gradient.len(), 2);
        assert_eq!(bitmap_text("\u{2620} Ysolde II of House Hlaalu ×3"), "Ysolde II of House Hlaalu x3");
    }
}
