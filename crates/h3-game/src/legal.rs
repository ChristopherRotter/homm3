//! The legal commands (ADR-0017 point 1, ADR-0004 §7; E08 T8b2a): what an actor may issue now,
//! built from the checks `apply` makes; while an actor has an open decision, its answers only
//! (ADR-0017 point 6, GAM-DEC-001; E08 T14b; a level-up's since T30, GAM-DEC-002), or its
//! battle's commands (T19a); and the system actor's default answer ([`default_answer`], T30).
//! Moves are not listed one by one: a hero with many points
//! reaches thousands of tiles, each with its own path. They are given per hero as the
//! reachable-tiles query ([`legal_moves`]), a path built only for the destination chosen, as the
//! battle gives casts by their targets. Consistency with `apply` is property-tested on imported
//! maps (`h3-map`'s tests). The management commands are listed per hero too ([`legal_management`],
//! a split's counts by [`split_range`]; E08 T51a, ADR-0017 point 6): a flat list would grow every
//! call in a player's turn by up to a few thousand commands.

use alloc::vec;
use alloc::vec::Vec;
use core::ops::RangeInclusive;

use h3_adventure::{
    AdventureCommand, AdventureState, ArmyCommand, ArmyRef, ArmySlot, Beside, ChoiceKind,
    MonsterGlance, Pos, Reach, Route, TileGlance, Ways,
};
use h3_battle::LegalCommands;
use h3_content::{CreatureTypeId, Formation, SpellId};
use h3_contracts::{HeroId, PlayerId, TownId};
use h3_heroes::{
    ArtifactMove, ArtifactPlace, HeroDetails, Position, SlotState, check_assemble,
    check_disassemble, check_move,
};

use crate::command::{
    Actor, AltarAnswer, Answer, ArenaChoice, ChestChoice, Consent, GameCommand, HillFortAnswer,
    HireAnswer, MapCastError, MarketAnswer, SchoolChoice, SkillOffer, TavernAnswer,
    UniversityAnswer,
};
use crate::manage::Manage;
use crate::state::Together;
use crate::{GameRuleset, GameState, OpenBattle, Trade};

/// The commands `actor` may issue now but its moves: with an open battle the battle's legal
/// commands for its side while that side is to act, and none while the other side is
/// (`h3_battle::legal_commands`; GAM-BAT-001, E08 T19a); otherwise with an open decision its
/// answers alone, in its turn or not ([`answers`]: GAM-DEC-001 to GAM-DEC-006, GAM-DEC-008), and
/// none for any
/// other actor while the game waits for a level-up (GAM-DEC-002, E08 T30); otherwise `EndTurn`,
/// then since E08 T84b2 a `BuildBoat` for each Shipyard of the player's or an ally's whose boat
/// tile is free while the treasury can pay its price, in object order (ADV-SHY-003:
/// `AdventureState::buildable_shipyards`), then since E08 T105b2 a `Revisit` for each of the
/// player's heroes on the visitable tile of an entered object whose visit is built, in the order
/// of their ids (ADV-TEL-008: `AdventureState::revisitable`; at 0 points too, so a turn may
/// revisit without end, increment 11's design note §18), then since E09 T82 a `Dig` for each of
/// the player's heroes that may dig now, in the order of their ids (TWN-DIG-001:
/// `AdventureState::diggers`), then since E09 T18b2b a town's build
/// (`GameCommand::Town`) for each town the player owns, in `TownId` order, and each building its
/// hall offers whose price the treasury holds, in the record's order (TWN-BLD-001:
/// `GameState::town_offer`'s payable set; none for a town built in today, TWN-BLD-004), each
/// town's builds followed by its recruitments (E09 T27), its Tavern's hires by slot (E09 T38a2,
/// TWN-TAV-003) and its hero moves between its bars (E09 T28a), then since E08 T144a1 its heroes'
/// casts on the map without a target (`GameCommand::Cast`, GAM-SPL-001: per hero in the
/// player's list, Summon Boat, Fly and Water Walk where the hero may cast them, in the part's
/// order; increment 15's design note §17, E08 decision 422). Scuttle Boat's and Dimension Door's
/// casts are given per hero by their targets ([`legal_cast_targets`]), as the moves are. Empty for
/// a player whose turn is not running or who is not in the game, by `apply`'s own checks
/// (ADR-0017's consequence). The moves are [`legal_moves`]; a meeting's, an army dialog's and an
/// exchange's management commands [`legal_management`]'s. None for any actor once the game is
/// over (GAM-END-007, E10 T4: `apply` refuses every command).
// rule: GAM-DEC-001, GAM-DEC-002, GAM-DEC-003, GAM-DEC-004, GAM-DEC-005, GAM-DEC-006, GAM-BAT-001
// rule: GAM-DEC-008, GAM-DEC-009, ADV-SHY-003, ADV-TEL-008, TWN-BLD-001, TWN-TAV-003, TWN-DIG-001
// rule: GAM-DEC-010, GAM-DEC-011, GAM-DEC-012, GAM-DEC-013, GAM-SPL-001, GAM-END-007
pub fn legal_commands(state: &GameState, rules: &GameRuleset, actor: Actor) -> Vec<GameCommand> {
    if state.is_over() || state.check_held(actor).is_err() {
        return Vec::new();
    }
    let player = match actor {
        // E08 T20b2: the system actor's are the unowned side's of the first battle it waits for.
        Actor::System => {
            return state
                .unowned_battle()
                .map(|battle| battle_commands(battle, rules, None))
                .unwrap_or_default();
        }
        Actor::Player(player) => player,
    };
    if let Some(battle) = state.battle(player) {
        return battle_commands(battle, rules, Some(player));
    }
    if state.has_decision(player) {
        return answers(state, rules, player)
            .into_iter()
            .map(GameCommand::Answer)
            .collect();
    }
    if state.check_acting(player).is_err() {
        return Vec::new();
    }
    let boats = state
        .adventure()
        .buildable_shipyards(rules.adventure(), player)
        .filter(|&(_, _, price)| state.can_pay(player, price))
        .map(|(object_type, anchor, _)| {
            GameCommand::Adventure(AdventureCommand::BuildBoat {
                object_type,
                anchor,
            })
        });
    let revisits = state
        .adventure()
        .revisitable(rules.adventure(), player)
        .map(|hero| GameCommand::Adventure(AdventureCommand::Revisit { hero }));
    // E09 T38a2: folded into a list sized for a turn's usual commands (the end, a town's builds,
    // recruitments and hires), so that the chain's parts run without the nested `next` and the
    // list without its first regrowths (`legal-towns-36`).
    let mut listed = Vec::with_capacity(LISTED);
    core::iter::once(GameCommand::EndTurn)
        .chain(boats)
        .chain(revisits)
        .for_each(|command| listed.push(command));
    // E09 T82 (TWN-DIG-001): a dig for each hero that may dig now, apart from the chain (which
    // would carry its iterator: `bench-check`).
    let digs = state
        .adventure()
        .diggers((rules.core(), rules.adventure(), state.heroes()), player);
    digs.for_each(|hero| listed.push(GameCommand::Adventure(AdventureCommand::Dig { hero })));
    crate::town::legal_builds(state, rules, player).for_each(|command| listed.push(command));
    state.legal_casts(rules, player, &mut listed);
    listed
}

/// The room [`legal_commands`] reserves for a player's commands in its turn (E09 T38a2).
const LISTED: usize = 16;

/// The answers to `player`'s first open decision but a battle (ADR-0017 point 6; E08 T63a: typed
/// by the decision's kind), in this order: an offer's `Accept` while it stands (ADR-0017 point
/// 10: not a border guard another player of the group passed, E08 T15a), then `Decline`
/// (GAM-DEC-001); a level-up's `First`, then `Second` (GAM-DEC-002); a meeting's or an army
/// dialog's `Close` (GAM-DEC-003, GAM-DEC-004); a chest's `Gold`, then `Experience`; the Arena's
/// `Attack`, then `Defense`; a School's `First`, `Second`, then `Leave` (GAM-DEC-005); a
/// University's `Buy` of each slot open for the hero while the treasury can pay its price, in
/// slot order, then `Leave` (GAM-DEC-006); a hire dialog's `Buy` of the most of each creature in
/// the source's order whose most is at least 1 (`GameState::hire_mosts`), then `Close`
/// (GAM-DEC-008, E08 T95b; since E10 T3b1 an ally's dwelling's `Close` alone, ADV-DWL-004); a map
/// Tavern's `Hire` of each slot whose hire passes, in slot order,
/// then `Close` (GAM-DEC-010, E09 T39a); since E08 T135a (increment 14's design note §18) a
/// representative answer per action, then `Leave`: a market's trades of one lot, sales of one lot
/// for the cost resource and purchases in it (GAM-DEC-011, `GameState::market_answers`: no
/// transfer), an Altar's two alls (GAM-DEC-012, `GameState::altar_answers`), a Hill Fort's
/// upgrades of state 1, then `All` (GAM-DEC-013, `GameState::hill_fort_answers`); every other
/// answer their views allow is legal for `apply`; since F5 a walk's `Stop` (GAM-DEC-014).
fn answers(state: &GameState, rules: &GameRuleset, player: PlayerId) -> Vec<Answer> {
    if let Some(offer) = state.decision(player) {
        let accept = state.adventure().offer_stands(offer);
        return [Consent::Accept, Consent::Decline]
            .into_iter()
            .filter(|&consent| accept || consent == Consent::Decline)
            .map(Answer::Offer)
            .collect();
    }
    if state.level_up(player).is_some() {
        return vec![
            Answer::LevelUp(SkillOffer::First),
            Answer::LevelUp(SkillOffer::Second),
        ];
    }
    if let Some(choice) = state.choice(player) {
        return match choice.kind {
            ChoiceKind::Chest { .. } => vec![
                Answer::Chest(ChestChoice::Gold),
                Answer::Chest(ChestChoice::Experience),
            ],
            ChoiceKind::Primary { leave: false, .. } => vec![
                Answer::Arena(ArenaChoice::Attack),
                Answer::Arena(ArenaChoice::Defense),
            ],
            ChoiceKind::Primary { leave: true, .. } => vec![
                Answer::School(SchoolChoice::First),
                Answer::School(SchoolChoice::Second),
                Answer::School(SchoolChoice::Leave),
            ],
        };
    }
    if let Some(visit) = state.university(player) {
        let pays = state.can_pay(player, &visit.price);
        return (0..=u8::MAX)
            .zip(&visit.skills)
            .filter(|&(_, &skill)| {
                pays && state.slot_state(rules, visit.hero, skill) == SlotState::Open
            })
            .map(|(slot, _)| Answer::University(UniversityAnswer::Buy(slot)))
            .chain([Answer::University(UniversityAnswer::Leave)])
            .collect();
    }
    if let Some(dialog) = state.hire_dialog(player) {
        // rule: ADV-DWL-004
        // E10 T3b1: an ally's dwelling's dialog is read-only, `Close` alone.
        if state.adventure().hire_read_only(dialog) {
            return vec![Answer::Hire(HireAnswer::Close)];
        }
        return state
            .hire_mosts(rules, player, dialog)
            .into_iter()
            .filter(|&(_, most)| most > 0)
            .map(|(creature, amount)| Answer::Hire(HireAnswer::Buy { creature, amount }))
            .chain([Answer::Hire(HireAnswer::Close)])
            .collect();
    }
    // rule: GAM-DEC-010
    if let Some(visit) = state.tavern(player) {
        return crate::town::hire::map_hires(state, rules, (player, visit))
            .chain([Answer::Tavern(TavernAnswer::Close)])
            .collect();
    }
    // rule: GAM-DEC-011
    if let Some(visit) = state.market(player) {
        return state
            .market_answers(rules, player, visit)
            .into_iter()
            .chain([MarketAnswer::Leave])
            .map(Answer::Market)
            .collect();
    }
    // rule: GAM-DEC-012
    if let Some(visit) = state.altar(player) {
        return state
            .altar_answers(rules, visit)
            .into_iter()
            .chain([AltarAnswer::Leave])
            .map(Answer::Altar)
            .collect();
    }
    // rule: GAM-DEC-013
    if let Some(visit) = state.hill_fort(player) {
        return state
            .hill_fort_answers(rules, player, visit)
            .into_iter()
            .chain([HillFortAnswer::Leave])
            .map(Answer::HillFort)
            .collect();
    }
    // rule: GAM-DEC-014
    if state.walk(player).is_some() {
        return vec![Answer::Stop];
    }
    // The other decisions but a battle: a meeting, an army dialog or an exchange.
    vec![Answer::Close]
}

/// The system actor's default answer to `player`'s first open decision (ADR-0017 points 2 and 6;
/// E08 T30, T63a), which the hosting layer gives when the player does not answer (the server
/// lane's M5): an offer's `Decline`; a meeting's and an army dialog's `Close` (E08 T51b), an
/// exchange's (E08 T114a2); a
/// chest's `Gold` (the original's plain OK), the Arena's `Attack` (its Cancel), a School's and a
/// University's `Leave`, a hire dialog's `Close` (the original's Close, E08 T95b), a map Tavern's
/// `Close` (E09 T39a), a market's `Leave` (E08 T133b: nothing lost), an Altar's `Leave` (E08
/// T134a: nothing lies on the altar, A-48 fixed), a Hill Fort's `Leave` (E08 T134b1), a walk's
/// `Stop` (F5: a turn's timeout stops a walk); for a level-up
/// the offer the original takes when the dialog's time runs out (HER-LVL-006, ADR-0017 point 6):
/// its computer's choice (CPU-SKL-004, `crate::computer`'s one implementation, ADR-0030 point 6;
/// whole since E31 T7f5, `cross-lane`) for an owned hero, its army and its schools' spells counted,
/// on the values of a hero and an owner no computer's turn valued, which are 0; a computer player's
/// own level-ups are its policy's, on its memory's record; none for a battle (a battle's
/// default is the server lane's) or without an open decision.
// rule: GAM-DEC-002, GAM-DEC-005, GAM-DEC-006, GAM-DEC-008, GAM-DEC-010, GAM-DEC-011
// rule: GAM-DEC-012, GAM-DEC-013, GAM-DEC-014
pub fn default_answer(state: &GameState, rules: &GameRuleset, player: PlayerId) -> Option<Answer> {
    if state.decision(player).is_some() {
        return Some(Answer::Offer(Consent::Decline));
    }
    if let Some(choice) = state.choice(player) {
        return Some(match choice.kind {
            ChoiceKind::Chest { .. } => Answer::Chest(ChestChoice::Gold),
            ChoiceKind::Primary { leave: false, .. } => Answer::Arena(ArenaChoice::Attack),
            ChoiceKind::Primary { leave: true, .. } => Answer::School(SchoolChoice::Leave),
        });
    }
    if state.university(player).is_some() {
        return Some(Answer::University(UniversityAnswer::Leave));
    }
    if state.hire_dialog(player).is_some() {
        return Some(Answer::Hire(HireAnswer::Close));
    }
    if state.tavern(player).is_some() {
        return Some(Answer::Tavern(TavernAnswer::Close));
    }
    if state.market(player).is_some() {
        return Some(Answer::Market(MarketAnswer::Leave));
    }
    if state.altar(player).is_some() {
        return Some(Answer::Altar(AltarAnswer::Leave));
    }
    if state.hill_fort(player).is_some() {
        return Some(Answer::HillFort(HillFortAnswer::Leave));
    }
    // rule: GAM-DEC-014
    if state.walk(player).is_some() {
        return Some(Answer::Stop);
    }
    if !matches!(state.together(player), Some(Together::Alone) | None) {
        return Some(Answer::Close);
    }
    // rule: HER-LVL-006
    crate::computer::unvalued_level_up(state, rules, player)
}

/// The legal commands of `battle` for the side `owner` owns (none: an unowned side) while it is
/// to act; none while the other side is.
fn battle_commands(
    battle: &OpenBattle,
    rules: &GameRuleset,
    owner: Option<PlayerId>,
) -> Vec<GameCommand> {
    let mut legal = LegalCommands::new();
    if let Some(side) = battle
        .state()
        .side_to_act()
        .filter(|side| battle.owners()[side.index()] == owner)
    {
        h3_battle::legal_commands(battle.state(), rules.battle(), side, &mut legal);
    }
    legal
        .iter()
        .map(|&command| GameCommand::Battle(command))
        .collect()
}

/// Where `actor` may move `hero` now: the hero's reachable-tiles query
/// ([`h3_adventure::AdventureState::reach`]: the tiles its owner has explored, ADV-MOV-008), each
/// tile with the points the hero would have left there and the query's path to it, which a
/// `MoveHero` takes as it is. `None` when the actor's turn is not running or it has an open
/// decision, by `apply`'s own checks (GAM-DEC-001), or the hero is not the actor's.
///
/// The query keeps one path per tile; `apply` accepts every path the hero can pay, also another
/// one to a listed tile or one back to the hero's own (for a hero that starts on the entrance
/// of a town its team does not own, TWN-SET-010's heroes on a neutral town since E09 T67b's
/// refusal, the step back onto it is that town's visit: its siege from the tile before when its
/// garrison defends it, E09 T8b2a). A longer path
/// may rarely reach a tile the query does not list ([`Reach`]); every tile one step away is
/// listed. A client may so compute its own paths: `apply` checks each step against the state and
/// the actor.
pub fn legal_moves(
    state: &GameState,
    rules: &GameRuleset,
    actor: Actor,
    hero: HeroId,
) -> Option<Reach> {
    let Actor::Player(player) = actor else {
        return None;
    };
    state.check_ready(player).ok()?;
    let adventure = state.adventure();
    adventure
        .hero(hero)
        .filter(|h| h.owner == player)
        .and_then(|h| adventure.reach(rules.core(), rules.adventure(), state.heroes(), h.id))
}

/// `actor`'s hero `hero`'s route to `to`, past today's reach (F4, MCL-Q88; ADV-MOV-012): the
/// original's mouse search ([`h3_adventure::AdventureState::route`]), each step with the day it
/// falls on (counted from today's weekday, the week's end under `ADV-QUIRK-71` off), from which
/// play draws the arrows (day 0 green, the rest red) and the cursor's days.
/// Under [`legal_moves`]' conditions: `None` when the actor's turn is not running or it has an
/// open decision, by `apply`'s own checks (GAM-DEC-001), or the hero is not the actor's; and when
/// the search does not reach `to` as a place. A suggestion: `MoveHero` takes a day's steps and
/// checks each against the state and the actor.
// rule: ADV-MOV-012
pub fn legal_route(
    state: &GameState,
    rules: &GameRuleset,
    actor: Actor,
    (hero, to): (HeroId, Pos),
) -> Option<Route> {
    let adventure = own_hero(state, actor, hero)?;
    adventure.route(
        rules.core(),
        rules.adventure(),
        state.heroes(),
        (hero, to),
        state.weekday(rules),
    )
}

/// `actor`'s hero `hero`'s routes to every tile its mouse's search reaches, by one run of it
/// ([`h3_adventure::AdventureState::ways`]; ADV-MOV-012): for each tile exactly what
/// [`legal_route`] answers for it now, under its conditions.
// rule: ADV-MOV-012
pub fn legal_ways(
    state: &GameState,
    rules: &GameRuleset,
    actor: Actor,
    hero: HeroId,
) -> Option<Ways> {
    let adventure = own_hero(state, actor, hero)?;
    adventure.ways(
        rules.core(),
        rules.adventure(),
        state.heroes(),
        hero,
        state.weekday(rules),
    )
}

/// The map as `actor`'s hero `hero` moves on it: none when the actor's turn is not running, it has an
/// open decision (GAM-DEC-001), or the hero is not its own on the map.
fn own_hero(state: &GameState, actor: Actor, hero: HeroId) -> Option<&AdventureState> {
    let Actor::Player(player) = actor else {
        return None;
    };
    state.check_ready(player).ok()?;
    let adventure = state.adventure();
    adventure.hero(hero).filter(|h| h.owner == player)?;
    Some(adventure)
}

/// What Visions shows `actor` of the wandering monster on `at` by its hero `hero` (E12 T31,
/// ADV-INF-006; increment 3's design note §44, E12 decision 18: the original's popup reads the
/// screen player's selected hero, which the state does not keep, so the viewer names it): the
/// monster's count as it stands and its answer to the hero, under `ADV-QUIRK-82`
/// ([`h3_adventure::AdventureState::monster_glance`]). `None`, every failure alike, for an actor
/// that is no player, a hero not the actor's on the map, a tile without a monster the actor sees,
/// or one the hero's Visions reach does not hold. A look, as the Book's, the Puzzle's and the
/// Thieves' Guild's: at any time, outside the actor's turn and with a decision open too; it
/// changes nothing.
// rule: ADV-INF-006
pub fn monster_glance(
    state: &GameState,
    rules: &GameRuleset,
    actor: Actor,
    (hero, at): (HeroId, Pos),
) -> Option<MonsterGlance> {
    let Actor::Player(player) = actor else {
        return None;
    };
    state.adventure().monster_glance(
        (rules.core(), rules.adventure(), state.heroes()),
        player,
        (hero, at),
    )
}

/// What a right press on the tile `at` tells `actor` beside its view (E24 L3, ADV-INF-009; the
/// original's `object_popup_text` 0x4137C0): whether the ground can be dug and the kinds of the
/// guards its hint shows, each with the word of its count
/// ([`h3_adventure::AdventureState::tile_glance`]). `None`, every failure alike, for an actor that
/// is no player and a tile it has not explored that belongs to no object it sees. A look, as
/// [`monster_glance`]: at any time, outside the actor's turn and with a decision open too; it
/// changes nothing.
// rule: ADV-INF-009
pub fn tile_glance(
    state: &GameState,
    rules: &GameRuleset,
    actor: Actor,
    at: Pos,
) -> Option<TileGlance> {
    let Actor::Player(player) = actor else {
        return None;
    };
    state.adventure().tile_glance(rules.adventure(), player, at)
}

/// Where `actor` may cast `spell`, Scuttle Boat or Dimension Door, by its hero `hero` now
/// (GAM-SPL-001; E08 T144a1, E08 decision 422): the targets of the spell's window, in row order,
/// each a `GameCommand::Cast { hero, spell, target: Some(target) }` that `apply` accepts (a
/// charged failure too: under `strict-fixed` the hidden tiles of the window, under `faithful`
/// the door's wrong kind; increment 15's design note §11). Given per hero as its moves are
/// ([`legal_moves`]): up to 323 targets each, which [`legal_commands`] does not list. Empty when
/// the actor's turn is not running or it has an open decision, by `apply`'s own checks
/// (GAM-DEC-001), for a hero not the actor's, a spell without a target, or one the hero may not
/// cast there now.
// rule: GAM-SPL-001
pub fn legal_cast_targets(
    state: &GameState,
    rules: &GameRuleset,
    actor: Actor,
    (hero, spell): (HeroId, SpellId),
) -> Vec<Pos> {
    let Actor::Player(player) = actor else {
        return Vec::new();
    };
    if state.check_ready(player).is_err() {
        return Vec::new();
    }
    state.cast_targets(rules, player, (hero, spell))
}

/// Why `actor`'s hero `hero` may not cast `spell`, a spell with a target (Scuttle Boat, Dimension
/// Door, Town Portal from Advanced), whatever its target (GAM-SPL-001; E24 M6 T5f2, the map
/// client's `GameQuery::CastTargets`, design note `E24-design-m6.md` §6.30): the first test of
/// `apply`'s cast but the target's own that it fails, in the original's order (the ground's, the
/// door's movement points and casts of the day, Town Portal's points, towns and boat: the
/// refusals the original shows before its target dialog or its town list opens); a spell that
/// names no target at the hero's mastery `MapCastError::Target`. None when they pass (then
/// [`legal_cast_targets`] lists its targets, none for a Scuttle Boat with no boat in reach), and
/// none when the actor's turn is not running or it has an open decision (no target either).
// rule: GAM-SPL-001
pub fn cast_target_refusal(
    state: &GameState,
    rules: &GameRuleset,
    actor: Actor,
    (hero, spell): (HeroId, SpellId),
) -> Option<MapCastError> {
    let Actor::Player(player) = actor else {
        return None;
    };
    if state.check_ready(player).is_err() {
        return None;
    }
    state.check_cast_ready(rules, player, (hero, spell)).err()
}

/// The management commands `actor` may give on its hero `hero` now but the splits (GAM-MAN-002;
/// E08 T51a, T51b; ADR-0017 point 6: listed per hero, as its moves are), each as `apply` accepts
/// it: its army's commands ([`h3_adventure::AdventureState::army_commands`]: each stack's moves
/// onto the army's other slots, then onto the other army's slots, a meeting's other hero's or an
/// army dialog's group's or an exchange's garrison's, then its dismissals; with an army dialog or
/// an exchange open the group's or the garrison's own after them, by the one owner rule
/// (ADV-GAR-003; E08 T114a2): its stacks' moves onto its other slots and onto the hero's, its
/// dismissals), both
/// formations and both values of the flag, each artifact's moves onto every place of the hero
/// and then, with a meeting open, of the other hero that takes it (since E09 T89a outside a
/// decision also a town's other hero by the original computer's exchange, TWN-ROW-006,
/// [`crate::town::exchange::admits`]) (`h3_heroes::check_move`: the
/// sources and the targets in position order, then by backpack index, a target up to the
/// backpack's length), then the assemblies and the disassemblies by position, then since E12 T46
/// each stack its upgrade specialty upgrades at a price the player holds, in slot order
/// (GAM-MAN-004; its own hero's alone, never an ally's), then since E09 T38b2 outside a decision
/// the hero's dismissal when it passes (GAM-MAN-003: on the map, not a town's visitor, not the
/// player's one hero on the map while it owns no town). Empty when the
/// actor's turn is not running, it has another open decision, by `apply`'s own checks, or the hero
/// is not its on the map; since E24 M6 T9 a hero that an open meeting, army dialog or exchange does
/// not hold lists its own commands, as without a decision but the dismissal; but in the original computer's meeting with an ally's hero that hero's moves and
/// artifacts' moves are listed as its own hero's (GAM-TEM-003, `ADV-QUIRK-90`; E12 T41). A split's
/// counts are [`split_range`]'s. A held artifact's steps (`Manage::Held`, HER-ART-009) are listed
/// nowhere: a list of moves in a row, for a player's screen; whoever chooses from the listing makes
/// the moves one by one.
// rule: GAM-MAN-002, GAM-MAN-003, GAM-MAN-004, GAM-TEM-003, TWN-ROW-006
pub fn legal_management(
    state: &GameState,
    rules: &GameRuleset,
    actor: Actor,
    hero: HeroId,
) -> Vec<Manage> {
    let own = match actor {
        Actor::Player(player) => state.managed(player).ok().and_then(|(together, trade)| {
            let details = state
                .own_details(player, hero)
                .ok()
                .or_else(|| taken_details(state, rules, (player, together), hero))?;
            Some((player, (together, trade), details))
        }),
        Actor::System => None,
    };
    let Some((player, (together, trade), details)) = own else {
        return Vec::new();
    };
    let (core, part) = (rules.core(), rules.adventure());
    let beside = state.beside(rules, player, together);
    let other = match together {
        Together::Meeting([visitor, visited]) if together.holds(hero) => {
            Some(if visitor == hero { visited } else { visitor })
        }
        _ => None,
    };
    // The army held with the hero without a hero of its own: an army dialog's group, an
    // exchange's stationary army (E08 T114a2).
    let stationary = match together {
        Together::Dialog(held) if held == hero => Some(ArmyRef::Group),
        Together::Exchange { hero: held, .. } if held == hero => Some(ArmyRef::MapGarrison),
        _ => None,
    };
    // E09 T28a (TWN-ROW-001): outside a decision, a visitor of an own town and its upper bar, a
    // garrison hero and its town's visitor.
    let bars = match together {
        Together::Alone => town_partner(state, player, hero),
        Together::Meeting(_) | Together::Dialog(_) | Together::Exchange { .. } => None,
    };
    // E09 T89a (TWN-ROW-006, `TWN-QUIRK-40`): outside a decision, the original computer's own
    // town's other hero takes artifacts too.
    let partner = match bars {
        Some(ArmyRef::Hero(id))
            if crate::town::exchange::admits(state, rules, player, (hero, id)) =>
        {
            Some(id)
        }
        _ => None,
    };
    let toward = other.map(ArmyRef::Hero).or(stationary).or(bars);
    let own_army = ArmyRef::Hero(hero);
    let adventure = state.adventure();
    let army = adventure.army_commands(part, player, (own_army, toward), beside);
    let grouped = stationary.map_or_else(Vec::new, |stationary| {
        adventure.army_commands(part, player, (stationary, Some(own_army)), beside)
    });
    let formations =
        [Formation::Loose, Formation::Tight].map(|formation| Manage::Formation { hero, formation });
    let flags = [true, false].map(|on| Manage::Tactics { hero, on });
    let positions = (0..details.worn.len()).map(Position);
    // A hero's places: its positions, then its backpack's indices up to its length and `extra`.
    let places = |details: &HeroDetails, extra: usize| {
        (0..details.worn.len())
            .map(|p| ArtifactPlace::Worn(Position(p)))
            .chain((0..details.backpack.len() + extra).map(ArtifactPlace::Backpack))
    };
    // A meeting's other hero takes artifacts too (HER-ART-005); since E10 T3b1 an ally's by
    // `check_gift` alone, below (GAM-TEM-003).
    let ally = state.meeting_ally(player, together);
    let receiver = other.or(partner).and_then(|id| {
        let details = match ally {
            Some(ally) if ally == id => state.hero(ally),
            _ => state.own_details(player, id).ok(),
        };
        details.map(|d| (id, d))
    });
    let targets = places(details, 1).map(|to| (hero, to, None)).chain(
        receiver
            .into_iter()
            .flat_map(|(id, other)| places(other, 1).map(move |to| (id, to, Some(other)))),
    );
    let moves = places(details, 0)
        .flat_map(|from| {
            targets
                .clone()
                .map(move |(id, to, other)| (from, (id, to), other))
        })
        .filter(|&(from, (_, to), other)| {
            check_move(details, other, core, ArtifactMove { from, to }).is_ok()
        })
        .map(|(from, to, _)| Manage::Artifact {
            from: (hero, from),
            to,
        });
    let assemblies = positions
        .clone()
        .filter(|&at| check_assemble(details, core, at).is_ok())
        .map(|at| Manage::Assemble { hero, at });
    let disassemblies = positions
        .filter(|&at| check_disassemble(details, core, at).is_ok())
        .map(|at| Manage::Disassemble { hero, at });
    // E09 T38b2 (GAM-MAN-003): outside a decision, a hero that may be dismissed; since E10 T10b2
    // not the loss's hero (decision 40), since E24 L10 a garrison hero too.
    let dismissal = (together == Together::Alone
        && crate::town::leave::check_dismissal(state, player, hero).is_ok())
    .then_some(Manage::Dismiss { hero });
    // E12 T46 (GAM-MAN-004): a specialist's upgrades at a price its player holds.
    let upgrades = state.specialty_upgrades(rules, player, (hero, details));
    let mut listed: Vec<Manage> = army
        .into_iter()
        .chain(grouped)
        .map(Manage::Army)
        .chain(formations)
        .chain(flags)
        .chain(moves)
        .chain(assemblies)
        .chain(disassemblies)
        .chain(upgrades)
        .chain(dismissal)
        .collect();
    // rule: GAM-TEM-003
    if let Some(ally) = ally {
        with_ally(state, rules, (player, ally), &mut listed);
    }
    // rule: GAM-TEM-005
    if let Some(trade) = trade {
        in_trade(player, (&trade, hero), &mut listed);
    }
    listed
}

/// Keeps of `listed`, the commands of `player` on its hero `hero` while it acts in `trade`, those
/// the trade takes ([`Trade::takes`], GAM-TEM-005; E24 M6 T9), the pass after its met hero's.
#[cold]
#[inline(never)]
fn in_trade(player: PlayerId, (trade, hero): (&Trade, HeroId), listed: &mut Vec<Manage>) {
    listed.retain(|command| trade.takes(player, command));
    listed.extend(trade.heroes.contains(&hero).then_some(Manage::Pass));
}

/// Keeps of `listed`, the commands of `player`'s meeting with the ally's hero `ally`, those that
/// `apply`'s check takes ([`GameState::check_gift`], GAM-TEM-003; E10 T3b1): gifts onto it alone,
/// since E12 T41 in the original computer's meeting (`ADV-QUIRK-90`) all but its settings and its
/// dismissals. Out of line, after the listing, so an own meeting's listing keeps its plain shape
/// (`bench-check`, manage-army-12: a test among the targets cost +0.5 % to +0.8 %).
#[cold]
#[inline(never)]
fn with_ally(
    state: &GameState,
    rules: &GameRuleset,
    (player, ally): (PlayerId, HeroId),
    listed: &mut Vec<Manage>,
) {
    let taken = state.takes_from_allies(rules, player);
    listed.retain(|command| state.check_gift(player, (ally, taken), command).is_ok());
}

/// The details of `hero`, which is not `player`'s, when `player`'s open decision, `together`, is
/// the original computer's meeting with it, an ally's (GAM-TEM-003, `ADV-QUIRK-90`; E12 T41): its
/// own commands are listed too. Out of line: only a hero not the player's asks it.
#[cold]
#[inline(never)]
fn taken_details<'s>(
    state: &'s GameState,
    rules: &GameRuleset,
    (player, together): (PlayerId, Together),
    hero: HeroId,
) -> Option<&'s HeroDetails> {
    let beside = state.beside(rules, player, together);
    let taken = beside.ally().filter(|&ally| ally == hero)?;
    state.hero(taken)
}

/// The army of a town's other bar that `player`'s hero `hero` meets outside a decision
/// (TWN-ROW-001; E09 T28a, design §52): a visitor of an own town, the town's upper bar (its
/// garrison hero's army, else its garrison); since E24 M7 T4d2 (MCL-Q307) a visitor of an ally's
/// town too (its moves onto that bar the adventure's one owner rule's gifts into empty slots); a
/// garrison hero, its town's visitor's army when the visitor is the player's. None for any other
/// hero.
fn town_partner(state: &GameState, player: PlayerId, hero: HeroId) -> Option<ArmyRef> {
    let adventure = state.adventure();
    if let Some((town, _)) = adventure.garrisoned(hero) {
        let visitor = adventure.town_visitor(town)?;
        let own = adventure.hero(visitor).is_some_and(|h| h.owner == player);
        return own.then_some(ArmyRef::Hero(visitor));
    }
    let map = adventure.map();
    let town = adventure
        .hero(hero)
        .and_then(|on| map.town_at(on.pos))
        .filter(|&town| {
            map.town_object(town)
                .and_then(|i| adventure.owner(i))
                .is_some_and(|owner| adventure.allied(owner, player))
        })?;
    Some(
        adventure
            .town_hero(town)
            .map_or(ArmyRef::Garrison(town), |held| ArmyRef::Hero(held.id)),
    )
}

/// The management commands `actor` may give on the upper bar of its town `town` now but the
/// splits (GAM-MAN-002 amended, TWN-ROW-001; E09 T28a, design §52), each as `apply` accepts it:
/// with a garrison hero its whole management ([`legal_management`] with that hero: its army's
/// moves within it and onto its town's visitor's, its stacks' dismissals, formation, flag and
/// artifacts, and since E24 L10 its own dismissal, GAM-MAN-003, which the original offers on the
/// hero screen the Kingdom Overview opens and never on the town's); without one the town's garrison's moves onto its other slots and onto the
/// visitor's army, if the player's hero visits, then its dismissals
/// ([`h3_adventure::AdventureState::army_commands`], the one owner rule included). Empty when the
/// actor's turn is not running, it has an open decision, the game waits for another player's
/// level-up, or the town is not its.
// rule: GAM-MAN-002, TWN-ROW-001
pub fn legal_town_management(
    state: &GameState,
    rules: &GameRuleset,
    actor: Actor,
    town: TownId,
) -> Vec<Manage> {
    let Actor::Player(player) = actor else {
        return Vec::new();
    };
    let adventure = state.adventure();
    if let Some(held) = adventure.town_hero(town) {
        return legal_management(state, rules, actor, held.id);
    }
    let alone = state.check_managing(player).ok() == Some(Together::Alone);
    if !alone {
        return Vec::new();
    }
    let visitor = adventure
        .town_visitor(town)
        .filter(|&hero| adventure.hero(hero).is_some_and(|h| h.owner == player));
    let armies = (ArmyRef::Garrison(town), visitor.map(ArmyRef::Hero));
    adventure
        .army_commands(rules.adventure(), player, armies, Beside::Nothing)
        .into_iter()
        .map(Manage::Army)
        .collect()
}

/// The counts a split of `actor`'s stack at `from` with `to` may leave in `to` (GAM-MAN-002,
/// ADV-ARM-003, ADV-ARM-007; E08 T51a, T51b): the adventure's
/// [`h3_adventure::AdventureState::split_range`], with the open army dialog's group or the open
/// exchange's garrison. `None` when the actor may not give the split now (its turn, its open
/// decision: `apply`'s checks), the two slots' armies are not together (one army outside a
/// decision, a meeting's two heroes, an army dialog's hero and group, an exchange's hero and
/// garrison), or no split is possible there (the one owner rule included, ADV-GAR-003).
// rule: GAM-MAN-002
pub fn split_range(
    state: &GameState,
    rules: &GameRuleset,
    actor: Actor,
    (from, to): (ArmySlot, ArmySlot),
) -> Option<RangeInclusive<u32>> {
    let Actor::Player(player) = actor else {
        return None;
    };
    let armies = (from.army, (to.army != from.army).then_some(to.army));
    let (together, trade) = state.managed(player).ok()?;
    // Which slots the visited hero's owner may name (GAM-TEM-005): its command's own test.
    let split = ArmyCommand::Split { from, to, count: 1 };
    if trade.is_some_and(|trade| !trade.takes(player, &Manage::Army(split))) {
        return None;
    }
    state.admits_army(player, together, armies).ok()?;
    let beside = state.beside(rules, player, together);
    state
        .adventure()
        .split_range(rules.adventure(), player, (from, to), beside)
}

/// The amounts of `creature` `player` may buy now in its open hire dialog (GAM-DEC-008,
/// ADV-HIR-002; E08 T95b, increment 10's design note §13), as [`split_range`] gives a split's
/// counts: from 1 to the most (`GameState::hire_mosts`: the least of the source's count, the
/// treasury divided by the creature's cost for each resource, and the room in the army), each a
/// `Buy` `apply` accepts. Empty when the game waits for another player's level-up, the player's
/// first open decision is no hire dialog, or its source does not sell the creature.
// rule: GAM-DEC-008
pub fn hire_range(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    creature: CreatureTypeId,
) -> RangeInclusive<u32> {
    let most = state
        .check_held(Actor::Player(player))
        .ok()
        .and_then(|()| state.hire_dialog(player))
        .and_then(|dialog| {
            state
                .hire_mosts(rules, player, dialog)
                .into_iter()
                .find(|&(sold, _)| sold == creature)
        })
        .map_or(0, |(_, most)| most);
    1..=most
}
