//! A player's world of the game (E31 T6e4a; `state/world.rs`, `docs/epics/E31-design.md` §5): the
//! properties on the game's pairs. **Invisible:** each player's observation of its world is its
//! observation of the game, but for the gaps the module names ([`comparable`]); **one projection,
//! one world:** two games that differ only in what the viewer may not know give one world;
//! **idempotent:** the world of a world is that world. [`holds`] checks the first and the last for
//! every player of a game; the feature tests call it where a decision of theirs is open.

use super::*;
use crate::observe::{DecisionView, Viewer, observe};
use crate::state::Holder;
use crate::state::world::guessed;
use h3_content::ResourceId;

/// The worlds' seed in these tests.
pub(crate) const WORLD_SEED: u64 = 0x05EE_D0F3_071D;

/// `seen` with property 1's stated gaps cleared (`state/world.rs`): another player's town's
/// garrison-hero mark at the popup's top level (T6e3), an open exchange's garrison index (the world
/// numbers the objects anew), another player's hero's facts at its quick view's top level (E12
/// T32, ADV-INF-007: derived from details the world guesses), and the stacks and army by slot of
/// the quick views of `disguised`, the heroes disguised to the viewer in the game (E12 T33,
/// ADV-INF-008: the world keeps no other player's Disguise).
fn comparable(mut seen: GameObservation, disguised: &[HeroId]) -> GameObservation {
    let viewer = seen.viewer;
    for info in &mut seen.heroes {
        let hidden = disguised.contains(&info.id);
        if let Some(quick) = &mut info.quick {
            quick.facts = None;
            if hidden {
                quick.stacks.clear();
                quick.army = None;
            }
        }
    }
    for town in (seen.towns.iter_mut()).filter(|town| town.owner != Some(viewer)) {
        if let Some(facts) = &mut town.owner_facts {
            facts.garrison_hero = false;
        }
    }
    if let Some(DecisionView::Exchange { garrison, .. }) = &mut seen.decision {
        *garrison = 0;
    }
    seen
}

/// Properties 1 and 3 for every player of `state`: its observation of its world is its observation
/// of the game (but for [`comparable`]'s gaps), and the world of that world is that world.
pub(crate) fn holds(state: &GameState, rules: &GameRuleset) {
    for player in (0..=u8::MAX).take(state.players()).map(PlayerId::new) {
        let world = state.world(rules, player, WORLD_SEED);
        let disguised = disguised_to(state, rules, player);
        let seen = |state: &GameState| {
            comparable(observe(state, rules, Viewer::Player(player)), &disguised)
        };
        assert_eq!(
            seen(&world),
            seen(state),
            "{player:?}'s world shows another game"
        );
        assert_eq!(
            world.world(rules, player, WORLD_SEED),
            world,
            "{player:?}'s world of its world is another"
        );
    }
}

/// The heroes on `state`'s map disguised to `viewer`, another player's (E12 T33, ADV-INF-008:
/// `crate::glance::disguise_to`).
fn disguised_to(state: &GameState, rules: &GameRuleset, viewer: PlayerId) -> Vec<HeroId> {
    let adventure = state.adventure();
    (adventure.heroes().iter())
        .filter(|hero| hero.owner != viewer)
        .filter(|hero| {
            let ours = adventure.allied(hero.owner, viewer);
            crate::glance::disguise_to(state, rules, hero, (viewer, ours)).is_some()
        })
        .map(|hero| hero.id)
        .collect()
}

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);

// covers: GAM-HER-001, GAM-RES-001, GAM-TEM-004
#[test]
fn a_world_shows_its_viewer_the_game_and_is_its_own_world() {
    let rules = rules();
    let state = GameState::new(&rules, &setup(), 7).unwrap();
    holds(&state, &rules);
    let world = state.world(&rules, RED, WORLD_SEED);
    // Red's own hero as it is; Blue's its type's starting record, Blue's treasury empty.
    let (own, blue) = (HeroId::new(0), HeroId::new(1));
    assert_eq!(world.hero(own), state.hero(own));
    assert_eq!(world.hero(blue), guessed(rules.core(), ORRIN).as_ref());
    assert_ne!(world.hero(blue), state.hero(blue));
    assert_eq!(world.treasury(RED), state.treasury(RED));
    assert!(
        world
            .treasury(BLUE)
            .unwrap()
            .iter()
            .all(|&amount| amount == 0)
    );
    // Every stream from the world's seed.
    assert_eq!(
        world.state_hash(),
        state.world(&rules, RED, WORLD_SEED).state_hash()
    );
    assert_ne!(
        world.state_hash(),
        state.world(&rules, RED, WORLD_SEED + 1).state_hash()
    );
}

// covers: GAM-HER-001, GAM-RES-001
#[test]
fn two_games_that_differ_only_in_what_a_player_may_not_know_give_it_one_world() {
    let rules = rules();
    let state = GameState::new(&rules, &setup(), 7).unwrap();
    let blue = HeroId::new(1);
    let mut other = state.clone();
    other.set_resource(BLUE, ResourceId::from_raw(0), 777);
    other.set_mana(blue, 3);
    other.set_spells(blue, Vec::new());
    other.set_backpack(blue, Vec::new());
    let seen = |state: &GameState| observe(state, &rules, Viewer::Player(RED));
    assert_eq!(seen(&other), seen(&state));
    assert_ne!(other, state);
    assert_eq!(
        other.world(&rules, RED, WORLD_SEED),
        state.world(&rules, RED, WORLD_SEED)
    );
    // Blue sees them: its world moves.
    assert_ne!(
        other.world(&rules, BLUE, WORLD_SEED),
        state.world(&rules, BLUE, WORLD_SEED)
    );
}

// covers: ADV-QST-011, GAM-MAN-003, GAM-HER-001
#[test]
fn a_logged_quest_keeps_the_hero_it_names_out_of_its_viewer_s_sight() {
    use alloc::boxed::Box;
    use h3_adventure::{Mission, QuestSetup};

    use super::decisions::{move_hero, play};
    use super::rewards::{AT, reward_at};

    let rules = rules();
    // Red's hero visits a Seer's Hut whose quest is the defeat of blue's hero 1; blue, with a
    // second hero, dismisses hero 1, which leaves the map and every view.
    let named = HeroId::new(1);
    let quest = h3_adventure::Holds::Quest(Box::new(QuestSetup {
        mission: Mission::DefeatHero(Some(named)),
        deadline: None,
        reward: None,
    }));
    let mut setup = setup();
    setup.map.objects = vec![reward_at(&rules, "t:seer", quest)];
    setup.heroes.push(bystander(BLUE, Pos::new(0, 3, 0)));
    let mut state = GameState::new(&rules, &setup, 7).unwrap();
    play(&mut state, &rules, RED, move_hero(0, &[AT])).unwrap();
    play(&mut state, &rules, RED, GameCommand::EndTurn).unwrap();
    let dismiss = GameCommand::Manage(Manage::Dismiss { hero: named });
    play(&mut state, &rules, BLUE, dismiss).unwrap();
    assert!(state.adventure().hero(named).is_none());
    let seen = observe(&state, &rules, Viewer::Player(RED));
    assert!(seen.heroes.iter().all(|info| info.id != named));
    holds(&state, &rules);
    // Red's world keeps it, as its type's starting record, off the map.
    let world = state.world(&rules, RED, WORLD_SEED);
    let hero_type = state.hero(named).unwrap().hero_type;
    assert_eq!(world.hero(named), guessed(rules.core(), hero_type).as_ref());
    assert!(world.adventure().hero(named).is_none());
}

// covers: GAM-DEC-004, ADV-MIN-002, ADV-FOG-004
#[test]
fn an_open_decision_names_its_object_by_the_world_s_index() {
    use super::decisions::{move_hero, play};
    use super::information::{wide, wide_rules};
    use super::mines::mine;

    let rules = wide_rules();
    // A mine far east nobody has seen (object 0), red's own beside its hero (object 1).
    let anchor = Pos::new(1, 1, 0);
    let far = mine(&rules, "t:mine", Pos::new(20, 1, 0), None);
    let near = mine(&rules, "t:mine", anchor, Some(RED));
    let mut state = GameState::new(&rules, &wide(vec![far, near]), 7).unwrap();
    play(&mut state, &rules, RED, move_hero(0, &[anchor])).unwrap();
    let holder = |state: &GameState| state.army_dialog_holder(RED).map(|(.., holder)| holder);
    assert_eq!(holder(&state), Some(Holder::Mine(1)));
    holds(&state, &rules);
    // Red's world has no far mine: its dialog names the near one as object 0, by its type and
    // anchor the game's object 1.
    let world = state.world(&rules, RED, WORLD_SEED);
    assert_eq!(holder(&world), Some(Holder::Mine(0)));
    let named = |state: &GameState, at| {
        let object = state.adventure().object(at).unwrap();
        (object.object_type, object.anchor)
    };
    assert_eq!(named(&world, 0), named(&state, 1));
    assert_eq!(world.adventure().object(1), None);
}

// covers: ADV-MOV-002, ADV-FOG-006
#[test]
fn another_players_heroes_have_their_worlds_day_maximum_left() {
    use super::decisions::{move_hero, play};

    let rules = rules();
    let mut state = GameState::new(&rules, &setup(), 7).unwrap();
    play(&mut state, &rules, RED, GameCommand::EndTurn).unwrap();
    // Blue's hero walks a step and back: its points spent, nothing red sees moved.
    let blue = HeroId::new(1);
    let mut walked = state.clone();
    play(
        &mut walked,
        &rules,
        BLUE,
        move_hero(1, &[Pos::new(2, 1, 0)]),
    )
    .unwrap();
    play(
        &mut walked,
        &rules,
        BLUE,
        move_hero(1, &[Pos::new(2, 2, 0)]),
    )
    .unwrap();
    let points = |state: &GameState| {
        let hero = state.adventure().hero(blue).unwrap();
        (hero.movement, hero.max_movement)
    };
    assert_ne!(points(&walked), points(&state));
    let seen = |state: &GameState| observe(state, &rules, Viewer::Player(RED));
    assert_eq!(seen(&walked), seen(&state));
    let world = state.world(&rules, RED, WORLD_SEED);
    assert_eq!(walked.world(&rules, RED, WORLD_SEED), world);
    holds(&walked, &rules);
    // Its points: the day's maximum of its world's details and army, none spent; red's own as
    // they stand.
    let (core, part) = (rules.core(), rules.adventure());
    let most = (world.adventure())
        .day_maximum_of(core, part, world.heroes(), blue)
        .unwrap();
    assert_eq!(points(&world), (most, most));
    let red = HeroId::new(0);
    assert_eq!(world.adventure().hero(red), state.adventure().hero(red));
}
