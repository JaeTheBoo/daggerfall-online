//! dfo-net: the client's sessions, as `src/net` runs them - the relay's rooms (`online.js` OnlineSession), the game
//! server's seat (`scenes/gsShadowHost.js`) and the account service (`accountClient.js`).
//!
//! Each session is a pure state machine (`relay`, `gs`, `account`): every call takes the time, and what it wants done
//! (open a socket, send a frame, ask the service) comes back as effects for a driver. The drivers (`relay_io`,
//! `gs_io`, `account_io`) run them on tokio, tokio-tungstenite and reqwest. `conformance/net.fixture.mjs` drives the
//! real JS sessions through scripted scenarios; `tests/net.rs` holds these machines to every frame and state.

#![forbid(unsafe_code)]

pub mod backoff;
pub mod gate;
pub mod gs;
pub mod js;
pub mod relay;
pub mod rooms;
pub mod wave;
