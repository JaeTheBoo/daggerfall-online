//! The bake's global half kept on disk (src/world/deepWater/deepWatersBakeCache.js keeps it in IndexedDB): seconds of
//! work whose answer is the same every time its inputs are. The file is derived from the player's ARENA2, so it lives
//! in the user's cache, never in the repo. A file that cannot be read is a miss, never an error.

use std::path::PathBuf;

use super::bake::{GlobalBake, MAP_H, MAP_W};

/// BAKE_GENERATOR_VERSION: bumped by hand whenever the bake's rules change shape.
pub const BAKE_GENERATOR_VERSION: u32 = 5;
const MAGIC: &[u8; 4] = b"DWGB";

/// 32-bit FNV-1a over bytes: the key of the WOODS.WLD bytes the bake read (after the boot's smoothing).
pub fn fnv1a(bytes: &[u8]) -> u32 {
    bytes.iter().fold(0x811c9dc5u32, |h, &b| (h ^ b as u32).wrapping_mul(0x01000193))
}

/// The cache's file for a key: $XDG_CACHE_HOME/dfo/, else ~/.cache/dfo/.
pub fn cache_path(woods_hash: u32, rects_hash: u32) -> PathBuf {
    let cache = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))
        .unwrap_or_else(|| PathBuf::from(".cache"));
    cache.join("dfo").join(format!("dwbake-v{BAKE_GENERATOR_VERSION}-{woods_hash:08x}-{rects_hash:08x}.bin"))
}

fn encode(g: &GlobalBake) -> Vec<u8> {
    let mut out = MAGIC.to_vec();
    for n in [g.state.len(), g.partial_index.len()].iter().chain(&g.stats) {
        out.extend_from_slice(&(*n as u32).to_le_bytes());
    }
    out.extend_from_slice(&g.state);
    out.extend_from_slice(&g.classes);
    for i in &g.partial_index {
        out.extend_from_slice(&i.to_le_bytes());
    }
    out.extend_from_slice(&g.partial_bits);
    out
}

fn decode(b: &[u8]) -> Option<GlobalBake> {
    let word = |k: usize| -> Option<usize> {
        Some(u32::from_le_bytes(b.get(4 + k * 4..8 + k * 4)?.try_into().ok()?) as usize)
    };
    if b.get(..4)? != MAGIC {
        return None;
    }
    let (n, p) = (word(0)?, word(1)?);
    let stats = [word(2)?, word(3)?, word(4)?, word(5)?];
    let mut at = 28;
    let mut take = |len: usize| -> Option<&[u8]> {
        let s = b.get(at..at + len)?;
        at += len;
        Some(s)
    };
    let state = take(n)?.to_vec();
    let classes = take(n)?.to_vec();
    let partial_index: Vec<i32> = take(p * 4)?.chunks(4).map(|c| i32::from_le_bytes(c.try_into().unwrap())).collect();
    let partial_bits = take(p * 8)?.to_vec();
    // A framed file of another map size or a torn write is a miss, not a panic in the bake.
    let ok = at == b.len()
        && n == (MAP_W * MAP_H) as usize
        && state.iter().chain(&classes).all(|&v| v <= 2)
        && state.iter().filter(|&&v| v == 2).count() == p
        && partial_index.iter().all(|&i: &i32| state.get(i as usize) == Some(&2));
    ok.then_some(GlobalBake { state, partial_index, partial_bits, classes, stats })
}

/// cachedBake: a hit returns the kept record; a miss builds, keeps (best effort) and returns.
pub fn cached_global(woods_hash: u32, rects_hash: u32, build: impl FnOnce() -> GlobalBake) -> GlobalBake {
    let path = cache_path(woods_hash, rects_hash);
    if let Some(g) = std::fs::read(&path).ok().and_then(|b| decode(&b)) {
        return g;
    }
    let g = build();
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(&path, encode(&g));
    g
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_record_round_trips_and_a_bad_file_is_a_miss() {
        let n = (MAP_W * MAP_H) as usize;
        let (mut state, mut classes) = (vec![0; n], vec![0; n]);
        state[1] = 1;
        state[2] = 2;
        classes[1] = 1;
        classes[2] = 2;
        let g = GlobalBake {
            state,
            partial_index: vec![2],
            partial_bits: vec![1, 2, 3, 4, 5, 6, 7, 8],
            classes,
            stats: [1, 1, 2, 1],
        };
        let b = encode(&g);
        assert_eq!(decode(&b), Some(g.clone()));
        assert_eq!(decode(&b[..b.len() - 1]), None);
        let mut bad = g.clone();
        bad.partial_index = vec![3];
        assert_eq!(decode(&encode(&bad)), None, "a partial index on a non-partial pixel");
        let mut small = g;
        small.state.truncate(4);
        small.classes.truncate(4);
        assert_eq!(decode(&encode(&small)), None, "another map size");
    }
}
