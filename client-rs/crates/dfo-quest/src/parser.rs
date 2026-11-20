//! The script reader (`src/systems/quest/parser.js`, `task.js`'s headers): a quest's text into a [`Quest`].

use crate::action::{self, Kind};
use crate::message::Message;
use crate::quest::{Quest, Task, TaskType};
use crate::regexes::{compile, match_first};
use crate::resource::{parse_resource, DeclKind, ParseCtx};
use crate::table::QuestTables;
use crate::text::{
    err, field_string_value, js_trim, parse_int, split_field, split_line, starts_with_ci, QResult,
    Symbol,
};
use crate::{Dice, World};

/// What a parse binds against besides the world: the sites other quests hold and the NPC last clicked.
#[derive(Clone, Copy, Default)]
pub struct Seat<'a> {
    /// The sites the machine's other quests hold (`getAllActiveQuestSites`).
    pub active_sites: &'a [crate::bind::SiteKey],
    /// The NPC the player last clicked (`lastNPCClicked`).
    pub last_npc: Option<&'a crate::bind::NpcData>,
    /// Read with no world bound (`headless`): no Place or Person is bound, as a shared copy's shape parse reads.
    pub headless: bool,
}

/// Reads a quest script. `next_uid` is the machine's id counter: the quest takes the next id, and each headless or
/// `until` task the ones after. `faction_id` is the guild that gives it (0 for none).
pub fn parse(
    lines: &[String],
    faction_id: i32,
    tables: &QuestTables,
    world: &mut dyn World,
    dice: Box<dyn Dice>,
    next_uid: &mut u64,
) -> QResult<Quest> {
    parse_seated(
        lines,
        faction_id,
        tables,
        world,
        dice,
        next_uid,
        Seat::default(),
    )
}

/// [`parse`], its Places and Persons bound against `seat` as well.
pub fn parse_seated(
    lines: &[String],
    faction_id: i32,
    tables: &QuestTables,
    world: &mut dyn World,
    mut dice: Box<dyn Dice>,
    next_uid: &mut u64,
    seat: Seat,
) -> QResult<Quest> {
    *next_uid += 1;
    let mut quest = Quest::new(*next_uid, Box::new(NoDice));
    quest.faction_id = faction_id;
    let (mut in_qrc, mut in_qbn) = (false, false);
    let (mut qrc, mut qbn) = (Vec::new(), Vec::new());
    for line in lines {
        let text = js_trim(line);
        if starts_with_ci(text, "quest:") {
            quest.name = field_string_value(text)?;
        } else if starts_with_ci(text, "displayname:") {
            quest.display_name = Some(field_string_value(text)?);
        } else if starts_with_ci(text, "qrc:") {
            (in_qrc, in_qbn) = (true, false);
            continue;
        } else if starts_with_ci(text, "qbn:") {
            (in_qrc, in_qbn) = (false, true);
            continue;
        }
        if in_qrc {
            qrc.push(line.as_str());
        } else if in_qbn && !text.starts_with('-') {
            qbn.push(line.as_str());
        }
    }
    if quest.name.is_empty() {
        return err("Parse() error: Quest has no name.");
    }
    if qrc.is_empty() {
        return err("Parse() error: Quest has no QRC section.");
    }
    if qbn.is_empty() {
        return err("Parse() error: Quest has no QBN section.");
    }
    parse_qrc(&mut quest, &qrc, tables)?;
    let mut ctx = ParseCtx {
        uid: quest.uid,
        tables,
        world,
        dice: dice.as_mut(),
        faction_id,
        active_sites: seat.active_sites,
        last_npc: seat.last_npc,
        headless: seat.headless,
    };
    parse_qbn(&mut quest, &qbn, &mut ctx, next_uid)?;
    quest.dice = dice;
    mark_rewards(&mut quest);
    Ok(quest)
}

/// A placeholder until the parse hands the quest its dice.
pub(crate) struct NoDice;

impl Dice for NoDice {
    fn draw(&mut self, _: &str) -> f64 {
        0.0
    }
}

fn parse_qrc(quest: &mut Quest, lines: &[&str], tables: &QuestTables) -> QResult<()> {
    let table = tables.static_messages()?;
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        if line.starts_with('-') || js_trim(line).is_empty() {
            i += 1;
            continue;
        }
        let parts = split_field(line, None)?;
        if !table.has_value(&parts[0]) {
            return err(format!("Could not parse message block near '{line}'. Check message header syntax, spelling, and casing are all correct."));
        }
        let Some(value) = parts.get(1) else {
            return err("Cannot read properties of undefined (reading 'startsWith')");
        };
        let id = if value.starts_with('[') && value.ends_with(']') {
            match table.int("id", &parts[0])? {
                -1 => {
                    return err("Could not parse text '-1' to an int. Expected message ID value.")
                }
                id => id,
            }
        } else {
            let digits = value.strip_prefix('-').unwrap_or(value);
            if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
                return err(format!(
                    "Could not parse text '{value}' to an int. Expected message ID value."
                ));
            }
            // Number.parseInt: digits past an int are a number all the same; no message id is that long
            value.parse::<i64>().map_or(i32::MAX, |n| {
                n.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
            })
        };
        let mut body = Vec::new();
        while i + 1 < lines.len() {
            i += 1;
            let text = lines[i].trim_end_matches('\r');
            if text.is_empty() {
                if !peek_message_end(lines, i) {
                    body.push(" ".to_string());
                    continue;
                }
                break;
            }
            body.push(text.to_string());
        }
        quest.add_message(Message::new(id, &body))?;
        i += 1;
    }
    Ok(())
}

/// `_peekMessageEnd`: a blank line ends the message when the next line is a header, a comment or blank.
fn peek_message_end(lines: &[&str], line: usize) -> bool {
    match lines.get(line + 1) {
        None => true,
        Some(next) => next.contains(':') || next.starts_with('-') || js_trim(next).is_empty(),
    }
}

fn is_global_reference(line: &str, tables: &QuestTables) -> QResult<bool> {
    Ok(split_line(line)
        .first()
        .is_some_and(|w| tables.global_vars().is_ok_and(|t| t.has_value(w))))
}

fn global_reference(line: &str, tables: &QuestTables) -> QResult<i32> {
    match split_line(line).first() {
        Some(w) if tables.global_vars()?.has_value(w) => {
            parse_int(Some(tables.global_vars()?.value("id", w)?))
        }
        _ => Ok(-1),
    }
}

fn is_new_task_or_line_break(line: &str, tables: &QuestTables) -> QResult<bool> {
    Ok(starts_with_ci(line, "variable")
        || line.contains("task:")
        || (starts_with_ci(line, "until") && line.contains("performed:"))
        || is_global_reference(line, tables)?
        || js_trim(line).is_empty())
}

/// `_readBlock`: lines up to the next blank one, tabs trimmed from both ends; `i` is left on the blank line.
fn read_block(lines: &[&str], i: &mut usize) -> Vec<String> {
    let mut out = Vec::new();
    loop {
        out.push(lines[*i].trim_matches('\t').to_string());
        if *i + 1 >= lines.len() {
            break;
        }
        *i += 1;
        if js_trim(lines[*i]).is_empty() {
            break;
        }
    }
    out
}

fn parse_qbn(
    quest: &mut Quest,
    lines: &[&str],
    ctx: &mut ParseCtx,
    next_uid: &mut u64,
) -> QResult<()> {
    let mut found_headless = false;
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        if js_trim(line).is_empty() {
            i += 1;
            continue;
        }
        let decl = [
            ("clock", DeclKind::Clock),
            ("item", DeclKind::Item),
            ("person", DeclKind::Person),
            ("foe", DeclKind::Foe),
            ("place", DeclKind::Place),
        ]
        .into_iter()
        .find(|(word, _)| starts_with_ci(line, word));
        if let Some((_, kind)) = decl {
            let mut resource = parse_resource(kind, line, ctx)?;
            crate::bind::bind_resource(quest, &mut resource, line, ctx)?;
            quest.add_resource(resource)?;
        } else if starts_with_ci(line, "variable") {
            quest.add_task(read_task(&[line.to_string()], -1, ctx, next_uid)?);
        } else if line.contains("task:")
            || (starts_with_ci(line, "until") && line.contains("performed:"))
        {
            let block = read_block(lines, &mut i);
            quest.add_task(read_task(&block, -1, ctx, next_uid)?);
        } else if is_global_reference(line, ctx.tables)? {
            let has_body =
                i + 1 != lines.len() && !is_new_task_or_line_break(lines[i + 1], ctx.tables)?;
            let global = global_reference(line, ctx.tables)?;
            let block = if has_body {
                read_block(lines, &mut i)
            } else {
                vec![line.to_string()]
            };
            quest.add_task(read_task(&block, global, ctx, next_uid)?);
        } else if !found_headless {
            let block = read_block(lines, &mut i);
            quest.add_task(read_task(&block, -1, ctx, next_uid)?);
            found_headless = true;
        } else {
            return err(format!("Unknown line signature encounted '{line}'."));
        }
        i += 1;
    }
    Ok(())
}

/// `new Task(quest, lines, globalVar)`: the header, then each line read into an action or kept pending.
fn read_task(
    lines: &[String],
    global_var: i32,
    ctx: &mut ParseCtx,
    next_uid: &mut u64,
) -> QResult<Task> {
    let mut task = Task {
        symbol: Symbol::default(),
        target: None,
        triggered: false,
        prev_triggered: false,
        kind: TaskType::Standard,
        dropped: false,
        global_var_name: String::new(),
        global_var_link: -1,
        has_trigger_conditions: false,
        actions: Vec::new(),
        pending_lines: Vec::new(),
    };
    let mut first = 0;
    let header = lines.first().map_or("", String::as_str);
    let mut named = true;
    if global_var != -1 {
        first = 1;
        task.kind = TaskType::GlobalVarLink;
        task.global_var_link = global_var;
        match compile!(r"(?<globalVarName>[a-zA-Z0-9_.]+) (?<symbol>[a-zA-Z0-9_.]+)")
            .captures(header)
        {
            Some(c) => {
                task.global_var_name = c
                    .name("globalVarName")
                    .map_or("", |m| m.as_str())
                    .to_string();
                task.symbol = Symbol::new(c.name("symbol").map_or("", |m| m.as_str()));
            }
            None => named = false,
        }
    } else {
        let headers = [
            compile!(r"(?<symbol>[a-zA-Z0-9_.]+) (?<task>task):"),
            compile!(r"until (?<sym2>[a-zA-Z0-9_.]+) (?<persist>performed:)"),
            compile!(r"(?<variable>variable) (?<sym3>[a-zA-Z0-9_.]+)"),
        ];
        match match_first(header, &headers) {
            Some(c) => {
                first = 1;
                if let Some(s) = c.name("task").and(c.name("symbol")) {
                    task.symbol = Symbol::new(s.as_str());
                } else if let Some(s) = c.name("persist").and(c.name("sym2")) {
                    task.kind = TaskType::PersistUntil;
                    task.target = Some(Symbol::new(s.as_str()));
                    task.triggered = true;
                    *next_uid += 1;
                    task.symbol = Symbol::new(&next_uid.to_string());
                } else if let Some(s) = c.name("variable").and(c.name("sym3")) {
                    task.kind = TaskType::Variable;
                    task.symbol = Symbol::new(s.as_str());
                }
            }
            None => {
                task.kind = TaskType::Headless;
                task.triggered = true;
                *next_uid += 1;
                task.symbol = Symbol::new(&next_uid.to_string());
            }
        }
    }
    for line in lines.iter().skip(first) {
        match action::create(line, ctx)? {
            Some(a) => {
                task.has_trigger_conditions |= a.is_trigger_condition();
                task.actions.push(a);
            }
            None => task.pending_lines.push(line.clone()),
        }
    }
    if !named {
        return err("Cannot read properties of null (reading 'name')");
    }
    Ok(task)
}

/// `get item` of a gold reward the script also gives with `give pc` tells the reward hook (GetItem's `theReward`).
fn mark_rewards(quest: &mut Quest) {
    let given: Vec<String> = quest
        .tasks
        .iter()
        .flat_map(|t| &t.actions)
        .filter_map(|a| match &a.kind {
            Kind::GivePc(g) => Some(g.item_symbol.name.clone()),
            _ => None,
        })
        .collect();
    for a in quest.tasks.iter_mut().flat_map(|t| &mut t.actions) {
        if let Kind::GetItem(g) = &mut a.kind {
            g.the_reward = given.contains(&g.item_symbol.name);
        }
    }
}
