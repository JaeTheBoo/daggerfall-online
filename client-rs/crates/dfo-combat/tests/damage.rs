//! The hit and damage rules against the JS: conformance/combat_damage.fixture.mjs drives the real cores
//! (src/combat/formulas.js, src/combat/pcaao.js) and the small laws, and writes what they answered.

use std::fs;
use std::path::PathBuf;

use dfo_combat::damage::pcaao::{self, Modules, PcaaoOpts};
use dfo_combat::damage::pvp::{self, Buff, Declares, PotionClock};
use dfo_combat::damage::rules::{self, Ally, ShareOf};
use dfo_combat::damage::stock::{self, BlowOpts};
use dfo_combat::damage::{dice100, ArmorPiece, Fighter, Hooks, Shield, Stats, Weapon};
use serde_json::Value;

fn load(name: &str) -> Value {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/combat/damage").join(name);
    let s = fs::read_to_string(&p)
        .unwrap_or_else(|e| panic!("{}: {e} (run `node conformance/combat_damage.fixture.mjs`)", p.display()));
    serde_json::from_str(&s).expect("fixture json")
}

/// A number as the fixture wrote it (NaN, the infinities and -0 as strings); a missing one reads as NaN.
fn n(v: &Value) -> f64 {
    opt(v).unwrap_or(f64::NAN)
}
fn opt(v: &Value) -> Option<f64> {
    match v.as_str() {
        Some("NaN") => Some(f64::NAN),
        Some("Infinity") => Some(f64::INFINITY),
        Some("-Infinity") => Some(f64::NEG_INFINITY),
        Some("-0") => Some(-0.0),
        Some(_) => None,
        None => v.as_f64(),
    }
}
fn b(v: &Value) -> bool {
    v.as_bool().expect("bool")
}
fn arr(v: &Value) -> &Vec<Value> {
    v.as_array().expect("array")
}
fn same(what: &str, got: f64, want: f64) {
    let eq = got.to_bits() == want.to_bits() || (got.is_nan() && want.is_nan());
    assert!(eq, "{what}: got {got:?} want {want:?}");
}
fn same_json(what: &str, got: f64, want: &Value) {
    same(what, got, n(want));
}

fn piece(v: &Value) -> Option<ArmorPiece> {
    if v.is_null() {
        return None;
    }
    Some(ArmorPiece { material_id: n(&v["material_id"]), condition_pct: n(&v["condition_pct"]) })
}
fn seven(v: &Value) -> [f64; 7] {
    let a = arr(v);
    std::array::from_fn(|i| n(&a[i]))
}
fn fighter(v: &Value) -> Fighter {
    let s = &v["stats"];
    let skills = arr(&v["skills"]);
    let basics = (!v["basics"].is_null()).then(|| {
        let a = arr(&v["basics"]);
        std::array::from_fn(|i| (n(&a[i][0]), n(&a[i][1])))
    });
    let armor_a = arr(&v["armor"]);
    Fighter {
        is_player: b(&v["is_player"]),
        is_class: v["is_class"].as_bool(),
        level: n(&v["level"]),
        race_id: n(&v["race_id"]),
        stats: Stats {
            strength: n(&s["strength"]),
            intelligence: n(&s["intelligence"]),
            willpower: n(&s["willpower"]),
            agility: n(&s["agility"]),
            endurance: n(&s["endurance"]),
            personality: n(&s["personality"]),
            speed: n(&s["speed"]),
            luck: n(&s["luck"]),
        },
        skills: std::array::from_fn(|i| n(&skills[i])),
        attack_modifier_flags: opt(&v["attack_modifier_flags"]),
        weapon_armor_shields_bitfield: n(&v["weapon_armor_shields_bitfield"]),
        ability_bitfield: n(&v["ability_bitfield"]),
        health: n(&v["health"]),
        max_health: n(&v["max_health"]),
        improved_adrenaline_rush: b(&v["improved_adrenaline_rush"]),
        enchant_to_hit: n(&v["enchant_to_hit"]),
        biography_avoid_hit_mod: n(&v["biography_avoid_hit_mod"]),
        career_index: opt(&v["career_index"]),
        affinity_human: b(&v["affinity_human"]),
        vampire: b(&v["vampire"]),
        armor_values: arr(&v["armor_values"]).iter().map(n).collect(),
        stock_armor_mod: seven(&v["stock_armor_mod"]),
        pcaao_armor_mod: seven(&v["pcaao_armor_mod"]),
        min_metal_to_hit: n(&v["min_metal_to_hit"]),
        in_beast_form: b(&v["in_beast_form"]),
        claw_metal: n(&v["claw_metal"]),
        basics,
        reflexes: opt(&v["reflexes"]),
        armor: std::array::from_fn(|i| piece(&armor_a[i])),
        shield: (!v["shield"].is_null()).then(|| Shield {
            template_index: n(&v["shield"]["template_index"]),
            piece: piece(&v["shield"]["piece"]).unwrap_or_default(),
            covers: arr(&v["shield"]["covers"]).iter().map(n).collect(),
        }),
    }
}
fn weapon(v: &Value) -> Option<Weapon> {
    if v.is_null() {
        return None;
    }
    Some(Weapon {
        template_index: n(&v["template_index"]),
        material: n(&v["material"]),
        flags: n(&v["flags"]),
        min_damage: n(&v["min_damage"]),
        max_damage: n(&v["max_damage"]),
        skill: v["skill"].as_u64().expect("skill") as usize,
        proficiency_flag: n(&v["proficiency_flag"]),
        two_handed: b(&v["two_handed"]),
        is_bow: b(&v["is_bow"]),
        condition_pct: n(&v["condition_pct"]),
        poison_type: n(&v["poison_type"]),
    })
}
fn modules(v: &Value) -> Modules {
    Modules {
        enabled: b(&v["enabled"]),
        equipment_damage_enhanced: b(&v["equipment_damage_enhanced"]),
        fading_enchanted_items: b(&v["fading_enchanted_items"]),
        fixed_strength_damage_modifier: b(&v["fixed_strength_damage_modifier"]),
        armor_hit_formula_redone: b(&v["armor_hit_formula_redone"]),
        critical_strikes_increase_damage: b(&v["critical_strikes_increase_damage"]),
        condition_based_effectiveness: b(&v["condition_based_effectiveness"]),
        soft_material_requirements: b(&v["soft_material_requirements"]),
        role_play_realism_archery: b(&v["role_play_realism_archery"]),
        meaner_monsters: b(&v["meaner_monsters"]),
    }
}

/// A replayed stream; it counts what was drawn and refuses to run past the JS's draws.
struct Replay<'a> {
    vals: &'a [Value],
    at: usize,
}
impl Replay<'_> {
    fn next(&mut self) -> f64 {
        let v = n(self.vals.get(self.at).expect("the Rust drew more rolls than the JS"));
        self.at += 1;
        v
    }
}

fn notes_eq(case: usize, got: dfo_combat::damage::Notes, want: &Value) {
    if want.is_null() {
        return;
    }
    let w = (b(&want["hit"]), b(&want["critical"]), b(&want["backstab"]), b(&want["ineffective"]));
    assert_eq!((got.hit, got.critical, got.backstab, got.ineffective), w, "case {case}: notes");
}

#[test]
fn stock_core_matches_the_js() {
    let cases = load("stock.json");
    for (i, c) in arr(&cases).iter().enumerate() {
        let (a, t, w) = (fighter(&c["attacker"]), fighter(&c["target"]), weapon(&c["weapon"]));
        let o = BlowOpts {
            damage_mod: n(&c["opts"]["damage_mod"]),
            to_hit_mod: n(&c["opts"]["to_hit_mod"]),
            backstab_chance: n(&c["opts"]["backstab_chance"]),
            player_reflexes: opt(&c["opts"]["player_reflexes"]),
        };
        let mut r = Replay { vals: arr(&c["rolls"]), at: 0 };
        let mut d = Replay { vals: arr(&c["df"]), at: 0 };
        let blow = stock::calculate_attack_damage(
            &a,
            &t,
            w.as_ref(),
            &o,
            &mut || r.next(),
            &mut || d.next(),
            &Hooks::IDENTITY,
        );
        same_json(&format!("stock case {i}: damage"), blow.damage, &c["damage"]);
        notes_eq(i, blow.notes, &c["notes"]);
        assert_eq!(blow.poisoned, b(&c["poisoned"]), "stock case {i}: poison");
        assert_eq!(d.at, d.vals.len(), "stock case {i}: DFRandom draws");
    }
}

#[test]
fn overhaul_core_matches_the_js() {
    let cases = load("pcaao.json");
    let mut ran = 0;
    for (i, c) in arr(&cases).iter().enumerate() {
        let (a, t, w) = (fighter(&c["attacker"]), fighter(&c["target"]), weapon(&c["weapon"]));
        let o = PcaaoOpts {
            damage_mod: n(&c["opts"]["damage_mod"]),
            to_hit_mod: n(&c["opts"]["to_hit_mod"]),
            backstab_chance: n(&c["opts"]["backstab_chance"]),
            player_reflexes: opt(&c["opts"]["player_reflexes"]),
        };
        let m = modules(&c["modules"]);
        let mut r = Replay { vals: arr(&c["rolls"]), at: 0 };
        let mut d = Replay { vals: arr(&c["df"]), at: 0 };
        let blow = pcaao::pcaao_attack_damage(
            &a,
            &t,
            w.as_ref(),
            &o,
            &m,
            &mut || r.next(),
            &mut || d.next(),
            &Hooks::IDENTITY,
            None,
            None,
        );
        if b(&c["special"]) {
            assert!(blow.is_none(), "case {i}: a special-weapon monster is not ported");
            continue;
        }
        let blow = blow.expect("a blow");
        same_json(&format!("pcaao case {i}: damage"), blow.damage, &c["damage"]);
        notes_eq(i, blow.notes, &c["notes"]);
        assert_eq!(blow.poisoned, b(&c["poisoned"]), "pcaao case {i}: poison");
        ran += 1;
    }
    assert!(ran > 250, "most overhaul cases ran: {ran}");
}

#[test]
fn overhaul_ladder_matches_the_js() {
    for c in arr(&load("ladder.json")) {
        let mask = c["mask"].as_u64().expect("mask");
        let on = |i: u32| mask & (1 << i) != 0;
        let s = pcaao::Switches {
            enabled: on(0),
            equipment_damage_enhanced: on(1),
            fading_enchanted_items: on(2),
            fixed_strength_damage_modifier: on(3),
            armor_hit_formula_redone: on(4),
            critical_strikes_increase_damage: on(5),
            condition_based_effectiveness: on(6),
            soft_material_requirements: on(7),
            rr_advanced_archery: false,
            meaner_monsters: false,
        };
        assert_eq!(pcaao::pcaao_modules(&s), modules(&c["modules"]), "mask {mask}");
    }
}

#[test]
fn small_laws_match_the_js() {
    let s = load("scalar.json");
    let nums: Vec<f64> = arr(&s["nums"]).iter().map(n).collect();
    let one = |name: &str, f: &dyn Fn(f64) -> f64| {
        for (x, want) in nums.iter().zip(arr(&s[name])) {
            same_json(&format!("{name}({x})"), f(*x), want);
        }
    };
    one("damageModifier", &stock::damage_modifier);
    one("maxEncumbrance", &stock::max_encumbrance);
    one("spellPointsFor", &|x| stock::spell_points_for(x, 1.75));
    one("magicResist", &stock::magic_resist);
    one("toHitModifier", &stock::to_hit_modifier);
    one("hitPointsModifier", &stock::hit_points_modifier);
    one("healingRateModifier", &stock::healing_rate_modifier);
    one("h2hMin", &stock::hand_to_hand_min_damage);
    one("h2hMax", &stock::hand_to_hand_max_damage);
    one("pcaaoDamageModifier", &pcaao::pcaao_damage_modifier);
    for (x, want) in arr(&s["unity"]).iter().zip(arr(&s["unityRound"])) {
        same_json("unityRound", pcaao::unity_round(n(x)), want);
    }
    for ((r, a), bb) in arr(&s["rolls"]).iter().zip(arr(&s["struck"])).zip(arr(&s["pcaaoStruck"])) {
        same_json("struck", stock::calculate_struck_body_part(n(r)), a);
        same_json("pcaaoStruck", pcaao::pcaao_struck_body_part(n(r)), bb);
    }
    for d in arr(&s["dice"]) {
        assert_eq!(dice100(n(&d[0]), n(&d[1])), b(&d[2]), "dice {d}");
    }
    for (f, row) in arr(&s["career"]).iter().enumerate() {
        for (g, want) in [-1.0, 0.0, 1.0, 2.0, 3.0, 4.0].iter().zip(arr(row)) {
            same_json("careerAttackModifier", stock::career_attack_modifier(f as f64, *g), want);
        }
    }
    for (c, want) in arr(&s["groups"]).iter().enumerate() {
        same_json("enemyEntityGroup", rules::enemy_entity_group(c as f64), want);
    }
    for (c, want) in arr(&s["language"]).iter().enumerate() {
        same_json("language class", rules::enemy_language_skill(true, c as f64), &want[0]);
        same_json("language monster", rules::enemy_language_skill(false, c as f64), &want[1]);
    }
    for p in arr(&s["pacify"]) {
        let got = rules::calculate_enemy_pacification(
            n(&p["lang"]),
            n(&p["sv"]),
            n(&p["pers"]),
            b(&p["sheathed"]),
            n(&p["roll"]),
            n(&p["bonus"]),
        );
        assert_eq!(got, b(&p["out"]), "pacify {p}");
    }
    for m in arr(&s["melee"]) {
        assert_eq!(rules::melee_hit_connects(n(&m[0]), b(&m[1]), b(&m[2])), b(&m[3]), "melee {m}");
    }
    for w in arr(&s["weightUnits"]) {
        same_json("weight", rules::enemy_weight_classic_units(b(&w[0]), b(&w[1]), n(&w[2]), 0.0), &w[3]);
    }
    for w in arr(&s["shoplift"]) {
        same_json("shoplift", rules::calculate_shoplifting_chance(n(&w[0]), n(&w[1]), n(&w[2])), &w[3]);
    }
    for w in arr(&s["pickpocket"]) {
        same_json("pickpocket", rules::calculate_pickpocketing_chance(n(&w[0]), n(&w[1]), opt(&w[2])), &w[3]);
    }
    for k in arr(&s["knockApplies"]) {
        assert_eq!(rules::weapon_knockback_applies(n(&k[0]), b(&k[1]), n(&k[2])), b(&k[3]), "knock {k}");
        assert_eq!(rules::enemy_knockback_applies(n(&k[0]), b(&k[1]), n(&k[2])), b(&k[4]), "enemy knock {k}");
    }
    for k in arr(&s["knockSpeed"]) {
        same_json("knockSpeed", rules::weapon_knockback_speed(n(&k[0]), n(&k[1])), &k[2]);
    }
    for c in arr(&s["condition"]) {
        let got = pcaao::pcaao_alter_damage_based_on_wep_condition(n(&c[0]), b(&c[1]), n(&c[2]), b(&c[3]));
        same_json(&format!("condition {c}"), got, &c[4]);
    }
    for c in arr(&s["armorReduc"]) {
        let p = ArmorPiece { material_id: 1.0, condition_pct: n(&c[0]) };
        same_json("armorReduc", pcaao::pcaao_alter_armor_reduc_based_on_item_condition(Some(&p), b(&c[1])), &c[2]);
    }
    for f in arr(&s["friendly"]) {
        let ally = |v: &Value| Ally {
            on_deck: b(&v["on_deck"]),
            shipmate: b(&v["shipmate"]),
            refugee: b(&v["refugee"]),
            defender: b(&v["defender"]),
            dead: b(&v["dead"]),
            player_ally: b(&v["player_ally"]),
            bout: (!v["bout"].is_null()).then(|| (v["bout"][0].as_str().expect("id").to_string(), n(&v["bout"][1]))),
        };
        let (a, bb) = (ally(&f["a"]), ally(&f["b"]));
        let o = arr(&f["out"]);
        assert_eq!(rules::is_shipmate(&a), b(&o[0]), "{f}");
        assert_eq!(rules::is_refugee(&a), b(&o[1]), "{f}");
        assert_eq!(rules::spared_by_swing(&a), b(&o[2]), "{f}");
        assert_eq!(rules::spared_by_player(&a), b(&o[3]), "{f}");
        assert_eq!(rules::bout_teammates(&a, &bb, b(&f["same"])), b(&o[4]), "{f}");
    }
    for h in arr(&s["share"]) {
        let own = ShareOf::Own { health: opt(&h[0]).filter(|v| v.is_finite()), max_health: opt(&h[1]) };
        same_json("healthShare", rules::health_share(own).expect("own share"), &h[2]);
        match rules::word_share(n(&h[0]), n(&h[1])) {
            Some(v) => same_json("wordShare", v, &h[3]),
            None => assert!(h[3].is_null(), "wordShare {h}"),
        }
    }
    for h in arr(&s["relayShare"]) {
        match rules::health_share(ShareOf::Relay(opt(&h[0]))) {
            Some(v) => same_json("relayShare", v, &h[1]),
            None => assert!(h[1].is_null(), "relayShare {h}"),
        }
    }
    for fs in arr(&s["foeScaled"]) {
        same_json("foeScaled", stock::foe_damage_scaled(b(&fs[0]), opt(&fs[1]), n(&fs[2])), &fs[3]);
    }
    for x in arr(&s["natural"]) {
        let t = Fighter {
            stats: Stats { endurance: n(&x[0]), strength: n(&x[1]), willpower: n(&x[2]), ..Stats::default() },
            ..Fighter::default()
        };
        same_json("natural", pcaao::pcaao_natural_damage_resistance(&t), &x[3]);
    }
    for x in arr(&s["monsterHide"]) {
        let t = Fighter { career_index: opt(&x[0]), ..Fighter::default() };
        let got = pcaao::pcaao_percentage_reduction_for_monsters(&t, n(&x[1]), b(&x[2]), n(&x[3]));
        same_json(&format!("monsterHide {x}"), got, &x[4]);
    }
    let rows = &s["rows"];
    for (name, table) in [
        ("UNARMED_ROWS", &pcaao::UNARMED_ROWS),
        ("BLUNT_ROWS", &pcaao::BLUNT_ROWS),
        ("EDGED_ROWS", &pcaao::EDGED_ROWS),
        ("SHIELD_UNARMED_ROWS", &pcaao::SHIELD_UNARMED_ROWS),
        ("SHIELD_BLUNT_ROWS", &pcaao::SHIELD_BLUNT_ROWS),
        ("SHIELD_EDGED_ROWS", &pcaao::SHIELD_EDGED_ROWS),
        ("AVERAGE_SHIELD_ROWS", &pcaao::AVERAGE_SHIELD_ROWS),
        ("AVERAGE_ARMOR_ROWS", &pcaao::AVERAGE_ARMOR_ROWS),
    ] {
        for (i, row) in arr(&rows[name]).iter().enumerate() {
            same_json(name, table[i][0], &row[0]);
            same_json(name, table[i][1], &row[1]);
        }
    }
    same_json("CLAW_METAL_MAX", rules::CLAW_METAL_MAX, &s["clawMetalMax"]);
}

#[test]
fn pvp_laws_match_the_js() {
    let p = load("pvp.json");
    for x in arr(&p["arrowScale"]) {
        same_json("arrowScale", pvp::pvp_arrow_scale(n(&x[0])), &x[1]);
        same_json("spellScale", pvp::pvp_spell_scale(n(&x[0])), &x[2]);
    }
    for x in arr(&p["spellCrit"]) {
        let (chance, mult) = pvp::pvp_spell_crit(n(&x["crit"]), n(&x["luck"]));
        same_json("crit chance", chance, &x["chance"]);
        same_json("crit mult", mult, &x["mult"]);
        same_json("cast hold", pvp::pvp_cast_hold(n(&x["destruction"])), &x["hold"]);
        let roll = n(&x["roll"]);
        same_json(
            "crit harm",
            pvp::pvp_crit_harm(n(&x["harm"]), n(&x["crit"]), n(&x["luck"]), &mut || roll),
            &x["harmed"],
        );
    }
    let bf = &p["buffs"];
    let mut fx: Vec<Buff> = arr(&bf["before"])
        .iter()
        .map(|a| Buff {
            kind: a["kind"].as_str().expect("kind").to_string(),
            ended: b(&a["ended"]),
            held_item: b(&a["held_item"]),
            rounds_remaining: n(&a["rounds_remaining"]),
        })
        .collect();
    assert_eq!(pvp::cap_pvp_buffs(&mut fx, pvp::PVP_BUFF_ROUNDS) as u64, bf["cut"].as_u64().expect("cut"));
    for (a, want) in fx.iter().zip(arr(&bf["after"])) {
        same_json("buff rounds", a.rounds_remaining, want);
    }
    let sg = &p["siege"];
    for x in arr(&sg["clamp"]) {
        same_json(&format!("siegeCastClamp {x}"), pvp::siege_cast_clamp(n(&x[0])), &x[1]);
    }
    for x in arr(&sg["kinds"]) {
        same_json("siegeBlowKind", pvp::siege_blow_kind(x[0].as_str().expect("by")), &x[1]);
    }
    for x in arr(&sg["barred"]) {
        let types: Vec<f64> = arr(&x[0]).iter().map(n).collect();
        assert_eq!(pvp::siege_spell_barred(&types), b(&x[1]), "barred {x}");
    }
    for x in arr(&sg["element"]) {
        same_json("pvpSpellElement", pvp::pvp_spell_element(opt(&x[0])), &x[1]);
    }
    for x in arr(&sg["first"]) {
        let first = opt(&x[0]).map(|t| (t, opt(&x[1])));
        assert_eq!(pvp::pvp_first_effect(first, opt(&x[2]), b(&x[3])).map(|i| i as f64), opt(&x[4]), "first {x}");
    }
    let du = &p["duel"];
    for x in arr(&du["swings"]) {
        assert_eq!(pvp::duel_swing_of(x[0].as_str().expect("s")), x[1].as_str(), "swing {x}");
    }
    for x in arr(&du["condition"]) {
        same_json("duel condition", pvp::duel_condition(n(&x[0]), n(&x[1])), &x[2]);
    }
    for x in arr(&du["plausible"]) {
        let pt = |v: &Value| [n(&v[0]), n(&v[1]), n(&v[2])];
        let mine: Vec<[f64; 3]> = arr(&x["mine"]).iter().map(pt).collect();
        let got = pvp::duel_blow_plausible(b(&x["melee"]), pt(&x["p"]), &mine, pt(&x["seen"]), n(&x["ring"]));
        assert_eq!(got, b(&x["out"]), "plausible {x}");
    }
    for x in arr(&du["wear"]) {
        let got = pvp::duel_wear_damage(n(&x["dmg"]), n(&x["top"]), n(&x["str"]), n(&x["material"]));
        same_json(&format!("wear {x}"), got, &x["out"]);
    }
    for x in arr(&p["guard"]) {
        let armor_a = arr(&x["armor"]);
        let armor: [Option<ArmorPiece>; 7] = std::array::from_fn(|i| piece(&armor_a[i]));
        let got = pvp::pvp_armor_kept(&armor, n(&x["nat"]), &modules(&x["modules"]));
        for (g, w) in got.iter().zip(arr(&x["out"])) {
            same_json("armor kept", *g, w);
        }
    }
    for x in arr(&p["shieldShare"]) {
        let pools: Vec<f64> = arr(&x["pools"]).iter().map(n).collect();
        same_json("shield share", pvp::pvp_shield_share(b(&x["shielded"]), &pools, n(&x["max_health"])), &x["out"]);
    }
    for x in arr(&p["dodge"]) {
        same_json(&format!("dodge {x}"), pvp::pvp_dodging(n(&x[2])), &x[1]);
    }
    for x in arr(&p["armourCast"]) {
        let mats: Vec<Option<f64>> = arr(&x["mats"]).iter().map(opt).collect();
        let (cost, slow) = pvp::pvp_armour_cast(&mats);
        same_json("armour cost", cost, &x["out"]["cost"]);
        same_json("armour slow", slow, &x["out"]["slow"]);
    }
}

/// The declaration queue and the potion clock: state rules held to their JS bodies by hand (no randomness, no reader).
#[test]
fn declares_and_potion_clock() {
    let mut d = Declares::default();
    for _ in 0..40 {
        d.potion("health");
    }
    d.potion("magicka");
    d.kit_self(Some(2), false);
    d.kit_self(Some(0), true);
    assert_eq!(d.pending().len(), pvp::DECLARES_PER_REPORT);
    d.sent(30);
    assert_eq!(d.pending(), &[pvp::DECLARE_MP_POTION, pvp::DECLARE_KIT + 2]);
    for _ in 0..3 {
        d.cast();
    }
    assert_eq!(d.cast_no(), 3);
    let mut c = PotionClock::default();
    assert_eq!(c.refusal(true, &[0], 0.0), None);
    c.drunk(true, &[0, 2], 1000.0);
    assert_eq!(c.refusal(true, &[0], 5000.0), Some((0, 11.0)));
    assert_eq!(c.refusal(false, &[0], 5000.0), None);
    assert_eq!(c.waits(true, 15_999.0), vec![(0, 1.0), (2, 1.0)]);
    assert!(c.waits(true, 16_000.0).is_empty());
}
