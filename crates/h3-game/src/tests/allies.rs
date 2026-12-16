//! Tests of the allies' meeting (GAM-TEM-003; E10 T3b1, increment 1's design note §5): a step of
//! red's hero toward blue's on red's team opens the meeting as red's decision, followed by blue's
//! hero's parts, which red's observation shows while it is open (the user's call at T3b's start);
//! onto blue's hero only gifts, each told to blue too, every other command naming it refused
//! with `AllyHero`, nothing changed; the listing holds the gifts alone; the Scholar's lessons told
//! to each hero's owner. E10 T3b2: each ally's hero's army exact (GAM-TEM-004; since E12 T32 in its
//! quick view, ADV-INF-007, `glance.rs`), and what a visit teaches the visitor's team (ADV-VIS-006).

use h3_heroes::{ArtifactInstance, ArtifactPlace, Position, wearing};

use super::decisions::{CLOSE, after_steps, move_hero};
use super::exchanges::scholar_rules;
use super::glance::{glanced, quick};
use super::manage::{
    BLUE, BLUE_HERO, RED, RED_HERO, SECOND, army, art, artifact_move, imp, manage_rules,
    manage_setup, refused, run, run_glanced, slot,
};
use super::*;

const RED_ACTOR: Actor = Actor::Player(RED);

/// [`manage_setup`] with its second hero blue's (on red's team when `allied`): red's hero at
/// (0, 0) with 9 imps in slot 1, blue's hero 2 beside it at (1, 0) with 3 imps in slot 0 and
/// Basic Tactics, both wearing the ring and carrying the band and the charm.
fn setup_of(rules: &GameRuleset, allied: bool) -> GameSetup {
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
fn meet(game: &mut GameState, rules: &GameRuleset) -> Vec<GameEvent> {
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
        "hero 2 is an ally's: only gifts into its empty places"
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
fn scholar_teaches_an_ally_s_hero_as_one_s_own_each_lesson_told_to_its_owner() {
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
        events[..3],
        [
            learned(RED, RED_HERO, "t:gate"),
            learned(BLUE, SECOND, "t:gust"),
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
    assert_eq!(known, [told]);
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
    // Blue apart: nothing told, nothing known.
    let (state, known) = run_game(false);
    assert_eq!(known, []);
    assert_eq!(
        observe(&state, &rules, Viewer::Player(BLUE))
            .adventure
            .known,
        []
    );
}
