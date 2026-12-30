//! Who looks on as play's map runs in a window with no display (E24, the soak: [`crate::soak`]): called at
//! each of the loop's passes before it waits, with what the window shows and its session. It changes
//! nothing of either; what it wants done it gives the window as inputs (its script's, [`h3_sdl::Script`]).

use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;

use h3_map_view::replay::Replay;

use super::Session;
use crate::paint::{Assets, Painter};

/// The window's loop at a pass, before its wait.
pub(crate) struct At<'l, 'a, 's> {
    pub(crate) assets: &'l Assets<'a>,
    pub(crate) painter: &'l mut Painter<'a>,
    pub(crate) replay: &'l mut Replay,
    pub(crate) session: Option<&'l mut (dyn Session + 's)>,
    /// Each of the session's heroes' place among the map's.
    pub(crate) ids: &'l [(u16, usize)],
    /// The view's report so far.
    pub(crate) lines: &'l [String],
    /// The map's clock.
    pub(crate) ms: u32,
    /// Whether a frame shows yet.
    pub(crate) shown: bool,
}

/// One who looks on.
pub(crate) trait Watch {
    /// A pass of the map's loop.
    fn pass(&mut self, at: &mut At<'_, '_, '_>);
}

/// One who looks on, as the window's options hold him for every view of a play.
#[derive(Clone)]
pub(crate) struct Watcher(Rc<RefCell<dyn Watch>>);

impl Watcher {
    pub(crate) fn new(watch: Rc<RefCell<dyn Watch>>) -> Self {
        Self(watch)
    }

    pub(super) fn pass(&self, at: &mut At<'_, '_, '_>) {
        self.0.borrow_mut().pass(at);
    }
}

impl fmt::Debug for Watcher {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Watcher")
    }
}

impl PartialEq for Watcher {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for Watcher {}
