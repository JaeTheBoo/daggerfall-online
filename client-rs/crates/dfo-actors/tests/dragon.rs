//! Holds `dfo_actors::enemy::dragon` to src/characters/dwarvenDragon.js: replays conformance/actors/dragon.mjs.

mod common;
use common::*;
use dfo_actors::enemy::dragon::*;

#[test]
fn dragon_matches_js() {
    let c = &load("dragon")[0]["r"];
    let r = &c["row"];
    let d = DWARVEN_DRAGON_ROW;
    let i = |v: &Value| v.as_i64().unwrap();
    assert_eq!(i(&c["id"]), DWARVEN_DRAGON_ID);
    assert_eq!(i(&c["archive"]), DWARVEN_DRAGON_ARCHIVE);
    assert_eq!(c["name"], DWARVEN_DRAGON_NAME);
    assert_eq!(
        c["frames"].as_array().unwrap().iter().map(|v| i(v) as u8).collect::<Vec<_>>(),
        DWARVEN_DRAGON_FRAMES.to_vec()
    );
    assert_eq!((i(&r["maleTexture"]), i(&r["femaleTexture"])), (d.texture, d.texture));
    assert_eq!((i(&r["corpseTexture"]["archive"]), i(&r["corpseTexture"]["record"])), d.corpse);
    for (k, v) in [
        ("minMetalToHit", d.min_metal_to_hit),
        ("minDamage", d.min_damage),
        ("maxDamage", d.max_damage),
        ("minHealth", d.min_health),
        ("maxHealth", d.max_health),
        ("level", d.level),
        ("armorValue", d.armor_value),
        ("weight", d.weight),
        ("mapChance", d.map_chance),
        ("soulPts", d.soul_pts),
        ("moveSound", d.move_sound),
        ("barkSound", d.bark_sound),
        ("attackSound", d.attack_sound),
    ] {
        assert_eq!(i(&r[k]), v, "{k}");
    }
    assert_eq!(
        r["primaryAttackAnimFrames"].as_array().unwrap().iter().map(i).collect::<Vec<_>>(),
        d.primary_attack_anim_frames
    );
    assert_eq!(
        (r["behaviour"].as_str(), r["affinity"].as_str(), r["team"].as_str()),
        (Some("General"), Some("Golem"), Some("Magic"))
    );
    assert_eq!(
        (r["hasIdle"].as_bool(), r["canOpenDoors"].as_bool(), r["parrySounds"].as_bool()),
        (Some(true), Some(false), Some(true))
    );
    assert_eq!(r.as_object().unwrap().len(), 23);
}
