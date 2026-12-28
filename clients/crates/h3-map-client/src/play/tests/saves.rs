//! A server's game saved from a view (E24 M8, design-m8 §8.63): Save's screen the host's, the name it
//! confirms the server's to save under, the answer's box; the automatic saves kept unasked.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use h3_contracts::PlayerId;

use super::end::{kept, seen};
use super::{Shut, online_view};
use crate::dialogs::{Closed, Dialog, Dialogs, Settings, Written};
use crate::play::Viewed;
use crate::remote::Remote;
use crate::remote::tests::rules as host_rules;
use crate::remote::tests::saves::saving_pair;
use crate::saved::Kept;
use crate::window::Session as _;

/// The host's dialogs that keep a server's saves: what they were given, and what they answer.
#[derive(Default)]
struct Keeper {
    opened: Vec<(usize, u8)>,
    kept: Rc<RefCell<Vec<(String, bool)>>>,
    /// The save of the file the next takes the place of.
    before: Option<(String, String)>,
    /// Nothing can be written.
    full: bool,
}

impl Dialogs for Keeper {
    fn settings(&self) -> Settings {
        Settings::default()
    }
    fn system_options(
        &mut self,
        _colour: u8,
        _now: u64,
        _online: bool,
    ) -> Result<Box<dyn Dialog + '_>, String> {
        Ok(Box::new(Shut(Closed::Save)))
    }
    fn save(
        &mut self,
        _game: &crate::play::Game,
        _colour: u8,
        _now: u64,
    ) -> Result<Box<dyn Dialog + '_>, String> {
        Err("no game of this machine".to_owned())
    }
    fn save_online(
        &mut self,
        humans: usize,
        colour: u8,
        _now: u64,
    ) -> Result<Box<dyn Dialog + '_>, String> {
        self.opened.push((humans, colour));
        Ok(Box::new(Shut(Closed::Saving("Friday".to_owned()))))
    }
    fn keep(&mut self, save: &Kept, asked: bool) -> Result<Written, String> {
        if self.full {
            return Err("no room".to_owned());
        }
        self.kept.borrow_mut().push((save.file(), asked));
        Ok(Written {
            text: asked.then(|| "saved".to_owned()),
            dropped: self.before.take(),
        })
    }
}

/// What `viewed` tells of its save within a few seconds.
fn answer(viewed: &mut Viewed<'_, Remote>) -> Result<String, &'static str> {
    for _ in 0..500 {
        viewed.tick(1_000).unwrap();
        if let Some(told) = viewed.saved() {
            return told;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    panic!("the view was told of no save");
}

#[test]
fn a_view_saves_its_server_s_game_and_says_so() {
    let (mut online, _blue, host) = saving_pair("view-saves");
    seen(&mut online);
    let (rules, map) = (host_rules(), PathBuf::from("game 1"));
    let red = PlayerId::new(0);
    let mut kept = kept(&online);
    // A seat taken again has the names its server tells (§8.58's gap).
    kept.told_names(&online);
    assert_eq!(kept.names.values().collect::<Vec<_>>(), ["Ann", "Bob"]);
    let mut keeper = Keeper::default();
    let files = Rc::clone(&keeper.kept);
    let mut view = online_view(&mut online, (&map, &rules), (red, 0), &mut kept);
    view.dialogs = Some(&mut keeper);
    assert_eq!((view.saveless(), view.saved()), (None, None));
    // The screen of a game two humans began; its name confirmed goes to the server, play goes on.
    let closed = view.save(1).unwrap().closed().unwrap();
    assert_eq!(view.dialog_closed(closed), Ok(None));
    assert_eq!(answer(&mut view), Ok("saved".to_owned()));
    // The automatic one is kept with nothing said.
    host.automatic(1);
    for _ in 0..500 {
        view.tick(1_000).unwrap();
        assert_eq!(view.saved(), None);
        if files.borrow().len() == 2 {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    drop(view);
    let file = |name: &str, asked| (name.to_owned(), asked);
    assert_eq!(
        *files.borrow(),
        [file("Friday.GM2", true), file("AUTOSAVE.GM2", false)]
    );
    assert_eq!(keeper.opened, [(2, 0)]);
}

#[test]
fn a_save_whose_file_is_not_written_is_dropped_and_one_overwritten_too() {
    let (mut online, _blue, host) = saving_pair("view-unwritten");
    seen(&mut online);
    let (rules, map) = (host_rules(), PathBuf::from("game 1"));
    let mut kept = kept(&online);
    let mut keeper = Keeper {
        before: Some(("9-0-1".to_owned(), "old".to_owned())),
        ..Keeper::default()
    };
    let red = PlayerId::new(0);
    {
        let mut view = online_view(&mut online, (&map, &rules), (red, 0), &mut kept);
        view.dialogs = Some(&mut keeper);
        view.dialog_closed(Closed::Saving("Friday".to_owned()))
            .unwrap();
        assert_eq!(answer(&mut view), Ok("saved".to_owned()));
    }
    keeper.full = true;
    let mut view = online_view(&mut online, (&map, &rules), (red, 0), &mut kept);
    view.dialogs = Some(&mut keeper);
    view.dialog_closed(Closed::Saving("Friday".to_owned()))
        .unwrap();
    assert_eq!(answer(&mut view), Err("map.save.failed"));
    // The server refuses: why.
    host.saves(|saves| saves.refuse = Some(h3_protocol::wire::Refusal::TooManySaves));
    view.dialog_closed(Closed::Saving("More".to_owned()))
        .unwrap();
    assert_eq!(answer(&mut view), Err("map.save.full"));
    for _ in 0..500 {
        view.tick(1_000).unwrap();
        if host.saves(|saves| saves.dropped.len() == 2) {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let dropped = host.saves(|saves| saves.dropped.clone());
    let named = |id: &str, key: &str| (id.to_owned(), key.to_owned());
    assert_eq!(dropped, [named("9-0-1", "old"), named("1-0-2", "key")]);
    drop(view);
    assert_eq!(kept.notes.len(), 2, "{:?}", kept.notes);
}

#[test]
fn a_game_whose_rules_keep_no_saves_says_so() {
    let (mut online, _blue) = crate::remote::tests::seated_pair("view-saveless");
    seen(&mut online);
    let (rules, map) = (host_rules(), PathBuf::from("game 1"));
    let mut kept = kept(&online);
    let mut keeper = Keeper::default();
    let red = PlayerId::new(0);
    let mut view = online_view(&mut online, (&map, &rules), (red, 0), &mut kept);
    view.dialogs = Some(&mut keeper);
    assert_eq!(view.saveless(), Some("map.save.off"));
    assert!(view.save(1).is_err());
}
