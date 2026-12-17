//! The walk's Castle Gate node (`ai_hero_walk` 0x42FEE0 at 0x4301B1 and 0x4303C3..0x4304DB, read
//! whole again at E31 T6c2a; survey §1.10; CPU-WLK-013).

use h3_adventure::{HeroOnMap, Pos};
use h3_contracts::TownId;
use h3_towns::{BuildingId, TownCommand};

use super::{Ctx, Next, Phase, Walk};
use crate::computer::slips;
use crate::{GameCommand, GameRuleset, GameState};

/// The walk at a node marked `CASTLE_GATE` (`pathfinder_castle_gate_mark` 0x56AA7E; tested at
/// every node before the Town Portal and the Door, 0x4301B1; CPU-WLK-013), the node's tile `to`:
/// the gate (building 22) bought in the town whose entrance the hero stands on (`town_at_entrance`
/// 0x4BB870 of the hero's tile, 0x4303C3..0x430433), then in the town at `to` (0x430438..
/// 0x43049E), each where it was never built (`town_has_building` 0x4305A0 with the flag), as the
/// engine's `TownCommand::Build`, one a call, the walk staying at the node; then the jump
/// (`hero_relocate` 0x41D930 with the points less 100, at least 0, 0x4304A3..0x4304D6): the
/// engine's `TownCommand::CastleGate`, which takes the original computer's form under AI-QUIRK-1's
/// flag (TWN-CGT-002: the 100 points, no arrival) and is free without it (survey §5.5 #58's fixed
/// side: the plan prices the jump 0 points, CPU-PTH-008), and the walk's end. The original tests
/// no purchase (`town_buy` 0x5BF3C0's result) and jumps even through a gate it failed to buy; the
/// engine refuses such a jump (TWN-CGT-001: `NoGate`, `Target`), so a purchase or a jump the
/// engine refuses ends the walk with the points 0 (as a boat's failed purchase, CPU-WLK-006), the
/// hero not moved: the plan offers neither (CPU-PLN-010: a gate bought needs the treasury's cover
/// and the buy test, an ally's never), unless the treasury changed since.
// rule: CPU-WLK-013
pub(super) fn gate(ctx: &mut Ctx<'_>, walk: &mut Walk, hero: &HeroOnMap, to: Pos) -> Next {
    let (state, rules) = (ctx.state, ctx.rules);
    let map = state.adventure().map();
    let (from, target) = (map.town_at(hero.pos), map.town_at(to));
    let missing = [from, target]
        .into_iter()
        .flatten()
        .find_map(|town| unbuilt(state, rules, town).map(|gate| (town, gate)));
    let command = match missing {
        Some((town, building)) => Some(TownCommand::Build { town, building }),
        None => {
            walk.phase = Phase::Over;
            let jump = from.zip(target);
            // The fixed side's free jump (E31 T6g, AI-Q93): the town it leaves is closed in the
            // hero's gate answers for the rest of the turn, or two towns could trade the hero
            // back and forth for ever (A Warm and Familiar Place, strict-fixed, Expert).
            if let Some((town, _)) = jump.filter(|_| !slips(rules)) {
                ctx.turn.left_by_gate(hero.id, town);
            }
            jump.map(|(town, target)| TownCommand::CastleGate { town, target })
        }
    };
    let command = command
        .map(GameCommand::Town)
        .filter(|command| ctx.accepts(command));
    command.map_or_else(
        || {
            ctx.zero(hero.id);
            Next::End
        },
        Next::Command,
    )
}

/// The gate of `town` when it was never built (`town_has_building` 0x4305A0 of 22 with the flag:
/// its record's building of role `castle_gate` not in the town's ever-built set,
/// `h3_towns::castle_gate_built`); none for a town that built it, or whose faction has none.
fn unbuilt(state: &GameState, rules: &GameRuleset, town: TownId) -> Option<BuildingId> {
    let part = rules.towns();
    let record = state.towns().get(town);
    let built = record.is_some_and(|record| h3_towns::castle_gate_built(record, part));
    record
        .and_then(|record| part.town(record.faction()))
        .and_then(|faction| faction.buildings.iter().position(|b| b.roles.castle_gate))
        .and_then(BuildingId::from_index)
        .filter(|_| !built)
}
