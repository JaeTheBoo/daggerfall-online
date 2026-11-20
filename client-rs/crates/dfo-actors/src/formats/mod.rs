//! Byte formats the client reads and writes: `lz4` (UnityFS blocks), `deflate` (raw deflate both ways) and the
//! classic save's readers (`save_vars`, `save_tree`, `save_games`) and a mod's world data (`world_data`).

pub mod deflate;
pub mod lz4;
pub mod save_games;
pub mod save_tree;
pub mod save_vars;
pub mod world_data;
