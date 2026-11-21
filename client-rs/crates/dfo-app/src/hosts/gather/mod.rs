//! The gathering and professions hosts (src/scenes/professionsHost.js, gatherHost.js and its kinds herbHost.js,
//! mineHost.js, treeHost.js, huntHost.js, fishHost.js), stood in the client: the node under the crosshair and its
//! prompt, the act a press starts, its harvest asked of the account service and the answer said. Each kind's rules are
//! the ported rules crates' (the act machines, the plans' law); a rule nobody has ported is named in a host's
//! `UNPORTED` row as the JS `file:function` it lives in, and never decided here: the service counts every harvest.
//!
//! The rows the hosts read beyond the [`dfo_intent::WorldSource`] come through [`feed::GatherRows`], a reader whose
//! every method answers None (or nothing) until a source fills it: with nothing fed the professions stay shut.

pub mod feed;
pub mod fish;
#[allow(clippy::module_inception)]
pub mod gather;
pub mod haul;
pub mod herb;
pub mod hunt;
pub mod mine;
pub mod professions;
pub mod tree;

use dfo_hosts::land::gather_host::Pointer;
use dfo_intent::Intent;
use dfo_ui_systems::professions::hud::Prompt;

use feed::GatherRows;
use haul::Card;

/// One frame as the gathering hosts read it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GatherFrame {
    pub dt: f64,
    /// The page clock and the wall clock, ms.
    pub now_ms: f64,
    pub wall_ms: f64,
    /// The eye and the look's direction (scene metres).
    pub eye: [f64; 3],
    pub fwd: [f64; 3],
    /// The view, degrees (yaw, pitch), as `aimAt` reads it.
    pub view: (f64, f64),
    pub feet: [f64; 3],
    /// The world is live under the player: walking, nothing over it (`active()`).
    pub live: bool,
}

/// The keys the act reads (professionsHost.js `input`): Interact held, a strike (the swing's or the activation's
/// press), the act choice key, and E pressed this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GatherInput {
    pub held: bool,
    pub attack: bool,
    pub choice: bool,
    pub press: bool,
    /// A row of the open list picked (its 0-based place), or the list let go (`Some(usize::MAX)`).
    pub pick: Option<usize>,
}

/// What the gathering hosts hand the client this frame.
#[derive(Default)]
pub struct GatherOut {
    /// The professions HUD's toasts: (line, kept longer).
    pub toasts: Vec<(String, bool)>,
    /// A rank's banner.
    pub banner: Option<String>,
    /// The haul cards for the pickup feed.
    pub cards: Vec<Card>,
    /// The prompt at the node under the crosshair.
    pub prompt: Option<Prompt>,
    /// The day's chip: the profession last worked.
    pub chip: Option<String>,
    /// The act's meter: its progress and the key it says to hold.
    pub meter: Option<(f64, String)>,
    /// What the act needs of the mouse.
    pub pointer: Option<Pointer>,
    /// Requests for the world (a harvest).
    pub intents: Vec<Intent>,
    /// The E press was the host's.
    pub took: bool,
    /// The pose's gathering fields for the peers (`ga`, `gb`, `gm`: peerGather.js `fields`).
    pub pose: dfo_rulesq::gather_pose::PoseFields,
    /// The tool a completed act wore by one (foragingInstall.js `wearForagingTool`), by template: the client wears it
    /// on the save it checkpoints.
    pub wore: Option<i64>,
    /// The node's rows as an open list (`deps.choose`): each row's words, picked by its number.
    pub menu: Vec<String>,
}

impl GatherOut {
    pub fn toast(&mut self, text: &str, keep: bool) {
        self.toasts.push((text.to_string(), keep));
    }
}

/// The gathering hosts of one page, made once.
#[derive(Default)]
pub struct GatherHosts {
    pub gather: gather::GatherHost,
}

impl GatherHosts {
    pub fn new() -> GatherHosts {
        GatherHosts::default()
    }

    /// One frame: the gathering host's answers, act and target.
    pub fn step(&mut self, f: &GatherFrame, rows: &dyn GatherRows, input: &GatherInput) -> GatherOut {
        self.gather.frame(f, rows, input)
    }

    /// Every host's rule that waits on a port, as (host, JS `file:function`).
    pub fn unported() -> Vec<(&'static str, &'static str)> {
        [
            gather::UNPORTED,
            herb::UNPORTED,
            mine::UNPORTED,
            tree::UNPORTED,
            hunt::UNPORTED,
            fish::UNPORTED,
            professions::UNPORTED,
        ]
        .into_iter()
        .flatten()
        .copied()
        .collect()
    }
}
