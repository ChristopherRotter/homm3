//! Tests of a hero's upgrade specialty away from a town (GAM-MAN-004, HER-ADV-010; E12 T46,
//! `TWN-STUB-32` lifted; survey `E09-hero-buildings.md` §8.1): `Manage::Upgrade` turns one whole
//! stack of a specialist's own army into its specialty's target for the cost difference times the
//! count, wherever the hero is and whatever points it has; in a meeting, an army dialog and a map
//! garrison's exchange its own stacks alone, never the met hero's, the group's or the garrison's;
//! an ally's hero met never; the listing names each at a price the player holds. A garrison hero's
//! and a town's visitor's are the town tests' (`town::tests::upgrade`).

use h3_adventure::{BoatSetup, Holds, MonsterSetup, ObjectSetup, TileMask};
use h3_content::ResourceId;

use super::decisions::{ACCEPT, CLOSE, move_hero};
use super::glance::{glanced, quick};
use super::manage::{
    BLUE, BLUE_HERO, RED, RED_HERO, SECOND, accepts, army, group, imp, manage_error,
    manage_rules_edited, manage_setup, refused, run, run_glanced, slot,
};
use super::system::system;
use super::*;

const GOG: CreatureTypeId = CreatureTypeId::from_raw(1);
const GOLD: ResourceId = ResourceId::from_raw(0);
const LONER: HeroTypeId = HeroTypeId::from_raw(1);
const RED_ACTOR: Actor = Actor::Player(RED);
const TAKES: &str = "quirk.adventure.computer_takes_from_allies";

/// `manage_rules` with the hero type `t:orrin` an upgrade specialist, the imp (50 gold) into the
/// gog (100), and the flags `quirks` on; `t:loner` has no specialty.
fn rules_with(quirks: &[&str]) -> GameRuleset {
    manage_rules_edited(quirks, |pack| {
        let orrin = pack.heroes.iter_mut().find(|h| h.key == key("t:orrin"));
        orrin.unwrap().specialty = vec![HeroEffect::CreatureUpgrade {
            from: vec![key("t:imp")],
            to: key("t:gog"),
        }];
    })
}

const fn gogs(slot: u8, count: u32) -> ArmyStack {
    ArmyStack {
        slot,
        creature: GOG,
        count,
    }
}

/// Red's Orrin (0) at (0, 0) with 9 imps in slot 1, a gog in slot 2 and 32 imps in slot 3, and
/// red's Loner (2) beside it at (1, 0) with 3 imps in slot 0; 2 000 gold.
fn setup_two(rules: &GameRuleset) -> GameSetup {
    let mut setup = manage_setup(rules);
    setup.heroes[0].army = HeroArmy::Custom(vec![imp(1, 9), gogs(2, 1), imp(3, 32)]);
    setup.heroes[2].hero_type = Some(LONER);
    setup
}

fn game(rules: &GameRuleset) -> GameState {
    GameState::new(rules, &setup_two(rules), 1).unwrap()
}

const fn turned(hero: HeroId, slot: u8, target: CreatureTypeId) -> Manage {
    Manage::Upgrade { hero, slot, target }
}

const fn upgrade(hero: HeroId, slot: u8) -> GameCommand {
    GameCommand::Manage(turned(hero, slot, GOG))
}

/// The upgrades listed to red for `hero`: exactly those `apply` accepts of its, for every slot up
/// to one past the army's and as targets the imp, the gog and a creature the game has not.
fn listed(game: &GameState, rules: &GameRuleset, hero: HeroId) -> Vec<Manage> {
    let listed: Vec<Manage> = legal_management(game, rules, RED_ACTOR, hero)
        .into_iter()
        .filter(|command| matches!(command, Manage::Upgrade { .. }))
        .collect();
    let targets = [IMP, GOG, CreatureTypeId::from_raw(99)];
    let accepted: Vec<Manage> = (0..=7)
        .flat_map(|slot| targets.map(|target| turned(hero, slot, target)))
        .filter(|command| accepts(game, rules, RED_ACTOR, command))
        .collect();
    assert_eq!(listed, accepted);
    listed
}

fn gold(game: &GameState, player: PlayerId) -> u32 {
    game.treasury(player).unwrap()[GOLD.index()]
}

fn stacks(game: &GameState, hero: HeroId) -> Vec<ArmyStack> {
    game.adventure().hero(hero).unwrap().army.clone()
}

/// The events of red's upgrade of `stack`'s slot of its Orrin for `amount` gold.
fn told(amount: u32, stack: ArmyStack) -> [GameEvent; 2] {
    [
        GameEvent::ResourcePaid {
            player: RED,
            resource: GOLD,
            amount,
        },
        GameEvent::StackChanged {
            player: RED,
            at: slot(RED_HERO, stack.slot),
            stack: Some(stack),
        },
    ]
}

/// The refusals of a stack's upgrade by its hero's specialty.
const NO_UPGRADE: ManageError = ManageError::NoUpgrade;
const fn no_stack(slot: u8) -> ManageError {
    ManageError::Army(ArmyCommandError::NoStack(slot))
}

// covers: GAM-MAN-004, HER-ADV-010, GAM-MAN-002
#[test]
fn a_specialist_upgrades_its_stacks_on_the_map_for_the_cost_difference() {
    let rules = rules_with(&[]);
    let mut game = game(&rules);
    // Both stacks of imps listed (50 gold each creature: 450 and 1 600 of 2 000), in slot order,
    // after the hero's other commands and before its dismissal; none for the hero without the
    // specialty.
    let both = [1, 3].map(|slot| turned(RED_HERO, slot, GOG));
    let commands = legal_management(&game, &rules, RED_ACTOR, RED_HERO);
    let dismissal = Manage::Dismiss { hero: RED_HERO };
    let [first, second] = both.clone();
    let last = [first, second, dismissal];
    assert_eq!(commands[commands.len() - 3..], last);
    assert_eq!(listed(&game, &rules, SECOND), []);
    // Refused, each changing nothing: a hero without the specialty; another's hero and one the
    // game has not; a slot past the army's and an empty one; the gog, the target itself; a
    // creature other than the target.
    let army_error = |error| manage_error(ManageError::Army(error));
    for (hero, at, target, error) in [
        (SECOND, 0, GOG, manage_error(NO_UPGRADE)),
        (
            BLUE_HERO,
            0,
            GOG,
            manage_error(ManageError::NotYourHero(BLUE_HERO)),
        ),
        (
            HeroId::new(9),
            0,
            GOG,
            manage_error(ManageError::NotYourHero(HeroId::new(9))),
        ),
        (RED_HERO, 7, GOG, army_error(ArmyCommandError::NoSlot(7))),
        (RED_HERO, 0, GOG, manage_error(no_stack(0))),
        (RED_HERO, 2, GOG, manage_error(NO_UPGRADE)),
        (RED_HERO, 1, IMP, manage_error(NO_UPGRADE)),
        (
            RED_HERO,
            1,
            CreatureTypeId::from_raw(99),
            manage_error(NO_UPGRADE),
        ),
    ] {
        let command = GameCommand::Manage(turned(hero, at, target));
        assert_eq!(refused(&mut game, &rules, RED_ACTOR, command), error);
    }
    // The whole stack, its count kept, for the difference times the count, told to red alone; not
    // merged with the gog beside it; the points as they were.
    let points = game.adventure().hero(RED_HERO).unwrap().movement;
    let events = run(&mut game, &rules, RED_ACTOR, upgrade(RED_HERO, 1)).unwrap();
    assert_eq!(events, told(450, gogs(1, 9)));
    assert!((events.iter()).all(|event| project(event, Viewer::Player(BLUE)).is_none()));
    assert_eq!(
        stacks(&game, RED_HERO),
        [gogs(1, 9), gogs(2, 1), imp(3, 32)]
    );
    assert_eq!(game.adventure().hero(RED_HERO).unwrap().movement, points);
    assert_eq!((gold(&game, RED), gold(&game, BLUE)), (1550, 2000));
    assert_eq!(
        NO_UPGRADE.to_string(),
        "the hero's specialty does not upgrade the stack into that creature"
    );
    // 1 600 gold for the other, which red no longer holds: refused and not listed.
    assert_eq!(listed(&game, &rules, RED_HERO), []);
    assert_eq!(
        refused(&mut game, &rules, RED_ACTOR, upgrade(RED_HERO, 3)),
        GameCommandError::CannotPay
    );
    // A price of the whole treasury is held: 31 of the imps, 1 550 gold.
    let part = ArmyCommand::Split {
        from: slot(RED_HERO, 3),
        to: slot(RED_HERO, 4),
        count: 1,
    };
    run(&mut game, &rules, RED_ACTOR, army(part)).unwrap();
    assert_eq!(listed(&game, &rules, RED_HERO).len(), 2);
    run(&mut game, &rules, RED_ACTOR, upgrade(RED_HERO, 3)).unwrap();
    assert_eq!(gold(&game, RED), 0);
    // Not in another's turn, and not the system's.
    for actor in [Actor::Player(BLUE), Actor::System] {
        let error = refused(&mut game, &rules, actor, upgrade(RED_HERO, 1));
        let turn = GameCommandError::NotYourTurn(BLUE);
        let expected = [turn, GameCommandError::NotForSystem][usize::from(actor == Actor::System)];
        assert_eq!(error, expected);
    }
}

// covers: GAM-MAN-004
#[test]
fn a_specialist_upgrades_its_last_stack_at_sea_and_without_a_point() {
    // The original's hero screen tests no tile, boat or points: a boat on (1, 0), red's Orrin with
    // its one stack aboard, then its day's points spent by a dig ashore.
    let rules = rules_with(&[]);
    let mut setup = setup_two(&rules);
    setup.heroes[0].army = HeroArmy::Custom(vec![imp(1, 9)]);
    setup.heroes.truncate(2);
    let sea = Pos::new(1, 0, 0);
    setup.map.tiles[1].terrain = TerrainId::from_raw(2);
    setup.map.boats = vec![BoatSetup { tile: sea, kind: 0 }];
    let ashore = GameState::new(&rules, &setup, 1).unwrap();
    let mut aboard = ashore.clone();
    run(&mut aboard, &rules, RED_ACTOR, move_hero(0, &[sea])).unwrap();
    let on = aboard.adventure().hero(RED_HERO).unwrap();
    assert!(on.boat.is_some() && on.pos == sea);
    let mut dug = ashore;
    run(&mut dug, &rules, RED_ACTOR, dig(0)).unwrap();
    assert_eq!(dug.adventure().hero(RED_HERO).unwrap().movement, 0);
    for mut game in [aboard, dug] {
        assert_eq!(listed(&game, &rules, RED_HERO), [turned(RED_HERO, 1, GOG)]);
        let events = run(&mut game, &rules, RED_ACTOR, upgrade(RED_HERO, 1)).unwrap();
        assert_eq!(events, told(450, gogs(1, 9)));
        assert_eq!(stacks(&game, RED_HERO), [gogs(1, 9)]);
    }
}

// covers: GAM-MAN-004, GAM-DEC-003
#[test]
fn in_a_meeting_each_hero_passes_its_own_specialty_to_its_own_stacks() {
    let rules = rules_with(&[]);
    let mut setup = setup_two(&rules);
    // A third hero of red's, a specialist too, that the meeting does not hold: its own hero
    // screen's upgrades all the same (E24 M6 T9, GAM-MAN-001).
    setup.heroes.push(GameHeroSetup {
        pos: Pos::new(0, 3, 0),
        ..setup.heroes[0].clone()
    });
    let third = HeroId::new(3);
    let mut game = GameState::new(&rules, &setup, 1).unwrap();
    let meet = move_hero(0, &[Pos::new(1, 0, 0)]);
    run(&mut game, &rules, RED_ACTOR, meet).unwrap();
    assert_eq!(game.meeting(RED), Some([RED_HERO, SECOND]));
    assert_eq!(listed(&game, &rules, RED_HERO).len(), 2);
    assert_eq!(listed(&game, &rules, SECOND), []);
    assert_eq!(listed(&game, &rules, third).len(), 2);
    // The Loner's imps are not the met Orrin's (`swap_army_click` passes the hero of the clicked
    // side).
    let loner = refused(&mut game, &rules, RED_ACTOR, upgrade(SECOND, 0));
    assert_eq!(loner, manage_error(NO_UPGRADE));
    let mut away = game.clone();
    run(&mut away, &rules, RED_ACTOR, upgrade(third, 1)).unwrap();
    assert_eq!(stacks(&away, third), [gogs(1, 9), gogs(2, 1), imp(3, 32)]);
    // Given to Orrin, upgraded there and given back.
    let give = |from, to| army(ArmyCommand::Move { from, to });
    let swap = give(slot(SECOND, 0), slot(RED_HERO, 2));
    run(&mut game, &rules, RED_ACTOR, swap).unwrap();
    let events = run(&mut game, &rules, RED_ACTOR, upgrade(RED_HERO, 2)).unwrap();
    assert_eq!(events, told(150, gogs(2, 3)));
    let back = give(slot(RED_HERO, 2), slot(SECOND, 1));
    run(&mut game, &rules, RED_ACTOR, back).unwrap();
    assert_eq!(stacks(&game, SECOND), [gogs(0, 1), gogs(1, 3)]);
    // The meeting stays open, its close as ever.
    assert_eq!(game.meeting(RED), Some([RED_HERO, SECOND]));
    run(&mut game, &rules, RED_ACTOR, CLOSE).unwrap();
}

/// `setup_two`'s game with `object` at (1, 1), entered or beside it, and Orrin's army `army`.
fn beside(
    rules: &GameRuleset,
    army: Vec<ArmyStack>,
    object: impl FnOnce(ObjectSetup) -> ObjectSetup,
) -> GameState {
    let mut setup = setup_two(rules);
    setup.heroes[0].army = HeroArmy::Custom(army);
    setup.map.objects = vec![object(ObjectSetup {
        scenery: Default::default(),
        class: 0,
        anchor: Pos::new(1, 1, 0),
        blocked: TileMask::from_bits(1),
        visitable: TileMask::from_bits(1),
        object_type: None,
        amount: None,
        drawn: TileMask::default(),
        monster: None,
        guards: None,
        holds: Holds::Nothing,
        owner: None,
    })];
    GameState::new(rules, &setup, 7).unwrap()
}

// covers: GAM-MAN-004, GAM-DEC-009
#[test]
fn in_a_garrison_s_exchange_the_hero_s_stacks_alone_are_upgraded() {
    let rules = rules_with(&[]);
    let held = vec![imp(0, 4)];
    let mut game = beside(&rules, vec![imp(1, 9)], |object| ObjectSetup {
        object_type: rules.adventure().object_type_by_key("t:garrison"),
        holds: Holds::Garrison {
            army: held.clone(),
            removable: true,
        },
        owner: Some(RED),
        ..object
    });
    let enter = move_hero(0, &[Pos::new(1, 1, 0)]);
    run(&mut game, &rules, RED_ACTOR, enter).unwrap();
    assert!(game.exchange(RED).is_some());
    // The garrison's bar has no hero: its stack is named by no upgrade; its hero's own slot 0 is
    // empty.
    assert_eq!(listed(&game, &rules, RED_HERO), [turned(RED_HERO, 1, GOG)]);
    let empty = refused(&mut game, &rules, RED_ACTOR, upgrade(RED_HERO, 0));
    assert_eq!(empty, manage_error(no_stack(0)));
    let events = run(&mut game, &rules, RED_ACTOR, upgrade(RED_HERO, 1)).unwrap();
    assert_eq!(events, told(450, gogs(1, 9)));
    assert_eq!(game.adventure().garrison_army(0), held);
    // Taken by the hero, it is the hero's.
    let take = army(ArmyCommand::Move {
        from: ArmySlot {
            army: ArmyRef::MapGarrison,
            slot: 0,
        },
        to: slot(RED_HERO, 0),
    });
    run(&mut game, &rules, RED_ACTOR, take).unwrap();
    let events = run(&mut game, &rules, RED_ACTOR, upgrade(RED_HERO, 0)).unwrap();
    assert_eq!(events, told(200, gogs(0, 4)));
    run(&mut game, &rules, RED_ACTOR, CLOSE).unwrap();
}

// covers: GAM-MAN-004, GAM-DEC-004
#[test]
fn in_an_army_dialog_the_hero_s_stacks_alone_are_upgraded_and_with_its_offer_open_none() {
    let rules = rules_with(&[]);
    // Seven stacks of an imp: four friendly gogs find no room.
    let full: Vec<ArmyStack> = (0..7).map(|at| imp(at, 1)).collect();
    let mut game = beside(&rules, full, |object| ObjectSetup {
        object_type: rules.adventure().object_type_by_key("t:monster"),
        monster: Some(MonsterSetup {
            creature: Some(GOG),
            count: 4,
            disposition: 0,
            never_flees: false,
            no_growth: false,
            treasure: vec![],
            artifact: None,
        }),
        ..object
    });
    let visit = move_hero(0, &[Pos::new(1, 1, 0)]);
    run(&mut game, &rules, RED_ACTOR, visit).unwrap();
    // The offer waits for its answer: no hero screen opens.
    let offered = refused(&mut game, &rules, RED_ACTOR, upgrade(RED_HERO, 1));
    assert_eq!(offered, GameCommandError::DecisionOpen);
    assert_eq!(listed(&game, &rules, RED_HERO), []);
    run(&mut game, &rules, RED_ACTOR, ACCEPT).unwrap();
    let held = |game: &GameState| game.army_dialog(RED).map(|(_, group)| group.to_vec());
    assert_eq!(held(&game), Some(vec![gogs(0, 4)]));
    let seven: Vec<Manage> = (0..7).map(|at| turned(RED_HERO, at, GOG)).collect();
    assert_eq!(listed(&game, &rules, RED_HERO), seven);
    let events = run(&mut game, &rules, RED_ACTOR, upgrade(RED_HERO, 6)).unwrap();
    assert_eq!(events, told(50, gogs(6, 1)));
    // The dialog stays open, its group as it was; now they join the stack of their own creature.
    assert_eq!(held(&game), Some(vec![gogs(0, 4)]));
    let join = army(ArmyCommand::Move {
        from: group(0),
        to: slot(RED_HERO, 6),
    });
    run(&mut game, &rules, RED_ACTOR, join).unwrap();
    assert_eq!(stacks(&game, RED_HERO)[6], gogs(6, 5));
}

/// A meeting of red's Orrin with blue's, an ally's, both specialists with imps, red's seat a
/// human's or handed over to the computer (`human`), so that it holds a human's 2 000 gold.
fn allies(rules: &GameRuleset, human: bool) -> GameState {
    let mut setup = manage_setup(rules);
    setup.heroes[2].owner = BLUE;
    setup.players[1].team = 0;
    let mut game = GameState::new(rules, &setup, 1)
        .unwrap()
        .endless_if_one_team();
    if !human {
        let hand_over = SystemCommand::HandOver { player: RED };
        system(&mut game, rules, hand_over).unwrap();
    }
    assert_eq!(game.human(RED), Some(human));
    let meet = move_hero(0, &[Pos::new(1, 0, 0)]);
    run(&mut game, rules, RED_ACTOR, meet).unwrap();
    assert_eq!(game.meeting_ally_of(RED), Some(SECOND));
    game
}

// covers: GAM-MAN-004, GAM-TEM-003
#[test]
fn an_ally_s_specialist_met_is_never_named_not_by_a_computer_that_takes_from_it_either() {
    // Four ways: `ADV-QUIRK-90`'s flag on (`faithful`) and off, red's seat a human's and a
    // computer's. The ally's stacks are the ally's to pay for; red's own are upgraded in each.
    for (flag, human) in [(true, true), (true, false), (false, true), (false, false)] {
        let rules = rules_with(if flag { &[TAKES] } else { &[] });
        let mut game = allies(&rules, human);
        let blue = refused(&mut game, &rules, RED_ACTOR, upgrade(SECOND, 0));
        assert_eq!(blue, GameCommandError::AllyHero(SECOND));
        let red = listed(&game, &rules, RED_HERO);
        assert_eq!(red, [turned(RED_HERO, 1, GOG)], "{flag} {human}");
        assert_eq!(listed(&game, &rules, SECOND), []);
        // Told to red, then to its ally the hero's quick view, its army by slot (GAM-TEM-004).
        let events = run_glanced(&mut game, &rules, RED_ACTOR, upgrade(RED_HERO, 1)).unwrap();
        assert_eq!(events[..2], told(450, gogs(1, 9)));
        let view = quick(&game, &rules, BLUE, RED_HERO);
        assert_eq!(view.army, Some(vec![gogs(1, 9)]));
        assert_eq!(events[2..], glanced(BLUE, RED_HERO, &view));
        assert_eq!(stacks(&game, SECOND), [imp(0, 3)]);
        assert_eq!((gold(&game, RED), gold(&game, BLUE)), (1550, 2000));
    }
}
