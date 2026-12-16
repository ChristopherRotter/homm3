//! Tests of the siege of an ally's visitor (E10 T3c1, the adventure lane's, `cross-lane`;
//! increment 1's design note §7; survey `E10-teams.md` §6.1): green's hero visiting blue's town
//! 1, green on blue's team, red attacking. The town's garrison merges into the ally's hero's army
//! as into an own visitor's (TWN-SIE-002), the defending side is the town owner's (TWN-SIE-001:
//! its seat, funds, human flag and colour, as the original's `town_visit` passes the town's owner,
//! 0x4AB319), and the hero's own facts stay its owner's: its gains, its levels and its loss.

use alloc::vec;
use alloc::vec::Vec;

use h3_adventure::{AdventureEventKind, ArmyRef, ArmySlot, Defender};
use h3_battle::Command;
use h3_content::ResourceId;
use h3_contracts::{ArmyStack, PlayerId};
use h3_heroes::HeroChange;

use super::{
    BLUE, BLUE_HERO, HERO, OUTSIDE, RED, ROCK, T1, battle, captured, expected_setup, fight,
    garrison, merge_rules, merged, play, siege_start, stack, stacks_changed, step_onto_gate,
    visited,
};
use crate::{
    Actor, Answer, GameCommand, GameEvent, GameRuleset, GameSetup, GameState, PlayerSetup,
    SkillOffer, Viewer, apply, project,
};

/// The third player, on blue's team (or its own, [`placed`]).
const GREEN: PlayerId = PlayerId::new(2);

/// [`visited`] with green, a human on blue's team, whose hero 1 is blue's town 1's visitor; blue a
/// computer; red's hero with `red` for its army.
fn allied(rules: &GameRuleset, red: Vec<ArmyStack>) -> GameSetup {
    let mut setup = visited(rules, red);
    setup.players.push(PlayerSetup {
        colour: 2,
        human: true,
        team: 1,
        start: Default::default(),
        bonus: None,
        handicap: Default::default(),
    });
    setup.players[1].human = false;
    setup.heroes[1].owner = GREEN;
    setup
}

/// The game of `setup`, blue holding 1 234 gold (the side's funds, not green's).
fn game(rules: &GameRuleset, setup: &GameSetup) -> GameState {
    let mut game = GameState::new(rules, setup, 7).unwrap();
    game.set_resource(BLUE, ResourceId::from_raw(0), 1234);
    game
}

/// Each experience `events` give the ally's hero, with the player told.
fn experience(events: &[GameEvent]) -> Vec<PlayerId> {
    events
        .iter()
        .filter_map(|event| match *event {
            GameEvent::HeroChanged {
                player,
                hero: BLUE_HERO,
                change: HeroChange::GainExperience(_),
            } => Some(player),
            _ => None,
        })
        .collect()
}

// covers: TWN-SIE-001, TWN-SIE-002, GAM-BAT-001, GAM-BAT-010, GAM-BAT-012
#[test]
fn an_ally_s_visitor_defends_on_the_town_owner_s_side_with_the_garrison_merged_in() {
    let rules = merge_rules();
    let imp = rules.core().creature_by_key("t:imp").unwrap();
    let game = game(&rules, &allied(&rules, vec![stack(1, imp, 9)]));
    let mut after = game.clone();
    let events = step_onto_gate(&rules, &mut after);
    // The merge as into an own visitor's army: green told its hero's slots, blue its garrison's.
    let (army, rest) = merged(&rules);
    let changed = |player, army, slot, stack| GameEvent::StackChanged {
        player,
        at: ArmySlot { army, slot },
        stack,
    };
    let hero = ArmyRef::Hero(BLUE_HERO);
    assert_eq!(
        stacks_changed(&events),
        [
            &changed(GREEN, hero, 0, Some(army[0])),
            &changed(GREEN, hero, 1, Some(army[1])),
            &changed(BLUE, ArmyRef::Garrison(T1), 1, None),
        ]
    );
    assert_eq!(after.adventure().hero(BLUE_HERO).unwrap().army, army);
    assert_eq!(garrison(&after), &rest[..]);
    // The siege of green's hero with its merged army on blue's side: blue's funds, computer flag
    // and colour (1), not green's (2).
    let mut start = siege_start(&game, Some(T1));
    let Defender::Hero(visitor) = &mut start.defender else {
        panic!("{:?}", start.defender);
    };
    assert_eq!(visitor.owner, GREEN);
    visitor.army = army;
    visitor.owner = BLUE;
    let expected = expected_setup(&game, &rules, &start, (ROCK, None));
    assert_eq!(expected.0.funds[1], 1234);
    let battle_at = after.battle(RED).unwrap();
    assert_eq!(battle_at.state(), &battle(&rules, &expected));
    assert_eq!(battle_at.owners(), [Some(RED), Some(BLUE)]);
    assert_eq!(battle_at.heroes(), [Some(HERO), Some(BLUE_HERO)]);
    // Blue plays it, outside its turn; green, whose hero it is, sees and commands none of it.
    let started = events
        .iter()
        .find(|event| matches!(event, GameEvent::BattleStarted { .. }))
        .unwrap();
    assert!(project(started, Viewer::Player(BLUE)).is_some());
    assert_eq!(project(started, Viewer::Player(GREEN)), None);
    assert!(after.battle(GREEN).is_none());
    let refused = after.clone();
    let command = GameCommand::Battle(Command::Defend);
    assert!(
        apply(
            &mut after,
            &rules,
            Actor::Player(GREEN),
            command,
            &mut Vec::new()
        )
        .is_err()
    );
    assert_eq!(after, refused);
}

// covers: TWN-SIE-001, TWN-SIE-002, GAM-BAT-002, GAM-BAT-008, TWN-CAP-003, GAM-TEM-004
#[test]
fn the_ally_s_hero_keeps_its_gains_as_its_owner_s_or_leaves_for_the_capture() {
    let rules = merge_rules();
    let imp = rules.core().creature_by_key("t:imp").unwrap();
    // Red's lone gog falls to the merged army, killing two of its imps first: green's hero, blue's
    // side the winner, keeps the merged army's creatures and gains the battle's experience, told
    // to green alone; its levels are green's to choose.
    let gog = rules.core().creature_by_key("t:gog").unwrap();
    let mut game = game(&rules, &allied(&rules, vec![stack(1, gog, 1)]));
    let mut events = step_onto_gate(&rules, &mut game);
    let fought = play(&mut game, &rules, fight);
    events.extend(fought.iter().cloned());
    assert!(game.battle(RED).is_none() && !captured(&events));
    assert!(game.adventure().hero(HERO).is_none());
    let kept = game.adventure().hero(BLUE_HERO).unwrap().army.clone();
    let (army, _) = merged(&rules);
    let creatures = |stacks: &[ArmyStack]| stacks.iter().map(|s| (s.slot, s.creature)).collect();
    let both: (Vec<_>, Vec<_>) = (creatures(&kept), creatures(&army));
    assert_eq!(both.0, both.1);
    // Its losses told to its owner's ally, blue, as its other changes (GAM-TEM-004; since E12 T32
    // in its quick view, ADV-INF-007): the army by slot the battle left.
    let lost = army.iter().zip(&kept).filter(|(was, is)| was != is);
    assert!(lost.count() > 0);
    let seen: Vec<_> = fought
        .iter()
        .filter_map(|event| match *event {
            GameEvent::HeroStackGlanced {
                player: BLUE,
                hero: BLUE_HERO,
                stack,
                slot: Some(slot),
            } => Some(ArmyStack {
                slot,
                creature: stack.creature,
                count: stack.count.unwrap_or_default(),
            }),
            _ => None,
        })
        .collect();
    assert_eq!(seen, kept);
    assert_eq!(experience(&events), [GREEN]);
    assert!(game.level_up(BLUE).is_none());
    while game.level_up(GREEN).is_some() {
        let answer = GameCommand::Answer(Answer::LevelUp(SkillOffer::First));
        apply(&mut game, &rules, Actor::Player(GREEN), answer, &mut events).unwrap();
    }
    assert_eq!(game.adventure().owner(1), Some(BLUE));
    // Red's horde beats it: green's hero leaves the map, told to green, and the town is red's
    // after red's levels, red's hero outside.
    let mut game = self::game(&rules, &allied(&rules, vec![stack(1, imp, 4000)]));
    let mut events = step_onto_gate(&rules, &mut game);
    events.extend(play(&mut game, &rules, fight));
    while game.level_up(RED).is_some() {
        let answer = GameCommand::Answer(Answer::LevelUp(SkillOffer::First));
        apply(&mut game, &rules, Actor::Player(RED), answer, &mut events).unwrap();
    }
    assert!(captured(&events), "{events:?}");
    assert!(game.adventure().hero(BLUE_HERO).is_none());
    let removed = events
        .iter()
        .find(|event| {
            matches!(event, GameEvent::Adventure(event)
                if matches!(event.kind, AdventureEventKind::HeroRemoved { hero: BLUE_HERO, .. }))
        })
        .unwrap();
    assert!(project(removed, Viewer::Player(GREEN)).is_some());
    assert_eq!(experience(&events), []);
    let adventure = game.adventure();
    assert_eq!(adventure.owner(1), Some(RED));
    assert_eq!(adventure.hero(HERO).unwrap().pos, OUTSIDE);
    assert!(garrison(&game).is_empty());
}

/// [`allied`] with green on a team of its own: its hero on blue's town's entrance, which only a
/// state the import refuses gives (TWN-SET-010 amended by E09 T67b: a map's placement); with
/// `red_s` blue on red's team (green's the second), else red on its own (green's the third).
fn placed(rules: &GameRuleset, red: Vec<ArmyStack>, red_s: bool) -> GameSetup {
    let mut setup = allied(rules, red);
    let teams = if red_s { [0, 0, 1] } else { [0, 1, 2] };
    for (player, team) in setup.players.iter_mut().zip(teams) {
        player.team = team;
    }
    setup
}

// covers: TWN-VIS-002, TWN-SIE-001, GAM-BAT-004
#[test]
fn twn_quirk_25_a_hero_of_another_team_than_the_town_s_on_its_entrance_is_met_as_a_hero() {
    // E09 T67b (T-29, `TWN-QUIRK-25`, exploit-fix; decision 240): green's hero on blue's town's
    // entrance, green of another team than blue's, is no visitor of the town (no service, gain,
    // learning or siege); red's step onto it, whether red is of blue's team (the original's
    // screen without a battle, survey `E09-hero-buildings.md` §10) or of none of theirs (the
    // engine's siege before), is a field battle at the gate against green's hero alone: no
    // siege, no merge, the battle green's.
    let rules = merge_rules();
    let imp = rules.core().creature_by_key("t:imp").unwrap();
    for red_s in [true, false] {
        let game = game(&rules, &placed(&rules, vec![stack(1, imp, 9)], red_s));
        let adventure = game.adventure();
        assert_eq!(adventure.town_visitor(T1), None);
        let army = adventure.hero(BLUE_HERO).unwrap().army.clone();
        let mut after = game.clone();
        let events = step_onto_gate(&rules, &mut after);
        assert!(stacks_changed(&events).is_empty(), "{events:?}");
        let battle_at = after.battle(RED).unwrap();
        assert_eq!(battle_at.owners(), [Some(RED), Some(GREEN)]);
        assert_eq!(battle_at.heroes(), [Some(HERO), Some(BLUE_HERO)]);
        assert!(h3_battle::computer::siege(battle_at.state()).is_none());
        let adventure = after.adventure();
        assert_eq!(adventure.hero(BLUE_HERO).unwrap().army, army);
        assert_eq!(garrison(&after), garrison(&game));
        assert_eq!(adventure.hero(HERO).unwrap().pos, OUTSIDE);
    }
}
