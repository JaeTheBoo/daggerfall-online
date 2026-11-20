//! Holds `dfo_rulesd::ai::enhanced_motor` to src/ai/enhancedMotor.js: navWalkable case by case, and
//! conformance/rulesd/ai_enhanced_motor.mjs's scripted runs replayed on the motor level over the bake of the run's own
//! soup (dfo-actors' bake_here / hydrate_here), the motor's and the route's state compared every frame.

pub mod ai_kit;
mod common;

use std::collections::VecDeque;

use common::*;
use dfo_actors::nav::bake::{bake_here, hydrate_here, SoupBake, SoupInput, SOUP_AGENT};
use dfo_actors::nav::mesh::Nav;
use dfo_rulesd::ai::enemy_motor::*;
use dfo_rulesd::ai::enhanced_motor::*;
use dfo_rulesd::ai::tactics_brain::TacticsBrain;
use serde_json::{json, Value};

fn b(v: &Value) -> bool {
    v.as_bool().unwrap_or(false)
}

/// The run's soup, baked as navClient bakes it: the fresh bake (its spans) and, when `hydrated`, the shipped form.
fn bake(soup: &Value, anchor: [f64; 3], hydrated: bool) -> (SoupBake, Option<Nav>) {
    let positions: Vec<f64> = soup["positions"].as_array().unwrap().iter().map(f).collect();
    let indices: Vec<u32> = soup["indices"].as_array().unwrap().iter().map(|v| f(v) as u32).collect();
    let min_y = f(&soup["minY"]);
    let tris = indices.len() / 3;
    let input = SoupInput { positions, indices, min_y, max_y: f64::NAN, tris };
    let (baked, r) = bake_here(&input, anchor, &[], SOUP_AGENT).expect("the soup bakes");
    let hyd = hydrated.then(|| hydrate_here(&baked, r.cols.clone(), min_y).expect("the bake hydrates"));
    (r, hyd)
}

struct Baked {
    fresh: Nav,
    r: SoupBake,
    hyd: Option<Nav>,
}

impl Baked {
    fn new(soup: &Value, anchor: [f64; 3], hydrated: bool) -> Self {
        let (r, hyd) = bake(soup, anchor, hydrated);
        Self { fresh: r.nav().expect("the bake has a mesh"), r, hyd }
    }
    fn view(&self) -> NavRef<'_> {
        match &self.hyd {
            Some(n) => NavRef { nav: n, spans: None },
            None => NavRef { nav: &self.fresh, spans: Some(&self.r.chf.spans) },
        }
    }
}

#[test]
fn nav_walkable_matches_js() {
    let all = cases("ai_enhanced_motor.json");
    let mut baked: Vec<Baked> = Vec::new();
    let mut n = 0;
    for c in &all {
        let (name, a, want) = (c[0].as_str().unwrap(), &c[1], &c[2]);
        match name {
            "soup" => baked.push(Baked::new(want, [0.0; 3], b(&a[0]))),
            "navWalkable" => {
                let bk = &baked[usize::from(b(&a[0]))];
                assert_eq!(nav_walkable(bk.view(), f(&a[1]), f(&a[2])), b(want), "navWalkable {}", ai_kit::show(a));
                n += 1;
            }
            _ => panic!("unknown case {name}"),
        }
    }
    assert!(n >= 600, "{n} cases");
}

fn route(e: &EnhancedEnemyAi) -> Value {
    let r = &e.route;
    json!([
        r.path.as_ref().map(|p| p.iter().map(|w| json!([num(w[0]), num(w[1]), num(w[2])])).collect::<Vec<_>>()),
        r.path_i,
        num(r.repath_t),
        r.path_epoch,
        num(r.stuck_t),
        num(r.last_x),
        num(r.last_z),
        r.was_following,
        r.stats.repaths,
        r.stats.fails,
        r.stats.stuck_fires,
        r.stats.off_mesh,
    ])
}

fn hold(what: &str, got: &Value, want: &Value) {
    if same(got, want) {
        return;
    }
    let diff: Vec<String> = match (got.as_array(), want.as_array()) {
        (Some(g), Some(w)) if g.len() == w.len() => g
            .iter()
            .zip(w)
            .enumerate()
            .filter(|(_, (g, w))| !same(g, w))
            .map(|(i, (g, w))| format!("#{i} js {} rust {}", ai_kit::show(w), ai_kit::show(g)))
            .collect(),
        _ => vec![format!("js {} rust {}", ai_kit::show(want), ai_kit::show(got))],
    };
    panic!("{what}: {}", diff.join("; "));
}

fn replay(spec_case: &Value, frames: &Value) {
    let name = spec_case[0].as_str().unwrap();
    let spec = &spec_case[1];
    let o = ai_kit::v3(&spec["offset"]).unwrap_or([0.0; 3]);
    let sh = |p: &Value| {
        let p = ai_kit::v3(p).unwrap();
        [p[0] + o[0], p[1] + o[1], p[2] + o[2]]
    };
    let level = &cases("ai_enemy_motor_runs0.json")[0][1][0];
    let mut col = ai_kit::build(level, o, None);
    if b(&spec["doorOpen"]) {
        col.remove_bucket("door");
    }
    let feet = sh(&spec["feet"]);
    let baked = Baked::new(&spec["soup"], feet, b(&spec["hydrated"]));
    let mut world = NavWorld::default();
    let mut nav_on = spec["navFrom"].is_null();
    let goal = (!spec["navGoal"].is_null()).then(|| sh(&spec["navGoal"]));
    let goal_fn = move |_: [f64; 3]| goal;
    let mut host = ai_kit::Host { speed: spec.get("liveSpeed").map_or(50.0, f), ..ai_kit::Host::default() };
    let opts = EnemyOpts { height: 1.8, is_hostile: spec.get("hostile").is_none_or(b), ..EnemyOpts::default() };
    let mut e = EnhancedEnemyAi::new(EnemyAi::new(feet, f(&spec["yaw"]), opts), f(&spec["navSeed"]) as u32);
    let mut brain = TacticsBrain::new(false, Box::new(|| panic!("the brain drew Math.random")));
    let mut shared = f64::NAN;
    let mut tallies = 0.0;
    let starve = spec.get("starve").map(|v| f(v) as usize);
    // The events land before the player's walk: where it stood last frame.
    let mut was = sh(&spec["player"]);
    for (fi, fr) in frames.as_array().unwrap().iter().enumerate() {
        let at = |what: &str| format!("{name} frame {fi}: {what}");
        let player = ai_kit::v3(&fr["player"]).unwrap();
        for ev in fr["ev"].as_array().unwrap() {
            match ev["k"].as_str().unwrap() {
                "hostile" => e.ai.make_hostile_to_player(f(&ev["ticks"]), Some(was)),
                "follow" => e.ai.follow = Some(Follow { stop: Some(f(&ev["stop"])), leash: None }),
                "standAt" => e.stand_at(sh(&ev["feet"])),
                "resume" => e.resume_live(),
                "epoch" => world.nav_epoch = world.nav_epoch.map(|n| n + 1),
                "navOn" => nav_on = true,
                "navOff" => nav_on = false,
                k => panic!("unknown event {k}"),
            }
        }
        was = player;
        world.path_budget = if starve.is_some_and(|s| fi % s == 0) { 0 } else { world.budget_per_frame };
        host.leader = e.ai.follow.map(|_| player);
        host.trail = e.ai.follow.map(|_| Vec::new());
        host.rolls = fr["motorRolls"].as_array().unwrap().iter().map(f).collect();
        let mut srolls: VecDeque<f64> = fr["sensesRolls"].as_array().unwrap().iter().map(f).collect();
        let mut sr = || srolls.pop_front().expect("the Rust drew a senses roll the JS did not");
        let mut tally = || tallies += 1.0;
        let mut senses = Senses {
            game_minutes: (fi / 40) as f64,
            player_stealth: 40.0,
            moving_less_than_half_speed: false,
            player_blending: false,
            player_invisible: false,
            player_shade: false,
            shared_stealth: Some(&mut shared),
            tally_stealth: Some(&mut tally),
            rolls: Some(&mut sr),
            inside_dungeon_castle: false,
            player_height: None,
            player_unseen: false,
            targeting: None,
        };
        let mut ncx = NavCx { nav: nav_on.then(|| baked.view()), world: &mut world, goal: Some(&goal_fn) };
        let mut cx = Cx { collider: &col, host: &mut host };
        e.update(&mut cx, &mut brain, &mut ncx, 1.0 / 60.0, player, Some(&mut senses), false, false);
        drop(senses);
        brain.tick(1.0 / 60.0);
        assert!(host.rolls.is_empty(), "{}", at("the JS drew more motor rolls"));
        assert!(srolls.is_empty(), "{}", at("the JS drew more senses rolls"));
        assert_eq!(tallies, f(&fr["tallies"]), "{}", at("stealth tallies"));
        assert_eq!(world.path_budget as f64, f(&fr["budget"]), "{}", at("budget"));
        assert_eq!(world.nav_epoch.map(|n| n as f64), Some(f(&fr["epoch"])), "{}", at("epoch"));
        hold(&at("route"), &route(&e), &fr["r"]);
        hold(&at("motor"), &ai_kit::fields(&e.ai, false), &fr["s"]);
    }
}

#[test]
fn runs_match_js() {
    let mut runs = 0;
    for i in 0..4 {
        for c in &cases(&format!("ai_enhanced_motor_runs{i}.json")) {
            replay(&c[1], &c[2]);
            runs += 1;
        }
    }
    assert!(runs >= 10, "{runs} runs");
}
