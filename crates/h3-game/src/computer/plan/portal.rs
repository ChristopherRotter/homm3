//! The computer's answer to its search's Town Portal (E31 T6c2b, AI-Q80; CPU-PLN-011): what
//! `pathfinder_town_portal` 0x56B050 reads of the hero itself (`h3_adventure::search`'s
//! [`SearchJumps::portal`](h3_adventure::SearchJumps), CPU-PTH-009) and the engine's cast refuses.
//!
//! The original's walk takes the jump without the human's cast (`ai_hero_walk` 0x42FEE0 at
//! 0x4304DD: `hero_relocate` 0x41D930, the mana, the points less 300 or 200 at least 0). Since E09
//! T92c the engine casts it in that form for a computer player under AI-QUIRK-1's flag
//! (TWN-TPT-004, `town::travel::computer_portal`): the answer is then the search's own, every jump
//! it offers one the engine makes. Without the flag (or for a human player's seat) the engine
//! casts the human's (`hero_relocate_spell` 0x41D360; TWN-TPT-001 to -003), and the answer leaves
//! out the jumps that cast always refuses or sends elsewhere (the fixed side): the hero's ground,
//! and below Advanced a nearest town that is not the search's.

use h3_adventure::search::SearchPortal;
use h3_adventure::{AdventureSpell, HeroOnMap, Pos};
use h3_content::SpellId;
use h3_contracts::{PlayerId, TownId};

use super::super::fight;
use crate::{GameRuleset, GameState, town};

#[cfg(test)]
pub(in crate::computer) mod tests;

/// Town Portal's answer for `hero` ([`SearchJumps::portal`](h3_adventure::SearchJumps), CPU-PLN-011),
/// its spell `spell` castable as the original tests it (the caller's: available, its cost on the
/// hero's tile plus 20 within the mana, 0x56B074..0x56B09F) at the mastery `mastery` on its tile
/// (`hero_spell_mastery` 0x4E5080 on `hero_tile_spell_field` 0x4E4FA0): the mastery and the
/// jump's price, the adventure part's `portal_points` at it (the original's 300, 200 at Expert:
/// 0x56B2BA..0x56B2D5, as the walk takes them at 0x430520..0x430539). The points themselves are
/// not tested (the search prices the jump past the day's points, CPU-PTH-009). In the original
/// computer's form ([`town::travel::computer_portal`], TWN-TPT-004) always, the engine's jump
/// testing no points and no ground and going to the search's town; in the human's (the fixed
/// side), none where that cast refuses the jump whatever the hero's points ([`refused`]), and a
/// walk short of them waits a day (CPU-WLK-014). The fair variant's (`fair`) is the fixed side's on
/// every seat (AI-Q101): it jumps only where a human's cast would be taken and lead to the same
/// town, though on a computer's seat the engine makes the jump in the computer's form.
// rule: CPU-PLN-011
pub(in crate::computer) fn answer(
    state: &GameState,
    rules: &GameRuleset,
    (hero, fair): (&HeroOnMap, bool),
    (spell, mastery): (SpellId, u8),
) -> Option<SearchPortal> {
    // A part that binds Town Portal has its parameters (ADV-SPL-001).
    let points = rules.adventure().params().spells();
    let price = points.map_or(0, |params| {
        params.portal_points[usize::from(mastery.min(3))]
    });
    let jumps = !fair && town::travel::computer_portal(state, rules, hero.owner);
    (jumps || !refused(state, rules, hero, (spell, mastery)))
        .then_some(SearchPortal { mastery, price })
}

/// Whether the engine's cast of Town Portal in the human's form refuses `hero`'s jump at
/// `mastery`, or sends it elsewhere, whatever its points (AI-Q80: the human's cast, TWN-TPT-001,
/// -002, GAM-SPL-001, against the original computer's walk, which tests neither): on a special
/// ground whose highest spell level is below the spell's (Cursed Ground) or on an anti-magic
/// garrison's tile; and below Advanced (no target, [`AdventureSpell::targets_at`]) where the
/// engine's destination ([`destination`]: the team's nearest town, the level ignored) is not the
/// search's (the owner's nearest town on the hero's level, 0x56B18F..0x56B23E).
fn refused(
    state: &GameState,
    rules: &GameRuleset,
    hero: &HeroOnMap,
    (spell, mastery): (SpellId, u8),
) -> bool {
    let ground = fight::ground(state, rules, hero.pos);
    let level = rules.core().spell(spell).map_or(u8::MAX, |s| s.level);
    let field = ground
        .battlefield
        .and_then(|id| rules.battle().battlefield(id));
    if field.is_some_and(|field| level > field.max_spell_level) || ground.no_casting {
        return true;
    }
    if AdventureSpell::TownPortal.targets_at(mastery) {
        return false;
    }
    let searched = own_nearest(state, hero.owner, hero.pos).map(|(town, _)| town);
    searched != team_nearest(state, hero.owner, hero.pos).map(|(town, _)| town)
}

/// Where the engine's Town Portal below Advanced sends `player`'s hero on `from`: in the
/// original computer's form ([`town::travel::computer_portal`], TWN-TPT-004) the player's own
/// town on `from`'s level nearest it (the search's, 0x56B18F..0x56B23E); in the human's
/// (TWN-TPT-002) the town of the player's team (its own or an ally's) nearest it, the level
/// ignored; by dx² + dy², the first in town order on a tie; with its entrance.
pub(in crate::computer) fn destination(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    from: Pos,
) -> Option<(TownId, Pos)> {
    if town::travel::computer_portal(state, rules, player) {
        own_nearest(state, player, from)
    } else {
        team_nearest(state, player, from)
    }
}

/// The town `player` owns on `from`'s level nearest `from` ([`nearest`]).
fn own_nearest(state: &GameState, player: PlayerId, from: Pos) -> Option<(TownId, Pos)> {
    let own = towns(state, move |owner| owner == player).filter(|&(_, at)| at.level == from.level);
    nearest(own, from)
}

/// The town of `player`'s team nearest `from`, the level ignored ([`nearest`]).
fn team_nearest(state: &GameState, player: PlayerId, from: Pos) -> Option<(TownId, Pos)> {
    let adventure = state.adventure();
    nearest(
        towns(state, move |owner| adventure.allied(owner, player)),
        from,
    )
}

/// The towns whose owner `owns` accepts, with their entrances, in town order.
fn towns<'s>(
    state: &'s GameState,
    owns: impl Fn(PlayerId) -> bool + 's,
) -> impl Iterator<Item = (TownId, Pos)> + 's {
    let adventure = state.adventure();
    let map = adventure.map();
    (0..=u16::MAX)
        .map(TownId::new)
        .zip(map.towns().iter().copied())
        .filter(move |&(_, index)| adventure.owner(index).is_some_and(&owns))
        .filter_map(move |(town, _)| map.town_entrance(town).map(|at| (town, at)))
}

/// The town of `towns` whose entrance is nearest `from` by dx² + dy² (no level), the first in
/// town order on a tie (the search's strict `<`, the engine's `town_portal_nearest_town`
/// 0x41D626 alike).
fn nearest(towns: impl Iterator<Item = (TownId, Pos)>, from: Pos) -> Option<(TownId, Pos)> {
    let distance = |at: Pos| {
        let (dx, dy) = (
            u32::from(at.x.abs_diff(from.x)),
            u32::from(at.y.abs_diff(from.y)),
        );
        dx * dx + dy * dy
    };
    // The key ends in the unique `TownId`.
    towns.min_by_key(|&(town, at)| (distance(at), town))
}
