//! Tests of the objects' contents and guards in a player's world (E31 T6e2, `world/contents.rs`;
//! AI-Q84, ADR-0030 point 14): for each replacement of the module's list, states that differ only
//! in what the viewer may not know of an object give it one world, which it observes as the game
//! and whose world is itself, holding the guess the list names; what the game shows beside the
//! map ([`WorldShown`]) kept.

use std::boxed::Box;
use std::format;
use std::sync::Arc;
use std::vec;
use std::vec::Vec;

use h3_content::{ArtifactClass, ArtifactTypeId, ContentPack, Formation, Ruleset, SpellId};
use h3_heroes::{ArtifactInstance, PrimarySkill, ScholarGift};

use super::world::SHOWN;
use super::*;
use super::{calendar, draws, dwellings, economy, garrisons, markets, quests, rewards};
use crate::command::{Offer, OfferKind, bit};
use crate::ruleset::AdventureRuleset;
use crate::setup::{
    Guards, Holds, Mission, MonsterSetup, ObjectSetup, PrisonerSetup, RewardRecord,
};
use crate::testing::{
    GNOLL, LOGISTICS, MONSTER, PATHFINDING, PEASANT, PIKEMAN, SCOUTING, WOLF, key,
    movement_rules_with, started,
};

type Rules = (Ruleset, AdventureRuleset);

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);
/// A viewer that is not a player of the game.
const NOBODY: PlayerId = PlayerId::new(2);

/// `state`'s world for `viewer`, the game showing it `shown`.
pub(super) fn world_of(
    rules: &Rules,
    state: &AdventureState,
    viewer: PlayerId,
    shown: &WorldShown<'_>,
) -> AdventureState {
    state.world(&rules.0, &rules.1, viewer, shown)
}

/// `state`'s world for each of `viewers` shows it the game and is its own world.
pub(super) fn invisible(
    rules: &Rules,
    state: &AdventureState,
    viewers: &[PlayerId],
    shown: &WorldShown<'_>,
) {
    for &viewer in viewers {
        let world = world_of(rules, state, viewer, shown);
        assert_eq!(
            world.observe(&rules.0, &rules.1, &[], viewer),
            state.observe(&rules.0, &rules.1, &[], viewer),
            "{viewer:?}"
        );
        assert!(
            world_of(rules, &world, viewer, shown) == world,
            "{viewer:?}"
        );
    }
}

/// `states` show red one observation and give it one world, each [`invisible`] to red, blue and
/// a non-player: red's world.
pub(super) fn one_world(
    rules: &Rules,
    states: &[AdventureState],
    shown: &WorldShown<'_>,
) -> AdventureState {
    let seen = states[0].observe(&rules.0, &rules.1, &[], RED);
    let world = world_of(rules, &states[0], RED, shown);
    for (n, state) in states.iter().enumerate() {
        assert_eq!(state.observe(&rules.0, &rules.1, &[], RED), seen, "{n}");
        assert!(world_of(rules, state, RED, shown) == world, "{n}");
        invisible(rules, state, &[RED, BLUE, NOBODY], shown);
    }
    world
}

/// Changes the object at `index` of `state`'s static map.
pub(super) fn change(state: &mut AdventureState, index: usize, edit: impl FnOnce(&mut MapObject)) {
    edit(&mut Arc::make_mut(&mut state.map).objects[index]);
}

/// Writes `state`'s visits: each player of `known` knows its object and explored its anchor, as
/// its visit did (a world drops an object its viewer does not see, and its knowledge with it),
/// each of `emptied` is emptied, as those that know it saw.
fn visited(state: &mut AdventureState, known: &[(PlayerId, usize)], emptied: &[usize]) {
    let mut visits = Visits::new(state.map().objects().len(), 2);
    for &(player, index) in known {
        visits.learn(player, index);
        let anchor = state.map().objects()[index].anchor;
        state.explored_mut(player).0.set(anchor, true);
    }
    for &index in emptied {
        visits.empty(index);
        // As each one's own visit left it (ADV-VIS-006).
        for &(player, _) in known.iter().filter(|&&(_, known)| known == index) {
            visits.see_emptied(player, index);
        }
    }
    state.visits = Some(Arc::new(visits));
}

/// The object at `index` of `world`'s static map.
fn at(world: &AdventureState, index: usize) -> &MapObject {
    &world.map().objects()[index]
}

/// The map of [`economy::setup`] (red's hero 1 on (0, 7), blue's hero 2 on (15, 7)) with five
/// pikemen on (2, 5) (object 0) and on (4, 6) (1), counted `counts`, under the month's rules
/// ([`calendar::rules`]: a month's monster's aggression from 1).
fn monsters(rules: &Rules, counts: [u32; 2], edit: impl Fn(&mut MonsterSetup)) -> AdventureState {
    let mut rows = economy::GRASS_ROWS;
    rows[5] = "ggMggggggggggggg";
    rows[6] = "ggggMggggggggggg";
    let mut setup = economy::setup(&rows, vec![]);
    for (object, count) in setup.map.objects.iter_mut().zip(counts) {
        let monster = object.monster.as_mut().unwrap();
        monster.count = count;
        edit(monster);
    }
    started(rules, &setup).unwrap()
}

// covers: ADV-FOG-006, ADV-MON-004
#[test]
fn a_wandering_monster_is_its_words_middle_count_in_a_world() {
    let rules = calendar::rules(200);
    // Counts of the same words; another disposition, the flags and a treasure; survivors of 15
    // on a monster of 40 and a fraction.
    let plain = monsters(&rules, [12, 3], |_| {});
    let other = monsters(&rules, [17, 4], |monster| {
        monster.disposition = 4;
        monster.never_flees = true;
        monster.no_growth = true;
        monster.treasure = vec![(GOLD, 100)];
    });
    let mut fought = monsters(&rules, [40, 3], |_| {});
    fought.set_army_left(0, vec![stack(0, PIKEMAN, 8), stack(2, PIKEMAN, 7)]);
    fought.set_fraction(1, 5);
    let world = one_world(&rules, &[plain, other, fought], &SHOWN);
    let guessed = |count| Monster {
        creature: PIKEMAN,
        count,
        aggression: 1,
        never_flees: false,
        no_growth: false,
        treasure: vec![],
        artifact: None,
    };
    assert_eq!(at(&world, 0).monster, Some(guessed(15)));
    assert_eq!(at(&world, 1).monster, Some(guessed(3)));
    assert_eq!((world.army_left(0), world.fraction(1)), (None, 0));
    // The middle count of each word, rounded up, a count of its word: of 1 to 4 for the first, of
    // 1 000 to twice that for the last, which a word past it is taken for.
    let words = rules.1.params().monsters().unwrap();
    let middles = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9].map(|word| words.count_middle(word));
    assert_eq!(middles, [3, 7, 15, 35, 75, 175, 375, 750, 1500, 1500]);
    for (word, middle) in (0..=8).zip(middles) {
        assert_eq!(words.count_word(middle), word);
    }
    assert_eq!(
        format!("{SHOWN:?}"),
        "WorldShown { window: None, merchants: false, offer: None, grail: None, .. }"
    );
}

/// The Spell Scroll of [`rewards::rules`].
const SCROLL: ArtifactTypeId = ArtifactTypeId::from_raw(7);

/// [`rewards::map_of`] with a wood pile, a gold pile, a campfire, a chest, a Wagon, an artifact
/// and a Spell Scroll on the top row from column 0 (objects 0 to 6), each seen by red, their
/// contents and draws `drawn`'s.
fn pickups(rules: &Rules, drawn: &[(Resolved, &[(ResourceId, u32)])]) -> AdventureState {
    let kinds = [
        "t:wood_pile",
        "t:gold_pile",
        "t:fire",
        "t:chest",
        "t:wagon",
        "t:artifact",
        "t:scroll",
    ];
    let objects = (kinds.iter().zip(0..))
        .map(|(k, x)| {
            let holds = match *k {
                "t:artifact" => Holds::Artifact(rewards::RING.into()),
                "t:scroll" => Holds::Artifact(ArtifactInstance::scroll(SCROLL, rewards::GUST)),
                _ => Holds::Nothing,
            };
            draws::object(rules, x, k, holds)
        })
        .collect();
    let mut state = rewards::map_of(rules, objects);
    for (index, (resolved, contents)) in drawn.iter().enumerate() {
        rewards::draw(&mut state, index, resolved.clone(), contents);
    }
    state
}

// covers: ADV-PIK-001, ADV-PIK-004, ADV-PIK-005
#[test]
fn what_a_pickup_gives_is_its_least_and_its_guards_none_in_a_world() {
    let rules = rewards::rules(false);
    let nothing = Resolved::Nothing;
    let plain = pickups(
        &rules,
        &[
            (nothing.clone(), &[(WOOD, 5)]),
            (nothing.clone(), &[(GOLD, 900)]),
            (nothing.clone(), &[(WOOD, 3), (GOLD, 300)]),
            (nothing.clone(), &[(GOLD, 1500)]),
            (Resolved::Artifact(rewards::RING), &[]),
        ],
    );
    // Other amounts and draws, guards on the wood pile with survivors and another scroll.
    let mut other = pickups(
        &rules,
        &[
            (nothing.clone(), &[(WOOD, 4)]),
            (nothing.clone(), &[(GOLD, 600)]),
            (nothing.clone(), &[(WOOD, 2), (GOLD, 200)]),
            (Resolved::Artifact(rewards::CHARM), &[]),
            (nothing, &[(WOOD, 4)]),
        ],
    );
    change(&mut other, 0, |pile| {
        pile.guards = Some(Guards {
            army: vec![stack(0, PIKEMAN, 2)],
            question: true,
        });
    });
    other.set_army_left(0, vec![stack(0, PIKEMAN, 1)]);
    change(&mut other, 6, |o| {
        o.holds = Holds::Artifact(ArtifactInstance::scroll(SCROLL, rewards::DOOM));
    });
    let world = one_world(&rules, &[plain, other], &SHOWN);
    let contents: Vec<&[(ResourceId, u32)]> = (0..5).map(|i| &at(&world, i).contents[..]).collect();
    assert_eq!(
        contents,
        [
            &[(WOOD, 3)][..],
            &[(GOLD, 500)],
            &[(WOOD, 2), (GOLD, 200)],
            &[(GOLD, 1000)],
            &[]
        ]
    );
    assert!((0..7).all(|i| at(&world, i).resolved == Resolved::Nothing));
    assert!((0..7).all(|i| at(&world, i).guards.is_none()));
    assert_eq!(
        (at(&world, 5).holds.clone(), at(&world, 6).holds.clone()),
        (Holds::Artifact(rewards::RING.into()), Holds::Nothing)
    );
    assert_eq!(world.army_left(0), None);
}

// covers: ADV-FOG-006, ADV-PIK-007
#[test]
fn which_artifact_lies_on_the_map_is_seen_and_a_world_s_too() {
    // R-l5-1: a random one's draw, one the map places; a scroll's spell, a chest's artifact and a
    // Corpse's never.
    let rules = rewards::rules(false);
    let seen = |state: &AdventureState| {
        let view = state.observe(&rules.0, &rules.1, &[], RED);
        view.objects.iter().map(|o| o.artifact).collect::<Vec<_>>()
    };
    let lying = |key, holds, resolved| {
        let mut state = rewards::map_of(&rules, vec![draws::object(&rules, 0, key, holds)]);
        rewards::draw(&mut state, 0, resolved, &[]);
        state
    };
    for artifact in [rewards::RING, rewards::CHARM] {
        let draw = Resolved::Artifact(artifact);
        let random = lying("t:random_treasure", Holds::Nothing, draw.clone());
        assert_eq!(seen(&random), [Some(artifact)]);
        let world = one_world(&rules, &[random], &SHOWN);
        assert_eq!(at(&world, 0).resolved, draw);
        let holds = Holds::Artifact(artifact.into());
        let placed = lying("t:artifact", holds.clone(), Resolved::Nothing);
        assert_eq!(seen(&placed), [Some(artifact)]);
        let world = one_world(&rules, &[placed], &SHOWN);
        assert_eq!(at(&world, 0).holds, holds);
        for key in ["t:chest", "t:corpse"] {
            let hidden = lying(key, Holds::Nothing, draw.clone());
            assert_eq!(seen(&hidden), [None], "{key}");
        }
    }
    let scroll = Holds::Artifact(ArtifactInstance::scroll(SCROLL, rewards::GUST));
    let scroll = lying("t:scroll", scroll, Resolved::Nothing);
    assert_eq!(seen(&scroll), [None]);
}

/// [`rewards::map_of`] with a Shrine, a Witch Hut, a University, a Tree of Knowledge, a Scholar,
/// the Pyramid and a Wagon on the top row from column 0 (objects 0 to 6), each seen by red,
/// holding `holds` and drawn `drawn`.
fn teachers(rules: &Rules, holds: [Holds; 3], drawn: [Resolved; 6]) -> AdventureState {
    let [spell, skills, gift] = holds;
    let objects = vec![
        draws::object(rules, 0, "t:shrine", spell),
        draws::object(rules, 1, "t:hut", skills),
        draws::object(rules, 2, "t:university", Holds::Nothing),
        draws::object(rules, 3, "t:tree", Holds::Nothing),
        draws::object(rules, 4, "t:scholar", gift),
        draws::object(rules, 5, "t:pyramid", Holds::Nothing),
        draws::object(rules, 6, "t:wagon", Holds::Nothing),
    ];
    let mut state = rewards::map_of(rules, objects);
    for (index, resolved) in drawn.into_iter().enumerate() {
        rewards::draw(&mut state, index, resolved, &[]);
    }
    state
}

// covers: ADV-VIS-006, ADV-TCH-004
#[test]
fn what_its_viewer_learned_by_its_visits_is_all_a_world_keeps_of_a_draw() {
    let rules = rewards::rules(false);
    let none = || [Holds::Spell(None), Holds::Skills(None), Holds::Gift(None)];
    let first = || {
        [
            Resolved::Spell(rewards::GUST),
            Resolved::Skill(LOGISTICS),
            Resolved::Skills(vec![PATHFINDING, LOGISTICS]),
            Resolved::Price(1),
            Resolved::Scholar(ScholarGift::Skill(LOGISTICS), PrimarySkill::Attack),
            Resolved::Spell(rewards::DOOM),
        ]
    };
    let all: Vec<(PlayerId, usize)> = (0..7).map(|index| (RED, index)).collect();
    // Known to red, the Wagon emptied: the map's spell, mask and gift, the Scholar's and the
    // Pyramid's draws and blue's knowledge are not.
    let mut known = teachers(&rules, none(), first());
    visited(&mut known, &all, &[6]);
    let [shrine, hut, university, tree, ..] = first();
    let mut other = teachers(
        &rules,
        [
            Holds::Spell(Some(rewards::GUST)),
            Holds::Skills(Some(vec![LOGISTICS, PATHFINDING])),
            Holds::Gift(Some(ScholarGift::Spell(rewards::GUST))),
        ],
        [
            shrine.clone(),
            hut.clone(),
            university.clone(),
            tree.clone(),
            Resolved::Scholar(ScholarGift::Spell(rewards::GUST), PrimarySkill::Power),
            Resolved::Spell(SpellId::from_raw(5)),
        ],
    );
    let mut both = all.clone();
    both.push((BLUE, 0));
    visited(&mut other, &both, &[6]);
    let world = one_world(&rules, &[known, other], &SHOWN);
    let resolved: Vec<Resolved> = (0..7).map(|i| at(&world, i).resolved.clone()).collect();
    let nothing = || Resolved::Nothing;
    let kept = [
        shrine,
        hut,
        university,
        tree,
        nothing(),
        nothing(),
        nothing(),
    ];
    assert_eq!(resolved, kept);
    let holds = [0, 1, 4].map(|i| at(&world, i).holds.clone());
    assert_eq!(holds, none());
    assert!(world.visits().unwrap().is_emptied(6));
    // Unknown to red, other draws: every draw none, an emptied mark of blue's knowledge dropped.
    let mut unknown = teachers(&rules, none(), first());
    let blue: Vec<(PlayerId, usize)> = (0..7).map(|index| (BLUE, index)).collect();
    visited(&mut unknown, &blue, &[6]);
    let drawn = [
        Resolved::Spell(SpellId::from_raw(1)),
        Resolved::Skill(PATHFINDING),
        Resolved::Skills(vec![SCOUTING]),
        Resolved::Price(2),
        nothing(),
        nothing(),
    ];
    let world = one_world(&rules, &[unknown, teachers(&rules, none(), drawn)], &SHOWN);
    assert!((0..7).all(|i| at(&world, i).resolved == Resolved::Nothing));
    assert!(world.visits().is_none());
}

/// [`draws::bank_rules`] with the bank `t:bank` of three levels: 5 peasants; 20 peasants with a
/// treasure and a relic; 30 gnolls and 20 wolves with a minor artifact.
fn bank_rules() -> Rules {
    draws::bank_rules(vec![(
        "t:bank",
        vec![
            draws::bank_level(40, &[("t:peasant", 5)], 0, [0; 4]),
            draws::bank_level(40, &[("t:peasant", 20)], 0, [1, 0, 0, 1]),
            draws::bank_level(20, &[("t:gnoll", 30), ("t:wolf", 20)], 0, [0, 1, 0, 0]),
        ],
    )])
}

/// A bank as it stands: its level, its guards as drawn and the army a battle left on it.
type BankAt = (u8, Vec<ArmyStack>, Option<Vec<ArmyStack>>);

/// [`rewards::map_of`] with seven banks on the top row from column 0 (objects 0 to 6), each seen
/// by red, standing as `banks` gives it with `artifacts` drawn; red knows each but the first,
/// the second is looted.
fn banks(rules: &Rules, banks: [BankAt; 7], artifacts: &[ArtifactTypeId]) -> AdventureState {
    let objects = (0..7)
        .map(|x| draws::object(rules, x, "t:bank", Holds::Nothing))
        .collect();
    let mut state = rewards::map_of(rules, objects);
    for (index, (level, guards, left)) in banks.into_iter().enumerate() {
        change(&mut state, index, |bank| {
            bank.resolved = Resolved::Bank {
                level,
                artifacts: artifacts.to_vec(),
            };
            bank.guards = Some(Guards {
                army: guards,
                question: true,
            });
        });
        if let Some(left) = left {
            state.set_army_left(index, left);
        }
    }
    let known: Vec<(PlayerId, usize)> = (1..7).map(|index| (RED, index)).collect();
    visited(&mut state, &known, &[1]);
    state
}

// covers: ADV-BNK-002, ADV-BNK-006
#[test]
fn a_bank_is_the_first_level_its_hint_gives_in_a_world() {
    let rules = bank_rules();
    let peasants = || vec![stack(0, PEASANT, 10), stack(1, PEASANT, 10)];
    let level_two = || vec![stack(0, GNOLL, 30), stack(1, WOLF, 20)];
    // Unknown; looted; no guards left; the hint of level 1's guards; a hint of level 1's word
    // but not its creature; a hint of no level's word; level 2's guards.
    let first = banks(
        &rules,
        [
            (1, peasants(), None),
            (1, peasants(), None),
            (1, peasants(), Some(vec![])),
            (1, peasants(), None),
            (
                1,
                peasants(),
                Some(vec![stack(0, PEASANT, 15), stack(1, PIKEMAN, 10)]),
            ),
            (
                0,
                vec![stack(0, PEASANT, 5)],
                Some(vec![stack(0, GNOLL, 300)]),
            ),
            (2, level_two(), None),
        ],
        &[rewards::RING, rewards::CHARM],
    );
    let gnolls = |count| vec![stack(0, GNOLL, count), stack(1, GNOLL, count)];
    let second = banks(
        &rules,
        [
            (2, level_two(), Some(vec![stack(0, GNOLL, 3)])),
            (2, level_two(), Some(vec![])),
            (2, level_two(), Some(vec![])),
            (2, level_two(), Some(vec![stack(1, PEASANT, 25)])),
            (
                2,
                level_two(),
                Some(vec![stack(0, GNOLL, 12), stack(3, WOLF, 10)]),
            ),
            (1, vec![stack(2, GNOLL, 260)], None),
            (2, [gnolls(10), vec![stack(2, WOLF, 30)]].concat(), None),
        ],
        &[rewards::CHARM],
    );
    let world = one_world(&rules, &[first, second], &SHOWN);
    let bank = |index| {
        let object = at(&world, index);
        let Resolved::Bank { level, artifacts } = &object.resolved else {
            panic!("{:?}", object.resolved);
        };
        let guards = object.guards.as_ref().unwrap();
        assert!(guards.question);
        (
            *level,
            guards.army.clone(),
            artifacts.len(),
            world.army_left(index).map(<[_]>::to_vec),
        )
    };
    let level = |n: u8| match n {
        0 => (0, vec![stack(0, PEASANT, 5)], 0),
        1 => (1, vec![stack(0, PEASANT, 20)], 2),
        _ => (2, level_two(), 1),
    };
    let with = |(n, guards, artifacts), left| (n, guards, artifacts, left);
    assert_eq!(bank(0), with(level(0), None));
    assert_eq!(bank(1), with(level(0), None));
    assert_eq!(bank(2), with(level(0), Some(vec![])));
    assert_eq!(bank(3), with(level(1), None));
    let hinted = vec![stack(0, PEASANT, 34), stack(1, PIKEMAN, 1)];
    assert_eq!(bank(4), with(level(1), Some(hinted)));
    assert_eq!(bank(5), with(level(0), Some(vec![stack(0, GNOLL, 375)])));
    assert_eq!(bank(6), with(level(2), None));
    assert!(world.visits().unwrap().is_emptied(1));
}

/// A map garrison of `army` on `(x, y)` of the economy tests' map, removable as `removable`.
fn garrison(rules: &Rules, (x, y): (u16, u16), army: &[ArmyStack], removable: bool) -> ObjectSetup {
    ObjectSetup {
        holds: Holds::Garrison {
            army: army.to_vec(),
            removable,
        },
        ..economy::object(rules, x, y, "t:garrison")
    }
}

/// The economy tests' map ([`economy::setup`]) under [`garrisons::bonus_rules`] with three map
/// garrisons seen by red: a neutral one of `neutral` on (2, 6) (object 0), red's on (3, 5) and
/// blue's on (4, 6), each of 12 pikemen in slot 1 and 30 gnolls in slot 4, removable as
/// `removable` gives each.
fn garrisons_of(rules: &Rules, neutral: &[ArmyStack], removable: [bool; 3]) -> AdventureState {
    let army = [stack(1, PIKEMAN, 12), stack(4, GNOLL, 30)];
    let objects = vec![
        garrison(rules, (2, 6), neutral, removable[0]),
        garrison(rules, (3, 5), &army, removable[1]),
        garrison(rules, (4, 6), &army, removable[2]),
    ];
    let mut state = started(rules, &economy::setup(&economy::GRASS_ROWS, objects)).unwrap();
    state.set_owner(1, RED);
    state.set_owner(2, BLUE);
    state
}

// covers: ADV-GAR-006, ADV-OWN-003
#[test]
fn a_map_garrisons_army_is_what_its_viewers_level_shows_in_a_world() {
    let rules = garrisons::bonus_rules();
    let army = [stack(1, PIKEMAN, 12), stack(4, GNOLL, 30)];
    let first = garrisons_of(&rules, &army, [false, false, false]);
    // Counts of the same words with survivors of the same words, another removable flag for the
    // neutral one and blue's.
    let mut second = garrisons_of(
        &rules,
        &[stack(1, PIKEMAN, 18), stack(4, GNOLL, 45)],
        [true, false, true],
    );
    second.set_army_left(0, vec![stack(1, PIKEMAN, 11), stack(4, GNOLL, 25)]);
    let garrison_in = |world: &AdventureState, index| match &at(world, index).holds {
        Holds::Garrison { army, removable } => (army.clone(), *removable),
        other => panic!("{other:?}"),
    };
    let renumbered =
        |counts: [u32; 2]| vec![stack(0, PIKEMAN, counts[0]), stack(1, GNOLL, counts[1])];
    for level in 0..=3u8 {
        let shows = move |_: usize| level;
        let shown = WorldShown {
            garrison_level: &shows,
            ..SHOWN
        };
        // Visions shows the counts: no pair at level 3.
        let world = if level < 3 {
            one_world(&rules, &[first.clone(), second.clone()], &shown)
        } else {
            invisible(&rules, &first, &[RED, BLUE, NOBODY], &shown);
            world_of(&rules, &first, RED, &shown)
        };
        // At 1 a week's growth of each creature; at 0 nothing is shown.
        let seen = match level {
            0 => vec![],
            1 => renumbered([14, 12]),
            2 => renumbered([15, 35]),
            _ => renumbered([12, 30]),
        };
        // The neutral one: three weeks' at 1, at 0 three stacks of three weeks' growth of the
        // first creature of level 3.
        let neutral = match level {
            0 => [0, 1, 2].map(|slot| stack(slot, WOLF, 24)).to_vec(),
            1 => renumbered([42, 36]),
            _ => seen.clone(),
        };
        // Red's own as it stands from level 3, removable as it is; another's removable.
        let own = if level == 3 {
            army.to_vec()
        } else {
            seen.clone()
        };
        assert_eq!(garrison_in(&world, 0), (neutral, true), "{level}");
        assert_eq!(garrison_in(&world, 1), (own, false), "{level}");
        assert_eq!(garrison_in(&world, 2), (seen, true), "{level}");
        assert_eq!(world.army_left(0), None);
    }
}

// covers: ADV-GAR-006, CPU-TRN-007
#[test]
fn a_neutral_map_garrison_the_game_shows_nothing_of_is_manned_in_a_world() {
    // An empty one looks as a manned one does: one world, manned.
    let rules = garrisons::bonus_rules();
    let army = [stack(1, PIKEMAN, 12)];
    let manned = garrisons_of(&rules, &army, [true; 3]);
    let empty = garrisons_of(&rules, &[], [true; 3]);
    let world = one_world(&rules, &[manned, empty.clone()], &SHOWN);
    assert_eq!(world.garrison_army(0).len(), 3);
    assert!(world.garrison_army(1).is_empty() && world.garrison_army(2).is_empty());
    // From the first Tavern on the game shows that it is empty.
    let shown = WorldShown {
        garrison_level: &|_| 1,
        ..SHOWN
    };
    let world = world_of(&rules, &empty, RED, &shown);
    assert!(world.garrison_army(0).is_empty());
    // Without a creature of level 3 the world knows none to put there.
    let without = (economy::rules().0, rules.1);
    let world = world_of(&without, &empty, RED, &SHOWN);
    assert!(world.garrison_army(0).is_empty());
}

// covers: ADV-BON-003, ADV-BON-007
#[test]
fn a_fountain_of_fortune_is_its_kinds_first_value_and_every_spring_full_in_a_world() {
    let rules = garrisons::bonus_rules();
    let objects = vec![
        economy::object(&rules, 2, 6, "t:fountain"),
        economy::object(&rules, 3, 6, "t:spring"),
    ];
    let mut state = started(&rules, &economy::setup(&economy::GRASS_ROWS, objects)).unwrap();
    state.fortunes = Some(vec![2].into());
    let mut other = state.clone();
    other.fortunes = Some(vec![3].into());
    other.springs = Some(Arc::new(vec![Pos::new(3, 6, 0)]));
    let world = one_world(&rules, &[state, other], &SHOWN);
    assert_eq!(
        (world.fortune(0), world.springs.as_deref()),
        (Some(-1), None)
    );
}

/// [`dwellings::setup`] under [`dwellings::rules`] with a dwelling of level 5 (guarded) on (3, 6)
/// (object 0), a Refugee Camp on (2, 4) (1) and a dwelling of level 5 on (4, 4) (2), each seen
/// by red.
fn dwellings_of(rules: &Rules) -> AdventureState {
    let dwelling = |at| {
        let two = dwellings::mask(&[(0, 0), (1, 0)]);
        dwellings::placed(rules, "t:d5", at, two, dwellings::mask(&[(0, 0)]))
    };
    let one = dwellings::mask(&[(0, 0)]);
    let objects = vec![
        dwelling((3, 6)),
        dwellings::placed(rules, "t:camp", (2, 4), one, one),
        dwelling((4, 4)),
    ];
    started(rules, &dwellings::setup(objects)).unwrap()
}

// covers: ADV-DWL-002, ADV-RFG-001
#[test]
fn a_dwelling_is_as_its_week_begins_and_a_camp_deserted_in_a_world() {
    let rules = dwellings::rules();
    let built = dwellings_of(&rules);
    let full: (Vec<u32>, Vec<ArmyStack>) = (
        built.dwelling_counts(0).unwrap().to_vec(),
        built.dwelling_guards(0),
    );
    assert!(!full.1.is_empty());
    assert!(!world_of(&rules, &built, RED, &SHOWN).dwellings_written());
    // Red's own dwelling; bought from and beaten, the camp of another creature.
    let mut first = built.clone();
    first.set_owner(2, RED);
    let mut second = first.clone();
    let c2 = rules.0.creature_by_key("t:c2").unwrap();
    second.set_dwelling(0, &[0, 1], &[]);
    second.set_dwelling(2, &[1, 0], &[]);
    second.set_camp(1, c2, 7);
    let world = one_world(&rules, &[first, second.clone()], &SHOWN);
    let week = |world: &AdventureState, index| {
        (
            world.dwelling_counts(index).unwrap().to_vec(),
            world.dwelling_guards(index),
        )
    };
    assert_eq!(week(&world, 0), full);
    assert_eq!(week(&world, 2), (full.0.clone(), vec![]));
    let first_creature = rules.1.random_monsters(&rules.0, [1, 3]).next().unwrap();
    assert_ne!(first_creature, c2);
    assert_eq!(world.camp(1), Some((first_creature, 0)));
    // An open window keeps its dwelling's week or its camp as they stand.
    for (window, kept) in [(0, true), (1, false)] {
        let shown = WorldShown {
            window: Some(window),
            ..SHOWN
        };
        invisible(&rules, &second, &[RED], &shown);
        let open = world_of(&rules, &second, RED, &shown);
        let dwelling = if kept {
            (vec![0, 1], vec![])
        } else {
            full.clone()
        };
        assert_eq!(week(&open, 0), dwelling, "{window}");
        let camp = if kept { first_creature } else { c2 };
        assert_eq!(
            open.camp(1),
            Some((camp, if kept { 0 } else { 7 })),
            "{window}"
        );
    }
}

/// The economy tests' map ([`economy::rules`], [`economy::setup`]) with two abandoned mines of
/// wood or gold, drawn gold with 150 peasants, on (2, 6) (object 0, neutral) and (3, 5) (1,
/// red's), a sawmill on (4, 6) (2), a Shipyard on (1, 5) (3), a Windmill on (2, 4) (4), a Water
/// Wheel on (3, 4) (5) and a Garden on (1, 3) (6), each seen by red.
fn economy_of(rules: &Rules) -> AdventureState {
    let abandoned = |x, y| ObjectSetup {
        holds: Holds::Resources(vec![WOOD, GOLD]),
        ..economy::object(rules, x, y, "t:abandoned")
    };
    let objects = vec![
        abandoned(2, 6),
        abandoned(3, 5),
        economy::object(rules, 4, 6, "t:sawmill"),
        economy::object(rules, 1, 5, "t:shipyard"),
        economy::object(rules, 2, 4, "t:windmill"),
        economy::object(rules, 3, 4, "t:water_wheel"),
        economy::object(rules, 1, 3, "t:garden"),
    ];
    let mut state = started(rules, &economy::setup(&economy::GRASS_ROWS, objects)).unwrap();
    for index in [0, 1] {
        change(&mut state, index, |mine| {
            mine.resolved = Resolved::Mine {
                resource: GOLD,
                guards: 150,
            };
        });
    }
    state.set_owner(1, RED);
    state
}

/// `state` with the armies `left` on its objects.
fn left_on(state: &AdventureState, left: &[(usize, Vec<ArmyStack>)]) -> AdventureState {
    let mut state = state.clone();
    for (index, army) in left {
        state.set_army_left(*index, army.clone());
    }
    state
}

// covers: ADV-MIN-003, ADV-OWN-003
#[test]
fn a_mines_guards_are_what_their_hint_shows_another_team_in_a_world() {
    let rules = economy::rules();
    let built = economy_of(&rules);
    // An object's draw, holds and army left in a world.
    let mine = |world: &AdventureState, index| {
        (
            at(world, index).resolved.clone(),
            at(world, index).holds.clone(),
            world.army_left(index).map(<[_]>::to_vec),
        )
    };
    let wood = |guards| Resolved::Mine {
        resource: WOOD,
        guards,
    };
    let set = |resource| Holds::Resources(vec![resource]);
    // Another draw of the guards' word, another set, the draw's form as an army left.
    let mut other = built.clone();
    change(&mut other, 0, |mine| {
        mine.resolved = Resolved::Mine {
            resource: WOOD,
            guards: 120,
        };
        mine.holds = set(GOLD);
    });
    let drawn = vec![stack(0, PEASANT, 110)];
    let cases = [
        (
            vec![built.clone(), other.clone(), left_on(&built, &[(0, drawn)])],
            (wood(175), None),
        ),
        (
            vec![
                left_on(
                    &built,
                    &[(0, vec![stack(0, PEASANT, 60), stack(2, PIKEMAN, 60)])],
                ),
                left_on(
                    &built,
                    &[(0, vec![stack(0, GNOLL, 100), stack(1, PEASANT, 50)])],
                ),
            ],
            (
                wood(0),
                Some(vec![stack(0, PIKEMAN, 174), stack(1, GNOLL, 1)]),
            ),
        ),
        (
            vec![
                left_on(&built, &[(0, vec![stack(3, PIKEMAN, 30)])]),
                left_on(&built, &[(0, vec![stack(0, PIKEMAN, 45)])]),
            ],
            (wood(0), Some(vec![stack(0, PIKEMAN, 35)])),
        ),
        (
            vec![
                left_on(&built, &[(0, vec![])]),
                left_on(&other, &[(0, vec![])]),
            ],
            (wood(0), Some(vec![])),
        ),
    ];
    for (n, (states, (resolved, left))) in cases.into_iter().enumerate() {
        let world = one_world(&rules, &states, &SHOWN);
        assert_eq!(mine(&world, 0), (resolved, set(WOOD), left), "{n}");
    }
    // Red's own: its draw and its guards as they stand.
    let own = [
        (vec![], (150, None)),
        (vec![(1, vec![stack(0, PEASANT, 110)])], (110, None)),
        (
            vec![(1, vec![stack(2, GNOLL, 7)])],
            (0, Some(vec![stack(2, GNOLL, 7)])),
        ),
    ];
    for (left, (guards, army)) in own {
        let state = left_on(&built, &left);
        invisible(&rules, &state, &[RED, BLUE, NOBODY], &SHOWN);
        let world = world_of(&rules, &state, RED, &SHOWN);
        let drawn = Resolved::Mine {
            resource: GOLD,
            guards,
        };
        assert_eq!(mine(&world, 1), (drawn, set(GOLD), army));
    }
    // A sawmill's guards by their hint; none without.
    let guarded = one_world(
        &rules,
        &[
            left_on(&built, &[(2, vec![stack(1, GNOLL, 7)])]),
            left_on(&built, &[(2, vec![stack(0, GNOLL, 9)])]),
        ],
        &SHOWN,
    );
    assert_eq!(guarded.army_left(2), Some(&[stack(0, GNOLL, 7)][..]));
    assert_eq!(world_of(&rules, &built, RED, &SHOWN).army_left(2), None);
}

// covers: ADV-SHY-001, ADV-WEK-001, ADV-OWN-003
#[test]
fn a_shipyards_tile_is_its_teams_and_a_weekly_object_its_kinds_least_in_a_world() {
    let rules = economy::rules();
    let tile = Pos::new(0, 5, 0);
    let mut built = economy_of(&rules);
    change(&mut built, 3, |shipyard| {
        shipyard.resolved = Resolved::BoatTile(tile)
    });
    // No boat tile; other contents, blue's marks.
    let mut other = built.clone();
    change(&mut other, 3, |shipyard| {
        shipyard.resolved = Resolved::Nothing
    });
    for (place, (resource, amount)) in [(GOLD, 6), (GOLD, 0), (WOOD, 5)].into_iter().enumerate() {
        other.set_weekly(
            place,
            Weekly {
                resource,
                amount,
                marks: bit(BLUE),
            },
        );
    }
    let world = one_world(&rules, &[built.clone(), other], &SHOWN);
    assert_eq!(at(&world, 3).resolved, Resolved::Nothing);
    let least = |marks| {
        [(WOOD, 3), (GOLD, 1000), (GOLD, 500)].map(|(resource, amount)| Weekly {
            resource,
            amount,
            marks,
        })
    };
    let weekly = |world: &AdventureState| [4, 5, 6].map(|index| *world.weekly(index).unwrap());
    assert_eq!(weekly(&world), least(0));
    // Red's own Shipyard keeps its tile; the marks are red's bit alone.
    let mut own = built.clone();
    own.set_owner(3, RED);
    let mut marked = own.clone();
    for (place, marks) in [(0, bit(RED)), (1, bit(RED) | bit(BLUE)), (2, bit(RED))] {
        let weekly = *built.weekly(built.map().weeklies()[place]).unwrap();
        own.set_weekly(place, Weekly { marks, ..weekly });
        marked.set_weekly(
            place,
            Weekly {
                marks: bit(RED),
                ..weekly
            },
        );
    }
    let world = one_world(&rules, &[own, marked], &SHOWN);
    assert_eq!(at(&world, 3).resolved, Resolved::BoatTile(tile));
    assert_eq!(weekly(&world), least(bit(RED)));
}

// covers: ADV-MKT-006, TWN-STK-001
#[test]
fn a_black_markets_stock_and_the_merchants_are_kept_only_while_their_window_is_open() {
    let rules = markets::rules();
    let classes = [ArtifactClass::Treasure, ArtifactClass::Minor];
    let market = |stock: Vec<ArtifactTypeId>, seed| {
        let objects = vec![draws::object(&rules, 2, "t:black_market", Holds::Nothing)];
        let mut state = rewards::map_of(&rules, objects);
        rewards::draw(&mut state, 0, Resolved::Stock(stock), &[]);
        state.draw_merchants(&rules.0, &classes, &mut dwellings::seeded(seed));
        state
    };
    let (ring, charm, cloak, helm) = (
        rewards::RING,
        rewards::CHARM,
        ArtifactTypeId::from_raw(3),
        ArtifactTypeId::from_raw(4),
    );
    let first = market(vec![ring, charm, cloak], 1);
    let mut second = market(vec![charm, helm], 2);
    let mut visits = Visits::new(1, 2);
    visits.sell(0, 1);
    second.visits = Some(Arc::new(visits));
    assert_ne!(first.merchants_stock(), second.merchants_stock());
    let world = one_world(&rules, &[first, second.clone()], &SHOWN);
    assert_eq!(at(&world, 0).resolved, Resolved::Stock(vec![]));
    // No entry at all, where a stock sold out has one per class (E31 T7d).
    assert_eq!((world.merchants_stock(), world.visits()), (&[][..], None));
    // The market's window: its stock and sold entries; the merchants': their stock.
    let open = WorldShown {
        window: Some(0),
        ..SHOWN
    };
    invisible(&rules, &second, &[RED], &open);
    let world = world_of(&rules, &second, RED, &open);
    assert_eq!(at(&world, 0).resolved, Resolved::Stock(vec![charm, helm]));
    assert!(world.visits().unwrap().is_sold(0, 1));
    let merchants = WorldShown {
        merchants: true,
        ..SHOWN
    };
    invisible(&rules, &second, &[RED, BLUE, NOBODY], &merchants);
    let world = world_of(&rules, &second, RED, &merchants);
    assert_eq!(world.merchants_stock(), second.merchants_stock());
}

/// A wandering monster of five pikemen on (5, 1).
fn monster(rules: &Rules) -> ObjectSetup {
    ObjectSetup {
        anchor: Pos::new(5, 1, 0),
        object_type: Some(MONSTER),
        monster: Some(MonsterSetup {
            creature: Some(PIKEMAN),
            count: 5,
            disposition: 2,
            never_flees: false,
            no_growth: false,
            treasure: vec![],
            artifact: None,
        }),
        ..draws::object(rules, 5, "t:box", Holds::Nothing)
    }
}

/// [`rewards::setup_of`] under [`quests::rules`] (red's hero 1 on (1, 1), blue's hero 2 on
/// (14, 1)): a Pandora's Box on (12, 0) (object 0, unseen by red), the monster on (5, 1) (1), a
/// Seer's Hut on (2, 0) whose quest is the monster's defeat (2), a Quest Guard on (3, 0) of
/// `level` (3), a Seer's Hut on (11, 0) of the monster's defeat (4, unseen by red), a Prison
/// on (4, 0) (5) and a Pandora's Box on (6, 0) (6); the quests' states `quests`.
fn quest_map(rules: &Rules, level: u32, quests: [QuestState; 3]) -> AdventureState {
    let defeat = || quests::quest(Mission::DefeatMonster(Some(1)));
    let objects = vec![
        draws::object(rules, 12, "t:box", Holds::Record(Box::default())),
        monster(rules),
        draws::object(rules, 2, "t:seer", defeat()),
        draws::object(
            rules,
            3,
            "t:quest_guard",
            quests::quest(Mission::Level(level)),
        ),
        draws::object(rules, 11, "t:seer", defeat()),
        draws::object(rules, 4, "t:prison", Holds::Nothing),
        draws::object(rules, 6, "t:box", Holds::Record(Box::default())),
    ];
    let mut setup = rewards::setup_of(objects);
    setup.prisoners = vec![PrisonerSetup {
        id: HeroId::new(3),
        army: vec![stack(0, PEASANT, 1)],
        formation: Formation::Loose,
        patrol: None,
    }];
    let mut state = started(rules, &setup).unwrap();
    state.quests = Some(quests.to_vec().into());
    state
}

/// A held quest's state visited by `visited`'s players with `record`.
const fn held(visited: u8, record: QuestRecord) -> QuestState {
    QuestState {
        held: true,
        visited,
        record,
    }
}

// covers: ADV-QST-011, ADV-QST-008, ADV-PRI-001, ADV-PIK-013
#[test]
fn a_quest_is_kept_only_in_its_viewers_log_and_a_prison_and_a_box_hold_nothing_in_a_world() {
    let rules = quests::rules();
    let (red, blue) = (bit(RED), bit(BLUE));
    let none = QuestRecord::Monster(None);
    let first = quest_map(
        &rules,
        5,
        [
            held(red, none),
            held(blue, QuestRecord::Nothing),
            held(blue, none),
        ],
    );
    // Blue's visit and defeat; another level for the Quest Guard red did not visit; another
    // prisoner, another box.
    let mut second = quest_map(
        &rules,
        9,
        [
            held(red | blue, QuestRecord::Monster(Some(BLUE))),
            held(0, QuestRecord::Nothing),
            held(blue, QuestRecord::Monster(Some(RED))),
        ],
    );
    change(&mut second, 5, |prison| {
        prison.resolved = Resolved::Prisoner {
            hero: HeroId::new(4),
            army: vec![stack(0, PIKEMAN, 5)],
            formation: Formation::Tight,
        };
    });
    for index in [0, 6] {
        change(&mut second, index, |pandora| {
            pandora.holds = Holds::Record(Box::new(RewardRecord {
                resources: vec![(GOLD, 500)],
                ..RewardRecord::default()
            }));
        });
    }
    assert!(matches!(at(&first, 5).resolved, Resolved::Prisoner { .. }));
    let world = one_world(&rules, &[first.clone(), second], &SHOWN);
    // Red's world: the monster (0), the hut (1), the guard (2), the Prison (3), the box (4).
    assert_eq!(
        at(&world, 1).holds,
        quests::quest(Mission::DefeatMonster(Some(0)))
    );
    assert_eq!(at(&world, 2).holds, Holds::Nothing);
    assert_eq!(at(&world, 3).resolved, Resolved::Nothing);
    assert_eq!(at(&world, 4).holds, Holds::Record(Box::default()));
    assert_eq!(world.quest(1), Some(&held(red, none)));
    let unheld = QuestState {
        held: false,
        visited: 0,
        record: QuestRecord::Nothing,
    };
    assert_eq!(world.quest(2), Some(&unheld));
    // Blue's: the box (0), the guard it visited, far from what it sees (1), and its hut (2), whose
    // monster it does not see.
    let world = world_of(&rules, &first, BLUE, &SHOWN);
    assert_eq!(at(&world, 1).holds, quests::quest(Mission::Level(5)));
    assert_eq!(
        at(&world, 2).holds,
        quests::quest(Mission::DefeatMonster(None))
    );
    assert_eq!(world.quest(1), Some(&held(blue, QuestRecord::Nothing)));
    assert_eq!(world.quest(2), Some(&held(blue, none)));
}

// covers: ADV-VIS-006, TWN-COV-001
#[test]
fn an_object_its_viewer_knows_or_marked_stays_in_its_world_unseen() {
    let rules = rewards::rules(false);
    let none = [Holds::Spell(None), Holds::Skills(None), Holds::Gift(None)];
    let drawn = [
        Resolved::Spell(rewards::GUST),
        Resolved::Skill(LOGISTICS),
        Resolved::Skills(vec![PATHFINDING]),
        Resolved::Price(1),
        Resolved::Nothing,
        Resolved::Nothing,
    ];
    let mut state = teachers(&rules, none, drawn);
    // Red knows the Shrine (0) and its hero marked the Tree (3), each hidden again since (a Cover
    // of Darkness, TWN-COV-001); the University (2) is hidden too, neither known nor marked.
    let mut visits = Visits::new(state.map().objects().len(), 2);
    visits.learn(RED, 0);
    visits.mark(HeroId::new(1), 3);
    state.visits = Some(Arc::new(visits));
    for x in [0, 2, 3] {
        state.explored_mut(RED).0.set(Pos::new(x, 0, 0), false);
    }
    invisible(&rules, &state, &[RED, BLUE, NOBODY], &SHOWN);
    let world = world_of(&rules, &state, RED, &SHOWN);
    let kept = |x: u16| {
        world
            .map()
            .objects()
            .iter()
            .find(|o| o.anchor == Pos::new(x, 0, 0))
    };
    assert!(kept(2).is_none());
    assert!(kept(3).is_some());
    assert_eq!(kept(0).unwrap().resolved, Resolved::Spell(rewards::GUST));
}

// covers: ADV-WEK-001, ADV-BON-003
#[test]
fn a_weekly_or_a_fountains_guess_of_another_kind_is_nothing() {
    use crate::state::world::{first_fortune, least_weekly};
    assert_eq!(least_weekly(None), (ResourceId::from_raw(0), 0));
    assert_eq!(first_fortune(None), 0);
}

/// Red's hero 0's question `kind` at `state`'s object `index`, named by its type and anchor.
fn asked(state: &AdventureState, index: usize, kind: OfferKind) -> Offer {
    let object = &state.map().objects()[index];
    Offer {
        hero: HeroId::new(0),
        object_type: object.object_type.unwrap(),
        anchor: object.anchor,
        kind,
    }
}

// covers: ADV-MON-008, ADV-FOG-006
#[test]
fn a_monsters_price_to_join_tells_its_count_in_a_world() {
    // The movement rules with pikemen at 20 gold, the monsters' price resource.
    let rules = movement_rules_with(
        true,
        16,
        |core: &mut ContentPack| core.creatures[0].info.cost = vec![(key("t:gold"), 20)],
        |_| {},
    );
    // Twelve pikemen of either disposition and treasure: the price tells the count.
    let plain = monsters(&rules, [12, 3], |_| {});
    let other = monsters(&rules, [12, 4], |monster| {
        monster.disposition = 4;
        monster.treasure = vec![(GOLD, 100)];
    });
    let resource = rules.1.params().monsters().unwrap().price_resource();
    let cost = (rules.0.creature(PIKEMAN).unwrap().cost.iter())
        .find(|&&(r, _)| r == resource)
        .unwrap()
        .1;
    let price = OfferKind::JoinForGold {
        price: vec![(resource, 12 * cost)],
    };
    let join = asked(&plain, 0, price);
    let shown = WorldShown {
        offer: Some(&join),
        ..SHOWN
    };
    let world = one_world(&rules, &[plain.clone(), other], &shown);
    assert_eq!(
        (world.monster_count(0), world.monster_count(1)),
        (Some(12), Some(3))
    );
    // Without it, its word's middle; a free join, a flight or a price without the resource tell
    // nothing.
    for kind in [
        None,
        Some(OfferKind::Join),
        Some(OfferKind::Pursue),
        Some(OfferKind::JoinForGold { price: vec![] }),
    ] {
        let offer = kind.map(|kind| asked(&plain, 0, kind));
        let shown = WorldShown {
            offer: offer.as_ref(),
            ..SHOWN
        };
        let world = world_of(&rules, &plain, RED, &shown);
        assert_eq!(world.monster_count(0), Some(15), "{offer:?}");
    }
    // Another object's question tells nothing of this one.
    let elsewhere = asked(&plain, 1, OfferKind::Pursue);
    let shown = WorldShown {
        offer: Some(&elsewhere),
        ..SHOWN
    };
    assert_eq!(
        world_of(&rules, &plain, RED, &shown).monster_count(0),
        Some(15)
    );
}

// covers: ADV-PIK-007, ADV-FOG-006
#[test]
fn a_guarded_artifacts_question_names_the_guards_a_world_keeps() {
    let rules = rewards::rules(false);
    let guarded = |army| {
        let mut state = pickups(&rules, &[]);
        change(&mut state, 5, |artifact| {
            artifact.guards = Some(Guards {
                army,
                question: true,
            });
        });
        state
    };
    // Seven pikemen first, then forty peasants; or the survivors of thirty pikemen, six of them:
    // one question, the first stack's creature and word.
    let plain = guarded(vec![stack(1, PIKEMAN, 7), stack(3, PEASANT, 40)]);
    let mut other = guarded(vec![stack(0, PIKEMAN, 30)]);
    other.set_army_left(5, vec![stack(2, PIKEMAN, 6)]);
    let fight = asked(&plain, 5, OfferKind::Fight);
    let named = |state: &AdventureState| state.question_guards(&rules.1, &fight).unwrap().creature;
    assert_eq!((named(&plain), named(&other)), (PIKEMAN, PIKEMAN));
    let shown = WorldShown {
        offer: Some(&fight),
        ..SHOWN
    };
    let world = one_world(&rules, &[plain.clone(), other], &shown);
    let words = rules.1.params().monsters().unwrap();
    let middle = words.count_middle(words.count_word(7));
    assert_eq!(world.guards_left(5), [stack(0, PIKEMAN, middle)]);
    assert!(world.object(5).unwrap().guards.as_ref().unwrap().question);
    // The world's artifact is the map's (rows 32, 45), its guards the question's stack alone.
    assert_eq!(at(&world, 5).holds, Holds::Artifact(rewards::RING.into()));
    assert_eq!(
        world.question_guards(&rules.1, &fight),
        Some(stack(0, PIKEMAN, middle))
    );
    // Without it, none; a pile's question names none.
    assert!(
        world_of(&rules, &plain, RED, &SHOWN)
            .guards_left(5)
            .is_empty()
    );
    let pile = asked(&plain, 0, OfferKind::Fight);
    let shown = WorldShown {
        offer: Some(&pile),
        ..SHOWN
    };
    assert!(
        world_of(&rules, &plain, RED, &shown)
            .object(0)
            .unwrap()
            .guards
            .is_none()
    );
}

// covers: ADV-DWL-004, ADV-FOG-006
#[test]
fn a_dwellings_guards_question_names_the_guards_a_world_keeps() {
    let rules = dwellings::rules();
    let built = dwellings_of(&rules);
    let full = built.dwelling_guards(0);
    let creature = full[0].creature;
    let total = full.iter().map(|s| s.count).sum::<u32>();
    let words = rules.1.params().monsters().unwrap();
    let word = words.count_word(total);
    let middle = words.count_middle(word);
    // Beaten to survivors of the same creature and word, in another slot.
    let mut beaten = built.clone();
    beaten.set_dwelling(0, &[0, 1], &[stack(2, creature, middle)]);
    let question = OfferKind::Guarded {
        creature,
        count_word: word,
    };
    let offer = asked(&built, 0, question);
    let shown = WorldShown {
        offer: Some(&offer),
        ..SHOWN
    };
    let world = one_world(&rules, &[built.clone(), beaten], &shown);
    assert_eq!(world.dwelling_guards(0), [stack(0, creature, middle)]);
    assert_eq!(world.dwelling_guards(2), built.dwelling_guards(2));
    // Without it, the week's as it begins.
    assert_eq!(
        world_of(&rules, &built, RED, &SHOWN).dwelling_guards(0),
        full
    );
}
