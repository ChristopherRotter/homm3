//! The combinations' questions of play's gains (E24 M6 T6h, `docs/epics/E24-design-m6.md` §6.48;
//! `MCL-STUB-111` lifted): what the original's `hero_give_artifact` 0x4E3070 asks in SoD of an
//! equipped part that completes its combination, where the viewer's hero gained it.
//!
//! - **What was gained** is the engine's: the hero's details in the session's view before a
//!   command and after it (`h3_map_view::gained::completed`), the player's memory the session's
//!   (`Session::combinations`, the hero screens').
//! - **On the map** ([`Gains`]): a walk's visit, an answer's reward, a guards' battle's rest and
//!   Space's visit: the question is posed in the visit the view shows, after its boxes (before
//!   the artifacts' box of Pandora's rewards), hosted: its answer play's, then the visit's rest.
//!   A visit the view tells nothing of (a Wagon's) shows the question alone.
//! - **Its yes** the engine's assembly (`Manage::Assemble`, at the part's worn position): at once,
//!   or while the engine holds a decision open (a market's window, a level-up) once it is closed
//!   ([`Assemblies`]); a refusal is told in play's report, the parts kept.
//!
//! *Provisional* (the agent's): the assembly held back while a decision is open shows nothing
//! else than the original's (no window over the map shows the hero's worn artifacts then).

use std::collections::BTreeSet;

use h3_battle_client::battle::Remote as _;
use h3_battle_client::game_seat::GameSeat;
use h3_content::Ruleset;
use h3_contracts::PlayerId;
use h3_map_view::finds::HeroShown;
use h3_map_view::gained::{self, Completed};
use h3_map_view::reach::{HiddenAsked, Pick};
use h3_map_view::timeline::{Answer, Found, HiddenAsk, Move, Question, Start};
use h3_protocol::wire::game::{GameCommand, HeroDetails, Manage};

use crate::host::Host;
use crate::hot_seat::Seats;
use crate::paint::Painter;
use crate::window::Session;

/// The details of the viewer's hero `hero` as the session holds them, in SoD alone (the
/// original's test of the map's version, 0x4E30AB).
fn details(s: &dyn Session, hero: u16) -> Option<HeroDetails> {
    if !s.sod() {
        return None;
    }
    gained::details(&s.view()?, hero).cloned()
}

/// The viewer's hero whose gain is awaited, with its details before the command that may give it.
#[derive(Debug, Clone, Default)]
pub(crate) struct Before(Option<(u16, HeroDetails)>);

impl Before {
    /// Hero `hero`'s details in the session now.
    pub(crate) fn of(s: &dyn Session, hero: Option<u16>) -> Self {
        Self(hero.and_then(|hero| Some((hero, details(s, hero)?))))
    }

    /// The combinations the hero's gain since completes, each asked once by the session's memory,
    /// which keeps them; the next gain is told against its details now.
    pub(crate) fn asked(&mut self, s: &mut dyn Session) -> Vec<Completed> {
        let Some((hero, before)) = &mut self.0 else {
            return Vec::new();
        };
        let Some(after) = details(&*s, *hero) else {
            return Vec::new();
        };
        let mut remembered = s.combinations();
        let done = gained::completed(s.rules().core(), (before, &after), &mut remembered);
        s.remember(remembered);
        *before = after;
        done
    }
}

/// What the hero a human wins a battle with takes of the hero it beats completes
/// (`battle_capture_artifacts` 0x46A070 through `hero_give_artifact` 0x4E3070, design-m6 §6.48): the
/// humans' heroes in the battle shown with their details before it, whether its end was looked
/// at, and the assemblies each human's yes asked for, until its own turn's view takes them (E24 L2,
/// R-l2-6: a hero attacked in a computer's turn wins in it, another human's of a hot seat too).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Spoils {
    /// The battle, by its opening's number in the game's record.
    battle: Option<u32>,
    before: Vec<(PlayerId, u16, HeroDetails)>,
    /// The asked human's hero that won.
    winner: Option<u16>,
    yes: Vec<(PlayerId, u16, u32)>,
}

impl Spoils {
    /// A host pass of the battle of `seat` the human `fighter` fights in the view (the viewer, or
    /// another of a hot seat a computer attacked), once the pass handed its messages over: a new
    /// battle's heroes' details kept; at its end what the winner's hero took completed
    /// (`completed`, each human by its own memory): the fighter's asked by the battle before its
    /// result window, another human's left to it, remembered alone. The answers since into `lines`.
    pub(crate) fn pass<H: Host>(
        &mut self,
        seats: &mut Seats<H>,
        seat: &mut GameSeat,
        (fighter, core): (PlayerId, &Ruleset),
        lines: &mut Vec<String>,
    ) {
        let Some(at) = seat.in_game() else { return };
        let own = |seats: &Seats<H>, player: PlayerId, hero: u16| {
            let view = seats.seat(player)?.view.as_ref()?;
            gained::details(view, hero).cloned()
        };
        if self.battle != Some(at.opened) {
            *self = Self {
                battle: Some(at.opened),
                yes: core::mem::take(&mut self.yes),
                ..Self::default()
            };
            let every = (0..=u8::MAX).map(PlayerId::new);
            for player in every.take_while(|&player| seats.seat(player).is_some()) {
                for hero in at.heroes.into_iter().flatten() {
                    let details = own(seats, player, hero);
                    self.before.extend(details.map(|d| (player, hero, d)));
                }
            }
        }
        // Only a hero's artifacts: a guards' reward's question is the map's ([`Gains::pose`]).
        if seat.over() && !seat.captured().is_empty() {
            for (player, hero, before) in core::mem::take(&mut self.before) {
                let Some(after) = own(seats, player, hero) else {
                    continue;
                };
                let mut remembered =
                    (seats.seat(player)).map_or_else(BTreeSet::new, |s| s.combinations.clone());
                let done = gained::completed(core, (&before, &after), &mut remembered);
                seats.remember(player, remembered);
                if player == fighter && !done.is_empty() {
                    self.winner = Some(hero);
                    seat.assemble(done.iter().filter_map(|c| u16::try_from(c.whole).ok()));
                }
            }
        }
        for (whole, yes) in seat.take_assembled() {
            let answer = if yes { "yes" } else { "no" };
            lines.push(format!(
                "the beaten hero's combination {whole} answered {answer}"
            ));
            let hero = self.winner.filter(|_| yes);
            self.yes
                .extend(hero.map(|hero| (fighter, hero, u32::from(whole))));
        }
    }

    /// `player`'s yes to the combination `whole` on its hero `hero` over a hidden battle's end.
    pub(crate) fn add(&mut self, player: PlayerId, hero: u16, whole: u32) {
        self.yes.push((player, hero, whole));
    }

    /// The assemblies `player`'s yes asked for since the last call: hero and combination.
    pub(crate) fn take(&mut self, player: PlayerId) -> Vec<(u16, u32)> {
        let theirs = self.yes.extract_if(.., |(of, ..)| *of == player);
        theirs.map(|(_, hero, whole)| (hero, whole)).collect()
    }
}

/// The assemblies a yes asked for, not played yet: the engine takes none while it holds a decision
/// of the viewer's open.
#[derive(Debug, Clone, Default)]
pub(crate) struct Assemblies(Vec<(u16, u32)>);

impl Assemblies {
    /// Combination `whole`'s assembly on hero `hero`.
    pub(crate) fn add(&mut self, hero: u16, whole: u32) {
        self.0.push((hero, whole));
    }

    /// Those waiting played by the session `s` at the host's `now`, a line each into `lines`;
    /// nothing while a decision is open.
    ///
    /// # Errors
    /// The session's.
    pub(crate) fn play(
        &mut self,
        s: &mut dyn Session,
        now: u64,
        lines: &mut Vec<String>,
    ) -> Result<(), String> {
        if self.0.is_empty() || s.decision().is_some() {
            return Ok(());
        }
        for (hero, whole) in core::mem::take(&mut self.0) {
            let at = details(&*s, hero).and_then(|d| gained::part_at(s.rules().core(), &d, whole));
            let refused = match at {
                Some(at) => s.manage(
                    now,
                    GameCommand::Manage {
                        manage: Manage::Assemble { hero, at },
                    },
                )?,
                None => Some("no part of it worn".into()),
            };
            lines.push(match refused {
                None => format!("the combination {whole} assembled"),
                Some(why) => format!("the combination {whole}'s assembly refused: {why}"),
            });
        }
        Ok(())
    }
}

/// A question posed in a visit the map shows: its number among its visit's questions, the hero,
/// the combination and the visit's rest, its answer's.
#[derive(Debug, Clone)]
struct Due {
    nth: u8,
    hero: u16,
    whole: u32,
    rest: Answer,
}

/// Where a gain's question goes in what the view shows of its visit.
pub(crate) enum Shown<'a> {
    /// A visit's find, after its boxes.
    Found(&'a mut Found),
    /// An answer's or a battle's rest, after its boxes, or at the box that shows the artifact where
    /// the original gives it there (`true`: Pandora's rewards, `grant_rewards`; `gained::places`).
    Answer(&'a mut Answer, bool),
}

/// A question a hidden battle's end asks over the map before its result window (E24 L4): its battle,
/// its place among the battle's questions, the hero that won and the combination.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Spoil {
    battle: u32,
    k: usize,
    hero: u16,
    whole: u32,
}

/// The gains of the map's visits in play: the hero's details before the command, the questions
/// posed and not answered yet, the assemblies waiting and how many questions were posed.
#[derive(Debug, Default)]
pub(crate) struct Gains {
    before: Before,
    due: Vec<Due>,
    assemblies: Assemblies,
    posed: u8,
    /// What a hero beaten in a hidden battle left the winner to assemble, not answered yet.
    spoils: Vec<Spoil>,
}

impl Gains {
    /// A command of hero `hero` about to be played at the host's `now`: its details kept, an
    /// assembly that waited for a decision's close played first (told into `lines`).
    ///
    /// # Errors
    /// The session's.
    pub(crate) fn begin(
        &mut self,
        s: &mut dyn Session,
        hero: Option<u16>,
        (now, lines): (u64, &mut Vec<String>),
    ) -> Result<(), String> {
        self.assemblies.play(s, now, lines)?;
        self.before = Before::of(&*s, hero);
        self.due.clear();
        Ok(())
    }

    /// The start's bonus's combination `whole` on hero `hero` answered yes (E24 M6, design-m6
    /// §6.70), or a beaten hero's artifacts' ([`Spoils`]): its assembly with those waiting.
    pub(crate) fn start(&mut self, hero: u16, whole: u32) {
        self.assemblies.add(hero, whole);
    }

    /// The assemblies waiting played if the engine takes them now ([`Assemblies::play`]).
    ///
    /// # Errors
    /// The session's.
    pub(crate) fn assemble(
        &mut self,
        s: &mut dyn Session,
        (now, lines): (u64, &mut Vec<String>),
    ) -> Result<(), String> {
        self.assemblies.play(s, now, lines)
    }

    /// The combinations the artifacts `taken` of a hero beaten in the hidden battle `battle` complete
    /// for the winner `hero` (E24 L4, `MCL-STUB-125` lifted; `battle_capture_artifacts` 0x46A070
    /// before the result window), each a question over the map after the `told` ones of the battle, at
    /// the map's `at`: the hero's details before it are those it has now less what it took.
    ///
    /// # Errors
    /// A box that does not lay out.
    pub(crate) fn spoiled(
        &mut self,
        painter: &mut Painter<'_>,
        s: &mut dyn Session,
        (hero, taken): (u16, &[u16]),
        (battle, told, at): (u32, usize, u32),
    ) -> Result<Vec<HiddenAsk>, String> {
        let winner = s.winner(hero).filter(|_| !taken.is_empty());
        let Some((after, mut remembered)) = winner else {
            return Ok(Vec::new());
        };
        let before = gained::without(&after, taken);
        let done = gained::completed(s.rules().core(), (&before, &after), &mut remembered);
        s.winner_asked(hero, remembered);
        // What it took is no gain of the visit's.
        if let Some((_, known)) = self.before.0.as_mut().filter(|(h, _)| *h == hero) {
            *known = after;
        }
        let mut asks = Vec::new();
        for (k, Completed { whole, .. }) in (told..).zip(done) {
            self.spoils.push(Spoil {
                battle,
                k,
                hero,
                whole,
            });
            asks.push(HiddenAsk {
                at,
                dialog: painter.assembly_question(whole, None)?.asked,
                answer: None,
            });
        }
        Ok(asks)
    }

    /// The answer `asked` of a hidden battle's question of its spoils ([`Gains::spoiled`]): a yes' assembly
    /// kept by the session until its player's own turn ([`Session::spoils`]); whether the question is
    /// one.
    pub(crate) fn spoil(
        &mut self,
        s: &mut dyn Session,
        asked: &HiddenAsked,
        lines: &mut Vec<String>,
    ) -> bool {
        let of = |q: &Spoil| (q.battle, q.k) == (asked.battle, asked.k);
        let Some(at) = self.spoils.iter().position(of) else {
            return false;
        };
        let Spoil { hero, whole, .. } = self.spoils.remove(at);
        lines.push(format!(
            "the beaten hero's combination {whole} answered {}",
            if asked.ok { "yes" } else { "no" }
        ));
        if asked.ok {
            s.winner_assembles(hero, whole);
        }
        true
    }

    /// The questions of what the command gave, posed in what the view shows of it, `shown`. A
    /// beaten hero's artifacts are asked of over the battle's screen ([`Spoils`]), or over the map
    /// where the battle is hidden ([`Gains::spoiled`]).
    ///
    /// # Errors
    /// A box that does not lay out.
    pub(crate) fn pose(
        &mut self,
        painter: &mut Painter<'_>,
        s: &mut dyn Session,
        shown: Shown<'_>,
    ) -> Result<(), String> {
        let Some(hero) = self.before.0.as_ref().map(|(hero, _)| *hero) else {
            return Ok(());
        };
        let asked = self.before.asked(s);
        // Each in its gift's order, with the boxes its question comes after.
        let places = match &shown {
            // An event's rewards as Pandora's (`grant_rewards` 0x49FA90 too, 0x4A0FAA).
            Shown::Found(found) if found.event => painter.gifts(&found.first, true, asked),
            Shown::Found(_) => asked.into_iter().map(|gain| (0, gain)).collect(),
            Shown::Answer(answer, granted) => painter.gifts(&answer.boxes, *granted, asked),
        };
        let mut place = Some(shown);
        // The boxes shown before the last question posed.
        let mut from = 0;
        for (at, Completed { whole, .. }) in places {
            let nth = gained::FIRST | self.posed;
            self.posed = (self.posed + 1) % gained::FIRST;
            let question = painter.assembly_question(whole, Some(nth))?;
            let mut rest = Answer::default();
            let ask = |left: Answer| -> Question {
                rest = left;
                question
            };
            match (place.take(), self.due.last_mut()) {
                (Some(Shown::Found(found)), _) if found.event => gained::pose_event(found, at, ask),
                (Some(Shown::Found(found)), _) => gained::pose_find(found, ask),
                (Some(Shown::Answer(answer, _)), _) => gained::pose(answer, at, ask),
                // Another combination of the same command's gain: in what the one before it left,
                // as it closes or after the boxes between them.
                (None, Some(before)) => gained::pose(&mut before.rest, at - from, ask),
                (None, None) => return Ok(()),
            }
            from = at;
            self.due.push(Due {
                nth,
                hero,
                whole,
                rest,
            });
        }
        Ok(())
    }

    /// The finds `gone` of the visits that go on after a guard's (E24 L4, `crate::window::after`), each
    /// with the visitor's status `shown` after it and the questions of what it gave.
    ///
    /// # Errors
    /// As [`Gains::pose`]'s.
    pub(crate) fn told(
        &mut self,
        painter: &mut Painter<'_>,
        s: &mut dyn Session,
        (mut gone, shown): (Vec<Found>, Option<HeroShown>),
    ) -> Result<Vec<Found>, String> {
        for found in &mut gone {
            found.gain.shown = shown.filter(|_| found.fight.is_none());
            if found.fight.is_none() && found.ask.is_none() {
                self.pose(painter, s, Shown::Found(found))?;
            }
        }
        Ok(gone)
    }

    /// The questions of what the walk gave, posed in its visit's find among `found`, its new
    /// finds, or alone at its end where the view tells nothing of the visit: `walk` its last
    /// move and its place among the walks.
    ///
    /// # Errors
    /// A box that does not lay out.
    pub(crate) fn walk(
        &mut self,
        painter: &mut Painter<'_>,
        s: &mut dyn Session,
        (walk, found): ((&Move, usize), &mut Vec<Found>),
    ) -> Result<(), String> {
        let plain = |f: &&mut Found| f.fight.is_none() && f.ask.is_none();
        if let Some(found) = found.iter_mut().rev().find(plain) {
            return self.pose(painter, s, Shown::Found(found));
        }
        let (moved, k) = walk;
        let stop = moved.stops.unwrap_or(moved.tiles.len());
        let end = stop.checked_sub(1).and_then(|at| moved.tiles.get(at));
        if let (true, Some(&end)) = (found.is_empty(), end) {
            let mut alone = gained::alone(end, k);
            self.pose(painter, s, Shown::Found(&mut alone))?;
            found.extend(alone.ask.is_some().then_some(alone));
        }
        Ok(())
    }

    /// The question `nth` of a visit answered with `pick` at the host's `now`: a yes' assembly
    /// played (or kept until the open decision closes), then what the visit still shows, the
    /// hero's status after it; none where the question is no gain's.
    ///
    /// # Errors
    /// The session's.
    pub(crate) fn answer(
        &mut self,
        s: &mut dyn Session,
        (nth, pick): (u8, Pick),
        (now, lines): (u64, &mut Vec<String>),
    ) -> Result<Option<Answer>, String> {
        let Some(at) = self.due.iter().position(|due| due.nth == nth) else {
            return Ok(None);
        };
        let Due {
            hero,
            whole,
            mut rest,
            ..
        } = self.due.remove(at);
        let yes = pick == Pick::Yes;
        lines.push(format!(
            "the combination {whole}'s question answered {}",
            if yes { "yes" } else { "no" }
        ));
        if yes {
            self.assemblies.add(hero, whole);
            self.assemblies.play(s, now, lines)?;
            let now_shown = s.facts(hero).map(|facts| HeroShown::of(&facts));
            for gain in [&mut rest.gain, &mut rest.after] {
                if gain.shown.is_some() {
                    gain.shown = now_shown;
                }
            }
        }
        Ok(Some(rest))
    }
}

/// Whether what the battle `battle` of `start` leaves is a grant of rewards, whose artifacts are given each
/// before the box that shows it: Pandora's Box's, whose answer began it ([`Painter::grants`]), or an
/// event's.
pub(crate) fn of_battle(start: &Start, battle: u32, painter: &Painter<'_>) -> bool {
    let began = |a: &Answer| a.fight.as_ref().is_some_and(|f| f.battle == battle);
    let answers = start.host.iter().flat_map(|h| &h.answers);
    let fired = |f: &Found| f.event && f.fight.as_ref().is_some_and(|f| f.battle == battle);
    start.finds.iter().any(fired)
        || (answers.into_iter().find(|(_, a)| began(a)))
            .and_then(|(key, _)| start.finds.get(key.find))
            .is_some_and(|found| painter.grants(found))
}
