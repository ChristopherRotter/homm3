//! The screen chat through a battle the window hosts (E24 M8, *provisional*;
//! `docs/epics/E24-design-m8.md` §8.55): the map's own chat over the battlefield, as the original's
//! ([`h3_map_view::battle_chat`]), given to the battle client as lines at each host pass
//! (`battles::Served`): the other players' lines and the system's (`Session::heard`), a line typed
//! in the battle (`Hosted::take_sent`) shown and sent, and the viewer's side's clock's warnings and
//! run-out where the server limits the battle (T6b2, §8.37: the turn timer's schedule). Behind a
//! dialog over the battle it stands as it was drawn last (E24 M8 T10, §8.58): the original draws it
//! with the battlefield alone (0x494AAC), which no dialog's loop does, and reads the others' lines
//! in the battle's loop (0x4743F7), so both come once the dialog closes; the turn's clock is
//! looked at in every loop, so a warning sounds at its time.
//!
//! Since E24 M6 T9 (`docs/epics/E24-design-m6.md` §6.61) what the battle's chat shares with the
//! exchange screen's ([`crate::meeting_play`]) is [`Voices`]: the map's lines taken in, a line
//! typed shown and sent, the lines heard, their sounds, and the chat as the window leaves it.

use std::collections::BTreeMap;

use h3_assets::wav::Pcm;
use h3_battle_client::battle::Remote as _;
use h3_battle_client::game_seat::GameSeat;
use h3_map_view::battle_chat::BattleChat;
use h3_map_view::clock::{self, ChatLine, ClockArt, DuelWarnings, Said, Voice};
use h3_map_view::timeline::sent;
use h3_ui::chat::Sent;
use h3_ui::text::{Args, Catalogue};
use h3_view::record::Record;

use super::Session;
use crate::audio::Library;
use crate::battles::{Samples, Served, Typed};
use crate::paint::length_of;

/// The map's chat over a window hosted over it.
pub(crate) struct Voices<'t> {
    texts: &'t Catalogue,
    chat: BattleChat,
    /// The players' own names by colour, and the viewer's colour with the humans'.
    names: BTreeMap<u8, String>,
    viewer: (u8, Vec<u8>),
    /// The ping's word (GENRLTXT 73).
    ping: String,
    /// The map's millisecond of the window's opening and the host's time then.
    from: (u32, u64),
}

/// The chat through one battle.
pub(crate) struct Talk<'t> {
    voices: Voices<'t>,
    /// The viewer's side's clock's warnings, made at its first reading.
    duel: Option<DuelWarnings>,
    /// Both sides are players'.
    players: bool,
}

/// The chat's sounds of `art` by `read`, those it has.
pub(crate) fn samples(art: &ClockArt, mut read: impl FnMut(&str) -> Option<Pcm>) -> Samples {
    let files = Voice::ALL.map(|voice| art.file(voice));
    (files.iter())
        .filter_map(|file| Some(((*file).to_owned(), read(file)?)))
        .collect()
}

/// The map's chat over the exchange screen as it opens (E24 M6 T9): [`Voices::new`] with the
/// samples of the sound's `library`.
pub(crate) fn over_the_meeting<'t>(
    s: &dyn Session,
    (texts, art, library): (&'t Catalogue, &ClockArt, Option<&Library>),
    lines: (&[ChatLine], u32),
    now: u64,
) -> Voices<'t> {
    let samples = library.map_or_else(Samples::new, |library| {
        samples(art, |name| library.sample(name).cloned())
    });
    Voices::new(s, (texts, art, &samples), lines, now)
}

impl<'t> Voices<'t> {
    /// The chat of the session `s`'s viewer with the map's `lines` as a window opens at the map's
    /// `t`, the host's `now`; its texts, its numbers and its sounds.
    pub(crate) fn new(
        s: &dyn Session,
        (texts, art, samples): (&'t Catalogue, &ClockArt, &Samples),
        (lines, t): (&[ChatLine], u32),
        now: u64,
    ) -> Self {
        let lengths = Voice::ALL.map(|voice| samples.get(art.file(voice)).map(length_of));
        Self {
            texts,
            chat: BattleChat::new(art, lines, lengths),
            names: s.names(),
            viewer: (s.colour(), s.humans()),
            ping: texts.text("map.chat.ping-word", &Args::new()),
            from: (t, now),
        }
    }

    /// Its lines shown at their next change alone ([`BattleChat::quiet`]).
    pub(crate) fn quiet(mut self) -> Self {
        self.chat = self.chat.quiet();
        self
    }

    /// The chat's time at the host's `now`: the map's clock on from the opening.
    fn at(&self, now: u64) -> i64 {
        let (t, began) = self.from;
        i64::from(t).saturating_add(i64::try_from(now.saturating_sub(began)).unwrap_or(i64::MAX))
    }

    /// The lines `typed` in the window sent through `s`: as its chat shows them.
    ///
    /// # Errors
    /// The session's.
    pub(crate) fn typed(&self, s: &mut dyn Session, typed: Vec<Sent>) -> Result<Vec<Said>, String> {
        (typed.into_iter())
            .map(|Sent { to, text }| {
                let (shown, line) = sent((to, text), &self.ping, (self.viewer.0, &self.viewer.1));
                s.say(&line).map(|()| shown)
            })
            .collect()
    }

    /// The lines `said` added at the host's `now`: a line of play's report each, and the sounds
    /// they play.
    pub(crate) fn add(&mut self, now: u64, said: Vec<Said>) -> (Vec<String>, Vec<String>) {
        let (mut notes, mut sounds) = (Vec::new(), Vec::new());
        for said in said {
            notes.push(format!("a line in the chat: {}", self.text(&said)));
            sounds.extend(self.chat.say(self.at(now), said));
        }
        (notes, sounds)
    }

    /// A draw at the host's `now`: the lines shown, oldest first, where they changed.
    pub(crate) fn draw(&mut self, now: u64) -> Option<Vec<String>> {
        let at = self.at(now);
        (self.chat.draw(at)).then(|| {
            self.chat
                .shown()
                .iter()
                .map(|said| self.text(said))
                .collect()
        })
    }

    /// The line as shown, each player named as on the map.
    fn text(&self, said: &Said) -> String {
        clock::said_text(self.texts, said, &|colour| {
            let own = self.names.get(&colour).map(String::as_str);
            h3_map_view::turn::seat_name(self.texts, colour, own)
        })
    }

    /// The chat's lines as the window leaves them, by the map's clock: under a battle it stood at
    /// the opening (`stood`, the host's time now), under any other window it ran on.
    pub(crate) fn left(&self, stood: Option<u64>) -> Vec<ChatLine> {
        let (t, _) = self.from;
        self.chat
            .left(stood.map_or(0, |now| self.at(now).saturating_sub(i64::from(t))))
    }
}

impl<'t> Talk<'t> {
    /// [`Voices::new`] of a battle handed over.
    pub(crate) fn new(
        s: &dyn Session,
        art: (&'t Catalogue, &ClockArt, &Samples),
        lines: (&[ChatLine], u32),
        now: u64,
    ) -> Self {
        Self {
            voices: Voices::new(s, art, lines, now),
            duel: None,
            players: false,
        }
    }

    /// A host pass of the battle's `seat` at the host's `now` (E24 M8 T8a: the map's hand-over's
    /// and one fought before its view, [`super::before`]) with the lines typed in it since, a
    /// dialog over it or not (`covered`): the session's ([`Session::serve`]), then the chat.
    ///
    /// # Errors
    /// The session's.
    pub(crate) fn pass(
        &mut self,
        s: &mut dyn Session,
        (seat, now): (&mut GameSeat, u64),
        (typed, covered): Typed,
    ) -> Result<Served, String> {
        let mut said = self.voices.typed(s, typed)?;
        let refused = s.serve(seat)?;
        let attacker = seat.seat() == h3_protocol::wire::Seat::Attacker;
        if let Some(side) = s.side_clock(now, attacker) {
            let warnings = self
                .duel
                .get_or_insert_with(|| DuelWarnings::new(side.base));
            said.extend(warnings.poll(side.left, side.running).map(Said::from));
        }
        let opening = seat.record().and_then(Record::first_snapshot);
        self.players = opening.is_some_and(|o| o.sides.iter().all(|side| side.colour.is_some()));
        let left = s.reopens();
        // Heard in a battle left with its connection: the chat's after it; behind a dialog: once it
        // closed.
        if !left && !covered {
            said.extend(s.heard());
        }
        let mut notes = s.notes();
        let (lines, sounds) = self.voices.add(now, said);
        notes.extend(lines);
        let chat = (!covered).then(|| self.voices.draw(now)).flatten();
        Ok(Served {
            refused,
            chat,
            sounds,
            notes,
            left,
        })
    }

    /// The chat's lines as the battle leaves them at the host's `now`, by the map's clock, which
    /// stands at the hand-over.
    pub(crate) fn left(&self, now: u64) -> Vec<ChatLine> {
        self.voices.left(Some(now))
    }

    /// Whether the battle was against another player's side: the turn's timer stopped through it,
    /// with a limit of its own or without.
    pub(crate) const fn against_a_player(&self) -> bool {
        self.players
    }
}
