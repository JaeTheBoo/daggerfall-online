//! What the town says (`src/systems/livingWorld/lines.js`): the scripts two or three residents say when they meet,
//! a traveller's word to the player, the street's incidents and small voices, and the town's news. A script is a
//! dialogue: its opener says the even lines and the others answer in turn. A line's `{token}`s are filled where and
//! when it is said (`fill_line`), each with its fallback when the reader has nothing for it.
//!
//! The tables the JS reads through the text core (`t(key, english)`, called with no arguments) hold its English as
//! the text core answers it; the locale tables are not here.

use crate::jstext::{is_js_space, trim};
use crate::lw_seed::SeededRng;
use dfo_sheet::js::number_to_string;

/// A script: its lines, the opener's first.
pub type Script = &'static [&'static str];
/// The scripts that fit one kind of meeting.
pub type Pool = &'static [Script];
/// Single lines: greetings, cries, songs.
pub type Words = &'static [&'static str];
/// A table by key, in the JS object's own key order.
pub type Keyed<T> = &'static [(&'static str, T)];

/// One line of a street incident: who says it (`a` the one who begins it, `b` the one it is put to, `g` the watch
/// stepping in), and whether it is shouted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StirLine {
    pub by: char,
    pub text: &'static str,
    pub loud: bool,
}

const fn l(by: char, text: &'static str, loud: bool) -> StirLine {
    StirLine { by, text, loud }
}

/// An incident's script.
pub type Act = &'static [StirLine];
/// The scripts of one kind of incident.
pub type Acts = &'static [Act];

/// The entry under `key`, if the table has one.
pub fn keyed<T: Copy>(table: Keyed<T>, key: &str) -> Option<T> {
    table.iter().find(|(k, _)| *k == key).map(|(_, v)| *v)
}

/// A minstrel plays a song every this many minutes of the clock.
pub const MINSTREL_EVERY_MIN: f64 = 4.0;
/// A song's line stays up this many minutes of the clock.
pub const MINSTREL_UP_MIN: f64 = 1.5;
/// The days a week a chapter's news is told in its town.
pub const CHAPTER_NEWS_DAYS: u32 = 2;
/// The days a week a town's trade is told.
pub const TOWN_ECON_NEWS_DAYS: u32 = 3;
/// Of a meeting with news to tell, the share that tells it.
pub const NEWS_SHARE: f64 = 0.4;
/// Of the news told, the share that is word carried in from the towns about.
pub const CARRIED_SHARE: f64 = 0.3;

/// `minstrelLine(res, t, ctx)`: the minstrel `id`'s song at minute `t`, or `None` between songs.
pub fn minstrel_line(id: &str, t: f64, ctx: &[(&str, &str)]) -> Option<String> {
    let k = (t / MINSTREL_EVERY_MIN).floor();
    if t - k * MINSTREL_EVERY_MIN >= MINSTREL_UP_MIN {
        return None;
    }
    // FNV-1a over each code point's first UTF-16 unit, as `for (const c of s) c.charCodeAt(0)` reads it
    let mut h: u32 = 2166136261;
    for c in format!("{id}:{}", number_to_string(k)).chars() {
        let mut units = [0u16; 2];
        let first = c.encode_utf16(&mut units)[0];
        h = (h ^ u32::from(first)).wrapping_mul(16777619);
    }
    let song = MINSTREL_SONGS.get(h as usize % MINSTREL_SONGS.len())?;
    Some(fill_line(song, ctx))
}

/// `watchBand(rep, known)`: the watch's word for a player's legal standing in the town's region.
pub fn watch_band(rep: f64, known: bool) -> &'static str {
    if known {
        "known"
    } else if rep > 40.0 {
        "honoured"
    } else if rep > 10.0 {
        "respected"
    } else if rep >= 0.0 {
        "citizen"
    } else {
        "watched"
    }
}

/// One item of a town's news, as the census hands it in: its `kind` (`driven`, `won`, `fled`, `fell`, `robbed`,
/// `slain`, `died`, `killed`, `home`, `routed`, `held`, or a house's, chapter's or trade's band), what it is of, and
/// the words that fill its script.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NewsItem {
    pub kind: String,
    pub dive: bool,
    pub helped: bool,
    pub seen: bool,
    pub sea: bool,
    pub watch: bool,
    pub kin: bool,
    pub chapter: bool,
    pub econ: bool,
    /// Word carried in from another town.
    pub carried: bool,
    pub who: String,
    pub foe: String,
    pub place: String,
    pub house: Option<String>,
    pub guild: Option<String>,
    pub from: Option<String>,
}

/// A news item told, and the script it is told in.
#[derive(Clone, Debug, PartialEq)]
pub struct Told {
    pub item: NewsItem,
    pub script: Vec<&'static str>,
}

/// `newsPool(item)`: the scripts a news item is told in.
fn news_pool(item: &NewsItem) -> Option<Pool> {
    let k = item.kind.as_str();
    if item.kin {
        return keyed(KIN_NEWS, k);
    }
    if item.chapter {
        return keyed(CHAPTER_EVENT_NEWS, k).or_else(|| keyed(CHAPTER_NEWS, k));
    }
    if item.econ {
        return keyed(TOWN_ECON_NEWS, k);
    }
    match k {
        "slain" => keyed(SLAIN_NEWS, if item.seen { "seen" } else { "unseen" }),
        "died" => Some(DIED_NEWS),
        "killed" => keyed(KILLED_NEWS, if item.watch { "watch" } else { "town" }),
        "home" => Some(HOME_NEWS),
        "routed" => Some(ROUTED_NEWS),
        "held" => Some(HELD_NEWS),
        _ => match keyed(HELPED_NEWS, k) {
            Some(p) if item.helped => Some(p),
            _ if item.sea => keyed(SEA_NEWS, k),
            _ => keyed(if item.dive { DIVE_NEWS } else { ROAD_NEWS }, k),
        },
    }
}

/// `newsScript(seed, news)`: a meeting's news, if it tells one, and its script.
pub fn news_script(seed: u32, news: &[NewsItem]) -> Option<Told> {
    if news.is_empty() {
        return None;
    }
    let mut rng = SeededRng::new(seed ^ 0x4e455753); // 'NEWS'
    if rng.next_f64() >= NEWS_SHARE {
        return None;
    }
    let carried: Vec<&NewsItem> = news.iter().filter(|n| n.carried).collect();
    let own: Vec<&NewsItem> =
        if carried.is_empty() { news.iter().collect() } else { news.iter().filter(|n| !n.carried).collect() };
    let list =
        if !carried.is_empty() && (own.is_empty() || SeededRng::new(seed ^ 0x43415252).next_f64() < CARRIED_SHARE) {
            carried
        } else {
            own
        };
    if list.is_empty() {
        return None;
    }
    let item = *list.get((rng.next_f64() * list.len() as f64).floor() as usize)?;
    let pool = news_pool(item)?;
    let script = *pool.get((rng.next_f64() * pool.len() as f64).floor() as usize)?;
    let script = if item.carried {
        let o = (rng.next_f64() * CARRIED_OPENERS.len() as f64).floor() as usize;
        let mut lines = vec![*CARRIED_OPENERS.get(o)?];
        lines.extend_from_slice(script);
        lines
    } else {
        script.to_vec()
    };
    Some(Told { item: item.clone(), script })
}

/// The foes' names a rule does not make many of.
const FOE_PLURALS: Keyed<&str> = &[
    ("Werewolf", "Werewolves"),
    ("Wereboar", "Wereboars"),
    ("Thief", "Thieves"),
    ("Slaughterfish", "Slaughterfish"),
    ("Dreugh", "Dreugh"),
    ("Lich", "Liches"),
    ("Ancient Lich", "Ancient Liches"),
];

fn is_vowel(c: char) -> bool {
    matches!(c.to_ascii_lowercase(), 'a' | 'e' | 'i' | 'o' | 'u')
}

/// `foeWord(name, n)`: a foe's word for the town's talk: many ("Orcs", "Harpies") or one ("a Giant", "an Imp").
pub fn foe_word(name: &str, n: f64) -> String {
    let w = match trim(name) {
        "" => "foe",
        w => w,
    };
    if n == 1.0 {
        let an = w.chars().next().is_some_and(is_vowel);
        return format!("{} {w}", if an { "an" } else { "a" });
    }
    if let Some(p) = keyed(FOE_PLURALS, w) {
        return p.to_string();
    }
    if w.ends_with("Daedra") {
        return w.to_string();
    }
    let mut back = w.chars().rev();
    let last = back.next().map(|c| c.to_ascii_lowercase());
    let before = back.next();
    if last == Some('y') && before.is_some_and(|c| !is_vowel(c)) {
        return format!("{}ies", &w[..w.len() - 1]);
    }
    let lower = w.to_ascii_lowercase();
    if ["s", "sh", "ch", "x"].iter().any(|e| lower.ends_with(e)) {
        return format!("{w}es");
    }
    format!("{w}s")
}

/// `fillLine(text, ctx)`: a line with its `{token}`s filled from `ctx` (an empty value is none), else each token's
/// fallback. A token that opens a sentence, the line's first or after a stop and a space, opens it with a capital.
pub fn fill_line(text: &str, ctx: &[(&str, &str)]) -> String {
    let word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    let mut at = 0;
    while let Some(open) = rest.find('{') {
        let after = &rest[open + 1..];
        let len = after.find(|c: char| !word(c)).unwrap_or(after.len());
        if len == 0 || !after[len..].starts_with('}') {
            out.push_str(&rest[..open + 1]);
            at += open + 1;
            rest = after;
            continue;
        }
        out.push_str(&rest[..open]);
        let start = at + open;
        let k = &after[..len];
        let s = match ctx.iter().find(|(key, _)| *key == k) {
            Some((_, v)) if !v.is_empty() => v,
            _ => keyed(TOKEN_FALLBACK, k).unwrap_or(""),
        };
        if start == 0 || opens_sentence(&text[..start]) {
            let mut cs = s.chars();
            match cs.next() {
                // a character outside the BMP is two units: JS's `charAt(0)` is half of it and stays as it is
                Some(c) if c.len_utf16() == 1 => {
                    out.extend(c.to_uppercase());
                    out.push_str(cs.as_str());
                }
                _ => out.push_str(s),
            }
        } else {
            out.push_str(s);
        }
        at = start + len + 2;
        rest = &after[len + 1..];
    }
    out.push_str(rest);
    out
}

/// `/[.?!]\s$/`: the text before ends a sentence and a space.
fn opens_sentence(before: &str) -> bool {
    let mut back = before.chars().rev();
    back.next().is_some_and(is_js_space) && back.next().is_some_and(|c| matches!(c, '.' | '?' | '!'))
}

/// `roomKindOf(type)`: a building's kind for its talk (`ROOM_TALKS`), by its BUILDING_TYPES number.
pub fn room_kind_of(building_type: f64) -> Option<&'static str> {
    const SHOP_ROOMS: [f64; 11] = [0.0, 2.0, 3.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 12.0, 13.0];
    match building_type {
        15.0 => Some("tavern"),
        14.0 => Some("temple"),
        11.0 => Some("guild"),
        16.0 => Some("palace"),
        t if (17.0..=22.0).contains(&t) => Some("home"),
        t if SHOP_ROOMS.contains(&t) => Some("shop"),
        _ => None,
    }
}

/// `firstNameOf(name)`: a resident's first name (the walkers' full name is "First Surname").
pub fn first_name_of(name: &str) -> &str {
    name.split(' ').next().unwrap_or("")
}

/// What `pick_script` draws for: the speakers' trades, the reader's weather word, the hour, a party's road talk
/// (`walk` or `camp`) and the room's kind inside.
#[derive(Clone, Debug)]
pub struct ScriptAsk<'a> {
    pub jobs: &'a [&'a str],
    pub weather: Option<&'a str>,
    pub hour: f64,
    pub road: Option<&'a str>,
    pub room: Option<&'a str>,
}

impl Default for ScriptAsk<'_> {
    fn default() -> Self {
        ScriptAsk { jobs: &[], weather: None, hour: 12.0, road: None, room: None }
    }
}

/// `pickScript(seed, o)`: a script for two or three speakers, drawn on `seed` over the pools that fit.
pub fn pick_script(seed: u32, o: &ScriptAsk) -> Script {
    let mut rng = SeededRng::new(seed);
    let some = |v: Option<&str>| v.filter(|s| !s.is_empty()).map(str::to_owned);
    let road = some(o.road);
    let mut pools: Vec<Pool> = match road.as_deref() {
        Some("camp") => vec![CAMP_TALKS; 3],
        Some("walk") => vec![ROAD_TALKS; 3],
        _ => vec![TOWN_TALKS; 2],
    };
    let own = match (&road, some(o.room)) {
        (None, Some(room)) => keyed(ROOM_TALKS, &room),
        _ => None,
    };
    if let Some(own) = own {
        pools.splice(0..1, [own, own]);
    }
    let mut seen: Vec<&str> = Vec::new();
    for j in o.jobs {
        if !seen.contains(j) {
            seen.push(j);
            if let Some(p) = keyed(JOB_TALKS, j) {
                pools.push(p);
            }
        }
    }
    if let Some(w) = some(o.weather).and_then(|w| keyed(WEATHER_TALKS, &w)) {
        pools.push(w);
    }
    let h = o.hour;
    let street = road.is_none() && own.is_none();
    if street && h >= 5.0 && h < 11.0 {
        pools.push(MORNING_TALKS);
    }
    if street && h >= 8.0 && h < 18.0 {
        pools.push(DAY_TALKS);
    }
    if road.is_none() && h >= 18.0 && h < 23.0 {
        pools.push(EVENING_TALKS);
    }
    if road.is_none() && (h >= 23.0 || h < 5.0) {
        pools.push(NIGHT_TALKS);
        pools.push(NIGHT_TALKS);
    }
    let pool = pools[(rng.next_f64() * pools.len() as f64).floor() as usize];
    pool[(rng.next_f64() * pool.len() as f64).floor() as usize]
}

// ─── THE TABLES ───────────────────────────────────────────────────────────────────────────────────────────────────────
// Written out from src/systems/livingWorld/lines.js; conformance/society_lines.fixture.mjs holds every one to the JS.

/// Any two of the town, any hour.
pub const TOWN_TALKS: Pool = &[
    &["Did you hear about the miller's daughter?", "Everyone's heard. Twice.", "Then you'll hear it a third time."],
    &["Prices are up again.", "They're always up again.", "Not my wages."],
    &["They say the Underking walks again.", "They've said that since my grandfather's day."],
    &["Seen the new faces at the tavern?", "Adventurers. They'll be gone by the week's end.", "Or dead."],
    &["The roads are bad this season.", "The roads are bad every season."],
    &["How's your mother, {b}?", "Still telling me I married wrong.", "So, well, then."],
    &["Taxes again. The court at {region} must eat gold.", "And drink it, by the look of the castle."],
    &[
        "I hear the Orcs of Orsinium want a kingdom of their own.",
        "Let them have it, if it keeps them in the mountains.",
    ],
    &["Wayrest or Sentinel, which would you pick?", "Neither. {town} suits me.", "Liar."],
    &["There was a light in the old ruins last night.", "Brigands.", "Or worse."],
    &["My knee says rain.", "Your knee said rain yesterday.", "And was it wrong? Wait."],
    &["You owe me three septims.", "Two. You ate half the pie."],
    &["They hanged a thief in {place} last week.", "Only one? Then they caught the slow one."],
    &["Heard the Emperor's men passed through {place}.", "Looking for something, no doubt.", "They always are."],
    &["Do you ever think of leaving {town}?", "Every morning. Then I have breakfast."],
    &["The well water tastes of iron.", "Better than tasting of what's in the river."],
    &["Someone's been stealing hens on the east side.", "Foxes.", "Foxes don't leave boot prints."],
    &["Did the courier come?", "Came and went. Nothing for you.", "There never is."],
    &["I saw a wolf at the edge of town.", "In daylight?", "Bold as a tax collector."],
    &["Mind the cart ruts by the gate.", "Broke a wheel there myself, last spring."],
    &["That adventurer paid in gold. Real gold.", "Then count your fingers too."],
    &["They say there's a vampire in {place}.", "They say a lot in {place}."],
    &["Have you been to the temple lately?", "The gods know where I live.", "That's what worries me."],
];
pub const JOB_TALKS: Keyed<Pool> = &[
    (
        "keeper",
        &[
            &["Business is slow.", "Lower your prices.", "Raise my hopes, you mean."],
            &["A fellow tried to sell me a \"Daedric\" dagger.", "Painted iron?", "Painted badly."],
            &["Stock came in from {place} at last.", "Half of it broken, I'll wager.", "Only a third."],
        ],
    ),
    (
        "smith",
        &[
            &["Good iron's dear this year.", "The mines in the hills went quiet.", "Something in them, I hear."],
            &["My arm aches from the hammer.", "That's the trade.", "That's the trade, and the trade aches."],
            &["An adventurer wanted a sword by dawn.", "Did you make it?", "I made him a promise."],
        ],
    ),
    (
        "clerk",
        &[
            &["The Bank had a run on letters of credit.", "Someone's nervous.", "Everyone's nervous."],
            &["The ledgers won't balance.", "Whose fault is that?", "Mine, unless I find someone else's."],
            &["Another letter from the court.", "Good news?", "Is there ever?"],
        ],
    ),
    (
        "scholar",
        &[
            &["I found a book on the Dwemer today.", "Any good?", "Missing the last chapter. Typical."],
            &["The library's copy of the Annals is missing a page.", "Which page?", "The one I needed."],
            &["Do you read Old Bretic?", "Badly.", "Then better than the man who wrote it."],
        ],
    ),
    (
        "priest",
        &[
            &["Will we see you at prayers, {b}?", "If my work allows.", "Then the gods will make it allow."],
            &["The offerings were thin this week.", "So are the people."],
            &["Someone left flowers at the altar.", "For which god?", "For all of them. Hedging."],
        ],
    ),
    (
        "guard",
        &[
            &["Quiet watch?", "Too quiet. I don't trust it."],
            &["Caught a cutpurse by the market.", "Only one?", "Only one that ran slow enough."],
            &["Keep your eyes on the gate tonight.", "Something wrong?", "Something always is."],
            &["Captain wants the north wall walked twice.", "Captain doesn't walk it."],
        ],
    ),
    (
        "farmer",
        &[
            &["Field's too wet to plow.", "Last year it was too dry.", "There's no pleasing it."],
            &["Lost two sheep to wolves.", "Only two?", "Two I could find."],
            &["Barley's coming in well.", "Don't say it aloud. The gods listen."],
        ],
    ),
    (
        "fisher",
        &[
            &["Nets came up empty.", "Slaughterfish took them again?", "Took the nets too."],
            &["Saw a ship on fire out past the point.", "Pirates?", "Or a careless cook."],
        ],
    ),
    (
        "sailor",
        &[
            &["When do you ship out?", "When the captain sobers.", "So never."],
            &["Heard of a wreck off the coast. Cargo and all.", "And the crew?", "Nobody asks about the crew."],
        ],
    ),
    (
        "innkeeper",
        &[
            &["Full house tonight.", "Full of what?", "Trouble, mostly."],
            &["Someone broke a bench last night.", "Adventurers?", "An adventurer. Over another adventurer."],
        ],
    ),
    (
        "server",
        &[
            &["My feet are on fire.", "Then stop running from table to table.", "Tell that to the tables."],
            &[
                "The table by the window wants another round.",
                "They wanted one an hour ago.",
                "They want one every hour.",
            ],
            &["Somebody left a tip.", "A real one?", "A button. But a nice button."],
        ],
    ),
    (
        "merchant",
        &[
            &["I'm taking a load to {place}.", "Take guards.", "I take guards. Guards take my profit."],
            &[
                "The road to {place} cost me a wheel and two days.",
                "And the goods?",
                "The goods arrived. My temper didn't.",
            ],
            &["Silk from Sentinel fetches double here.", "If you live to sell it."],
        ],
    ),
    (
        "mercenary",
        &[
            &[
                "Any work going?",
                "A merchant wants blades for the road to {place}. Paying, barely.",
                "Barely is better than nothing.",
            ],
            &["I've guarded worse.", "You've guarded better?", "Once. He paid in wine."],
        ],
    ),
    (
        "adventurer",
        &[
            &["There's a crypt west of here nobody's cleared.", "Nobody's come back from it, you mean."],
            &["Found a ring in the last ruin.", "Magic?", "It made my finger green. That's something."],
            &[
                "Next time, you take the first door.",
                "I took the first door last time.",
                "And you're still alive. Lucky door.",
            ],
            &[
                "Skeletons, three of them, and one with a crown.",
                "Did you take the crown?",
                "I took my legs out of there.",
            ],
        ],
    ),
    (
        "beggar",
        &[
            &["Spare a coin?", "For you? I've none to spare for me."],
            &["Kind folk today?", "Kind enough to look the other way."],
            &["A lady gave me a whole septim.", "Spend it before someone takes it off you."],
        ],
    ),
    (
        "courtier",
        &[
            &["The court is all whispers this week.", "About what?", "If I knew, they wouldn't be whispers."],
            &["Did you see what she wore to court?", "Everyone saw. That was the point."],
            &["The steward is in a temper.", "Again?", "Still."],
        ],
    ),
    (
        "pilgrim",
        &[
            &["I walk to the temple at {place} after the harvest.", "Pray for my knees while you're there."],
            &["How far to the shrine?", "Further than your feet would like.", "Then my feet will learn."],
            &["I've walked since the new moon.", "And?", "And I'm not there yet."],
        ],
    ),
    (
        "labourer",
        &[
            &["Hauled stone since dawn.", "For the castle?", "For a man who calls himself a castle."],
            &["My back's not what it was.", "Neither is the pay."],
            &["The foreman wants the wall done by the week's end.", "Which week?", "He didn't say. That's the worry."],
            &["Dug a ditch, then filled it in again.", "Why?", "His lordship changed his mind."],
            &["Carted timber to the docks all morning.", "Any coin in it?", "Splinters, mostly."],
            &["There's work on the bridge, they say.", "There's always work. It's the pay that's scarce."],
        ],
    ),
    (
        "homemaker",
        &[
            &["The baker's bread is getting smaller.", "And his prices bigger.", "Funny how that works."],
            &["The little ones have the fever again.", "All of them?", "All of them. And the dog."],
            &["The well's running low.", "Then it's the queue at dawn again.", "Like every summer."],
            &["Have you seen the price of salt?", "I've seen it. I'm still getting over it."],
            &["The shutter's mended, they swore.", "And is it?", "With string."],
            &["The washing won't dry in this damp.", "Hang it by the fire.", "And have it smell of smoke for a week."],
        ],
    ),
];
pub const WEATHER_TALKS: Keyed<Pool> = &[
    (
        "rain",
        &[
            &["Wet again.", "Good for the crops.", "Bad for my roof."],
            &["This rain will never stop.", "It will. Then it'll snow."],
        ],
    ),
    ("thunder", &[&["Hear that thunder?", "Gods are arguing again."]]),
    ("snow", &[&["Snow already.", "Fetch the firewood while you can still find it."]]),
    ("fog", &[&["Can't see the end of the street.", "Then nobody can see you either. Hurry home."]]),
    ("sunny", &[&["Warm today.", "Enjoy it. It never lasts."]]),
];
pub const MORNING_TALKS: Pool = &[
    &["Morning, {b}.", "Is it? I hadn't noticed."],
    &["Up early, {b}?", "Never went to bed.", "It shows."],
    &["The first bread of the day's out.", "I can smell it from here."],
    &["Cold this morning.", "It'll warm up.", "You say that every morning."],
    &["Sleep well?", "The neighbors had other ideas."],
    &[
        "The cock's been crowing since before light.",
        "Somebody should have words with it.",
        "Somebody should have it for supper.",
    ],
    &["Dew on everything.", "It'll burn off by noon."],
    &["You're out early, {b}.", "The day won't wait for me.", "It's waited for you before."],
    &["Did you hear the bells for morning prayers?", "Heard them. Slept through them."],
];
pub const DAY_TALKS: Pool = &[
    &["Fine day.", "For now."],
    &["Busy in the market today.", "Busy with lookers. Not buyers."],
    &["Half the day gone already.", "And nothing to show for it.", "Speak for yourself."],
    &["The sun's high.", "And my work's low. I'll call that fair."],
    &["Have you eaten?", "Not since breakfast.", "Then eat before you fall over."],
    &["Look at the crowd today.", "Must be a ship in.", "Or a hanging."],
    &["Going to the market, {b}?", "If my purse lets me."],
    &["Too warm to work.", "Too poor not to."],
    &["The street's full of carts again.", "Somebody's getting rich.", "Not us."],
];
pub const EVENING_TALKS: Pool = &[
    &["Long day.", "They're all long.", "This one longer."],
    &["One for the road at the tavern?", "One. Then two. Then the road forgets us."],
    &["Lock your door tonight.", "I always do.", "Lock it twice."],
    &["Supper's waiting.", "Then don't keep it waiting on my account."],
    &["They're lighting the lamps.", "And filling the taverns.", "Same thing, really."],
    &["The sun goes down early these days.", "So do I."],
    &["Coming to the tavern, {b}?", "One cup.", "It's never one cup."],
];
pub const NIGHT_TALKS: Pool = &[
    &["Shouldn't you be abed?", "Shouldn't you?"],
    &["Did you hear something?", "Just the wind.", "...I hope."],
    &["Late to be out.", "Late to be asking."],
    &["The watch is about.", "Good. Then I can sleep.", "You never sleep."],
    &["Can't sleep?", "Not with that dog barking."],
];
pub const LIVING_KEEPSAKE: Pool = &[
    &["This is {who}'s.", "You found {who}? Down there?", "We had given up hope of anything coming home. Thank you."],
    &[
        "Where did you get this?",
        "...So that is where {who} lies.",
        "Thank you for bringing it home. We will not forget it.",
    ],
    &["{who}'s. I would know it anywhere.", "You are welcome in this house, {player}. Always."],
];
pub const ROOM_TALKS: Keyed<Pool> = &[
    (
        "tavern",
        &[
            &["Another round?", "If you're buying.", "I'm always buying. That's the trouble."],
            &["This ale's been watered.", "Then drink twice as much. Same effect."],
            &["Who's the stranger by the door?", "Don't stare, {a}.", "I wasn't staring. I was wondering."],
            &["Sing us the one about the miller and the Daedra.", "Not before my third cup."],
            &["The stew's better tonight.", "It's the same stew. You're hungrier."],
            &["A septim on the dice?", "You still owe me from the last throw.", "Then double or nothing."],
            &["To {town}!", "To {town}. Gods help it."],
            &["Keep your voice down. The walls listen.", "Walls? In here it's the serving girl."],
            &[
                "They say a dragon was seen over {region}.",
                "They say that after the fourth cup in every tavern in the land.",
            ],
            &["Is that seat taken?", "It is now. Sit, {a}."],
        ],
    ),
    (
        "temple",
        &[
            &["Have you made your offering?", "Twice this week. The gods have dear tastes."],
            &["Pray for me, {b}.", "I already do. You need it."],
            &["The sermon ran long.", "Sin was up this month, I suppose."],
            &["Do you think they hear us?", "Someone does. I hope it's them."],
            &["Hush. This is a holy place.", "I was only whispering.", "Whisper softer."],
            &["I lit a candle for my father.", "He'd have liked that.", "He'd have called it a waste of tallow."],
            &["A blessing before the road, {b}?", "It couldn't hurt.", "Not more than the road will."],
        ],
    ),
    (
        "shop",
        &[
            &["Is that the real price?", "For you, {a}? The real price and a little."],
            &["Look at the work on this.", "Look at the price on it.", "I am. That's why I said look at the work."],
            &["Do they have it in another color?", "You always ask that.", "And they never do."],
            &["I need a new one. Mine broke.", "Again? What do you do with them?"],
            &[
                "The last one I bought here fell apart in a week.",
                "Then buy the dearer one.",
                "That's what they want you to say.",
            ],
            &["Just looking.", "That's what you said yesterday."],
        ],
    ),
    (
        "guild",
        &[
            &["Have you paid your dues?", "Paid them. Regretted them.", "Same as every month, then."],
            &["There's a new contract on the board.", "Dangerous?", "Well paid. The same thing."],
            &["The guildmaster wants a word with you.", "A good word or a bad one?", "With her it's hard to tell."],
            &["Who's the new recruit?", "Keen. Too keen.", "We were all too keen once."],
            &["I hear they're poaching our members in {region}.", "Let them. We keep the good ones."],
            &["Been practicing, {b}?", "Every day.", "It shows. A little."],
        ],
    ),
    (
        "palace",
        &[
            &["Has the court sat yet?", "Not yet. They're still deciding who sits where."],
            &["Mind what you say near the steward.", "I mind what I say near everyone, {a}."],
            &["The envoy's still waiting.", "Let him wait. It's good for envoys."],
            &["New tapestries.", "Paid for out of the taxes, no doubt.", "Hush."],
            &["Who has the ear of the court these days?", "Whoever spoke last."],
        ],
    ),
    (
        "home",
        &[
            &["Did you bank the fire?", "I banked it. You never trust me with the fire."],
            &["What's for supper?", "The same as yesterday.", "Good. I liked yesterday."],
            &["The roof's leaking again.", "I'll see to it.", "You said that last spring."],
            &["Wipe your boots, {b}.", "I did.", "Wipe them again."],
            &["Your sister wrote.", "Asking for money?", "Asking after you. And money."],
            &["Come and sit by the fire.", "In a moment.", "Your moments last an hour."],
        ],
    ),
];
pub const ROAD_TALKS: Pool = &[
    &["How far to {place}?", "Two days, if the weather holds.", "It never holds."],
    &["My feet are bleeding.", "Walk on the grass, it's softer.", "Then the snakes get me."],
    &["Keep your eyes on the treeline.", "Bandits?", "Or worse."],
    &["This road used to be safer.", "Every road used to be safer."],
    &["Smell that? Rain coming.", "Then we camp early."],
    &["Did you pack the salt pork?", "I thought you did.", "Wonderful."],
    &["We'll make {place} by nightfall.", "You said that yesterday."],
    &["Sing something.", "Not unless you want the wolves to come running."],
    &["Mind the wheel ruts.", "I see them.", "You saw the last one too."],
    &["Is that smoke ahead?", "A farmstead, I hope.", "Let's hope it's only a farmstead."],
    &["Back home they'll be at the tavern by now.", "And we'll be in a ditch. Keep walking."],
];
pub const CAMP_TALKS: Pool = &[
    &["I'll take first watch.", "Wake me if anything moves.", "Everything moves out here."],
    &["Pass the bread.", "There's no bread.", "Then pass whatever there is."],
    &["Hear that howling?", "Far off. Keep the fire high."],
    &["Tell the one about the Wayrest sewer.", "Not again.", "Again!"],
    &["Stars are bright tonight.", "Good for walking, bad for hiding."],
    &["My grandmother said the dead walk on nights like this.", "Your grandmother said a lot of things."],
    &["Get some sleep. Long road tomorrow.", "Every road is a long road."],
];
pub const ROAD_PASS_SCRIPTS: Pool = &[
    &["Road's clear behind us.", "And ahead of us. Safe travels."],
    &["Far to go?", "Far enough. Yourselves?"],
    &["Weather's turning, friend.", "We'll make the next town before it does."],
    &["Gods keep you.", "And you."],
    &["Mind the bridge, the planks are rotten.", "Thanks for the word."],
    &["Is the inn still open past the ford?", "It was last week."],
];
pub const ROAD_PASS_WARNINGS: Pool = &[
    &["Watch yourselves - {foe} back the way we came.", "We'll keep our eyes open."],
    &["{foe} on the road behind us. We lost time to them.", "Then we'll go careful."],
];
pub const BAND_WARNINGS: Words = &[
    "Mind yourself - {band} keep a camp off this road.",
    "They say {band} hide out near here. Keep your purse close.",
    "Watch the trees. {band} have a camp somewhere about.",
];
pub const MINSTREL_SONGS: Words = &[
    "♪ The Lusty Argonian Maid, she sang it to the moon... ♪",
    "♪ Oh the road to {place} is long and the ale is thin... ♪",
    "♪ Fair Wayrest, fair Wayrest, where the river runs to sea... ♪",
    "♪ The knight of the Dragon rode out in the rain... ♪",
    "♪ Sing of the Iliac, the bay and the gold... ♪",
    "♪ Ten septims for a song, and a song for a kiss... ♪",
];
pub const PATROL_HALT_LINES: Words = &[
    "Halt! You are wanted in these lands!",
    "In the name of the law - stand and yield!",
    "There's a price on your head. Draw!",
];
pub const ROAD_GREETINGS: Keyed<Words> = &[
    (
        "friend",
        &[
            "{player}! Well met on the road.",
            "Safe travels, {player}.",
            "Good to see a friendly face out here, {player}.",
        ],
    ),
    ("known", &["Safe travels.", "The road's quiet today.", "Mind yourself out here."]),
    ("stranger", &["Traveller.", "Safe road.", "Watch the road ahead.", "Keep your blade close."]),
    ("enemy", &["Keep your distance.", "Walk on.", "I've nothing for you."]),
];
pub const COMPANY_GREETINGS: Keyed<Words> = &[
    ("friend", &["{player}! {company} remember their friends.", "Walk with {company} a while, {player}?"]),
    ("known", &["{company}, on the road again.", "You again. {company} keep turning up where you are."]),
    ("stranger", &["{company} - you've heard of us?", "Make way for {company}.", "Good road. We're {company}."]),
];
pub const LIVING_GREETINGS: Keyed<Words> = &[
    (
        "friend",
        &[
            "Well met, {player}!",
            "{player}! Good to see you.",
            "Ho, {player}. Keeping safe?",
            "There's a friendly face.",
        ],
    ),
    ("known", &["Good day.", "Hello again.", "You again.", "Mind how you go."]),
    ("stranger", &["Good day, stranger.", "Traveller.", "Mm.", "Fine day."]),
    ("enemy", &["You.", "Keep walking.", "I've nothing to say to you.", "Get away from me."]),
];
pub const WATCH_GREETINGS: Keyed<Words> = &[
    (
        "honoured",
        &[
            "{player}. The watch salutes you.",
            "An honor, {player}.",
            "Safe roads, {player}.",
            "Good day to you, {player}.",
        ],
    ),
    ("respected", &["Good day, citizen.", "Citizen. All well?", "Keep well.", "An honest face. Good day."]),
    ("citizen", &["Move along.", "Citizen.", "Mind the law.", "Keep to the street."]),
    ("watched", &["I have my eye on you.", "No trouble, now.", "Watch yourself.", "Mind your step in {town}."]),
    (
        "known",
        &[
            "We know your face.",
            "One wrong step and it is the cells.",
            "The watch has not forgotten you.",
            "Keep your hands where I can see them.",
        ],
    ),
];
pub const TOKEN_FALLBACK: Keyed<&str> = &[
    ("town", "town"),
    ("region", "the court"),
    ("a", "friend"),
    ("b", "friend"),
    ("place", "the next town"),
    ("player", "friend"),
    ("who", "someone"),
    ("foe", "brigands"),
    ("house", "that house"),
    ("hour", "The hour"),
    ("guild", "the guild"),
    ("from", "the next town"),
];
pub const ROAD_NEWS: Keyed<Pool> = &[
    (
        "driven",
        &[
            &[
                "{who} saw off a pack of {foe} on the road to {place}, I hear.",
                "Good. The roads are no place for the timid.",
            ],
            &["{foe} tried {who} on the way to {place}.", "And?", "And ran for it. {who} barely broke stride."],
        ],
    ),
    (
        "won",
        &[
            &[
                "{who} came through a hard fight with {foe} near {place}.",
                "Hard enough to show?",
                "Bandages and a new limp. {who} will live.",
            ],
            &[
                "They say {foe} fell on {who} on the {place} road.",
                "And {who} is still walking. The gods favor the stubborn.",
            ],
        ],
    ),
    (
        "fled",
        &[
            &[
                "{who} turned back before {place}. {foe} on the road.",
                "No shame in that. Better turned back than carried back.",
            ],
            &["Did you hear? {who} ran from {foe}, all the way home.", "I would have run faster."],
        ],
    ),
    (
        "fell",
        &[
            &["{who} never came back from the road to {place}.", "{foe}?", "So the ones who made it home say."],
            &[
                "Have you heard about {who}? {foe}, near {place}.",
                "Gods. I spoke with {who} only last week.",
                "The road takes the best of us.",
            ],
            &["They buried what they could find of {who}.", "The road to {place}. Always that road."],
        ],
    ),
    (
        "robbed",
        &[
            &[
                "They say {foe} took {who}'s goods on the road to {place}.",
                "Again? Somebody should do something about them.",
            ],
            &["{who} came home with empty hands. {foe}, near {place}.", "At least {who} came home."],
            &[
                "Have you heard? {foe} held up {who} on the {place} road.",
                "Not a drop of blood, they say. Just everything else.",
            ],
        ],
    ),
];
pub const DIVE_NEWS: Keyed<Pool> = &[
    ("driven", &[&["{who} went down into {place} and came back up grinning.", "Grinning? Then there was gold in it."]]),
    (
        "won",
        &[
            &["{who} is back from {place}. Bloodied, but back.", "Most who go down there say that once."],
            &["They say {who} cleared a nest of {foe} out of {place}.", "Somebody had to."],
        ],
    ),
    (
        "fled",
        &[&[
            "{who} came running out of {place}, white as a sheet.",
            "{foe}?",
            "Wouldn't say. Wouldn't stop shaking either.",
        ]],
    ),
    (
        "fell",
        &[
            &["{who} went down into {place} and never came up.", "The deep keeps what it takes."],
            &["Has anyone seen {who}?", "Not since {place}. Not since the {foe} down there.", "Then we won't."],
        ],
    ),
];
pub const SLAIN_NEWS: Keyed<Pool> = &[
    (
        "seen",
        &[
            &[
                "{who} is dead. Cut down in the street, in plain sight.",
                "By whose hand?",
                "{player}'s. Half the street saw it.",
            ],
            &["Did you hear what {player} did to {who}?", "I heard. Keep your voice down - and your door barred."],
            &["{who}'s people want {player}'s blood.", "Can you blame them?"],
        ],
    ),
    (
        "unseen",
        &[
            &["They found {who} dead in the street. Nobody saw a thing.", "Somebody did. Somebody always does."],
            &["{who}, murdered. Here, of all places.", "Bar your door tonight."],
        ],
    ),
];
pub const DIED_NEWS: Pool = &[
    &["{who} died fighting beside {player}, they say.", "There are worse ways to go."],
    &["Have you heard? {who} fell at {player}'s side.", "Then {player} owes {who} a debt that can't be paid."],
];
pub const KILLED_NEWS: Keyed<Pool> = &[
    (
        "watch",
        &[
            &["{who} of the watch is dead. Killed in the street, they say.", "Doing his duty. Gods keep him."],
            &["Did you hear? The watch lost {who}.", "In our own streets. What is the world coming to?"],
        ],
    ),
    (
        "town",
        &[
            &["{who} was killed in the street, they say.", "Here? Gods. Bar your door tonight."],
            &["Did you hear about {who}?", "I heard. Nobody is safe out there any more."],
        ],
    ),
];
pub const HOME_NEWS: Pool = &[
    &["Did you hear? {player} brought {who}'s keepsake up out of the deep.", "Home to the family? Gods bless them."],
    &[
        "{who}'s people have something of theirs back, thanks to {player}.",
        "Not many would go down there for the dead.",
    ],
    &["That {player} - went into the dark and came back with {who}'s keepsake.", "There is kindness in the world yet."],
];
pub const ROUTED_NEWS: Pool = &[
    &[
        "{player} routed {who}, they say. Their camp off the road stands empty.",
        "Then the road is safe for a while. A while.",
    ],
    &["Have you heard? {who} are finished. {player} saw to it.", "Somebody had to. The watch never would."],
];
pub const HELD_NEWS: Pool = &[
    &["{player} robbed {who} on the road, they say.", "In broad day?", "Bold as brass. The watch has their name now."],
    &["Did you hear? {who} was held up on the road. {player}, they say.", "Then I'm keeping my purse close."],
];
pub const HELPED_NEWS: Keyed<Pool> = &[
    (
        "won",
        &[
            &["{foe} set on {who} on the road to {place}. {player} was there.", "And?", "And now the crows are fat."],
            &[
                "They say {player} fought off {foe} for {who}, near {place}.",
                "A stranger, doing that? There's hope for us yet.",
            ],
        ],
    ),
    (
        "fell",
        &[&[
            "{player} fought beside {who}'s party near {place}. Not everyone came home.",
            "More would be in the ground without {player}.",
        ]],
    ),
];
pub const SEA_NEWS: Keyed<Pool> = &[(
    "fell",
    &[
        &["{who} was lost at sea, on the crossing to {place}.", "The sea takes its share."],
        &[
            "Did you hear? {who} went over the side, halfway to {place}.",
            "In that weather?",
            "In any weather. The sea does not ask.",
        ],
    ],
)];
pub const KIN_NEWS: Keyed<Pool> = &[
    (
        "died",
        &[
            &["Did you hear? {who} of House {house} is dead.", "The house will feel that."],
            &[
                "They are burying {who} - or would be, if anyone could find the body.",
                "House {house} has had a hard year.",
            ],
            &["{who}, gone. I saw them in the market not a week past.", "Arkay keeps no calendar."],
        ],
    ),
    (
        "rested",
        &[
            &[
                "{who} was laid to rest at last. The family brought the bones home.",
                "Good. A house should keep its dead.",
            ],
            &["House {house} buried {who} properly, they say. Candles and all.", "Then {who} can sleep."],
        ],
    ),
    (
        "wed",
        &[
            &["{who} is wed - into House {house}, no less.", "Gods give them joy of it."],
            &["Were you at the temple? {who} and House {house}.", "I heard the bells. I thought someone had died."],
        ],
    ),
    (
        "born",
        &[
            &["House {house} has a new child. {who}, they call them.", "Another mouth. Gods bless it."],
            &["Did you hear? {who} - born to House {house}.", "The line goes on, then."],
        ],
    ),
];
pub const CHAPTER_NEWS: Keyed<Pool> = &[
    (
        "failing",
        &[
            &["The hall of {guild} is half empty of an evening.", "Hard times for them."],
            &["They say the chapter of {guild} here is failing.", "Someone ought to help them, before it shuts."],
            &["They say the chapter of {guild} here is in decline.", "It needs its members, and soon."],
        ],
    ),
    (
        "thriving",
        &[
            &[
                "Have you seen the hall of {guild} of an evening? Full to the door.",
                "Somebody is paying them well, then.",
            ],
            &["The chapter of {guild} here is doing well, they say.", "Good for {town}."],
        ],
    ),
    (
        "ascendant",
        &[
            &[
                "They say the chapter of {guild} here is the strongest in {region}.",
                "I believe it. You should see the hall.",
            ],
            &["The chapter of {guild} has never stood higher in {town}.", "Then we are in good hands."],
            &["The chapter of {guild} here is in its ascendancy, they say.", "Everyone wants to be seen in that hall."],
        ],
    ),
];
pub const CHAPTER_EVENT_NEWS: Keyed<Pool> = &[
    (
        "schism",
        &[
            &[
                "They say the chapter of {guild} here is split over who leads it.",
                "Two of them, and neither will give way.",
            ],
            &["There is a quarrel in the hall of {guild}, they say.", "Over what it stands for, I hear."],
        ],
    ),
    (
        "succession",
        &[&["They say the head of the hall of {guild} is stepping down.", "And who follows? That is the question."]],
    ),
    (
        "crackdown",
        &[
            &[
                "The watch is after the chapter of {guild} here, they say.",
                "Then its members had best keep their heads down.",
            ],
            &["They say the hall of {guild} is watched day and night.", "I would not be seen going in."],
        ],
    ),
    (
        "rivalry",
        &[&[
            "They say the chapter of {guild} here has a rival this Season.",
            "One of them will come out of it the poorer.",
        ]],
    ),
    (
        "shut",
        &[&["They say the halls of {guild} here are shut, by the watch's order.", "For the whole Season, I hear."]],
    ),
];
pub const CARRIED_OPENERS: Words = &[
    "There's word from {from}.",
    "A carter in from {from} had news.",
    "You hear what they're saying in {from}?",
    "Travelers from {from} are telling it.",
];
pub const HEARD_GREETINGS: Keyed<Words> = &[
    (
        "helped",
        &[
            "You're the one who drove off {foe} on the road to {place}?",
            "They say you stood with {who} against {foe}. Good day to you.",
            "I heard what you did for {who}'s party.",
        ],
    ),
    (
        "saved",
        &[
            "You brought {who}'s keepsake home, didn't you? Bless you.",
            "You went into the dark for {who}. Not many would.",
        ],
    ),
    (
        "routed",
        &["You're the one who broke {who}? The road thanks you.", "{who} are finished, they say - and you're why."],
    ),
    ("slain", &["I know who you are. I heard about {who}.", "Keep your distance. {who} was a friend of a friend."]),
    (
        "robbed",
        &[
            "You're the one who robbed {who} on the road. I'm watching you.",
            "Hand on my purse, stranger. I heard about {who}.",
        ],
    ),
];
pub const CHALLENGE_SCRIPTS: Keyed<Acts> = &[
    (
        "civil",
        &[
            &[
                l('a', "You there. What's your business in {town}?", false),
                l('b', "Trade, officer. I'll be on my way by the week's end.", false),
                l('a', "See that you are. Keep the peace while you're here.", false),
            ],
            &[
                l('a', "Hold a moment, traveler. Where from?", false),
                l('b', "{place}, and glad of walls after the road.", false),
                l('a', "Well enough. Mind the cutpurses at the market.", false),
            ],
            &[
                l('a', "New face. Staying long?", false),
                l('b', "A night or two. The tavern's expecting me.", false),
                l('a', "Then enjoy {town}. Quietly.", false),
            ],
            &[
                l('a', "A name, stranger.", false),
                l('b', "{b}, of {place}. I'm no trouble to anyone.", false),
                l('a', "Nobody ever is. On your way, {b}.", false),
            ],
        ],
    ),
    (
        "curt",
        &[
            &[
                l('a', "Hold. What brings you to {town}?", false),
                l('b', "My own two feet. Is that a crime here?", false),
                l('a', "Not yet. Mind your tongue and it won't be.", false),
                l('b', "I'll mind it.", false),
            ],
            &[
                l('a', "You. Your business.", false),
                l('b', "Mine.", false),
                l('a', "In {town}, it's mine too. Out with it.", false),
                l('b', "Passing through. Satisfied?", false),
            ],
            &[
                l('a', "Where are you bound, stranger?", false),
                l('b', "Away from you, if you'd let me.", false),
                l('a', "Keep that tone and you'll be bound for the cells.", false),
            ],
            &[
                l('a', "That's the third time I've seen you loitering here.", false),
                l('b', "Is standing still against the law now?", false),
                l('a', "It is when I say so. Move on.", false),
                l('b', "Fine. Fine.", false),
            ],
        ],
    ),
    (
        "hostile",
        &[
            &[
                l('a', "Halt! State your business in {town}!", true),
                l('b', "Take your hands off me, you {town} dog!", true),
                l('a', "Say that again and you'll say it through bars!", true),
                l('b', "Bah. I've seen better watchmen in a pigsty.", false),
                l('a', "Move along. Now!", true),
            ],
            &[
                l('a', "You there! Stop!", true),
                l('b', "Who are you to order me about?", true),
                l('a', "The watch of {town}, and you'd best remember it!", true),
                l('b', "I'll remember your face, guardsman.", false),
                l('a', "Good. I'll remember yours.", false),
            ],
            &[
                l('a', "That blade stays sheathed in {town}. Understood?", false),
                l('b', "Or what? You'll run and fetch your captain?", true),
                l('a', "I'll fetch the stocks, and you'll sit in them till the crows have you!", true),
                l('b', "Hmph. Have it your way.", false),
            ],
            &[
                l('a', "There's word of a brawler off the {place} road. That you?", false),
                l('b', "And if it was? You'll not lay a hand on me!", true),
                l('a', "Try me. One more word.", true),
                l('b', "Pah. This whole town stinks.", false),
            ],
        ],
    ),
];
pub const GATE_SCRIPTS: Keyed<Acts> = &[
    (
        "civil",
        &[
            &[
                l('a', "Halt. What brings you to {town}?", false),
                l('b', "Trade, officer. I'll be gone by the week's end.", false),
                l('a', "Then welcome to {town}. Keep the peace.", false),
            ],
            &[
                l('a', "Hold there, traveler. From where?", false),
                l('b', "{place}, and a long road it was.", false),
                l('a', "In you go, then. Mind the cutpurses at the market.", false),
            ],
            &[
                l('a', "Your business in {town}?", false),
                l('b', "Passing through, and in want of a bed.", false),
                l('a', "The tavern will see to that. Go on.", false),
            ],
            &[
                l('a', "A name, stranger.", false),
                l('b', "{b}, of {place}.", false),
                l('a', "Pass, {b}. And no trouble.", false),
            ],
        ],
    ),
    (
        "curt",
        &[
            &[
                l('a', "Halt. State your business.", false),
                l('b', "My business is my own.", false),
                l('a', "Not at this gate it isn't.", false),
                l('b', "Trade. Now let me pass.", false),
            ],
            &[
                l('a', "Hold. Where are you bound?", false),
                l('b', "Through this gate, if you'd stand aside.", false),
                l('a', "Mind that tongue inside these walls.", false),
                l('b', "I'll mind it.", false),
            ],
            &[
                l('a', "What's in the pack?", false),
                l('b', "Nothing that concerns you.", false),
                l('a', "Everything at this gate concerns me. Open it.", false),
                l('b', "There. Satisfied?", false),
            ],
        ],
    ),
    (
        "hostile",
        &[
            &[
                l('a', "Halt! Who goes there?", true),
                l('b', "Out of my way, gate-dog!", true),
                l('a', "One more word and you'll spend the night in a cell!", true),
                l('b', "Bah. Keep your stinking town.", false),
                l('a', "Move along. I'll be watching you.", false),
            ],
            &[
                l('a', "Stop there! Blades stay sheathed in {town}!", true),
                l('b', "Touch my blade and lose your hand!", true),
                l('a', "Threaten the watch again. I dare you.", true),
                l('b', "...Fine. It stays sheathed.", false),
            ],
            &[
                l('a', "Halt! Your business!", true),
                l('b', "None of yours, guardsman!", true),
                l('a', "At this gate, everything is my business!", true),
                l('b', "Pah. Some welcome.", false),
            ],
        ],
    ),
];
pub const QUARREL_SCRIPTS: Acts = &[
    &[
        l('a', "You still owe me for that cart wheel, {b}.", false),
        l('b', "It was broken when you lent it, and you know it!", true),
        l('a', "Liar! Pay up or I'll have it out of your hide!", true),
        l('b', "Try it, and see what you get!", true),
    ],
    &[
        l('a', "Your goat was in my garden again.", false),
        l('b', "My goat goes where it pleases.", false),
        l('a', "Then it'll please me to put it in a stew!", true),
        l('b', "Lay a finger on her and you'll answer to me!", true),
    ],
    &[
        l('a', "You've moved the boundary stone, {b}. Don't deny it.", false),
        l('b', "That stone's stood there since my grandfather's day!", true),
        l('a', "And your grandfather was a thief too!", true),
        l('b', "Say that again!", true),
    ],
    &[
        l('a', "You called me a cheat in front of the whole tavern.", false),
        l('b', "Because you are one!", true),
        l('a', "Take it back, {b}.", false),
        l('b', "Make me!", true),
    ],
    &[
        l('a', "That's my bucket. My mark's on the handle.", false),
        l('b', "Every bucket in {town} has a scratch on the handle!", true),
        l('a', "Not my scratch!", true),
        l('b', "Take it, then, and choke on it!", true),
    ],
    &[
        l('a', "You sold me a lame horse, {b}.", false),
        l('b', "It walked well enough when you paid for it.", false),
        l('a', "It walked to the end of the street and lay down!", true),
        l('b', "Then you rode it wrong!", true),
    ],
];
pub const BREAK_UP_LINES: Acts = &[
    &[l('g', "Break it up, you two! Or I'll break it up for you!", true), l('a', "...This isn't over.", false)],
    &[l('g', "Enough! Take it home, or take it to the cells!", true), l('a', "We're done here.", false)],
    &[l('g', "That's enough! Both of you, move along!", true), l('a', "Yes, officer.", false)],
];
pub const HAGGLE_SCRIPTS: Acts = &[
    &[
        l('a', "How much for the cloth?", false),
        l('b', "Six septims. Finest in {town}.", false),
        l('a', "Six! I'll give you four.", false),
        l('b', "Five, and you're robbing me blind.", false),
    ],
    &[
        l('a', "Are these fresh?", false),
        l('b', "Picked this very morning.", false),
        l('a', "Which morning?", false),
        l('b', "Two for the price of one, and not a word more.", false),
    ],
    &[
        l('a', "Three septims for a pot with a hole in it?", false),
        l('b', "That's no hole. That's a spout.", false),
        l('a', "Two.", false),
        l('b', "Done, and good riddance.", false),
    ],
    &[
        l('a', "I'll take the lot if you knock off a septim.", false),
        l('b', "And feed my children on what?", false),
        l('a', "On the rest of my septims.", false),
        l('b', "...Done.", false),
    ],
];
pub const PLEA_SCRIPTS: Acts = &[
    &[l('a', "Spare a coin, friend? Just the one?", false), l('b', "Here. Don't drink it all at once.", false)],
    &[l('a', "Alms, for an old soldier?", false), l('b', "Which war?", false), l('a', "All of them.", false)],
    &[l('a', "A septim for bread, kind {b}?", false), l('b', "Away with you.", false)],
    &[
        l('a', "The gods bless you - a coin?", false),
        l('b', "I've barely enough for myself.", false),
        l('a', "Then we're kin, you and I.", false),
    ],
];
pub const WATCH_CALLS: Keyed<Words> = &[
    ("fair", &["{hour}, and all's well!", "{hour}, and all's well in {town}!", "{hour}, and a quiet night!"]),
    ("rain", &["{hour}, and raining!", "{hour}, and a wet night!"]),
    ("thunder", &["{hour}, and a storm over {town}!", "{hour}, and thunder on the hills!"]),
    ("snow", &["{hour}, and snowing!", "{hour}, and a cold night!"]),
    ("fog", &["{hour}, and a fog on the walls!", "{hour}, and fog in the streets!"]),
];
pub const STALL_CRIES: Words = &[
    "Fresh bread! Still warm!",
    "Apples! Crisp apples!",
    "Fine cloth, straight from {place}!",
    "Fish! Fresh this morning!",
    "Pots mended while you wait!",
    "Candles! Tallow and beeswax!",
    "Salt! Good salt from the coast!",
    "Herbs for what ails you!",
];
pub const BEGGAR_CRIES: Words = &[
    "Alms! Alms for the poor!",
    "A coin for an old soldier?",
    "Spare a septim, good people!",
    "The gods love a generous hand!",
];
pub const DRINKING_SONGS: Words = &[
    "Oh, the barmaid of {town}, she poured me a pint...",
    "Another cup, another cup, the night is young!",
    "The road to {place} is long and dry, so fill my cup before I die...",
    "The miller's wife, the miller's wife, she's fairer than the miller...",
    "We'll drink till the sun comes up, my lads!",
];
pub const TOWN_ECON_NEWS: Keyed<Pool> = &[
    ("booming", &[&["Trade has never been better in {town}.", "Every stall sold out by noon."]]),
    ("thriving", &[&["Business is good in {town} these days.", "Long may it last."]]),
    ("struggling", &[&["Trade is slow in {town} lately.", "Everyone's holding on to their coin."]]),
    ("destitute", &[&["Half the shops in {town} have shut.", "Hard times. Hard times."]]),
];
pub const MORNING_WATCH_WORDS: Acts = &[
    &[
        l('a', "Morning, {b}. Quiet night?", false),
        l('b', "Quiet enough. The dogs kept me up.", false),
        l('a', "Dogs I can't arrest.", false),
    ],
    &[
        l('a', "You're out early, {b}.", false),
        l('b', "Somebody has to be. You, for one.", false),
        l('a', "True enough.", false),
    ],
];
pub const WATCH_WORDS: Acts = &[
    &[
        l('a', "All well with you, {b}?", false),
        l('b', "Well enough. My roof leaks again.", false),
        l('a', "Not a matter for the watch, that.", false),
    ],
    &[
        l('a', "Seen any strangers about, {b}?", false),
        l('b', "Only the usual. Traders, mostly.", false),
        l('a', "Keep your eyes open.", false),
    ],
    &[
        l('a', "How is your mother, {b}?", false),
        l('b', "Better, thank the gods.", false),
        l('a', "Glad to hear it.", false),
    ],
    &[l('a', "Mind the cutpurses today, {b}.", false), l('b', "With you on the street? I'll sleep sound.", false)],
];
pub const WATCH_BUYS: Acts = &[
    &[
        l('a', "One of those, if it's warm.", false),
        l('b', "Two coins to you, officer.", false),
        l('a', "Two? Robbery.", false),
        l('b', "One, then. For the watch.", false),
    ],
    &[
        l('a', "What's good today?", false),
        l('b', "The same as yesterday, and cheaper.", false),
        l('a', "I'll take it.", false),
    ],
    &[
        l('a', "An apple for a hungry man on duty?", false),
        l('b', "Here. Keep the cutpurses off my stall.", false),
        l('a', "A bargain.", false),
    ],
];
pub const BEGGAR_WORDS: Acts = &[
    &[l('a', "Keep out of the way of the carts, you.", false), l('b', "Always do, officer.", false)],
    &[l('a', "No trouble from you today?", false), l('b', "None, officer. The gods keep you.", false)],
    &[
        l('a', "Here. Get yourself some bread.", false),
        l('b', "Bless you, officer!", false),
        l('a', "Not a word of it to the others.", false),
    ],
];
pub const MOVE_ALONG: Acts = &[
    &[l('a', "Move along, you. Not in front of the shops.", false), l('b', "I'm going, I'm going.", false)],
    &[
        l('a', "You can't sleep here.", false),
        l('b', "Then where, officer?", false),
        l('a', "Anywhere but here.", false),
    ],
    &[
        l('a', "On your feet. The magistrate comes through today.", false),
        l('b', "The gods keep you, officer.", false),
        l('a', "And you. Elsewhere.", false),
    ],
];
pub const CUTPURSE_SCRIPTS: Acts = &[
    &[l('a', "Pardon me, friend.", false), l('b', "My purse! Thief! Stop that thief!", true)],
    &[l('a', "Lovely day, isn't it?", false), l('b', "Hey - my purse! Thief!", true)],
    &[l('a', "Oh! Clumsy of me.", false), l('b', "Thief! My coin!", true)],
];
pub const CHASE_LINES: Acts = &[
    &[
        l('g', "Stop, thief! In the Emperor's name!", true),
        l('a', "Let go! I found it!", true),
        l('g', "Give it back. Now go, and stay off my street.", false),
    ],
    &[
        l('g', "Halt! Drop it!", true),
        l('a', "All right, all right!", true),
        l('g', "Back to its owner, that purse.", false),
    ],
];
pub const GOT_AWAY_LINES: Acts =
    &[&[l('b', "Somebody stop that thief! Watch!", true)], &[l('b', "Gone. A week's wages, gone.", false)]];
pub const DICE_SCRIPTS: Acts = &[
    &[
        l('a', "Double or nothing, {b}?", false),
        l('b', "You're on.", false),
        l('a', "Sixes! Pay up!", true),
        l('b', "Loaded dice, I swear it.", false),
    ],
    &[
        l('a', "Your throw.", false),
        l('b', "Come on, come on...", false),
        l('b', "Ha! Mine!", true),
        l('a', "One more. Just one more.", false),
    ],
    &[
        l('a', "Snake eyes again!", true),
        l('b', "The gods hate you tonight, friend.", false),
        l('a', "The gods and my creditors both.", false),
    ],
];
pub const SERMON_SCRIPTS: Acts = &[
    &[
        l('a', "Hear me, people of {town}! The Eight watch over all who do right!", true),
        l('a', "Give alms, keep faith, and fear nothing!", true),
        l('b', "Blessings on you.", false),
    ],
    &[
        l('a', "Repent! The gods see every crooked scale in {town}!", true),
        l('b', "And every crooked priest?", true),
        l('a', "Them most of all, friend.", false),
    ],
    &[
        l('a', "Remember {god}, friends, and be blessed!", true),
        l('b', "Remember my debts, while you're at it.", false),
        l('a', "Blessings on debtors too.", false),
    ],
];
pub const FLIRT_SCRIPTS: Acts = &[
    &[
        l('a', "You look well tonight, {b}.", false),
        l('b', "Do I? You've had a cup or two.", false),
        l('a', "Only the one. Honest.", false),
    ],
    &[l('a', "Walk with me after supper?", false), l('b', "Ask me again when you've washed.", false)],
    &[l('a', "I saved you the last of the honey cake.", false), l('b', "Did you now. Well. Sit, then.", false)],
];
pub const NEWS_CRIES: Words = &[
    "Hear ye! News from {place}!",
    "Letters for {place}! A coin a letter!",
    "Hear ye, people of {town}! The roads are open!",
    "News of {place}! Hear it here!",
];
pub const THE_DIVINES: &str = "the Divines";
pub const WATCH_HOURS: &[(u32, &str)] = &[
    (0, "Midnight"),
    (1, "One o'clock"),
    (2, "Two o'clock"),
    (3, "Three o'clock"),
    (4, "Four o'clock"),
    (5, "Five o'clock"),
    (21, "Nine o'clock"),
    (22, "Ten o'clock"),
    (23, "Eleven o'clock"),
];
