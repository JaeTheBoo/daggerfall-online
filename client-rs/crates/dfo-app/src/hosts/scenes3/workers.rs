//! The land hosts' background workers (the JS's Web Workers: the roads' world/tamrielRoadsWorker.js, the city's
//! world/imperialPrebuildWorker.js, the town blocks' packs worker that scenes/blockAhead.js asks, and Low Poly Trees'
//! door loaded once): each a thread of its own fed over a channel, as the online driver's pumps and the ring towns'
//! builder are. A job is keyed; its answer comes back in the order it was posted, and only while its key is still
//! wanted. Letting a key go (`let_go`) drops its queued job unbuilt and its answer unread, so a worker holds no more than
//! the keys the host still wants (the JS's let-go ring).

use std::collections::HashSet;
use std::hash::Hash;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};

/// One background worker: jobs `J` keyed by `K`, answered as `R`.
pub struct LandWorker<K, J, R> {
    jobs: Sender<(K, J)>,
    done: Receiver<(K, R)>,
    /// The keys posted and not yet taken or let go; the thread skips a job whose key is no longer here.
    live: Arc<Mutex<HashSet<K>>>,
}

impl<K, J, R> LandWorker<K, J, R>
where
    K: Eq + Hash + Clone + Send + 'static,
    J: Send + 'static,
    R: Send + 'static,
{
    /// The worker's thread, `build` answering each job; None (and why, once on stderr) when the thread will not start.
    pub fn spawn(name: &str, mut build: impl FnMut(J) -> R + Send + 'static) -> Option<Self> {
        let (jobs, inbox) = channel::<(K, J)>();
        let (outbox, done) = channel::<(K, R)>();
        let live = Arc::new(Mutex::new(HashSet::new()));
        let wanted = live.clone();
        let run = move || {
            for (k, j) in inbox {
                if !wanted.lock().is_ok_and(|w| w.contains(&k)) {
                    continue;
                }
                if outbox.send((k, build(j))).is_err() {
                    return;
                }
            }
        };
        match std::thread::Builder::new().name(name.into()).spawn(run) {
            Ok(_) => Some(LandWorker { jobs, done, live }),
            Err(e) => {
                eprintln!("dfo-app: no {name} worker ({e})");
                None
            }
        }
    }

    /// Ask for `key`'s job; false when the key is already asked (its answer is still to come) or the thread is gone.
    pub fn post(&mut self, key: K, job: J) -> bool {
        let Ok(mut live) = self.live.lock() else { return false };
        if !live.insert(key.clone()) {
            return false;
        }
        drop(live);
        self.jobs.send((key, job)).is_ok()
    }

    /// Whether `key` is asked and not yet answered.
    pub fn asked(&self, key: &K) -> bool {
        self.live.lock().is_ok_and(|l| l.contains(key))
    }

    /// How many jobs are asked and not yet answered.
    pub fn pending(&self) -> usize {
        self.live.lock().map_or(0, |l| l.len())
    }

    /// Let go of every asked key `keep` refuses: its job is skipped and any answer of it dropped.
    pub fn let_go(&mut self, keep: impl Fn(&K) -> bool) {
        if let Ok(mut l) = self.live.lock() {
            l.retain(|k| keep(k));
        }
    }

    /// The answers landed since the last call, in the order their jobs were posted, each of a key still wanted.
    pub fn take(&mut self) -> Vec<(K, R)> {
        let Ok(mut live) = self.live.lock() else { return Vec::new() };
        self.done.try_iter().filter(|(k, _)| live.remove(k)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Takes until `n` answers have come (the thread runs on its own clock).
    fn take_n<K, J, R>(w: &mut LandWorker<K, J, R>, n: usize) -> Vec<(K, R)>
    where
        K: Eq + Hash + Clone + Send + 'static,
        J: Send + 'static,
        R: Send + 'static,
    {
        let mut out = Vec::new();
        let until = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while out.len() < n && std::time::Instant::now() < until {
            out.extend(w.take());
            std::thread::yield_now();
        }
        out
    }

    #[test]
    fn answers_come_back_in_posted_order_and_a_let_go_key_never_does() {
        let gate = Arc::new(Mutex::new(()));
        let held = gate.lock().expect("the gate");
        let g = gate.clone();
        let mut w = LandWorker::spawn("test", move |j: i32| {
            drop(g.lock());
            j * 10
        })
        .expect("a thread");
        for k in [3, 1, 2, 4] {
            assert!(w.post(k, k));
        }
        assert!(!w.post(1, 1), "already asked");
        w.let_go(|k| *k != 2);
        assert_eq!(w.pending(), 3);
        drop(held);
        let got = take_n(&mut w, 3);
        assert_eq!(got, vec![(3, 30), (1, 10), (4, 40)]);
        assert_eq!(w.pending(), 0);
        assert!(w.post(2, 2), "a key let go may be asked again");
        assert_eq!(take_n(&mut w, 1), vec![(2, 20)]);
    }
}
