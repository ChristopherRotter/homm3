//! Tests of the hero quick view (ADV-INF-007; E12 T32, increment 3's design note §45; GAM-TEM-004
//! amended): another player's hero as a viewer sees it, level 1 or 2, and its tells after a
//! command (`HeroGlanced` and its stacks). The team's army by slot in it: `allies.rs`; a
//! battle's losses told to the team: `town/tests/siege/ally.rs`; the wire: `h3-protocol`'s tests.

use h3_adventure::{AdventureEvent, AdventureEventKind, AdventureSpell, Viewers, VisionsReach};
use h3_contracts::TownId;
use h3_towns::{TownCommand, TownHeroChange};

use super::casts::{cast, cast_rules_with, game, ground};
use super::decisions::move_hero;
use super::manage::{army, slot};
use super::*;
use crate::town::tests::{rules_with_adventure, town_pack, towns_core_pack, towns_setup};
use crate::visions::{best, seers};

/// What `viewer` sees of `hero`'s quick view.
pub(crate) fn quick(
    game: &GameState,
    rules: &GameRuleset,
    viewer: PlayerId,
    hero: HeroId,
) -> HeroQuickView {
    let seen = observe(game, rules, Viewer::Player(viewer)).heroes;
    let info = seen.into_iter().find(|info| info.id == hero).unwrap();
    info.quick.unwrap()
}

/// The events that tell `player` its quick view `view` of `hero`: its head, then each stack in
/// order with its slot where the view holds the army by slot.
pub(crate) fn glanced(player: PlayerId, hero: HeroId, view: &HeroQuickView) -> Vec<GameEvent> {
    let head = GameEvent::HeroGlanced {
        player,
        hero,
        level: view.level,
        facts: view.facts,
        slots: view.army.is_some(),
    };
    let stacks = (view.stacks.iter().enumerate()).map(|(at, &stack)| GameEvent::HeroStackGlanced {
        player,
        hero,
        stack,
        slot: view.army.as_ref().map(|army| army[at].slot),
    });
    core::iter::once(head).chain(stacks).collect()
}

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);
/// Red's hero in [`setup`].
const HERO: HeroId = HeroId::new(0);
/// Blue's hero in [`setup`].
const BLUES: HeroId = HeroId::new(1);

/// The rules with seven army slots, the original's nine count words (the thresholds 5, 10, 20,
/// 50, 100, 250, 500 and 1000: `creature_quantity_word` 0x44ADE0) and maps up to 16 tiles.
pub(super) fn glance_rules() -> GameRuleset {
    glance_rules_with(Arc::new(core(false)))
}

/// [`glance_rules`] with the fog's fringe showing heroes (`ADV-QUIRK-1`, a profile of its own).
fn fringe_rules() -> GameRuleset {
    let mut pack = core_pack(false);
    pack.profiles.push(ProfileDef {
        key: key("t:fringe"),
        quirks: vec![("quirk.adventure.fringe_shows_objects".to_string(), true)],
    });
    glance_rules_with(Arc::new(Ruleset::compile(&[pack], "t:fringe").unwrap()))
}

/// [`glance_rules`] over `core`.
fn glance_rules_with(core: Arc<Ruleset>) -> GameRuleset {
    let mut pack = adventure_pack(vec![88, 25], 7);
    let params = pack.params.as_mut().unwrap();
    params.max_map_size = NonZeroU16::new(16).unwrap();
    params.monsters.as_mut().unwrap().count_words = vec![5, 10, 20, 50, 100, 250, 500, 1000];
    let part = AdventureRuleset::compile(&core, &[pack]).unwrap();
    let battle = battle_part(&core, 7);
    GameRuleset::new(
        Arc::clone(&core),
        Arc::new(part),
        Arc::new(battle),
        no_towns(&core),
    )
    .unwrap()
}

/// A stack of `count` imps in `slot`.
const fn imps(slot: u8, count: u32) -> ArmyStack {
    ArmyStack {
        slot,
        creature: IMP,
        count,
    }
}

/// [`setup`] with blue's hero holding 4, 5, 999 and 1000 imps in its slots 1, 2, 4 and 6, on
/// red's team when `allied`.
fn glance_setup(allied: bool) -> GameSetup {
    let mut setup = setup();
    setup.heroes[1].army =
        HeroArmy::Custom(vec![imps(1, 4), imps(2, 5), imps(4, 999), imps(6, 1000)]);
    if allied {
        setup.players[1].team = 0;
    }
    setup
}

/// A view's stacks as (creature, word, count).
fn shown(view: &HeroQuickView) -> Vec<(CreatureTypeId, Option<u8>, Option<u32>)> {
    (view.stacks.iter())
        .map(|stack| (stack.creature, stack.count_word, stack.count))
        .collect()
}

// covers: ADV-INF-007, ADV-FOG-006
#[test]
fn an_enemy_sees_another_player_s_hero_at_level_1_its_stacks_packed_with_their_words() {
    // `hero_popup` 0x416590's level 1: the stacks packed in slot order past the empty slots, each
    // with its count's word (`creature_quantity_word` 0x44ADE0: below 5 the first, from 1000 the
    // ninth), no count, no facts, no slots.
    let rules = glance_rules();
    let game = GameState::new(&rules, &glance_setup(false), 7).unwrap();
    let view = quick(&game, &rules, RED, BLUES);
    assert_eq!((view.level, view.facts, &view.army), (1, None, &None));
    assert_eq!(
        shown(&view),
        [
            (IMP, Some(0), None),
            (IMP, Some(1), None),
            (IMP, Some(7), None),
            (IMP, Some(8), None)
        ]
    );
    // None to its owner (the hero screen's views), nor of red's hero to red.
    let owner = observe(&game, &rules, Viewer::Player(BLUE)).heroes;
    assert!(
        owner
            .iter()
            .all(|info| info.id == BLUES || info.quick.is_some())
    );
    assert_eq!(
        owner.iter().find(|info| info.id == BLUES).unwrap().quick,
        None
    );
    let own = observe(&game, &rules, Viewer::Player(RED)).heroes;
    assert_eq!(own.iter().find(|info| info.id == HERO).unwrap().quick, None);
    // Red's world keeps blue's hero's army as the view shows it: packed from slot 0, each at the
    // middle count of its word (E31's world, `state/world.rs`).
    world::holds(&game, &rules);
    let seen = game.world(&rules, RED, world::WORLD_SEED);
    assert_eq!(
        seen.adventure().hero(BLUES).unwrap().army,
        [imps(0, 3), imps(1, 7), imps(2, 750), imps(3, 1500)]
    );
}

// covers: ADV-INF-007, GAM-TEM-004
#[test]
fn the_owner_s_team_sees_level_2_the_counts_the_facts_and_the_army_by_slot() {
    // `hero_popup` 0x416590 at 0x4166BB: level 2 for the owner's team (GAM-TEM-004 amended: the
    // primary skills, spell points, morale and luck too, never the details).
    let rules = glance_rules();
    let game = GameState::new(&rules, &glance_setup(true), 7)
        .unwrap()
        .endless_if_one_team();
    let view = quick(&game, &rules, RED, BLUES);
    assert_eq!(view.level, QUICK_TOP);
    assert_eq!(
        shown(&view),
        [
            (IMP, Some(0), Some(4)),
            (IMP, Some(1), Some(5)),
            (IMP, Some(7), Some(999)),
            (IMP, Some(8), Some(1000))
        ]
    );
    let on = game.adventure().hero(BLUES).unwrap();
    assert_eq!(view.army.as_ref(), Some(&on.army));
    let facts = hero_facts_of(&game, &rules, BLUES).unwrap();
    let mana = game.hero(BLUES).unwrap().mana;
    assert_eq!(
        view.facts,
        Some(QuickFacts {
            primary: facts.primary,
            mana,
            morale: facts.morale,
            luck: facts.luck,
        })
    );
    let info = observe(&game, &rules, Viewer::Player(RED)).heroes;
    let info = info.iter().find(|info| info.id == BLUES).unwrap();
    assert_eq!((info.details.as_ref(), info.facts.as_ref()), (None, None));
    world::holds(&game, &rules);
}

// covers: ADV-INF-007, ADV-INF-005
#[test]
fn an_enemy_whose_own_hero_holds_the_tile_by_visions_at_advanced_or_better_sees_level_2() {
    // Increment 3's design note §45: the best level among the viewer's own heroes whose reach
    // holds the hero's tile (`crate::visions::best`): None's and Basic's give level 1, Advanced's
    // and Expert's (an Expert cast, a Rogue's 3) level 2; a reach that misses the tile nothing.
    let rules = glance_rules();
    let game = GameState::new(&rules, &glance_setup(false), 7).unwrap();
    let hero = game.adventure().hero(BLUES).unwrap();
    // Blue's hero on (2, 2): 8 from red's hero's tile, squared.
    let reach = |level, square| VisionsReach {
        pos: Pos::new(0, 0, 0),
        level,
        square,
    };
    let seen = |seers: &[VisionsReach]| {
        crate::glance::quick_view((&game, &rules), hero, (RED, seers), &mut None)
    };
    for (seers, level) in [
        (vec![], 1),
        (vec![reach(0, 9)], 1),
        (vec![reach(1, 9)], 1),
        (vec![reach(2, 9)], QUICK_TOP),
        (vec![reach(3, 9)], QUICK_TOP),
        (vec![reach(1, 9), reach(3, 8)], 1),
        (vec![reach(1, 9), reach(2, 9)], QUICK_TOP),
    ] {
        let view = seen(&seers);
        assert_eq!(view.level, level, "{seers:?}");
        assert_eq!(view.facts.is_some(), level == QUICK_TOP);
        // An enemy never sees the army by slot.
        assert_eq!(view.army, None);
    }
    // The facts derived once for the hero's viewers.
    let mut facts = None;
    let first = crate::glance::quick_view((&game, &rules), hero, (RED, &[reach(2, 9)]), &mut facts);
    assert_eq!(facts, Some(first.facts));
}

/// The casts' rules with Visions bound to `t:summon`.
fn visions_rules() -> GameRuleset {
    cast_rules_with("t:faithful", |spells| {
        spells[2].effect = AdventureSpell::Visions;
    })
}

/// Red's hero on (0, 0) knows Visions with 30 points, on Magic Plains when `plains` (an Expert
/// cast); blue's hero on (2, 2).
fn visions_game(rules: &GameRuleset, plains: bool) -> GameState {
    let objects = if plains {
        vec![ground(rules, "t:plains_ground", Pos::new(0, 0, 0))]
    } else {
        vec![]
    };
    game(rules, &["t:summon"], 30, objects)
}

/// `command` of `player` on `state`, every event kept.
pub(super) fn told(
    state: &mut GameState,
    rules: &GameRuleset,
    player: PlayerId,
    command: GameCommand,
) -> Vec<GameEvent> {
    let mut events = Vec::new();
    apply(state, rules, Actor::Player(player), command, &mut events).unwrap();
    events
}

/// Where `events` tell `player` its view of `hero`, after `glanced`'s events.
pub(super) fn told_at(events: &[GameEvent], player: PlayerId, hero: HeroId) -> Option<usize> {
    events.iter().position(|e| {
        matches!(*e, GameEvent::HeroGlanced { player: p, hero: h, .. } if p == player && h == hero)
    })
}

// covers: ADV-INF-007, ADV-INF-005
#[test]
fn a_cast_that_brings_another_player_s_hero_into_an_expert_reach_tells_its_view_at_level_2() {
    // The cast's events, then red's view of blue's hero at level 2 (increment 3's design note
    // §45: the viewer's level changed by its reach); the new day's clear tells it at level 1.
    let rules = visions_rules();
    let mut state = visions_game(&rules, true);
    assert_eq!(quick(&state, &rules, RED, BLUES).level, 1);
    let events = told(&mut state, &rules, RED, cast(&rules, "t:summon", None));
    let view = quick(&state, &rules, RED, BLUES);
    assert_eq!(view.level, QUICK_TOP);
    let at = told_at(&events, RED, BLUES).unwrap();
    assert!(at > 0);
    let glance = glanced(RED, BLUES, &view);
    assert_eq!(events[at..at + glance.len()], glance[..]);
    told(&mut state, &rules, RED, GameCommand::EndTurn);
    let events = told(&mut state, &rules, BLUE, GameCommand::EndTurn);
    let view = quick(&state, &rules, RED, BLUES);
    assert_eq!(view.level, 1);
    let at = told_at(&events, RED, BLUES).unwrap();
    assert_eq!(
        events[at..at + view.stacks.len() + 1],
        glanced(RED, BLUES, &view)[..]
    );
    // A cast at None reaches blue's hero at level 0, which shows level 1: nothing told.
    let mut state = visions_game(&rules, false);
    let events = told(&mut state, &rules, RED, cast(&rules, "t:summon", None));
    assert_eq!(
        best(&seers(&state, &rules, RED), Pos::new(2, 2, 0)),
        Some(0)
    );
    assert_eq!(told_at(&events, RED, BLUES), None);
}

/// [`setup`] on a 14 × 3 map: red's hero on (0, 1), blue's on (13, 1), each out of the other's
/// sight (a scouting radius of 5).
fn far_setup() -> GameSetup {
    let mut setup = setup();
    setup.map.width = 14;
    setup.map.height = 3;
    setup.map.tiles = vec![setup.map.tiles[0]; 42];
    setup.heroes[0].pos = Pos::new(0, 1, 0);
    setup.heroes[1].pos = Pos::new(13, 1, 0);
    setup
}

// covers: ADV-INF-007, ADV-FOG-004
#[test]
fn a_hero_that_steps_into_a_viewer_s_sight_is_told_its_view_after_its_sighting() {
    let rules = glance_rules();
    let mut state = GameState::new(&rules, &far_setup(), 7).unwrap();
    let blue = |state: &GameState| observe(state, &rules, Viewer::Player(BLUE)).heroes;
    assert!(blue(&state).iter().all(|info| info.id != HERO));
    // Red's hero walks east over the tiles it explored, then on into blue's sight.
    let path = |xs: core::ops::RangeInclusive<u16>| -> Vec<Pos> {
        xs.map(|x| Pos::new(x, 1, 0)).collect()
    };
    let events = told(&mut state, &rules, RED, move_hero(0, &path(1..=5)));
    assert_eq!(told_at(&events, BLUE, HERO), None);
    let events = told(&mut state, &rules, RED, move_hero(0, &path(6..=8)));
    let sighted = events.iter().position(|e| {
        matches!(e, GameEvent::Adventure(AdventureEvent {
            kind: AdventureEventKind::HeroSighted { hero: HERO, .. },
            seen_by,
        }) if seen_by.contains(BLUE))
    });
    let view = quick(&state, &rules, BLUE, HERO);
    assert_eq!((view.level, view.army.as_ref()), (1, None));
    let at = told_at(&events, BLUE, HERO).unwrap();
    assert!(sighted.unwrap() < at);
    let glance = glanced(BLUE, HERO, &view);
    assert_eq!(events[at..at + glance.len()], glance[..]);
    // A step out of blue's sight and back in one move: blue's view the same at both ends, told
    // again after its sighting (blue's fold made the hero anew).
    let (edge, back) = (Pos::new(7, 1, 0), Pos::new(8, 1, 0));
    let explored = |pos| state.adventure().is_explored(BLUE, pos);
    assert!(!explored(edge) && explored(back));
    let again = told(&mut state, &rules, RED, move_hero(0, &[edge, back]));
    assert_eq!(quick(&state, &rules, BLUE, HERO), view);
    let sighted_again = again.iter().position(|e| {
        matches!(
            e,
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::HeroSighted { hero: HERO, .. },
                ..
            })
        )
    });
    let at_again = told_at(&again, BLUE, HERO).unwrap();
    assert!(sighted_again.unwrap() < at_again);
    assert_eq!(again[at_again..at_again + glance.len()], glance[..]);
    // Red, which newly sees blue's hero by the tiles the walk explored, is told its view too
    // (its reveal holds it as well).
    let seen = quick(&state, &rules, RED, BLUES);
    let at = told_at(&events, RED, BLUES).unwrap();
    assert_eq!(seen.level, 1);
    assert_eq!(
        events[at..=at + seen.stacks.len()],
        glanced(RED, BLUES, &seen)[..]
    );
}

// covers: ADV-FOG-004, TWN-ROW-002
#[test]
fn a_hero_that_leaves_a_garrison_comes_into_sight_only_where_another_player_sees_the_entrance() {
    let rules = rules_with_adventure(towns_core_pack(false), &town_pack(false), |pack| {
        pack.params.as_mut().unwrap().max_map_size = NonZeroU16::new(16).unwrap();
    });
    let entrance = Pos::new(1, 1, 0);
    let change = |change| {
        let town = TownId::new(0);
        GameCommand::Town(TownCommand::Heroes { town, change })
    };
    // Blue's town and hero in the far corner of a map 14 tiles wide, then 6.
    for (width, sees) in [(14, false), (6, true)] {
        let mut setup = towns_setup(&rules);
        setup.map.width = width;
        setup.map.height = 3;
        setup.map.tiles = vec![setup.map.tiles[0]; usize::from(width) * 3];
        setup.map.objects[1].anchor = Pos::new(width - 1, 0, 0);
        setup.heroes[0].pos = entrance;
        setup.heroes[1].pos = Pos::new(width - 1, 2, 0);
        let mut state = GameState::new(&rules, &setup, 3).unwrap();
        assert_eq!(state.adventure().is_explored(BLUE, entrance), sees);
        told(&mut state, &rules, RED, change(TownHeroChange::Enter));
        let events = told(&mut state, &rules, RED, change(TownHeroChange::Leave));
        let seen_by = |wanted: fn(&AdventureEventKind) -> bool| -> Vec<Viewers> {
            (events.iter())
                .filter_map(|event| match event {
                    GameEvent::Adventure(event) if wanted(&event.kind) => Some(event.seen_by),
                    _ => None,
                })
                .collect()
        };
        let (red, blue) = (Viewers::NONE.with(RED), Viewers::NONE.with(BLUE));
        let left = seen_by(|kind| matches!(kind, AdventureEventKind::GarrisonLeft { .. }));
        let sighted = seen_by(|kind| matches!(kind, AdventureEventKind::HeroSighted { .. }));
        assert_eq!(left, [if sees { red.union(blue) } else { red }]);
        assert_eq!(sighted, if sees { vec![blue] } else { vec![] });
    }
}

// covers: ADV-INF-007, ADV-FOG-005
#[test]
fn a_hero_on_a_tile_the_viewer_has_not_explored_shows_it_no_quick_view() {
    // `tile_click_path`'s explored test (0x40A6A8: the viewer's bit of `tile_vision_word`) sends
    // a right-click on an unexplored tile to `object_popup_text` 0x4137C0: blue's hero on red's
    // fringe, drawn there under `ADV-QUIRK-1`, shows red level 0, nothing; once red explores its
    // tile, level 1, told after the step.
    let rules = fringe_rules();
    let mut setup = far_setup();
    // The first tile east of red's hero that red has not explored: on its fringe.
    let probe = GameState::new(&rules, &setup, 7).unwrap();
    let x = (1..14).find(|&x| !probe.adventure().is_explored(RED, Pos::new(x, 1, 0)));
    let fringe = Pos::new(x.unwrap(), 1, 0);
    setup.heroes[1].pos = fringe;
    let mut state = GameState::new(&rules, &setup, 7).unwrap();
    assert!(!state.adventure().is_explored(RED, fringe));
    let nothing = HeroQuickView {
        level: 0,
        stacks: vec![],
        facts: None,
        army: None,
    };
    assert_eq!(quick(&state, &rules, RED, BLUES), nothing);
    world::holds(&state, &rules);
    let events = told(&mut state, &rules, RED, move_hero(0, &[Pos::new(1, 1, 0)]));
    assert!(state.adventure().is_explored(RED, fringe));
    let view = quick(&state, &rules, RED, BLUES);
    assert_eq!(view.level, 1);
    let at = told_at(&events, RED, BLUES).unwrap();
    assert_eq!(
        events[at..=at + view.stacks.len()],
        glanced(RED, BLUES, &view)[..]
    );
}

/// A sink that keeps its events but says it does not record (`Sink::RECORDS`).
struct Quiet(Vec<GameEvent>);

impl Sink for Quiet {
    const RECORDS: bool = false;

    fn emit(&mut self, event: GameEvent) {
        self.0.push(event);
    }
}

// covers: ADV-INF-007
#[test]
fn a_sink_that_keeps_nothing_is_told_no_quick_view_and_the_game_goes_alike() {
    // Red splits two of its 9 imps into its slot 2: blue, which sees red's hero, is told its
    // changed view by a recording sink alone.
    let rules = glance_rules();
    let mut loud = GameState::new(&rules, &glance_setup(false), 7).unwrap();
    let mut quiet = loud.clone();
    let split = army(ArmyCommand::Split {
        from: slot(HERO, 1),
        to: slot(HERO, 2),
        count: 2,
    });
    let heard = told(&mut loud, &rules, RED, split.clone());
    let mut said = Quiet(Vec::new());
    apply(&mut quiet, &rules, Actor::Player(RED), split, &mut said).unwrap();
    assert_eq!(loud, quiet);
    assert!(told_at(&heard, BLUE, HERO).is_some());
    assert!(
        said.0
            .iter()
            .all(|e| !matches!(e, GameEvent::HeroGlanced { .. }))
    );
}
