//! The sunken loot's and the deep's foes' spawn rules against the JS: conformance/fixtures/wrules/underwater.json.

mod common;

use common::{check, f, num};
use dfo_worldrules::fish::{Column, WaterColumns};
use dfo_worldrules::underwater::enemies as e;
use dfo_worldrules::underwater::loot as l;
use serde_json::{json, Value};

/// The roll stream a case recorded, replayed in order.
fn rolls(v: &Value) -> impl FnMut() -> f64 {
    let list: Vec<f64> = v.as_array().unwrap().iter().map(f).collect();
    let mut i = 0;
    move || {
        let x = *list.get(i).expect("the Rust drew more rolls than the JS");
        i += 1;
        x
    }
}

fn v3(v: &Value) -> [f64; 3] {
    let a = v.as_array().unwrap();
    [f(&a[0]), f(&a[1]), f(&a[2])]
}

fn opt_v3(v: &Value) -> Option<[f64; 3]> {
    (!v.is_null()).then(|| v3(v))
}

fn v3s(v: &Value) -> Vec<[f64; 3]> {
    v.as_array().unwrap().iter().map(v3).collect()
}

fn nums(p: &[f64]) -> Value {
    Value::Array(p.iter().map(|x| num(*x)).collect())
}

fn opt_num(x: Option<f64>) -> Value {
    x.map_or(Value::Null, num)
}

/// The fixture's water: a pure function of the point, the same as the JS's.
pub struct Sea;
impl WaterColumns for Sea {
    fn column(&self, x: f64, z: f64) -> Option<Column> {
        let d = ((x.floor().abs() * 7.0 + z.floor().abs() * 13.0) % 120.0) - 10.0;
        if d < 0.0 {
            None
        } else {
            Some(Column { ocean_y: 5.0, seafloor_y: 5.0 - d, depth: d })
        }
    }
    fn rendered_seafloor_y(&self, c: &Column, x: f64, _z: f64) -> f64 {
        c.seafloor_y + ((x * 3.0).floor().abs() % 3.0) * 0.25
    }
}

#[test]
fn underwater_matches_js() {
    check("underwater.json", 1500, |name, a| match name {
        "worldCellKey" => json!(l::world_cell_key(f(&a[0]), f(&a[1]), f(&a[2]))),
        "depthSpawnMultiplier" => {
            num(l::depth_spawn_multiplier(a[0].as_f64().or_else(|| (!a[0].is_null()).then(|| f(&a[0]))), f(&a[1])))
        }
        "shouldSpawnTreasureCluster" => {
            let s = &a[1];
            let c = l::ClusterRoll {
                rate: f(&s["rate"]),
                live_clusters: f(&s["liveClusters"]),
                max_live_clusters: f(&s["maxLiveClusters"]),
                cove: s["cove"].as_bool().unwrap(),
                shore: f(&s["shore"]),
                depth_multiplier: f(&s["depthMultiplier"]),
            };
            json!(l::should_spawn_treasure_cluster(&c, &mut rolls(&a[0])))
        }
        "rollStrayLootCount" => {
            let s = &a[1];
            let c = l::StrayRoll {
                cluster_spawned: s["clusterSpawned"].as_bool().unwrap(),
                cove: s["cove"].as_bool().unwrap(),
                rate: f(&s["rate"]),
                shore: f(&s["shore"]),
                depth_multiplier: f(&s["depthMultiplier"]),
            };
            num(l::roll_stray_loot_count(&c, &mut rolls(&a[0])))
        }
        "pickSpawnAngle" => num(l::pick_spawn_angle(opt_v3(&a[1]), opt_v3(&a[2]), &mut rolls(&a[0]))),
        "tryPickFogAheadPoint" => {
            let p = l::try_pick_fog_ahead_point(v3(&a[1]), f(&a[2]), opt_v3(&a[3]), f(&a[4]), &mut rolls(&a[0]));
            p.map_or(Value::Null, |p| nums(&p))
        }
        "resolveSeafloorAt" => {
            let c = (!a[0].is_null()).then(|| l::SeafloorColumn {
                depth: f(&a[0]["depth"]),
                ocean_y: f(&a[0]["oceanY"]),
                rendered_seafloor_y: f(&a[0]["renderedSeafloorY"]),
                has_entry: a[0]["entry"].as_bool().unwrap(),
            });
            opt_num(l::resolve_seafloor_at(c.as_ref()))
        }
        "isDeepEnoughForWreck" => json!(l::is_deep_enough_for_wreck((!a[0].is_null()).then(|| f(&a[0])), f(&a[1]))),
        "isFarEnoughFromClusterLoot" => json!(l::is_far_enough_from_cluster_loot(v3(&a[0]), &v3s(&a[1]))),
        "pickClusterLootSpot" => {
            l::pick_cluster_loot_spot(v3(&a[1]), &v3s(&a[2]), &mut rolls(&a[0])).map_or(Value::Null, |p| nums(&p))
        }
        "pickClusterDebrisPoint" => nums(&l::pick_cluster_debris_point(v3(&a[1]), &mut rolls(&a[0]))),
        "pickLooseDebrisPoint" => nums(&l::pick_loose_debris_point(v3(&a[1]), &mut rolls(&a[0]))),
        "clusterDebrisCount" => num(l::cluster_debris_count(a[0].as_bool().unwrap())),
        "rollClusterTreasureCount" => num(l::roll_cluster_treasure_count(a[1].as_bool().unwrap(), &mut rolls(&a[0]))),
        "rollClusterItemCount" => num(l::roll_cluster_item_count(a[1].as_bool().unwrap(), &mut rolls(&a[0]))),
        "rollLooseDebrisCount" => num(l::roll_loose_debris_count(a[1].as_bool().unwrap(), &mut rolls(&a[0]))),
        "pickTreasurePileRecord" => opt_num(l::pick_treasure_pile_record(&mut rolls(&a[0]))),
        "pickRubbleRecord" => json!(l::pick_rubble_record(&mut rolls(&a[0])).map_or(-1, |i| i as i64)),
        "pickRubbleRecordExcept" => {
            let used: Option<Vec<usize>> =
                a[1].as_array().map(|u| u.iter().map(|i| i.as_u64().unwrap() as usize).collect());
            json!(l::pick_rubble_record_except(used.as_deref(), &mut rolls(&a[0])).map_or(-1, |i| i as i64))
        }
        "pickRandomItemKind" => json!(l::pick_random_item_kind(f(&a[0]))),
        "pruneLiveClusters" => {
            let mut c = v3s(&a[0]);
            l::prune_live_clusters(&mut c, v3(&a[1]));
            Value::Array(c.iter().map(|p| nums(p)).collect())
        }
        "centroidLocal" => nums(&l::centroid_local(&v3s(&a[0]))),
        "lootConsts" => json!([
            num(l::max_cluster_chance()),
            num(l::treasure_cove_loose_loot_debris_chance()),
            num(l::forward_bias_chance()),
            num(l::loot_floor_lift()),
            num(l::loot_viewport_margin()),
            nums(&l::RUBBLE_ARCHIVES),
            nums(&l::TREASURE_PILE_RECORDS),
            l::RUBBLE_RECORDS.iter().map(|r| json!([r.0, r.1])).collect::<Vec<_>>()
        ]),
        "enemyRoster" => nums(&e::enemy_roster()),
        "depthAquaticTable" => Value::Array(
            e::depth_aquatic_table()
                .iter()
                .map(|r| nums(&[r.kind, r.weight, r.min_depth_fraction, r.max_depth_fraction]))
                .collect(),
        ),
        "depthBandWeight" => {
            num(e::depth_band_weight(&e::depth_aquatic_table()[a[0].as_u64().unwrap() as usize], f(&a[1])))
        }
        "pickAquaticForDepth" => num(e::pick_aquatic_for_depth(f(&a[1]), &mut rolls(&a[0]))),
        "pickEnemyForDepth" => opt_num(e::pick_enemy_for_depth(f(&a[1]), &mut rolls(&a[0]))),
        "pickTreasureGuardType" => {
            opt_num(e::pick_treasure_guard_type(a[1].as_bool().unwrap(), a[2].as_bool().unwrap(), &mut rolls(&a[0])))
        }
        "mustSpawnOnFloor" => json!(e::must_spawn_on_floor(f(&a[0]))),
        "resolveSpawnColumn" => match e::resolve_spawn_column(&Sea, f(&a[0]), f(&a[1]), f(&a[2])) {
            None => Value::Null,
            Some(r) => json!({
                "floorY": num(r.floor_y),
                "surfaceY": num(r.surface_y),
                "depth": num(r.column.depth),
                "depthFraction": num(r.depth_fraction)
            }),
        },
        "pickEnemyPosition" => {
            nums(&e::pick_enemy_position(f(&a[1]), f(&a[2]), f(&a[3]), f(&a[4]), f(&a[5]), f(&a[6]), &mut rolls(&a[0])))
        }
        "alignFloorEnemyY" => num(e::align_floor_enemy_y(f(&a[0]), f(&a[1]))),
        "scaledEnemyAttemptsPerPixel" => num(e::scaled_enemy_attempts_per_pixel(f(&a[0]))),
        "rollTreasureGuardCount" => num(e::roll_treasure_guard_count(f(&a[1]), &mut rolls(&a[0]))),
        "rollCount" => num(e::roll_count(f(&a[1]), &mut rolls(&a[0]))),
        "pickRingDistance" => num(e::pick_ring_distance(f(&a[1]), f(&a[2]), &mut rolls(&a[0]))),
        "isBehindPlayerHeading" => json!(e::is_behind_player_heading(v3(&a[0]), v3(&a[1]), v3(&a[2]))),
        "isOutsideImmediateView" => {
            let player = v3(&a[1]);
            let vp = move |q: [f64; 3]| {
                [(q[0] - player[0]) / 100.0 + 0.5, (q[1] - player[1]) / 100.0 + 0.5, q[2] - player[2]]
            };
            let view =
                (!a[4].is_null()).then(|| e::View { forward: v3(&a[4]), viewport: &vp, reveal_distance: f(&a[5]) });
            json!(e::is_outside_immediate_view(v3(&a[0]), player, f(&a[2]), f(&a[3]), view.as_ref()))
        }
        "spawnRevealDistance" => num(e::spawn_reveal_distance(f(&a[0]), v3(&a[1]))),
        _ => panic!("unknown case {name}"),
    });
}
