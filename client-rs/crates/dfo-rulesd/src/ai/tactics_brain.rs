//! The tactics brain: src/ai/tactics.js's decision half (`tacticsStep`, `breakWindup`, the token boards, the ring,
//! kiting, the wind-up and landing machine, the gap-closers, the poise door).
//!
//! The numbers, the poise track, the glint and the poise meter are dfo-actors' `ai::tactics`; the shapes and the tell
//! law its `ai::tells`; the live marks its `ai::foe_blows::BlowBoard`. The JS keeps the boards, the noted player and
//! the marks as module state; here they are one [`TacticsBrain`] a host owns, and `Math.random` is its die.
//!
//! CLIENT-DECIDES: the whole brain (tactics.js:497 `tacticsStep`): who strikes, when a telegraphed blow lands and
//! whether it hit (`resolveLanding`, :1090), the stagger a blow buys (`windupStruck`, :316). The game server would need
//! the room's foes, their targets' feet and every blow's weight to decide them; it steps the same law per seat.

use dfo_actors::ai::foe_blows::{
    fit_blow_to_ground, make_blow, Blow, BlowBoard, BLOW_CHANCE, BLOW_COLOR, BLOW_STALE, BLOW_VERDICT_LIFE, IRON_COLOR,
};
use dfo_actors::ai::tactics::{self as tk, BrainBlow, BrainState, PoiseTrack, TacticsClock};
use dfo_actors::ai::tells::{self, GroundBlow, TellFoe};
use dfo_motor::collider::Collider;
use dfo_motor::motor::GRAVITY;

use super::enemy_motor::{Brain, Cx, EnemyAi, Vitals};
use crate::js::jsmath as m;

/// AUDIT TELL B9: how long a chain waits past its gap for the first blow's verdict to be spent (s).
const CHAIN_SPEND_MAX: f64 = 0.6;
/// The shapes begun out of reach.
pub const GAP_CLOSERS: [&str; 2] = ["charge", "leap"];
const DOWN: [f64; 3] = [0.0, -1.0, 0.0];
/// `PUPPET_HELD_UNTIL`.
pub const PUPPET_HELD_UNTIL: f64 = 1e9;

/// A board's key: the local player, or a target (a peer by its owner, a foe by itself).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Local,
    Id(u64),
}

/// A wind-up as the brain holds it: dfo-actors' mark and what the brain adds to it.
#[derive(Clone, Debug, PartialEq)]
pub struct TBlow {
    pub b: Blow,
    pub chain: f64,
    pub tracked_at: f64,
    /// Its serial on the wire.
    pub n: u32,
    /// Whom it is aimed at.
    pub key: Option<Key>,
    pub feint: bool,
    pub cut_at: f64,
    pub sig: bool,
    pub wind_pitch: Option<f64>,
    pub poise: Option<f64>,
    pub taken: Option<f64>,
    pub late_in: Option<bool>,
    pub jump_at: f64,
    pub jumping: bool,
    pub roar: bool,
}

impl TBlow {
    fn ground(&self) -> GroundBlow {
        GroundBlow { kind: self.b.kind.clone(), origin: self.b.origin, yaw: self.b.yaw, ahead: self.b.ahead }
    }
    fn hits(&self, x: f64, z: f64) -> bool {
        tells::in_blow(&self.ground(), x, z)
    }
}

/// A charge's run (`s.dash`).
#[derive(Clone, Debug, PartialEq)]
pub struct Dash {
    pub blow: TBlow,
    pub until: f64,
    /// Where it last stood (x, z).
    pub head: [f64; 2],
    pub cooled: f64,
}

/// A landing, for the wire (`s.landed`).
#[derive(Clone, Debug, PartialEq)]
pub struct Landed {
    pub kind: String,
    pub n: u32,
    pub at: f64,
}

/// One foe's brain (`ai._tac`).
#[derive(Clone, Debug, PartialEq)]
pub struct Tac {
    pub key: Option<Key>,
    pub kind: &'static str,
    pub state: String,
    pub until: f64,
    pub slot: f64,
    pub hp: Vec<(f64, f64)>,
    pub fled: bool,
    pub seen: Option<f64>,
    pub swung: f64,
    pub shot: f64,
    pub kiting: bool,
    pub melee_until: f64,
    pub leased: f64,
    pub kite_until: f64,
    pub kite_ready: f64,
    pub back_until: f64,
    pub backoff_ready: f64,
    pub face_until: f64,
    pub blow: Option<TBlow>,
    pub blow_ready: f64,
    pub stagger_ready: f64,
    pub sig_ready: f64,
    pub windups: f64,
    pub last_feint: f64,
    pub chain_at: f64,
    pub chain_shape: String,
    pub chain_n: f64,
    pub chain_key: Option<Key>,
    pub dash: Option<Dash>,
    pub landed: Option<Landed>,
    /// A puppet's synthetic state (ai/puppetBlows.js).
    pub puppet: bool,
}

impl Tac {
    fn new(now: f64, slot: f64) -> Self {
        Self {
            key: None,
            kind: "melee",
            state: "wait".into(),
            until: 0.0,
            slot,
            hp: Vec::new(),
            fled: false,
            seen: Some(now),
            swung: 0.0,
            shot: 0.0,
            kiting: false,
            melee_until: 0.0,
            leased: 0.0,
            kite_until: 0.0,
            kite_ready: 0.0,
            back_until: 0.0,
            backoff_ready: 0.0,
            face_until: 0.0,
            blow: None,
            blow_ready: 0.0,
            stagger_ready: f64::NEG_INFINITY,
            sig_ready: 0.0,
            windups: 0.0,
            last_feint: f64::NEG_INFINITY,
            chain_at: 0.0,
            chain_shape: String::new(),
            chain_n: 0.0,
            chain_key: None,
            dash: None,
            landed: None,
            puppet: false,
        }
    }

    /// dfo-actors' view of this state, for `poise_track` and `foe_glint`.
    pub fn view(&self) -> BrainState {
        BrainState {
            state: self.state.clone(),
            blow: self.blow.as_ref().map(|b| BrainBlow {
                start: b.b.start,
                land: b.b.land,
                guard: b.b.guard.into(),
                feint: b.feint,
                color: b.b.color,
                poise: b.poise,
                taken: b.taken,
            }),
            seen: self.seen,
        }
    }

    fn unseen(&self, now: f64) -> bool {
        self.seen.is_some_and(|s| now - s > BLOW_STALE)
    }
}

/// The held swing's word to the sprite and the attack component (`ai._blowHold`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Hold {
    #[default]
    None,
    Held,
    Cancel,
    Spent,
}

/// An aimed shot loosed (`ai._blowShot`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlowShot {
    pub yaw: f64,
    pub at: f64,
    pub fired: bool,
}

/// What a landing does where its damage lands (`ai._blowFx`).
#[derive(Clone, Debug, PartialEq)]
pub struct BlowFx {
    pub kind: String,
    pub iron: bool,
    pub at: f64,
}

/// What the brain writes on the foe for its host, and what the host writes back (`_tacSwung`, `_tacShot`,
/// `_wantAimed`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TacIo {
    pub strike: Option<bool>,
    pub shoot: Option<bool>,
    pub aim_ready: bool,
    pub want_aimed: bool,
    pub swung: f64,
    pub shot: f64,
    pub blow_shot: Option<BlowShot>,
    pub blow_hold: Hold,
    pub blow_wind: bool,
    pub blow_verdict: Option<bool>,
    pub blow_mult: Option<f64>,
    pub blow_swing: bool,
    pub blow_for: Option<Key>,
    pub blow_at: Option<f64>,
    pub blow_fx: Option<BlowFx>,
    /// `_blowPyre`: its blast at me (`at`, `mult`).
    pub blow_pyre: Option<(f64, f64)>,
    pub blow_landed_at: Option<f64>,
    pub perfect_at: Option<f64>,
    pub sig_call: Option<f64>,
    pub blow_n: u32,
}

#[derive(Clone, Debug, Default)]
struct Board {
    melee: Vec<(u64, f64)>,
    ranged: Vec<(u64, f64)>,
    waiting: Vec<(u64, f64)>,
}

/// A JS Map keyed by foe, in insertion order.
fn get(m: &[(u64, f64)], k: u64) -> Option<f64> {
    m.iter().find(|(id, _)| *id == k).map(|(_, v)| *v)
}
fn set(m: &mut Vec<(u64, f64)>, k: u64, v: f64) {
    match m.iter_mut().find(|(id, _)| *id == k) {
        Some(e) => e.1 = v,
        None => m.push((k, v)),
    }
}
fn del(m: &mut Vec<(u64, f64)>, k: u64) -> bool {
    let n = m.len();
    m.retain(|(id, _)| *id != k);
    m.len() != n
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Me {
    feet: [f64; 3],
    fx: f64,
    fz: f64,
}

/// What the boards read of another foe's brain (its token kind, when it was last stepped).
#[derive(Clone, Copy, Debug)]
struct Shadow {
    kind: &'static str,
    seen: Option<f64>,
}

/// The brain's whole state: the switch, the foes' clock, the token boards, the noted player, the live marks and the
/// die.
pub struct TacticsBrain {
    /// `tacticsSwitchOn()`: the Enhanced AI switch.
    pub switch_on: bool,
    pub clock: TacticsClock,
    boards: Vec<(Key, Board)>,
    me: Option<Me>,
    pub blows: BlowBoard,
    shadows: Vec<(u64, Shadow)>,
    rng: Box<dyn FnMut() -> f64>,
}

impl TacticsBrain {
    /// A brain with its own die (`Math.random`).
    pub fn new(switch_on: bool, rng: Box<dyn FnMut() -> f64>) -> Self {
        Self {
            switch_on,
            clock: TacticsClock::default(),
            boards: Vec::new(),
            me: None,
            blows: BlowBoard::default(),
            shadows: Vec::new(),
            rng,
        }
    }

    fn rand(&mut self) -> f64 {
        (self.rng)()
    }

    /// `tickTactics(dt)`.
    pub fn tick(&mut self, dt: f64) {
        self.clock.tick(dt);
    }

    /// `noteLocalPlayer(feet, fwd)`.
    pub fn note_local_player(&mut self, feet: Option<[f64; 3]>, fwd: Option<[f64; 3]>) {
        self.me = match (feet, fwd) {
            (Some(f), Some(w)) => {
                let l = nz(m::hypot2(w[0], w[2]));
                Some(Me { feet: f, fx: w[0] / l, fz: w[2] / l })
            }
            _ => None,
        };
    }

    /// `resetTactics()`.
    pub fn reset(&mut self) {
        self.boards.clear();
        self.me = None;
    }

    /// `offsetTactics(offset)`.
    pub fn offset(&mut self, o: [f64; 3]) {
        if let Some(me) = self.me.as_mut() {
            for k in 0..3 {
                me.feet[k] += o[k];
            }
        }
        self.blows.offset(o);
    }

    /// `boardsHeld()`.
    pub fn boards_held(&self) -> usize {
        self.boards.len()
    }

    /// `tokensOut(key, kind)`.
    pub fn tokens_out(&self, key: Key, kind: &str) -> usize {
        self.boards.iter().find(|(k, _)| *k == key).map_or(0, |(_, b)| match kind {
            "melee" => b.melee.len(),
            "ranged" => b.ranged.len(),
            "waiting" => b.waiting.len(),
            _ => 0,
        })
    }

    /// `onTacticsBoards(foe)`.
    pub fn on_boards(&self, foe: u64) -> bool {
        self.boards.iter().any(|(_, b)| {
            get(&b.melee, foe).is_some() || get(&b.ranged, foe).is_some() || get(&b.waiting, foe).is_some()
        })
    }

    fn shadow(&mut self, ai: &EnemyAi) {
        let sh = Shadow { kind: ai.tac.as_ref().map_or("", |t| t.kind), seen: ai.tac.as_ref().and_then(|t| t.seen) };
        match self.shadows.iter_mut().find(|(id, _)| *id == ai.id) {
            Some(e) => e.1 = sh,
            None => self.shadows.push((ai.id, sh)),
        }
        if let Some(s) = sh.seen {
            self.blows.note_seen(ai.id, s);
        }
    }

    fn board(&mut self, key: Key) -> &mut Board {
        if let Some(i) = self.boards.iter().position(|(k, _)| *k == key) {
            return &mut self.boards[i].1;
        }
        self.boards.push((key, Board::default()));
        &mut self.boards.last_mut().unwrap().1
    }

    fn board_opt(&mut self, key: Option<Key>) -> Option<&mut Board> {
        let key = key?;
        self.boards.iter_mut().find(|(k, _)| *k == key).map(|(_, b)| b)
    }

    /// `targetKey(ai)`.
    pub fn target_key(ai: &EnemyAi) -> Key {
        let t = if ai.armed_targeting { ai.target.as_ref() } else { None };
        match t {
            None => Key::Local,
            Some(t) if t.is_player && !t.is_peer => Key::Local,
            Some(t) => Key::Id(t.owner.unwrap_or(t.id)),
        }
    }

    /// `targetFeet(ai, key)`: the mark - mine, a peer's, or a bout-mate's on the sand.
    fn target_feet(&self, ai: &EnemyAi, v: Option<&Vitals>, key: Key) -> Option<[f64; 3]> {
        if key == Key::Local {
            return self.me.map(|m| m.feet);
        }
        let t = ai.target.as_ref();
        if let Some(t) = t.filter(|t| t.is_peer) {
            return t.feet;
        }
        let sb = v.and_then(|v| v.bout.as_ref())?;
        let t = t?;
        let tb = t.bout.as_ref()?;
        let tf = t.foe.map(|f| f.feet)?;
        if t.dead || sb.id != tb.id || sb.out || tb.out || sb.hold || tb.hold || sb.side == tb.side {
            return None;
        }
        Some(tf)
    }

    fn judged_here(&self, ai: &EnemyAi, key: Key) -> bool {
        if key == Key::Local {
            self.me.is_some()
        } else {
            !ai.target.as_ref().is_some_and(|t| t.is_peer)
        }
    }

    fn cooldown(&mut self, v: Option<&TellFoe>) -> f64 {
        let r = self.rand();
        tells::blow_cooldown(v, r)
    }

    /// `releaseTactics(ai)`: every token and place `ai` holds, released.
    pub fn release(&mut self, ai: &mut EnemyAi, cx: &mut Cx) {
        let id = ai.id;
        self.boards.retain_mut(|(k, b)| {
            del(&mut b.melee, id);
            del(&mut b.ranged, id);
            del(&mut b.waiting, id);
            *k == Key::Local || !b.melee.is_empty() || !b.ranged.is_empty() || !b.waiting.is_empty()
        });
        let mut over = false;
        if let Some(s) = ai.tac.as_mut() {
            s.key = None;
            if s.state == "windup" {
                s.state = "wait".into();
                drop_swing(&mut ai.io);
            }
            s.blow = None;
            if s.state == "overreach" {
                s.state = "wait".into();
                over = true;
            }
            if s.state == "chain" {
                s.state = "wait".into();
            }
            if s.state == "dash" {
                s.state = "wait".into();
                s.dash = None;
                drop_swing(&mut ai.io);
            }
        }
        if over {
            end_overreach(ai, cx);
        }
        self.blows.set_live(id, None);
        clear_blow_state(&mut ai.io);
        ai.tac_dir = None;
        ai.io.strike = None;
        ai.io.shoot = None;
        ai.io.aim_ready = false;
        ai.io.want_aimed = false;
        ai.io.blow_shot = None;
    }

    fn break_inner(&mut self, ai: &mut EnemyAi, cx: &mut Cx) -> bool {
        let Some(s) = ai.tac.as_ref() else { return false };
        if s.puppet || !matches!(s.state.as_str(), "windup" | "dash" | "chain") {
            return false;
        }
        let tell = cx.host.vitals().map(|v| v.tell.clone());
        let cooled = self.clock.now() + self.cooldown(tell.as_ref());
        self.blows.set_live(ai.id, None);
        let s = ai.tac.as_mut().unwrap();
        s.blow = None;
        s.dash = None;
        s.state = "engage".into();
        s.blow_ready = cooled;
        clear_blow_state(&mut ai.io);
        drop_swing(&mut ai.io);
        ai.tac_dir = None;
        true
    }

    /// `windupHolds(ai)`: does a blow landing on this foe land on a wind-up it holds through?
    pub fn windup_holds(&self, ai: &EnemyAi) -> bool {
        ai.tac.as_ref().is_some_and(|s| {
            s.state == "windup" && s.blow.is_some() && ai.can_act && !s.unseen(self.clock.now()) && self.switch_on
        })
    }

    /// `overreachOpen(ai)`.
    pub fn overreach_open(&self, ai: &EnemyAi) -> bool {
        ai.tac.as_ref().is_some_and(|s| s.state == "overreach" && self.clock.now() < s.until && self.switch_on)
    }

    /// `poiseTrack(ai)`.
    pub fn poise_track(&self, ai: &EnemyAi) -> Option<PoiseTrack> {
        let v = ai.tac.as_ref().map(|t| t.view());
        tk::poise_track(v.as_ref(), self.switch_on, self.clock.now())
    }

    /// `foeGlint(ai, now, reduced)`.
    pub fn foe_glint(&self, ai: &EnemyAi, reduced: bool) -> Option<[f64; 4]> {
        let v = ai.tac.as_ref().map(|t| t.view());
        tk::foe_glint(v.as_ref(), self.clock.now(), reduced)
    }

    /// `windupStruck(ai, ent, weight, v)`: null (`None`), 'hold', 'break' or 'stagger'.
    pub fn windup_struck(&mut self, ai: &mut EnemyAi, cx: &mut Cx, weight: f64, v: f64) -> Option<&'static str> {
        if cx.host.vitals().is_some_and(|e| e.staff_boss) {
            return (self.overreach_open(ai) || self.windup_holds(ai)).then_some("hold");
        }
        if self.overreach_open(ai) {
            return self.punish_struck(ai, cx, weight);
        }
        if !self.windup_holds(ai) {
            return None;
        }
        let now = self.clock.now();
        let tell = cx.host.vitals().map(|e| e.tell.clone());
        {
            let b = ai.tac.as_mut().unwrap().blow.as_mut().unwrap();
            if b.b.guard == "iron" {
                return Some("hold");
            }
            let mut bb = BrainBlow { guard: "poise".into(), poise: b.poise, taken: b.taken, ..BrainBlow::default() };
            let full = tk::poise_meter(&mut bb, tell.as_ref(), weight, v);
            b.poise = bb.poise;
            b.taken = bb.taken;
            if full == "hold" {
                return Some("hold");
            }
        }
        self.blows.shatter(ai.id, now);
        let cool = self.cooldown(tell.as_ref());
        let s = ai.tac.as_mut().unwrap();
        s.blow = None;
        s.blow_ready = now + cool;
        clear_blow_state(&mut ai.io);
        drop_swing(&mut ai.io);
        self.hand_on(ai, now);
        ai.io.strike = Some(false);
        ai.io.shoot = Some(false);
        ai.moving = false;
        let s = ai.tac.as_mut().unwrap();
        if now < s.stagger_ready {
            s.state = "wait".into();
            return Some("break");
        }
        Some(stagger(ai, cx, weight, now))
    }

    fn hand_on(&mut self, ai: &EnemyAi, now: f64) {
        let key = ai.tac.as_ref().and_then(|s| s.key);
        if let Some(bd) = self.board_opt(key) {
            del(&mut bd.melee, ai.id);
            set(&mut bd.waiting, ai.id, now);
        }
    }

    fn punish_struck(&mut self, ai: &mut EnemyAi, cx: &mut Cx, weight: f64) -> Option<&'static str> {
        let now = self.clock.now();
        if now < ai.tac.as_ref().unwrap().stagger_ready {
            return None;
        }
        end_overreach(ai, cx);
        self.hand_on(ai, now);
        ai.io.strike = Some(false);
        ai.io.shoot = Some(false);
        ai.moving = false;
        Some(stagger(ai, cx, weight, now))
    }

    fn prune(&mut self, key: Key, now: f64) {
        let sh: Vec<(u64, Shadow)> = self.shadows.clone();
        let stale = |a: u64| {
            let s = sh.iter().find(|(i, _)| *i == a).map(|(_, s)| s.seen);
            match s.flatten() {
                None => true,
                Some(seen) => now - seen > tk::STALE,
            }
        };
        let b = self.board(key);
        for m in [&mut b.melee, &mut b.ranged, &mut b.waiting] {
            m.retain(|(a, _)| !stale(*a));
        }
    }

    /// `take(b, kind, ai, now, cap)`.
    fn take(&mut self, key: Key, kind: &str, ai: u64, now: f64, cap: f64) -> bool {
        let sh = self.shadows.clone();
        let b = self.board(key);
        let mp = if kind == "melee" { &b.melee } else { &b.ranged };
        if get(mp, ai).is_some() {
            return true;
        }
        let waited = now - get(&b.waiting, ai).unwrap_or(now);
        if (mp.len() as f64) < cap {
            let (mut longest, mut best) = (ai, waited);
            for &(other, since) in &b.waiting {
                let okind = sh.iter().find(|(i, _)| *i == other).map(|(_, s)| s.kind);
                if other == ai || get(mp, other).is_some() || okind != Some(kind) {
                    continue;
                }
                if now - since > best + 1e-9 {
                    best = now - since;
                    longest = other;
                }
            }
            if longest != ai {
                return false;
            }
        } else if !(waited >= tk::PATIENCE) {
            return false;
        }
        let b = self.board(key);
        if kind == "melee" {
            set(&mut b.melee, ai, now);
        } else {
            set(&mut b.ranged, ai, now);
        }
        del(&mut b.waiting, ai);
        true
    }

    fn shooter(ai: &EnemyAi, cx: &mut Cx) -> bool {
        ai.has_bow_attack || cx.host.can_cast_ranged_spell()
    }

    /// `tacticsStep(ai, dx, dz)`.
    pub fn tactics_step(&mut self, ai: &mut EnemyAi, cx: &mut Cx, dx: f64, dz: f64) -> bool {
        ai.tac_dir = None;
        ai.tac_speed = 1.0;
        if !self.switch_on {
            if ai.tac.is_some() {
                self.release(ai, cx);
            }
            ai.tac = None;
            self.shadow(ai);
            ai.io.strike = None;
            ai.io.shoot = None;
            ai.io.aim_ready = false;
            ai.io.want_aimed = false;
            ai.io.blow_shot = None;
            return false;
        }
        let now = self.clock.now();
        if ai.tac.as_ref().is_some_and(|t| t.puppet) {
            self.blows.set_live(ai.id, None);
            ai.tac = None;
            clear_blow_state(&mut ai.io);
            ai.io.blow_hold = Hold::None;
            ai.io.blow_wind = false;
            ai.io.blow_fx = None;
            ai.io.perfect_at = None;
            ai.io.blow_landed_at = None;
            if let Some(pe) = cx.host.vitals() {
                if pe.stagger_until == Some(PUPPET_HELD_UNTIL) {
                    pe.stagger_until = Some(0.0);
                }
                if pe.overreach_until == Some(PUPPET_HELD_UNTIL) {
                    pe.overreach_until = Some(0.0);
                }
            }
        }
        if ai.tac.is_none() {
            let slot = self.rand() * std::f64::consts::PI * 2.0;
            ai.tac = Some(Box::new(Tac::new(now, slot)));
        }
        let skipped = ai.tac_skipped || ai.tac.as_ref().unwrap().unseen(now);
        ai.tac_skipped = false;
        ai.tac.as_mut().unwrap().seen = Some(now);
        self.shadow(ai);
        let dist = ai.dist;
        let shooter = Self::shooter(ai, cx);
        let away = {
            let s = ai.tac.as_ref().unwrap();
            s.key.is_some() && (s.kiting || s.state == "backoff" || now < s.face_until)
        };
        let fighting = (ai.in_sight || away)
            && ai.detected
            && dist.is_finite()
            && dist <= (if shooter { tk::SHOOT_RANGE } else { tk::ENGAGE_RANGE })
            && ai.follow.is_none();
        let key = fighting.then(|| Self::target_key(ai));
        ai.io.strike = None;
        ai.io.shoot = None;
        ai.io.aim_ready = false;
        if ai.io.blow_shot.is_some_and(|b| now - b.at > BLOW_VERDICT_LIFE) {
            ai.io.blow_shot = None;
        }
        let state = ai.tac.as_ref().unwrap().state.clone();
        if state == "staggered" {
            let s = ai.tac.as_mut().unwrap();
            if now < s.until {
                ai.io.strike = Some(false);
                ai.io.shoot = Some(false);
                ai.moving = false;
                return true;
            }
            let r = self.rand();
            let s = ai.tac.as_mut().unwrap();
            s.state = "recover".into();
            s.until = now + tk::RECOVER_MIN + r * (tk::RECOVER_MAX - tk::RECOVER_MIN);
            s.back_until = now + tk::RECOVER_HOP;
        }
        if ai.tac.as_ref().unwrap().state == "overreach" {
            if now < ai.tac.as_ref().unwrap().until {
                ai.io.strike = Some(false);
                ai.io.shoot = Some(false);
                ai.moving = false;
                return true;
            }
            end_overreach(ai, cx);
            let r = self.rand();
            let s = ai.tac.as_mut().unwrap();
            s.state = "recover".into();
            s.until = now + tk::RECOVER_MIN + r * (tk::RECOVER_MAX - tk::RECOVER_MIN);
            s.back_until = now + tk::RECOVER_HOP;
            self.hand_on(ai, now);
        }
        if ai.tac.as_ref().unwrap().state == "chain" {
            let s = ai.tac.as_ref().unwrap();
            if now < s.chain_at || (ai.io.blow_verdict.is_some() && now < s.chain_at + CHAIN_SPEND_MAX) {
                ai.io.strike = Some(false);
                ai.io.shoot = Some(false);
                ai.moving = false;
                return true;
            }
            let ck = Self::target_key(ai);
            let has_ent = cx.host.vitals().is_some();
            let v = cx.host.vitals().cloned();
            let tf = if Some(ck) == s.chain_key { self.target_feet(ai, v.as_ref(), ck) } else { None };
            if has_ent && tf.is_some() && ai.can_act && !skipped {
                let tf = tf.unwrap();
                let (shape, n) = (s.chain_shape.clone(), s.chain_n);
                self.begin_windup(ai, cx, &shape, tf[0] - ai.feet[0], tf[2] - ai.feet[2], now, n, None);
            } else {
                ai.tac.as_mut().unwrap().state = "engage".into();
                clear_blow_state(&mut ai.io);
            }
        }
        if ai.tac.as_ref().unwrap().state == "dash" {
            return self.dash_turn(ai, cx, now, skipped);
        }
        if ai.tac.as_ref().is_some_and(|s| s.state == "windup" && s.blow.is_some()) {
            return self.windup_turn(ai, cx, now, skipped);
        }
        if ai.tac.as_ref().unwrap().key != key {
            self.release(ai, cx);
            let s = ai.tac.as_mut().unwrap();
            s.key = key;
            s.state = "wait".into();
        }
        let Some(key) = key else { return false };
        self.board(key);
        self.prune(key, now);
        {
            let s = ai.tac.as_ref().unwrap();
            let ranged = shooter && now >= s.melee_until && (dist >= tk::KITE_IN || s.kiting || now >= s.kite_ready);
            let kind = if ranged { "ranged" } else { "melee" };
            ai.tac.as_mut().unwrap().kind = kind;
            self.shadow(ai);
            let id = ai.id;
            let b = self.board(key);
            if kind == "ranged" {
                del(&mut b.melee, id);
            } else {
                del(&mut b.ranged, id);
            }
            if get(&b.waiting, id).is_none() && get(&b.melee, id).is_none() && get(&b.ranged, id).is_none() {
                set(&mut b.waiting, id, now);
            }
        }
        // health: the window's losses, and the coward's run
        let vit = cx.host.vitals().map(|v| (v.health, v.max_health, v.mobile_type));
        if let Some((health, max_health, mobile_type)) = vit.filter(|v| v.1 > 0.0) {
            let s = ai.tac.as_mut().unwrap();
            s.hp.push((now, health));
            while !s.hp.is_empty() && now - s.hp[0].0 > tk::HURT_WINDOW {
                s.hp.remove(0);
            }
            let share = health / max_health;
            if !s.fled && share < tk::FLEE_SHARE && tk::is_coward(mobile_type) && ai.predicted_target_pos.is_some() {
                s.fled = true;
                let from = ai.predicted_target_pos.unwrap();
                self.release(ai, cx);
                ai.tac.as_mut().unwrap().key = None;
                self.break_inner(ai, cx);
                ai.flee_start(from, tk::FLEE_SECONDS, 1.0);
                return true;
            }
            let s = ai.tac.as_mut().unwrap();
            if s.hp.len() > 1
                && (s.hp[0].1 - health) / max_health >= tk::HURT_SHARE
                && s.state != "backoff"
                && now >= s.backoff_ready
            {
                s.state = "backoff".into();
                s.until = now + tk::BACKOFF;
                s.hp.clear();
                s.back_until = s.until;
                s.backoff_ready = now + tk::BACKOFF_COOLDOWN;
                let id = ai.id;
                let b = self.board(key);
                del(&mut b.melee, id);
                del(&mut b.ranged, id);
                set(&mut b.waiting, id, now);
            }
        }
        // its own blow landed: out to the ring, the token handed on
        let swung = ai.io.swung;
        {
            let s = ai.tac.as_mut().unwrap();
            if swung != s.swung {
                s.swung = swung;
                if s.state == "engage" {
                    s.state = "swing".into();
                    s.until = now + tk::SWING;
                }
            }
        }
        if ai.tac.as_ref().is_some_and(|s| s.state == "swing" && now >= s.until) {
            let r = self.rand();
            let s = ai.tac.as_mut().unwrap();
            s.state = "recover".into();
            s.until = now + tk::RECOVER_MIN + r * (tk::RECOVER_MAX - tk::RECOVER_MIN);
            s.back_until = now + tk::RECOVER_HOP;
            let id = ai.id;
            let b = self.board(key);
            del(&mut b.melee, id);
            set(&mut b.waiting, id, now);
        }
        {
            let s = ai.tac.as_mut().unwrap();
            if (s.state == "recover" || s.state == "backoff") && now >= s.until {
                if s.state == "backoff" {
                    s.face_until = now + tk::FACE_BACK;
                }
                s.state = "wait".into();
            }
        }
        let reach = ai.stop_distance;
        let ring = reach + tk::RING_GAP;
        let l = nz(m::hypot2(dx, dz));
        let (ux, uz) = (dx / l, dz / l);
        if ai.tac.as_ref().unwrap().kind == "ranged" {
            return self.ranged_turn(ai, cx, key, dist, ux, uz, dx, dz, now, skipped);
        }
        ai.tac_blocked = false;
        // melee
        let back_turned = key == Key::Local && self.me.is_some() && self.back_turned_on(ai);
        let open = (back_turned && dist <= ring + tk::RING_SLACK) || dist < ring - tk::RING_SLACK;
        if ai.tac.as_ref().unwrap().state == "wait" && (self.take(key, "melee", ai.id, now, tk::MELEE_TOKENS) || open) {
            ai.tac.as_mut().unwrap().state = "engage".into();
        }
        let holds = |me: &mut Self, id: u64| get(&me.board(key).melee, id).is_some();
        if ai.tac.as_ref().unwrap().state == "engage" && !holds(self, ai.id) && !open {
            ai.tac.as_mut().unwrap().state = "wait".into();
        }
        let v = cx.host.vitals().cloned();
        let tf = if ai.tac.as_ref().unwrap().state == "engage" { self.target_feet(ai, v.as_ref(), key) } else { None };
        let blow_ready = ai.tac.as_ref().unwrap().blow_ready;
        if ai.tac.as_ref().unwrap().state == "engage"
            && holds(self, ai.id)
            && tf.is_some()
            && ai.can_act
            && now >= blow_ready
        {
            let tf = tf.unwrap();
            let (tdx, tdz) = (tf[0] - ai.feet[0], tf[2] - ai.feet[2]);
            let near = dist <= reach + 0.5;
            let sig = v.as_ref().and_then(|e| e.sig_blow.clone());
            if let Some(sig) = sig.as_ref() {
                if now >= ai.tac.as_ref().unwrap().sig_ready
                    && !self.blows.windup_near(tf, now, Some(ai.id))
                    && self.signature_reaches(ai, cx, v.as_ref(), &sig.kind, dist, near, tdx, tdz)
                    && self.rand() < BLOW_CHANCE
                {
                    self.begin_windup(ai, cx, &sig.kind, tdx, tdz, now, 0.0, Some(sig));
                    return self.windup_turn(ai, cx, now, skipped);
                }
            }
            let shapes = self.blow_pool(ai, cx, v.as_ref(), dist, near, tdx, tdz);
            if !shapes.is_empty() && !self.blows.windup_near(tf, now, Some(ai.id)) {
                let closes = !near && v.as_ref().is_some_and(|e| e.closes);
                if closes || self.rand() < BLOW_CHANCE {
                    let pick = shapes[m::floor(self.rand() * shapes.len() as f64) as usize];
                    self.begin_windup(ai, cx, pick, tdx, tdz, now, 0.0, None);
                }
            }
        }
        let state = ai.tac.as_ref().unwrap().state.clone();
        if state == "windup" {
            return self.windup_turn(ai, cx, now, skipped);
        }
        if state == "engage" {
            ai.io.strike = Some(true);
            return false;
        }
        if state == "swing" {
            ai.io.strike = Some(false);
            ai.moving = false;
            ai.yaw = turn_toward(ai.yaw, dx, dz);
            return true;
        }
        ai.io.strike = Some(false);
        let hold = if state == "backoff" { ring + tk::BACKOFF_GAP } else { ring };
        self.hold_ring(ai, ux, uz, dist, hold, now, dx, dz)
    }

    #[allow(clippy::too_many_arguments)]
    fn ranged_turn(
        &mut self,
        ai: &mut EnemyAi,
        cx: &mut Cx,
        key: Key,
        dist: f64,
        ux: f64,
        uz: f64,
        dx: f64,
        dz: f64,
        now: f64,
        skipped: bool,
    ) -> bool {
        let id = ai.id;
        let shot = ai.io.shot;
        if shot != ai.tac.as_ref().unwrap().shot {
            ai.tac.as_mut().unwrap().shot = shot;
            let b = self.board(key);
            if del(&mut b.ranged, id) {
                set(&mut b.waiting, id, now);
            }
        }
        let leased = ai.tac.as_ref().unwrap().leased;
        {
            let b = self.board(key);
            if get(&b.ranged, id).is_some() && now - leased > tk::RANGED_LEASE {
                del(&mut b.ranged, id);
                set(&mut b.waiting, id, now);
            }
        }
        let had = get(&self.board(key).ranged, id).is_some();
        let has = self.take(key, "ranged", id, now, tk::RANGED_TOKENS);
        if has && !had {
            ai.tac.as_mut().unwrap().leased = now;
        }
        ai.io.shoot = Some(has);
        let kiting = ai.tac.as_ref().unwrap().kiting;
        if if kiting { dist < tk::KITE_OUT } else { dist < tk::KITE_IN } {
            let s = ai.tac.as_mut().unwrap();
            if !s.kiting {
                s.kiting = true;
                s.kite_until = now + tk::KITE_MAX;
            }
            if ai.tac_blocked || now >= s.kite_until {
                ai.tac_blocked = false;
                s.kiting = false;
                s.melee_until = now + tk::KITE_CORNERED;
                s.kite_ready = now + tk::KITE_COOLDOWN;
                s.face_until = now + tk::FACE_BACK;
                let b = self.board(key);
                del(&mut b.ranged, id);
                set(&mut b.waiting, id, now);
                return false;
            }
            return walk_away(ai, -ux, -uz, tk::STEP_SPEED);
        }
        {
            let s = ai.tac.as_mut().unwrap();
            if s.kiting {
                s.kiting = false;
                s.kite_ready = now + tk::KITE_COOLDOWN;
                s.face_until = now + tk::FACE_BACK;
            }
        }
        ai.tac_blocked = false;
        if !ai.in_sight && now < ai.tac.as_ref().unwrap().face_until {
            ai.yaw = turn_toward(ai.yaw, dx, dz);
            ai.moving = false;
            return true;
        }
        let v = cx.host.vitals().cloned();
        let ready = now >= ai.tac.as_ref().unwrap().blow_ready;
        let sig = v.as_ref().and_then(|e| e.sig_blow.clone()).filter(|s| s.kind == "pyre");
        if let (true, Some(sig), Some(me)) = (has, sig, self.me) {
            if ai.can_act
                && ready
                && now >= ai.tac.as_ref().unwrap().sig_ready
                && !self.blows.windup_near(me.feet, now, Some(id))
                && self.signature_reaches(ai, cx, v.as_ref(), "pyre", dist, false, 0.0, 0.0)
                && self.rand() < BLOW_CHANCE
            {
                self.begin_windup(
                    ai,
                    cx,
                    "pyre",
                    me.feet[0] - ai.feet[0],
                    me.feet[2] - ai.feet[2],
                    now,
                    0.0,
                    Some(&sig),
                );
                return self.windup_turn(ai, cx, now, skipped);
            }
        }
        ai.io.aim_ready = has
            && key == Key::Local
            && self.me.is_some()
            && ai.can_act
            && ready
            && aims_shots(ai, v.as_ref())
            && !self.blows.windup_near(self.me.unwrap().feet, now, Some(id));
        if ai.io.want_aimed {
            ai.io.want_aimed = false;
            if ai.io.aim_ready {
                self.begin_windup(ai, cx, "aimed", dx, dz, now, 0.0, None);
                return self.windup_turn(ai, cx, now, skipped);
            }
        }
        false
    }

    /// `beginWindup(ai, s, ent, shape, dx, dz, now, chain, sig)`.
    #[allow(clippy::too_many_arguments)]
    fn begin_windup(
        &mut self,
        ai: &mut EnemyAi,
        cx: &mut Cx,
        shape: &str,
        dx: f64,
        dz: f64,
        now: f64,
        chain: f64,
        sig: Option<&super::enemy_motor::SigBlow>,
    ) {
        let v = cx.host.vitals().cloned().unwrap_or_default();
        let tell = Some(&v.tell);
        let guard = if sig.is_some_and(|s| s.iron) { "iron" } else { self.guard_of(shape, v.kind_weight, tell) };
        let w = if chain > 0.0 {
            tells::windup_seconds(tells::CHAIN_WINDUP, tell, guard, None, tells::CHAIN_FLOOR)
        } else {
            let r = self.rand();
            tells::windup_seconds(
                tells::blow(shape).map_or(0.0, |p| p.windup),
                tell,
                guard,
                Some(r),
                tells::TELL_MIN_WINDUP,
            )
        };
        let color = match sig {
            Some(s) => s.color,
            None => Some(if guard == "iron" { IRON_COLOR } else { BLOW_COLOR }),
        };
        let Some(mut base) = make_blow(shape, ai.feet, m::atan2(dx, dz), now, color, guard, Some(w)) else { return };
        let c = cx.collider;
        fit(&mut base, c);
        ai.io.blow_n = (ai.io.blow_n + 1) & 255;
        let key = Self::target_key(ai);
        let mut b = TBlow {
            b: base,
            chain,
            tracked_at: now,
            n: ai.io.blow_n,
            key: Some(key),
            feint: false,
            cut_at: 0.0,
            sig: false,
            wind_pitch: None,
            poise: None,
            taken: None,
            late_in: None,
            jump_at: 0.0,
            jumping: false,
            roar: false,
        };
        if key != Key::Local && !ai.target.as_ref().is_some_and(|t| t.is_peer) {
            b.b.sand = true;
        }
        if shape == "leap" {
            let p = tells::blow("leap").unwrap();
            b.b.ahead = Some(m::min(p.range, m::hypot2(dx, dz)));
            b.jump_at = b.b.land - p.arc;
            fit(&mut b.b, c);
        }
        if shape == "aimed" {
            b.b.ahead = Some(m::hypot2(dx, dz));
        }
        if shape == "pyre" {
            b.b.ahead = Some(m::min(tells::blow("pyre").unwrap().range, m::hypot2(dx, dz)));
        }
        if let Some(sg) = sig {
            b.sig = true;
            b.b.mult = sg.mult;
            b.wind_pitch = sg.wind_pitch;
            let (lo, hi) = sg.cooldown;
            let r = self.rand();
            ai.tac.as_mut().unwrap().sig_ready = now + lo + (hi - lo) * r;
            ai.io.sig_call = Some(now);
        }
        let s = ai.tac.as_mut().unwrap();
        s.windups += 1.0;
        let n = s.windups;
        let last_feint = s.last_feint;
        if chain == 0.0
            && sig.is_none()
            && shape != "aimed"
            && shape != "pyre"
            && !GAP_CLOSERS.contains(&shape)
            && tells::feints(tells::blow_family(v.mobile_type), tell, n - last_feint)
            && self.rand() < tells::feint_chance(tell)
        {
            b.feint = true;
            b.cut_at = b.b.start + tells::FEINT_AT * (b.b.land - b.b.start);
            ai.tac.as_mut().unwrap().last_feint = n;
        }
        self.blows.set_live(ai.id, Some(b.b.clone()));
        let s = ai.tac.as_mut().unwrap();
        s.blow = Some(b);
        s.state = "windup".into();
        let swings = shape != "aimed" && shape != "pyre";
        ai.io.blow_hold = if swings { Hold::Held } else { Hold::None };
        ai.io.blow_wind = swings;
    }

    /// `blowGuard`'s draw only where the JS draws (a share past 0, no iron shape of weight).
    fn guard_of(&mut self, shape: &str, weight: f64, ent: Option<&TellFoe>) -> &'static str {
        let cls = tells::weight_class(weight);
        if tells::IRON_SHAPES.contains(&shape) && (cls == "heavy" || cls == "massive") {
            return "iron";
        }
        let rev = ent.and_then(|e| e.revenant.as_ref());
        let pos = |v: Option<f64>| v.filter(|x| *x > 0.0).unwrap_or(0.0);
        let share = m::max(
            m::max(if tells::is_elite(ent) { tells::IRON_ELITE } else { 0.0 }, pos(rev.and_then(|r| r.edge.iron))),
            pos(rev.and_then(|r| r.p2.iron)),
        );
        if share > 0.0 {
            let r = self.rand();
            return tells::blow_guard(shape, weight, ent, r);
        }
        "poise"
    }

    /// `beginRoar(ai, ent, seconds, now)`: its last stand's roar, an iron ring wound for `seconds`.
    pub fn begin_roar(&mut self, ai: &mut EnemyAi, cx: &mut Cx, seconds: f64) -> bool {
        let now = self.clock.now();
        let has_ent = cx.host.vitals().is_some();
        if ai.tac.as_ref().is_none_or(|s| s.puppet) || !has_ent || !self.switch_on {
            return false;
        }
        if ai.tac.as_ref().unwrap().blow.is_some() {
            self.blows.set_live(ai.id, None);
            ai.tac.as_mut().unwrap().blow = None;
        }
        ai.tac.as_mut().unwrap().dash = None;
        let Some(mut base) = make_blow("ring", ai.feet, ai.yaw, now, Some(IRON_COLOR), "iron", Some(seconds)) else {
            return false;
        };
        fit(&mut base, cx.collider);
        ai.io.blow_n = (ai.io.blow_n + 1) & 255;
        let b = TBlow {
            b: base,
            chain: 0.0,
            tracked_at: now,
            n: ai.io.blow_n,
            key: Some(Self::target_key(ai)),
            feint: false,
            cut_at: 0.0,
            sig: false,
            wind_pitch: None,
            poise: None,
            taken: None,
            late_in: None,
            jump_at: 0.0,
            jumping: false,
            roar: true,
        };
        self.blows.set_live(ai.id, Some(b.b.clone()));
        let s = ai.tac.as_mut().unwrap();
        s.blow = Some(b);
        s.state = "windup".into();
        ai.io.blow_hold = Hold::Held;
        ai.io.blow_wind = true;
        true
    }

    fn windup_turn(&mut self, ai: &mut EnemyAi, cx: &mut Cx, now: f64, skipped: bool) -> bool {
        let tell = cx.host.vitals().map(|v| v.tell.clone());
        let cooled = now + self.cooldown(tell.as_ref());
        if skipped || !ai.can_act || ai.hurt_knock || ai.knockback_speed > 0.0 {
            self.blows.set_live(ai.id, None);
            let s = ai.tac.as_mut().unwrap();
            s.blow = None;
            s.state = "engage".into();
            s.blow_ready = cooled;
            clear_blow_state(&mut ai.io);
            drop_swing(&mut ai.io);
            return false;
        }
        let key = Self::target_key(ai);
        let bkey = ai.tac.as_ref().unwrap().blow.as_ref().unwrap().key;
        if bkey.is_some_and(|k| k != key) {
            self.break_inner(ai, cx);
            return false;
        }
        let at_me = self.me.is_some() && key == Key::Local;
        let v = cx.host.vitals().cloned();
        let tf = self.target_feet(ai, v.as_ref(), key);
        let b0 = ai.tac.as_ref().unwrap().blow.clone().unwrap();
        if b0.feint && now >= b0.cut_at {
            if let Some(lb) = self.blows.live_mut(ai.id) {
                lb.cut = Some(now);
            }
            let s = ai.tac.as_mut().unwrap();
            s.blow = None;
            s.state = "engage".into();
            s.blow_ready = cooled;
            clear_blow_state(&mut ai.io);
            ai.io.blow_swing = true;
            ai.io.blow_at = Some(now);
            ai.io.blow_hold = Hold::None;
            ai.io.strike = Some(true);
            return false;
        }
        if let Some(tf) = tf {
            let share = tells::track_share(v.as_ref().map(|e| &e.tell));
            if tells::TRACKERS.contains(&b0.b.kind.as_str()) && now < b0.b.start + share * (b0.b.land - b0.b.start) {
                let y = tells::track_yaw(
                    b0.b.yaw,
                    m::atan2(tf[0] - b0.b.origin[0], tf[2] - b0.b.origin[2]),
                    now - b0.tracked_at,
                );
                let b = ai.tac.as_mut().unwrap().blow.as_mut().unwrap();
                b.tracked_at = now;
                if y != b.b.yaw {
                    b.b.yaw = y;
                    ai.yaw = y;
                    fit(&mut b.b, cx.collider);
                    let nb = b.b.clone();
                    if let Some(lb) = self.blows.live_mut(ai.id) {
                        *lb = nb;
                    }
                }
            }
        }
        {
            let b = ai.tac.as_mut().unwrap().blow.as_mut().unwrap();
            if let Some(tf) = tf {
                if b.late_in.is_none() && now >= b.b.land - tells::TELL_LATE && now < b.b.land {
                    b.late_in = Some(b.hits(tf[0], tf[2]));
                }
            }
        }
        let b0 = ai.tac.as_ref().unwrap().blow.clone().unwrap();
        let kind = b0.b.kind.as_str();
        if kind == "leap" && now >= b0.jump_at && now < b0.b.land {
            return self.leap_step(ai, cx);
        }
        if now >= b0.b.land && kind == "aimed" {
            ai.io.blow_landed_at = Some(now);
            let s = ai.tac.as_mut().unwrap();
            s.landed = Some(Landed { kind: kind.into(), n: b0.n, at: now });
            if at_me {
                ai.io.blow_shot = Some(BlowShot { yaw: b0.b.yaw, at: now, fired: false });
            }
            s.blow_ready = cooled;
            s.state = "wait".into();
            s.blow = None;
            return false;
        }
        if now >= b0.b.land && kind == "pyre" {
            ai.io.blow_landed_at = Some(now);
            let hit = tf.is_some_and(|tf| b0.hits(tf[0], tf[2]));
            let s = ai.tac.as_mut().unwrap();
            s.landed = Some(Landed { kind: kind.into(), n: b0.n, at: now });
            s.blow = None;
            s.blow_ready = cooled;
            if at_me && hit {
                ai.io.blow_pyre = Some((now, b0.b.mult));
            }
            if tf.is_some() && !hit {
                begin_overreach(ai, cx, &b0, now, b0.late_in == Some(true), at_me);
                return true;
            }
            ai.tac.as_mut().unwrap().state = "wait".into();
            return false;
        }
        if now >= b0.b.land {
            if kind == "leap" {
                ai.tac_dir = None;
                ai.moving = false;
            }
            if tf.is_some() && kind == "charge" {
                return self.begin_dash(ai, cx, b0, now, cooled);
            }
            ai.io.blow_landed_at = Some(now);
            let arrived = kind != "leap" || {
                let ahead = b0.b.ahead.unwrap_or(f64::NAN);
                m::hypot2(
                    ai.feet[0] - (b0.b.origin[0] + m::sin(b0.b.yaw) * ahead),
                    ai.feet[2] - (b0.b.origin[2] + m::cos(b0.b.yaw) * ahead),
                ) <= tells::blow("leap").unwrap().r
            };
            if let Some(tf) = tf {
                let verdict = arrived && b0.hits(tf[0], tf[2]);
                let judged = self.judged_here(ai, key);
                return self.resolve_landing(ai, cx, b0, verdict, now, cooled, at_me, judged);
            }
            clear_blow_state(&mut ai.io);
            drop_swing(&mut ai.io);
            let s = ai.tac.as_mut().unwrap();
            s.blow_ready = cooled;
            s.state = "engage".into();
            s.blow = None;
            ai.io.strike = Some(true);
            return false;
        }
        ai.io.strike = Some(false);
        ai.io.shoot = Some(false);
        ai.moving = false;
        true
    }

    #[allow(clippy::too_many_arguments)]
    fn resolve_landing(
        &mut self,
        ai: &mut EnemyAi,
        cx: &mut Cx,
        b: TBlow,
        verdict: bool,
        now: f64,
        cooled: f64,
        at_me: bool,
        judged: bool,
    ) -> bool {
        ai.io.blow_landed_at = Some(now);
        ai.tac.as_mut().unwrap().landed = Some(Landed { kind: b.b.kind.clone(), n: b.n, at: now });
        ai.io.blow_verdict = if judged { Some(verdict) } else { None };
        ai.io.blow_mult = if judged { Some(b.b.mult) } else { None };
        ai.io.blow_at = Some(now);
        ai.io.blow_swing = true;
        ai.io.blow_for = if judged { Some(b.key.unwrap_or_else(|| Self::target_key(ai))) } else { None };
        ai.io.blow_fx =
            (at_me && verdict).then(|| BlowFx { kind: b.b.kind.clone(), iron: b.b.guard == "iron", at: now });
        ai.io.blow_hold = Hold::None;
        let s = ai.tac.as_mut().unwrap();
        s.blow_ready = cooled;
        s.blow = None;
        let v = cx.host.vitals().cloned();
        let tell = v.as_ref().map(|e| &e.tell);
        let shapes: Vec<&str> = match v.as_ref() {
            Some(e) => {
                tells::blow_shapes_of(e.mobile_type, tell).into_iter().filter(|k| !GAP_CLOSERS.contains(k)).collect()
            }
            None => Vec::new(),
        };
        let kind = b.b.kind.as_str();
        if !GAP_CLOSERS.contains(&kind)
            && b.chain < tells::chain_max(tell)
            && tells::chains(tells::blow_family(v.as_ref().map_or(-1, |e| e.mobile_type)), tell, &shapes)
            && self.rand() < tells::CHAIN_CHANCE
        {
            if let Some(next) = tells::chain_shape(kind, &shapes) {
                let chain_at = now + tells::CHAIN_GAP;
                let ck = b.key.unwrap_or_else(|| Self::target_key(ai));
                let s = ai.tac.as_mut().unwrap();
                s.state = "chain".into();
                s.chain_at = chain_at;
                s.chain_shape = next.into();
                s.chain_n = b.chain + 1.0;
                s.chain_key = Some(ck);
                if let Some(lb) = self.blows.live_mut(ai.id) {
                    lb.chain_until = Some(chain_at + 0.2);
                }
                ai.io.strike = Some(false);
                ai.io.shoot = Some(false);
                ai.moving = false;
                return true;
            }
        }
        if !verdict {
            let k = b.key.unwrap_or_else(|| Self::target_key(ai));
            let tfo = self.target_feet(ai, v.as_ref(), k);
            let perfect = b.late_in == Some(true) && !tfo.is_some_and(|t| b.hits(t[0], t[2]));
            begin_overreach(ai, cx, &b, now, perfect, at_me);
            return true;
        }
        ai.tac.as_mut().unwrap().state = "engage".into();
        ai.io.strike = Some(true);
        false
    }

    /// `blowPool(ai, ent, dist, near, dx, dz)`: the shapes this foe may wind up from here.
    #[allow(clippy::too_many_arguments)]
    pub fn blow_pool(
        &self,
        ai: &EnemyAi,
        cx: &Cx,
        ent: Option<&Vitals>,
        dist: f64,
        near: bool,
        dx: f64,
        dz: f64,
    ) -> Vec<&'static str> {
        let all = match ent {
            Some(e) if dfo_actors::ai::foe_blows::throws_blows(e.level, e.mobile_type, &e.tell) => {
                tells::blow_shapes_of(e.mobile_type, Some(&e.tell))
            }
            _ => Vec::new(),
        };
        if near {
            all.into_iter().filter(|k| !GAP_CLOSERS.contains(k)).collect()
        } else {
            all.into_iter().filter(|k| gap_closes(ai, cx, k, dist, dx, dz, ent)).collect()
        }
    }

    /// `signatureReaches(ai, ent, kind, dist, near, dx, dz)`.
    #[allow(clippy::too_many_arguments)]
    pub fn signature_reaches(
        &self,
        ai: &EnemyAi,
        cx: &Cx,
        ent: Option<&Vitals>,
        kind: &str,
        dist: f64,
        near: bool,
        dx: f64,
        dz: f64,
    ) -> bool {
        if GAP_CLOSERS.contains(&kind) {
            return !near && gap_closes(ai, cx, kind, dist, dx, dz, ent);
        }
        if kind == "pyre" {
            return dist <= tells::blow("pyre").unwrap().range && ai.in_sight && Self::target_key(ai) == Key::Local;
        }
        near
    }

    fn leap_step(&mut self, ai: &mut EnemyAi, cx: &mut Cx) -> bool {
        let now = self.clock.now();
        let b = ai.tac.as_mut().unwrap().blow.as_mut().unwrap();
        let ahead = b.b.ahead.unwrap_or(f64::NAN);
        let (tx, tz) = (b.b.origin[0] + m::sin(b.b.yaw) * ahead, b.b.origin[2] + m::cos(b.b.yaw) * ahead);
        let (dx, dz) = (tx - ai.feet[0], tz - ai.feet[2]);
        let d = m::hypot2(dx, dz);
        let left = m::max(1.0 / 16.0, b.b.land - now);
        if !b.jumping {
            b.jumping = true;
            ai.vel_y = (GRAVITY * tells::blow("leap").unwrap().arc) / 2.0;
        }
        if d < 0.05 {
            ai.tac_dir = None;
            ai.moving = false;
            return true;
        }
        ai.tac_dir = Some([dx / d, dz / d]);
        ai.tac_speed = m::min(d / left, 40.0) / m::max(0.1, ai.speed(cx.host));
        ai.moving = true;
        ai.io.strike = Some(false);
        ai.io.shoot = Some(false);
        true
    }

    fn begin_dash(&mut self, ai: &mut EnemyAi, cx: &mut Cx, b: TBlow, now: f64, cooled: f64) -> bool {
        let p = tells::blow("charge").unwrap();
        let until = now + p.cross;
        if let Some(lb) = self.blows.live_mut(ai.id) {
            lb.dash_until = Some(until + 0.1);
        }
        let s = ai.tac.as_mut().unwrap();
        s.state = "dash".into();
        s.landed = Some(Landed { kind: b.b.kind.clone(), n: b.n, at: now });
        let yaw = b.b.yaw;
        s.dash = Some(Dash { blow: b, until, head: [ai.feet[0], ai.feet[2]], cooled });
        dash_step(ai, cx, yaw)
    }

    fn dash_turn(&mut self, ai: &mut EnemyAi, cx: &mut Cx, now: f64, skipped: bool) -> bool {
        let Some(d) = ai.tac.as_ref().unwrap().dash.clone() else {
            ai.tac.as_mut().unwrap().state = "engage".into();
            return false;
        };
        let key = Self::target_key(ai);
        if skipped || !ai.can_act || ai.hurt_knock || ai.knockback_speed > 0.0 || d.blow.key.is_some_and(|k| k != key) {
            self.break_inner(ai, cx);
            return false;
        }
        let h = [ai.feet[0], ai.feet[2]];
        let v = cx.host.vitals().cloned();
        let tf = self.target_feet(ai, v.as_ref(), key);
        let half_w = tells::blow("charge").unwrap().half_w;
        let hit = tf.is_some_and(|tf| seg_dist(tf[0], tf[2], d.head[0], d.head[1], h[0], h[1]) <= half_w);
        ai.tac.as_mut().unwrap().dash.as_mut().unwrap().head = h;
        if hit || now >= d.until || ai.tac_blocked {
            ai.tac_blocked = false;
            ai.tac_dir = None;
            ai.moving = false;
            ai.tac.as_mut().unwrap().dash = None;
            if tf.is_none() {
                clear_blow_state(&mut ai.io);
                drop_swing(&mut ai.io);
                let s = ai.tac.as_mut().unwrap();
                s.blow_ready = d.cooled;
                s.state = "engage".into();
                ai.io.blow_landed_at = Some(now);
                return false;
            }
            let at_me = self.me.is_some() && key == Key::Local;
            let judged = self.judged_here(ai, key);
            return self.resolve_landing(ai, cx, d.blow, hit, now, d.cooled, at_me, judged);
        }
        dash_step(ai, cx, d.blow.b.yaw)
    }

    #[allow(clippy::too_many_arguments)]
    fn hold_ring(
        &mut self,
        ai: &mut EnemyAi,
        ux: f64,
        uz: f64,
        dist: f64,
        ring: f64,
        now: f64,
        dx: f64,
        dz: f64,
    ) -> bool {
        let s = ai.tac.as_mut().unwrap();
        if dist < ring - tk::RING_SLACK && now < s.back_until {
            if s.state == "backoff" {
                return walk_away(ai, -ux, -uz, tk::STEP_SPEED);
            }
            ai.yaw = turn_toward(ai.yaw, dx, dz);
            ai.tac_dir = Some([-ux, -uz]);
            ai.tac_speed = tk::STEP_SPEED;
            ai.moving = true;
            return true;
        }
        ai.yaw = turn_toward(ai.yaw, dx, dz);
        if dist > ring + tk::RING_SLACK {
            return false;
        }
        if dist < ring - tk::RING_SLACK {
            ai.moving = false;
            return true;
        }
        let s = ai.tac.as_mut().unwrap();
        s.slot += tk::SLOT_TURN * 0.0625;
        let here = m::atan2(-ux, -uz);
        let mut d = s.slot - here;
        d = m::atan2(m::sin(d), m::cos(d));
        if d.abs() < 0.2 {
            ai.moving = false;
            return true;
        }
        let side = if d > 0.0 { 1.0 } else { -1.0 };
        ai.tac_dir = Some([side * -uz, side * ux]);
        ai.tac_speed = tk::CIRCLE_SPEED;
        ai.moving = true;
        true
    }

    fn back_turned_on(&self, ai: &EnemyAi) -> bool {
        let me = self.me.unwrap();
        let (vx, vz) = (ai.feet[0] - me.feet[0], ai.feet[2] - me.feet[2]);
        let l = nz(m::hypot2(vx, vz));
        let dot = (vx / l) * me.fx + (vz / l) * me.fz;
        dot < m::cos((tk::BACK_TURNED_DEG * std::f64::consts::PI) / 180.0)
    }
}

impl Brain for TacticsBrain {
    fn now(&self) -> f64 {
        self.clock.now()
    }
    fn step(&mut self, ai: &mut EnemyAi, cx: &mut Cx, dx: f64, dz: f64) -> bool {
        self.tactics_step(ai, cx, dx, dz)
    }
    fn break_windup(&mut self, ai: &mut EnemyAi, cx: &mut Cx) -> bool {
        self.break_inner(ai, cx)
    }
}

fn nz(l: f64) -> f64 {
    if l == 0.0 || l.is_nan() {
        1.0
    } else {
        l
    }
}

fn fit(b: &mut Blow, c: &Collider) {
    fit_blow_to_ground(b, &|o, md| Some(c.surface_hit(o, DOWN, md, false).dist));
}

fn clear_blow_state(io: &mut TacIo) {
    io.blow_verdict = None;
    io.blow_mult = None;
    io.blow_swing = false;
    io.blow_for = None;
}

fn drop_swing(io: &mut TacIo) {
    io.blow_hold = Hold::Cancel;
    io.blow_wind = false;
}

fn end_overreach(ai: &mut EnemyAi, cx: &mut Cx) {
    ai.overreach_until = 0.0;
    if let Some(e) = cx.host.vitals() {
        e.overreach_until = Some(0.0);
    }
    if ai.io.blow_hold == Hold::Spent {
        drop_swing(&mut ai.io);
    }
}

fn stagger(ai: &mut EnemyAi, cx: &mut Cx, weight: f64, now: f64) -> &'static str {
    let s = ai.tac.as_mut().unwrap();
    s.state = "staggered".into();
    s.until = now + tells::stagger_seconds(weight);
    s.stagger_ready = s.until + tells::STAGGER_IMMUNE;
    ai.stagger_until = s.until;
    let until = s.until;
    if let Some(e) = cx.host.vitals() {
        e.stagger_until = Some(until);
    }
    "stagger"
}

fn begin_overreach(ai: &mut EnemyAi, cx: &mut Cx, b: &TBlow, now: f64, perfect: bool, at_me: bool) {
    let s = ai.tac.as_mut().unwrap();
    s.state = "overreach".into();
    s.until = now + tells::punish_seconds(&b.b.kind, b.b.guard, perfect);
    ai.overreach_until = s.until;
    let until = s.until;
    let has_ent = if let Some(e) = cx.host.vitals() {
        e.overreach_until = Some(until);
        true
    } else {
        false
    };
    ai.io.blow_hold = Hold::Spent;
    if perfect && at_me {
        ai.io.perfect_at = Some(now);
    }
    if at_me && has_ent {
        let e = cx.host.vitals().unwrap();
        e.feud_dodged += 1;
        if perfect {
            e.feud_perfect += 1;
        }
    }
    ai.io.strike = Some(false);
    ai.io.shoot = Some(false);
    ai.moving = false;
}

fn walk_away(ai: &mut EnemyAi, wx: f64, wz: f64, speed: f64) -> bool {
    ai.yaw = turn_toward(ai.yaw, wx, wz);
    let mut d = m::atan2(wx, wz) - ai.yaw;
    d = m::atan2(m::sin(d), m::cos(d));
    if d.abs() > (tk::WALK_FACE_DEG * std::f64::consts::PI) / 180.0 {
        ai.moving = false;
        return true;
    }
    ai.tac_dir = Some([wx, wz]);
    ai.tac_speed = speed;
    ai.moving = true;
    true
}

fn dash_step(ai: &mut EnemyAi, cx: &mut Cx, yaw: f64) -> bool {
    let p = tells::blow("charge").unwrap();
    ai.tac_dir = Some([m::sin(yaw), m::cos(yaw)]);
    ai.tac_speed = p.len / p.cross / m::max(0.1, ai.speed(cx.host));
    ai.moving = true;
    ai.io.strike = Some(false);
    ai.io.shoot = Some(false);
    true
}

/// `staggeredNow(ent, now)`: is this entity staggered on the brain's clock?
pub fn staggered_now(ent: Option<&Vitals>, now: f64) -> bool {
    ent.and_then(|e| e.stagger_until).is_some_and(|u| u.is_finite() && now < u)
}

/// `overreachedNow(ent, now)`: is this entity overreached on the brain's clock?
pub fn overreached_now(ent: Option<&Vitals>, now: f64) -> bool {
    ent.and_then(|e| e.overreach_until).is_some_and(|u| u.is_finite() && now < u)
}

/// The two blow-taken mods tactics.js registers ('tell-stagger', 'tell-overreach'), multiplied: what a blow on
/// `target` is worth more while it is staggered or overreached.
pub fn tell_taken_mult(target: Option<&Vitals>, now: f64) -> f64 {
    let s = if staggered_now(target, now) { tells::STAGGER_TAKEN } else { 1.0 };
    let o = if overreached_now(target, now) { tells::PUNISH_TAKEN } else { 1.0 };
    s * o
}

/// `aimsShots(ai, ent)`: a class archer of the whole set.
pub fn aims_shots(ai: &EnemyAi, ent: Option<&Vitals>) -> bool {
    ent.is_some_and(|e| {
        tells::whole_set(Some(&e.tell))
            && ai.has_bow_attack
            && dfo_actors::enemy::sounds::is_class_enemy_id(e.mobile_type)
    })
}

/// `gapCloses(ai, kind, dist, dx, dz, ent)`: may a charge or a leap be begun from here?
pub fn gap_closes(ai: &EnemyAi, cx: &Cx, kind: &str, dist: f64, dx: f64, dz: f64, ent: Option<&Vitals>) -> bool {
    if kind != "charge" && kind != "leap" {
        return false;
    }
    let p = tells::blow(kind).unwrap();
    if !(dist >= p.from && dist <= (if kind == "charge" { p.to } else { p.range })) {
        return false;
    }
    if kind == "leap" && ent.is_some_and(|e| e.kind_flying) {
        return false;
    }
    let l = nz(m::hypot2(dx, dz));
    let dir = [dx / l, 0.0, dz / l];
    let from = [ai.feet[0], ai.feet[1] + 0.9, ai.feet[2]];
    let len = if kind == "charge" { m::min(p.len, dist + 1.0) } else { dist };
    let c = cx.collider;
    let wall = c.raycast(from, dir, len, false);
    if wall.is_finite() && wall < len {
        return false;
    }
    if cx.host.cover_distance(from, dir, len, false) < len {
        return false;
    }
    if kind == "leap" {
        let o = [ai.feet[0] + dx, ai.feet[1] + 2.5, ai.feet[2] + dz];
        if !c.surface_hit(o, DOWN, 5.0, false).dist.is_finite() {
            return false;
        }
    }
    true
}

/// The distance from (px, pz) to the segment a-b.
fn seg_dist(px: f64, pz: f64, ax: f64, az: f64, bx: f64, bz: f64) -> f64 {
    let (vx, vz) = (bx - ax, bz - az);
    let l2 = vx * vx + vz * vz;
    let t = if l2 > 0.0 { m::max(0.0, m::min(1.0, ((px - ax) * vx + (pz - az) * vz) / l2)) } else { 0.0 };
    m::hypot2(px - (ax + vx * t), pz - (az + vz * t))
}

/// `turnToward(yaw, dx, dz)`: a fighter squaring up, 0.35 rad a classic tick.
pub fn turn_toward(yaw: f64, dx: f64, dz: f64) -> f64 {
    let want = m::atan2(dx, dz);
    let mut d = want - yaw;
    d = m::atan2(m::sin(d), m::cos(d));
    let step = 0.35;
    yaw + m::max(-step, m::min(step, d))
}
