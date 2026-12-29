//! The adventure options, the puzzle map, the scenario information and the dig in play (E24 L8,
//! `docs/epics/E24-design-last.md` §9.80 to §9.84): the window of the map's loop's request
//! ([`ScreenAsked`]) opened over the map, how it closed handed back ([`Opened::shut`]), and what a
//! dig told (`GameCommand`'s `Dig`, `hero_dig` 0x40EC90) laid out for the loop ([`dig`]).

use std::sync::Arc;

use h3_map_view::adventure_options::{DIG, Enabled};
use h3_map_view::engine::Creatures;
use h3_map_view::layout::AdventureLayout;
use h3_map_view::scenario_information::Sources;
use h3_map_view::timeline::Sighted;
use h3_map_view::timeline::screens::{Dig, Dug, Shut};
use h3_map_view::turn::seat_name;
use h3_protocol::wire::game::{AdventureEvent, AdventureReject, GameEvent, Scenario};
use h3_render::Bugs;
use h3_ui::message::MessageBox;
use h3_ui::text::{Args, Catalogue};
use h3_view::shell::scenario::Informed;

use crate::dialogs::Attended;
use crate::{options_play, others_play, puzzle_play};

/// The Grail's number among the artifacts (0x40F03B).
const GRAIL: u16 = 2;

/// A window of theirs open.
pub(crate) enum Opened<'s, 'a> {
    Options(options_play::Hosted<'s, 'a>),
    Puzzle(puzzle_play::Hosted<'s, 'a>),
    Scenario(Box<dyn Attended + 's>),
    Others(Box<others_play::Hosted<'s, 'a>>),
}

impl Opened<'_, '_> {
    /// The window as the map's host runs it.
    pub(crate) fn dialog(&mut self) -> &mut (dyn Attended + '_) {
        match self {
            Self::Options(dialog) => dialog,
            Self::Puzzle(dialog) => dialog,
            Self::Scenario(dialog) => dialog.as_mut(),
            Self::Others(dialog) => dialog.as_mut(),
        }
    }

    /// How it closed, for the map's loop.
    pub(crate) fn shut(&self) -> Shut {
        match self {
            Self::Options(dialog) => Shut::Options(dialog.chosen()),
            Self::Puzzle(_) => Shut::Puzzle,
            Self::Scenario(_) => Shut::Scenario,
            Self::Others(_) => Shut::Replay,
        }
    }

    /// What it is called in play's report.
    pub(crate) const fn name(&self) -> &'static str {
        match self {
            Self::Options(_) => "adventure options",
            Self::Puzzle(_) => "puzzle map",
            Self::Scenario(_) => "scenario information",
            Self::Others(_) => "others' last turns",
        }
    }
}

/// Why the game did not take a dig (`crate::window::Session::dig`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Undug {
    /// The game's own reason.
    Game(AdventureReject),
    /// Another, in the report's words (the turn over, the connection lost).
    Other(String),
}

/// The keys of the boxes of what became of a dig (its events `told`, or why it was not taken), in
/// their order, and whether the hero is lifted before them (0x40ED7E: past the refusals for its
/// points and its backpack).
fn words(told: &Result<Vec<GameEvent>, Undug>, texts: &Catalogue) -> (Vec<String>, bool) {
    let say = |key: &str| texts.text(key, &Args::new());
    match told {
        Err(Undug::Game(AdventureReject::NotFullDay {})) => (vec![say(DIG[0])], false),
        Err(Undug::Game(AdventureReject::BackpackFull {})) => (vec![say(DIG[1])], false),
        Err(Undug::Game(AdventureReject::Water {})) => (vec![say(DIG[2])], true),
        Err(Undug::Game(AdventureReject::NotDiggable {})) => (vec![say(DIG[3])], true),
        Err(_) => (Vec::new(), false),
        Ok(events) if found(events) => {
            // 0x40F01C: the text and the artifact's name after it, then the artifact's own.
            let known = |key: String| texts.known(&key, &Args::new()).unwrap_or_default();
            let name = known(format!("artifact.{GRAIL}"));
            let first = format!("{}{name}", say(DIG[4]));
            (vec![first, known(format!("artifact-text.{GRAIL}"))], true)
        }
        Ok(_) => (vec![say(DIG[5])], true),
    }
}

/// Whether the dig of `events` found the Grail.
fn found(events: &[GameEvent]) -> bool {
    events.iter().any(|e| {
        matches!(
            e,
            GameEvent::Adventure {
                event: AdventureEvent::Dug {
                    found: Some(true),
                    ..
                }
            }
        )
    })
}

/// What a dig tells the map's loop: its boxes laid out by `lay`, and of a dig taken what its record
/// showed of the map (`seen`), how long its sound is heard (`sample`) and the hero's points and
/// whether it can move after it (`left`).
///
/// # Errors
/// A box does not lay out.
pub(crate) fn dig(
    told: &Result<Vec<GameEvent>, Undug>,
    texts: &Catalogue,
    lay: &mut dyn FnMut(&str) -> Result<Arc<MessageBox>, String>,
    (seen, sample, left): (Sighted, Option<u32>, (i32, bool)),
) -> Result<Dig, String> {
    let (words, lifts) = words(told, texts);
    let boxes = words.iter().map(|text| lay(text));
    Ok(Dig {
        boxes: boxes.collect::<Result<_, _>>()?,
        lifts,
        dug: told.as_ref().ok().map(|events| Dug {
            seen,
            found: found(events),
            sample,
            points: left.0,
            can_move: left.1,
        }),
    })
}

/// What the windows are opened with: the map client's layout, archives, tables, the factions' keys,
/// the profile.
#[derive(Clone, Copy)]
pub(crate) struct Fixed<'a> {
    pub layout: &'a AdventureLayout,
    pub archives: &'a [h3_formats::lod::LodArchive<'a>],
    pub tables: &'a h3_map_view::tables::Tables,
    pub factions: &'a [String],
    pub bugs: Bugs,
}

impl<'a> Fixed<'a> {
    /// What the scenario information tells of the session `s`'s game (E24 L8b), `told` the game's
    /// answer: the map's header, the players' rows, the conditions' words.
    ///
    /// # Errors
    /// The session has no view, or told no map's header.
    pub(crate) fn informed(
        self,
        s: &dyn crate::window::Session,
        told: Option<&Scenario>,
    ) -> Result<Informed, String> {
        let view = s.view().ok_or("no view yet")?;
        let told = told.ok_or("the session tells none")?;
        let map = told.map.as_ref().ok_or("no map's header was told")?;
        let texts = &self.tables.texts;
        let creatures = Creatures::new(s.rules());
        let sources = Sources {
            view: &view,
            told,
            texts,
            creature: &|handle| creatures.number(handle),
        };
        let names = s.names();
        // A human without a name of its own by its colour's, as the client names it everywhere
        // (CLT-Q100 (b)); the original's shows the record's, empty in a single scenario.
        let name = |colour: u8| match self.bugs {
            Bugs::Original => names.get(&colour).cloned().unwrap_or_default(),
            Bugs::Fixed => seat_name(texts, colour, names.get(&colour).map(String::as_str)),
        };
        let humans = view.players.iter().filter(|p| p.human).count();
        let mut entry = crate::setup::entry(map);
        (entry.victory, entry.loss) = sources.marks();
        Ok(Informed {
            title: texts.text(h3_map_view::scenario_information::KEYS[0], &Args::new()),
            entry,
            rows: sources.rows(&name),
            local: s.colour(),
            difficulty: told.difficulty,
            duration: s.duration(),
            handicaps: s.online() || humans > 1,
            victory: sources.victory(),
            loss: sources.loss(),
        })
    }

    /// The adventure options over the session `s` ([`options_play::Hosted::open`]).
    ///
    /// # Errors
    /// As its.
    pub(crate) fn options<'s>(
        self,
        s: &'s mut dyn crate::window::Session,
        enabled: Enabled,
        hovered: Option<u16>,
    ) -> Result<Opened<'s, 'a>, String> {
        let fixed = options_play::Fixed {
            layout: self.layout,
            archives: self.archives,
            catalogue: &self.tables.texts,
            player: s.colour(),
            bugs: self.bugs,
        };
        options_play::Hosted::open(s, fixed, enabled, hovered).map(Opened::Options)
    }

    /// The puzzle map's parts, for the player `player`.
    pub(crate) const fn puzzle(self, player: u8) -> puzzle_play::Fixed<'a> {
        puzzle_play::Fixed {
            layout: self.layout,
            archives: self.archives,
            tables: self.tables,
            factions: self.factions,
            player,
            bugs: self.bugs,
        }
    }
}

#[cfg(test)]
mod tests;
