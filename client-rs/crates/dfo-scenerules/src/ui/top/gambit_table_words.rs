//! The King's Gambit's words (`src/ui/gambitTableWords.js`): every sentence the table says, each one pattern through
//! the text core (`t`, `cards.kingsGambit.*`), its numbers the law's own constants. The panel's model
//! ([`super::gambit_hud_model`]) and the table's half read them.
//!
//! A unit is named by the host's own lookup (the JS's getLocalizedEnemyName: a pack's name for the creature, else the
//! law's), so every word that names a unit takes that lookup as [`Names`]. A king is "{name}, King of {crown}" off the
//! Bay deck's crowns (src/render/cardFaces.js SUIT_CROWNS, each crown's King).

use serde::Serialize;
use serde_json::{json, Value};

use dfo_arena::gambit::law::{
    hazard_damage, kg_kings, roster_unit, GambitHazard, GambitPiece, GambitUnit, KG_ACTIONS_PER_TURN, KG_BLOW_LOW,
    KG_BLOW_SPREAD, KG_COLS, KG_HAZARD_SPAWN_EVERY, KG_KING_HP, KG_KING_LEVEL, KG_MAX_UNITS, KG_MOVE_RANGE,
    KG_POINT_BUDGET, KG_POTIONS_PER_SIDE, KG_POTION_HEAL, KG_RANGED_COST_FACTOR, KG_RANGED_RANGE, KG_ROWS,
};
use dfo_arena::gambit::session::{crown_index, GAMBIT_STAKE_MULTS, GAMBIT_WIN_PAYS};
use dfo_arena::gambit::stakes::GAMBIT_ONLINE_STAKES;
use dfo_arena::gambit::table::{GAMBIT_IDLE_TURNS, GAMBIT_TURN_MS};

use crate::js::{number_to_string as num_str, round, t, to_number, truthy};

/// A unit's name as the player reads it (`unitName(id)`): the host's lookup, by the unit's mobile type.
pub type Names<'a> = &'a dyn Fn(i64) -> String;

/// `pct(x)`: percent of a factor, as the guide says it ("35% more").
fn pct(x: f64) -> f64 {
    round(x * 100.0)
}

/// SUIT_CROWNS' King of each crown, in the crowns' order: the King's name and the crown's.
const CROWN_KINGS: [(&str, &str); 4] =
    [("Gortwog", "Orsinium"), ("Camaron", "Sentinel"), ("Eadwyre", "Wayrest"), ("Gothryd", "Daggerfall")];

fn crown_king(crown: Option<&str>) -> Value {
    let (name, crown) = CROWN_KINGS[crown_index(crown)];
    json!({ "name": name, "crown": crown })
}

/// `crowns[side]` as a crown key (None for a side or a value the list lacks).
pub fn crown_of(crowns: &Value, side: i64) -> Option<&str> {
    usize::try_from(side).ok().and_then(|s| crowns.get(s)).and_then(Value::as_str)
}

// ── THE NAMES ──────────────────────────────────────────────────────────────────────────────────────────────────────

/// `kingName(crown)`: a king's whole title, "{name}, King of {crown}".
pub fn king_name(crown: Option<&str>) -> String {
    t("cards.kingsGambit.king.name", "{name}, King of {crown}", &crown_king(crown))
}
/// `kingShort(crown)`: a king inside a sentence, "King {name}".
pub fn king_short(crown: Option<&str>) -> String {
    t("cards.kingsGambit.king.short", "King {name}", &json!({ "name": crown_king(crown)["name"] }))
}
/// `pieceName(p, crowns)`: a king's by its side's crown (`crowns` the two sides' keys, a JS list), a unit's by its
/// kind.
pub fn piece_name(p: &GambitPiece, crowns: &Value, names: Names) -> String {
    if p.king {
        king_short(crown_of(crowns, p.side))
    } else {
        names(p.unit)
    }
}

/// `tierName(key)`.
pub fn tier_name(key: &str) -> String {
    match key {
        "amateur" => t("cards.kingsGambit.tier.amateur.name", "Amateur", &json!({})),
        "seasoned" => t("cards.kingsGambit.tier.seasoned.name", "Seasoned", &json!({})),
        "veteran" => t("cards.kingsGambit.tier.veteran.name", "Veteran", &json!({})),
        _ => t("cards.kingsGambit.tier.grandmaster.name", "Grandmaster", &json!({})),
    }
}
/// `tierBlurb(key)`.
pub fn tier_blurb(key: &str) -> String {
    match key {
        "amateur" => {
            t("cards.kingsGambit.tier.amateur.blurb", "A few drinks in, and barely sure of the rules.", &json!({}))
        }
        "seasoned" => t("cards.kingsGambit.tier.seasoned.blurb", "Plays most nights, and knows the game.", &json!({})),
        "veteran" => {
            t("cards.kingsGambit.tier.veteran.blurb", "A shrewd tactician who rarely makes a mistake.", &json!({}))
        }
        _ => {
            t("cards.kingsGambit.tier.grandmaster.blurb", "Legendary across Tamriel. Bring your best army.", &json!({}))
        }
    }
}
/// `layoutName(key)`: a board's name by the law's layout key.
pub fn layout_name(key: &str) -> String {
    match key {
        "pillared-hall" => t("cards.kingsGambit.layout.pillaredHall", "Pillared hall", &json!({})),
        "guard-rooms" => t("cards.kingsGambit.layout.guardRooms", "Guard rooms", &json!({})),
        "ruined-keep" => t("cards.kingsGambit.layout.ruinedKeep", "Ruined keep", &json!({})),
        "moat-and-bridges" => t("cards.kingsGambit.layout.moatAndBridges", "Moat and bridges", &json!({})),
        _ => t("cards.kingsGambit.layout.openField", "Open field", &json!({})),
    }
}
/// `hazardName(kind)`.
pub fn hazard_name(kind: &str) -> String {
    match kind {
        "fire" => t("cards.kingsGambit.hazard.fire", "Fire", &json!({})),
        "spikes" => t("cards.kingsGambit.hazard.spikes", "Spikes", &json!({})),
        _ => t("cards.kingsGambit.hazard.poison", "Poison", &json!({})),
    }
}

// ── THE FOUR BLOCKS ────────────────────────────────────────────────────────────────────────────────────────────────

/// `gambitWhat()`: what this is.
pub fn gambit_what() -> String {
    t(
        "cards.kingsGambit.what",
        "The King's Gambit is a game of armies and kings, played on a board of {cols} by {rows, plural, one {# cell} other {# cells}}. Each side protects its king. Defeat the other king to win.",
        &json!({ "cols": KG_COLS, "rows": KG_ROWS }),
    )
}

/// One paragraph of the guide.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Para {
    pub head: String,
    pub body: String,
}

fn para(hk: &str, head: &str, bk: &str, body: &str, args: Value) -> Para {
    Para { head: t(hk, head, &json!({})), body: t(bk, body, &args) }
}

/// `gambitGuide(online)`: how the game works, seven short paragraphs. Online (`Some(gold)`), the first two are
/// another player's and that table's gold, never a regular's.
pub fn gambit_guide(online: Option<bool>) -> Vec<Para> {
    let [a, b, c] = GAMBIT_STAKE_MULTS;
    let mut out = match online {
        Some(gold) => vec![
            para(
                "cards.kingsGambit.guide.online.head",
                "Play another player",
                "cards.kingsGambit.guide.online.body",
                "Sit at the board, build your army and press Ready. The game starts when both players are ready. Each turn lasts {s} seconds. If your clock runs out {idle, plural, one {# turn} other {# turns}} in a row, you lose.",
                json!({ "s": GAMBIT_TURN_MS / 1000.0, "idle": GAMBIT_IDLE_TURNS }),
            ),
            if gold {
                let stakes: Vec<String> = GAMBIT_ONLINE_STAKES.iter().map(|x| num_str(*x)).collect();
                para(
                    "cards.kingsGambit.guide.onlineGold.head",
                    "Stake gold",
                    "cards.kingsGambit.guide.onlineGold.body",
                    "At the gold table both players stake the same amount: {stakes} gold. The winner takes the pot, both stakes. If you lose, forfeit, leave mid-game or let the clock run out, the other player takes it.",
                    json!({ "stakes": stakes.join(", ") }),
                )
            } else {
                para(
                    "cards.kingsGambit.guide.onlineFun.head",
                    "For fun",
                    "cards.kingsGambit.guide.onlineFun.body",
                    "No gold changes hands at this table. A game between two registered accounts counts on the season board.",
                    json!({}),
                )
            },
        ],
        None => vec![
            para(
                "cards.kingsGambit.guide.regular.head",
                "Choose a regular",
                "cards.kingsGambit.guide.regular.body",
                "Each regular plays at a rank. A higher rank means a bigger army, more potions, fewer blunders and a higher minimum stake.",
                json!({}),
            ),
            para(
                "cards.kingsGambit.guide.stake.head",
                "Put down your stake",
                "cards.kingsGambit.guide.stake.body",
                "Stake {a}, {b} or {c} times the regular's minimum stake. If you win, you get back {pay} times your stake. If you lose, forfeit or stand up mid-game, the regular keeps it.",
                json!({ "a": a, "b": b, "c": c, "pay": GAMBIT_WIN_PAYS }),
            ),
        ],
    };
    out.extend([
        para(
            "cards.kingsGambit.guide.army.head",
            "Build your army",
            "cards.kingsGambit.guide.army.body",
            "Up to {units, plural, one {# unit} other {# units}} for {points, plural, one {# point} other {# points}}. Stronger units cost more, and ranged units cost {pct}% extra. Your king joins for free.",
            json!({ "units": KG_MAX_UNITS, "points": KG_POINT_BUDGET, "pct": pct(KG_RANGED_COST_FACTOR - 1.0) }),
        ),
        para(
            "cards.kingsGambit.guide.turn.head",
            "Take your turn",
            "cards.kingsGambit.guide.turn.body",
            "{actions, plural, one {# action} other {# actions}} a turn: move a piece up to {move, plural, one {# cell} other {# cells}}, strike, or give one of your pieces a potion that heals {heal} health. You have {potions, plural, one {# potion} other {# potions}} a game.",
            json!({ "actions": KG_ACTIONS_PER_TURN, "move": KG_MOVE_RANGE, "heal": KG_POTION_HEAL, "potions": KG_POTIONS_PER_SIDE }),
        ),
        para(
            "cards.kingsGambit.guide.strike.head",
            "Strike",
            "cards.kingsGambit.guide.strike.body",
            "A melee piece strikes the cell next to it. A ranged piece shoots up to {range, plural, one {# cell} other {# cells}} when nothing is in the way. A hit does {low}% to {high}% of the attacker's attack.",
            json!({ "range": KG_RANGED_RANGE, "low": pct(KG_BLOW_LOW), "high": pct(KG_BLOW_LOW + KG_BLOW_SPREAD) }),
        ),
        para(
            "cards.kingsGambit.guide.ground.head",
            "Mind the ground",
            "cards.kingsGambit.guide.ground.body",
            "Walls and pillars block movement and shots. Water blocks movement, but shots pass over it. Every {every, plural, one {round} other {# rounds}}, warning cells turn into fire ({fire}), spikes ({spikes}) or poison ({poison}). A piece that ends its turn on one loses that much health.",
            json!({
                "every": KG_HAZARD_SPAWN_EVERY,
                "fire": hazard_damage("fire"),
                "spikes": hazard_damage("spikes"),
                "poison": hazard_damage("poison"),
            }),
        ),
        para(
            "cards.kingsGambit.guide.win.head",
            "Win",
            "cards.kingsGambit.guide.win.body",
            "Defeat the other king, or every piece on the other side.",
            json!({}),
        ),
    ]);
    out
}

/// One term of the words block.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Term {
    pub term: String,
    pub meaning: String,
}

const ONLINE_WORDS: [(&str, &str, &str); 6] = [
    (
        "ready",
        "Ready",
        "Your army is built and, at the gold table, your stake is placed. The game starts when both players are ready.",
    ),
    (
        "clock",
        "Turn clock",
        "Each turn lasts {s} seconds. If it runs out {idle, plural, one {# turn} other {# turns}} in a row, you lose.",
    ),
    ("pot", "Pot", "Both stakes, held by the table. The winner takes all of it."),
    ("season", "Season board", "The season's ranking of rated games."),
    ("rated", "Rated game", "A game between two registered accounts. It moves both players' ratings."),
    (
        "grandmaster",
        "Grandmaster (the title)",
        "The title held by the season board's top player. It is separate from the regulars' Grandmaster rank.",
    ),
];

const WORDS: [(&str, &str, &str); 27] = [
    ("regular", "Regular", "A tavern local at this table who plays against you."),
    ("tier", "Tier", "How strong a regular plays: Amateur, Seasoned, Veteran or Grandmaster."),
    ("blunder", "Blunder", "A careless move a regular makes now and then. Lower-ranked regulars blunder more often."),
    ("leastStake", "Minimum stake", "The smallest stake a regular will play for."),
    ("stake", "Stake", "The gold you bet. The table holds it until the game ends."),
    ("forFun", "For fun", "A game with no gold at stake: any game against a regular online or one who has paid out all they will tonight, and any game at a no-gold table."),
    ("crown", "Crown", "The kingdom whose King leads your army."),
    ("king", "King", "Your most important piece. If your king falls, you lose."),
    ("army", "Army", "The units you take into the game."),
    ("points", "Points", "What you build your army with. Never gold."),
    ("level", "Level", "How experienced a unit is. Higher levels hit harder."),
    ("health", "Health", "How much damage a piece can take before it falls."),
    ("attack", "Attack", "How hard a piece strikes."),
    ("melee", "Melee", "Strikes only the cell next to it."),
    ("ranged", "Ranged", "Shoots from a distance when nothing is in the way."),
    ("autofill", "Auto-fill", "Fills the rest of your army for you."),
    ("action", "Turn and action", "Each turn gives you actions: a move, a strike or a potion is one."),
    ("move", "Move", "A piece walks a few cells, around walls, pillars and water."),
    ("potion", "Potion", "Heals one of your pieces. Each side has a few a game."),
    ("round", "Round", "Your turn and the other side's together."),
    ("hazard", "Fire, Spikes and Poison", "Hazards on the board. A piece that ends its turn on one is hurt."),
    ("warning", "Warning", "A cell where a hazard is coming. It hurts nobody yet."),
    ("ground", "Wall, Pillar and Water", "Cells no piece can walk on. Walls and pillars also block shots. Water does not."),
    ("layout", "Layout", "The shape of the board, chosen at random each game."),
    ("reach", "Reach", "The cells a piece can move to now."),
    ("range", "Range and Target", "The cells a piece can strike, and a foe it can strike now."),
    ("fallen", "Fallen", "The pieces a side has lost."),
];
const FORFEIT_WORD: (&str, &str, &str) = ("forfeit", "Forfeit", "You give up the game and lose your stake.");

/// `gambitWords(online)`: each term over its meaning; at the board online, the words it prints too.
pub fn gambit_words(online: bool) -> Vec<Term> {
    let args = json!({ "s": GAMBIT_TURN_MS / 1000.0, "idle": GAMBIT_IDLE_TURNS });
    let online_words = if online { &ONLINE_WORDS[..] } else { &[] };
    online_words
        .iter()
        .chain(WORDS.iter())
        .chain(std::iter::once(&FORFEIT_WORD))
        .map(|(k, term, meaning)| Term {
            term: t(&format!("cards.kingsGambit.words.{k}.term"), term, &json!({})),
            meaning: t(&format!("cards.kingsGambit.words.{k}.meaning"), meaning, &args),
        })
        .collect()
}

// ── THE SETUP ─────────────────────────────────────────────────────────────────────────────────────────────────────

/// A regular's row as `regularLines` words it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RegularLines {
    pub tier: String,
    pub fields: String,
    pub least: String,
    pub blurb: String,
    pub night: String,
}

/// `regularLines(r, friendly)`: what makes the tier hard, the least stake, what is left of the night. `tier` is the
/// regular's tier record (`key`, `budget`, `potions`, `blunder`, `stake`).
pub fn regular_lines(tier: &Value, night_left: &Value, for_fun: bool, friendly: bool) -> RegularLines {
    let blunder = pct(to_number(tier.get("blunder")));
    let key = tier.get("key").and_then(Value::as_str).unwrap_or("").to_string();
    let fields = if blunder > 0.0 {
        t(
            "cards.kingsGambit.regular.fields",
            "An army of {points, plural, one {# point} other {# points}} - {potions, plural, one {# potion} other {# potions}} - blunders {pct}% of the time",
            &json!({ "points": tier.get("budget"), "potions": tier.get("potions"), "pct": blunder }),
        )
    } else {
        t(
            "cards.kingsGambit.regular.fieldsNever",
            "An army of {points, plural, one {# point} other {# points}} - {potions, plural, one {# potion} other {# potions}} - never blunders",
            &json!({ "points": tier.get("budget"), "potions": tier.get("potions") }),
        )
    };
    let night = if friendly {
        t("cards.kingsGambit.regular.online", "Online, the regulars play for fun", &json!({}))
    } else if for_fun {
        t("cards.kingsGambit.regular.forFun", "Plays for fun tonight", &json!({}))
    } else {
        t(
            "cards.kingsGambit.regular.nightLeft",
            "Can still pay {left, number} gold tonight",
            &json!({ "left": night_left }),
        )
    };
    RegularLines {
        tier: tier_name(&key),
        fields,
        least: t(
            "cards.kingsGambit.regular.least",
            "Sits down for {stake, number} gold or more",
            &json!({ "stake": tier.get("stake") }),
        ),
        blurb: tier_blurb(&key),
        night,
    }
}
/// `stakeLabel(m, gold)`: a stake's tile.
pub fn stake_label(m: f64, gold: f64) -> String {
    t("cards.kingsGambit.stake.pick", "×{m} - {gold, number} gold", &json!({ "m": m, "gold": gold }))
}
/// `stakeWhat(stake, name)`: what the stake does, said before it is put down.
pub fn stake_what(stake: f64, name: &Value) -> String {
    t(
        "cards.kingsGambit.stake.what",
        "Win: you take back {pay, number} gold. Lose, forfeit or stand up mid-game: {name} keeps your {stake, number} gold.",
        &json!({ "pay": stake * GAMBIT_WIN_PAYS as f64, "stake": stake, "name": name }),
    )
}
/// `stakePurse(gold, stake)`: a pick past the purse.
pub fn stake_purse(gold: f64, stake: f64) -> String {
    t(
        "cards.kingsGambit.stake.purse",
        "You have {gold, number} gold, which is not enough for a stake of {stake, number}.",
        &json!({ "gold": gold, "stake": stake }),
    )
}
/// `stakeNight(name, left)`: a pick past the regular's night.
pub fn stake_night(name: &Value, left: &Value) -> String {
    t(
        "cards.kingsGambit.stake.night",
        "{name} can pay out only {left, number} gold more tonight.",
        &json!({ "name": name, "left": left }),
    )
}
/// `kingLine()`: the king's line under the crowns.
pub fn king_line() -> String {
    t(
        "cards.kingsGambit.king.line",
        "The crown only changes how your king looks. Every king plays the same: level {level}, {hp} health, attack {attack}.",
        &json!({ "level": KG_KING_LEVEL, "hp": KG_KING_HP, "attack": kg_kings()[0].atk }),
    )
}

// ── THE ARMY ──────────────────────────────────────────────────────────────────────────────────────────────────────

/// `unitLine(u)`: a unit's numbers in words.
pub fn unit_line(u: &GambitUnit) -> String {
    if u.ranged {
        t(
            "cards.kingsGambit.unit.ranged",
            "Level {level} - Health {hp} - Attack {attack} - Ranged ({range, plural, one {# cell} other {# cells}})",
            &json!({ "level": u.level, "hp": u.hp, "attack": u.atk, "range": KG_RANGED_RANGE }),
        )
    } else {
        t(
            "cards.kingsGambit.unit.melee",
            "Level {level} - Health {hp} - Attack {attack} - Melee",
            &json!({ "level": u.level, "hp": u.hp, "attack": u.atk }),
        )
    }
}
/// `unitCost(cost)`: a unit's cost in points.
pub fn unit_cost(cost: i64) -> String {
    t("cards.kingsGambit.unit.cost", "{cost, plural, one {# point} other {# points}}", &json!({ "cost": cost }))
}
/// `unitChips(u)`: a tile's chips: level, health, attack, melee or ranged, cost.
pub fn unit_chips(u: &GambitUnit) -> Vec<String> {
    vec![
        t("cards.kingsGambit.chip.level", "Lv {n}", &json!({ "n": u.level })),
        t("cards.kingsGambit.chip.health", "HP {n}", &json!({ "n": u.hp })),
        t("cards.kingsGambit.chip.attack", "Atk {n}", &json!({ "n": u.atk })),
        if u.ranged {
            t("cards.kingsGambit.chip.ranged", "Ranged", &json!({}))
        } else {
            t("cards.kingsGambit.chip.melee", "Melee", &json!({}))
        },
        t("cards.kingsGambit.chip.cost", "{n} pts", &json!({ "n": u.cost })),
    ]
}
/// `armyPointsLeft(left)`.
pub fn army_points_left(left: i64) -> String {
    t(
        "cards.kingsGambit.army.pointsLeft",
        "Points left {left} of {budget}",
        &json!({ "left": left, "budget": KG_POINT_BUDGET }),
    )
}
/// `unitsHeld(n)`.
pub fn units_held(n: usize) -> String {
    t("cards.kingsGambit.army.units", "Units {n} of {max}", &json!({ "n": n, "max": KG_MAX_UNITS }))
}
/// `armyKingLine(crown)`: the king's line under the army.
pub fn army_king_line(crown: Option<&str>) -> String {
    t(
        "cards.kingsGambit.army.king",
        "Your king: {king} (free). If your king falls, you lose.",
        &json!({ "king": king_name(crown) }),
    )
}
/// `unitJoined(id)`.
pub fn unit_joined(id: i64, names: Names) -> String {
    t("cards.kingsGambit.army.joined", "{name} joins your army.", &json!({ "name": names(id) }))
}
/// `unitLeft(id)`.
pub fn unit_left(id: i64, names: Names) -> String {
    t("cards.kingsGambit.army.left", "{name} leaves your army.", &json!({ "name": names(id) }))
}
/// `unitTooDear(id, left)`.
pub fn unit_too_dear(id: i64, left: i64, names: Names) -> String {
    t(
        "cards.kingsGambit.army.tooDear",
        "{name} costs {cost, plural, one {# point} other {# points}}; you have {left} left.",
        &json!({ "name": names(id), "cost": roster_unit(id).map_or(0, |u| u.cost), "left": left }),
    )
}
/// `armyFull()`.
pub fn army_full() -> String {
    t(
        "cards.kingsGambit.army.full",
        "Your army is full: {max, plural, one {# unit} other {# units}}.",
        &json!({ "max": KG_MAX_UNITS }),
    )
}

// ── THE TURN ──────────────────────────────────────────────────────────────────────────────────────────────────────

/// `actionsLeft(n)`.
pub fn actions_left(n: i64) -> String {
    t("cards.kingsGambit.turn.actions", "{n} of {max} actions left", &json!({ "n": n, "max": KG_ACTIONS_PER_TURN }))
}
/// `actionsLeftOf(name, n)`: a watcher's, whose actions they are.
pub fn actions_left_of(name: &Value, n: i64) -> String {
    t(
        "cards.kingsGambit.turn.actionsOf",
        "{name}: {n} of {max} actions left",
        &json!({ "name": name, "n": n, "max": KG_ACTIONS_PER_TURN }),
    )
}

/// `refusalWords(word, { piece, target })`: a word the law answers, said to the player.
pub fn refusal_words(word: &str, piece: &str, target: &str) -> String {
    match word {
        "full" => t("cards.kingsGambit.refuse.full", "{piece} is at full health.", &json!({ "piece": piece })),
        "potions" => t("cards.kingsGambit.refuse.potions", "You have no potions left.", &json!({})),
        "cell" => t("cards.kingsGambit.refuse.cell", "{piece} cannot reach that cell.", &json!({ "piece": piece })),
        "range" => t("cards.kingsGambit.refuse.range", "{target} is out of range.", &json!({ "target": target })),
        "target" => t("cards.kingsGambit.refuse.target", "Strike a piece of the other side.", &json!({})),
        "piece" => t("cards.kingsGambit.refuse.piece", "Choose one of your own pieces.", &json!({})),
        "turn" => t("cards.kingsGambit.refuse.turn", "It is not your turn.", &json!({})),
        "ending" => t("cards.kingsGambit.refuse.ending", "Your turn is ending.", &json!({})),
        "over" => t("cards.kingsGambit.refuse.over", "The game is over.", &json!({})),
        "empty" => t("cards.kingsGambit.refuse.empty", "Your army needs one unit at least.", &json!({})),
        "units" => t(
            "cards.kingsGambit.refuse.units",
            "Your army is full: {max, plural, one {# unit} other {# units}}.",
            &json!({ "max": KG_MAX_UNITS }),
        ),
        "points" => t(
            "cards.kingsGambit.refuse.points",
            "Your army costs more than {points, plural, one {# point} other {# points}}.",
            &json!({ "points": KG_POINT_BUDGET }),
        ),
        "rand" => {
            t("cards.kingsGambit.refuse.rand", "The table could not deal this game. Nothing was lost.", &json!({}))
        }
        _ => t("cards.kingsGambit.refuse.shape", "That cannot be done now.", &json!({})),
    }
}

// ── THE INFORMATION BOX ───────────────────────────────────────────────────────────────────────────────────────────

/// `listOf(names)`: names as English lists them (`Intl.ListFormat` en, conjunction: "A, B, and C").
pub fn list_of(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [a] => a.clone(),
        [a, b] => format!("{a} and {b}"),
        [rest @ .., last] => format!("{}, and {last}", rest.join(", ")),
    }
}
/// `cellWords({tile, hazard, round})`: a cell, described: a hazard, a warning, ground no piece walks on, open floor.
pub fn cell_words(tile: i64, hazard: Option<&GambitHazard>, round: i64) -> String {
    if let Some(h) = hazard.filter(|h| h.active) {
        return t(
            "cards.kingsGambit.cell.hazard",
            "{kind}: a piece that ends its turn here loses {damage} health.",
            &json!({ "kind": hazard_name(&h.kind), "damage": hazard_damage(&h.kind) }),
        );
    }
    if let Some(h) = hazard {
        return t(
            "cards.kingsGambit.cell.warning",
            "Warning: this cell becomes {kind, select, fire {fire} spikes {spikes} other {poison}} at the end of round {round}. It is harmless until then.",
            &json!({ "kind": h.kind, "round": round }),
        );
    }
    match tile {
        1 => t(
            "cards.kingsGambit.cell.wall",
            "A wall: no piece walks through it, and it blocks a ranged shot.",
            &json!({}),
        ),
        2 => t(
            "cards.kingsGambit.cell.pillar",
            "A pillar: no piece walks through it, and it blocks a ranged shot.",
            &json!({}),
        ),
        3 => t(
            "cards.kingsGambit.cell.water",
            "Water: it cannot be crossed on foot, but ranged attacks pass over it.",
            &json!({}),
        ),
        _ => t("cards.kingsGambit.cell.floor", "Open floor.", &json!({})),
    }
}
/// `pieceInfoLines(x)`: a piece's side, its numbers, its reach, whom it can strike now, its cell's hazard, a king's
/// warning.
pub fn piece_info_lines(
    name: &str,
    mine: bool,
    regular: &str,
    p: &GambitPiece,
    foes: &[String],
    hazard: Option<&str>,
) -> Vec<String> {
    let mut lines = vec![
        if mine {
            t("cards.kingsGambit.info.mine", "{name} - yours", &json!({ "name": name }))
        } else {
            t("cards.kingsGambit.info.theirs", "{name} - {regular}'s", &json!({ "name": name, "regular": regular }))
        },
        if p.ranged {
            t(
                "cards.kingsGambit.info.ranged",
                "Level {level} - Attack {attack} - Ranged: shoots up to {range, plural, one {# cell} other {# cells}}",
                &json!({ "level": p.level, "attack": p.atk, "range": KG_RANGED_RANGE }),
            )
        } else {
            t(
                "cards.kingsGambit.info.melee",
                "Level {level} - Attack {attack} - Melee: strikes the cell next to it",
                &json!({ "level": p.level, "attack": p.atk }),
            )
        },
        t("cards.kingsGambit.info.health", "Health {hp} of {max}", &json!({ "hp": p.hp, "max": p.max_hp })),
        t(
            "cards.kingsGambit.info.moves",
            "Moves up to {move, plural, one {# cell} other {# cells}} a move.",
            &json!({ "move": KG_MOVE_RANGE }),
        ),
        t(
            "cards.kingsGambit.info.foes",
            "{n, plural, =0 {No foe in range now.} one {In range now: {names}.} other {# foes in range now: {names}.}}",
            &json!({ "n": foes.len(), "names": list_of(foes) }),
        ),
    ];
    if let Some(h) = hazard.filter(|h| !h.is_empty()) {
        lines.push(h.to_string());
    }
    if p.king {
        lines.push(if mine {
            t("cards.kingsGambit.info.kingMine", "If this king falls, you lose.", &json!({}))
        } else {
            t("cards.kingsGambit.info.kingTheirs", "If this king falls, {name} loses.", &json!({ "name": regular }))
        });
    }
    lines
}

// ── THE HEADERS, THE SECTIONS AND THE PRESSES ─────────────────────────────────────────────────────────────────────

/// `gambitTitle({phase, round, mine, name})`: the panel's header by its stage.
pub fn gambit_title(phase: &str, round: i64, mine: bool, name: &Value) -> String {
    match phase {
        "battle" if mine => t("cards.kingsGambit.title.mine", "Round {round} - your turn", &json!({ "round": round })),
        "battle" => t(
            "cards.kingsGambit.title.theirs",
            "Round {round} - {name}'s turn",
            &json!({ "round": round, "name": name }),
        ),
        "army" => t("cards.kingsGambit.title.army", "The King's Gambit: your army", &json!({})),
        "over" => t("cards.kingsGambit.title.over", "The King's Gambit: the result", &json!({})),
        _ => t("cards.kingsGambit.title.setup", "The King's Gambit", &json!({})),
    }
}

const HEADS: [(&str, &str); 10] = [
    ("regulars", "Choose a regular"),
    ("stake", "Your stake"),
    ("crown", "Your king"),
    ("unit", "The unit"),
    ("grid", "Recruit"),
    ("army", "Your army"),
    ("info", "The information box"),
    ("armies", "Armies"),
    ("guide", "How The King's Gambit works"),
    ("words", "What the words mean"),
];
/// `GAMBIT_HEADS[k]`: a section's head (empty for a key the table lacks).
pub fn head(k: &str) -> String {
    HEADS
        .iter()
        .find(|h| h.0 == k)
        .map_or_else(String::new, |(k, en)| t(&format!("cards.kingsGambit.head.{k}"), en, &json!({})))
}

const PRESS: [(&str, &str); 19] = [
    ("next", "Build your army"),
    ("autofill", "Auto-fill"),
    ("clear", "Clear"),
    ("back", "Back"),
    ("remove", "Remove"),
    ("startFun", "Start the battle"),
    ("endTurn", "End turn"),
    ("forfeitFun", "Forfeit"),
    ("armed", "Press again to confirm"),
    ("stand", "Stand up"),
    ("again", "Play again"),
    ("changeArmy", "Change army"),
    ("otherRegular", "Choose another regular"),
    ("leave", "Leave the table"),
    ("moveHere", "Move here"),
    ("cancel", "Cancel"),
    ("more", "More"),
    ("holdem", "Play Hold'em instead"),
    ("iliac", "Play Iliac Hand instead"),
];
/// `GAMBIT_PRESS[k]`: a press's words (empty for a key the table lacks).
pub fn press(k: &str) -> String {
    PRESS
        .iter()
        .find(|h| h.0 == k)
        .map_or_else(String::new, |(k, en)| t(&format!("cards.kingsGambit.press.{k}"), en, &json!({})))
}
/// `pressStart(stake)`.
pub fn press_start(stake: f64) -> String {
    t("cards.kingsGambit.press.start", "Start the battle and stake {stake, number} gold", &json!({ "stake": stake }))
}
/// `pressForfeit(stake)`.
pub fn press_forfeit(stake: &Value) -> String {
    t("cards.kingsGambit.press.forfeit", "Forfeit - lose {stake, number} gold", &json!({ "stake": stake }))
}
/// `pressStandCost(stake)`.
pub fn press_stand_cost(stake: &Value) -> String {
    t("cards.kingsGambit.press.standCost", "Stand up and lose {stake, number} gold", &json!({ "stake": stake }))
}
/// `pressDrink(piece, healed)`.
pub fn press_drink(piece: &str, healed: i64) -> String {
    t(
        "cards.kingsGambit.press.drink",
        "Give {piece} a potion (+{healed})",
        &json!({ "piece": piece, "healed": healed }),
    )
}
/// `pressStrike(name)`.
pub fn press_strike(name: &str) -> String {
    t("cards.kingsGambit.press.strike", "Strike {name}", &json!({ "name": name }))
}
/// `playGambitWord()`: the press the Hold'em and Iliac Hand panels offer.
pub fn play_gambit_word() -> String {
    t("cards.kingsGambit.press.play", "Play The King's Gambit", &json!({}))
}

// ── THE TURN'S CHIPS ──────────────────────────────────────────────────────────────────────────────────────────────

/// `potionsChip(mine, n, name)`.
pub fn potions_chip(mine: bool, n: i64, name: &Value) -> String {
    if mine {
        t("cards.kingsGambit.chip.potionsMine", "Your potions {n}", &json!({ "n": n }))
    } else {
        t("cards.kingsGambit.chip.potionsTheirs", "{name}'s potions {n}", &json!({ "n": n, "name": name }))
    }
}
/// `fallenChip(mine, n, name)`.
pub fn fallen_chip(mine: bool, n: f64, name: &Value) -> String {
    if mine {
        t("cards.kingsGambit.chip.fallenMine", "Your fallen {n}", &json!({ "n": n }))
    } else {
        t("cards.kingsGambit.chip.fallenTheirs", "{name}'s fallen {n}", &json!({ "n": n, "name": name }))
    }
}
/// `healthOf(hp, max)`.
pub fn health_of(hp: i64, max: i64) -> String {
    t("cards.kingsGambit.armies.health", "{hp} of {max}", &json!({ "hp": hp, "max": max }))
}

// ── THE NEXT STEP ─────────────────────────────────────────────────────────────────────────────────────────────────

/// `nextStep(s, { name, stake, n })`: the next step, one sentence by the reader's state. `a` holds the arguments
/// (a JS object; a missing one reads as the JS's default).
pub fn next_step(s: &str, a: &Value) -> String {
    let name = || a.get("name").filter(|v| !v.is_null()).cloned().unwrap_or(json!(""));
    let n = || a.get("n").filter(|v| !v.is_null()).cloned().unwrap_or(json!(0));
    match s {
        "noRegular" => t("cards.kingsGambit.next.noRegular", "No regular is free to play at this table.", &json!({})),
        "chooseRegular" => t("cards.kingsGambit.next.chooseRegular", "Choose a regular to challenge.", &json!({})),
        "online" => t(
            "cards.kingsGambit.next.online",
            "Online, the regulars play for fun: choose your king, then build your army.",
            &json!({}),
        ),
        "forFun" => t(
            "cards.kingsGambit.next.forFun",
            "{name} plays for fun tonight, so no gold changes hands. Choose your king, then build your army.",
            &json!({ "name": name() }),
        ),
        "short" => t(
            "cards.kingsGambit.next.short",
            "{name} will not sit down for less than {stake, number} gold. Come back with more, or choose another regular.",
            &json!({ "name": name(), "stake": a.get("stake").filter(|v| !v.is_null()).cloned().unwrap_or(json!(0)) }),
        ),
        "chooseStake" => t("cards.kingsGambit.next.chooseStake", "Choose your stake.", &json!({})),
        "chooseKing" => t("cards.kingsGambit.next.chooseKing", "Choose your king, then build your army.", &json!({})),
        "addUnit" => t("cards.kingsGambit.next.addUnit", "Add a unit from the list, or press Auto-fill.", &json!({})),
        "start" => t("cards.kingsGambit.next.start", "Your army is ready: start the battle when you are.", &json!({})),
        "yourTurn" => t(
            "cards.kingsGambit.next.yourTurn",
            "Your turn: {n, plural, one {# action} other {# actions}} left. Choose one of your pieces.",
            &json!({ "n": n() }),
        ),
        "warnings" => t(
            "cards.kingsGambit.next.warnings",
            "Your turn: {n, plural, one {# action} other {# actions}} left. The warnings turn into hazards at the end of this round.",
            &json!({ "n": n() }),
        ),
        "piece" => t(
            "cards.kingsGambit.next.piece",
            "Press a lit cell to move, a ringed foe to strike, or give the piece a potion.",
            &json!({}),
        ),
        "theirTurn" => t("cards.kingsGambit.next.theirTurn", "{name} is taking a turn.", &json!({ "name": name() })),
        "ending" => t("cards.kingsGambit.next.ending", "Your turn is ending.", &json!({})),
        "decided" => t("cards.kingsGambit.next.decided", "The game is decided. The result follows.", &json!({})),
        _ => t("cards.kingsGambit.next.over", "Play again, change your army, or choose another regular.", &json!({})),
    }
}

// ── THE LOG ───────────────────────────────────────────────────────────────────────────────────────────────────────

/// `logLine(e, { regular, names })`: a log line for one of the session's events (a JS object), or None for one the
/// log does not keep. `piece_names(n)` names a piece by its number.
pub fn log_line(e: &Value, regular: &str, piece_names: &dyn Fn(&Value) -> String) -> Option<String> {
    let mine = e.get("side").and_then(Value::as_f64) == Some(0.0);
    let side1 = e.get("side").and_then(Value::as_f64) == Some(1.0);
    let piece = || piece_names(e.get("piece").unwrap_or(&Value::Null));
    let g = |k: &str| e.get(k).cloned().unwrap_or(Value::Null);
    let cells = || e.get("cells").and_then(Value::as_array).map_or(0, Vec::len);
    let ab = |m: &str, mk: &str, th: &str, tk: &str, a: &Value| {
        if mine {
            t(&format!("cards.kingsGambit.log.{mk}"), m, a)
        } else {
            t(&format!("cards.kingsGambit.log.{tk}"), th, a)
        }
    };
    Some(match e.get("t").and_then(Value::as_str).unwrap_or("") {
        "game" => t(
            "cards.kingsGambit.log.game",
            "The board is laid: {layout}.",
            &json!({ "layout": layout_name(e.get("layout").and_then(Value::as_str).unwrap_or("")) }),
        ),
        "move" => {
            let a = json!({ "name": regular, "piece": piece() });
            ab("Your {piece} moves.", "moveMine", "{name}'s {piece} moves.", "moveTheirs", &a)
        }
        "attack" => {
            let a = json!({
                "name": regular,
                "piece": piece(),
                "target": piece_names(e.get("target").unwrap_or(&Value::Null)),
                "damage": g("damage"),
            });
            if truthy(e.get("killed")) {
                ab(
                    "Your {piece} strikes {target} for {damage}. It falls.",
                    "killMine",
                    "{name}'s {piece} strikes your {target} for {damage}. It falls.",
                    "killTheirs",
                    &a,
                )
            } else if truthy(e.get("shot")) {
                ab(
                    "Your {piece} shoots {target} for {damage}.",
                    "shotMine",
                    "{name}'s {piece} shoots your {target} for {damage}.",
                    "shotTheirs",
                    &a,
                )
            } else {
                ab(
                    "Your {piece} strikes {target} for {damage}.",
                    "strikeMine",
                    "{name}'s {piece} strikes your {target} for {damage}.",
                    "strikeTheirs",
                    &a,
                )
            }
        }
        "potion" => {
            let a = json!({ "name": regular, "piece": piece(), "healed": g("healed") });
            ab(
                "Your {piece} drinks a potion: +{healed}.",
                "potionMine",
                "{name}'s {piece} drinks a potion: +{healed}.",
                "potionTheirs",
                &a,
            )
        }
        "hazard" => {
            let a = json!({ "kind": g("kind"), "piece": piece(), "damage": g("damage"), "name": regular });
            if truthy(e.get("killed")) {
                ab(
                    "{kind, select, fire {Fire} spikes {Spikes} other {Poison}} hits your {piece} for {damage}. It falls.",
                    "hazardKillMine",
                    "{kind, select, fire {Fire} spikes {Spikes} other {Poison}} hits {name}'s {piece} for {damage}. It falls.",
                    "hazardKillTheirs",
                    &a,
                )
            } else {
                ab(
                    "{kind, select, fire {Fire} spikes {Spikes} other {Poison}} bites your {piece} for {damage}.",
                    "hazardMine",
                    "{kind, select, fire {Fire} spikes {Spikes} other {Poison}} bites {name}'s {piece} for {damage}.",
                    "hazardTheirs",
                    &a,
                )
            }
        }
        "armed" => t(
            "cards.kingsGambit.log.armed",
            "The warnings turn into hazards: {n, plural, one {# hazard is} other {# hazards are}} now active.",
            &json!({ "n": cells() }),
        ),
        "warning" => t(
            "cards.kingsGambit.log.warning",
            "Warning: {kind, select, fire {fire is} spikes {spikes are} other {poison is}} coming to {n, plural, one {# cell} other {# cells}}.",
            &json!({ "kind": g("kind"), "n": cells() }),
        ),
        "turn" => {
            let a = json!({ "round": g("round"), "name": regular });
            ab("Round {round}: your turn.", "turnMine", "Round {round}: {name}'s turn.", "turnTheirs", &a)
        }
        "end" => ab("You end your turn.", "endMine", "{name} ends the turn.", "endTheirs", &json!({ "name": regular })),
        "forfeit" if side1 => {
            t("cards.kingsGambit.log.forfeitTheirs", "{name} forfeits the game.", &json!({ "name": regular }))
        }
        "forfeit" => t("cards.kingsGambit.log.forfeit", "You forfeit the game.", &json!({})),
        "timeout" => ab(
            "Your time runs out: your turn ends.",
            "timeoutMine",
            "{name}'s time runs out: the turn ends.",
            "timeoutTheirs",
            &json!({ "name": regular }),
        ),
        "decided" if e.get("by").and_then(Value::as_str) == Some("void") => {
            t("cards.kingsGambit.log.void", "The game cannot go on: no contest.", &json!({}))
        }
        "decided" if e.get("winner").and_then(Value::as_f64) == Some(0.0) => {
            t("cards.kingsGambit.log.won", "You win.", &json!({}))
        }
        "decided" => t("cards.kingsGambit.log.lost", "{name} wins.", &json!({ "name": regular })),
        _ => return None,
    })
}

// ── THE TABLE'S OWN LINES ─────────────────────────────────────────────────────────────────────────────────────────

/// `dealLine(name, stake)`: the stake put down, or a game for fun.
pub fn deal_line(name: &str, stake: f64) -> String {
    if stake != 0.0 && !stake.is_nan() {
        t(
            "cards.kingsGambit.say.deal",
            "You put down {stake, number} gold and sit down to The King's Gambit with {name}.",
            &json!({ "stake": stake, "name": name }),
        )
    } else {
        t(
            "cards.kingsGambit.say.dealFun",
            "You sit down to The King's Gambit with {name}, for fun.",
            &json!({ "name": name }),
        )
    }
}
/// `barkInvite()`.
pub fn bark_invite() -> String {
    t("cards.kingsGambit.bark.invite", "Care for a game of The King's Gambit?", &json!({}))
}
/// `barkEnd(regularWon, roll)`: one of three words by `roll` (a uniform in [0, 1)).
pub fn bark_end(regular_won: bool, roll: f64) -> String {
    let r = if roll.is_nan() { 0.0 } else { roll };
    let k = (r * 3.0).floor().clamp(0.0, 2.0) as u8;
    let (key, en) = match (regular_won, k) {
        (true, 0) => ("won1", "A fine game. And mine."),
        (true, 1) => ("won2", "Better luck next time."),
        (true, _) => ("won3", "The board is mine tonight."),
        (false, 0) => ("lost1", "Well played."),
        (false, 1) => ("lost2", "You have my measure tonight."),
        (false, _) => ("lost3", "Again, and I will have you."),
    };
    t(&format!("cards.kingsGambit.bark.{key}"), en, &json!({}))
}
/// `stakedSaveRefusal()`.
pub fn staked_save_refusal() -> String {
    t("cards.kingsGambit.save.staked", "You cannot save with gold staked on the table.", &json!({}))
}

// ── THE RESULT ────────────────────────────────────────────────────────────────────────────────────────────────────

/// `resultHead(over)`: `winner` (None for none) and `by`.
pub fn result_head(winner: Option<f64>, by: &str) -> String {
    if by == "void" {
        return t("cards.kingsGambit.result.void", "No contest", &json!({}));
    }
    if winner == Some(0.0) {
        return t("cards.kingsGambit.result.win", "You win", &json!({}));
    }
    if by == "forfeit" {
        t("cards.kingsGambit.result.loseForfeit", "You lose by forfeit", &json!({}))
    } else {
        t("cards.kingsGambit.result.lose", "You lose", &json!({}))
    }
}
/// `kingFalls(crown)`: "{name}, King of {crown}, falls."
pub fn king_falls(crown: Option<&str>) -> String {
    t("cards.kingsGambit.result.kingFalls", "{name}, King of {crown}, falls.", &crown_king(crown))
}
/// `resultGold(over, stake, name)`: the gold, in one sentence.
pub fn result_gold(winner: Option<f64>, by: &str, stake: &Value, name: &Value) -> String {
    if !truthy(Some(stake)) {
        return t("cards.kingsGambit.result.fun", "Played for fun. No gold changed hands.", &json!({}));
    }
    if by == "void" || winner.is_none() {
        return t(
            "cards.kingsGambit.result.back",
            "No contest. Your {stake, number} gold is back in your purse.",
            &json!({ "stake": stake }),
        );
    }
    if winner == Some(0.0) {
        t(
            "cards.kingsGambit.result.collect",
            "You collect the pot: your {stake, number} gold back, plus {stake, number} gold from {name}.",
            &json!({ "stake": stake, "name": name }),
        )
    } else {
        t(
            "cards.kingsGambit.result.keeps",
            "{name} keeps your {stake, number} gold.",
            &json!({ "stake": stake, "name": name }),
        )
    }
}
/// `watchGold(over, pot, names)`: a watched game's gold.
pub fn watch_gold(winner: Option<f64>, by: &str, pot: &Value, names: &Value) -> String {
    if !truthy(Some(pot)) {
        return t("cards.kingsGambit.result.fun", "Played for fun. No gold changed hands.", &json!({}));
    }
    match winner {
        Some(w) if by != "void" => t(
            "cards.kingsGambit.online.watchGold.pot",
            "{name} takes the pot: {pot, number} gold.",
            &json!({
                "name": names.get(w as usize).filter(|v| !v.is_null() && w >= 0.0 && w.fract() == 0.0).cloned().unwrap_or(json!("")),
                "pot": pot,
            }),
        ),
        _ => t("cards.kingsGambit.online.watchGold.void", "No contest. Each player gets their stake back.", &json!({})),
    }
}
/// `armyEmpty()`.
pub fn army_empty() -> String {
    t("cards.kingsGambit.army.empty", "Your army is already empty.", &json!({}))
}
/// `armySpent()`.
pub fn army_spent() -> String {
    t("cards.kingsGambit.army.spent", "Your army has no points left for another unit.", &json!({}))
}
/// `stakeWhileReady()`.
pub fn stake_while_ready() -> String {
    t("cards.kingsGambit.online.stake.whileReady", "Press Not ready to change your stake.", &json!({}))
}
/// `stakingWait()`.
pub fn staking_wait() -> String {
    t("cards.kingsGambit.online.stake.wait", "Placing your stake. Wait a moment.", &json!({}))
}
/// `boardHide()`: the season board's press, while it is open.
pub fn board_hide() -> String {
    t("cards.kingsGambit.online.press.boardHide", "Hide the season board", &json!({}))
}
/// `nightSpent(name)`.
pub fn night_spent(name: &Value) -> String {
    t(
        "cards.kingsGambit.result.nightSpent",
        "{name} will not pay out any more tonight. The next game is for fun.",
        &json!({ "name": name }),
    )
}

// ── ONLINE ────────────────────────────────────────────────────────────────────────────────────────────────────────

const ONLINE_PRESS: [(&str, &str); 8] = [
    ("sit", "Sit at the board"),
    ("ready", "Ready"),
    ("unready", "Not ready"),
    ("leave", "Leave the board"),
    ("regulars", "Play a regular instead"),
    ("online", "Play another player"),
    ("board", "Season board"),
    ("staking", "Staking..."),
];
/// `GAMBIT_ONLINE_PRESS[k]`: an online press's words (empty for a key the table lacks).
pub fn online_press(k: &str) -> String {
    ONLINE_PRESS
        .iter()
        .find(|h| h.0 == k)
        .map_or_else(String::new, |(k, en)| t(&format!("cards.kingsGambit.online.press.{k}"), en, &json!({})))
}
/// `pressReadyStake(n)`.
pub fn press_ready_stake(n: &Value) -> String {
    t("cards.kingsGambit.online.press.readyStake", "Ready - stake {n, number} gold", &json!({ "n": n }))
}
/// `onlineHead()`.
pub fn online_head() -> String {
    t("cards.kingsGambit.online.head", "At this board", &json!({}))
}
/// `onlineSeat(s)`: a seat by its player (a JS object), or an empty seat.
pub fn online_seat(s: Option<&Value>) -> String {
    let Some(s) = s.filter(|v| truthy(Some(v))) else {
        return t("cards.kingsGambit.online.seatEmpty", "An empty seat", &json!({}));
    };
    let name = s.get("name").cloned().unwrap_or(Value::Null);
    let ready = truthy(s.get("ready"));
    if ready && truthy(s.get("stake")) {
        return t(
            "cards.kingsGambit.online.seatStake",
            "{name} - ready, {n, number} gold",
            &json!({ "name": name, "n": s.get("stake") }),
        );
    }
    if ready {
        t("cards.kingsGambit.online.seatReady", "{name} - ready", &json!({ "name": name }))
    } else {
        t("cards.kingsGambit.online.seat", "{name}", &json!({ "name": name }))
    }
}
/// `clockChip(n)`: the seconds the turn has left.
pub fn clock_chip(n: &Value) -> String {
    t("cards.kingsGambit.online.clock", "{n, plural, one {# second} other {# seconds}} left", &json!({ "n": n }))
}
/// `onlineStep(s, { name, a, b })`: the next step online (`x` a JS object; a missing field reads as '').
pub fn online_step(s: &str, x: &Value) -> String {
    let g = |k: &str| x.get(k).filter(|v| !v.is_null()).cloned().unwrap_or(json!(""));
    match s {
        "sit" => t(
            "cards.kingsGambit.online.next.sit",
            "Sit at the board to play another player at this table, or play a regular instead.",
            &json!({}),
        ),
        "alone" => t(
            "cards.kingsGambit.online.next.alone",
            "Build your army while you wait for another player to sit down.",
            &json!({}),
        ),
        "ready" => t(
            "cards.kingsGambit.online.next.ready",
            "Build your army, then press Ready. {name} sits across the board.",
            &json!({ "name": g("name") }),
        ),
        "theirReady" => t(
            "cards.kingsGambit.online.next.theirReady",
            "{name} is ready: build your army, then press Ready.",
            &json!({ "name": g("name") }),
        ),
        "readyWait" => t(
            "cards.kingsGambit.online.next.readyWait",
            "You are ready. Waiting for {name}.",
            &json!({ "name": g("name") }),
        ),
        "aloneReady" => t(
            "cards.kingsGambit.online.next.aloneReady",
            "You are ready. Waiting for another player to sit down.",
            &json!({}),
        ),
        "dealing" => {
            t("cards.kingsGambit.online.next.dealing", "Both players are ready. Setting up the board.", &json!({}))
        }
        "watch" => t(
            "cards.kingsGambit.online.next.watch",
            "You are watching {a} play {b}.",
            &json!({ "a": g("a"), "b": g("b") }),
        ),
        "full" => t(
            "cards.kingsGambit.online.next.full",
            "Two players sit at this board. Wait for a seat, or play a regular instead.",
            &json!({}),
        ),
        _ => t(
            "cards.kingsGambit.online.next.over",
            "Press Play again to build your army for another game, or play a regular instead.",
            &json!({}),
        ),
    }
}
/// `watchWin(name)`.
pub fn watch_win(name: &Value) -> String {
    t("cards.kingsGambit.online.watchWin", "{name} wins", &json!({ "name": name }))
}
/// `onlineEnd(over, name)`: why an online game ended (`how`: left, idle, forfeit), or None.
pub fn online_end(winner: Option<f64>, how: Option<&str>, name: &Value) -> Option<String> {
    let won = winner == Some(0.0);
    match how {
        Some("left") if won => {
            Some(t("cards.kingsGambit.online.end.left", "{name} left the board.", &json!({ "name": name })))
        }
        Some("idle") if won => Some(t(
            "cards.kingsGambit.online.end.idleTheirs",
            "{name} let the clock run out {n, plural, one {# turn} other {# turns}} in a row.",
            &json!({ "name": name, "n": GAMBIT_IDLE_TURNS }),
        )),
        Some("idle") => Some(t(
            "cards.kingsGambit.online.end.idleMine",
            "You let the clock run out {n, plural, one {# turn} other {# turns}} in a row.",
            &json!({ "n": GAMBIT_IDLE_TURNS }),
        )),
        Some("forfeit") if won => {
            Some(t("cards.kingsGambit.online.end.forfeit", "{name} gave up the game.", &json!({ "name": name })))
        }
        _ => None,
    }
}

const ONLINE_REFUSALS: [(&str, &str, &str); 21] = [
    ("link", "link", "The table could not be reached. Try again in a moment."),
    ("other game", "otherGame", "Another game is being played at this table."),
    ("taken", "taken", "That seat is taken."),
    ("full", "full", "Two players already sit at this board."),
    ("busy", "busy", "The room is busy. Try again."),
    ("account seated", "accountSeated", "Your account already sits at a table here."),
    ("in a game", "inGame", "A game is under way at this board."),
    ("stale", "stale", "Too late. That turn has already passed."),
    ("stake needed", "stakeNeeded", "Choose your stake first."),
    ("stake differs", "stakeDiffers", "The other player chose a different stake. Match it to play."),
    ("stakes closed", "stakesClosed", "Gold games are closed here right now."),
    ("stake refused", "stake", "The table refused that stake. Your gold has been returned."),
    ("stake elsewhere", "stake", "The table refused that stake. Your gold has been returned."),
    ("stake spent", "stake", "The table refused that stake. Your gold has been returned."),
    ("friendly table", "friendly", "This table plays for no gold."),
    ("ready", "ready", "You are ready already."),
    ("seated", "seated", "You already sit at this board."),
    ("not seated", "notSeated", "You are no longer seated at this board. Sit down again."),
    ("no table", "noTable", "Nobody is at this board. Sit down to start a game."),
    ("no game", "noGame", "That game has already ended."),
    ("table differs", "tableDiffers", "This board has changed. Stand up and sit down again."),
];
/// `onlineRefusal(word)`: the relay's refusals as the panel says them; the law's are [`refusal_words`]'.
pub fn online_refusal(word: &str) -> String {
    match ONLINE_REFUSALS.iter().find(|r| r.0 == word) {
        Some((_, k, en)) => t(&format!("cards.kingsGambit.online.refuse.{k}"), en, &json!({})),
        None => refusal_words(word, "", ""),
    }
}

// ── GOLD AT THE RED TABLE, AND THE SEASON ─────────────────────────────────────────────────────────────────────────

/// `stakeHead()`.
pub fn stake_head() -> String {
    t("cards.kingsGambit.online.stake.head", "Your stake", &json!({}))
}
/// `stakePick(n)`.
pub fn stake_pick(n: &Value) -> String {
    t("cards.kingsGambit.online.stake.pick", "{n, number} gold", &json!({ "n": n }))
}
/// `stakeOnline(n)`: what a stake wins and loses.
pub fn stake_online(n: &Value) -> String {
    t(
        "cards.kingsGambit.online.stake.what",
        "Win, and you take the pot: {pot, number} gold. Lose, forfeit or leave mid-game, and the other player takes it.",
        &json!({ "pot": to_number(Some(n)) * 2.0 }),
    )
}
/// `stakeShort(gold)`.
pub fn stake_short(gold: f64) -> String {
    t(
        "cards.kingsGambit.online.stake.short",
        "You have {gold, number} gold, too little for this stake.",
        &json!({ "gold": gold }),
    )
}
/// `stakeDiffers(name, n)`.
pub fn stake_differs(name: &str, n: f64) -> String {
    t(
        "cards.kingsGambit.online.stake.differs",
        "{name} stakes {n, number} gold. Match it to play.",
        &json!({ "name": name, "n": n }),
    )
}
/// `stakeRefusal(r)`: why the realm would not hold a stake (`{error, unknown}`, a JS object or None).
pub fn stake_refusal(r: Option<&Value>) -> String {
    if r.is_some_and(|r| truthy(r.get("unknown"))) {
        return t(
            "cards.kingsGambit.online.stakeRefuse.unknown",
            "The realm did not answer. Your stake will be settled when it does.",
            &json!({}),
        );
    }
    let (k, en) = match r.and_then(|r| r.get("error")).and_then(Value::as_str) {
        Some("realm-gold") => ("purse", "Your purse cannot cover that stake."),
        Some("cards-closed") => ("closed", "The realm is not holding stakes right now."),
        Some("offline") => ("offline", "The realm could not be reached. Try again."),
        Some("busy") => ("busy", "The realm is busy. Try again in a moment."),
        Some("cards-kept-full") => (
            "keptFull",
            "You have too many stakes waiting to be settled. Visit the tables where you placed them first.",
        ),
        _ => ("other", "The realm could not take your stake. Try again."),
    };
    t(&format!("cards.kingsGambit.online.stakeRefuse.{k}"), en, &json!({}))
}
/// `stakeChoose()`: the next step at the gold table with no stake chosen.
pub fn stake_choose() -> String {
    t("cards.kingsGambit.online.stake.choose", "Choose your stake, then press Ready.", &json!({}))
}
/// `boardHead(n)`.
pub fn board_head(n: &Value) -> String {
    t("cards.kingsGambit.online.board.head", "Season {n}: the board", &json!({ "n": n }))
}
/// `boardRow(r)`: a row of the season board (`{rank, name, rating, wins, losses}`).
pub fn board_row(r: &Value) -> String {
    t(
        "cards.kingsGambit.online.board.row",
        "{rank}. {name} - rating {rating} ({wins, plural, one {# win} other {# wins}}, {losses, plural, one {# loss} other {# losses}})",
        r,
    )
}
/// `boardYou(r)`: the reader's own row, or none rated.
pub fn board_you(r: Option<&Value>) -> String {
    match r {
        Some(r) => t(
            "cards.kingsGambit.online.board.you",
            "You: rank {rank}, rating {rating} ({wins, plural, one {# win} other {# wins}}, {losses, plural, one {# loss} other {# losses}}).",
            r,
        ),
        None => t("cards.kingsGambit.online.board.youNone", "You have no rated game this season.", &json!({})),
    }
}
/// `boardChampion(name)`.
pub fn board_champion(name: &Value) -> String {
    if truthy(Some(name)) {
        t("cards.kingsGambit.online.board.champion", "Grandmaster: {name}", &json!({ "name": name }))
    } else {
        t("cards.kingsGambit.online.board.noChampion", "Nobody wears the Grandmaster title yet.", &json!({}))
    }
}
/// `boardNeeds(games, foes)`.
pub fn board_needs(games: &Value, foes: &Value) -> String {
    t(
        "cards.kingsGambit.online.board.needs",
        "The season's top player earns the Grandmaster title after playing {games, plural, one {# rated game} other {# rated games}} against {foes, plural, one {# different player} other {# different players}}. Only games between two registered accounts count.",
        &json!({ "games": games, "foes": foes }),
    )
}
/// `boardReading()`.
pub fn board_reading() -> String {
    t("cards.kingsGambit.online.board.reading", "Loading the season board...", &json!({}))
}
/// `boardFailed()`.
pub fn board_failed() -> String {
    t("cards.kingsGambit.online.board.failed", "The season board could not be loaded. Try again.", &json!({}))
}
/// `seasonCounted(rating, delta)`.
pub fn season_counted(rating: f64, delta: f64) -> String {
    let change = format!("{}{}", if delta >= 0.0 { "+" } else { "" }, num_str(delta));
    t(
        "cards.kingsGambit.season.counted",
        "The King's Gambit: the game counts on the season board. Your rating is now {rating} ({change}).",
        &json!({ "rating": rating, "change": change }),
    )
}
/// `seasonKept(cap)`: a game kept and not counted, by the cap that held it.
pub fn season_kept(cap: Option<&str>) -> String {
    match cap {
        Some("day") => t(
            "cards.kingsGambit.season.kept",
            "The King's Gambit: the game does not count for your rating. You have played that opponent too often today.",
            &json!({}),
        ),
        Some("season") => t(
            "cards.kingsGambit.season.keptSeason",
            "The King's Gambit: the game does not count for your rating. You have played that opponent as often as this season allows.",
            &json!({}),
        ),
        _ => t(
            "cards.kingsGambit.season.keptPair",
            "The King's Gambit: the game does not count for your rating. You have played that opponent too often for now.",
            &json!({}),
        ),
    }
}
/// `seasonFoeGuest()`.
pub fn season_foe_guest() -> String {
    t(
        "cards.kingsGambit.season.foeGuest",
        "The King's Gambit: the game does not count on the season board because the other player is not registered.",
        &json!({}),
    )
}
/// `seasonGuest()`.
pub fn season_guest() -> String {
    t(
        "cards.kingsGambit.season.guest",
        "The King's Gambit: register your account to keep your games on the season board.",
        &json!({}),
    )
}
