//! The regulars' game on the cloth (src/world/card/cardScene.js through createCardTableDraw, worldModes.js
//! cardSceneFor and cardGameFrame): the session's events thrown as card and chip bodies, and each frame's picture put
//! on the renderer as keyed meshes over the table's top.

use dfo_arena::card::session::{SessionEvent, SessionView};
use dfo_render::movers::{MeshView, ViewOf};
use dfo_render::{Gpu, MeshData, MeshDraw, Renderer, TexKey};
use dfo_scene::cards::scene::{table_places, CardScene, Event, HandSeat, Picture, SeatAt, View, ViewSeat};
use dfo_scene::cards::table_draw::{
    atlas_picture, card_table_draws, Body, CardPose, CardTableMeshes, ChipPose, CARD_ARCHIVE, CARD_RECORD,
};
use dfo_scene::cards::tables::{Frame, Seat};

/// The cloth's mesh keys: their own range beside the other hosts'.
const KEY_BASE: u64 = 0xCA7D_0000_0000;
/// The bodies: the 52 faces, the back, then the chips.
const BACK: u64 = 52;

/// cardSceneFor: the session's seats round the table - the player in his chair, each regular in the free chair the
/// session's order gives him; None where a seat has no chair.
pub fn scene_for(
    frame: &Frame,
    chairs: &[Seat],
    seat_of: &[usize],
    player_seat: usize,
    seed: u32,
) -> Option<CardScene> {
    if seat_of.iter().any(|k| *k >= chairs.len()) {
        return None;
    }
    let at: Vec<SeatAt> = chairs.iter().map(|s| SeatAt { feet: s.feet, yaw: s.yaw }).collect();
    Some(CardScene::new(table_places(frame, &at, seat_of), player_seat, seed))
}

/// A session event as the cloth reads it (cardScene.js onEvent's cases); None for the rest.
pub fn event_of(e: &SessionEvent) -> Option<Event> {
    Some(match e {
        SessionEvent::Hand { hand, button, seats, at } => {
            Event::Hand { at_ms: *at, hand: i64::from(*hand), button: *button, seats: seats.clone(), seed: None }
        }
        SessionEvent::Act { seat, kind, paid, at, .. } => {
            Event::Act { at_ms: *at, seat: *seat, paid: *paid as f64, fold: kind == "fold" }
        }
        SessionEvent::Street { board, at, .. } => {
            Event::Street { at_ms: *at, board: board.iter().map(|c| i32::from(*c)).collect() }
        }
        SessionEvent::Showdown(s) => Event::Showdown {
            at_ms: s.at.unwrap_or(0.0),
            seats: s.seats.clone(),
            holes: s
                .holes
                .iter()
                .map(|h| h.as_ref().filter(|h| h.len() == 2).map(|h| [i32::from(h[0]), i32::from(h[1])]))
                .collect(),
            shown: s.result.shown,
            pot: s.result.pots.iter().map(|p| p.amount as f64).sum(),
            payouts: s.result.payouts.iter().map(|p| *p as f64).collect(),
        },
        _ => return None,
    })
}

/// cardHoleOf: a seat's r-th hole card where the view shows it, else -1.
pub fn hole_of(v: &SessionView, seat: usize, r: usize) -> i32 {
    let i = v.hand_seats.iter().position(|s| *s == seat);
    let hole = i.and_then(|i| v.hand.as_ref()?.seats.get(i)?.hole.as_ref()?.get(r).copied());
    hole.map_or(-1, i32::from)
}

/// The session's view as the cloth reads its stacks and bets.
pub fn view_of(v: &SessionView) -> View {
    View {
        seats: v.seats.iter().map(|s| ViewSeat { stack: s.stack as f64, gone: s.gone }).collect(),
        hand_seats: v.hand_seats.clone(),
        hand: v.hand.as_ref().map(|h| {
            h.seats
                .iter()
                .map(|s| HandSeat { stack: s.stack as f64, bet: s.bet as f64, total: s.total as f64 })
                .collect()
        }),
    }
}

/// createCardTableDraw: the atlas and the bodies put on the renderer once, and each picture's draws as views.
#[derive(Default)]
pub struct ClothDraw {
    put: bool,
}

impl ClothDraw {
    /// The picture's bodies as views; the atlas and the meshes go up the first time.
    pub fn views(&mut self, gpu: &Gpu, r: &mut Renderer, p: &Picture) -> Result<Vec<MeshView>, String> {
        let tex = TexKey::new(CARD_ARCHIVE as u16, CARD_RECORD as u16, 0);
        if !self.put {
            if !r.has_texture(tex) {
                let a = atlas_picture();
                r.add_texture(gpu, tex, a.width as u32, a.height as u32, &a.rgba, None);
            }
            let meshes = CardTableMeshes::new();
            let bodies = meshes.faces.iter().chain([&meshes.back]).chain(meshes.chips.iter());
            for (i, m) in bodies.enumerate() {
                let draws: Vec<MeshDraw> = m
                    .draws
                    .iter()
                    .map(|d| MeshDraw { first_index: d.start_index, index_count: d.index_count, texture: tex })
                    .collect();
                let md = MeshData {
                    positions: m.positions.clone(),
                    normals: m.normals.clone(),
                    uvs: m.uvs.clone(),
                    indices: m.indices.clone(),
                    draws,
                    model: dfo_render::IDENTITY,
                };
                r.put_mesh(gpu, KEY_BASE + i as u64, &md)?;
            }
            self.put = true;
        }
        Ok(draws_of(p)
            .into_iter()
            .map(|(b, m)| {
                let k = match b {
                    Body::Face(c) => u64::from(c),
                    Body::Back => BACK,
                    Body::Chip(i) => BACK + 1 + u64::from(i),
                };
                MeshView { mesh: ViewOf::Keyed(KEY_BASE + k), model: Some(m), ranges: None, keep: 1.0 }
            })
            .collect())
    }
}

/// The picture's draws (createCardTableDraw's draw over cardScene's poses).
pub fn draws_of(p: &Picture) -> Vec<(Body, dfo_scene::mat::Mat4)> {
    let cards: Vec<CardPose> = p
        .cards
        .iter()
        .map(|c| CardPose {
            card: (c.card >= 0).then_some(i64::from(c.card)),
            matrix: None,
            pos: c.pos,
            yaw: c.yaw,
            roll: c.roll,
        })
        .collect();
    let chips: Vec<ChipPose> = p.chips.iter().map(|c| ChipPose { value: c.value, pos: c.pos }).collect();
    card_table_draws(&cards, &chips)
}
