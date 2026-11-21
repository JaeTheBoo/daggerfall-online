//! The stations' works with no act (`src/net/professionLaw.js`): the forge's smelts, a log burnt or sawn, a hide cured,
//! the loom's cloth, the mason's bench, the alchemy station's transmutations - what a unit takes and makes, its XP, the
//! origin of its products. The account service does each work; the client lists and predicts them.

use std::sync::OnceLock;

use serde::Serialize;
use serde_json::Value;

use dfo_travel::js::is_safe_integer;

use super::law::{top_tier, TIER_RANKS};
use super::materials::{mined_material, rows, wood_of, PLANT_GROUPS};

/// One input of a work: `catalyst` - spent, but its origin never reaches the product.
#[derive(Clone, Debug, Serialize)]
pub struct Input {
    pub key: String,
    pub n: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub catalyst: Option<bool>,
}
/// A choice that makes a unit of work yield `per`.
#[derive(Clone, Debug, Serialize)]
pub struct More {
    pub profession: &'static str,
    pub spec: &'static str,
    pub per: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rank: Option<f64>,
}
/// The choice a work asks before anything moves (the Transmuter's).
#[derive(Clone, Debug, Serialize)]
pub struct WorkSpec {
    pub profession: &'static str,
    pub rank: f64,
    pub id: &'static str,
}
/// A station's work.
#[derive(Clone, Debug, Serialize)]
pub struct Work {
    pub id: String,
    pub out: String,
    pub inputs: Vec<Input>,
    pub station: &'static str,
    pub per: f64,
    pub more: Option<More>,
    pub xp: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embers: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tier: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rank: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub act: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spec: Option<WorkSpec>,
}

fn input(key: &str, n: f64) -> Input {
    Input { key: key.into(), n, catalyst: None }
}
fn work(id: &str, out: &str, inputs: Vec<Input>) -> Work {
    Work {
        id: id.into(),
        out: out.into(),
        inputs,
        station: "forge",
        per: 1.0,
        more: None,
        xp: Some("smithing"),
        embers: None,
        tier: None,
        rank: None,
        act: None,
        spec: None,
    }
}
const QUARTERMASTER: More = More { profession: "smithing", spec: "quartermaster", per: 2.0, rank: None };
fn ingot(id: &str, inputs: Vec<Input>) -> Work {
    Work { more: Some(QUARTERMASTER), ..work(id, id, inputs) }
}

/// The Deadlands Embers a unit of the Daedric smelt spends.
pub const DAEDRIC_EMBERS: f64 = 1.0;
/// `workEmbers`: the Embers `count` units spend - none for every other work.
pub fn work_embers(r: Option<&Work>, count: f64) -> f64 {
    match r.and_then(|r| r.embers) {
        Some(e) if is_safe_integer(e) && e > 0.0 && is_safe_integer(count) && count > 0.0 => e * count,
        _ => 0.0,
    }
}
pub const LINEN_FIBRE: i64 = 12;
pub const LINEN_IN: f64 = 2.0;
pub const WOOL_FURS: [&str; 5] = ["hide:rat", "hide:wolf", "hide:boar", "hide:bear", "hide:tiger"];
pub const SPIN_IN: f64 = 2.0;
pub const MORTAR_BATCH: f64 = 10.0;
pub const TRANSMUTE_LADDER: [&str; 5] = ["metal:tin", "metal:copper", "metal:silver", "metal:gold", "metal:platinum"];
pub const TRANSMUTER: WorkSpec = WorkSpec { profession: "alchemy", rank: 100.0, id: "transmuter" };
pub const TRANSMUTE_IN: f64 = 2.0;
pub const TRANSMUTE_MERCURY: f64 = 1.0;

/// Every work, by station group, in the windows' order.
pub struct Works {
    pub smelt: Vec<Work>,
    pub burn: Vec<Work>,
    pub saw: Vec<Work>,
    pub cure: Vec<Work>,
    pub weave: Vec<Work>,
    pub spin: Vec<Work>,
    pub mason: Vec<Work>,
    pub transmute: Vec<Work>,
}

fn build() -> Works {
    let r = rows();
    let smelt = vec![
        ingot("ingot:iron", vec![input("metal:iron", 2.0)]),
        ingot("ingot:steel", vec![input("ingot:iron", 1.0), input("wood:charcoal", 1.0)]),
        ingot("ingot:silver", vec![input("metal:silver", 2.0)]),
        work("metal:brass", "metal:brass", vec![input("metal:copper", 1.0), input("metal:tin", 1.0)]),
        ingot("ingot:moonstone", vec![input("ore:moonstone", 2.0)]),
        ingot("ingot:dwarven", vec![input("ore:dwarven", 2.0)]),
        ingot("ingot:mithril", vec![input("ore:mithril", 2.0)]),
        ingot("ingot:adamantium", vec![input("ore:adamantium", 2.0)]),
        ingot("ingot:ebony", vec![input("ore:ebony", 2.0)]),
        ingot("ingot:orichalcum", vec![input("ore:orichalcum", 2.0)]),
        Work {
            embers: Some(DAEDRIC_EMBERS),
            ..ingot(
                "ingot:daedric",
                vec![
                    input("ingot:ebony", 1.0),
                    Input { key: r.daedra_heart.key.clone(), n: 1.0, catalyst: Some(true) },
                ],
            )
        },
    ];
    let wood = |l: &super::materials::Material| wood_of(&l.key).unwrap_or("");
    let burn = r
        .logs
        .iter()
        .map(|l| Work {
            more: Some(More { profession: "logging", spec: "charcoal-burner", per: 2.0, rank: None }),
            xp: None,
            ..work(&format!("burn:{}", wood(l)), &r.charcoal.key, vec![input(&l.key, 1.0)])
        })
        .collect();
    let saw = r
        .logs
        .iter()
        .map(|l| Work {
            station: "workbench",
            per: 2.0,
            more: Some(More { profession: "logging", spec: "timberwright", per: 3.0, rank: None }),
            xp: None,
            ..work(&format!("saw:{}", wood(l)), &format!("plank:{}", wood(l)), vec![input(&l.key, 1.0)])
        })
        .collect();
    let bear = r.bear_hide().key.clone();
    let mut curing: Vec<&super::materials::Material> =
        r.hides.iter().filter(|h| h.hide.as_ref().is_some_and(|p| p.cures.is_some())).collect();
    dfo_js::sort_by(&mut curing, |a, b| {
        let d = a.tier - b.tier;
        if d != 0.0 && !d.is_nan() {
            d
        } else {
            f64::from(u8::from(a.key == bear)) - f64::from(u8::from(b.key == bear))
        }
    });
    let cure = curing
        .iter()
        .map(|h| Work {
            station: "loom",
            more: Some(More { profession: "hunting", spec: "tanner", per: 2.0, rank: Some(50.0) }),
            xp: None,
            ..work(
                &format!("cure:{}", h.key.trim_start_matches("hide:")),
                h.hide.as_ref().and_then(|p| p.cures).unwrap_or(""),
                vec![input(&h.key, 2.0)],
            )
        })
        .collect();
    let loom = |w: Work| Work { station: "loom", xp: None, ..w };
    let mut weave = vec![loom(work("weave:silk", &r.cloths[2].key, vec![input("hide:spider", 3.0)]))];
    for (g, _) in PLANT_GROUPS {
        let side = if g == "p1" { "north" } else { "south" };
        weave.push(loom(work(
            &format!("weave:linen-{side}"),
            &r.cloths[0].key,
            vec![input(&format!("{g}:{LINEN_FIBRE}"), LINEN_IN)],
        )));
    }
    let spin = WOOL_FURS
        .iter()
        .map(|k| {
            loom(work(&format!("spin:{}", k.trim_start_matches("hide:")), &r.cloths[1].key, vec![input(k, SPIN_IN)]))
        })
        .collect();
    let mason_work = |w: Work, tier: f64| Work {
        station: "mason",
        xp: Some("masonry"),
        tier: Some(tier),
        rank: Some(TIER_RANKS[tier as usize - 1]),
        act: Some("chisel"),
        ..w
    };
    let rough = &r.stones[0];
    let mason = vec![
        mason_work(
            Work {
                more: Some(More { profession: "masonry", spec: "quarryman", per: 2.0, rank: Some(50.0) }),
                ..work("cut:stone", &r.stones[1].key, vec![input(&rough.key, 2.0)])
            },
            rough.tier,
        ),
        mason_work(
            Work {
                per: MORTAR_BATCH,
                ..work(
                    "mix:mortar",
                    &r.mortar.key,
                    vec![input("metal:sulphur", 1.0), input("metal:lead", 1.0), input(&rough.key, 5.0)],
                )
            },
            r.mortar.tier,
        ),
    ];
    let transmute = TRANSMUTE_LADDER[..TRANSMUTE_LADDER.len() - 1]
        .iter()
        .enumerate()
        .map(|(i, from)| Work {
            station: "alchemy",
            xp: None,
            spec: Some(TRANSMUTER),
            ..work(
                &format!("transmute:{}", from.trim_start_matches("metal:")),
                TRANSMUTE_LADDER[i + 1],
                vec![input(from, TRANSMUTE_IN), input("metal:mercury", TRANSMUTE_MERCURY)],
            )
        })
        .collect();
    Works { smelt, burn, saw, cure, weave, spin, mason, transmute }
}

/// The works, built once.
pub fn works() -> &'static Works {
    static W: OnceLock<Works> = OnceLock::new();
    W.get_or_init(build)
}
impl Works {
    /// `WORK_RECIPES`: every work, by its group's order.
    pub fn all(&self) -> impl Iterator<Item = &Work> {
        self.smelt
            .iter()
            .chain(&self.burn)
            .chain(&self.saw)
            .chain(&self.cure)
            .chain(&self.weave)
            .chain(&self.spin)
            .chain(&self.mason)
            .chain(&self.transmute)
    }
}
/// `smeltRecipe`: a work by its id.
pub fn smelt_recipe(id: &str) -> Option<&'static Work> {
    works().all().find(|r| r.id == id)
}
/// `EMBER_MADE`: what only a work that spends Embers makes.
pub fn ember_made() -> Vec<&'static str> {
    let mut out: Vec<&str> = Vec::new();
    for r in works().all().filter(|r| work_embers(Some(r), 1.0) > 0.0) {
        if !out.contains(&r.out.as_str()) {
            out.push(&r.out);
        }
    }
    out
}
/// `workSpecOk`: a work's asked choice stands for the track's choices at its rank.
pub fn work_spec_ok(r: Option<&Work>, spec50: Option<&str>, spec100: Option<&str>) -> bool {
    match r.and_then(|r| r.spec.as_ref()) {
        None => true,
        Some(s) => {
            (if s.rank == 50.0 {
                spec50
            } else if s.rank == 100.0 {
                spec100
            } else {
                None
            }) == Some(s.id)
        }
    }
}
/// `workOpen`: a mason's work asks its tier's rank; every other none.
pub fn work_open(r: Option<&Work>, rank: f64) -> bool {
    r.is_some_and(|r| rank >= r.rank.unwrap_or(0.0))
}
/// `workSpecRank`: the rank a work's raising choice is made at.
pub fn work_spec_rank(r: &Work) -> f64 {
    r.more.as_ref().and_then(|m| m.rank).unwrap_or(100.0)
}
/// `workPer`: what a unit makes for a character whose choices by profession are `specs_at`.
pub fn work_per(r: &Work, specs_at: &dyn Fn(&str) -> Option<String>) -> f64 {
    match &r.more {
        Some(m) if specs_at(m.profession).as_deref() == Some(m.spec) => m.per,
        _ => r.per,
    }
}
/// `smeltXp`: 10 x tier a unit, a quarter for a recipe more than two tiers below the rank's top.
pub fn smelt_xp(tier: f64, units: f64, rank: f64) -> f64 {
    let xp = 10.0 * tier * units;
    if tier < top_tier(rank) - 2.0 {
        (xp / 4.0).floor()
    } else {
        xp
    }
}
/// `smeltOrigin`: of `count` products, how many are bought - each input spent bought-first; a catalyst's never count.
pub fn smelt_origin(r: &Work, count: f64, bought: &[f64]) -> (f64, f64) {
    let mut b: f64 = 0.0;
    for (i, inp) in r.inputs.iter().enumerate() {
        if inp.catalyst == Some(true) {
            continue;
        }
        let have = bought.get(i).copied().unwrap_or(0.0);
        let have = if have.is_nan() { f64::NAN } else { have.max(0.0) };
        let x = (js_min(have, inp.n * count) / inp.n).ceil();
        b = js_max(b, x);
    }
    b = js_min(count, b);
    (count - b, b)
}
fn js_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.min(b)
    }
}
fn js_max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.max(b)
    }
}

/// `fortificationNeeds`: a project's needs, a Builder's stone cut.
pub fn fortification_needs(needs: &[(String, Value)], builder: bool) -> Vec<(String, Value)> {
    needs
        .iter()
        .map(|(k, n)| {
            if mined_material(k).is_some_and(|m| m.family == "stone") {
                let x = n.as_f64().unwrap_or(f64::NAN);
                (k.clone(), Value::from(super::law::fortification_stone(x, builder)))
            } else {
                (k.clone(), n.clone())
            }
        })
        .collect()
}
