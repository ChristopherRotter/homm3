//! The computers' turns off the window's loop (E24 L2, `docs/epics/E24-design-last.md` §9.21; "no
//! freeze for loading content"): while a computer's turn runs, the in-process host's table
//! ([`Table`], whole) is on a thread of play's ([`Threads`]), which plays [`Table::run`] and sends
//! what each command told as it is told; the loop takes it at its passes ([`Away::take`]) and has
//! the table back once a human is to move. Played in the loop or on the thread the game is the same:
//! nothing the loop does reaches the table meanwhile but a call that needs it, which has it back
//! first, between two commands ([`Away::back`]).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use super::Told;
use super::table::Table;

/// A thread's work.
pub type Job<'r> = Box<dyn FnOnce() + Send + 'r>;

/// What starts a thread for a job: play's scope (`std::thread::scope`), which ends once every job
/// did.
pub type Threads<'r> = Box<dyn Fn(Job<'r>) + 'r>;

/// What the thread sends.
enum Sent<'r> {
    /// What one command told.
    Told(Vec<Told>),
    /// The table back, and how its run ended.
    Back(Box<Table<'r>>, Result<(), String>),
}

/// The table back from its thread, and how its run ended.
pub(super) type Back<'r> = (Box<Table<'r>>, Result<(), String>);

/// The table on its thread.
pub(super) struct Away<'r> {
    sent: Receiver<Sent<'r>>,
    /// The thread's run stopped before its next command.
    stop: Arc<AtomicBool>,
}

impl<'r> Away<'r> {
    /// `table` run on a thread of `threads`, until no computer's turn runs ([`Table::thinks`]) or a
    /// human is to move.
    pub fn send(mut table: Box<Table<'r>>, threads: &Threads<'r>) -> Self {
        let (sender, sent) = channel();
        let stop = Arc::new(AtomicBool::new(false));
        let stopped = Arc::clone(&stop);
        threads(Box::new(move || {
            let ran = table.run(
                &|table| stopped.load(Ordering::Relaxed) || !table.thinks(),
                &mut |told| {
                    // Nobody takes it once play left ([`Away`] dropped).
                    let _ = sender.send(Sent::Told(told));
                },
            );
            let _ = sender.send(Sent::Back(table, ran));
        }));
        Self { sent, stop }
    }

    /// What came since the last call to `told`, without waiting; the table once it is back, with
    /// how its run ended.
    ///
    /// # Errors
    /// The thread broke off.
    pub fn take(&self, told: &mut Vec<Told>) -> Result<Option<Back<'r>>, String> {
        loop {
            match self.sent.try_recv() {
                Ok(Sent::Told(more)) => told.extend(more),
                Ok(Sent::Back(table, ran)) => return Ok(Some((table, ran))),
                Err(TryRecvError::Empty) => return Ok(None),
                Err(TryRecvError::Disconnected) => return Err(BROKE_OFF.into()),
            }
        }
    }

    /// The table back at once: the run stopped after the command it is at, waited for; what it told
    /// to `told`.
    ///
    /// # Errors
    /// The thread broke off.
    pub fn back(&self, told: &mut Vec<Told>) -> Result<Back<'r>, String> {
        self.stop.store(true, Ordering::Relaxed);
        loop {
            match self.sent.recv() {
                Ok(Sent::Told(more)) => told.extend(more),
                Ok(Sent::Back(table, ran)) => return Ok((table, ran)),
                Err(_) => return Err(BROKE_OFF.into()),
            }
        }
    }
}

/// Play left meanwhile (its window closed): the thread stops after the command it is at.
impl Drop for Away<'_> {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

/// The thread ended with no table: it broke off (a panic, told on standard error).
const BROKE_OFF: &str = "the computers' turns broke off";
