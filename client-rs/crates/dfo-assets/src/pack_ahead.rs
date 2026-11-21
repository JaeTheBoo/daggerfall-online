//! The page's side of the packs' worker (src/formats/worldData/packAheadClient.js): it tells the worker which files a
//! build waits on (`need`) and which are coming (`want`), holds what comes back a bounded number at a time, and hands
//! a file over once (`take`). With no worker, one that errors, or one that opens no pack, nothing is held and every
//! file is made on the caller's thread. The worker is any `PackWorker`; its replies come in through `on_message`.
//!
//! shortcut: the worker itself (src/formats/worldData/packAheadWorker.js, which makes the packs' block files) is not ported; port it with
//! the world data packs.

use std::collections::{HashMap, HashSet};

/// How many made files are held for their reads.
pub const PACK_AHEAD_KEEP: usize = 192;
/// A held file older than this (ms) than the newest is let go.
pub const PACK_AHEAD_STALE_MS: f64 = 60000.0;
/// A worker not ready by this (ms) is let go.
pub const PACK_AHEAD_READY_MS: f64 = 30000.0;

/// src/formats/worldData/packAheadClient.js packFileKey.
pub fn pack_file_key(vendor: &str, name: &str) -> String {
    format!("{vendor}|{name}")
}

/// What the client says to the worker.
#[derive(Clone, Debug, PartialEq)]
pub enum ToWorker {
    Need(Vec<(String, String)>),
    Want(Vec<(String, String)>),
}

/// What the worker says back.
#[derive(Clone, Debug, PartialEq)]
pub enum FromWorker<J> {
    /// Ready, with the vendors whose packs it opened.
    Ready(Vec<String>),
    File {
        vendor: String,
        name: String,
        json: J,
        sha: Option<String>,
    },
    Error {
        vendor: String,
        name: String,
    },
    /// The worker failed.
    Failed,
}

/// The worker's door.
pub trait PackWorker {
    fn post(&mut self, m: ToWorker);
    fn terminate(&mut self);
}

struct Held<J> {
    json: J,
    sha: Option<String>,
    at: f64,
    order: u64,
}

pub struct PackAhead<J, W: PackWorker> {
    worker: Option<W>,
    held: HashMap<String, Held<J>>,
    next: u64,
    asked: HashSet<String>,
    failed: HashSet<String>,
    born: f64,
    ready: bool,
    last_want: String,
    keep: usize,
    pub taken: u64,
    pub missed: u64,
}

impl<J, W: PackWorker> PackAhead<J, W> {
    /// createPackAhead: `worker` None is the fallback (every file made on the caller's thread); `now` ms.
    pub fn new(worker: Option<W>, keep: usize, now: f64) -> Self {
        PackAhead {
            worker,
            held: HashMap::new(),
            next: 0,
            asked: HashSet::new(),
            failed: HashSet::new(),
            born: now,
            ready: false,
            last_want: String::new(),
            keep,
            taken: 0,
            missed: 0,
        }
    }

    fn stop(&mut self) {
        if let Some(w) = self.worker.as_mut() {
            w.terminate();
        }
        self.worker = None;
        self.held.clear();
        self.asked.clear();
        self.failed.clear();
    }

    fn put(&mut self, k: String, json: J, sha: Option<String>, at: f64) {
        self.held.remove(&k);
        self.next += 1;
        self.held.insert(k, Held { json, sha, at, order: self.next });
        // oldest first, until the rest fit and are fresh
        let mut by_age: Vec<(u64, String, f64)> = self.held.iter().map(|(k, h)| (h.order, k.clone(), h.at)).collect();
        by_age.sort_by_key(|e| e.0);
        for (_, key, h_at) in by_age {
            if self.held.len() <= self.keep && at - h_at <= PACK_AHEAD_STALE_MS {
                break;
            }
            self.held.remove(&key);
        }
    }

    /// The worker's message, at `now` ms.
    pub fn on_message(&mut self, m: FromWorker<J>, now: f64) {
        if self.worker.is_none() {
            return;
        }
        match m {
            FromWorker::Ready(vendors) => {
                self.ready = true;
                if vendors.is_empty() {
                    self.stop();
                }
            }
            FromWorker::File { vendor, name, json, sha } => {
                let k = pack_file_key(&vendor, &name);
                self.asked.remove(&k);
                self.put(k, json, sha, now);
            }
            FromWorker::Error { vendor, name } => {
                let k = pack_file_key(&vendor, &name);
                self.asked.remove(&k);
                self.failed.insert(k);
            }
            FromWorker::Failed => self.stop(),
        }
    }

    /// Whether a worker is still there (one not ready in time is let go).
    pub fn alive(&mut self, now: f64) -> bool {
        if self.worker.is_some() && !self.ready && now - self.born > PACK_AHEAD_READY_MS {
            self.stop();
        }
        self.worker.is_some()
    }

    /// A file the worker made, handed over once, or None (the caller makes it).
    pub fn take(&mut self, vendor: &str, name: &str) -> Option<(J, Option<String>)> {
        match self.held.remove(&pack_file_key(vendor, name)) {
            Some(h) => {
                self.taken += 1;
                Some((h.json, h.sha))
            }
            None => {
                if self.worker.is_some() {
                    self.missed += 1;
                }
                None
            }
        }
    }

    /// Whether a file is ready without a wait: held, or one the worker could not make.
    pub fn has(&self, vendor: &str, name: &str) -> bool {
        let k = pack_file_key(vendor, name);
        self.held.contains_key(&k) || self.failed.contains(&k)
    }

    fn open(&self, k: &str) -> bool {
        !self.held.contains_key(k) && !self.failed.contains(k) && !self.asked.contains(k)
    }

    /// Files a build waits on: asked of the worker once each.
    pub fn need(&mut self, files: &[(String, String)], now: f64) {
        if !self.alive(now) {
            return;
        }
        let mut out = Vec::new();
        for f in files {
            let k = pack_file_key(&f.0, &f.1);
            if !self.open(&k) {
                continue;
            }
            self.asked.insert(k);
            out.push(f.clone());
        }
        if let (false, Some(w)) = (out.is_empty(), self.worker.as_mut()) {
            w.post(ToWorker::Need(out));
        }
    }

    /// The files coming, in order: said when the list changes.
    pub fn want(&mut self, files: &[(String, String)], now: f64) {
        if !self.alive(now) {
            return;
        }
        let out: Vec<(String, String)> =
            files.iter().filter(|f| self.open(&pack_file_key(&f.0, &f.1))).cloned().collect();
        let k = out.iter().map(|f| pack_file_key(&f.0, &f.1)).collect::<Vec<_>>().join(",");
        if k == self.last_want {
            return;
        }
        self.last_want = k;
        if let Some(w) = self.worker.as_mut() {
            w.post(ToWorker::Want(out));
        }
    }

    /// The worker let go: nothing held, nothing asked.
    pub fn dispose(&mut self) {
        self.stop();
    }

    pub fn held(&self) -> usize {
        self.held.len()
    }

    pub fn asked(&self) -> usize {
        self.asked.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct W(Vec<ToWorker>, bool);
    impl PackWorker for W {
        fn post(&mut self, m: ToWorker) {
            self.0.push(m);
        }
        fn terminate(&mut self) {
            self.1 = true;
        }
    }
    fn f(v: &str, n: &str) -> (String, String) {
        (v.into(), n.into())
    }

    #[test]
    fn files_are_asked_once_held_bounded_and_taken_once() {
        let mut p: PackAhead<u32, W> = PackAhead::new(Some(W::default()), 2, 0.0);
        p.on_message(FromWorker::Ready(vec!["a".into()]), 1.0);
        p.need(&[f("a", "1"), f("a", "2")], 2.0);
        p.need(&[f("a", "1")], 3.0);
        p.want(&[f("a", "1"), f("a", "3")], 4.0);
        p.want(&[f("a", "1"), f("a", "3")], 5.0);
        assert_eq!(p.worker.as_ref().unwrap().0.len(), 2);
        p.on_message(FromWorker::File { vendor: "a".into(), name: "1".into(), json: 1, sha: None }, 10.0);
        p.on_message(FromWorker::File { vendor: "a".into(), name: "2".into(), json: 2, sha: None }, 11.0);
        p.on_message(FromWorker::File { vendor: "a".into(), name: "3".into(), json: 3, sha: None }, 12.0);
        assert_eq!(p.held(), 2);
        assert!(!p.has("a", "1"));
        assert_eq!(p.take("a", "2"), Some((2, None)));
        assert_eq!(p.take("a", "2"), None);
        assert_eq!((p.taken, p.missed), (1, 1));
        // a stale file goes when a fresh one comes
        p.on_message(FromWorker::File { vendor: "a".into(), name: "4".into(), json: 4, sha: None }, 70013.0);
        assert!(!p.has("a", "3") && p.has("a", "4"));
        p.on_message(FromWorker::Error { vendor: "a".into(), name: "5".into() }, 70014.0);
        assert!(p.has("a", "5"));
        // a worker that opened no pack is let go
        let mut q: PackAhead<u32, W> = PackAhead::new(Some(W::default()), 2, 0.0);
        q.on_message(FromWorker::Ready(vec![]), 1.0);
        assert!(!q.alive(2.0));
        // and one not ready in time
        let mut r: PackAhead<u32, W> = PackAhead::new(Some(W::default()), 2, 0.0);
        assert!(r.alive(PACK_AHEAD_READY_MS));
        assert!(!r.alive(PACK_AHEAD_READY_MS + 1.0));
    }
}
