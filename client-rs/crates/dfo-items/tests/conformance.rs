//! Holds the port to the JS: `conformance/items.fixture.mjs` writes every rule's answer for every template and a
//! few thousand generated items (`node conformance/run-all.mjs`); each must come out the same here.

use std::path::PathBuf;

use dfo_items::armor;
use dfo_items::equip::{slot, Career};
use dfo_items::info::{condition_word, material_name};
use dfo_items::inventory::{self, is_enchanted, is_gold_pieces, is_summoned, item_is_identified};
use dfo_items::js;
use dfo_items::loot;
use dfo_items::piece::{
    self, count_of, is_purse, print_of, shape_of, stack_key_of, stack_power_of,
};
use dfo_items::value::{
    condition_percentage, condition_share, found_sale_percentage, material_value, mend_order,
};
use dfo_items::weapons::{self, weapon_max_damage, weapon_min_damage, weapon_skill_used};
use dfo_items::{Item, ItemRules, Rri, TemplateBook};
use serde_json::{json, Map, Value};

fn fixture(name: &str) -> Value {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../conformance/fixtures/items")
        .join(name);
    let text = std::fs::read_to_string(&p)
        .unwrap_or_else(|e| panic!("{}: {e} (run node conformance/run-all.mjs)", p.display()));
    serde_json::from_str(&text).expect("fixture JSON")
}

/// A number as the fixture writes it: a non-finite one as its name.
fn n(x: f64) -> Value {
    if x.is_finite() {
        js::number(x)
    } else {
        Value::from(js::number_to_string(x))
    }
}

/// Deep equality, numbers by value.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Value::Array(x), Value::Array(y)) => {
            x.len() == y.len() && x.iter().zip(y).all(|(p, q)| same(p, q))
        }
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| same(v, w)))
        }
        _ => a == b,
    }
}

fn opt_str<S: Into<String>>(v: Option<S>) -> Value {
    v.map_or(Value::Null, |s| Value::from(s.into()))
}

const CAREERS: [Career; 4] = [
    Career {
        weapon_armor_shields_bitfield: 0,
        forbidden_materials_flags: 0,
    },
    Career {
        weapon_armor_shields_bitfield: 0x3f,
        forbidden_materials_flags: 0,
    },
    Career {
        weapon_armor_shields_bitfield: (0x07 << 6) | (0x0f << 9),
        forbidden_materials_flags: 0x3ff,
    },
    Career {
        weapon_armor_shields_bitfield: (0x02 << 6) | (0x05 << 9) | 0x21,
        forbidden_materials_flags: 0x0a5,
    },
];

fn full_table() -> Vec<Option<Item>> {
    let mut t = vec![None; slot::COUNT];
    for s in [
        slot::AMULET0,
        slot::BRACER0,
        slot::RING0,
        slot::BRACELET0,
        slot::MARK0,
        slot::CRYSTAL0,
        slot::CLOAK2,
    ] {
        t[s as usize] = Some(Item::new("Jewellery", 135));
    }
    t[slot::RIGHT_HAND as usize] = Some(Item::new("Weapons", 122));
    t
}

fn answers(r: &ItemRules, it: &Item) -> Map<String, Value> {
    let empty = vec![None; slot::COUNT];
    let full = full_table();
    let mut minted = it.clone();
    r.mint_condition(&mut minted);
    let raw = |i: &Item, k: &str| i.get(k).cloned().unwrap_or(Value::Null);
    let mut av = [100.0; armor::NUMBER_BODY_PARTS];
    r.update_armor_values(&mut av, it, true);
    let mut o = Map::new();
    let mut put = |k: &str, v: Value| {
        o.insert(k.into(), v);
    };
    put(
        "templateKnown",
        json!(r.book.of(it.template_index()).is_some()),
    );
    put("lawKnown", json!(r.book.law(it.template_index()).is_some()));
    put("baseValue", n(r.item_base_value(it)));
    put("lawBaseValue", n(r.item_base_value(it)));
    put("valueOf", n(r.item_value_of(it)));
    put("conditionPercentage", n(condition_percentage(it)));
    put("conditionShare", n(condition_share(it)));
    put(
        "mint",
        json!([
            raw(&minted, "maxCondition"),
            raw(&minted, "currentCondition")
        ]),
    );
    put("worldTexture", json!(r.uses_world_texture(it)));
    put("ammunition", json!(r.is_ammunition(it)));
    put("enchanted", json!(is_enchanted(it)));
    put("summoned", json!(is_summoned(it)));
    put("gold", json!(is_gold_pieces(it)));
    put("stackable", json!(r.is_stackable(it)));
    put("stackOpen", json!(r.stack_open(it)));
    put("unitKg", n(r.unit_weight_kg(it)));
    put("effectiveKg", n(r.effective_unit_weight_kg(it)));
    put("weight", n(r.item_weight(it)));
    put("pieceKg3", n(r.piece_kg(it, 3.0)));
    put("handsBow", json!(r.item_hands(it, true) as i32));
    put("hands", json!(r.item_hands(it, false) as i32));
    put("wearable", json!(r.wearable(it, false)));
    put("slotEmpty", json!(r.equip_slot(&empty, it, false)));
    put("slotFull", json!(r.equip_slot(&full, it, false)));
    put("delay", r.equip_delay(it).map_or(Value::Null, Value::from));
    put("bodyParts", json!(r.armor_body_parts(it)));
    put("armorValue", n(armor::item_armor_value(it, &r.rri)));
    put(
        "forbidden",
        json!(CAREERS
            .iter()
            .map(|c| r.is_forbidden_equip(c, it))
            .collect::<Vec<_>>()),
    );
    put("proficiency", json!(r.weapon_proficiency_flag(it)));
    put("broken", json!(dfo_items::equip::is_broken_item(it)));
    put("mayLeft", json!(r.may_hold(it, slot::LEFT_HAND, false)));
    put("mayRight", json!(r.may_hold(it, slot::RIGHT_HAND, false)));
    put("weightString", json!(r.weight_string(it)));
    put(
        "damage",
        if it.has("templateIndex") {
            let (lo, hi) = r.weapon_damage_range(it);
            json!([lo, hi])
        } else {
            Value::Null
        },
    );
    put("armourMod", json!(r.armour_mod_string(it)));
    put("damageLine", opt_str(r.item_damage_line(it)));
    put("handsLine", opt_str(r.item_hands_line(it, false)));
    put("armourLine", opt_str(r.item_armour_line(it)));
    put("armorTypeLine", opt_str(r.item_armor_type_line(it)));
    put("materialName", json!(material_name(it)));
    put("conditionWord", json!(condition_word(it)));
    put("identified", json!(item_is_identified(it)));
    put("foundSale", n(found_sale_percentage(it)));
    put("pieceStacks", json!(r.piece_stacks(it)));
    put("count", n(count_of(it)));
    put("stackKey", json!(stack_key_of(it)));
    put("stackPower", json!(stack_power_of(it)));
    put("print", json!(print_of(it)));
    put("shape", json!(shape_of(it)));
    put("purse", json!(is_purse(it)));
    put(
        "leafStacks",
        json!(r.book.leaf_row_stacks(it.template_index())),
    );
    put(
        "armorValues",
        json!(av.iter().map(|&x| n(x)).collect::<Vec<_>>()),
    );
    o
}

fn switches(v: &Value) -> Rri {
    let b = |k: &str| v[k].as_bool().unwrap_or(false);
    Rri {
        enabled: b("Enabled"),
        bandaging: b("bandaging"),
        weapon_balance: b("weaponBalance"),
        new_weapons: b("newWeapons"),
        new_armor: b("newArmor"),
    }
}

struct Misses(Vec<String>, usize);
impl Misses {
    fn check(&mut self, what: String, want: &Value, got: &Value) {
        self.1 += 1;
        if !same(want, got) {
            if self.0.len() < 40 {
                self.0.push(format!("{what}: JS {want} Rust {got}"));
            } else {
                self.0.push(String::new());
            }
        }
    }
    fn done(self, name: &str) {
        let shown: Vec<_> = self.0.iter().filter(|s| !s.is_empty()).cloned().collect();
        assert!(
            self.0.is_empty(),
            "{name}: {} of {} answers differ:\n{}",
            self.0.len(),
            self.1,
            shown.join("\n")
        );
        assert!(self.1 > 0, "{name}: nothing compared");
    }
}

#[test]
fn embedded_templates_are_the_fixtures() {
    let embedded: Value =
        serde_json::from_str(dfo_items::templates::TEMPLATES_JSON).expect("embedded JSON");
    assert!(
        embedded == fixture("templates.json"),
        "data/templates.json differs from conformance/fixtures/items/templates.json: copy the fixture over"
    );
    let book = TemplateBook::embedded(true);
    assert_eq!(
        book.rows().count(),
        embedded["rows"].as_array().map_or(0, Vec::len)
    );
}

#[test]
fn every_item_answers_as_the_js() {
    let cases = fixture("cases.json");
    let items: Vec<Item> = cases["items"]
        .as_array()
        .expect("items")
        .iter()
        .filter_map(Item::from_value)
        .collect();
    let on_pairs = &cases["configs"]["rriOn"]["pairs"];
    let templates = fixture("templates.json");
    for (name, cfg) in cases["configs"].as_object().expect("configs") {
        let r = ItemRules::new(switches(&cfg["switches"]));
        let mut m = Misses(Vec::new(), 0);
        let cols = cfg["cases"].as_object().expect("cases");
        for (i, it) in items.iter().enumerate() {
            let got = answers(&r, it);
            for (k, col) in cols {
                let g = got
                    .get(k)
                    .unwrap_or_else(|| panic!("no Rust answer for {k}"));
                m.check(format!("{name} item {i} {k} {}", it.to_value()), &col[i], g);
            }
        }
        let pairs = cfg["pairs"].as_object().expect("pairs");
        for k in 0..items.len() {
            let a = &items[k];
            let b = Item::from_value(&on_pairs["b"][k]).expect("pair b");
            m.check(
                format!("{name} pair {k} stacksWith"),
                &pairs["stacksWith"][k],
                &json!(r.stacks_with(a, &b)),
            );
            if let Some(mend) = pairs.get("mend") {
                m.check(
                    format!("{name} pair {k} mend"),
                    &mend[k],
                    &n(mend_order(a, &b)),
                );
            }
        }
        for l in cfg["lists"].as_array().expect("lists") {
            let from = l["from"].as_u64().expect("from") as usize;
            let slice = &items[from..from + 10];
            m.check(
                format!("{name} list {from} total"),
                &l["total"],
                &n(r.total_weight(slice)),
            );
            let gold = l["gold"].as_f64().unwrap_or(0.0);
            m.check(
                format!("{name} list {from} carried"),
                &l["carried"],
                &n(r.carried_weight(slice, gold)),
            );
        }
        for p in cfg["packs"].as_array().expect("packs") {
            let from = p["from"].as_u64().expect("from") as usize;
            let slice = &items[from..from + 12];
            let mut added: Vec<Item> = slice[..6].to_vec();
            let front = p["front"].as_bool().expect("front");
            r.add_item(&mut added, slice[6].clone(), front);
            r.add_item(&mut added, slice[0].clone(), front);
            let mut marked = slice[1].clone();
            marked.set("counterPaid", json!(7));
            marked.set("counterValue", json!(3));
            marked.set("counterBought", json!(true));
            r.add_item(&mut added, marked, front);
            let added: Vec<Value> = added.iter().map(Item::to_value).collect();
            m.check(
                format!("{name} pack {from} added"),
                &p["added"],
                &json!(added),
            );
            let g = &slice[from % 12];
            let (group, ti) = (
                g.group().unwrap_or(""),
                g.template_index().unwrap_or(f64::NAN),
            );
            let opts = [
                inventory::GetItem::default(),
                inventory::GetItem {
                    allow_enchanted: false,
                    allow_quest: false,
                    priority_to_conjured: false,
                },
                inventory::GetItem {
                    priority_to_conjured: true,
                    ..Default::default()
                },
            ];
            for (o, want) in opts.iter().zip(p["gets"].as_array().expect("gets")) {
                let got = if ti.fract() == 0.0 {
                    inventory::get_item(slice, group, ti as i64, *o)
                } else {
                    None
                };
                m.check(
                    format!("{name} pack {from} get {o:?}"),
                    want,
                    &json!(got.map_or(-1, |i| i as i64)),
                );
            }
            let arrows: Vec<Item> = p["arrows"]
                .as_array()
                .expect("arrows")
                .iter()
                .filter_map(Item::from_value)
                .collect();
            let conj = inventory::GetItem {
                allow_enchanted: true,
                allow_quest: false,
                priority_to_conjured: true,
            };
            let got = inventory::get_item(&arrows, "Weapons", 131, conj).map_or(-1, |i| i as i64);
            m.check(
                format!("{name} pack {from} conjured"),
                &p["conjured"],
                &json!(got),
            );
            let ammo =
                [129, 560].map(|t| n(inventory::ammo_count_for(&arrows, &Item::new("Weapons", t))));
            m.check(format!("{name} pack {from} ammo"), &p["ammo"], &json!(ammo));
            let empty = vec![None; slot::COUNT];
            let full = full_table();
            for (k, it) in slice.iter().enumerate() {
                let lv =
                    |t: &[Option<Item>]| r.wear_leavers(t, it, r.equip_slot(t, it, false), false);
                m.check(
                    format!("{name} pack {from} leavers {k}"),
                    &p["leavers"][k],
                    &json!([lv(&empty), lv(&full)]),
                );
            }
        }
        let t = &cfg["tables"];
        for i in 0..=2100 {
            let ti = Some(i as f64);
            m.check(
                format!("{name} weaponMin {i}"),
                &t["weaponMin"][i],
                &json!(weapon_min_damage(ti, &r.rri)),
            );
            m.check(
                format!("{name} weaponMax {i}"),
                &t["weaponMax"][i],
                &json!(weapon_max_damage(ti, &r.rri)),
            );
            m.check(
                format!("{name} weaponSkill {i}"),
                &t["weaponSkill"][i],
                &json!(weapon_skill_used(ti, &r.rri)),
            );
        }
        for (j, row) in templates["rows"]
            .as_array()
            .expect("rows")
            .iter()
            .enumerate()
        {
            let i = row["index"].as_i64().expect("index");
            m.check(
                format!("{name} templateGroups {i}"),
                &t["templateGroups"][j],
                &json!(r.book.template_groups(i)),
            );
        }
        for (g, list) in t["templateFor"].as_object().expect("templateFor") {
            for (j, want) in list.as_array().expect("list").iter().enumerate() {
                m.check(
                    format!("{name} templateFor {g} {j}"),
                    want,
                    &json!(r.book.template_for(g, j).map(|t| t.index)),
                );
            }
        }
        m.done(name);
    }
}

#[test]
fn tables_answer_as_the_js() {
    let t = fixture("tables.json");
    let mut m = Misses(Vec::new(), 0);
    let f = |v: &Value| v.as_f64().expect("number");
    let weights: Vec<f64> = t["weights"]
        .as_array()
        .expect("weights")
        .iter()
        .map(f)
        .collect();
    let mats: Vec<f64> = t["mats"].as_array().expect("mats").iter().map(f).collect();
    let armors: Vec<f64> = t["armors"]
        .as_array()
        .expect("armors")
        .iter()
        .map(f)
        .collect();
    for (a, &wkg) in weights.iter().enumerate() {
        for (b, &mat) in mats.iter().enumerate() {
            m.check(
                format!("weightForMaterial {wkg} {mat}"),
                &t["weightForMaterial"][a][b],
                &n(weapons::weight_for_material(wkg, Some(mat))),
            );
        }
        m.check(
            format!("leatherWeight {wkg}"),
            &t["leatherWeight"][a],
            &n(inventory::leather_weight(wkg)),
        );
        m.check(
            format!("gpUnits {wkg}"),
            &t["gpUnits"][a],
            &n(inventory::weight_in_gp_units(wkg)),
        );
    }
    for (a, &am) in armors.iter().enumerate() {
        m.check(
            format!("materialArmorValue {am}"),
            &t["materialArmorValue"][a],
            &n(armor::material_armor_value(am)),
        );
        m.check(
            format!("plateMetal {am}"),
            &t["plateMetal"][a],
            &armor::plate_metal(am).map_or(Value::Null, n),
        );
        m.check(
            format!("familyOfNative {am}"),
            &t["familyOfNative"][a],
            &json!(armor::family_of_native(am)),
        );
        for k in 0..14 {
            for v in 0..9 {
                let got = armor::clamp_armor_variant((100 + k) as f64, am, v as f64 - 1.0);
                m.check(
                    format!("clampArmorVariant {} {am} {}", 100 + k, v as i64 - 1),
                    &t["clampArmorVariant"][k][a][v],
                    &n(got),
                );
            }
        }
    }
    for (b, &mat) in mats.iter().enumerate() {
        m.check(
            format!("weaponMaterialModifier {mat}"),
            &t["weaponMaterialModifier"][b],
            &json!(weapons::weapon_material_modifier(mat)),
        );
        m.check(
            format!("weaponToHit {mat}"),
            &t["weaponToHit"][b],
            &json!(weapons::weapon_to_hit(mat)),
        );
        for (a, p) in [1.0, 7.0, 25.0, 150.0].iter().enumerate() {
            m.check(
                format!("materialValue {p} {mat}"),
                &t["materialValue"][a][b],
                &n(material_value(*p, Some(mat))),
            );
        }
    }
    for c in t["canHold"].as_array().expect("canHold") {
        let a: Vec<f64> = c.as_array().expect("row").iter().map(f).collect();
        m.check(
            format!("canHold {c}"),
            &json!(a[4]),
            &n(inventory::can_hold_amount(a[0], a[1], a[2], a[3])),
        );
    }
    for row in t["numbers"].as_array().expect("numbers") {
        let x = f(&row[0]);
        m.check(
            format!("String({x})"),
            &row[1],
            &json!(js::number_to_string(x)),
        );
        m.check(format!("toFixed({x})"), &row[2], &json!(js::to_fixed(x, 2)));
        m.check(
            format!("JSON({x})"),
            &row[3],
            &json!(js::stringify(&row[0])),
        );
    }
    for row in t["keyOf"].as_array().expect("keyOf") {
        let (k, s) = (
            row[0].as_str().expect("kind"),
            row[1].as_str().expect("key"),
        );
        m.check(format!("keyOf {k} {s}"), &row[2], &json!(js::key_of(k, s)));
    }
    m.check(
        "lootStackMax".into(),
        &t["lootStackMax"],
        &n(loot::LOOT_STACK_MAX),
    );
    m.check(
        "lootListMax".into(),
        &t["lootListMax"],
        &json!(loot::LOOT_LIST_MAX),
    );
    m.check(
        "goldIntMax".into(),
        &t["goldIntMax"],
        &n(loot::GOLD_INT_MAX),
    );
    m.check(
        "groupByClass".into(),
        &t["groupByClass"],
        &json!(loot::ITEM_GROUP_NAME_BY_CLASS),
    );
    m.check(
        "freeFields".into(),
        &t["freeFields"],
        &json!(piece::FREE_FIELDS),
    );
    let parts: Vec<i32> = (-1..=7).map(dfo_items::equip::slot_for_body_part).collect();
    m.check(
        "slotForBodyPart".into(),
        &t["slotForBodyPart"],
        &json!(parts),
    );
    for (a, ti) in [102.0, 104.0, 103.0, 108.0, 107.0].iter().enumerate() {
        for (b, fam) in [Some(0), Some(1), Some(2), Some(3), None]
            .iter()
            .enumerate()
        {
            for (c, req) in [0.0, 2.0, 5.0].iter().enumerate() {
                let got = n(armor::armor_variant(*ti, *fam, *req));
                m.check(
                    format!("armorVariant {ti} {fam:?} {req}"),
                    &t["armorVariant"][a][b][c],
                    &got,
                );
            }
        }
    }
    let archives = [(true, 0), (true, 2), (false, 3), (false, 1)]
        .map(|(male, mo)| armor::armor_archive(male, mo));
    m.check("armorArchive".into(), &t["armorArchive"], &json!(archives));
    m.done("tables");
}

struct Artifacts(dfo_items::powers::Catalogue);
impl dfo_items::powers::PowerNames for Artifacts {
    fn param(&self, key: &str, param: &Value) -> String {
        self.0.param(key, param)
    }
    fn skill(&self, id: &Value) -> Option<String> {
        self.0.skill(id)
    }
    fn artifact_lines(&self, record: i64) -> Vec<Value> {
        json!([format!("Line {record}"), { "text": format!("Second {record}") }, "", { "text": "" }, 7])
            .as_array()
            .cloned()
            .unwrap_or_default()
    }
}

#[test]
fn powers_lines_answer_as_the_js() {
    let embedded: Value =
        serde_json::from_str(dfo_items::powers::POWERS_JSON).expect("embedded JSON");
    assert!(
        embedded == fixture("powers.json"),
        "data/powers.json differs from the fixture's: copy it over"
    );
    let names = Artifacts(dfo_items::powers::Catalogue::embedded());
    let f = fixture("powers-cases.json");
    let mut m = Misses(Vec::new(), 0);
    for (k, c) in f["cases"].as_array().expect("cases").iter().enumerate() {
        let item = Item::from_value(&c["item"]).expect("item");
        let identified = c["identified"].as_bool().expect("identified");
        let got = dfo_items::powers::magic_powers_lines(&item, identified, &names);
        m.check(
            format!("powers {k} {}", c["item"]),
            &c["lines"],
            &json!(got),
        );
    }
    m.check(
        "gsVitItems".into(),
        &f["gsVitItems"],
        &json!(inventory::GS_VIT_ITEMS),
    );
    m.done("powers");
}
