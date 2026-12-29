//! Tests of the allies' meeting (GAM-TEM-003; E10 T3b1, increment 1's design note §5): a step of
//! red's hero toward blue's on red's team opens the meeting as red's decision, followed by blue's
//! hero's parts, which red's observation shows while it is open (the user's call at T3b's start);
//! onto blue's hero only gifts, each told to blue too, every other command naming it refused
//! with `AllyHero`, nothing changed; the listing holds the gifts alone; the Scholar's lessons told
//! to each hero's owner. E10 T3b2: each ally's hero's army exact (GAM-TEM-004; since E12 T32 in its
//! quick view, ADV-INF-007, `glance.rs`), and what a visit teaches the visitor's team (ADV-VIS-006).
//! E12 T41 (`ADV-QUIRK-90`): the original computer's meeting takes from the ally's hero as from its
//! own, a human's never.

use h3_heroes::{
    ArtifactInstance, ArtifactMove, ArtifactPlace, MoveError, Position, move_changes, wearing,
};

use super::decisions::{CLOSE, after_steps, move_hero};
use super::exchanges::scholar_rules;
use super::glance::{glanced, quick};
use super::manage::{
    BLUE, BLUE_HERO, RED, RED_HERO, SECOND, army, art, artifact_move, imp, manage_error,
    manage_rules, manage_rules_edited, manage_rules_with, manage_setup, refused, run, run_glanced,
    slot,
};
use super::system::system;
use super::*;

const RED_ACTOR: Actor = Actor::Player(RED);

/// [`manage_setup`] with its second hero blue's (on red's team when `allied`): red's hero at
/// (0, 0) with 9 imps in slot 1, blue's hero 2 beside it at (1, 0) with 3 imps in slot 0 and
/// Basic Tactics, both wearing the ring and carrying the band and the charm.
pub(super) fn setup_of(rules: &GameRuleset, allied: bool) -> GameSetup {
    let mut setup = manage_setup(rules);
    setup.heroes[2].owner = BLUE;
    let tactics = rules.core().skill_by_key("t:tactics").unwrap();
    setup.heroes[2].details.skills = Some(vec![(tactics, 1)]);
    if allied {
        setup.players[1].team = 0;
    }
    setup
}

fn game(rules: &GameRuleset) -> GameState {
    // E10 decision 27: the allied pair's game would end at its first check.
    GameState::new(rules, &setup_of(rules, true), 1)
        .unwrap()
        .endless_if_one_team()
}

/// Red's hero's step onto blue's hero's tile: its events but the steps.
pub(super) fn meet(game: &mut GameState, rules: &GameRuleset) -> Vec<GameEvent> {
    after_steps(run(game, rules, RED_ACTOR, move_hero(0, &[Pos::new(1, 0, 0)])).unwrap())
}

/// What `player` sees of hero `hero`.
fn info(game: &GameState, rules: &GameRuleset, player: PlayerId, hero: HeroId) -> HeroInfo {
    observe(game, rules, Viewer::Player(player))
        .heroes
        .into_iter()
        .find(|info| info.id == hero)
        .unwrap()
}

// covers: GAM-TEM-003, GAM-MET-001, GAM-DEC-003
#[test]
fn a_step_toward_an_ally_s_hero_opens_the_visitor_s_meeting_with_that_hero_shown() {
    let rules = manage_rules();
    let mut game = game(&rules);
    let heroes = [RED_HERO, SECOND];
    let events = meet(&mut game, &rules);
    world::holds(&game, &rules);
    // The meeting red's, then blue's hero as red sees it, part by part.
    let on = game.adventure().hero(SECOND).unwrap();
    let parts: Vec<GameEvent> = MeetingPart::of(&on.army, game.hero(SECOND).unwrap())
        .map(|part| GameEvent::MeetingPartSeen {
            player: RED,
            hero: SECOND,
            part,
        })
        .collect();
    let opened = GameEvent::MeetingOpened {
        player: RED,
        heroes,
    };
    assert_eq!(events[0], opened);
    assert_eq!(events[1..], parts[..]);
    // The head, the stack, the skill, the ring worn, the band and the charm carried.
    assert_eq!(parts.len(), 6);
    assert!(matches!(
        parts[0],
        GameEvent::MeetingPartSeen {
            part: MeetingPart::Head { positions, .. },
            ..
        } if usize::from(positions) == game.hero(SECOND).unwrap().worn.len()
    ));
    assert_eq!(
        parts[1],
        GameEvent::MeetingPartSeen {
            player: RED,
            hero: SECOND,
            part: MeetingPart::Stack(imp(0, 3)),
        }
    );
    for event in &events {
        assert_eq!(project(event, Viewer::Player(RED)), Some(*event));
        assert_eq!(project(event, Viewer::Player(BLUE)), None);
    }
    assert_eq!(game.meeting(RED), Some(heroes));
    assert_eq!(game.meeting_ally_of(RED), Some(SECOND));
    assert_eq!(
        (game.meeting(BLUE), game.meeting_ally_of(BLUE)),
        (None, None)
    );
    // While it is open red sees blue's hero's details and army, and since E24 M6 T4b3a its facts
    // as blue has them; blue its own as before.
    let seen = info(&game, &rules, RED, SECOND);
    assert_eq!(seen.details.as_deref(), game.hero(SECOND));
    let army = |seen: &HeroInfo| seen.quick.as_ref().and_then(|quick| quick.army.clone());
    assert_eq!(army(&seen), Some(vec![imp(0, 3)]));
    let own = info(&game, &rules, BLUE, SECOND);
    assert_eq!(
        (own.details.as_deref(), own.quick.as_ref()),
        (game.hero(SECOND), None)
    );
    assert!(own.facts.is_some());
    assert_eq!(seen.facts, own.facts);
    assert_eq!(seen.facts, hero_facts_of(&game, &rules, SECOND));
    assert_eq!(
        own_facts(&game, &rules, BLUE)
            .into_iter()
            .find(|&(hero, _)| hero == SECOND)
            .map(|(_, facts)| facts),
        own.facts
    );
    assert_eq!(
        observe(&game, &rules, Viewer::Player(RED)).decision,
        Some(DecisionView::Meeting { heroes })
    );
    // Closed, red's view of its details and facts ends; its army stays, an ally's (GAM-TEM-004).
    run(&mut game, &rules, RED_ACTOR, CLOSE).unwrap();
    let seen = info(&game, &rules, RED, SECOND);
    assert_eq!(
        (
            seen.details,
            seen.quick.and_then(|quick| quick.army),
            seen.facts
        ),
        (None, Some(vec![imp(0, 3)]), None)
    );
    // A hero not on the map has none.
    assert_eq!(hero_facts_of(&game, &rules, HeroId::new(99)), None);
    // An own hero's meeting tells no part (`exchanges.rs`); another team's is a battle.
    let mut apart = GameState::new(&rules, &setup_of(&rules, false), 1).unwrap();
    let events = meet(&mut apart, &rules);
    assert!(apart.meeting(RED).is_none());
    assert!(
        events
            .iter()
            .all(|e| !matches!(e, GameEvent::MeetingOpened { .. }))
    );
    assert!(apart.battle(RED).is_some());
}

// covers: GAM-HER-005, GAM-TEM-003
#[test]
fn the_alliance_of_any_of_a_hero_s_owner_s_heroes_shows_with_its_facts_alone() {
    // E24 M6 T9 (`MCL-STUB-144`): the Angelic Alliance (artifact 129) worn by blue's first hero,
    // not the one red's hero meets. Blue's heroes' facts hold the flag, the met one's as red sees
    // it too, since its stacks' morale is summed with it; red's own do not, and what red sees of
    // the wearer itself tells nothing.
    let rules = manage_rules_edited(&[], |pack| {
        while pack.artifacts.len() < usize::from(crate::facts::ANGELIC_ALLIANCE.raw()) {
            let at = pack.artifacts.len();
            let key = std::format!("t:a{at}");
            pack.artifacts.push(artifact(&key, "t:ring_slot"));
        }
        pack.artifacts.push(artifact("t:alliance", "t:ring_slot"));
    });
    let alliance = art(&rules, "t:alliance");
    assert_eq!(alliance.artifact, crate::facts::ANGELIC_ALLIANCE);
    for worn in [false, true] {
        let mut setup = setup_of(&rules, true);
        if worn {
            setup.heroes[1].details.artifacts = Some(HeroArtifactsSetup {
                worn: wearing(rules.core(), &[alliance]),
                backpack: Vec::new(),
            });
        }
        let mut game = GameState::new(&rules, &setup, 1)
            .unwrap()
            .endless_if_one_team();
        let flag = |game: &GameState, player, hero| {
            info(game, &rules, player, hero).facts.map(|f| f.alliance)
        };
        assert_eq!(flag(&game, RED, RED_HERO), Some(false));
        assert_eq!(flag(&game, RED, SECOND), None);
        for hero in [BLUE_HERO, SECOND] {
            assert_eq!(flag(&game, BLUE, hero), Some(worn));
        }
        meet(&mut game, &rules);
        assert_eq!(flag(&game, RED, SECOND), Some(worn));
        assert_eq!(flag(&game, RED, RED_HERO), Some(false));
        assert_eq!(flag(&game, RED, BLUE_HERO), None);
        run(&mut game, &rules, RED_ACTOR, CLOSE).unwrap();
        assert_eq!(flag(&game, RED, SECOND), None);
    }
}

// covers: GAM-TEM-003, GAM-MAN-001, ADV-ARM-002
#[test]
fn onto_an_ally_s_hero_in_a_meeting_only_gifts_pass_each_told_to_its_owner() {
    let rules = manage_rules();
    let mut game = game(&rules);
    meet(&mut game, &rules);
    let told = |player, at, stack| GameEvent::StackChanged { player, at, stack };
    // Four of red's imps split into blue's empty slot 1: told to red, then blue's slot to blue;
    // at the command's end each hero's changed quick view to its owner's ally (ADV-INF-007,
    // GAM-TEM-004: red's hero's to blue, then blue's hero's to red again, by hero id).
    let split = ArmyCommand::Split {
        from: slot(RED_HERO, 1),
        to: slot(SECOND, 1),
        count: 4,
    };
    let events = run_glanced(
        &mut game,
        &rules,
        RED_ACTOR,
        GameCommand::Manage(Manage::Army(split)),
    );
    let mut expected = vec![
        told(RED, slot(RED_HERO, 1), Some(imp(1, 5))),
        told(RED, slot(SECOND, 1), Some(imp(1, 4))),
        told(BLUE, slot(SECOND, 1), Some(imp(1, 4))),
    ];
    expected.extend(glanced(
        BLUE,
        RED_HERO,
        &quick(&game, &rules, BLUE, RED_HERO),
    ));
    expected.extend(glanced(RED, SECOND, &quick(&game, &rules, RED, SECOND)));
    assert_eq!(events.unwrap(), expected);
    assert_eq!(
        quick(&game, &rules, RED, SECOND).army,
        Some(vec![imp(0, 3), imp(1, 4)])
    );
    // Its facts follow the gift (E24 M6 T4b3a): the new stack's, as blue has them.
    let facts = info(&game, &rules, RED, SECOND).facts.unwrap();
    assert_eq!(
        facts.stacks.iter().map(|s| s.slot).collect::<Vec<_>>(),
        [0, 1]
    );
    assert_eq!(Some(facts), info(&game, &rules, BLUE, SECOND).facts);
    // The band from red's backpack onto blue's hero's free ring position, the charm into its
    // backpack: red's removal told to red, blue's hero's placement to blue and red.
    let ring = art(&rules, "t:ring");
    let worn = game.hero(SECOND).unwrap().worn.clone();
    let ring_at = worn.iter().position(|a| *a == Some(ring)).unwrap();
    let band_type = rules.core().artifact_by_key("t:band").unwrap();
    let free = (0..worn.len())
        .find(|&at| takes(&worn, rules.core(), band_type, Position(at)))
        .unwrap();
    let band = artifact_move(
        (RED_HERO, ArtifactPlace::Backpack(0)),
        (SECOND, ArtifactPlace::Worn(Position(free))),
    );
    let events = run(&mut game, &rules, RED_ACTOR, band).unwrap();
    let changed = |player, hero, change| GameEvent::HeroChanged {
        player,
        hero,
        change,
    };
    let placed = HeroChange::PlaceArtifact {
        artifact: art(&rules, "t:band"),
        at: ArtifactPlace::Worn(Position(free)),
    };
    assert_eq!(
        events,
        [
            changed(
                RED,
                RED_HERO,
                HeroChange::RemoveArtifact(ArtifactPlace::Backpack(0))
            ),
            changed(BLUE, SECOND, placed),
            changed(RED, SECOND, placed),
        ]
    );
    let charm = artifact_move(
        (RED_HERO, ArtifactPlace::Backpack(0)),
        (SECOND, ArtifactPlace::Backpack(0)),
    );
    run(&mut game, &rules, RED_ACTOR, charm).unwrap();
    let details = game.hero(SECOND).unwrap();
    assert_eq!(details.worn[free], Some(art(&rules, "t:band")));
    assert_eq!(details.backpack[0], art(&rules, "t:charm"));
    assert_eq!(
        info(&game, &rules, RED, SECOND).details.as_deref(),
        Some(details)
    );
    // Nothing is taken and none of its settings changes: each refused, nothing changed or told.
    let ally = GameCommandError::AllyHero(SECOND);
    let manage = |m| GameCommand::Manage(m);
    for command in [
        // A stack taken, a split onto an occupied slot, a stack dismissed (a move onto one: the
        // test below).
        manage(Manage::Army(ArmyCommand::Move {
            from: slot(SECOND, 0),
            to: slot(RED_HERO, 2),
        })),
        manage(Manage::Army(ArmyCommand::Split {
            from: slot(RED_HERO, 1),
            to: slot(SECOND, 0),
            count: 1,
        })),
        manage(Manage::Army(ArmyCommand::Dismiss {
            at: slot(SECOND, 0),
        })),
        // An artifact taken, one onto an occupied position.
        artifact_move(
            (SECOND, ArtifactPlace::Worn(Position(ring_at))),
            (RED_HERO, ArtifactPlace::Backpack(0)),
        ),
        artifact_move(
            (RED_HERO, ArtifactPlace::Worn(Position(ring_at))),
            (SECOND, ArtifactPlace::Worn(Position(ring_at))),
        ),
        // Its settings.
        manage(Manage::Formation {
            hero: SECOND,
            formation: Formation::Tight,
        }),
        manage(Manage::Tactics {
            hero: SECOND,
            on: false,
        }),
        manage(Manage::Assemble {
            hero: SECOND,
            at: Position(ring_at),
        }),
        manage(Manage::Disassemble {
            hero: SECOND,
            at: Position(ring_at),
        }),
        // Its dismissal (an own hero's is the meeting's `DecisionOpen`, below).
        manage(Manage::Dismiss { hero: SECOND }),
    ] {
        assert_eq!(refused(&mut game, &rules, RED_ACTOR, command), ally);
    }
    assert_eq!(
        ally.to_string(),
        "hero 2 is an ally's: only gifts into its empty places, none of its settings"
    );
    assert_eq!(
        refused(
            &mut game,
            &rules,
            RED_ACTOR,
            manage(Manage::Dismiss { hero: RED_HERO })
        ),
        GameCommandError::DecisionOpen
    );
}

// covers: GAM-TEM-003, ADV-GAR-003, ADV-ARM-002
#[test]
fn a_move_onto_an_ally_s_stack_of_its_creature_merges_another_is_refused() {
    // E24 M6 T4b3b: the original's `swap_army_move` 0x5B0DA0 merges before its owner test. Red's
    // hero holds two gogs in slot 0 besides its nine imps in slot 1; blue's hero three imps in
    // slot 0.
    let rules = manage_rules();
    let mut setup = setup_of(&rules, true);
    let gog = ArmyStack {
        slot: 0,
        creature: CreatureTypeId::from_raw(1),
        count: 2,
    };
    setup.heroes[0].army = HeroArmy::Custom(vec![gog, imp(1, 9)]);
    let mut game = GameState::new(&rules, &setup, 1)
        .unwrap()
        .endless_if_one_team();
    meet(&mut game, &rules);
    let onto = |from| ArmyCommand::Move {
        from: slot(RED_HERO, from),
        to: slot(SECOND, 0),
    };
    // Listed: the merge of the imps, not the gogs' swap.
    let listed = legal_management(&game, &rules, RED_ACTOR, RED_HERO);
    assert!(listed.contains(&Manage::Army(onto(1))));
    assert!(!listed.contains(&Manage::Army(onto(0))));
    // The gogs onto blue's imps: a swap, refused.
    assert_eq!(
        refused(&mut game, &rules, RED_ACTOR, army(onto(0))),
        GameCommandError::AllyHero(SECOND)
    );
    // From a map garrison, whose exchange is not open (E12 T44): onto blue's stack the same, no
    // creature told; into an empty slot the meeting's `DecisionOpen`.
    let from_garrison = |to| {
        army(ArmyCommand::Move {
            from: ArmySlot {
                army: ArmyRef::MapGarrison,
                slot: 0,
            },
            to: slot(SECOND, to),
        })
    };
    assert_eq!(
        refused(&mut game, &rules, RED_ACTOR, from_garrison(0)),
        GameCommandError::AllyHero(SECOND)
    );
    assert_eq!(
        refused(&mut game, &rules, RED_ACTOR, from_garrison(1)),
        GameCommandError::DecisionOpen
    );
    // The imps onto blue's imps: merged, red's slot emptied, each told to its owner.
    let told = |player, at, stack| GameEvent::StackChanged { player, at, stack };
    let events = run(&mut game, &rules, RED_ACTOR, army(onto(1))).unwrap();
    assert!(events.contains(&told(RED, slot(RED_HERO, 1), None)));
    assert!(events.contains(&told(BLUE, slot(SECOND, 0), Some(imp(0, 12)))));
    assert_eq!(game.adventure().hero(SECOND).unwrap().army, [imp(0, 12)]);
    assert_eq!(game.adventure().hero(RED_HERO).unwrap().army, [gog]);
    // Red's last stack never merges away (ADV-ARM-002).
    let last = ArmyCommand::Move {
        from: slot(RED_HERO, 0),
        to: slot(SECOND, 1),
    };
    assert_eq!(
        refused(&mut game, &rules, RED_ACTOR, army(last)),
        GameCommandError::Manage(ManageError::Army(ArmyCommandError::LastStack))
    );
}

// covers: GAM-TEM-003, GAM-MAN-002
#[test]
fn a_meeting_with_an_ally_s_hero_lists_the_gifts_alone() {
    let rules = manage_rules();
    let mut game = game(&rules);
    meet(&mut game, &rules);
    // Blue's hero's own management is none of red's.
    assert!(legal_management(&game, &rules, RED_ACTOR, SECOND).is_empty());
    let listed = legal_management(&game, &rules, RED_ACTOR, RED_HERO);
    let details = game.hero(SECOND).unwrap();
    let mut gifts = 0;
    for command in &listed {
        match *command {
            Manage::Army(ArmyCommand::Move { to, .. } | ArmyCommand::Split { to, .. })
                if to.army == ArmyRef::Hero(SECOND) =>
            {
                assert!(
                    game.adventure()
                        .hero(SECOND)
                        .unwrap()
                        .army
                        .iter()
                        .all(|s| s.slot != to.slot)
                );
                gifts += 1;
            }
            Manage::Artifact {
                to: (SECOND, place),
                ..
            } => {
                if let ArtifactPlace::Worn(Position(at)) = place {
                    assert_eq!(details.worn[at], None, "{command:?}");
                }
                gifts += 1;
            }
            _ => {}
        }
    }
    assert!(gifts > 0);
    // Each listed command passes.
    for command in listed {
        let mut tried = game.clone();
        run(&mut tried, &rules, RED_ACTOR, GameCommand::Manage(command)).unwrap();
    }
}

// covers: GAM-TEM-003, HER-SPL-007
#[test]
fn scholar_teaches_an_ally_s_hero_as_one_s_own_each_lesson_told_to_its_owner_and_the_visitor_s() {
    let rules = scholar_rules();
    let core = rules.core();
    let id = |k: &str| core.skill_by_key(k).unwrap();
    let spell = |k: &str| core.spell_by_key(k).unwrap();
    let book: ArtifactInstance = core.artifact_by_key("t:book").unwrap().into();
    let mut setup = setup();
    setup.players[1].team = 0;
    setup.heroes[0].details = HeroDetailsSetup {
        skills: Some(vec![(id("t:scholar"), 2), (id("t:sense"), 1)]),
        spells: Some(vec![spell("t:gust")]),
        artifacts: Some(HeroArtifactsSetup {
            worn: wearing(core, &[book]),
            backpack: vec![],
        }),
        ..HeroDetailsSetup::default()
    };
    setup.heroes.push(GameHeroSetup {
        owner: BLUE,
        pos: Pos::new(1, 0, 0),
        details: HeroDetailsSetup {
            spells: Some(vec![spell("t:gate")]),
            ..setup.heroes[0].details.clone()
        },
        ..setup.heroes[0].clone()
    });
    setup.heroes[2].details.skills = Some(vec![]);
    let mut game = GameState::new(&rules, &setup, 1)
        .unwrap()
        .endless_if_one_team();
    let learned = |player, hero, k| GameEvent::HeroChanged {
        player,
        hero,
        change: HeroChange::LearnSpell(spell(k)),
    };
    let events = meet(&mut game, &rules);
    assert_eq!(
        events[..4],
        [
            learned(RED, RED_HERO, "t:gate"),
            learned(BLUE, SECOND, "t:gust"),
            GameEvent::MeetingTaught {
                player: RED,
                hero: SECOND,
                spell: spell("t:gust"),
            },
            GameEvent::MeetingOpened {
                player: RED,
                heroes: [RED_HERO, SECOND]
            }
        ]
    );
    assert_eq!(
        game.hero(SECOND).unwrap().spells,
        [spell("t:gate"), spell("t:gust")]
    );
    // Red hears both, of blue's hero the lesson alone; blue its own hero's.
    let told = |player| {
        let seen = events[..4].iter();
        let seen = seen.filter_map(|event| project(event, Viewer::Player(player)));
        seen.collect::<Vec<_>>()
    };
    assert_eq!(told(RED), [&events[..1], &events[2..4]].concat());
    assert_eq!(told(BLUE), events[1..2]);
}

/// The heroes' armies by slot `viewer` sees by id (its allies', in their quick views), but its own.
fn armies(game: &GameState, rules: &GameRuleset, viewer: PlayerId) -> Vec<(HeroId, ArmyStack)> {
    let seen = observe(game, rules, Viewer::Player(viewer)).heroes;
    let shown = seen
        .into_iter()
        .filter_map(|info| Some((info.id, info.quick?.army?)));
    shown
        .flat_map(|(id, army)| army.into_iter().map(move |stack| (id, stack)))
        .collect()
}

// covers: GAM-TEM-004, ADV-FOG-006, ADV-INF-007
#[test]
fn a_player_sees_the_teams_and_each_ally_s_hero_s_army_exact_never_an_enemy_s() {
    let rules = manage_rules();
    let game = game(&rules);
    let apart = GameState::new(&rules, &setup_of(&rules, false), 1).unwrap();
    // The teams, public: red's and blue's one; apart each its own, its index.
    let teams = |game: &GameState, viewer| -> Vec<u8> {
        let seen = observe(game, &rules, Viewer::Player(viewer));
        seen.players.iter().map(|player| player.team).collect()
    };
    assert_eq!(
        (teams(&game, RED), teams(&game, BLUE)),
        (vec![0, 0], vec![0, 0])
    );
    assert_eq!(teams(&apart, BLUE), [0, 1]);
    world::holds(&game, &rules);
    world::holds(&apart, &rules);
    // Each sees the ally's heroes' armies exact in their quick views at the top level, never
    // their details; its own as before, without a quick view.
    for (viewer, hero) in [(RED, SECOND), (RED, BLUE_HERO), (BLUE, RED_HERO)] {
        let seen = info(&game, &rules, viewer, hero);
        let on = game.adventure().hero(hero).unwrap();
        let quick = seen.quick.unwrap();
        assert_eq!(
            (quick.level, quick.army.as_ref()),
            (QUICK_TOP, Some(&on.army))
        );
        assert_eq!(seen.details, None);
    }
    assert_eq!(info(&game, &rules, RED, RED_HERO).quick, None);
    assert_eq!(info(&game, &rules, BLUE, SECOND).quick, None);
    // Another team's hero, seen beside red's: its quick view at level 1, nothing of its army by
    // slot.
    let enemy = info(&apart, &rules, RED, SECOND).quick.unwrap();
    assert_eq!((enemy.level, enemy.army, enemy.facts), (1, None, None));
    assert_eq!(armies(&apart, &rules, RED), []);
    // A reveal from nothing explored shows them as the observation does (none the viewer's own).
    let grid = game.adventure().explored(RED).unwrap();
    let since = BitGrid::new(grid.width(), grid.height(), grid.levels());
    let mut observed = observe(&game, &rules, Viewer::Player(RED)).heroes;
    observed.retain(|info| info.id != RED_HERO);
    assert_eq!(
        reveal(&game, &rules, Viewer::Player(RED), &since).heroes,
        observed
    );
    assert!(
        observed
            .iter()
            .all(|info| info.quick.as_ref().is_some_and(|q| q.army.is_some()))
    );
    let shown = reveal(&apart, &rules, Viewer::Player(RED), &since).heroes;
    let armies = |info: &HeroInfo| info.quick.as_ref().map(|quick| quick.army.is_none());
    assert!(!shown.is_empty() && shown.iter().all(|info| armies(info) == Some(true)));
}

// covers: GAM-TEM-004, ADV-INF-007
#[test]
fn a_command_that_changes_a_hero_s_army_tells_its_owner_s_ally_its_quick_view_alone() {
    let rules = manage_rules();
    let mut game = game(&rules);
    // Red splits two of its 9 imps into its slot 2: its own events, then its hero's quick view to
    // blue, its army by slot with it.
    let split = ArmyCommand::Split {
        from: slot(RED_HERO, 1),
        to: slot(RED_HERO, 2),
        count: 2,
    };
    let events = run_glanced(&mut game, &rules, RED_ACTOR, army(split)).unwrap();
    let view = quick(&game, &rules, BLUE, RED_HERO);
    assert_eq!(view.army, Some(vec![imp(1, 7), imp(2, 2)]));
    let told = glanced(BLUE, RED_HERO, &view);
    assert_eq!(events[2..], told);
    let slots: Vec<Option<u8>> = (told.iter())
        .filter_map(|event| match *event {
            GameEvent::HeroStackGlanced { slot, .. } => Some(slot),
            _ => None,
        })
        .collect();
    assert_eq!(slots, [Some(1), Some(2)]);
    for event in &told {
        assert_eq!(project(event, Viewer::Player(BLUE)), Some(*event));
        assert_eq!(project(event, Viewer::Player(RED)), None);
    }
    // Merged back, the view is told again with the one stack.
    let merge = ArmyCommand::Move {
        from: slot(RED_HERO, 2),
        to: slot(RED_HERO, 1),
    };
    let events = run_glanced(&mut game, &rules, RED_ACTOR, army(merge)).unwrap();
    let view = quick(&game, &rules, BLUE, RED_HERO);
    assert_eq!(view.army, Some(vec![imp(1, 9)]));
    assert_eq!(events[2..], glanced(BLUE, RED_HERO, &view));
    // Without teams the enemy beside it is told its view at level 1: the two stacks now, each with
    // its word, no slots.
    let mut apart = GameState::new(&rules, &setup_of(&rules, false), 1).unwrap();
    let before = quick(&apart, &rules, BLUE, RED_HERO);
    let events = run_glanced(&mut apart, &rules, RED_ACTOR, army(split)).unwrap();
    let after = quick(&apart, &rules, BLUE, RED_HERO);
    assert_eq!((before.level, after.level, &after.army), (1, 1, &None));
    assert_eq!((before.stacks.len(), after.stacks.len()), (1, 2));
    assert_eq!(events[2..], glanced(BLUE, RED_HERO, &after));
}

// covers: ADV-VIS-006
#[test]
fn what_a_visit_teaches_its_team_is_told_to_the_visitor_s_ally_and_shown_to_it() {
    use h3_adventure::{
        AdventureEvent, AdventureEventKind, Holds, Known, KnownObject, KnownPart, Viewers,
    };

    use super::decisions::{ACCEPT, play};
    use super::rewards::{AT, reward_at};

    let rules = rules();
    let tomb = rules.adventure().object_type_by_key("t:tomb").unwrap();
    let run_game = |allied: bool| {
        let mut setup = setup();
        setup.map.objects = vec![reward_at(&rules, "t:tomb", Holds::Nothing)];
        if allied {
            setup.players[1].team = 0;
        }
        let mut state = GameState::new(&rules, &setup, 7)
            .unwrap()
            .endless_if_one_team();
        play(&mut state, &rules, RED, move_hero(0, &[AT])).unwrap();
        let events = play(&mut state, &rules, RED, ACCEPT).unwrap();
        let known: Vec<GameEvent> = events
            .into_iter()
            .filter(|e| {
                matches!(
                    e,
                    GameEvent::Adventure(AdventureEvent {
                        kind: AdventureEventKind::ObjectKnown { .. },
                        ..
                    })
                )
            })
            .collect();
        (state, known)
    };
    // The Tomb searched: blue, red's ally, is told it emptied, and its observation shows it.
    let (state, known) = run_game(true);
    let told = GameEvent::Adventure(AdventureEvent {
        kind: AdventureEventKind::ObjectKnown {
            object_type: tomb,
            anchor: AT,
            part: KnownPart::Emptied(true),
        },
        seen_by: Viewers::NONE.with(BLUE),
    });
    // The visitor's own the same, after its command (E24 L5).
    let mut own = told;
    if let GameEvent::Adventure(event) = &mut own {
        event.seen_by = Viewers::NONE.with(RED);
    }
    assert_eq!(known, [told, own]);
    assert_eq!(project(&told, Viewer::Player(BLUE)), Some(told));
    assert_eq!(project(&told, Viewer::Player(RED)), None);
    let entry = KnownObject {
        object_type: tomb,
        anchor: AT,
        known: Known::Emptied(true),
    };
    for player in [RED, BLUE] {
        let seen = observe(&state, &rules, Viewer::Player(player));
        assert_eq!(seen.adventure.known, std::slice::from_ref(&entry));
    }
    // Blue apart: nothing told it, nothing known; the visitor its own.
    let (state, known) = run_game(false);
    assert_eq!(known, [own]);
    assert_eq!(
        observe(&state, &rules, Viewer::Player(BLUE))
            .adventure
            .known,
        []
    );
}

/// The flag of `ADV-QUIRK-90`.
const TAKES: &str = "quirk.adventure.computer_takes_from_allies";

/// Red's meeting with blue's hero, an ally's, red's seat and blue's each a human's or a computer's
/// (`human`): red's hero with nine imps in slot 1, blue's with three imps in slot 0 and two gogs in
/// slot 1, both wearing the ring and carrying the band and the charm.
fn met_by(rules: &GameRuleset, human: [bool; 2]) -> GameState {
    let mut setup = setup_of(rules, true);
    for (player, human) in setup.players.iter_mut().zip(human) {
        player.human = human;
    }
    setup.heroes[2].army = HeroArmy::Custom(vec![imp(0, 3), gogs(1, 2)]);
    let mut game = GameState::new(rules, &setup, 1)
        .unwrap()
        .endless_if_one_team();
    meet(&mut game, rules);
    assert_eq!(game.meeting_ally_of(RED), Some(SECOND));
    game
}

const fn gogs(slot: u8, count: u32) -> ArmyStack {
    ArmyStack {
        slot,
        creature: CreatureTypeId::from_raw(1),
        count,
    }
}

/// Every management command naming red's hero or blue's of [`met_by`] in the core's terms but the
/// splits: each army's moves and dismissals, each hero's artifacts' moves (a place past its
/// backpack's end too) and settings.
pub(super) fn every_command(game: &GameState) -> Vec<Manage> {
    let heroes = [RED_HERO, SECOND];
    let slots = || {
        heroes
            .into_iter()
            .flat_map(|hero| (0..7).map(move |at| slot(hero, at)))
    };
    let places = || {
        heroes.into_iter().flat_map(|hero| {
            let details = game.hero(hero).unwrap();
            let worn = (0..details.worn.len()).map(|at| ArtifactPlace::Worn(Position(at)));
            let carried = (0..=details.backpack.len()).map(ArtifactPlace::Backpack);
            worn.chain(carried)
                .map(move |place| (hero, place))
                .collect::<Vec<_>>()
        })
    };
    let moves = slots().flat_map(|from| slots().map(move |to| ArmyCommand::Move { from, to }));
    let dismissals = slots().map(|at| ArmyCommand::Dismiss { at });
    let artifacts = places().flat_map(|from| places().map(move |to| Manage::Artifact { from, to }));
    let settings = heroes.into_iter().flat_map(|hero| {
        let positions = (0..game.hero(hero).unwrap().worn.len()).map(Position);
        let combined = positions.flat_map(move |at| {
            [
                Manage::Assemble { hero, at },
                Manage::Disassemble { hero, at },
            ]
        });
        [Formation::Loose, Formation::Tight]
            .map(|formation| Manage::Formation { hero, formation })
            .into_iter()
            .chain([true, false].map(|on| Manage::Tactics { hero, on }))
            .chain(combined)
            .chain([Manage::Dismiss { hero }])
            // E12 T46: of a hero with no upgrade specialty (`tests::specialty` has one's).
            .chain((0..7).map(move |slot| Manage::Upgrade {
                hero,
                slot,
                target: CreatureTypeId::from_raw(1),
            }))
    });
    // HER-ART-009: from blue's onto red's (a gift the other way is never listed: `held.rs`).
    let held = (0..game.hero(SECOND).unwrap().worn.len()).map(|at| Manage::Held {
        from: (SECOND, ArtifactPlace::Worn(Position(at))),
        steps: vec![HeldStep::Drop {
            hero: RED_HERO,
            at: ArtifactPlace::Backpack(0),
        }],
    });
    moves
        .chain(dismissals)
        .map(Manage::Army)
        .chain(artifacts)
        .chain(held)
        .chain(settings)
        .collect()
}

/// Whether `command` touches blue's hero otherwise than as a gift: takes from it, puts something
/// onto an occupied place of it but a merge, or changes its settings.
fn no_gift(game: &GameState, command: &Manage) -> bool {
    let stack = |at: ArmySlot| {
        let ArmyRef::Hero(hero) = at.army else {
            return None;
        };
        let army = &game.adventure().hero(hero).unwrap().army;
        army.iter().find(|s| s.slot == at.slot).copied()
    };
    let blue = |at: ArmySlot| at.army == ArmyRef::Hero(SECOND);
    match *command {
        Manage::Army(ArmyCommand::Move { from, to }) => {
            let merges = || stack(from).map(|s| s.creature) == stack(to).map(|s| s.creature);
            blue(from) || blue(to) && stack(to).is_some() && !merges()
        }
        Manage::Army(ArmyCommand::Split { from, to, .. }) => {
            blue(from) || blue(to) && stack(to).is_some()
        }
        Manage::Army(ArmyCommand::Dismiss { at }) => blue(at),
        Manage::Artifact { from, to } => {
            let worn = &game.hero(SECOND).unwrap().worn;
            let taken = matches!(to.1, ArtifactPlace::Worn(Position(at)) if worn[at].is_some());
            from.0 == SECOND || to.0 == SECOND && taken
        }
        Manage::Formation { hero, .. }
        | Manage::Tactics { hero, .. }
        | Manage::Assemble { hero, .. }
        | Manage::Disassemble { hero, .. }
        | Manage::Dismiss { hero }
        | Manage::Upgrade { hero, .. } => hero == SECOND,
        Manage::Held { from, .. } => from.0 == SECOND,
        // A trade's (`trades.rs`).
        Manage::Pass => false,
    }
}

/// Whether `command` is one the original's exchange does not make of an ally's hero: its settings
/// and its dismissals.
fn never(command: &Manage) -> bool {
    match *command {
        Manage::Army(ArmyCommand::Dismiss { at }) => at.army == ArmyRef::Hero(SECOND),
        Manage::Army(_) | Manage::Artifact { .. } => false,
        Manage::Formation { hero, .. }
        | Manage::Tactics { hero, .. }
        | Manage::Assemble { hero, .. }
        | Manage::Disassemble { hero, .. }
        | Manage::Dismiss { hero }
        | Manage::Upgrade { hero, .. } => hero == SECOND,
        Manage::Held { from, .. } => from.0 == SECOND,
        // A trade's (`trades.rs`).
        Manage::Pass => false,
    }
}

// covers: GAM-TEM-003, ADV-GAR-003, GAM-MAN-001, GAM-MAN-002, ADV-ARM-002
#[test]
fn adv_quirk_90_a_computer_s_meeting_takes_from_an_ally_s_hero_a_human_s_gives_alone() {
    // E12 T41, four ways: the flag on (`faithful`) and off (`strict-fixed`), red's seat a
    // computer's and a human's; and blue's, the ally's, either, which changes nothing. Every
    // command of the two heroes: refused with `AllyHero` when it is
    // no gift, but for the computer with the flag on only the settings and the dismissals of blue's
    // hero; and each taken is listed for its hero, each refused one is not.
    let ally = GameCommandError::AllyHero(SECOND);
    let seats = [[false, false], [false, true], [true, false], [true, true]];
    for (flag, human) in [true, false]
        .into_iter()
        .flat_map(|flag| seats.map(|human| (flag, human)))
    {
        let rules = manage_rules_with(if flag { &[TAKES] } else { &[] });
        let game = met_by(&rules, human);
        let takes = flag && !human[0];
        let listed: Vec<Manage> = [RED_HERO, SECOND]
            .into_iter()
            .flat_map(|hero| legal_management(&game, &rules, RED_ACTOR, hero))
            .collect();
        assert_eq!(
            legal_management(&game, &rules, RED_ACTOR, SECOND).is_empty(),
            !takes
        );
        // Blue, whose turn it is not, has none.
        assert!(legal_management(&game, &rules, Actor::Player(BLUE), SECOND).is_empty());
        let mut taken = 0;
        for command in every_command(&game) {
            let mut tried = game.clone();
            let given = GameCommand::Manage(command.clone());
            let blocked = if takes {
                never(&command)
            } else {
                no_gift(&game, &command)
            };
            let told = std::format!("{flag} {human:?} {command:?}");
            if blocked {
                assert_eq!(
                    refused(&mut tried, &rules, RED_ACTOR, given),
                    ally,
                    "{told}"
                );
                assert!(!listed.contains(&command), "{told}");
                continue;
            }
            let mut events = Vec::new();
            let result = apply(&mut tried, &rules, RED_ACTOR, given, &mut events);
            assert_eq!(
                result.is_ok(),
                listed.contains(&command),
                "{told}: {result:?}"
            );
            if result.is_ok() {
                taken += usize::from(no_gift(&game, &command));
                world::holds(&tried, &rules);
            } else {
                assert_ne!(result, Err(ally), "{told}");
                assert_eq!(tried, game);
            }
        }
        assert_eq!(taken > 0, takes);
        // The splits: a part of blue's gogs onto red's empty slot, and of red's imps onto blue's.
        for (from, to, most) in [
            (slot(SECOND, 1), slot(RED_HERO, 2), 1),
            (slot(RED_HERO, 1), slot(SECOND, 0), 11),
            (slot(SECOND, 0), slot(SECOND, 4), 2),
        ] {
            let range = split_range(&game, &rules, RED_ACTOR, (from, to));
            assert_eq!(range, takes.then_some(1..=most), "{from:?} {to:?}");
            let split = army(ArmyCommand::Split { from, to, count: 1 });
            let mut tried = game.clone();
            if takes {
                run(&mut tried, &rules, RED_ACTOR, split).unwrap();
            } else {
                assert_eq!(refused(&mut tried, &rules, RED_ACTOR, split), ally);
            }
        }
    }
}

// covers: GAM-TEM-003, ADV-ARM-002, GAM-MAN-001
#[test]
fn what_a_computer_takes_from_an_ally_s_hero_is_told_to_its_owner_as_its_own() {
    let rules = manage_rules_with(&[TAKES]);
    let mut game = met_by(&rules, [false, true]);
    let told = |player, at, stack| GameEvent::StackChanged { player, at, stack };
    // Blue's gogs swapped with red's imps: each slot told to red, blue's to blue too.
    let swap = ArmyCommand::Move {
        from: slot(SECOND, 1),
        to: slot(RED_HERO, 1),
    };
    let events = run(&mut game, &rules, RED_ACTOR, army(swap)).unwrap();
    assert_eq!(
        events,
        [
            told(RED, slot(SECOND, 1), Some(imp(1, 9))),
            told(BLUE, slot(SECOND, 1), Some(imp(1, 9))),
            told(RED, slot(RED_HERO, 1), Some(gogs(1, 2))),
        ]
    );
    // Within blue's hero: its imps merged, both slots told to both.
    let merge = ArmyCommand::Move {
        from: slot(SECOND, 0),
        to: slot(SECOND, 1),
    };
    let events = run(&mut game, &rules, RED_ACTOR, army(merge)).unwrap();
    assert_eq!(
        events,
        [
            told(RED, slot(SECOND, 0), None),
            told(BLUE, slot(SECOND, 0), None),
            told(RED, slot(SECOND, 1), Some(imp(1, 12))),
            told(BLUE, slot(SECOND, 1), Some(imp(1, 12))),
        ]
    );
    // Blue's last stack never leaves it (ADV-ARM-002).
    let last = ArmyCommand::Move {
        from: slot(SECOND, 1),
        to: slot(RED_HERO, 3),
    };
    assert_eq!(
        refused(&mut game, &rules, RED_ACTOR, army(last)),
        manage_error(ManageError::Army(ArmyCommandError::LastStack))
    );
    // Blue's band taken into red's backpack: blue's removal told to blue and red, red's gain to
    // red; then blue's ring off into its own backpack, told to both.
    let changed = |player, hero, change| GameEvent::HeroChanged {
        player,
        hero,
        change,
    };
    let band = (SECOND, ArtifactPlace::Backpack(0));
    let changes = move_changes(
        game.hero(SECOND).unwrap(),
        game.hero(RED_HERO),
        rules.core(),
        ArtifactMove {
            from: band.1,
            to: ArtifactPlace::Backpack(0),
        },
    )
    .unwrap();
    let take = artifact_move(band, (RED_HERO, ArtifactPlace::Backpack(0)));
    let events = run(&mut game, &rules, RED_ACTOR, take).unwrap();
    let mut expected = Vec::new();
    for change in changes.from {
        expected.push(changed(BLUE, SECOND, change));
        expected.push(changed(RED, SECOND, change));
    }
    expected.extend(changes.to.into_iter().map(|c| changed(RED, RED_HERO, c)));
    assert_eq!(events, expected);
    assert_eq!(
        game.hero(RED_HERO).unwrap().backpack[0],
        art(&rules, "t:band")
    );
    let ring = game
        .hero(SECOND)
        .unwrap()
        .worn
        .iter()
        .position(Option::is_some);
    let off = artifact_move(
        (SECOND, ArtifactPlace::Worn(Position(ring.unwrap()))),
        (SECOND, ArtifactPlace::Backpack(0)),
    );
    let events = run(&mut game, &rules, RED_ACTOR, off).unwrap();
    assert_eq!(events.len(), 4);
    let to = |player| move |event: &&GameEvent| matches!(event, GameEvent::HeroChanged { player: p, hero: SECOND, .. } if *p == player);
    assert_eq!(events.iter().filter(to(BLUE)).count(), 2);
    assert_eq!(events.iter().filter(to(RED)).count(), 2);
    // A move the heroes' rules refuse is refused as between own heroes.
    let none = artifact_move(
        (SECOND, ArtifactPlace::Backpack(9)),
        (RED_HERO, ArtifactPlace::Backpack(0)),
    );
    assert_eq!(
        refused(&mut game, &rules, RED_ACTOR, none),
        manage_error(ManageError::Artifact(MoveError::NoArtifact(
            ArtifactPlace::Backpack(9)
        )))
    );
}

// covers: GAM-TEM-003, GAM-SYS-002
#[test]
fn a_computer_takes_from_an_ally_s_hero_only_while_its_meeting_is_open_and_the_seat_its_own() {
    let rules = manage_rules_with(&[TAKES]);
    let mut game = met_by(&rules, [false, true]);
    let take = || {
        army(ArmyCommand::Move {
            from: slot(SECOND, 1),
            to: slot(RED_HERO, 3),
        })
    };
    let within = army(ArmyCommand::Move {
        from: slot(SECOND, 1),
        to: slot(SECOND, 3),
    });
    // Taken over by a human in the open meeting: gifts alone from then on.
    let mut human = game.clone();
    system(&mut human, &rules, SystemCommand::TakeOver { player: RED }).unwrap();
    assert_eq!(human.meeting_ally_of(RED), Some(SECOND));
    assert_eq!(
        refused(&mut human, &rules, RED_ACTOR, take()),
        GameCommandError::AllyHero(SECOND)
    );
    assert!(legal_management(&human, &rules, RED_ACTOR, SECOND).is_empty());
    // Handed over to the computer in the open meeting: it takes from then on.
    let mut handed = met_by(&rules, [true, true]);
    assert_eq!(
        refused(&mut handed, &rules, RED_ACTOR, take()),
        GameCommandError::AllyHero(SECOND)
    );
    system(&mut handed, &rules, SystemCommand::HandOver { player: RED }).unwrap();
    assert!(!legal_management(&handed, &rules, RED_ACTOR, SECOND).is_empty());
    run(&mut handed, &rules, RED_ACTOR, take()).unwrap();
    // Blue's other hero, not met: neither its army nor its artifacts, none listed.
    for command in [
        army(ArmyCommand::Move {
            from: slot(BLUE_HERO, 0),
            to: slot(RED_HERO, 3),
        }),
        army(ArmyCommand::Move {
            from: slot(BLUE_HERO, 0),
            to: slot(SECOND, 3),
        }),
        artifact_move(
            (BLUE_HERO, ArtifactPlace::Backpack(0)),
            (RED_HERO, ArtifactPlace::Backpack(0)),
        ),
        artifact_move(
            (RED_HERO, ArtifactPlace::Backpack(0)),
            (BLUE_HERO, ArtifactPlace::Backpack(0)),
        ),
    ] {
        assert_eq!(
            refused(&mut game, &rules, RED_ACTOR, command),
            GameCommandError::DecisionOpen
        );
    }
    assert!(legal_management(&game, &rules, RED_ACTOR, BLUE_HERO).is_empty());
    let range = (slot(BLUE_HERO, 0), slot(RED_HERO, 3));
    assert_eq!(split_range(&game, &rules, RED_ACTOR, range), None);
    // Closed: blue's hero is no more red's than before.
    run(&mut game, &rules, RED_ACTOR, CLOSE).unwrap();
    assert_eq!(
        refused(&mut game, &rules, RED_ACTOR, take()),
        manage_error(ManageError::NotTogether)
    );
    assert_eq!(
        refused(&mut game, &rules, RED_ACTOR, within.clone()),
        manage_error(ManageError::NotYourHero(SECOND))
    );
    assert!(legal_management(&game, &rules, RED_ACTOR, SECOND).is_empty());
    let range = (slot(SECOND, 1), slot(SECOND, 3));
    assert_eq!(split_range(&game, &rules, RED_ACTOR, range), None);
    // An own meeting never names another player's hero.
    let mut setup = manage_setup(&rules);
    setup.players[0].human = false;
    setup.players[1].team = 0;
    let mut own = GameState::new(&rules, &setup, 1)
        .unwrap()
        .endless_if_one_team();
    meet(&mut own, &rules);
    assert_eq!(own.meeting(RED), Some([RED_HERO, SECOND]));
    let blues = army(ArmyCommand::Move {
        from: slot(BLUE_HERO, 0),
        to: slot(BLUE_HERO, 3),
    });
    assert_eq!(
        refused(&mut own, &rules, RED_ACTOR, blues),
        manage_error(ManageError::NotYourHero(BLUE_HERO))
    );
}

// covers: GAM-TEM-003, GAM-MAN-001
#[test]
fn a_move_from_an_enemy_s_army_onto_an_ally_s_stack_tells_nothing_of_it() {
    // Found by E12 T44's review: the merge onto an ally's stack was tested on whatever the command
    // named before the decision's own check, so an enemy's slot answered `DecisionOpen` when it
    // held that stack's creature and `AllyHero` when not. Green's hero, an enemy's, holds imps in
    // slot 0, gogs in slot 1 and nothing in slot 2; blue's hero, met, imps in slot 0.
    let rules = manage_rules();
    let mut setup = setup_of(&rules, true);
    let green = PlayerId::new(2);
    setup.players.push(PlayerSetup {
        colour: 2,
        team: 1,
        ..setup.players[0]
    });
    setup.heroes.push(GameHeroSetup {
        owner: green,
        pos: Pos::new(3, 0, 0),
        army: HeroArmy::Custom(vec![imp(0, 4), gogs(1, 4)]),
        ..setup.heroes[0].clone()
    });
    let mut game = GameState::new(&rules, &setup, 1).unwrap();
    meet(&mut game, &rules);
    assert_eq!(game.meeting_ally_of(RED), Some(SECOND));
    let enemy = |at| slot(HeroId::new(3), at);
    let garrison = ArmySlot {
        army: ArmyRef::Garrison(h3_contracts::TownId::new(0)),
        slot: 0,
    };
    for from in [enemy(0), enemy(1), enemy(2), garrison] {
        let onto = army(ArmyCommand::Move {
            from,
            to: slot(SECOND, 0),
        });
        assert_eq!(
            refused(&mut game, &rules, RED_ACTOR, onto),
            GameCommandError::AllyHero(SECOND),
            "{from:?}"
        );
    }
}
