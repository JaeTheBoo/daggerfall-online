//! The professions' tracks, ranks, tiers and XP, the choices at 50 and 100, the day's bounds, and the gathering acts'
//! numbers (`src/net/professionLaw.js`). The account service credits every point; the client shows these figures.

use serde::Serialize;
use serde_json::Value;

use dfo_travel::foraging::attribute_band;
use dfo_travel::js::is_safe_integer;

pub use dfo_magic::alchemy::{top_tier_of, JOURNEYMAN_RANK, PROF_RANK_MAX, TIER_RANKS};

/// A track a character holds.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Profession {
    pub id: &'static str,
    pub name: &'static str,
    pub kind: &'static str,
}

/// Every track, in the Professions tab's order: the five that gather, then the five that craft.
pub const PROFESSIONS: [Profession; 10] = [
    Profession { id: "mining", name: "Mining", kind: "gathering" },
    Profession { id: "logging", name: "Logging", kind: "gathering" },
    Profession { id: "herbalism", name: "Herbalism", kind: "gathering" },
    Profession { id: "hunting", name: "Hunting", kind: "gathering" },
    Profession { id: "fishing", name: "Fishing", kind: "gathering" },
    Profession { id: "smithing", name: "Smithing", kind: "crafting" },
    Profession { id: "building", name: "Building", kind: "crafting" },
    Profession { id: "outfitting", name: "Outfitting", kind: "crafting" },
    Profession { id: "provisioning", name: "Provisioning", kind: "crafting" },
    Profession { id: "enchanting", name: "Enchanting", kind: "crafting" },
];

/// What a recipe, a work or a choice is of, and the craft whose track it raises.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Discipline {
    pub id: &'static str,
    pub name: &'static str,
    pub craft: &'static str,
}

pub const DISCIPLINES: [Discipline; 8] = [
    Discipline { id: "smithing", name: "Smithing", craft: "smithing" },
    Discipline { id: "jewelcrafting", name: "Jewelcrafting", craft: "smithing" },
    Discipline { id: "carpentry", name: "Carpentry", craft: "building" },
    Discipline { id: "masonry", name: "Masonry", craft: "building" },
    Discipline { id: "outfitting", name: "Outfitting", craft: "outfitting" },
    Discipline { id: "alchemy", name: "Alchemy", craft: "provisioning" },
    Discipline { id: "cooking", name: "Cooking", craft: "provisioning" },
    Discipline { id: "enchanting", name: "Enchanting", craft: "enchanting" },
];

fn profession(id: &str) -> Option<&'static Profession> {
    PROFESSIONS.iter().find(|p| p.id == id)
}
fn discipline(id: &str) -> Option<&'static Discipline> {
    DISCIPLINES.iter().find(|d| d.id == id)
}

/// `trackOf`: the track a profession or a discipline is read and raised on.
pub fn track_of(id: &str) -> &str {
    discipline(id).map_or(id, |d| d.craft)
}
/// `disciplinesOf`: a craft's disciplines, in the table's order; a gathering track has none.
pub fn disciplines_of(craft: &str) -> Vec<&'static str> {
    DISCIPLINES.iter().filter(|d| d.craft == craft).map(|d| d.id).collect()
}
/// `disciplineName`: a discipline's own name, or a track's, or "".
pub fn discipline_name(id: &str) -> &'static str {
    discipline(id).map(|d| d.name).or_else(|| profession(id).map(|p| p.name)).unwrap_or("")
}
/// `isProfession`: whether `id` names a track.
pub fn is_profession(id: Option<&str>) -> bool {
    id.is_some_and(|id| profession(id).is_some())
}
/// `professionName`: a track's name, a discipline's its craft's.
pub fn profession_name(id: &str) -> &'static str {
    profession(track_of(id)).map_or("", |p| p.name)
}
/// `isGathering`.
pub fn is_gathering(id: &str) -> bool {
    profession(track_of(id)).is_some_and(|p| p.kind == "gathering")
}
pub(crate) fn is_crafting_track(id: &str) -> bool {
    profession(id).is_some_and(|p| p.kind == "crafting")
}

/// The rank names, each from the rank it starts at.
pub const RANK_NAMES: [(&str, f64); 5] =
    [("Novice", 0.0), ("Apprentice", 25.0), ("Journeyman", 50.0), ("Expert", 75.0), ("Master", 100.0)];
/// `xpForRank`: 10 x n^2.
pub fn xp_for_rank(n: f64) -> f64 {
    10.0 * n * n
}
/// The most XP a track holds.
pub const PROF_XP_MAX: f64 = 100_000.0;
/// `rankOfXp`: the highest rank whose XP a track holds, 0 to 100.
pub fn rank_of_xp(xp: f64) -> f64 {
    let x = if xp.is_finite() { xp.floor().clamp(0.0, PROF_XP_MAX) } else { 0.0 };
    (x / 10.0).sqrt().floor()
}
/// `rankName`.
pub fn rank_name(rank: f64) -> &'static str {
    RANK_NAMES.iter().fold(RANK_NAMES[0].0, |name, (n, at)| if rank >= *at { n } else { name })
}
pub const TIER_MAX: usize = 7;
/// `tierOpen`: whether a rank may work tier `tier`.
pub fn tier_open(rank: f64, tier: f64) -> bool {
    is_safe_integer(tier) && (1.0..=TIER_MAX as f64).contains(&tier) && rank >= TIER_RANKS[tier as usize - 1]
}
/// `topTierOf` as a number.
pub(crate) fn top_tier(rank: f64) -> f64 {
    top_tier_of(rank) as f64
}

pub const HARVEST_XP_PER_TIER: f64 = 15.0;
/// `harvestXp`: 15 x tier, +50% for a clean act, a quarter for a node more than two tiers below the rank's top.
pub fn harvest_xp(tier: f64, rank: f64, clean: bool) -> f64 {
    let mut xp = HARVEST_XP_PER_TIER * tier;
    if clean {
        xp = (xp * 3.0 / 2.0).floor();
    }
    if tier < top_tier(rank) - 2.0 {
        xp = (xp / 4.0).floor();
    }
    xp
}
/// `herbXpTier`: a herb is picked at the highest tier the rank opens.
pub fn herb_xp_tier(rank: f64) -> f64 {
    top_tier(rank)
}
/// `writXp`: twice a writ's pay.
pub fn writ_xp(pay: f64) -> f64 {
    2.0 * pay
}
pub const CRAFTS_ABOVE_JOURNEYMAN: usize = 2;

// ---- the choices at 50 and 100 ----

/// The ranks a choice opens at.
pub const SPEC_RANKS: [u32; 2] = [50, 100];
/// A paid change of mind: its Marks, and the days the next paid change waits.
pub const RESPEC_MARKS: f64 = 1000.0;
pub const RESPEC_DAYS: f64 = 7.0;
/// How long after a choice changing it is free (s).
pub const SPEC_TRIAL_S: f64 = 86_400.0;

/// One choice: `later` names the slice it waits for, never chosen until then.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Spec {
    pub id: &'static str,
    pub name: &'static str,
    pub text: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub later: Option<&'static str>,
}
const fn spec(id: &'static str, name: &'static str, text: &'static str) -> Spec {
    Spec { id, name, text, later: None }
}
const fn spec_later(id: &'static str, name: &'static str, text: &'static str, later: &'static str) -> Spec {
    Spec { id, name, text, later: Some(later) }
}

/// Mining 100's second choice, the Surveyor, under the id the tracks that chose it still hold.
pub const SURVEYOR: &str = "stonebreaker";
pub const TROPHY_HUNTER: &str = "trophy-hunter";

/// Every discipline's (or gathering track's) two choices at 50 and at 100.
pub const OWN_CHOICES: [(&str, [Spec; 2], [Spec; 2]); 13] = [
    (
        "mining",
        [
            spec("prospector", "Prospector", "Surface veins within 500 m are marked on the compass (a dungeon's within 200 m), and each vein on the Overworld by its ore; gems come a tenth more often."),
            spec("deep-delver", "Deep Delver", "Dungeon veins yield double, and every vein in the dungeon is marked on the compass."),
        ],
        [
            spec("motherlode-sense", "Motherlode Sense", "The day's Motherlodes are marked on your map from the day's start; warnings come 30 minutes ahead, not 10."),
            spec(SURVEYOR, "Surveyor", "You witness the ground yourself: unwitnessed veins can hold any ore of their land for you (a region's own ore still needs the other players). Quarrying yields Cut Stone directly."),
        ],
    ),
    (
        "logging",
        [
            spec("lumberjack", "Lumberjack", "Two chops fewer a tree (three at least)."),
            spec("forester", "Forester", "Heartwood chance x2."),
        ],
        [
            spec("charcoal-burner", "Charcoal Burner", "A log burns to 2 Charcoal, not 1."),
            spec("timberwright", "Timberwright", "A log saws to 3 planks, not 2."),
        ],
    ),
    (
        "herbalism",
        [spec("gardener", "Gardener", "Common herbs yield +1."), spec("botanist", "Botanist", "The steady window +50%.")],
        [
            spec("seasonal-eye", "Seasonal Eye", "Off-season herbs, at half the yield."),
            spec("apothecarys-friend", "Apothecary's Friend", "Every herb you pick counts as unbruised."),
        ],
    ),
    (
        "hunting",
        [spec("tracker", "Tracker", "Animals within 100 m are marked."), spec("tanner", "Tanner", "Hides cure 1:1, not 2:1.")],
        [
            spec(TROPHY_HUNTER, "Trophy Hunter", "A clean pelt of a grade 5 or 6 body gives a mounted trophy of the beast."),
            spec("butcher", "Butcher", "Meat x2, and it spoils half as fast."),
        ],
    ),
    (
        "fishing",
        [spec("angler", "Angler", "The tug window +40%."), spec("netter", "Netter", "A school's haul +2 fish, not +1.")],
        [
            spec("deep-sea", "Deep-Sea", "The sea's Pearl and Slaughterfish chances x2."),
            spec("pearl-diver", "Pearl Diver", "Pearl chance x3."),
        ],
    ),
    (
        "smithing",
        [
            spec("weaponsmith", "Weaponsmith", "Weapons +1 quality step."),
            spec("armoursmith", "Armoursmith", "Armor +1 quality step."),
        ],
        [
            spec("masterwright", "Masterwright", "Masterwork chance +5%."),
            spec("quartermaster", "Quartermaster", "Ingots and repair kits x2."),
        ],
    ),
    (
        "outfitting",
        [
            spec("tailor", "Tailor", "Clothing +1 quality step."),
            spec("leatherworker", "Leatherworker", "Leather armor +1 quality step."),
        ],
        [
            spec_later("couturier", "Couturier", "Two-colour dyes.", "two-colour"),
            spec_later("saddler", "Saddler", "A wagon upgrade (Horse Cart and Cargo) of +100 kg.", "wagon"),
        ],
    ),
    (
        "carpentry",
        [
            spec("bowyer", "Bowyer", "Bows +1 quality step (arrows take none)."),
            spec("joiner", "Joiner", "Furniture at half the planks."),
        ],
        [
            spec("siegewright", "Siegewright", "Rams +50% vitality; siege works a day sooner."),
            spec("master-joiner", "Master Joiner", "Furniture carries the maker's mark."),
        ],
    ),
    (
        "masonry",
        [
            spec("quarryman", "Quarryman", "Rough Stone cuts 1:1, not 2:1."),
            spec("builder", "Builder", "Fortification projects need 10% less stone."),
        ],
        [
            spec("fortifier", "Fortifier", "Once a Season a seat's Walls skip their drop on capture."),
            spec("sculptor", "Sculptor", "Stone decor pieces."),
        ],
    ),
    (
        "alchemy",
        [
            spec("brewer", "Brewer", "3 potions a brew at Journeyman."),
            spec("distiller", "Distiller", "Potent chance +10%."),
        ],
        [
            spec("master-alchemist", "Master Alchemist", "Potent is +40%, not +25%."),
            spec("transmuter", "Transmuter", "Two of a metal and a Mercury make one of the next metal up."),
        ],
    ),
    (
        "enchanting",
        [spec("efficient", "Efficient", "A further -5% cost."), spec("disenchanter", "Disenchanter", "Arcane Essence x2.")],
        [
            spec("soulbinder", "Soulbinder", "Filled soul gems give +10% points."),
            spec("runecaster", "Runecaster", "A Masterwork's property chosen from three."),
        ],
    ),
    (
        "cooking",
        [
            spec("cook", "Cook", "+1 serving a dish."),
            spec("field-cook", "Field Cook", "A night at your own Campfire spends no fuel."),
        ],
        [spec("chef", "Chef", "Feasts last +50%."), spec("provisioner", "Provisioner", "Rations and dishes never spoil.")],
    ),
    (
        "jewelcrafting",
        [
            spec("gemcutter", "Gemcutter", "A set gem adds +10% enchantment points."),
            spec("goldsmith", "Goldsmith", "Silver jewelry you make has the enchantment points and worth of Gold."),
        ],
        [
            spec("master-jeweller", "Master Jeweler", "Jewelry Masterwork chance +5%."),
            spec("lapidary", "Lapidary", "Siege-cracked Gems set as any gem."),
        ],
    ),
];

fn own_choices(d: &str, rank: u32) -> Option<&'static [Spec; 2]> {
    let row = OWN_CHOICES.iter().find(|(id, _, _)| *id == d)?;
    match rank {
        50 => Some(&row.1),
        100 => Some(&row.2),
        _ => None,
    }
}
fn rank_key(rank: f64) -> Option<u32> {
    if rank == 50.0 {
        Some(50)
    } else if rank == 100.0 {
        Some(100)
    } else {
        None
    }
}

/// `SPECIALISATIONS[track][rank]`: a track's choices at a rank - a merged craft's its disciplines' in order.
pub fn specialisations(track: &str, rank: f64) -> Option<Vec<Spec>> {
    profession(track)?;
    let rank = rank_key(rank)?;
    let of = disciplines_of(track);
    let of = if of.is_empty() { vec![track] } else { of };
    Some(of.iter().filter_map(|d| own_choices(d, rank)).flat_map(|p| p.iter().copied()).collect())
}
/// `specDiscipline`: the discipline (or gathering track) a choice is of.
pub fn spec_discipline(spec_id: &str) -> Option<&'static str> {
    OWN_CHOICES.iter().find(|(_, a, b)| a.iter().chain(b).any(|s| s.id == spec_id)).map(|(d, _, _)| *d)
}
/// `specOk`: whether a track offers `spec_id` at `rank`, and it waits for nothing.
pub fn spec_ok(profession: &str, rank: f64, spec_id: &str) -> bool {
    specialisations(track_of(profession), rank).is_some_and(|l| l.iter().any(|s| s.id == spec_id && s.later.is_none()))
}
/// `specOf`: a choice's record.
pub fn spec_of(profession: &str, rank: f64, spec_id: &str) -> Option<Spec> {
    specialisations(track_of(profession), rank)?.into_iter().find(|s| s.id == spec_id)
}

fn field<'a>(row: &'a Value, k: &str) -> Option<&'a Value> {
    row.get(k).filter(|v| !v.is_null())
}
fn num_of(v: Option<&Value>) -> f64 {
    // Number(v ?? NaN) as the law reads a row's field
    match v {
        None | Some(Value::Null) => f64::NAN,
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        Some(Value::String(s)) => crate::bounty::js::number_of_str(s),
        Some(Value::Array(a)) if a.is_empty() => 0.0,
        // Number([x]) is Number(String(x)): [null] is 0, [true] is NaN.
        Some(Value::Array(a)) if a.len() == 1 => match &a[0] {
            Value::Null => 0.0,
            Value::Number(n) => n.as_f64().unwrap_or(f64::NAN),
            Value::String(s) => crate::bounty::js::number_of_str(s),
            _ => f64::NAN,
        },
        Some(_) => f64::NAN,
    }
}
pub(crate) fn js_number(v: Option<&Value>) -> f64 {
    num_of(v)
}

/// `specTrialUntil`: the second a rank's trial ends, or None.
pub fn spec_trial_until(row: &Value, rank: f64, now_s: f64) -> Option<f64> {
    let k = if rank == 50.0 {
        "spec50_at"
    } else if rank == 100.0 {
        "spec100_at"
    } else {
        ""
    };
    let at = num_of(field(row, k));
    (is_safe_integer(at) && now_s < at + SPEC_TRIAL_S).then_some(at + SPEC_TRIAL_S)
}
/// `specTrialShown`: whether a track as the service says it shows its rank's choice on trial at `now_s`.
pub fn spec_trial_shown(track: &Value, rank: &str, now_s: f64) -> bool {
    let at = num_of(track.get("trial").and_then(|t| t.get(rank)));
    at.is_finite() && now_s < at
}
/// `respecLockUntil`: the second the track's next paid change opens, or None.
pub fn respec_lock_until(row: &Value, now_s: f64) -> Option<f64> {
    let at = num_of(field(row, "respec_at"));
    (is_safe_integer(at) && at > now_s).then_some(at)
}
/// `specsAt`: the choices a track stands under - a written change of mind stands at once.
pub fn specs_at(row: &Value) -> (Value, Value) {
    let get = |k: &str| row.get(k).filter(|v| !v.is_null()).cloned().unwrap_or(Value::Null);
    let mut out = (get("spec50"), get("spec100"));
    let to = row.get("respec_to");
    if to.is_some_and(js_truthy) {
        match row.get("respec_rank").and_then(Value::as_f64) {
            Some(50.0) => out.0 = to.cloned().unwrap_or(Value::Null),
            Some(100.0) => out.1 = to.cloned().unwrap_or(Value::Null),
            _ => {}
        }
    }
    out
}
pub(crate) fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Value::String(s) => !s.is_empty(),
        _ => true,
    }
}

// ---- the day, the Stores, the rate ----

pub const DEEP_UNCONFIRMED_PER_DAY: f64 = 4.0;
pub const STORES_MAX: f64 = 5000.0;
pub const WITHDRAW_MAX: f64 = 200.0;
pub const PROF_OPS_MAX: f64 = 600.0;
pub const PROF_OPS_WINDOW_S: f64 = 3600.0;
pub const HARVEST_LATE_S: f64 = 600.0;
pub const HARVEST_EARLY_S: f64 = 60.0;
pub const PROF_SWITCH: [&str; 3] = ["off", "dev", "on"];
/// `profSwitchOf`: the service's switch, 'off' for anything else.
pub fn prof_switch_of(v: Option<&str>) -> &'static str {
    v.and_then(|v| PROF_SWITCH.iter().find(|s| **s == v)).copied().unwrap_or("off")
}
/// `PROF_RID_RE`: a request id's shape.
pub fn prof_rid_ok(s: &str) -> bool {
    (8..=40).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

// ---- Herbalism's acts ----

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HerbAct {
    pub common_s: f64,
    pub steady_s: f64,
    pub steady_deg: f64,
    pub move_m: f64,
    pub botanist: f64,
    pub wet: f64,
}
pub const HERB_ACT: HerbAct =
    HerbAct { common_s: 0.8, steady_s: 2.5, steady_deg: 3.0, move_m: 0.25, botanist: 1.5, wet: 0.8 };
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BasketAct {
    pub finds: f64,
    pub glint_s: f64,
    pub master_glint_s: f64,
    pub gap_s: f64,
}
pub const BASKET_ACT: BasketAct = BasketAct { finds: 3.0, glint_s: 1.0, master_glint_s: 1.4, gap_s: 0.4 };
pub const ACT_BANDS: [f64; 4] = [0.85, 1.0, 1.15, 1.3];
/// `actBand`: an act window's widening by Foraging's attribute band.
pub fn act_band(attribute: f64) -> f64 {
    ACT_BANDS[attribute_band(attribute)]
}
/// `basketStep`: all three finds +50%, two +25%.
pub fn basket_step(finds: f64) -> f64 {
    if finds >= 3.0 {
        1.5
    } else if finds == 2.0 {
        1.25
    } else {
        1.0
    }
}

// ---- Hunting ----

pub const HIGH_HIDES_PER_DAY: f64 = 3.0;
pub const HIGH_HIDE_TIER: f64 = 5.0;
pub const PART_CHANCE: f64 = 0.25;
/// `trophyHunted`: a Trophy Hunter's clean pelt of a rare body.
pub fn trophy_hunted(spec100: Option<&str>, tier: f64, clean: Option<bool>) -> bool {
    spec100 == Some(TROPHY_HUNTER) && clean == Some(true) && tier >= HIGH_HIDE_TIER
}
pub const BUTCHERY_MEAT: f64 = 1.0;
pub const BUTCHERY_BUTCHER: f64 = 2.0;
pub const HIDE_YIELD: f64 = 1.0;
pub const ACT_YIELD_MAX: f64 = 1.5;
pub const TRACKER_M: f64 = 100.0;

/// The Skinning Knife's row.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Knife {
    pub template_index: i64,
    pub name: &'static str,
    pub weight: f64,
    pub hit_points: f64,
    pub price: f64,
    pub rarity: f64,
    pub icon: [i64; 2],
}
pub const SKINNING_KNIFE: Knife = Knife {
    template_index: 603,
    name: "Skinning Knife",
    weight: 0.5,
    hit_points: 50.0,
    price: 100.0,
    rarity: 10.0,
    icon: [207, 5],
};
pub const KNIFE_CHECKS: [&str; 4] = ["town", "sea", "enemies", "encumbered"];
pub const KNIFE_REFUSALS: [(&str, &str); 4] = [
    ("town", "You cannot skin in a settlement!"),
    ("sea", "You cannot skin out here!"),
    ("enemies", "You cannot skin with enemies nearby!"),
    ("encumbered", "You cannot skin when fully encumbered!"),
];
pub const KNIFE_WHERE: [&str; 2] = ["town", "sea"];
pub const KNIFE_WHERE_WORDS: [(&str, &str); 2] = [("town", "not in a settlement"), ("sea", "not out here")];
pub const GROUND_WHERE: [&str; 1] = ["town"];
pub const GROUND_WHERE_WORDS: [(&str, &str); 1] = [("town", "not in a settlement")];

// ---- Fishing ----

pub const FISH_KEY: &str = "food:fish";
pub const SLAUGHTERFISH_SCALES: &str = "hide:slaughterfish";
pub const HAUL_YIELD: [f64; 2] = [1.0, 2.0];
pub const SCHOOL_FISH_PLAIN: f64 = 1.0;
pub const SCHOOL_FISH_NETTER: f64 = 2.0;
pub const SCHOOL_HAULS_DAY: f64 = 40.0;
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FishChance {
    pub pearl: f64,
    pub slaughterfish: f64,
    pub trophy: f64,
    pub pearl_diver: f64,
    pub deep_sea: f64,
}
pub const FISH_CHANCE: FishChance =
    FishChance { pearl: 1.0 / 50.0, slaughterfish: 1.0 / 100.0, trophy: 1.0 / 200.0, pearl_diver: 3.0, deep_sea: 2.0 };
/// `haulTier`: a haul is worked at the highest tier the rank opens.
pub fn haul_tier(rank: f64) -> f64 {
    top_tier(rank)
}
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FishAct {
    pub wind_min_s: f64,
    pub wind_max_s: f64,
    pub throw_min_m: f64,
    pub throw_max_m: f64,
    pub wait_min_s: f64,
    pub wait_max_s: f64,
    pub tug_s: f64,
    pub angler: f64,
    pub band_lo: f64,
    pub band_hi: f64,
    pub haul_s: f64,
    pub slip_s: f64,
    pub fill_s: f64,
    pub rise: f64,
    pub fall: f64,
    pub drift: f64,
}
pub const FISH_ACT: FishAct = FishAct {
    wind_min_s: 0.3,
    wind_max_s: 1.5,
    throw_min_m: 3.0,
    throw_max_m: 12.0,
    wait_min_s: 5.0,
    wait_max_s: 30.0,
    tug_s: 0.6,
    angler: 1.4,
    band_lo: 0.2,
    band_hi: 0.3,
    haul_s: 20.0,
    slip_s: 2.0,
    fill_s: 6.0,
    rise: 0.9,
    fall: 0.7,
    drift: 0.35,
};
/// `fishBand`: the tension band's share of the bar, 20% at Novice to 30% at Master.
pub fn fish_band(rank: f64) -> f64 {
    FISH_ACT.band_lo + (FISH_ACT.band_hi - FISH_ACT.band_lo) * js_clamp(rank / PROF_RANK_MAX, 0.0, 1.0)
}
/// `tugWindow` (s).
pub fn tug_window(angler: bool) -> f64 {
    FISH_ACT.tug_s * if angler { FISH_ACT.angler } else { 1.0 }
}
/// `waitMult`: the first and last daylight hours halve the wait, a storm doubles it.
pub fn wait_mult(hour: f64, storm: bool) -> f64 {
    (if hour == 7.0 || hour == 17.0 { 0.5 } else { 1.0 }) * if storm { 2.0 } else { 1.0 }
}
/// `throwM`: 3 m at 0.3 s of wind to 12 m at 1.5 s.
pub fn throw_m(s: f64) -> f64 {
    let t = js_clamp((s - FISH_ACT.wind_min_s) / (FISH_ACT.wind_max_s - FISH_ACT.wind_min_s), 0.0, 1.0);
    FISH_ACT.throw_min_m + t * (FISH_ACT.throw_max_m - FISH_ACT.throw_min_m)
}
/// `Math.max(lo, Math.min(hi, x))`, NaN kept as the JS keeps it.
pub(crate) fn js_clamp(x: f64, lo: f64, hi: f64) -> f64 {
    if x.is_nan() {
        f64::NAN
    } else {
        x.min(hi).max(lo)
    }
}

// ---- Mining's act ----

/// `strikesFor`: 4 (tiers 1-2), 5 (3-4), 7 (5-6).
pub fn strikes_for(tier: f64) -> f64 {
    if tier <= 2.0 {
        4.0
    } else if tier <= 4.0 {
        5.0
    } else {
        7.0
    }
}
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MineAct {
    pub points: f64,
    pub glint_s: f64,
    pub master_glint_s: f64,
    pub radius_deg: f64,
    pub swing_s: f64,
    pub spread_yaw_deg: f64,
    pub spread_pitch_deg: f64,
}
pub const MINE_ACT: MineAct = MineAct {
    points: 5.0,
    glint_s: 1.2,
    master_glint_s: 2.0,
    radius_deg: 2.5,
    swing_s: 0.45,
    spread_yaw_deg: 7.0,
    spread_pitch_deg: 4.0,
};
/// `glintsMax`.
pub fn glints_max(tier: f64) -> f64 {
    (strikes_for(tier) / 2.0).ceil()
}
pub const GEM_CHANCE: f64 = 0.03;
pub const PROSPECTOR_GEM: f64 = 1.1;
pub const DEEP_DELVER_MULT: f64 = 2.0;
pub const CUT_RATIO: f64 = 2.0;
/// `Math.trunc((a + b) / 2)`, then the act's band.
fn pair_band(a: f64, b: f64) -> f64 {
    act_band(((a + b) / 2.0).trunc())
}
/// `pickAxeBand`: (INT + AGI) / 2.
pub fn pick_axe_band(intelligence: f64, agility: f64) -> f64 {
    pair_band(intelligence, agility)
}

// ---- Logging's act ----

/// `chopsFor`: 5 (1-2), 6 (3-4), 8 (5-6); a Lumberjack two fewer, three at least.
pub fn chops_for(tier: f64, lumberjack: bool) -> f64 {
    let base = if tier <= 2.0 {
        5.0
    } else if tier <= 4.0 {
        6.0
    } else {
        8.0
    };
    f64::max(3.0, base - if lumberjack { 2.0 } else { 0.0 })
}
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChopAct {
    pub ring_s: f64,
    pub ring_from: f64,
    pub ring_to: f64,
    pub band_novice: f64,
    pub band_master: f64,
    pub swing_s: f64,
    pub creak_at: f64,
}
pub const CHOP_ACT: ChopAct = ChopAct {
    ring_s: 0.9,
    ring_from: 3.0,
    ring_to: 0.5,
    band_novice: 0.12,
    band_master: 0.2,
    swing_s: 0.45,
    creak_at: 0.5,
};
/// `ringBand`: 12% of the notch at Novice to 20% at Master, x the attribute band.
pub fn ring_band(rank: f64, band: f64) -> f64 {
    (CHOP_ACT.band_novice + ((CHOP_ACT.band_master - CHOP_ACT.band_novice) * js_clamp(rank, 0.0, 100.0)) / 100.0) * band
}
/// `cutsMax`.
pub fn cuts_max(tier: f64, lumberjack: bool) -> f64 {
    (chops_for(tier, lumberjack) / 2.0).ceil()
}
/// `woodAxeBand`: (INT + STR) / 2.
pub fn wood_axe_band(intelligence: f64, strength: f64) -> f64 {
    pair_band(intelligence, strength)
}
pub const HEARTWOOD_CHANCE: f64 = 0.02;
pub const FORESTER_MULT: f64 = 2.0;
pub const RESIN_CHANCE: f64 = 0.25;

// ---- Hunting's act ----

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TraceAct {
    pub min_points: f64,
    pub max_points: f64,
    pub span_yaw_deg: f64,
    pub span_pitch_deg: f64,
    pub start_deg: f64,
    pub tol_deg: f64,
    pub master_widen: f64,
    pub step_deg: f64,
    pub min_s: f64,
    pub max_s: f64,
    pub clean: f64,
    pub torn: f64,
    pub gentle_s: f64,
}
pub const TRACE_ACT: TraceAct = TraceAct {
    min_points: 5.0,
    max_points: 9.0,
    span_yaw_deg: 14.0,
    span_pitch_deg: 3.0,
    start_deg: 2.5,
    tol_deg: 3.0,
    master_widen: 0.5,
    step_deg: 0.25,
    min_s: 0.6,
    max_s: 6.0,
    clean: 0.8,
    torn: 0.4,
    gentle_s: 1.2,
};
/// `tracePoints`: 4 + tier, 5 to 9.
pub fn trace_points(tier: f64) -> f64 {
    let t = dfo_travel::js::to_int32(tier) as f64;
    js_clamp(4.0 + t, TRACE_ACT.min_points, TRACE_ACT.max_points)
}
/// `traceTolerance` (degrees).
pub fn trace_tolerance(rank: f64, band: f64) -> f64 {
    TRACE_ACT.tol_deg * band * (1.0 + (TRACE_ACT.master_widen * js_clamp(rank, 0.0, 100.0)) / 100.0)
}
/// `knifeBand`: (INT + AGI) / 2.
pub fn knife_band(intelligence: f64, agility: f64) -> f64 {
    pair_band(intelligence, agility)
}

// ---- the stations' fees ----

pub const SMELT_MAX: f64 = 100.0;
pub const FORGE_FEE: f64 = 50.0;
pub const WORKBENCH_FEE: f64 = 50.0;
pub const LOOM_FEE: f64 = 50.0;
pub const MASON_FEE: f64 = 50.0;
pub const ALCHEMY_FEE: f64 = 25.0;
pub const ENCHANT_FEE: f64 = 50.0;
pub const JEWEL_FEE: f64 = 50.0;
/// `COOK_FIRE`: any lit fire, no fee.
pub const COOK_FIRE_KIND: &str = "fire";
pub const COOK_FIRE_FEE: f64 = 0.0;
pub const STOCK_MAX: f64 = 100.0;

// ---- the crafter's limit ----

/// `craftXpCap`: a craft not among the two past Journeyman stops one XP short of rank 51.
pub fn craft_xp_cap(profession: &str, ranks: &[(String, f64)]) -> f64 {
    let own = track_of(profession);
    // an object's entries: a track named twice counts once, at its last rank
    let past = ranks
        .iter()
        .enumerate()
        .filter(|(i, (p, _))| !ranks[i + 1..].iter().any(|(q, _)| q == p))
        .filter(|(_, (p, r))| p != own && is_crafting_track(p) && *r > JOURNEYMAN_RANK)
        .count();
    if past >= CRAFTS_ABOVE_JOURNEYMAN {
        xp_for_rank(JOURNEYMAN_RANK + 1.0) - 1.0
    } else {
        PROF_XP_MAX
    }
}

/// The crafter's limit over one track: what it may hold, its room, who holds it there, and the rank it is held at.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CraftLimit {
    pub cap: f64,
    pub room: f64,
    pub by: Vec<&'static str>,
    pub rank: f64,
}
/// `Number(xp) || 0`.
fn or_zero(x: f64) -> f64 {
    if x.is_nan() {
        0.0
    } else {
        x
    }
}
/// `craftLimit`.
pub fn craft_limit(profession: &str, ranks: &[(String, f64)], xp: f64) -> CraftLimit {
    let own = track_of(profession);
    let cap = if is_crafting_track(own) { craft_xp_cap(profession, ranks) } else { PROF_XP_MAX };
    let rank_of = |p: &str| ranks.iter().rev().find(|(q, _)| q == p).map_or(0.0, |(_, r)| *r);
    let by = if cap < PROF_XP_MAX {
        PROFESSIONS
            .iter()
            .filter(|p| p.kind == "crafting" && p.id != own && rank_of(p.id) > JOURNEYMAN_RANK)
            .map(|p| p.id)
            .collect()
    } else {
        Vec::new()
    };
    let x = or_zero(xp);
    CraftLimit { cap, room: f64::max(0.0, cap - x), by, rank: rank_of_xp(f64::max(cap, x)) }
}
/// `craftLimitOf`: the limit read off the track views the service answered (`{ profession, xp }`).
pub fn craft_limit_of<'a>(tracks: impl IntoIterator<Item = &'a Value>, profession: &str) -> CraftLimit {
    let list: Vec<&Value> = tracks.into_iter().filter(|v| v.get("profession").is_some_and(Value::is_string)).collect();
    let name = |v: &Value| v["profession"].as_str().unwrap_or("").to_string();
    let ranks: Vec<(String, f64)> = list.iter().map(|v| (name(v), rank_of_xp(num_of(v.get("xp"))))).collect();
    let own = list.iter().find(|v| v["profession"] == track_of(profession));
    // `own?.xp ?? 0`, then craftLimit's `Number(xp) || 0`
    let xp = own.and_then(|v| v.get("xp")).filter(|v| !v.is_null()).map_or(0.0, |v| num_of(Some(v)));
    craft_limit(profession, &ranks, xp)
}
/// `creditedXp`: what an act credits, never past the track's room, never below none.
pub fn credited_xp(earned: f64, room: f64) -> f64 {
    f64::max(0.0, or_zero(earned).min(room))
}

// ---- the Builder and the Fortifier ----

pub const BUILDER_STONE_OFF_PCT: f64 = 10.0;
/// `isBuilder`: a track's choice at 50.
pub fn is_builder(spec50: Option<&str>) -> bool {
    spec50 == Some("builder")
}
/// `fortificationStone`: a Builder's need a tenth fewer, rounded up; a need that is no whole count is none.
pub fn fortification_stone(need: f64, builder: bool) -> f64 {
    if !is_safe_integer(need) || need <= 0.0 {
        return 0.0;
    }
    if builder {
        (need * (100.0 - BUILDER_STONE_OFF_PCT) / 100.0).ceil()
    } else {
        need
    }
}
pub const FORTIFIER_SAVES_A_SEASON: f64 = 1.0;
pub const FORTIFIER_WORK: &str = "walls";
/// `isFortifier`: a track's choice at 100.
pub fn is_fortifier(spec100: Option<&str>) -> bool {
    spec100 == Some("fortifier")
}
/// `isSiegewright`: Carpentry's choice at 100.
pub fn is_siegewright(spec100: Option<&str>) -> bool {
    spec100 == Some("siegewright")
}
/// `fortifierReady`: whether a Fortifier may save Walls again this Season (a count that is no whole number spends it).
pub fn fortifier_ready(saves: f64) -> bool {
    (if is_safe_integer(saves) { saves } else { FORTIFIER_SAVES_A_SEASON }) < FORTIFIER_SAVES_A_SEASON
}
/// `wallsOnCapture`: `(tier, saved)` - kept by a ready Fortifier, else one tier down.
pub fn walls_on_capture(tier: f64, fortifier: bool, saves: f64) -> (f64, bool) {
    let t = if is_safe_integer(tier) && tier > 0.0 { tier } else { 0.0 };
    if t == 0.0 {
        return (0.0, false);
    }
    if fortifier && fortifier_ready(saves) {
        return (t, true);
    }
    (t - 1.0, false)
}

// ---- Court writs ----

/// `courtWritCount`: 6 x max(1, ceil(active / 100)).
pub fn court_writ_count(active: f64) -> f64 {
    6.0 * f64::max(1.0, (f64::max(0.0, or_zero(active)) / 100.0).ceil())
}
pub const COURT_WRITS_PER_DAY: f64 = 3.0;
/// The units a writ of each tier asks, `[least, most]`, tiers 1 to 7.
pub const WRIT_UNITS: [[f64; 2]; 7] =
    [[20.0, 50.0], [10.0, 40.0], [10.0, 30.0], [10.0, 30.0], [10.0, 20.0], [10.0, 20.0], [10.0, 10.0]];
/// `writPay`: units x value x 1.2.
pub fn writ_pay(units: f64, value: f64) -> f64 {
    (units * value * 6.0) / 5.0
}
/// renown.js `RENOWN_RATE_PCT`: the share of every Renown source paid.
pub const RENOWN_RATE_PCT: f64 = 75.0;
/// renown.js `renownRate`, floored to a whole XP.
pub fn renown_rate(full_xp: f64) -> f64 {
    ((f64::max(0.0, or_zero(full_xp).trunc()) * RENOWN_RATE_PCT) / 100.0).floor()
}
/// `writRenown`: 25 x tier x units / 10, at the rate.
pub fn writ_renown(tier: f64, units: f64) -> f64 {
    renown_rate((25.0 * tier * units) / 10.0)
}
pub const WRIT_TIER_WEIGHTS: [f64; 4] = [40.0, 25.0, 15.0, 10.0];
