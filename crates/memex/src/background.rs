//! Reasoning off the keypress path (docs/design.md § Many worlds, the
//! author's decision of 1 December 2026): the worlds shown are reasoned
//! over in a thread of their own, in engines of its own, while a key is
//! handled and drawn at once. What the thread finds is taken in when it
//! arrives; until then the findings shown are those of the place before,
//! marked as waiting. The thread answers only the latest place asked
//! about: an ask the journal has moved past is passed over.

use crate::engine::{Engine, told};
use crate::reason::{Suggestion, WorldEval};
use crate::world::World;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::JoinHandle;

/// A place in the journal: its tip and its length.
pub type Place = (u64, usize);

/// What the thread is asked: the worlds shown, the current one first, at a
/// place in the journal.
pub struct Asked {
    pub at: Place,
    pub worlds: Vec<World<'static>>,
}

/// What the thread found at a place: each world's evaluation, the current
/// first, and the current world's suggestions from its engine.
pub struct Found {
    pub at: Place,
    pub evals: Result<Vec<WorldEval>, String>,
    pub suggestions: Result<Vec<Suggestion>, String>,
}

/// The thread, and the place last asked about until what was found there
/// is taken.
pub struct Background {
    asks: Option<Sender<Asked>>,
    found: Receiver<Found>,
    pub waiting: Option<Place>,
    thread: Option<JoinHandle<()>>,
}

impl Background {
    /// Start the thread; `wake` is called after each answer it sends, so
    /// that the window takes it in.
    pub fn start(wake: impl Fn() + Send + 'static) -> Background {
        let (asks, asked) = channel::<Asked>();
        let (send, found) = channel::<Found>();
        let thread = std::thread::spawn(move || serve(asked, send, wake));
        Background {
            asks: Some(asks),
            found,
            waiting: None,
            thread: Some(thread),
        }
    }

    /// Ask about a place; an earlier ask not yet answered is passed over.
    pub fn ask(&mut self, asked: Asked) {
        self.waiting = Some(asked.at);
        let sent = self.asks.as_ref().map(|a| a.send(asked));
        if !matches!(sent, Some(Ok(()))) {
            self.waiting = None;
        }
    }

    /// What was found at the place last asked about, if it has come.
    pub fn take(&mut self) -> Option<Found> {
        while let Ok(found) = self.found.try_recv() {
            if Some(found.at) == self.waiting {
                self.waiting = None;
                return Some(found);
            }
        }
        None
    }

    /// Wait for what is found at the place last asked about, if one is.
    pub fn wait(&mut self) -> Option<Found> {
        while let Some(at) = self.waiting {
            let found = self.found.recv().ok()?;
            if found.at == at {
                self.waiting = None;
                return Some(found);
            }
        }
        None
    }
}

impl Drop for Background {
    /// Closing the asks ends the thread once it has answered; it is waited
    /// for, so its engines stop with it.
    fn drop(&mut self) {
        self.asks = None;
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// The thread: each ask answered, the latest only, in engines of its own.
fn serve(asks: Receiver<Asked>, found: Sender<Found>, wake: impl Fn()) {
    let mut engines: [Option<Engine>; 2] = [None, None];
    while let Ok(mut asked) = asks.recv() {
        while let Ok(later) = asks.try_recv() {
            asked = later;
        }
        let answer = answer(&mut engines, asked);
        if found.send(answer).is_err() {
            return;
        }
        wake();
    }
}

/// What the worlds asked about hold, and the current one's suggestions,
/// if its engine was started.
fn answer(engines: &mut [Option<Engine>; 2], asked: Asked) -> Found {
    let evals = asked
        .worlds
        .into_iter()
        .zip(engines.iter_mut())
        .map(|(world, slot)| world.evaluate(slot))
        .collect();
    let suggestions = match engines[0].as_mut() {
        Some(engine) => engine.suggestions().map_err(told),
        None => Ok(vec![]),
    };
    Found {
        at: asked.at,
        evals,
        suggestions,
    }
}
