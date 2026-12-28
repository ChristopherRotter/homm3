//! The Castle Gate's town list and its jump in the replay (E24 M7 T6e4,
//! `docs/epics/E24-design-m7.md` §7.80): the list play's own ([`crate::town_play::gate::Gate`])
//! on the engine game's view, its OK the engine's `CastleGate` there, the arriving visitor's boxes
//! from its events in both modes (the kept live parts hold none).

use h3_game::{Actor, Viewer};
use h3_map_view::layout::AdventureLayout;
use h3_map_view::tables::ViewArt;
use h3_map_view::town::visit::VisitedTown;
use h3_protocol::map::game::{command_to_engine, events};
use h3_protocol::wire::game::GameCommand;
use h3_render::Bugs;
use h3_ui::text::Catalogue;

use super::{Engine, RED};
use crate::town_play::{self, Over};

impl Engine {
    /// The Castle Gate's town list of the town shown, laid out from Red's view as play's.
    ///
    /// # Errors
    /// The facts do not read, or the engine would refuse the visitor.
    pub(super) fn gate(
        &self,
        given: (&AdventureLayout, &ViewArt, &Catalogue),
        battle: &h3_view::tables::Tables,
    ) -> Result<Over, String> {
        let facts = self.facts(given, battle)?;
        let laid = town_play::gate::Gate::lay(
            (&self.view(), &self.begun.rules),
            (&facts, self.place),
            (&given.0.town_gate, given.2),
            (0, false, Bugs::Original),
        );
        let gate = laid.ok_or("a visitor the engine does not send")?;
        Ok(Over::Gate(Box::new(gate)))
    }

    /// `command`, the list's OK to the town `target`, played as Red's: the town shown the target
    /// from now, with its place in Red's list and the arrival's visit; the engine's refusal (its
    /// error's name) else.
    pub(super) fn jump(
        &mut self,
        command: GameCommand,
        target: u16,
        given: (&AdventureLayout, &ViewArt, &Catalogue),
        battle: &h3_view::tables::Tables,
    ) -> Result<Result<town_play::levels::Visiting, String>, String> {
        let command = command_to_engine(command).map_err(|e| format!("{e:?}"))?;
        let visited = VisitedTown::of(&self.view(), target, &[0]);
        let mut told = Vec::new();
        let begun = &mut self.begun;
        let player = Actor::Player(RED);
        if let Err(why) = h3_game::apply(&mut begun.state, &begun.rules, player, command, &mut told)
        {
            return Ok(Err(format!("{why:?}")));
        }
        let facts = self.facts(given, battle)?;
        self.place = (facts.list.iter())
            .position(|l| l.town == target)
            .ok_or("the town jumped to is not in Red's list")?;
        let facts = self.facts(given, battle)?;
        let events = events(&told, Viewer::Player(RED));
        let view = self.view();
        Ok(Ok(town_play::levels::visiting(
            &events,
            ([None, facts.heroes[1]], visited, &[None, None]),
            (Some(&view), &self.begun.rules),
            given.2,
        )))
    }
}
