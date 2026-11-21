//! The intro film's build off the main thread (`src/ui/intro/introBuild.js`, `src/ui/intro/introBuildWorker.js`): the city, then
//! the continent's field, each handed over the moment it is built; the city always comes first. A worker thread
//! stands in for the JS Worker. If the thread cannot start or dies, the builds still not handed over run on the
//! caller's thread at the next poll, so the answer is the same either way.
//!
//! The builders are the host's (the city's meshes and the continent's field live outside this crate).

use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::thread;

enum Msg<C, F> {
    City(C),
    Field(F),
}

type Builder<T> = Box<dyn FnOnce() -> T + Send>;

/// A build in flight. Poll it each frame; drop it to dispose (a dropped build hands over nothing more).
pub struct IntroBuild<C, F> {
    rx: Option<Receiver<Msg<C, F>>>,
    city: Option<C>,
    field: Option<F>,
    city_done: bool,
    field_done: bool,
    /// The builders kept for the fall-back when no thread could start.
    here: Option<(Builder<C>, Builder<F>)>,
}

impl<C: Send + 'static, F: Send + 'static> IntroBuild<C, F> {
    /// `startIntroBuild`: `threaded` false builds on this thread at the first poll (the JS's no-Worker case).
    pub fn start(
        city: impl Fn() -> C + Send + Sync + Clone + 'static,
        field: impl Fn() -> F + Send + Sync + Clone + 'static,
        threaded: bool,
    ) -> Self {
        let here: (Builder<C>, Builder<F>) = (Box::new(city.clone()), Box::new(field.clone()));
        let mut b =
            IntroBuild { rx: None, city: None, field: None, city_done: false, field_done: false, here: Some(here) };
        if threaded {
            let (tx, rx) = channel();
            let spawned = thread::Builder::new().name("intro-build".into()).spawn(move || {
                if tx.send(Msg::City(city())).is_ok() {
                    let _ = tx.send(Msg::Field(field()));
                }
            });
            if spawned.is_ok() {
                b.rx = Some(rx);
            }
        }
        b
    }

    /// Takes in what the thread has posted; on a dead thread, builds the rest here, the city first.
    pub fn poll(&mut self) {
        if let Some(rx) = &self.rx {
            loop {
                match rx.try_recv() {
                    Ok(Msg::City(c)) if !self.city_done => {
                        self.city_done = true;
                        self.city = Some(c);
                    }
                    Ok(Msg::Field(f)) if !self.field_done => {
                        self.field_done = true;
                        self.field = Some(f);
                        self.rx = None;
                        break;
                    }
                    Ok(_) => {}
                    Err(TryRecvError::Empty) => return,
                    Err(TryRecvError::Disconnected) => {
                        self.rx = None;
                        break;
                    }
                }
            }
        }
        if self.rx.is_none() && !(self.city_done && self.field_done) {
            if let Some((city, field)) = self.here.take() {
                if !self.city_done {
                    self.city_done = true;
                    self.city = Some(city());
                }
                if !self.field_done {
                    self.field_done = true;
                    self.field = Some(field());
                }
            }
        }
    }

    /// The city, once, when built.
    pub fn take_city(&mut self) -> Option<C> {
        self.city.take()
    }

    /// The field, once, when built; never before the city has been handed out.
    pub fn take_field(&mut self) -> Option<F> {
        if self.city.is_some() {
            return None;
        }
        self.field.take()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wait<C: Send + 'static, F: Send + 'static>(b: &mut IntroBuild<C, F>) -> (C, F) {
        let mut c = None;
        let end = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while std::time::Instant::now() < end {
            b.poll();
            if c.is_none() {
                c = b.take_city();
            }
            if let Some(city) = c.take() {
                match b.take_field() {
                    Some(f) => return (city, f),
                    None => c = Some(city),
                }
            }
            thread::sleep(std::time::Duration::from_millis(1));
        }
        panic!("the build never finished");
    }

    #[test]
    fn city_then_field_on_a_thread_or_here() {
        for threaded in [true, false] {
            let mut b = IntroBuild::start(|| "city", || 7, threaded);
            assert_eq!(wait(&mut b), ("city", 7));
        }
    }

    #[test]
    fn a_dead_thread_falls_back_here() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        use std::sync::Arc;
        let calls = Arc::new(AtomicUsize::new(0));
        let n = calls.clone();
        // The thread's city build dies; the one on this thread succeeds.
        let city = move || {
            if n.fetch_add(1, Ordering::SeqCst) == 0 {
                panic!("the worker died");
            }
            "city"
        };
        let mut b = IntroBuild::start(city, || 2, true);
        assert_eq!(wait(&mut b), ("city", 2));
        assert_eq!(calls.load(Ordering::SeqCst), 2);
    }
}
