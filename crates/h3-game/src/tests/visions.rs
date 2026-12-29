//! Tests of the game's Visions reach (ADV-INF-005; E12 T29a, increment 3's design note §43):
//! a viewer's seers, its own heroes with a level, and the best level among those that hold a
//! tile; since E12 T29b the town and garrison popups' top level at Expert (§47); since E12 T31
//! the monster query (ADV-INF-006, §44).

use h3_adventure::{
    AdventureSpell, Holds, MonsterSetup, ObjectSetup, Scenery, TileMask, VisionsReach,
};

use super::casts::{cast, cast_rules_with, game, ground};
use super::decisions::play;
use super::*;
use crate::garrisons::garrison_views;
use crate::visions::{best, seers, top};
use crate::{GlanceAnswer, MonsterGlance, monster_glance};

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);

// covers: ADV-INF-005
#[test]
fn a_viewers_seers_are_its_own_heroes_with_a_visions_level() {
    // `town_popup` 0x4167A0 asks the viewer's own heroes: red's hero after its cast of Visions
    // (bound to `t:summon`) at None, blue's never; the reach the adventure's for the game's store.
    let rules = cast_rules_with("t:faithful", |spells| {
        spells[2].effect = AdventureSpell::Visions;
    });
    let mut state = game(&rules, &["t:summon"], 30, vec![]);
    assert!(seers(&state, &rules, RED).is_empty());
    play(&mut state, &rules, RED, cast(&rules, "t:summon", None)).unwrap();
    let red = seers(&state, &rules, RED);
    let hero = &state.adventure().heroes()[0];
    let reach = VisionsReach::of(
        (rules.core(), rules.adventure()),
        state.adventure(),
        state.heroes(),
        hero,
    );
    assert_eq!(red, reach.into_iter().collect::<Vec<_>>());
    assert_eq!((red[0].pos, red[0].level), (Pos::new(0, 0, 0), 0));
    assert_eq!(best(&red, red[0].pos), Some(0));
    // Blue's hero has no level, and red's sees nothing for blue.
    assert!(seers(&state, &rules, BLUE).is_empty());
}

// covers: ADV-INF-005
#[test]
fn the_best_level_is_the_highest_among_the_reaches_that_hold_the_tile() {
    // Increment 3's design note §43: the hero, town and garrison popups' rule.
    let reach = |x, level, square| VisionsReach {
        pos: Pos::new(x, 0, 0),
        level,
        square,
    };
    let seers = [reach(0, 1, 16), reach(4, 3, 4), reach(1, 2, 1)];
    let at = |x| best(&seers, Pos::new(x, 0, 0));
    assert_eq!(at(0), Some(1));
    assert_eq!(at(1), Some(2));
    assert_eq!(at(2), Some(1));
    assert_eq!(at(3), Some(3));
    assert_eq!(at(7), None);
    assert_eq!(best(&seers, Pos::new(0, 0, 1)), None);
    assert_eq!(best(&[], Pos::new(0, 0, 0)), None);
}

// covers: TWN-VEW-003, ADV-GAR-006
#[test]
fn the_popups_top_level_is_the_best_level_at_expert() {
    // E12 T29b (increment 3's design note §47): `town_popup` 0x4167A0 at 0x416E63 and
    // `garrison_popup` 0x416F80 set the top level for Visions at 3 within reach of the entrance;
    // a lower level holding it shows nothing more.
    let reach = |level| VisionsReach {
        pos: Pos::new(0, 0, 0),
        level,
        square: 4,
    };
    let at = Pos::new(1, 0, 0);
    assert!(top(&[reach(3)], at));
    assert!(top(&[reach(1), reach(3), reach(2)], at));
    for level in 0..3 {
        assert!(!top(&[reach(level)], at), "{level}");
    }
    // Expert out of reach (2 away: 4 is not below 4), on another level, or nobody.
    assert!(!top(&[reach(3)], Pos::new(2, 0, 0)));
    assert!(!top(&[reach(3)], Pos::new(1, 0, 1)));
    assert!(!top(&[], at));
}

/// The casts' rules with Visions bound to `t:summon`.
fn visions_rules() -> GameRuleset {
    cast_rules_with("t:faithful", |spells| {
        spells[2].effect = AdventureSpell::Visions;
    })
}

/// Blue's map garrison on (2, 0), its entrance, holding 12 imps.
fn blue_garrison(rules: &GameRuleset) -> ObjectSetup {
    ObjectSetup {
        scenery: Scenery::default(),
        class: 0,
        anchor: Pos::new(2, 0, 0),
        blocked: TileMask::from_bits(1),
        visitable: TileMask::from_bits(1),
        object_type: rules.adventure().object_type_by_key("t:garrison"),
        amount: None,
        drawn: TileMask::default(),
        monster: None,
        guards: None,
        holds: Holds::Garrison {
            army: vec![ArmyStack {
                slot: 0,
                creature: IMP,
                count: 12,
            }],
            removable: true,
        },
        owner: Some(BLUE),
    }
}

// covers: ADV-GAR-006, ADV-INF-005
#[test]
fn an_expert_cast_shows_a_map_garrison_at_the_top_level_and_a_lower_one_not() {
    // E12 T29b: Visions bound to `t:summon`; red's hero on (0, 0) casts it at None (level 0,
    // whose reach holds the garrison's entrance) or on Magic Plains at Expert (air raised): only
    // the Expert cast shows blue's garrison at the top level, the counts, never the army by slot
    // nor the flag; red has no Tavern, so level 0 otherwise.
    let rules = visions_rules();
    let garrison = blue_garrison(&rules);
    let plains = ground(&rules, "t:plains_ground", Pos::new(0, 0, 0));
    for (objects, level) in [
        (vec![garrison.clone()], 0),
        (vec![plains, garrison], OWNER_LEVEL),
    ] {
        let mut state = game(&rules, &["t:summon"], 30, objects);
        let view = |state: &GameState| garrison_views(state, &rules, RED).remove(0);
        assert_eq!(view(&state).garrison.level, 0);
        play(&mut state, &rules, RED, cast(&rules, "t:summon", None)).unwrap();
        let reach = seers(&state, &rules, RED);
        assert!(best(&reach, Pos::new(2, 0, 0)).is_some());
        let seen = view(&state);
        assert_eq!(seen.garrison.level, level);
        let counts: Vec<_> = seen.garrison.stacks.iter().map(|s| s.count).collect();
        let expected = if level == OWNER_LEVEL {
            vec![Some(12)]
        } else {
            vec![]
        };
        assert_eq!(counts, expected);
        assert!(seen.garrison.army.is_none() && seen.removable.is_none());
    }
}

/// The garrisons' views `events` tell: each viewer and its level, with the counts its stacks show.
fn garrisons_told(events: &[GameEvent]) -> Vec<(PlayerId, u8, Vec<Option<u32>>)> {
    let mut told: Vec<(PlayerId, u8, Vec<Option<u32>>)> = Vec::new();
    for event in events {
        match *event {
            GameEvent::GarrisonChanged { player, level, .. } => told.push((player, level, vec![])),
            GameEvent::GarrisonStackSeen { stack, .. } => {
                told.last_mut().unwrap().2.push(stack.count);
            }
            _ => {}
        }
    }
    told
}

// covers: ADV-GAR-006, ADV-INF-005
#[test]
fn an_expert_cast_tells_a_map_garrisons_top_view_and_a_lower_cast_nothing() {
    // E12 T30 (increment 3's design note §47, "The reach told"): the cast that brings blue's
    // garrison's entrance into red's Expert reach tells red its top view after the cast's events;
    // a cast at None reaches it but shows nothing more, so nothing is told.
    let rules = visions_rules();
    let plains = ground(&rules, "t:plains_ground", Pos::new(0, 0, 0));
    let mut state = game(
        &rules,
        &["t:summon"],
        30,
        vec![plains, blue_garrison(&rules)],
    );
    let events = play(&mut state, &rules, RED, cast(&rules, "t:summon", None)).unwrap();
    assert_eq!(
        garrisons_told(&events),
        [(RED, OWNER_LEVEL, vec![Some(12)])]
    );
    let told = events
        .iter()
        .position(|e| matches!(e, GameEvent::GarrisonChanged { .. }))
        .unwrap();
    // After the cast's own events.
    assert!(told > 0);
    assert_eq!(
        events[told],
        GameEvent::GarrisonChanged {
            player: RED,
            object_type: rules.adventure().object_type_by_key("t:garrison").unwrap(),
            anchor: Pos::new(2, 0, 0),
            owner: Some(BLUE),
            level: OWNER_LEVEL,
            slots: false,
            removable: None,
        }
    );
    let mut state = game(&rules, &["t:summon"], 30, vec![blue_garrison(&rules)]);
    let events = play(&mut state, &rules, RED, cast(&rules, "t:summon", None)).unwrap();
    assert!(best(&seers(&state, &rules, RED), Pos::new(2, 0, 0)).is_some());
    assert_eq!(garrisons_told(&events), []);
}

// covers: ADV-GAR-006, ADV-INF-004
#[test]
fn the_new_days_clear_of_an_expert_cast_tells_the_lower_view() {
    // The cast's level lasts the day (ADV-INF-004): blue's end of day 1 starts day 2, which
    // clears it, and tells red its view of blue's garrison at its Taverns' level (none: 0).
    let rules = visions_rules();
    let plains = ground(&rules, "t:plains_ground", Pos::new(0, 0, 0));
    let mut state = game(
        &rules,
        &["t:summon"],
        30,
        vec![plains, blue_garrison(&rules)],
    );
    play(&mut state, &rules, RED, cast(&rules, "t:summon", None)).unwrap();
    let events = play(&mut state, &rules, RED, GameCommand::EndTurn).unwrap();
    assert_eq!(garrisons_told(&events), []);
    let events = play(&mut state, &rules, BLUE, GameCommand::EndTurn).unwrap();
    assert!(seers(&state, &rules, RED).is_empty());
    assert_eq!(garrisons_told(&events), [(RED, 0, vec![])]);
    let views = garrison_views(&state, &rules, RED);
    assert_eq!(views[0].garrison.level, 0);
}

/// Four gogs on (3, 0), blocking and visited there, of disposition 5 (aggression 3).
fn gogs_on(rules: &GameRuleset) -> ObjectSetup {
    ObjectSetup {
        scenery: Scenery::default(),
        class: 0,
        anchor: Pos::new(3, 0, 0),
        blocked: TileMask::from_bits(1),
        visitable: TileMask::from_bits(1),
        object_type: rules.adventure().object_type_by_key("t:monster"),
        amount: None,
        drawn: TileMask::default(),
        monster: Some(MonsterSetup {
            creature: Some(CreatureTypeId::from_raw(1)),
            count: 4,
            disposition: 5,
            never_flees: false,
            no_growth: false,
            treasure: vec![],
            artifact: None,
        }),
        guards: None,
        holds: Holds::Nothing,
        owner: None,
    }
}

// covers: ADV-INF-006
#[test]
fn the_monster_query_answers_the_actor_by_its_hero_in_reach_at_any_time_and_changes_nothing() {
    // E12 T31 (increment 3's design note §44, E12 decision 18): red's hero 0 on (0, 0) casts
    // Visions (bound to `t:summon`) at None, whose reach holds the four gogs on (3, 0). The test
    // core's creatures have no AI value (St 11): C = 11 on Normal, M = 3 above Sy + 2L + 1, so
    // they would flee. A look, at any time: in blue's turn too; the state's hash unchanged.
    let rules = visions_rules();
    let at = Pos::new(3, 0, 0);
    let mut state = game(&rules, &["t:summon"], 30, vec![gogs_on(&rules)]);
    let asked = |state: &GameState, actor, hero| monster_glance(state, &rules, actor, (hero, at));
    let red = Actor::Player(RED);
    assert_eq!(asked(&state, red, HeroId::new(0)), None);
    play(&mut state, &rules, RED, cast(&rules, "t:summon", None)).unwrap();
    let shown = Some(MonsterGlance {
        count: 4,
        answer: GlanceAnswer::Flee,
    });
    let hash = state.state_hash();
    assert_eq!(asked(&state, red, HeroId::new(0)), shown);
    assert_eq!(state.state_hash(), hash);
    // The system, blue by red's hero and blue by its own (no level): none alike.
    assert_eq!(asked(&state, Actor::System, HeroId::new(0)), None);
    assert_eq!(asked(&state, Actor::Player(BLUE), HeroId::new(0)), None);
    assert_eq!(asked(&state, Actor::Player(BLUE), HeroId::new(1)), None);
    play(&mut state, &rules, RED, GameCommand::EndTurn).unwrap();
    assert_eq!(asked(&state, red, HeroId::new(0)), shown);
}
