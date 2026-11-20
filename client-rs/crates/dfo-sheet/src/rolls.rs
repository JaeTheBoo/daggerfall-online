//! Seeded dice (src/systems/seededRolls.js): one stream per name, the same on the page and on the server's judge,
//! so a level's health roll can be shown before the player confirms.

/// `hashStream(str)`: a 32-bit stream seeded from a string's UTF-16 code units.
struct HashStream(u32);

impl HashStream {
    fn new(s: &str) -> HashStream {
        let units: Vec<u16> = s.encode_utf16().collect();
        let mut h = 1779033703u32 ^ units.len() as u32;
        for u in units {
            h = (h ^ u as u32).wrapping_mul(3432918353);
            h = h.rotate_left(13);
        }
        HashStream(h)
    }

    fn next(&mut self) -> u32 {
        let mut h = self.0;
        h = (h ^ (h >> 16)).wrapping_mul(2246822507);
        h = (h ^ (h >> 13)).wrapping_mul(3266489909);
        h ^= h >> 16;
        self.0 = h;
        h
    }
}

/// `seededRolls(name)`: dice in 0..1, the sfc32 generator seeded from the name, its first 12 values dropped.
#[derive(Clone, Debug)]
pub struct SeededRolls {
    a: u32,
    b: u32,
    c: u32,
    d: u32,
}

impl SeededRolls {
    /// The stream for `name`.
    pub fn new(name: &str) -> SeededRolls {
        let mut h = HashStream::new(name);
        let mut r = SeededRolls {
            a: h.next(),
            b: h.next(),
            c: h.next(),
            d: h.next(),
        };
        for _ in 0..12 {
            r.next_roll();
        }
        r
    }

    /// The next roll, in 0..1.
    pub fn next_roll(&mut self) -> f64 {
        let t = self.a.wrapping_add(self.b);
        self.a = self.b ^ (self.b >> 9);
        self.b = self.c.wrapping_add(self.c << 3);
        self.c = self.c.rotate_left(21);
        self.d = self.d.wrapping_add(1);
        let t = t.wrapping_add(self.d);
        self.c = self.c.wrapping_add(t);
        t as f64 / 4294967296.0
    }
}
