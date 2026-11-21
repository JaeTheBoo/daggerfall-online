//! src/scenes/auraHost.js's gather: the cosmetics worn on a body, mine and every drawn peer's. Each frame the wearers
//! are gathered (their feet, facing, a rider's fold, how far each aura has kindled), the gone are forgotten after
//! AURA_FORGET_S, and the drawn ones are picked by dfo-hosts' laws (nearest first, in range, at most the cap). What a
//! body wears is the account service's word and the relay's; nothing is decided here.
//!
//! The looks' passes are dfo-render's: the aura ring draws [`AuraHost::drawn`], the armory pass [`AuraHost::armory`]
//! (the picked [`AuraHost::kits`], each with its facing, kindling and walk).

use std::collections::HashMap;

use dfo_hosts::auras::{
    armory_others_shown, armory_wearers, aura_seed_of, aura_wearers, kindle, ArmoryOthers, AuraWearer, KitWearer,
    AURA_FORGET_S,
};
use dfo_intent::Intent;
use dfo_render::armory_pass::{
    armory_kit_pieces, armory_motion_step, ArmoryMotion, ArmoryWearer, ARMLET_PLAIN, ARMORY_PIECES,
};
use dfo_render::armory_pose::{pose_at_rest, pose_from_figure, Figure};
use dfo_society::guild_arms::{heraldry_of, ArmsBook, AskPlan};
use dfo_ui_marks::heraldry::colour_of;

use crate::hosts::combat::ask;

/// My own wearer's id (src/player/eyeOfTheBeholder/eotbHolster.js SELF_OWNER) and seed.
pub const SELF_ID: &str = "self";
const SELF_SEED: f64 = 0.37;

/// A peer as the gather reads it: the relay's pose and the worn word the relay vouched for.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AuraPeer {
    pub id: String,
    /// Feet in the scene, already lifted to a dragon's seat where one rides.
    pub feet: [f64; 3],
    pub yaw: f64,
    pub aura: Option<String>,
    pub kit: Option<String>,
    /// On a horse, a cart or a dragon, or on a wagon's bench (dfo-hosts `peer_mounted`).
    pub mounted: bool,
    /// Concealed: their fire is concealed with them.
    pub veiled: bool,
    /// Their token's guild tag (`online.guildTagOf`): an Insignia Armlet bears that guild's arms.
    pub guild: Option<String>,
}

/// What the gather reads each frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AuraFeed {
    /// The online session stands; a travel view or a Spire's quiet trial draws none.
    pub online: bool,
    pub travel: bool,
    pub quiet: bool,
    /// The player has spawned; my own feet (lifted on my dragon), facing and fold.
    pub spawned: bool,
    pub feet: [f64; 3],
    pub yaw: f64,
    pub mounted: bool,
    /// The service's last word on my own aura and kit.
    pub own_aura: Option<String>,
    pub own_kit: Option<String>,
    /// The "Others' armory" choice.
    pub others: Option<ArmoryOthers>,
    pub peers: Vec<AuraPeer>,
    /// My own guild's heraldry as the guild window last read it (`ownGuildArms`).
    pub own_arms: Option<serde_json::Value>,
}

/// A drawn aura: its wearer, seed and kindling (0..1).
#[derive(Clone, Debug, PartialEq)]
pub struct Worn {
    pub wearer: AuraWearer,
    pub seed: f64,
    pub kindle: f64,
}

#[derive(Default)]
pub struct AuraHost {
    /// The aura and the kit the last minted token said (None: no token said one yet).
    heard: Option<(Option<String>, Option<String>)>,
    /// Mine: the aura and kit worn and since when.
    own: Option<(String, f64)>,
    own_kit: Option<(String, f64)>,
    /// Each peer's aura and kit, since when, and when last seen.
    pool: HashMap<String, (String, f64, f64)>,
    kit_pool: HashMap<String, (String, f64, f64)>,
    /// This frame's auras to draw, nearest first, and the kits.
    pub drawn: Vec<Worn>,
    pub kits: Vec<KitWearer>,
    /// The picked kits as the armory pass takes them, and each wearer's own between frames (its walk's embers).
    pub armory: Vec<ArmoryWearer>,
    worn: HashMap<String, (ArmoryWearer, ArmoryMotion)>,
    /// Other guilds' arms (guildArmsBook.js), and when its gap's timer runs out (ms).
    book: ArmsBook,
    book_timer: Option<f64>,
    /// Each peer's figure as its sprite is drawn (peerRiders.js `figureOf`), filled by the client each frame.
    pub figures: HashMap<String, Figure>,
}

/// armoryPass.js `armletColours`: the armlet's field and ink (the charge's colour, else the border's) off a guild's
/// heraldry; the plain greys where it has none.
pub fn armlet_colours(heraldry: Option<&serde_json::Value>) -> [[f32; 3]; 2] {
    let h = heraldry_of(heraldry);
    let rgb = |key: Option<&str>, dflt: [f32; 3]| {
        key.and_then(colour_of).map_or(dflt, |c| [c[0] as f32, c[1] as f32, c[2] as f32])
    };
    let key = |k: &str| h.as_ref().and_then(|h| h.get(k)).and_then(serde_json::Value::as_str);
    [rgb(key("field"), ARMLET_PLAIN[0]), rgb(key("charge").or(key("border")), ARMLET_PLAIN[1])]
}

/// The kit's arms piece is the Insignia Armlet (auraHost.js `armletArmsOf`).
fn insignia(kit: &str) -> bool {
    armory_kit_pieces(kit)[2].is_some_and(|i| ARMORY_PIECES[i].0 == "insigniaarmlet")
}

/// What the book wants done: an ask of the service, or the gap's timer set.
fn plan(p: AskPlan, now_ms: f64, timer: &mut Option<f64>, intents: &mut Vec<Intent>) {
    match p {
        AskPlan::Ask(tags) => intents.push(ask("guildarms", "ask", vec![serde_json::json!(tags).to_string()])),
        AskPlan::Timer(ms) => *timer = Some(now_ms + ms),
        AskPlan::Nothing => {}
    }
}

impl AuraHost {
    /// `issued`: a token minted, with the aura and kit it said; a word the token leaves out keeps the last one heard.
    pub fn issued(&mut self, who: &serde_json::Value) {
        let (mut aura, mut kit) = self.heard.clone().unwrap_or_default();
        let word = |v: &serde_json::Value| v.as_str().map(str::to_string);
        if let Some(a) = who.get("aura") {
            aura = word(a);
        }
        if let Some(k) = who.get("armory") {
            kit = word(k);
        }
        self.heard = Some((aura, kit));
    }

    /// The service's answer to the book's ask (`accountGuilds.arms`, its body's `tags`) at `now` s.
    pub fn arms_answered(&mut self, body: &serde_json::Value, answer: &serde_json::Value, now: f64) -> Vec<Intent> {
        let tags: Vec<String> = body
            .get("tags")
            .and_then(serde_json::Value::as_array)
            .map(|t| t.iter().filter_map(|t| t.as_str().map(str::to_owned)).collect())
            .unwrap_or_default();
        let ok = answer.get("ok").is_some();
        let p = self.book.answered(&tags, ok.then_some(answer), now * 1000.0);
        let mut out = Vec::new();
        plan(p, now * 1000.0, &mut self.book_timer, &mut out);
        out
    }

    /// `frame` and the draw's picks at `now` s from `eye`. A wear the room's token did not say is said again
    /// (`rehello`), so the room sees it now.
    pub fn step(&mut self, now: f64, feed: &AuraFeed, eye: [f64; 3], intents: &mut Vec<Intent>) {
        self.drawn.clear();
        self.kits.clear();
        self.armory.clear();
        if !feed.online || feed.travel || feed.quiet {
            return;
        }
        let now_ms = now * 1000.0;
        self.book.door = true;
        if self.book_timer.is_some_and(|due| now_ms >= due) {
            self.book_timer = None;
            plan(self.book.timer_fired(now_ms), now_ms, &mut self.book_timer, intents);
        }
        let mine = (feed.own_aura.clone(), feed.own_kit.clone());
        if self.heard.as_ref().is_some_and(|h| *h != mine) {
            intents.push(ask("online", "rehello", vec![]));
            self.heard = Some(mine);
        }
        let mut auras = Vec::new();
        let mut kindles = Vec::new();
        let mut seeds = Vec::new();
        let mut kits = Vec::new();
        // each kit's facing, fold, kindling and seed, beside `kits`
        let mut kit_looks = Vec::new();
        // each kit's guild heraldry, beside `kits`
        let mut arms: Vec<Option<serde_json::Value>> = Vec::new();
        let wearer = |id: &str, at, yaw, mounted, aura: &str| AuraWearer {
            id: id.into(),
            at,
            yaw,
            mounted,
            aura: aura.into(),
            across: 0.0,
        };
        self.own = feed.own_aura.as_ref().filter(|_| feed.spawned).map(|a| match self.own.take() {
            Some((w, since)) if w == *a => (w, since),
            _ => (a.clone(), now),
        });
        if let Some((a, since)) = &self.own {
            auras.push(wearer(SELF_ID, feed.feet, feed.yaw, feed.mounted, a));
            kindles.push(kindle(now, *since));
            seeds.push(SELF_SEED);
        }
        self.own_kit = feed.own_kit.as_ref().filter(|_| feed.spawned).map(|k| match self.own_kit.take() {
            Some((w, since)) if w == *k => (w, since),
            _ => (k.clone(), now),
        });
        if let Some((k, since)) = &self.own_kit {
            kits.push(KitWearer { id: SELF_ID.into(), at: feed.feet, kit: k.clone(), posed: true });
            kit_looks.push((feed.yaw, feed.mounted, kindle(now, *since), SELF_SEED));
            arms.push(feed.own_arms.clone());
        }
        let others = feed.others.unwrap_or(ArmoryOthers::All);
        for p in feed.peers.iter().filter(|p| !p.veiled) {
            if p.aura.is_none() {
                self.pool.remove(&p.id);
            }
            if p.kit.is_none() {
                self.kit_pool.remove(&p.id);
            }
            if let Some(a) = &p.aura {
                let e = self.pool.entry(p.id.clone()).or_insert_with(|| (a.clone(), now, now));
                if e.0 != *a {
                    *e = (a.clone(), now, now);
                }
                e.2 = now;
                auras.push(wearer(&p.id, p.feet, p.yaw, p.mounted, a));
                kindles.push(kindle(now, e.1));
                seeds.push(aura_seed_of(&p.id));
            }
            if let Some(k) = &p.kit {
                let e = self.kit_pool.entry(p.id.clone()).or_insert_with(|| (k.clone(), now, now));
                if e.0 != *k {
                    *e = (k.clone(), now, now);
                }
                e.2 = now;
                if armory_others_shown(others, p.feet, eye) {
                    kits.push(KitWearer { id: p.id.clone(), at: p.feet, kit: k.clone(), posed: true });
                    kit_looks.push((p.yaw, p.mounted, kindle(now, e.1), aura_seed_of(&p.id)));
                    let tag = p.guild.as_deref().filter(|_| insignia(k));
                    arms.push(tag.and_then(|t| {
                        let (a, p) = self.book.arms_of(t, now_ms);
                        plan(p, now_ms, &mut self.book_timer, intents);
                        a.and_then(|a| a.heraldry)
                    }));
                }
            }
        }
        // the gone forget their kindling: the gone, not the blinked
        self.pool.retain(|_, w| now - w.2 <= AURA_FORGET_S);
        self.kit_pool.retain(|_, w| now - w.2 <= AURA_FORGET_S);
        for i in aura_wearers(&auras, eye) {
            self.drawn.push(Worn { wearer: auras[i].clone(), seed: seeds[i], kindle: kindles[i] });
        }
        let picked = armory_wearers(&kits, eye);
        self.worn.retain(|id, _| picked.iter().any(|&i| kits[i].id == *id));
        for &i in &picked {
            let (k, (yaw, mounted, kindled, seed)) = (&kits[i], kit_looks[i]);
            let (w, m) = self.worn.entry(k.id.clone()).or_default();
            if w.kit != k.kit {
                (*w, *m) = Default::default();
            }
            (w.at, w.yaw, w.mounted, w.kindle, w.seed, w.kit) = (k.at, yaw, mounted, kindled, seed, k.kit.clone());
            w.armlet = insignia(&k.kit).then(|| armlet_colours(arms[i].as_ref()));
            // auraHost.js peerPose: a peer's sprite figure, else the rest pose (a rider's saddled)
            // shortcut: no Morrowind body's bones, and my own figure is not read (no sprite of mine is drawn); pose
            // them off bones once a body reaches this host.
            let fig = self.figures.get(&k.id).filter(|_| k.id != SELF_ID);
            if !fig.is_some_and(|f| pose_from_figure(f, &mut w.pose)) {
                pose_at_rest(&mut w.pose, 1.0, mounted);
            }
            armory_motion_step(w, m, now, None);
            self.armory.push(w.clone());
        }
        self.kits = picked.into_iter().map(|i| kits[i].clone()).collect();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn peer(id: &str, x: f64, aura: &str) -> AuraPeer {
        AuraPeer { id: id.into(), feet: [x, 0.0, 0.0], aura: Some(aura.into()), ..AuraPeer::default() }
    }

    pub(super) fn feed(peers: Vec<AuraPeer>) -> AuraFeed {
        AuraFeed { online: true, spawned: true, own_aura: Some("dagonfire".into()), peers, ..AuraFeed::default() }
    }

    #[test]
    fn mine_and_the_peers_in_range_draw_nearest_first_and_kindle() {
        let mut h = AuraHost::default();
        let mut asks = Vec::new();
        let f = feed(vec![peer("far", 200.0, "dagonfire"), peer("b", 10.0, "shadowcloak"), peer("a", 5.0, "x")]);
        h.step(100.0, &f, [0.0; 3], &mut asks);
        let ids: Vec<&str> = h.drawn.iter().map(|w| w.wearer.id.as_str()).collect();
        assert_eq!(ids, ["self", "a", "b"], "past the range is not drawn");
        assert_eq!(h.drawn[0].kindle, 0.0);
        h.step(100.4, &f, [0.0; 3], &mut asks);
        assert!((h.drawn[1].kindle - 0.5).abs() < 1e-9, "{}", h.drawn[1].kindle);
        assert!(asks.is_empty(), "no token said anything yet");
    }

    #[test]
    fn a_blink_keeps_the_kindling_and_the_gone_forget_it() {
        let mut h = AuraHost::default();
        let mut asks = Vec::new();
        h.step(0.0, &feed(vec![peer("a", 5.0, "x")]), [0.0; 3], &mut asks);
        h.step(1.0, &feed(vec![]), [0.0; 3], &mut asks);
        h.step(1.5, &feed(vec![peer("a", 5.0, "x")]), [0.0; 3], &mut asks);
        assert_eq!(h.drawn[1].kindle, 1.0, "blinked: still kindled");
        h.step(5.0, &feed(vec![]), [0.0; 3], &mut asks);
        h.step(5.1, &feed(vec![peer("a", 5.0, "x")]), [0.0; 3], &mut asks);
        assert_eq!(h.drawn[1].kindle, 0.0, "gone past the forget: kindles again");
    }

    #[test]
    fn a_veiled_peer_a_quiet_trial_and_offline_draw_none() {
        let mut h = AuraHost::default();
        let mut asks = Vec::new();
        let mut v = peer("a", 5.0, "x");
        v.veiled = true;
        h.step(0.0, &feed(vec![v]), [0.0; 3], &mut asks);
        assert_eq!(h.drawn.len(), 1, "mine alone");
        h.step(0.0, &AuraFeed { quiet: true, ..feed(vec![peer("a", 5.0, "x")]) }, [0.0; 3], &mut asks);
        assert!(h.drawn.is_empty());
        h.step(0.0, &AuraFeed { online: false, ..feed(vec![]) }, [0.0; 3], &mut asks);
        assert!(h.drawn.is_empty());
    }

    #[test]
    fn a_token_word_left_out_keeps_the_last_heard() {
        let mut h = AuraHost::default();
        h.issued(&serde_json::json!({"aura": "ember", "armory": "kit1"}));
        h.issued(&serde_json::json!({"aura": null}));
        assert_eq!(h.heard, Some((None, Some("kit1".to_string()))));
    }

    #[test]
    fn a_wear_the_token_did_not_say_is_said_again_once() {
        let mut h = AuraHost::default();
        let mut asks = Vec::new();
        h.issued(&serde_json::json!({}));
        h.step(0.0, &feed(vec![]), [0.0; 3], &mut asks);
        h.step(0.1, &feed(vec![]), [0.0; 3], &mut asks);
        assert_eq!(asks, vec![ask("online", "rehello", vec![])]);
    }

    #[test]
    fn the_others_armory_choice_hides_far_kits_but_never_mine() {
        let mut h = AuraHost::default();
        let mut asks = Vec::new();
        let kit = |id: &str, x: f64| AuraPeer {
            id: id.into(),
            feet: [x, 0.0, 0.0],
            kit: Some("k".into()),
            ..AuraPeer::default()
        };
        let f = AuraFeed {
            own_kit: Some("mine".into()),
            others: Some(ArmoryOthers::Near),
            ..feed(vec![kit("near", 10.0), kit("far", 40.0)])
        };
        h.step(0.0, &f, [0.0; 3], &mut asks);
        let ids: Vec<&str> = h.kits.iter().map(|k| k.id.as_str()).collect();
        assert_eq!(ids, ["self", "near"]);
    }
}

#[cfg(test)]
mod armory_tests {
    use super::*;

    #[test]
    fn a_walking_peers_kit_reaches_the_armory_pass_faced_kindled_and_trailing_embers() {
        let mut h = AuraHost::default();
        let mut asks = Vec::new();
        let walker = |x: f64| AuraPeer {
            id: "a".into(),
            feet: [x, 0.0, 5.0],
            yaw: 1.0,
            kit: Some("abaa0".into()),
            ..AuraPeer::default()
        };
        let f = |x| AuraFeed { online: true, spawned: true, peers: vec![walker(x)], ..AuraFeed::default() };
        for i in 0..=20 {
            h.step(f64::from(i) * 0.1, &f(f64::from(i) * 0.15), [0.0, 1.6, 0.0], &mut asks);
        }
        let w = &h.armory[0];
        assert_eq!((w.kit.as_str(), w.yaw, w.kindle), ("abaa0", 1.0, 1.0));
        assert!(w.vel[0] > 1.0, "the walk's velocity: {:?}", w.vel);
        assert!(w.trail.iter().any(|e| e[3] > 0.0), "an ember at a footfall");
        h.step(2.1, &AuraFeed { peers: vec![], ..f(0.0) }, [0.0; 3], &mut asks);
        assert!(h.armory.is_empty() && h.worn.is_empty(), "gone: no pieces, no walk kept");
    }

    #[test]
    fn an_insignia_armlet_bears_its_guilds_colours_once_the_service_names_them() {
        let mut h = AuraHost::default();
        let mut asks = Vec::new();
        let peer = AuraPeer {
            id: "a".into(),
            feet: [1.0, 0.0, 0.0],
            kit: Some("00c00".into()),
            guild: Some("HND".into()),
            ..AuraPeer::default()
        };
        let own = serde_json::json!({ "field": "crimson", "border": "argent", "device": "wolf", "charge": "sable" });
        let f = AuraFeed { own_kit: Some("00c00".into()), own_arms: Some(own), ..super::tests::feed(vec![peer]) };
        h.step(0.0, &f, [0.0; 3], &mut asks);
        // mine: crimson under a sable charge; theirs plain until the book hears, and the book asks
        let colours = |h: &AuraHost| h.armory.iter().map(|w| w.armlet).collect::<Vec<_>>();
        let (crimson, sable) =
            ([0xb3 as f32 / 255.0, 0x26 as f32 / 255.0, 0x2e as f32 / 255.0], [0x1d as f32 / 255.0; 3]);
        assert!(colours(&h).contains(&Some([crimson, sable])));
        assert!(colours(&h).contains(&Some(ARMLET_PLAIN)));
        assert!(asks.iter().any(|i| format!("{i:?}").contains("guildarms")));
        let answer = serde_json::json!({ "ok": true, "data": { "arms": { "HND": {
            "heraldry": { "field": "azure", "border": "gold", "device": "stag" } } } } });
        h.arms_answered(&serde_json::json!({ "tags": ["HND"] }), &answer, 1.0);
        h.step(2.0, &f, [0.0; 3], &mut asks);
        let (azure, gold) = (
            [0x3b as f32 / 255.0, 0x6f as f32 / 255.0, 0xd8 as f32 / 255.0],
            [0xd4 as f32 / 255.0, 0xa0 as f32 / 255.0, 0x17 as f32 / 255.0],
        );
        assert!(colours(&h).contains(&Some([azure, gold])));
        // no heraldry, or a plain kit: the greys, or no armlet colours at all
        assert_eq!(armlet_colours(None), ARMLET_PLAIN);
        assert!(!insignia("abaa0"));
    }
}
