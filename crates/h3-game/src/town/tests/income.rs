//! Tests of the towns' income in the day's advance (E09 T8c1, the town epic's design note §16):
//! each town a player owns pays it from day 2 its hall's gold, a Grail building's and its silo's
//! resources (TWN-INC-001, TWN-INC-002), beside its mines and heroes, one `ResourceGained` per
//! resource; a neutral town pays nobody; a town captured today pays its new owner the next day,
//! its old owner no more. (E09 T68a) On a week's first day each owned town with a Treasury pays its
//! owner a tenth of the owner's gold before the income (TWN-TRS-001), the treasury saturating
//! (`TWN-QUIRK-27`). (E09 T68b) On a week's first day every town with a Mystic Pond draws its
//! week, neutral ones too, and each owned one pays it in that day's income (TWN-PND-001).

use alloc::vec::Vec;

use h3_adventure::{AdventureCommand, Holds, MAX_GAIN, ObjectSetup, Pos, TileMask};
use h3_content::ResourceId;
use h3_contracts::{HeroId, PlayerId, TownId};
use h3_towns::{BuildingDef, BuildingRoles, BuildingsSetup, PondDraw, SlotSet, Town, TownFaction};

use super::{CAPITOL_SLOT, GRAIL_SLOT, SILO_SLOT, faction, towns_rules, towns_setup};
use crate::{
    Actor, GameCommand, GameEvent, GameRuleset, GameSetup, GameState, Viewer, apply, observe,
};

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);
const GOLD: ResourceId = ResourceId::from_raw(0);

/// The custom set of `slots` (and the Village Hall, always).
fn custom(slots: &[u8]) -> BuildingsSetup {
    BuildingsSetup::Custom {
        built: slots
            .iter()
            .fold(SlotSet::EMPTY, |set, &slot| set.with(slot)),
        forbidden: SlotSet::EMPTY,
    }
}

/// `player`'s command applied; its events.
fn play(
    rules: &GameRuleset,
    game: &mut GameState,
    player: PlayerId,
    command: GameCommand,
) -> Vec<GameEvent> {
    let mut events = Vec::new();
    apply(game, rules, Actor::Player(player), command, &mut events).unwrap();
    events
}

/// Red's and blue's turns ended: the next day's events.
fn end_day(rules: &GameRuleset, game: &mut GameState) -> Vec<GameEvent> {
    let mut events = play(rules, game, RED, GameCommand::EndTurn);
    events.extend(play(rules, game, BLUE, GameCommand::EndTurn));
    events
}

/// The gains of `events`, by player, resource and amount.
fn gains(events: &[GameEvent]) -> Vec<(PlayerId, ResourceId, u32)> {
    events
        .iter()
        .filter_map(|event| match *event {
            GameEvent::ResourceGained {
                player,
                resource,
                amount,
            } => Some((player, resource, amount)),
            _ => None,
        })
        .collect()
}

/// Each player's gold.
fn gold(game: &GameState) -> [u32; 2] {
    [RED, BLUE].map(|player| game.treasury(player).unwrap()[GOLD.index()])
}

// covers: TWN-INC-001, TWN-INC-002
#[test]
fn each_town_pays_its_owner_its_hall_its_grail_and_its_silo_from_day_2() {
    let rules = towns_rules();
    let mut setup = towns_setup(&rules);
    // Red's town: the Capitol (hall 4), the Grail building and the silo (its part's `t:gold` 1);
    // blue's: the standard set, its Village Hall's.
    setup.towns[0].buildings = custom(&[CAPITOL_SLOT, GRAIL_SLOT, SILO_SLOT]);
    let mut game = GameState::new(&rules, &setup, 7).unwrap();
    let start = gold(&game);
    let events = end_day(&rules, &mut game);
    // The heroes and the map earn nothing else: the towns' income alone, one gain per player
    // and resource, in player order, after the day's start.
    assert_eq!(gains(&events), [(RED, GOLD, 9001), (BLUE, GOLD, 500)]);
    let day = events
        .iter()
        .position(|e| matches!(e, GameEvent::DayStarted { day: 2 }))
        .unwrap();
    assert!(
        events[..day]
            .iter()
            .all(|e| !matches!(e, GameEvent::ResourceGained { .. }))
    );
    assert_eq!(gold(&game), [start[0] + 9001, start[1] + 500]);
    // And every day after.
    let events = end_day(&rules, &mut game);
    assert_eq!(gains(&events), [(RED, GOLD, 9001), (BLUE, GOLD, 500)]);
}

// covers: TWN-INC-001
#[test]
fn a_towns_income_joins_its_owners_mines_in_one_gain_per_resource() {
    let rules = towns_rules();
    let mut setup = towns_setup(&rules);
    // Red's gold mine (1 000 a day) on (2, 3).
    setup.map.objects.push(ObjectSetup {
        scenery: Default::default(),
        class: 0,
        anchor: Pos::new(2, 3, 0),
        blocked: TileMask::from_bits(1),
        visitable: TileMask::from_bits(1),
        object_type: rules.adventure().object_type_by_key("t:mine"),
        amount: None,
        drawn: TileMask::default(),
        monster: None,
        guards: None,
        holds: Holds::Nothing,
        owner: Some(RED),
    });
    let mut game = GameState::new(&rules, &setup, 7).unwrap();
    assert_eq!(
        gains(&end_day(&rules, &mut game)),
        [(RED, GOLD, 1500), (BLUE, GOLD, 500)]
    );
}

// covers: TWN-INC-001
#[test]
fn several_capitols_at_the_start_each_pay_theirs() {
    let rules = towns_rules();
    let mut setup = towns_setup(&rules);
    setup.map.objects[1].owner = Some(RED);
    setup.towns[1] = super::town(TownFaction::Fixed(faction(&rules, "t:town")));
    for town in &mut setup.towns {
        town.buildings = custom(&[CAPITOL_SLOT]);
    }
    let mut game = GameState::new(&rules, &setup, 7).unwrap();
    // The limit comes with a capture only (TWN-CAP-002): both stay Capitols and pay 4 000.
    assert_eq!(gains(&end_day(&rules, &mut game)), [(RED, GOLD, 8000)]);
}

/// [`towns_setup`] with town 1 neutral, of `t:town`, holding an empty garrison (undefended), and
/// red's hero beside its entrance.
fn neutral_town(rules: &GameRuleset) -> GameSetup {
    let mut setup = towns_setup(rules);
    setup.heroes[0].pos = Pos::new(3, 1, 0);
    setup.map.objects[1].owner = None;
    setup.towns[1] = super::town(TownFaction::Fixed(faction(rules, "t:town")));
    setup.towns[1].garrison = Some(Vec::new());
    setup
}

// covers: TWN-INC-001
#[test]
fn a_neutral_town_pays_nobody_and_a_captured_one_its_new_owner_from_the_next_day() {
    let rules = towns_rules();
    let mut game = GameState::new(&rules, &neutral_town(&rules), 7).unwrap();
    assert_eq!(gains(&end_day(&rules, &mut game)), [(RED, GOLD, 500)]);
    // Red captures it on day 2: no gain at the capture, its gold from day 3.
    let step = GameCommand::Adventure(AdventureCommand::MoveHero {
        hero: HeroId::new(0),
        path: [Pos::new(3, 0, 0)].to_vec(),
    });
    let events = play(&rules, &mut game, RED, step);
    assert_eq!(game.adventure().owner(1), Some(RED));
    assert!(gains(&events).is_empty());
    assert_eq!(gains(&end_day(&rules, &mut game)), [(RED, GOLD, 1000)]);
}

// covers: TWN-INC-001, TWN-VEW-003
#[test]
fn a_captured_town_pays_and_shows_its_new_owner_only() {
    let rules = towns_rules();
    let mut setup = towns_setup(&rules);
    setup.heroes[0].pos = Pos::new(3, 1, 0);
    let mut game = GameState::new(&rules, &setup, 7).unwrap();
    // Red takes blue's undefended town on day 1: blue gets nothing the next day.
    let step = GameCommand::Adventure(AdventureCommand::MoveHero {
        hero: HeroId::new(0),
        path: [Pos::new(3, 0, 0)].to_vec(),
    });
    play(&rules, &mut game, RED, step);
    assert_eq!(game.adventure().owner(1), Some(RED));
    assert_eq!(gains(&end_day(&rules, &mut game)), [(RED, GOLD, 1000)]);
    // Its view changes hands: the owner's facts to red, the public ones to blue.
    let view = |player| observe(&game, &rules, Viewer::Player(player)).towns[1].clone();
    let (red, blue) = (view(RED), view(BLUE));
    assert_eq!((red.owner, blue.owner), (Some(RED), Some(RED)));
    assert_eq!(red.garrison.army, Some(Vec::new()));
    assert!(red.owner_facts.is_some());
    assert_eq!((blue.garrison.army, blue.owner_facts), (None, None));
}

/// The map slot of the Treasury.
const TREASURY_SLOT: u8 = 22;

/// [`towns_rules`] with a Treasury of 10 percent (the original's) on map slot 22 in `t:town`'s
/// record.
fn treasury_rules() -> GameRuleset {
    rules_with("treasury", TREASURY_SLOT, |roles| roles.treasury = Some(10))
}

/// [`towns_rules`] with a building `key` of the roles `change` makes on map slot `slot` in
/// `t:town`'s record.
fn rules_with(key: &str, slot: u8, change: impl FnOnce(&mut BuildingRoles)) -> GameRuleset {
    let mut roles = BuildingRoles::default();
    change(&mut roles);
    let mut pack = super::town_pack(false);
    pack.towns[0].buildings.push(BuildingDef {
        key: key.into(),
        name: key.into(),
        slot: Some(slot),
        original_id: None,
        supersedes: Vec::new(),
        forbidden_with: None,
        auto_with: Vec::new(),
        requires: Vec::new(),
        cost: Vec::new(),
        roles,
        war_machine: None,
    });
    super::rules_of(super::towns_core(false), &pack, false, 4)
}

/// The days ended from today to `day`'s start, each day's gains.
fn gains_to(
    rules: &GameRuleset,
    game: &mut GameState,
    day: u32,
) -> Vec<Vec<(PlayerId, ResourceId, u32)>> {
    (game.day()..day)
        .map(|_| gains(&end_day(rules, game)))
        .collect()
}

// covers: TWN-TRS-001
#[test]
fn each_treasury_pays_its_owner_a_tenth_of_its_gold_before_the_income_on_a_week_s_first_day() {
    let rules = treasury_rules();
    let mut setup = towns_setup(&rules);
    for town in &mut setup.towns {
        town.buildings = custom(&[TREASURY_SLOT]);
    }
    let mut game = GameState::new(&rules, &setup, 7).unwrap();
    // Days 2 to 7: the Village Halls alone.
    for day in gains_to(&rules, &mut game, 7) {
        assert_eq!(day, [(RED, GOLD, 500), (BLUE, GOLD, 500)]);
    }
    // Batch TWN-7's TWN-7-4: 12 345 gold at day 7's end gives 1 234 on day 8, beside the hall's.
    game.set_resource(RED, GOLD, 12_345);
    game.set_resource(BLUE, GOLD, 20_009);
    let week = gains(&end_day(&rules, &mut game));
    assert_eq!(week, [(RED, GOLD, 1734), (BLUE, GOLD, 2500)]);
    assert_eq!(gold(&game), [14_079, 22_509]);
    // Days 9 to 14 none; day 15 again, of the gold then.
    for day in gains_to(&rules, &mut game, 14) {
        assert_eq!(day, [(RED, GOLD, 500), (BLUE, GOLD, 500)]);
    }
    let [red, blue] = gold(&game);
    let week = gains(&end_day(&rules, &mut game));
    assert_eq!(
        week,
        [(RED, GOLD, 500 + red / 10), (BLUE, GOLD, 500 + blue / 10)]
    );
}

// covers: TWN-TRS-001
#[test]
fn twn_quirk_27_two_treasuries_each_pay_a_tenth_of_the_same_gold_and_the_treasury_saturates() {
    let rules = treasury_rules();
    let mut setup = towns_setup(&rules);
    setup.map.objects[1].owner = Some(RED);
    setup.towns[1] = super::town(TownFaction::Fixed(faction(&rules, "t:town")));
    for town in &mut setup.towns {
        town.buildings = custom(&[TREASURY_SLOT]);
    }
    // Blue holds no town: the game must not end (E10 decision 26).
    let mut game = GameState::new(&rules, &setup, 7).unwrap().endless();
    gains_to(&rules, &mut game, 7);
    // Batch TWN-7's TWN-7-4: two Treasuries 2 468, not compounded.
    game.set_resource(RED, GOLD, 12_345);
    assert_eq!(gains(&end_day(&rules, &mut game)), [(RED, GOLD, 3468)]);
    // Saturating: near the treasury's most (2³¹ − 1, GAM-RES-001) the gold stops there.
    gains_to(&rules, &mut game, 14);
    game.set_resource(RED, GOLD, MAX_GAIN - 1);
    end_day(&rules, &mut game);
    assert_eq!(gold(&game)[0], MAX_GAIN);
}

// covers: TWN-TRS-001
#[test]
fn a_neutral_town_s_treasury_pays_nobody() {
    let rules = treasury_rules();
    let mut setup = neutral_town(&rules);
    setup.towns[1].buildings = custom(&[TREASURY_SLOT]);
    let mut game = GameState::new(&rules, &setup, 7).unwrap().endless();
    gains_to(&rules, &mut game, 7);
    game.set_resource(RED, GOLD, 12_345);
    assert_eq!(gains(&end_day(&rules, &mut game)), [(RED, GOLD, 500)]);
}

/// The map slot of the Mystic Pond (the Rampart's 17).
const POND_SLOT: u8 = 17;

/// [`towns_rules`] with a Mystic Pond on map slot 17 in `t:town`'s record (the fixture's Pond draws
/// 1 to 4 of its one resource, gold).
fn pond_rules() -> GameRuleset {
    rules_with("mystic_pond", POND_SLOT, |roles| roles.pond = true)
}

/// Each town's Mystic Pond's week (`h3_towns::Town::pond`), in `TownId` order.
fn ponds(game: &GameState) -> Vec<Option<PondDraw>> {
    let towns = game.towns();
    (0..=u16::MAX)
        .take(towns.len())
        .map(|town| towns.get(TownId::new(town)).and_then(Town::pond))
        .collect()
}

/// The amount of a town's Pond's week, which must be gold.
fn gold_of(pond: Option<PondDraw>) -> u32 {
    let pond = pond.unwrap();
    assert_eq!(pond.resource, GOLD);
    assert!((1..=4).contains(&pond.amount), "{pond:?}");
    u32::from(pond.amount)
}

// covers: TWN-PND-001
#[test]
fn each_pond_pays_its_owner_its_week_s_draw_on_a_week_s_first_day() {
    let rules = pond_rules();
    let mut setup = towns_setup(&rules);
    for town in &mut setup.towns {
        town.buildings = custom(&[POND_SLOT]);
    }
    let mut game = GameState::new(&rules, &setup, 7).unwrap();
    // The first week is empty: no draw at the new game (the original's `town_init`).
    assert_eq!(ponds(&game), [None, None]);
    for day in gains_to(&rules, &mut game, 7) {
        assert_eq!(day, [(RED, GOLD, 500), (BLUE, GOLD, 500)]);
    }
    assert_eq!(ponds(&game), [None, None]);
    // Day 8: each town's week drawn and paid in the day's income, with no visit, beside the
    // hall's gold (batch TWN-7's TWN-7-5).
    let events = end_day(&rules, &mut game);
    let drawn = ponds(&game);
    let [red, blue] = [gold_of(drawn[0]), gold_of(drawn[1])];
    assert_eq!(
        gains(&events),
        [(RED, GOLD, 500 + red), (BLUE, GOLD, 500 + blue)]
    );
    // Shown to its owner alone (TWN-VEW-004), told with the week's views.
    let shown = |player, town: usize| {
        let view = observe(&game, &rules, Viewer::Player(player));
        view.towns[town].buildings.map(|b| b.pond)
    };
    assert_eq!([shown(RED, 0), shown(BLUE, 0)], [Some(drawn[0]), None]);
    assert_eq!(shown(BLUE, 1), Some(drawn[1]));
    let told = |player: PlayerId, at: u16| {
        events.iter().any(|event| {
            matches!(event, GameEvent::TownChanged { player: p, town, buildings: Some(b), .. }
                if *p == player && *town == TownId::new(at) && b.pond == drawn[usize::from(at)])
        })
    };
    assert!(told(RED, 0) && told(BLUE, 1));
    // The week stays drawn and unpaid through days 9 to 14.
    for day in gains_to(&rules, &mut game, 14) {
        assert_eq!(day, [(RED, GOLD, 500), (BLUE, GOLD, 500)]);
        assert_eq!(ponds(&game), drawn);
    }
    // Day 15: a new week drawn and paid.
    let week = gains(&end_day(&rules, &mut game));
    let drawn = ponds(&game);
    let [red, blue] = [gold_of(drawn[0]), gold_of(drawn[1])];
    assert_eq!(week, [(RED, GOLD, 500 + red), (BLUE, GOLD, 500 + blue)]);
}

// covers: TWN-PND-001
#[test]
fn the_ponds_draw_from_the_towns_stream_in_town_order() {
    let rules = pond_rules();
    let mut setup = towns_setup(&rules);
    setup.towns[1].buildings = custom(&[POND_SLOT]);
    // The same seed, the same weeks; a game whose first town also has a Pond draws it first, so
    // the second town's week is the stream's next draws.
    let weeks = |setup: &GameSetup| {
        let mut game = GameState::new(&rules, setup, 7).unwrap();
        gains_to(&rules, &mut game, 8);
        ponds(&game)
    };
    let alone = weeks(&setup);
    assert_eq!(alone[0], None);
    gold_of(alone[1]);
    assert_eq!(weeks(&setup), alone);
    let mut both = setup.clone();
    both.towns[0].buildings = custom(&[POND_SLOT]);
    let both = weeks(&both);
    assert_eq!(
        both[0], alone[1],
        "the first town takes the stream's first draws"
    );
}

// covers: TWN-PND-001
#[test]
fn a_neutral_town_s_pond_draws_its_week_and_pays_nobody() {
    let rules = pond_rules();
    let mut setup = neutral_town(&rules);
    setup.towns[1].buildings = custom(&[POND_SLOT]);
    let mut game = GameState::new(&rules, &setup, 7).unwrap().endless();
    gains_to(&rules, &mut game, 7);
    assert_eq!(gains(&end_day(&rules, &mut game)), [(RED, GOLD, 500)]);
    gold_of(ponds(&game)[1]);
}

// covers: TWN-PND-001, TWN-VEW-004
#[test]
fn a_capture_s_new_owner_sees_the_week_s_draw_paid_from_the_next_week() {
    let rules = pond_rules();
    let mut setup = towns_setup(&rules);
    setup.heroes[0].pos = Pos::new(3, 1, 0);
    setup.towns[1].buildings = custom(&[POND_SLOT]);
    // Blue loses its only town: the game must not end (E10 decision 26).
    let mut game = GameState::new(&rules, &setup, 7).unwrap().endless();
    gains_to(&rules, &mut game, 8);
    let drawn = ponds(&game)[1];
    gold_of(drawn);
    // Red takes blue's undefended town on day 8: it sees the week's draw, kept through the
    // capture; blue no more.
    let step = GameCommand::Adventure(AdventureCommand::MoveHero {
        hero: HeroId::new(0),
        path: [Pos::new(3, 0, 0)].to_vec(),
    });
    play(&rules, &mut game, RED, step);
    assert_eq!(game.adventure().owner(1), Some(RED));
    let pond_of = |player| {
        let view = observe(&game, &rules, Viewer::Player(player));
        view.towns[1].buildings.map(|b| b.pond)
    };
    assert_eq!([pond_of(RED), pond_of(BLUE)], [Some(drawn), None]);
    // Paid to nobody until the next week's first day, then to red.
    for day in gains_to(&rules, &mut game, 14) {
        assert_eq!(day, [(RED, GOLD, 1000)]);
    }
    let week = gains(&end_day(&rules, &mut game));
    assert_eq!(week, [(RED, GOLD, 1000 + gold_of(ponds(&game)[1]))]);
}
