//! The walk's Town Portal node (`ai_hero_walk` 0x42FEE0 at 0x4301BA and 0x4304DD..0x430539, read
//! again at E31 T6c2b; survey §1.10; CPU-WLK-014).

use h3_adventure::{AdventureSpell, HeroOnMap, Pos};

use super::super::plan::{portal, spell_of};
use super::{Ctx, Next, Phase, Walk};
use crate::{Actor, GameCommand, legal_cast_targets};

/// The walk at its first node marked `TOWN_PORTAL` (`pathfinder_town_portal_mark` 0x56B363;
/// tested after the Castle Gate's mark, at the path's first node alone, 0x4301BA..0x4301C0;
/// CPU-WLK-014), the node's tile `to`, a town's entrance. The original moves the hero there
/// (`hero_relocate` 0x41D930), spends spell 9's mana on its tile (`hero_spell_cost` 0x4E5240,
/// `hero_spend_mana` 0x4D92D0) and takes 300 points, 200 at Expert, at least 0, with no test
/// (0x430520..0x430539), and ends the walk: no learning, no transport goal (those are
/// `hero_relocate_spell` 0x41D360's, the human's cast). The engine has the human's cast only
/// (TWN-TPT-001 to -003; AI-Q80, `AI-STUB-43`): its `Cast` of Town Portal, from Advanced with the
/// node's tile as its target (one of the cast's destinations, `legal_cast_targets`), below it
/// without a target where the engine's own destination is the node's (the team's nearest town,
/// the level ignored: CPU-PLN-011's answer offers no other) and the game accepts it; the walk's
/// end. A cast the engine refuses ends the walk with the points 0, the hero not moved: below the
/// cast's points (the original's jump with what it has, at least 0; the hero jumps the next
/// day), or a state changed since the plan.
// rule: CPU-WLK-014
pub(super) fn portal(ctx: &mut Ctx<'_>, walk: &mut Walk, hero: &HeroOnMap, to: Pos) -> Next {
    let (state, rules) = (ctx.state, ctx.rules);
    let command = spell_of(rules, AdventureSpell::TownPortal).and_then(|spell| {
        let actor = Actor::Player(ctx.player);
        let targets = legal_cast_targets(state, rules, actor, (hero.id, spell));
        let target = targets.contains(&to).then_some(to);
        let cast = GameCommand::Cast {
            hero: hero.id,
            spell,
            target,
        };
        let sent = target.is_some()
            || (portal::destination(state, hero.owner, hero.pos).map(|(_, at)| at) == Some(to)
                && ctx.accepts(&cast));
        sent.then_some(cast)
    });
    command.map_or_else(
        || {
            ctx.zero(hero.id);
            Next::End
        },
        |command| {
            walk.phase = Phase::Over;
            Next::Command(command)
        },
    )
}
