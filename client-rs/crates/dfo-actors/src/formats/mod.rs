//! Byte formats the client reads and writes: `lz4` (UnityFS blocks) and `deflate` (raw deflate both ways).

pub mod deflate;
pub mod lz4;
