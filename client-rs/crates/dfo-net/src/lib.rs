//! dfo-net: the client's sessions, as `src/net` runs them - the relay's rooms (`src/net/online.js` OnlineSession), the game
//! server's seat (`src/scenes/gsShadowHost.js`) and the account service (`src/net/accountClient.js`).
//!
//! Each session is a pure state machine (`relay`, `gs`, `account`): every call takes the time, and what it wants done
//! (open a socket, send a frame, ask the service) comes back as effects for a driver. `wire_io` runs the sockets on
//! tokio-tungstenite and `account_io` the service on reqwest. `conformance/net.fixture.mjs` drives the real JS sessions
//! through scripted scenarios; `tests/net_*.rs` hold these machines to every frame and state.

#![forbid(unsafe_code)]

pub mod account;
pub mod account_io;
pub mod account_routes;
// realmSaves.js createRealmSession: the playing tab's checkpoints.
pub mod acts;
pub mod backoff;
pub mod chat_log;
pub mod chat_safety;
pub mod foe_feed;
pub mod gate;
pub mod gate_feed;
pub mod grant_law;
pub mod gs;
pub mod gs_feed;
pub mod gs_hosts;
pub mod guild_view;
pub mod haul_cards;
pub mod hud_events;
pub mod identity;
pub mod intent;
pub mod item_icons;
pub mod js;
pub mod pane_feed;
pub mod poi_feed;
pub mod prof_ground;
pub mod realm_acts;
pub mod realm_saves;
pub mod realm_session;
pub mod relay;
pub mod rooms;
pub mod scene_feed;
pub mod seat_feed;
pub mod section_feed;
pub mod sky;
pub mod smooth;
pub mod social_book;
pub mod step_say;
pub mod ui;
pub mod wave;
// pkg-winrows-netrows
pub mod win_feed;
// pkg-winrows-netrows2
pub mod win_answers;
// pkg-winrows-netrows3
pub mod roll_tracker;
// pkg-winrows-wsscene
pub mod scene_words;
pub mod window_fields;
pub mod wire_io;
pub mod world_publish;
