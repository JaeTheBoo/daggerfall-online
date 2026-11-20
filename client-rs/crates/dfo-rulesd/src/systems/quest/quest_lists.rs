//! `src/systems/quest/questLists.js`: the quest lists (DFU's QuestListsManager) over the vendored QuestList tables -
//! each row filed under its guild group, social group or the game's start, the guild and social pools with the classic
//! membership, rank, reputation, adult and one-time gates, the pool draw, and the one-time record.
//!
//! The quest itself is the host's: `load` closures parse it (an `Err` is a throw: a missing source or a compile
//! failure), so this owns only the lists and the picks. `isMainQuestName` is dfo-quest's (`share::is_main_quest_name`).

/// `MEMBERSHIP_STATUS`: the table's membership letters by name.
pub const MEMBERSHIP_STATUS: [(&str, char); 11] = [
    ("Nonmember", 'N'),
    ("Member", 'M'),
    ("Prospect", 'P'),
    ("Akatosh", 'T'),
    ("Arkay", 'A'),
    ("Dibella", 'D'),
    ("Julianos", 'J'),
    ("Kynareth", 'K'),
    ("Mara", 'R'),
    ("Stendarr", 'S'),
    ("Zenithar", 'Z'),
];

/// A membership letter by its name (`MEMBERSHIP_STATUS[name]`).
pub fn membership_status(name: &str) -> Option<char> {
    MEMBERSHIP_STATUS.iter().find(|(n, _)| *n == name).map(|(_, c)| *c)
}

/// `GUILD_GROUPS` (FactionFile.GuildGroups, its placeholder names included).
pub const GUILD_GROUPS: [(&str, i32); 32] = [
    ("None", -1),
    ("Oblivion", 2),
    ("DarkBrotherHood", 3),
    ("GeneralPopulace", 4),
    ("Bards", 5),
    ("TheFey", 6),
    ("Prostitutes", 7),
    ("KnightlyOrder", 9),
    ("MagesGuild", 10),
    ("FightersGuild", 11),
    ("Necromancers", 14),
    ("Region", 15),
    ("HolyOrder", 17),
    ("Witches", 22),
    ("Vampires", 23),
    ("Orsinium", 24),
    ("GGroup0", 0),
    ("GGroup1", 1),
    ("GGroup8", 8),
    ("GGroup12", 12),
    ("GGroup13", 13),
    ("GGroup16", 16),
    ("GGroup18", 18),
    ("GGroup19", 19),
    ("GGroup20", 20),
    ("GGroup21", 21),
    ("GGroup25", 25),
    ("GGroup26", 26),
    ("GGroup27", 27),
    ("GGroup28", 28),
    ("GGroup29", 29),
    ("GGroup30", 30),
];
/// `GUILD_GROUPS.HolyOrder`, `KnightlyOrder`, `Witches`.
pub const HOLY_ORDER: i32 = 17;
pub const KNIGHTLY_ORDER: i32 = 9;
pub const WITCHES: i32 = 22;

/// `SOCIAL_GROUPS` (FactionFile.SocialGroups).
pub const SOCIAL_GROUPS: [(&str, i32); 12] = [
    ("None", -1),
    ("Commoners", 0),
    ("Merchants", 1),
    ("Scholars", 2),
    ("Nobility", 3),
    ("Underworld", 4),
    ("SGroup5", 5),
    ("SupernaturalBeings", 6),
    ("GuildMembers", 7),
    ("SGroup8", 8),
    ("SGroup9", 9),
    ("SGroup10", 10),
];

const INIT_AT_GAME_START: &str = "InitAtGameStart";

/// A list row (`QuestData`). `membership` is the column's first letter, `None` for an empty column.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuestData {
    pub name: String,
    pub group: String,
    pub membership: Option<char>,
    pub min_req: i32,
    pub one_time: bool,
    pub adult: bool,
}

/// Where `findQuestMeta` found a row: `init`, `guild` or `social`, and its pool's group (-1 for init).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Meta<'a> {
    pub scope: &'static str,
    pub group: i32,
    pub quest: &'a QuestData,
}

/// The rows of one list table, as `Table` and `ParseQuestList` read them; `Err` where the table is malformed
/// (`LoadQuestList` keeps the other lists).
pub fn parse_quest_list(text: &str) -> Result<Vec<QuestData>, String> {
    let mut columns: Vec<String> = Vec::new();
    let mut primary_seen = false;
    let mut rows: Vec<Vec<String>> = Vec::new();
    for (i, line) in text.split("\r\n").flat_map(|l| l.split(['\r', '\n'])).enumerate() {
        let t = dfo_quest::text::js_trim(line);
        if t.starts_with('-') || t.is_empty() {
            continue;
        }
        let t = t.split("//").next().unwrap_or("");
        if t.get(..7).is_some_and(|h| h.eq_ignore_ascii_case("schema:")) {
            columns.clear();
            primary_seen = false;
            for raw in t.split(':').nth(1).unwrap_or("").split(',') {
                let mut name = dfo_quest::text::js_trim(raw);
                if let Some(rest) = name.strip_prefix('*') {
                    if primary_seen {
                        return Err("Only one column can be key.".into());
                    }
                    primary_seen = true;
                    name = rest;
                }
                if name.starts_with('$') {
                    return Err("a list table has no literal column".into());
                }
                if columns.iter().any(|c| c == name) {
                    return Err(format!("Duplicate schema column: {name}"));
                }
                columns.push(name.to_string());
            }
            if !primary_seen {
                return Err("Table must tag at least one column as primary using *.".into());
            }
            continue;
        }
        if columns.is_empty() || !primary_seen {
            continue;
        }
        let parts: Vec<String> = t.split(',').map(|p| dfo_quest::text::js_trim(p).to_string()).collect();
        if parts.len() != columns.len() {
            return Err(format!("Row on line {i} does not match schema. \"{t}\""));
        }
        rows.push(parts);
    }
    if columns.is_empty() || !primary_seen {
        return Err("Schema not found in source table.".into());
    }
    let col = |name: &str| columns.iter().position(|c| c == name);
    let get = |row: &[String], name: &str| -> Result<String, String> {
        col(name).map(|c| row[c].clone()).ok_or_else(|| format!("GetValue() columnName '{name}' does not exist."))
    };
    let mut out = Vec::new();
    for row in &rows {
        let Some(min_req) = dfo_quest::text::int_try_parse(&get(row, "minReq")?) else {
            continue;
        };
        let flag = get(row, "flag")?.chars().next();
        out.push(QuestData {
            name: get(row, "name")?,
            group: get(row, "group")?,
            membership: get(row, "membership")?.chars().next(),
            min_req,
            one_time: flag == Some('1'),
            adult: flag == Some('X'),
        });
    }
    Ok(out)
}

/// The quest lists (`QuestListsManager`). `one_time_accepted` is `None` until a pool is first built (C#'s lazy list).
#[derive(Clone, Debug, Default)]
pub struct QuestLists {
    pub guilds: Vec<(i32, Vec<QuestData>)>,
    pub social: Vec<(i32, Vec<QuestData>)>,
    pub init: Vec<QuestData>,
    pub one_time_accepted: Option<Vec<String>>,
    /// `DaggerfallUnity.Settings.PlayerNudity`: the adult rows' gate.
    pub player_nudity: bool,
}

fn file(pools: &mut Vec<(i32, Vec<QuestData>)>, id: i32, q: QuestData) {
    match pools.iter_mut().find(|(g, _)| *g == id) {
        Some((_, list)) => list.push(q),
        None => pools.push((id, vec![q])),
    }
}

impl QuestLists {
    /// `loadQuestLists`: Classic, DFU, then the registered lists, each read by `read` (`None`: not found).
    pub fn load(read: &dyn Fn(&str) -> Option<String>, registered: &[&str], player_nudity: bool) -> QuestLists {
        let mut lists = QuestLists { player_nudity, ..QuestLists::default() };
        for name in ["Classic", "DFU"].iter().chain(registered) {
            let Some(text) = read(name) else {
                continue;
            };
            let Ok(rows) = parse_quest_list(&text) else {
                continue;
            };
            for q in rows {
                if let Some(&(_, id)) = GUILD_GROUPS.iter().find(|(n, _)| *n == q.group) {
                    file(&mut lists.guilds, id, q);
                } else if let Some(&(_, id)) = SOCIAL_GROUPS.iter().find(|(n, _)| *n == q.group) {
                    file(&mut lists.social, id, q);
                } else if q.group == INIT_AT_GAME_START {
                    lists.init.push(q);
                }
            }
        }
        lists
    }

    /// `findQuestMeta`: a quest's catalog row, without parsing anything.
    pub fn find_quest_meta(&self, name: &str) -> Option<Meta<'_>> {
        if let Some(q) = self.init.iter().find(|q| q.name == name) {
            return Some(Meta { scope: "init", group: -1, quest: q });
        }
        for (scope, pools) in [("guild", &self.guilds), ("social", &self.social)] {
            for (g, list) in pools {
                if let Some(q) = list.iter().find(|q| q.name == name) {
                    return Some(Meta { scope, group: *g, quest: q });
                }
            }
        }
        None
    }

    /// `getQuest`'s row: the source seam first (a bare row of that name), then the init, guild and social rows.
    pub fn quest_row(&self, name: &str, has_source: bool) -> Option<QuestData> {
        if has_source {
            return Some(QuestData {
                name: name.into(),
                group: String::new(),
                membership: None,
                min_req: 0,
                one_time: false,
                adult: false,
            });
        }
        self.init
            .iter()
            .chain(self.guilds.iter().flat_map(|(_, l)| l))
            .chain(self.social.iter().flat_map(|(_, l)| l))
            .find(|q| q.name == name)
            .cloned()
    }

    fn taken(&self, q: &QuestData) -> bool {
        (q.adult && !self.player_nudity)
            || (q.one_time && self.one_time_accepted.as_ref().is_some_and(|l| l.contains(&q.name)))
    }

    /// `getGuildQuestPool`: the guild's rows a player of this status, reputation and rank is offered; `None` for a
    /// guild no list files. A temple member of any status reads the Member rows too.
    pub fn guild_quest_pool(&mut self, group: i32, status: char, rep: i32, rank: i32) -> Option<Vec<QuestData>> {
        self.one_time_accepted.get_or_insert_with(Vec::new);
        let rows = self.guilds.iter().find(|(g, _)| *g == group).map(|(_, l)| l.clone())?;
        let tpl = if group == HOLY_ORDER && status != 'N' { 'M' } else { status };
        Some(
            rows.into_iter()
                .filter(|q| {
                    (q.membership == Some(status) || q.membership == Some(tpl))
                        && ((status == 'N' && q.min_req == 0)
                            || (q.min_req < 10 && q.min_req <= rank)
                            || (q.min_req >= 10 && q.min_req <= rep))
                        && !self.taken(q)
                })
                .collect(),
        )
    }

    /// `getSocialQuest`'s pool: a level (or reputation) gate and the row's gender (N any, M male, F female).
    pub fn social_quest_pool(&mut self, group: i32, female: bool, rep: i32, level: i32) -> Option<Vec<QuestData>> {
        self.one_time_accepted.get_or_insert_with(Vec::new);
        let rows = self.social.iter().find(|(g, _)| *g == group).map(|(_, l)| l.clone())?;
        Some(
            rows.into_iter()
                .filter(|q| {
                    ((q.min_req < 10 && q.min_req <= level) || rep >= q.min_req)
                        && match q.membership {
                            Some('N') => true,
                            Some('M') => !female,
                            Some('F') => female,
                            _ => false,
                        }
                        && !self.taken(q)
                })
                .collect(),
        )
    }

    /// `noteQuestStarted`: a started one-time quest is never offered again (once the record exists).
    pub fn note_quest_started(&mut self, name: &str, one_time: bool) {
        if one_time {
            if let Some(l) = &mut self.one_time_accepted {
                l.push(name.to_string());
            }
        }
    }

    /// `markOneTimeAccepted`.
    pub fn mark_one_time_accepted(&mut self, name: &str) {
        let l = self.one_time_accepted.get_or_insert_with(Vec::new);
        if !l.iter().any(|n| n == name) {
            l.push(name.to_string());
        }
    }

    /// `hasAcceptedOneTime`.
    pub fn has_accepted_one_time(&self, name: &str) -> bool {
        self.one_time_accepted.as_ref().is_some_and(|l| l.iter().any(|n| n == name))
    }
}

/// `selectQuest`: rows drawn from the pool until one loads. A row whose load throws is dropped and the draw goes on;
/// a load that answers no quest ends the draw with none.
pub fn select_quest<Q>(
    pool: Option<&[QuestData]>,
    roll: &mut dyn FnMut() -> f64,
    load: &mut dyn FnMut(&QuestData) -> Result<Option<Q>, String>,
) -> Option<Q> {
    let mut left: Vec<&QuestData> = pool?.iter().collect();
    while !left.is_empty() {
        let i = (roll() * left.len() as f64).floor() as usize;
        let q = left.remove(i.min(left.len() - 1));
        if let Ok(found) = load(q) {
            return found;
        }
    }
    None
}
