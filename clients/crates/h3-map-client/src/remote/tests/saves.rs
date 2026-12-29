//! A seat's saves over its connection (E24 M8, design-m8 §8.63) on the loopback host: the session's
//! own word who may save (`GameSession::may_save`), the save itself a stand-in's of `h3-server`'s.

use std::time::Duration;

use h3_contracts::PlayerId;
use h3_protocol::session::ConnId;
use h3_protocol::session::game::{GameEntry, GameSession};
use h3_protocol::wire::game::GameReject;
use h3_protocol::wire::save::{AUTOSAVE, SavedGame};
use h3_protocol::wire::setup::MapSummary;
use h3_protocol::wire::{ClientMessage, Refusal, ServerMessage, WireU64};

use super::{
    Ask, Dial, Loopback, OFFER, Online, Remote, SILENCE, Shared, computer_of, host, hosted, lock,
    paired_on, reply, scratch,
};
use crate::host::Host as _;
use crate::remote::News;
use crate::saved::{NotSaved, SaveTold};

/// The saves of the host's games; none kept unless a test asks.
#[derive(Debug, Default)]
pub(crate) struct Saves {
    /// Whether its rules keep any.
    pub(crate) on: bool,
    /// The players' names by index.
    pub(crate) names: Vec<String>,
    /// Every save refused so.
    pub(crate) refuse: Option<Refusal>,
    /// A save is never answered.
    pub(crate) mute: bool,
    /// Those made: the player and the name, in order.
    pub(crate) made: Vec<(u8, String)>,
    /// Those dropped: the id and the key.
    pub(crate) dropped: Vec<(String, String)>,
}

/// The save `name` as a list shows it.
pub(crate) fn summary(name: &str) -> MapSummary {
    MapSummary {
        name: "Duel".to_owned(),
        description: String::new(),
        size: 36,
        levels: 1,
        format: None,
        difficulty: 1,
        victory: None,
        standard: true,
        loss: None,
        seats: Default::default(),
        teams: [0, 1, 2, 3, 4, 5, 6, 7],
        save: Some(Box::new(SavedGame {
            name: name.to_owned(),
            game: 1,
            made_ms: WireU64(1),
            began: 2,
            difficulty: 1,
            duration: 10,
            seats: Default::default(),
        })),
    }
}

/// Connection `n`'s save made or dropped as `h3-server` does; another message given back.
pub(super) fn lobby(
    shared: &mut Shared,
    n: u64,
    message: ClientMessage,
    out: &mut Vec<(u64, String, bool)>,
) -> Option<ClientMessage> {
    match message {
        ClientMessage::DropSave { seq, save, key } => {
            shared.saves.dropped.push((save, key));
            out.push(reply(n, &ServerMessage::SaveDropped { seq }));
        }
        ClientMessage::SaveGame { seq, name } if shared.seated.contains_key(&n) => {
            if shared.saves.mute {
                return None;
            }
            if let Some(reason) = shared.saves.refuse {
                out.push(reply(n, &ServerMessage::Refused { reason }));
                return None;
            }
            let session = shared.games.get_mut(&shared.seated[&n]).unwrap();
            let mut sent = Vec::new();
            if let Some(player) = session.may_save(ConnId(n), (seq, &name), &mut sent) {
                shared.saves.made.push((player.raw(), name.clone()));
                let id = format!("1-{}-{}", player.raw(), shared.saves.made.len());
                let named = ((id, "key".to_owned()), summary(&name));
                session.tell_saved(player, Some(seq), named, &mut sent);
            }
            out.extend(sent.into_iter().map(|o| (o.to.0, o.frame, o.close)));
        }
        message => return Some(message),
    }
    None
}

/// The game each `new` begins, gone on from a save's `lines` (the journal's its state is made of) by
/// its `humans`, as `h3-server` makes the loaded game: the lines re-run, every seat free, the new
/// game's journal re-run with its last round told into the records (E24 L8b); its journal too.
pub(super) fn continued(
    new: impl Fn() -> GameSession<'static>,
    mut lines: Vec<GameEntry>,
    humans: &[PlayerId],
) -> (GameSession<'static>, Vec<GameEntry>) {
    let carries = |entry: &GameEntry| {
        matches!(
            entry,
            GameEntry::Command(..)
                | GameEntry::Numbered(..)
                | GameEntry::Checkpoint(_)
                | GameEntry::Memory(..)
        )
    };
    lines.retain(carries);
    let mut session = new().reopened(&lines).unwrap();
    session.drain_entries().for_each(drop);
    let mut session = session.loaded(humans).unwrap();
    lines.extend(session.drain_entries());
    let mut session = new().reopened_told(&lines).unwrap();
    session.drain_entries().for_each(drop);
    (session, lines)
}

impl Loopback {
    /// Game 1 saved as it stands and loaded by its two humans, as `h3-server` makes the new game (the
    /// lines its state is made of re-run, every seat free: [`continued`]), in its place here; each
    /// joined anew, a client of its own that kept nothing: Red's seat, the turn told it, and Blue's.
    pub(crate) fn loaded(&self, name: &str) -> (Online, Remote) {
        let address = {
            let mut shared = lock(&self.0);
            let (bytes, setup, lines) = shared.played[&1].clone();
            let new = || hosted(&shared, 1, (&bytes, &setup));
            let (mut session, lines) = continued(new, lines, &[0, 1].map(PlayerId::new));
            computer_of(&shared, &mut session);
            shared.games.insert(1, session);
            shared.played.insert(1, (bytes, setup, lines));
            shared.seated.clear();
            let all: Vec<u64> = shared.gates.keys().copied().collect();
            shared.faults.cut.extend(all);
            shared.address.clone()
        };
        let pins = scratch(name).join("pins.txt");
        let join = |player| {
            let dial = Dial {
                address: &address,
                ask: &Ask::Join(1),
                player,
                computers: &[],
                token: None,
                name: "tester",
                pins: &pins,
            };
            Remote::join(&dial, &mut Vec::new()).unwrap()
        };
        let (red, blue) = (join(0), join(1));
        let mut online = red.seated();
        while online.turn() != Some(PlayerId::new(0)) {
            online.host().wait(SILENCE).unwrap();
            online.listen().unwrap();
        }
        (online, blue)
    }

    /// The host's saves changed, or read.
    pub(crate) fn saves<T>(&self, change: impl FnOnce(&mut Saves) -> T) -> T {
        change(&mut lock(&self.0).saves)
    }

    /// The automatic save of connection `n`'s seat told it, as at the end of its turn.
    pub(crate) fn automatic(&self, n: u64) {
        let told = ServerMessage::GameSaved {
            seq: None,
            save: "1-0".to_owned(),
            key: "token".to_owned(),
            summary: Box::new(summary(AUTOSAVE)),
        };
        self.send(n, &told, false);
    }
}

/// A pair whose game's rules keep saves, its players Ann and Bob.
pub(crate) fn saving_pair(name: &str) -> (Online, Remote, Loopback) {
    let (address, shared) = host();
    lock(&shared).saves.on = true;
    lock(&shared).saves.names = ["Ann", "Bob"].map(str::to_owned).into();
    let offer = Ask::Offer(OFFER.to_owned());
    let (red, blue, shared) = paired_on(name, (address, shared), &offer);
    (red, blue, Loopback(shared))
}

/// What `seat` is told of its saves until something comes (a few seconds at most).
fn told(seat: &mut Online) -> Vec<SaveTold> {
    for _ in 0..500 {
        seat.listen().unwrap();
        let told = seat.host().saves();
        if !told.is_empty() {
            return told;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    panic!("the seat was told of no save");
}

#[test]
fn a_seat_saves_at_any_time_and_nobody_else_is_told() {
    let (mut red, blue, host) = saving_pair("saves");
    let mut blue = blue.seated();
    assert!(red.host().keeps_saves());
    assert_eq!(red.host().names(), ["Ann", "Bob"]);
    // Red in its turn; one more while the first is open goes nowhere.
    red.host().save("Friday");
    assert!(red.host().saving());
    red.host().save("Twice");
    let made = told(&mut red);
    let [SaveTold::Made(Some(_), kept)] = &made[..] else {
        panic!("{made:?}");
    };
    assert_eq!((kept.save.as_str(), kept.key.as_str()), ("1-0-1", "key"));
    assert_eq!(kept.address, red.host().address());
    assert_eq!(kept.file(), "Friday.GM2");
    assert!(!red.host().saving());
    // Blue on Red's turn.
    blue.host().save("Bobs");
    assert!(matches!(told(&mut blue)[..], [SaveTold::Made(Some(_), _)]));
    let made = host.saves(|saves| saves.made.clone());
    assert_eq!(made, [(0, "Friday".to_owned()), (1, "Bobs".to_owned())]);
    red.listen().unwrap();
    assert!(red.host().saves().is_empty());
    // The automatic one, unasked.
    host.automatic(1);
    let auto = told(&mut red);
    assert!(matches!(&auto[..], [SaveTold::Made(None, kept)] if kept.file() == "AUTOSAVE.GM2"));
    // One whose file is overwritten.
    red.host().drop_save(("1-0-1", "key"));
    for _ in 0..500 {
        red.listen().unwrap();
        if host.saves(|saves| !saves.dropped.is_empty()) {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let dropped = host.saves(|saves| saves.dropped.clone());
    assert_eq!(dropped, [("1-0-1".to_owned(), "key".to_owned())]);
    // The game goes on: Red ends its turn, no number of its commands taken.
    let me = PlayerId::new(0);
    let end = h3_protocol::wire::game::GameCommand::EndTurn {};
    assert_eq!(red.play(me, end).unwrap(), None);
}

#[test]
fn a_save_refused_is_told_and_the_seat_plays_on() {
    let (mut red, _blue, host) = saving_pair("unsaved");
    for reason in [
        Refusal::SavesOff,
        Refusal::BadName,
        Refusal::TooManySaves,
        Refusal::SaveFailed,
    ] {
        host.saves(|saves| saves.refuse = Some(reason));
        red.host().save("Friday");
        let refused = SaveTold::Refused(NotSaved::Refused(reason));
        assert_eq!(told(&mut red), [refused]);
        assert_eq!(red.gone(), None);
    }
    // By the session's own word: a name it does not take.
    host.saves(|saves| saves.refuse = None);
    red.host().save("a\nb");
    let refused = SaveTold::Refused(NotSaved::Refused(Refusal::BadName));
    assert_eq!(told(&mut red), [refused]);
    // A game that waits for its other player has nothing to save.
    let (address, shared) = super::host();
    lock(&shared).saves.on = true;
    let pins = scratch("unstarted").join("pins.txt");
    let dial = Dial {
        address: &address,
        ask: &Ask::Offer(OFFER.to_owned()),
        player: 0,
        computers: &[],
        token: None,
        name: "tester",
        pins: &pins,
    };
    let mut alone = Remote::join(&dial, &mut Vec::new()).unwrap().seated();
    alone.host().save("Early");
    let code = GameReject::NotStarted {};
    assert_eq!(
        told(&mut alone),
        [SaveTold::Refused(NotSaved::Rejected(code))]
    );
}

#[test]
fn a_save_whose_connection_is_lost_is_told_lost_and_asked_again() {
    let (mut red, _blue, host) = saving_pair("save-lost");
    host.automatic(1);
    // (On its way before the cut.)
    red.host().wait(SILENCE).unwrap();
    host.saves(|saves| saves.mute = true);
    red.host().save("Friday");
    host.cut(1);
    let mut all = Vec::new();
    for _ in 0..500 {
        red.listen().unwrap();
        all.extend(red.host().saves());
        if all.len() == 2 {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let lost = SaveTold::Refused(NotSaved::Lost);
    assert!(
        matches!(&all[..], [SaveTold::Made(None, _), l] if *l == lost),
        "{all:?}"
    );
    // Back, it is saved.
    host.saves(|saves| saves.mute = false);
    for _ in 0..500 {
        red.listen().unwrap();
        if matches!(red.host().news()[..], [.., News::Back(_)]) {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    red.host().save("Friday");
    assert!(matches!(told(&mut red)[..], [SaveTold::Made(Some(_), _)]));
    // Given up, there is nobody to ask.
    red.host().part();
    red.host().save("Late");
    assert_eq!(red.host().saves(), [lost]);
}
