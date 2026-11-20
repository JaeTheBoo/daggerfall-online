//! Which song plays, ported from `src/systems/song/songManager.js` (DFU's SongManager.cs): the playlists in DFU's
//! order (a duplicate entry is a duplicate here too: it changes the odds), the place-to-environment rules, and the
//! manager that picks a song from the place, the clock and the weather each frame. Nothing here plays sound; the
//! manager answers which song should sound and queues play and stop commands for the player.

/// A playlist by name: two lists are the same list only when they are the same name, as DFU compares them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Playlist {
    Dungeon,
    DungeonFm,
    Sunny,
    SunnyFm,
    Cloudy,
    CloudyFm,
    Overcast,
    OvercastFm,
    Rain,
    RainFm,
    Snow,
    SnowFm,
    TempleGood,
    TempleNeutral,
    TempleBad,
    TempleGoodFm,
    TempleNeutralFm,
    TempleBadFm,
    Tavern,
    TavernFm,
    Night,
    NightFm,
    Castle,
    CastleFm,
    Court,
    CourtFm,
    Shop,
    ShopFm,
    MagesGuild,
    MagesGuildFm,
    Interior,
    InteriorFm,
    Knight,
    KnightFm,
    Palace,
    PalaceFm,
}

impl Playlist {
    /// The MIDI.BSA record names, in DFU's order.
    #[rustfmt::skip]
    pub fn songs(self) -> &'static [&'static str] {
        use Playlist::*;
        match self {
            Dungeon => &[
                "DUNGEON.HMI", "DUNGEON5.HMI", "DUNGEON6.HMI", "DUNGEON7.HMI", "DUNGEON8.HMI", "DUNGEON9.HMI",
                "GDNGN10.HMI", "GDNGN11.HMI", "GDUNGN4.HMI", "GDUNGN9.HMI", "04.HMI", "05.HMI", "07.HMI", "15.HMI",
                "28.HMI",
            ],
            DungeonFm => &[
                "FM_DNGN1.HMI", "FM_DNGN1.HMI", "FM_DNGN2.HMI", "FM_DNGN3.HMI", "FM_DNGN4.HMI", "FM_DNGN5.HMI",
                "FDNGN10.HMI", "FDNGN11.HMI", "FDUNGN4.HMI", "FDUNGN9.HMI", "04FM.HMI", "05FM.HMI", "07FM.HMI",
                "15FM.HMI", "15FM.HMI",
            ],
            Sunny => &["GDAY___D.HMI", "SWIMMING.HMI", "GSUNNY2.HMI", "SUNNYDAY.HMI", "02.HMI", "03.HMI", "22.HMI"],
            SunnyFm => &["FDAY___D.HMI", "FM_SWIM2.HMI", "FM_SUNNY.HMI", "02FM.HMI", "03FM.HMI", "22FM.HMI"],
            Cloudy => &[
                "GDAY___D.HMI", "SWIMMING.HMI", "GSUNNY2.HMI", "SUNNYDAY.HMI", "02.HMI", "03.HMI", "22.HMI", "29.HMI",
                "12.HMI",
            ],
            CloudyFm => &[
                "FDAY___D.HMI", "FM_SWIM2.HMI", "FM_SUNNY.HMI", "02FM.HMI", "03FM.HMI", "22FM.HMI", "29FM.HMI",
                "12FM.HMI",
            ],
            Overcast => &["29.HMI", "12.HMI", "13.HMI", "GPALAC.HMI", "OVERCAST.HMI"],
            OvercastFm => &["29FM.HMI", "12FM.HMI", "13FM.HMI", "FPALAC.HMI", "FMOVER_C.HMI"],
            Rain => &["OVERLONG.HMI", "RAINING.HMI", "08.HMI"],
            RainFm => &["FMOVER_C.HMI", "FM_RAIN.HMI", "08FM.HMI"],
            Snow => &["20.HMI", "GSNOW__B.HMI", "OVERSNOW.HMI", "SNOWING.HMI"],
            SnowFm => &["20FM.HMI", "FSNOW__B.HMI", "FMOVER_S.HMI"],
            TempleGood => &["GGOOD.HMI"],
            TempleNeutral => &["GNEUT.HMI"],
            TempleBad => &["GBAD.HMI"],
            TempleGoodFm => &["FGOOD.HMI"],
            TempleNeutralFm => &["FNEUT.HMI"],
            TempleBadFm => &["FBAD.HMI"],
            Tavern => &["SQUARE_2.HMI", "TAVERN.HMI", "FOLK1.HMI", "FOLK2.HMI", "FOLK3.HMI"],
            TavernFm => &["FM_SQR_2.HMI"],
            Night => &["10.HMI", "11.HMI", "GCURSE.HMI", "GEERIE.HMI", "GRUINS.HMI", "18.HMI", "21.HMI"],
            NightFm => &["11FM.HMI", "FCURSE.HMI", "FEERIE.HMI", "FRUINS.HMI", "18FM.HMI", "21FM.HMI"],
            Castle => &["GPALAC.HMI"],
            CastleFm => &["FPALAC.HMI"],
            Court => &["11.HMI"],
            CourtFm => &["11FM.HMI"],
            Shop => &["GSHOP.HMI"],
            ShopFm => &["FM_SQR_2.HMI"],
            MagesGuild => &["GMAGE_3.HMI", "MAGIC_2.HMI"],
            MagesGuildFm => &["FM_NITE3.HMI"],
            Interior => &["23.HMI"],
            InteriorFm => &["23FM.HMI"],
            Knight => &["17.HMI"],
            KnightFm => &["17FM.HMI"],
            Palace => &["06.HMI"],
            PalaceFm => &["06FM.HMI"],
        }
    }
}

/// DFU's PlayerMusicEnvironment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Environment {
    City,
    Wilderness,
    Castle,
    DungeonExterior,
    DungeonInterior,
    Graveyard,
    MagesGuild,
    FighterTrainers,
    Interior,
    Palace,
    Shop,
    Tavern,
    TempleGood,
    TempleNeutral,
    TempleBad,
}

impl Environment {
    /// The JS name (`MUSIC_ENV`'s values).
    pub fn parse(s: &str) -> Option<Self> {
        use Environment::*;
        Some(match s {
            "city" => City,
            "wilderness" => Wilderness,
            "castle" => Castle,
            "dungeonExterior" => DungeonExterior,
            "dungeonInterior" => DungeonInterior,
            "graveyard" => Graveyard,
            "magesGuild" => MagesGuild,
            "fighterTrainers" => FighterTrainers,
            "interior" => Interior,
            "palace" => Palace,
            "shop" => Shop,
            "tavern" => Tavern,
            "templeGood" => TempleGood,
            "templeNeutral" => TempleNeutral,
            "templeBad" => TempleBad,
            _ => return None,
        })
    }
}

/// UpdatePlayerMusicWeather's mapping: fog and ashfall play overcast's songs, thunder rain's, anything else sunny's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Weather {
    Sunny,
    Cloudy,
    Overcast,
    Rain,
    Snow,
}

impl Weather {
    /// The JS weather name, any case.
    pub fn parse(s: &str) -> Self {
        match s.to_ascii_lowercase().as_str() {
            "cloudy" => Self::Cloudy,
            "overcast" | "fog" | "ashfall" => Self::Overcast,
            "rain" | "thunder" => Self::Rain,
            "snow" => Self::Snow,
            _ => Self::Sunny,
        }
    }
}

/// DFRandom (DFU's classic generator): next = next * 1103515245 + 12345, rand = bits 16..30. Only the low 32 bits of
/// the state are ever seen, so a u32 is exact. A value, not the JS module's shared state: song choice seeds it anew.
pub struct DfRandom(u32);

impl DfRandom {
    pub fn srand(seed: u32) -> Self {
        Self(seed)
    }
    pub fn rand(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(1103515245).wrapping_add(12345);
        (self.0 >> 16) & 0x7fff
    }
}

/// How SelectCurrentSong picks from a list.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Pick {
    /// A fresh uniform roll in [0, 1) each time (the Mages Guild's unseeded `UnityEngine.Random`).
    Unseeded(f64),
    /// Taverns walk the list a day at a time.
    Tavern,
    /// Dungeons seed DFRandom with `dungeon_key`.
    Dungeon(u32),
    /// Everywhere else seeds DFRandom with the day.
    Day,
}

/// `selectSong`: the song's name and its index in the list, or `None` for an empty list. `game_days` wraps through u32
/// as C#'s cast does.
pub fn select_song(
    list: &'static [&'static str],
    game_days: i64,
    pick: Pick,
) -> Option<(&'static str, usize)> {
    if list.is_empty() {
        return None;
    }
    let n = list.len();
    let day = game_days as u32;
    let index = match pick {
        Pick::Unseeded(r) => ((r * n as f64).floor() as usize) % n,
        Pick::Tavern => day as usize % n,
        Pick::Dungeon(key) => DfRandom::srand(key).rand() as usize % n,
        Pick::Day if n > 1 => DfRandom::srand(day).rand() as usize % n,
        Pick::Day => 0,
    };
    Some((list[index], index))
}

/// The dungeon seed: `unknown2 ^ ((byte)region << 8)`.
pub fn dungeon_key(unknown2: i64, region: i64) -> u32 {
    ((unknown2 & 0xffff) ^ ((region & 0xff) << 8)) as u32
}

/// AssignPlaylist's outdoor arms: night overrides everything, then the weather picks the list.
pub fn outdoor_playlist(night: bool, weather: Weather, fm: bool) -> Playlist {
    use Playlist::*;
    let (gm, f) = if night {
        (Night, NightFm)
    } else {
        match weather {
            Weather::Cloudy => (Cloudy, CloudyFm),
            Weather::Overcast => (Overcast, OvercastFm),
            Weather::Rain => (Rain, RainFm),
            Weather::Snow => (Snow, SnowFm),
            Weather::Sunny => (Sunny, SunnyFm),
        }
    };
    if fm {
        f
    } else {
        gm
    }
}

/// AssignPlaylist, whole. Arrested comes first; a dungeon exterior and a graveyard take night songs at any hour.
/// `None` is any environment the JS does not name, which takes the interior's list (DFU's default arm).
pub fn playlist_for_environment(
    environment: Option<Environment>,
    arrested: bool,
    night: bool,
    weather: Weather,
    fm: bool,
) -> Playlist {
    use Environment as E;
    use Playlist::*;
    if arrested {
        return if fm { CourtFm } else { Court };
    }
    let (gm, f) = match environment {
        Some(E::City | E::Wilderness) => return outdoor_playlist(night, weather, fm),
        Some(E::Castle) => (Castle, CastleFm),
        Some(E::DungeonExterior | E::Graveyard) => (Night, NightFm),
        Some(E::DungeonInterior) => (Dungeon, DungeonFm),
        Some(E::MagesGuild) => (MagesGuild, MagesGuildFm),
        Some(E::FighterTrainers) => (Knight, KnightFm),
        Some(E::Palace) => (Palace, PalaceFm),
        Some(E::Shop) => (Shop, ShopFm),
        Some(E::Tavern) => (Tavern, TavernFm),
        Some(E::TempleGood) => (TempleGood, TempleGoodFm),
        Some(E::TempleNeutral) => (TempleNeutral, TempleNeutralFm),
        Some(E::TempleBad) => (TempleBad, TempleBadFm),
        Some(E::Interior) | None => (Interior, InteriorFm),
    };
    if fm {
        f
    } else {
        gm
    }
}

pub const MAGES_GUILD_FACTION: i64 = 40;
pub const FIGHTERS_GUILD_FACTION: i64 = 41;
const TEMPLE_FACTIONS: [i64; 8] = [0x52, 0x54, 0x58, 0x5c, 0x5e, 0x62, 0x6a, 0x24];
const GOD_FACTIONS: [i64; 8] = [0x15, 0x16, 0x18, 0x1a, 0x1b, 0x1d, 0x21, 0x23];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Alignment {
    Good,
    Neutral,
    Bad,
}

const TEMPLE_ALIGNMENTS: [Alignment; 8] = [
    Alignment::Good,    // Arkay
    Alignment::Bad,     // Z'en
    Alignment::Good,    // Mara
    Alignment::Neutral, // Akatosh
    Alignment::Bad,     // Julianos
    Alignment::Good,    // Dibella
    Alignment::Bad,     // Stendarr
    Alignment::Neutral, // Kynareth
];

/// GetTempleIndex: the faction id's low byte in the temple list, else in the god list.
pub fn temple_index(faction_id: i64) -> Option<usize> {
    let b = faction_id & 0xff;
    TEMPLE_FACTIONS
        .iter()
        .position(|&f| f == b)
        .or_else(|| GOD_FACTIONS.iter().position(|&f| f == b))
}

pub fn temple_alignment(faction_id: i64) -> Option<Alignment> {
    temple_index(faction_id).map(|i| TEMPLE_ALIGNMENTS[i])
}

/// The building types UpdatePlayerMusicEnvironment reads.
pub mod building {
    pub const ALCHEMIST: i64 = 0;
    pub const ARMORER: i64 = 2;
    pub const BANK: i64 = 3;
    pub const BOOKSELLER: i64 = 5;
    pub const CLOTHING_STORE: i64 = 6;
    pub const FURNITURE_STORE: i64 = 7;
    pub const GEM_STORE: i64 = 8;
    pub const GENERAL_STORE: i64 = 9;
    pub const LIBRARY: i64 = 10;
    pub const GUILD_HALL: i64 = 11;
    pub const PAWN_SHOP: i64 = 12;
    pub const WEAPON_SMITH: i64 = 13;
    pub const TEMPLE: i64 = 14;
    pub const TAVERN: i64 = 15;
    pub const PALACE: i64 = 16;
}

/// UpdatePlayerMusicEnvironment's building arm. `None` is DFU's no-op: a temple with no known god leaves the
/// environment as it was (see `hold_environment`).
pub fn environment_for_building(
    building_type: i64,
    faction_id: i64,
    alignment: Option<Alignment>,
) -> Option<Environment> {
    use building::*;
    Some(match building_type {
        ALCHEMIST | ARMORER | BANK | BOOKSELLER | CLOTHING_STORE | FURNITURE_STORE | GEM_STORE
        | GENERAL_STORE | LIBRARY | PAWN_SHOP | WEAPON_SMITH => Environment::Shop,
        TAVERN => Environment::Tavern,
        PALACE => Environment::Palace,
        GUILD_HALL if faction_id == MAGES_GUILD_FACTION => Environment::MagesGuild,
        GUILD_HALL => Environment::Interior,
        TEMPLE if faction_id == FIGHTERS_GUILD_FACTION => Environment::FighterTrainers,
        TEMPLE => match alignment? {
            Alignment::Good => Environment::TempleGood,
            Alignment::Neutral => Environment::TempleNeutral,
            Alignment::Bad => Environment::TempleBad,
        },
        _ => Environment::Interior,
    })
}

/// DFRegion.LocationTypes, the values the environment rule reads.
pub mod location {
    pub const TOWN_CITY: i64 = 0;
    pub const TOWN_HAMLET: i64 = 1;
    pub const TOWN_VILLAGE: i64 = 2;
    pub const HOME_FARMS: i64 = 3;
    pub const DUNGEON_LABYRINTH: i64 = 4;
    pub const RELIGION_TEMPLE: i64 = 5;
    pub const TAVERN: i64 = 6;
    pub const DUNGEON_KEEP: i64 = 7;
    pub const HOME_WEALTHY: i64 = 8;
    pub const RELIGION_CULT: i64 = 9;
    pub const DUNGEON_RUIN: i64 = 10;
    pub const HOME_POOR: i64 = 11;
    pub const GRAVEYARD: i64 = 12;
    pub const COVEN: i64 = 13;
    pub const HOME_YOUR_SHIPS: i64 = 14;
    pub const NONE: i64 = 0xffff;
}

/// Where the player stands, as UpdatePlayerMusicEnvironment reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Place {
    pub inside: bool,
    pub inside_dungeon: bool,
    pub inside_dungeon_castle: bool,
    pub in_location_rect: bool,
    pub location_type: i64,
    pub building_type: i64,
    pub faction_id: i64,
}

impl Default for Place {
    fn default() -> Self {
        Self {
            inside: false,
            inside_dungeon: false,
            inside_dungeon_castle: false,
            in_location_rect: false,
            location_type: location::NONE,
            building_type: -1,
            faction_id: 0,
        }
    }
}

/// `musicEnvironment`: exteriors first (outside a location's rect is wilderness), then dungeons, then buildings.
/// HomePoor sits with the dungeon exteriors, as DFU reads it. `None` is the temple no-op.
pub fn music_environment(p: &Place) -> Option<Environment> {
    use location::*;
    if !p.inside {
        if !p.in_location_rect {
            return Some(Environment::Wilderness);
        }
        return Some(match p.location_type {
            DUNGEON_KEEP | DUNGEON_LABYRINTH | DUNGEON_RUIN | COVEN | HOME_POOR => {
                Environment::DungeonExterior
            }
            GRAVEYARD => Environment::Graveyard,
            HOME_FARMS | HOME_WEALTHY | TAVERN | TOWN_CITY | TOWN_HAMLET | TOWN_VILLAGE
            | RELIGION_TEMPLE => Environment::City,
            _ => Environment::Wilderness,
        });
    }
    if p.inside_dungeon {
        return Some(if p.inside_dungeon_castle {
            Environment::Castle
        } else {
            Environment::DungeonInterior
        });
    }
    environment_for_building(
        p.building_type,
        p.faction_id,
        temple_alignment(p.faction_id),
    )
}

/// `holdEnvironment`: DFU's no-op leaves the previous environment standing (wilderness when there is none).
pub fn hold_environment(next: Option<Environment>, previous: Option<Environment>) -> Environment {
    next.or(previous).unwrap_or(Environment::Wilderness)
}

/// PlayerMusicContext: the six fields whose change re-evaluates the music, plus the dungeon seed it reads.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MusicContext {
    pub environment: Environment,
    pub weather: Weather,
    pub night: bool,
    pub game_days: i64,
    /// -1 is DFU's "no location".
    pub location_index: i64,
    pub arrested: bool,
    /// Not part of the comparison; read by the dungeon's song choice.
    pub dungeon_key: Option<u32>,
}

impl Default for MusicContext {
    fn default() -> Self {
        Self {
            environment: Environment::Wilderness,
            weather: Weather::Sunny,
            night: false,
            game_days: 0,
            location_index: -1,
            arrested: false,
            dungeon_key: None,
        }
    }
}

/// PlayerMusicContext.Equals.
pub fn context_equals(a: &MusicContext, b: &MusicContext) -> bool {
    a.environment == b.environment
        && a.weather == b.weather
        && a.night == b.night
        && a.game_days == b.game_days
        && a.location_index == b.location_index
        && a.arrested == b.arrested
}

/// What the manager asks of the player.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MusicCommand {
    Play(&'static str),
    Stop,
}

/// SongManager's UpdateSong and playback controls. Feed it a context each frame with `update`; it answers the song
/// that should sound and queues a command only when DFU would act. The JS player loops a song by itself, so the host
/// reports `song_ended` where DFU reads `!IsPlaying`.
pub struct SongManager {
    pub fm: bool,
    /// DFU's `playSong` flag.
    pub play_song: bool,
    pub current_playlist: Option<Playlist>,
    pub current_song: Option<&'static str>,
    pub current_song_index: usize,
    /// Commands for the player, oldest first; the host drains them.
    pub commands: Vec<MusicCommand>,
    random: Box<dyn FnMut() -> f64 + Send>,
    playing: Option<&'static str>,
    last: Option<MusicContext>,
    current: MusicContext,
}

impl SongManager {
    /// `random` is the unseeded roll in [0, 1) the Mages Guild's list takes.
    pub fn new(fm: bool, random: Box<dyn FnMut() -> f64 + Send>) -> Self {
        Self {
            fm,
            play_song: true,
            current_playlist: None,
            current_song: None,
            current_song_index: 0,
            commands: Vec::new(),
            random,
            playing: None,
            last: None,
            current: MusicContext::default(),
        }
    }

    /// One frame: the song now chosen, if any.
    pub fn update(&mut self, ctx: MusicContext, song_ended: bool) -> Option<&'static str> {
        self.current = ctx;
        if song_ended {
            self.playing = None;
        }
        let changed = self.last.is_none_or(|l| !context_equals(&ctx, &l));
        if changed || (song_ended && self.play_song) {
            let day_changed = self.last.is_none_or(|l| l.game_days != ctx.game_days);
            let location_changed = self
                .last
                .is_none_or(|l| l.location_index != ctx.location_index);
            let first = self.last.is_none();
            self.last = Some(ctx);
            let last_playlist = self.current_playlist;
            let list = playlist_for_environment(
                Some(ctx.environment),
                ctx.arrested,
                ctx.night,
                ctx.weather,
                self.fm,
            );
            self.current_playlist = Some(list);
            if Some(list) != last_playlist || day_changed || location_changed || first {
                self.play_another_song();
                return self.current_song;
            }
        }
        if song_ended {
            self.play_current_song(false);
        }
        self.current_song
    }

    /// SelectCurrentSong + PlayCurrentSong, the arm chosen by the environment.
    fn play_another_song(&mut self) {
        let Some(list) = self.current_playlist else {
            return;
        };
        let ctx = self.current;
        let pick = match ctx.environment {
            Environment::Tavern => Pick::Tavern,
            Environment::DungeonInterior => ctx.dungeon_key.map_or(Pick::Day, Pick::Dungeon),
            Environment::MagesGuild => Pick::Unseeded((self.random)()),
            _ => Pick::Day,
        };
        let Some((name, index)) = select_song(list.songs(), ctx.game_days, pick) else {
            return;
        };
        self.current_song = Some(name);
        self.current_song_index = index;
        self.play_current_song(false);
    }

    /// PlayCurrentSong: re-issuing the song already playing does not restart it, unless forced.
    fn play_current_song(&mut self, force: bool) {
        let Some(song) = self.current_song else {
            return;
        };
        if !force && (self.playing == Some(song) || !self.play_song) {
            return;
        }
        self.playing = Some(song);
        self.commands.push(MusicCommand::Play(song));
    }

    pub fn start_playing(&mut self) {
        self.play_song = true;
        self.playing = None;
        self.play_current_song(true);
    }

    pub fn stop_playing(&mut self) {
        self.play_song = false;
        self.playing = None;
        self.commands.push(MusicCommand::Stop);
    }

    pub fn toggle_play(&mut self) {
        if self.play_song {
            self.stop_playing();
        } else {
            self.start_playing();
        }
    }

    /// PlayNextSong: wraps at the end.
    pub fn play_next_song(&mut self) {
        let Some(list) = self
            .current_playlist
            .map(Playlist::songs)
            .filter(|l| !l.is_empty())
        else {
            return;
        };
        self.current_song_index += 1;
        if self.current_song_index >= list.len() {
            self.current_song_index = 0;
        }
        self.current_song = Some(list[self.current_song_index]);
        self.play_current_song(false);
    }

    /// PlayPreviousSong: wraps at the start.
    pub fn play_previous_song(&mut self) {
        let Some(list) = self
            .current_playlist
            .map(Playlist::songs)
            .filter(|l| !l.is_empty())
        else {
            return;
        };
        self.current_song_index = self
            .current_song_index
            .checked_sub(1)
            .unwrap_or(list.len() - 1);
        self.current_song = Some(list[self.current_song_index]);
        self.play_current_song(false);
    }
}
