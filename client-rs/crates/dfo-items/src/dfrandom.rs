//! Classic Daggerfall's random number generator (`src/formats/dfRandom.js`, Daggerfall Unity's DFRandom.cs): the draws
//! the asset readers leave to the rules crates. Here a book file's price (formats/bookFile.js: seeded with the file's
//! first four bytes, 300 to 800 inclusive). The JS keeps one module-wide state; here each draw sequence owns its own.

/// The generator's state: only its low 32 bits are ever observable, so a `u32` is exact.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DfRandom {
    next: u32,
}

impl Default for DfRandom {
    /// The JS module's first state.
    fn default() -> Self {
        DfRandom { next: 1 }
    }
}

impl DfRandom {
    /// `srand(seed)`: a seed read through `uint`, as C# casts a negative one.
    pub fn new(seed: u32) -> Self {
        DfRandom { next: seed }
    }

    /// `getSeed()`.
    pub fn seed(&self) -> u32 {
        self.next
    }

    /// `setSeed(seed)`.
    pub fn set_seed(&mut self, seed: u32) {
        self.next = seed;
    }

    /// `bumpSeed(delta)`: `DFRandom.Seed += delta`, wrapping.
    pub fn bump_seed(&mut self, delta: i32) {
        self.next = self.next.wrapping_add(delta as u32);
    }

    /// `rand()`: the next value in `[0, 0x7FFF]`.
    pub fn rand(&mut self) -> i64 {
        self.next = self.next.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        ((self.next >> 16) & 0x7fff) as i64
    }

    /// `randomRangeInclusive(min, max)`: the verbatim modulo form; `None` where the range is empty (JS's `NaN`).
    pub fn range_inclusive(&mut self, min: i64, max: i64) -> Option<i64> {
        let r = self.rand();
        let span = max - min + 1;
        (span != 0).then(|| r % span + min)
    }

    /// `randomRange(min, max)`: the exclusive upper form.
    pub fn range(&mut self, min: i64, max: i64) -> Option<i64> {
        let r = self.rand();
        let span = max - min;
        (span != 0).then(|| r % span + min)
    }
}

/// A classic book file's price: DFRandom seeded with the file's first four bytes (little-endian), 300 to 800.
pub fn book_file_price(first_four_bytes: u32) -> i64 {
    DfRandom::new(first_four_bytes)
        .range_inclusive(300, 800)
        .unwrap_or(300)
}

/// A BOOK file's price as `BookFile.load` reads it: the header's own, or the classic law's for a file named `BOK...`
/// (any case); `None` for a file too short to open (the header and its page offsets).
pub fn book_price_of_file(name: &str, bytes: &[u8]) -> Option<i64> {
    const HEADER: usize = 236;
    let u32_at = |at: usize| {
        bytes
            .get(at..at + 4)
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    };
    let pages = bytes
        .get(234..236)
        .map(|b| u16::from_le_bytes([b[0], b[1]]) as usize)?;
    if bytes.len() < HEADER + 4 * pages {
        return None;
    }
    if name.get(..3).is_some_and(|p| p.eq_ignore_ascii_case("BOK")) {
        return u32_at(0).map(book_file_price);
    }
    u32_at(224).map(i64::from)
}
