//! What follows the artifacts a step gives (CPU-ART-015): the walk on the object value's fixture
//! with a curse (artifact 7, a ring of −1 morale to its own side, no class drawn) and a whole
//! (artifact 8, a ring) of the two rings 4 and 5, its parts; red's hero with the big army (8 000: a
//! morale more or less moves its value as equipped). The ring positions are 2 and 3.

use h3_adventure::{Guards, Holds, MonsterSetup};
use h3_battle::BattleSide;
use h3_content::{Affects, ArtifactClass, ArtifactTypeId, ContentPack, CreatureTypeId, HeroEffect};
use h3_contracts::{Army, BattleOutcome, BattleResult, HeroOutcome};
use h3_heroes::{ArtifactInstance, ArtifactPlace, Position};

use super::*;
use crate::computer::errand::{self, Errand, Routine, Step};
use crate::computer::shop::Arrange;
use crate::{Actor, Answer, Consent, GameEvent, Manage, MarketAnswer, SkillOffer, apply};

const AT: Pos = Pos::new(1, 0, 0);
const BLUE: PlayerId = PlayerId::new(1);
const FOE: HeroId = HeroId::new(1);
const IMP: CreatureTypeId = CreatureTypeId::from_raw(0);
const RING: u16 = 4;
const OTHER: u16 = 5;
const CURSE: u16 = 7;
const WHOLE: u16 = 8;

fn item(raw: u16) -> ArtifactInstance {
    ArtifactTypeId::from_raw(raw).into()
}

/// The fixture's rules with the curse and the whole, the ring alone of a drawn class; `edit` last.
fn rules_and(edit: impl FnOnce(&mut ContentPack)) -> GameRuleset {
    fixture::rules_edited("t:faithful", |pack| {
        let key = |k: &str| h3_content::ContentKey::parse(k).unwrap();
        let ring = pack.artifacts[usize::from(RING)].clone();
        for artifact in &mut pack.artifacts {
            artifact.class = ArtifactClass::Relic;
        }
        pack.artifacts[usize::from(RING)].class = ArtifactClass::Treasure;
        let mut curse = ring.clone();
        curse.key = key("t:curse");
        curse.class = ArtifactClass::Relic;
        curse.effects = vec![HeroEffect::Morale {
            amount: -1,
            affects: Affects::Own,
        }];
        let mut whole = ring;
        whole.key = key("t:whole");
        whole.class = ArtifactClass::Relic;
        whole.parts = vec![key("t:ring"), key("t:fifth")];
        pack.artifacts.extend([curse, whole]);
        edit(pack);
    })
}

fn rules() -> GameRuleset {
    rules_and(|_| {})
}

/// Red's hero with the big army, wearing `worn` (position, artifact) with `backpack`.
fn equipped(
    rules: &GameRuleset,
    setup: &mut GameSetup,
    (worn, backpack): (&[(usize, u16)], &[u16]),
) {
    setup.heroes[0].army = crate::HeroArmy::Custom(fixture::army(&fixture::BIG));
    setup.heroes[0].details.artifacts = Some(places(rules, worn, backpack));
}

/// The artifacts `worn` by position and in the `backpack`.
fn places(rules: &GameRuleset, worn: &[(usize, u16)], backpack: &[u16]) -> HeroArtifactsSetup {
    let mut places = vec![None; h3_heroes::positions(rules.core()).len()];
    for &(at, raw) in worn {
        places[at] = Some(item(raw));
    }
    HeroArtifactsSetup {
        worn: places,
        backpack: backpack.iter().map(|&raw| item(raw)).collect(),
    }
}

/// `hero`'s rings, worn at positions 2 and 3, and its backpack.
fn rings(state: &GameState, hero: HeroId) -> ([Option<u16>; 2], Vec<u16>) {
    let details = state.hero(hero).unwrap();
    let raw = |item: &ArtifactInstance| item.artifact.raw();
    (
        [2, 3].map(|at: usize| details.worn[at].as_ref().map(raw)),
        details.backpack.iter().map(raw).collect(),
    )
}

/// The hero's worn artifact at `at` shed to the backpack's place `to`.
fn shed(at: usize, to: usize) -> GameCommand {
    let from = (HERO, ArtifactPlace::Worn(Position(at)));
    Step::Artifact(from, (HERO, ArtifactPlace::Backpack(to))).command()
}

fn assemble(at: usize) -> GameCommand {
    GameCommand::Manage(Manage::Assemble {
        hero: HERO,
        at: Position(at),
    })
}

/// What the walk kept in `turn` gives next, driven to its end, each command played: the errand's
/// commands; then the walk is over, a call later, with nothing more to deal with.
fn follow(state: &mut GameState, rules: &GameRuleset, turn: &mut Turn) -> Vec<GameCommand> {
    let mut plans = Plans::default();
    let walk = turn.walk.take().unwrap();
    let Resumed::Errand(mut errand) = call((&*state, rules), (&mut *turn, &mut plans), walk) else {
        assert_eq!(turn.walk, None);
        return Vec::new();
    };
    assert_eq!(kept(turn).held, None);
    let mut commands = Vec::new();
    loop {
        let mut ctx = errand::Ctx {
            state,
            rules,
            player: RED,
            record: &mut turn.record,
            kept: &[],
            fog: SearchFog::Computer,
        };
        let Some(command) = errand.resume(&mut ctx) else {
            break;
        };
        fixture::play(state, rules, command.clone());
        commands.push(command);
    }
    let walk = turn.walk.take().unwrap();
    assert_eq!(
        call((&*state, rules), (&mut *turn, &mut plans), walk),
        Resumed::Over(HERO)
    );
    commands
}

/// Red's hero steps onto `object` at [`AT`], a question answered yes, a battle fought
/// where one starts: the state and red's turn, the walk waiting after its move.
fn stepped(
    rules: &GameRuleset,
    objects: Vec<ObjectSetup>,
    edit: impl FnOnce(&mut GameSetup),
) -> (GameState, Turn) {
    let mut state = fixture::game(rules, objects, edit);
    let (mut turn, mut plans) = (turn(), Plans::default());
    let to = vec![node(AT, STEP, 100)];
    assert_eq!(
        call((&state, rules), (&mut turn, &mut plans), walk(to)),
        moving(&[AT])
    );
    fixture::play(&mut state, rules, fixture::walk(&[AT]));
    while state.decision(RED).is_some() {
        let yes = GameCommand::Answer(Answer::Offer(Consent::Accept));
        fixture::play(&mut state, rules, yes);
    }
    fought(&mut state, rules);
    learned(&mut state, rules);
    (state, turn)
}

/// Red's battle fought to its end, each side's last listed command that leaves no battle.
fn fought(state: &mut GameState, rules: &GameRuleset) {
    for _ in 0..4000 {
        let Some(battle) = state.battle(RED) else {
            return;
        };
        let actor = battle.owner_to_act().map_or(Actor::System, Actor::Player);
        let listed = legal_commands(state, rules, actor);
        let fights = |c: &&GameCommand| !matches!(c, GameCommand::Battle(c) if c.leaves_battle());
        let command = listed.iter().rfind(fights).unwrap().clone();
        apply(state, rules, actor, command, &mut Vec::<GameEvent>::new()).unwrap();
    }
    panic!("the battle did not end");
}

/// A second hero for each player, so that one lost ends no game, blue's in a corner red does not
/// reach: at (0, 11) and (11, 11).
fn spares(rules: &GameRuleset, s: &mut GameSetup) {
    for (n, (x, owner)) in [(0, RED), (11, BLUE)].into_iter().enumerate() {
        let mut hero = s.heroes[1].clone();
        hero.pos = p(x, 11);
        hero.owner = owner;
        hero.hero_type = h3_content::HeroTypeId::from_index(n + 2);
        s.heroes.push(hero);
    }
    let types = 0..rules.core().hero_types().len();
    s.allowed_heroes = types
        .filter_map(h3_content::HeroTypeId::from_index)
        .collect();
    cornered(s);
}

/// The corner's four tiles from (10, 10) closed by rock.
fn cornered(s: &mut GameSetup) {
    for (x, y) in [(9, 9), (10, 9), (11, 9), (9, 10), (9, 11)] {
        s.map.tiles[y * 12 + x].terrain = TerrainId::from_raw(1);
    }
}

/// Red's level-ups answered, as the frame does before it goes on with a walk.
fn learned(state: &mut GameState, rules: &GameRuleset) {
    while state.level_up(RED).is_some() {
        let first = GameCommand::Answer(Answer::LevelUp(SkillOffer::First));
        fixture::play(state, rules, first);
    }
}

/// The outcome of a battle of two heroes that `winner` wins with the big army.
fn won(winner: BattleSide) -> BattleOutcome {
    let kept = Army {
        stacks: fixture::army(&fixture::BIG),
    };
    let none = Army { stacks: vec![] };
    let hero = HeroOutcome {
        mana: 0,
        learned: vec![],
    };
    let survivors = match winner {
        BattleSide::Attacker => [kept, none],
        BattleSide::Defender => [none, kept],
    };
    BattleOutcome {
        result: BattleResult::Victory(winner),
        survivors,
        war_machines: [vec![], vec![]],
        stacks: [vec![], vec![]],
        surrender_cost: None,
        heroes: [Some(hero.clone()), Some(hero)],
        rounds: 1,
    }
}

/// The objects whose visit gives an artifact, the ring (a class drawn: the only treasure), or a
/// scroll: the map's artifacts and scrolls, a sea chest, a survivor, a Pandora's Box.
fn givers(rules: &GameRuleset) -> Vec<ObjectSetup> {
    let holding = |k: &str, holds| ObjectSetup {
        holds,
        ..object(rules, k, AT)
    };
    let scroll = ArtifactInstance::scroll(fixture::SCROLL, fixture::GUST);
    vec![
        holding("t:artifact", Holds::Artifact(item(RING))),
        object(rules, "t:random_art", AT),
        holding("t:scroll_object", Holds::Artifact(scroll)),
        object(rules, "t:sea_chest", AT),
        object(rules, "t:survivor", AT),
        holding("t:box", Holds::Record(Box::new(fixture::box_record()))),
    ]
}

// covers: CPU-ART-015, CPU-ART-013
#[test]
fn each_object_s_gift_is_followed_by_the_hero_s_arrangement() {
    let rules = rules();
    for (n, object) in givers(&rules).into_iter().enumerate() {
        // The curse worn: the ring or the scroll joins it, then the arrangement takes it off.
        let (mut state, mut turn) = stepped(&rules, vec![object.clone()], |s| {
            equipped(&rules, s, (&[(2, CURSE)], &[]));
        });
        let before = state.hero(HERO).unwrap().backpack.len();
        let commands = follow(&mut state, &rules, &mut turn);
        assert_eq!(commands, [shed(2, before)], "{n}");
        // Without it nothing is arranged: no command, the walk over at the same call.
        let (mut state, mut turn) = stepped(&rules, vec![object], |s| {
            equipped(&rules, s, (&[], &[]));
        });
        assert!(kept(&turn).held.is_some());
        assert_eq!(
            follow_none(&mut state, &rules, &mut turn),
            Resumed::Over(HERO)
        );
    }
    // A step that gives none arranges none, whatever the hero wears.
    let (mut state, mut turn) = stepped(&rules, vec![], |s| {
        equipped(&rules, s, (&[(2, CURSE)], &[]));
    });
    assert_eq!(follow(&mut state, &rules, &mut turn), []);
    let garden = vec![object(&rules, "t:garden", AT)];
    let (mut state, mut turn) = stepped(&rules, garden, |s| {
        equipped(&rules, s, (&[(2, CURSE)], &[]));
    });
    assert_eq!(follow(&mut state, &rules, &mut turn), []);
}

/// What the frame does with the walk kept in `turn` when its errand gives nothing: the walk's next
/// call after it (`turn::step`'s `continue`).
fn follow_none(state: &mut GameState, rules: &GameRuleset, turn: &mut Turn) -> Resumed {
    let mut plans = Plans::default();
    let walk = turn.walk.take().unwrap();
    match call((&*state, rules), (&mut *turn, &mut plans), walk) {
        Resumed::Errand(mut errand) => {
            let mut ctx = errand::Ctx {
                state,
                rules,
                player: RED,
                record: &mut turn.record,
                kept: &[],
                fog: SearchFog::Computer,
            };
            assert_eq!(errand.resume(&mut ctx), None);
            let walk = turn.walk.take().unwrap();
            call((&*state, rules), (&mut *turn, &mut plans), walk)
        }
        over => over,
    }
}

// covers: CPU-ART-015
#[test]
fn a_part_given_that_completes_its_combination_is_built_before_the_arrangement() {
    let rules = rules();
    let ring = || ObjectSetup {
        holds: Holds::Artifact(item(RING)),
        ..object(&rules, "t:artifact", AT)
    };
    // The other part worn at 2: the ring goes to 3, the whole built from the highest part's place.
    let (mut state, mut turn) = stepped(&rules, vec![ring()], |s| {
        equipped(&rules, s, (&[(2, OTHER)], &[]));
    });
    assert_eq!(rings(&state, HERO), ([Some(OTHER), Some(RING)], vec![]));
    assert_eq!(follow(&mut state, &rules, &mut turn), [assemble(3)]);
    assert_eq!(rings(&state, HERO), ([Some(WHOLE), None], vec![]));
    // Both rings worn: the ring goes to the backpack, where nothing is built (the original tests
    // an equipped part alone).
    let (mut state, mut turn) = stepped(&rules, vec![ring()], |s| {
        equipped(&rules, s, (&[(2, OTHER), (3, CURSE)], &[]));
    });
    assert_eq!(
        rings(&state, HERO),
        ([Some(OTHER), Some(CURSE)], vec![RING])
    );
    let commands = follow(&mut state, &rules, &mut turn);
    assert_eq!(commands.first(), Some(&shed(3, 1)));
    // Even when the arrangement then puts the ring on and completes the set.
    assert!(!commands.contains(&assemble(3)) && !commands.contains(&assemble(2)));
    // In a ruleset without combinations (RoE's, AB's) nothing is built.
    let plain = rules_and(|pack| pack.artifacts.truncate(usize::from(WHOLE)));
    let (mut state, mut turn) = stepped(&plain, vec![ring()], |s| {
        equipped(&plain, s, (&[(2, OTHER)], &[]));
    });
    assert_eq!(
        follow_none(&mut state, &plain, &mut turn),
        Resumed::Over(HERO)
    );
    assert_eq!(rings(&state, HERO), ([Some(OTHER), Some(RING)], vec![]));
}

// covers: CPU-ART-015
#[test]
fn a_beaten_monster_s_treasure_is_arranged_a_bank_s_and_a_hero_s_only_built() {
    let rules = rules();
    let two = |count| fixture::army(&[(IMP, count)]);
    let worn = [([(2, CURSE)], shed(2, 0)), ([(2, OTHER)], assemble(3))];
    // A monster's treasure and a guarded artifact, its guards' question taken.
    let monster = ObjectSetup {
        monster: Some(MonsterSetup {
            creature: Some(IMP),
            count: 2,
            disposition: 4,
            never_flees: true,
            no_growth: false,
            treasure: vec![],
            artifact: Some(ArtifactTypeId::from_raw(RING)),
        }),
        ..object(&rules, "t:monster", AT)
    };
    let guarded = ObjectSetup {
        guards: Some(Guards {
            army: two(2),
            question: true,
        }),
        holds: Holds::Artifact(item(RING)),
        ..object(&rules, "t:artifact", AT)
    };
    for giver in [monster, guarded] {
        for (worn, command) in worn.clone() {
            let (mut state, mut turn) = stepped(&rules, vec![giver.clone()], |s| {
                equipped(&rules, s, (&worn, &[]));
            });
            assert!(rings(&state, HERO).0.contains(&Some(RING)));
            assert_eq!(follow(&mut state, &rules, &mut turn), [command]);
        }
    }
    // Blue's hero there with the ring: taken by the battle's end, never arranged.
    let foe = |s: &mut GameSetup, worn: &[(usize, u16)]| {
        equipped(&rules, s, (worn, &[]));
        s.heroes[1].pos = AT;
        s.heroes[1].army = crate::HeroArmy::Custom(two(2));
        s.heroes[1].details.artifacts = Some(places(&rules, &[(2, RING)], &[]));
        spares(&rules, s);
    };
    let [(curse, _), (part, build)] = worn;
    for (worn, commands) in [(curse, vec![]), (part, vec![build])] {
        let (mut state, mut turn) = stepped(&rules, vec![], |s| foe(s, &worn));
        assert!(state.adventure().hero(FOE).is_none());
        assert!(rings(&state, HERO).0.contains(&Some(RING)));
        assert_eq!(follow(&mut state, &rules, &mut turn), commands);
    }
    // Which steps are arranged: every object's, but a town's, a bank's, a Black Market's and the
    // War Machine Factory's; no gain to deal with onto a hero of the team.
    let state = fixture::shared(&rules, |s| s.heroes[1].pos = p(1, 0));
    let mut turn = turn();
    let mut plans = Plans::default();
    let mut rng = stream();
    let ctx = Ctx {
        state: &state,
        rules: &rules,
        player: RED,
        turn: &mut turn,
        plans: &mut plans,
        rng: &mut rng,
        fog: SearchFog::Computer,
        digs: &|_| true,
    };
    for (k, (x, y)) in fixture::OBJECTS {
        let never = ["t:bank", "t:black_market", "t:factory"].contains(&k);
        assert_eq!(arranges(&ctx, p(x, y)), Some(!never), "{k}");
    }
    assert_eq!(arranges(&ctx, p(1, 0)), Some(false));
    assert_eq!(arranges(&ctx, p(0, 0)), None);
    assert_eq!(arranges(&ctx, p(11, 11)), Some(true));
}

/// `state` after the end of red's battle with the result `outcome`.
fn settled(
    state: &mut GameState,
    rules: &GameRuleset,
    sides: ([Option<PlayerId>; 2], [Option<HeroId>; 2], Pos),
    outcome: BattleOutcome,
) -> GameState {
    let mut events = Vec::new();
    state.end_battle(rules, sides, None, &outcome, &mut events);
    state.run_rests(rules, &mut events);
    learned(state, rules);
    state.clone()
}

/// The commands `play` gives for red from a new memory until it ends its turn, each played.
fn whole_turn(
    state: &mut GameState,
    rules: &GameRuleset,
    memory: &mut Memory,
    play: Play,
) -> Vec<GameCommand> {
    let mut rng = stream();
    let mut commands = Vec::new();
    while commands.last() != Some(&GameCommand::EndTurn) {
        let command = play(state, rules, RED, memory, &mut rng).unwrap();
        fixture::play(state, rules, command.clone());
        commands.push(command);
        assert!(commands.len() < 40, "{commands:?}");
    }
    commands
}

type Play = fn(&GameState, &GameRuleset, PlayerId, &mut Memory, &mut Rng) -> Option<GameCommand>;

/// The commands that manage artifacts among `commands`.
fn managed(commands: &[GameCommand]) -> Vec<GameCommand> {
    let manages = |c: &&GameCommand| matches!(c, GameCommand::Manage(_));
    commands.iter().filter(manages).cloned().collect()
}

// covers: CPU-ART-015, CPU-TRN-001
#[test]
fn a_turn_through_the_entry_manages_only_what_it_gained_both_variants_alike() {
    let rules = rules();
    let ring = || ObjectSetup {
        holds: Holds::Artifact(item(RING)),
        ..object(&rules, "t:artifact", p(3, 3))
    };
    let play = |entry: Play, worn: &[(usize, u16)]| {
        let mut state = fixture::game(&rules, vec![ring()], |s| {
            equipped(&rules, s, (worn, &[]));
            s.heroes[1].pos = p(11, 11);
            cornered(s);
            // Rock past what red's hero sees: nothing to explore before the ring (CPU-TRN-007).
            for at in (0..144).filter(|at| (at % 12 > 5 || at / 12 > 5) && at % 12 + at / 12 < 20) {
                s.map.tiles[at].terrain = TerrainId::from_raw(1);
            }
        });
        let mut memory = Memory::new();
        let commands = whole_turn(&mut state, &rules, &mut memory, entry);
        assert_eq!(memory.take_census().dropped, 0);
        (managed(&commands), rings(&state, HERO), commands.len())
    };
    for entry in [
        crate::computer::choose as Play,
        crate::computer::choose_fair,
    ] {
        let (none, held, plain) = play(entry, &[]);
        assert_eq!((none, held), (vec![], ([Some(RING), None], vec![])));
        let (shed_it, held, one) = play(entry, &[(2, CURSE)]);
        assert_eq!(shed_it, [shed(2, 0)]);
        assert_eq!(held, ([None, Some(RING)], vec![CURSE]));
        let (built, held, two) = play(entry, &[(2, OTHER)]);
        assert_eq!(built, [assemble(3)]);
        assert_eq!(held, ([Some(WHOLE), None], vec![]));
        // One command more each: nothing else is spent on the gain.
        assert_eq!((one, two), (plain + 1, plain + 1));
    }
}

// covers: CPU-ART-015
#[test]
fn a_combination_completed_in_another_player_s_turn_is_built_at_the_next_turn_s_start() {
    let rules = rules();
    let play = |foe: &[(usize, u16)], winner: BattleSide| {
        let mut state = fixture::game(&rules, vec![], |s| {
            equipped(&rules, s, (&[(2, OTHER)], &[]));
            spares(&rules, s);
            s.heroes[1].pos = p(10, 10);
            s.heroes[1].details.artifacts = Some(places(&rules, foe, &[]));
        });
        let (mut memory, mut rng) = (Memory::new(), stream());
        whole_turn(&mut state, &rules, &mut memory, crate::computer::choose);
        let kept = &memory.today(1).unwrap().held;
        let heroes: Vec<HeroId> = kept.iter().map(|&(hero, _)| hero).collect();
        assert_eq!(heroes, [HERO, HeroId::new(2)]);
        assert!(kept.iter().all(|(_, (_, held))| !held.arranges));
        // Blue's hero attacks red's and one of them leaves the map.
        let sides = ([Some(BLUE), Some(RED)], [Some(FOE), Some(HERO)], p(0, 0));
        let mut state = settled(&mut state, &rules, sides, won(winner));
        let blue = Actor::Player(BLUE);
        let mut events: Vec<GameEvent> = Vec::new();
        apply(&mut state, &rules, blue, GameCommand::EndTurn, &mut events).unwrap();
        let first = crate::computer::choose(&state, &rules, RED, &mut memory, &mut rng);
        managed(&[first.unwrap()])
    };
    // Red's hero takes the ring: the whole built before anything else; nothing completed,
    // nothing built (and nothing arranged: no `ai_artifact_received` in a battle's end).
    let defended = BattleSide::Defender;
    assert_eq!(play(&[(2, RING)], defended), [assemble(3)]);
    assert_eq!(play(&[(2, CURSE)], defended), []);
    // A hero lost has none.
    assert_eq!(play(&[(2, RING)], BattleSide::Attacker), []);
}

// covers: CPU-ART-015
#[test]
fn what_an_ally_s_exchange_put_on_a_hero_in_its_own_turn_builds_nothing() {
    // Blue on red's team, its computer's meetings take and give (`ADV-QUIRK-90`): the ring given to
    // red's hero in blue's turn, by an exchange (no experience with it) or by a battle won.
    let rules = rules();
    let play = |experience: u32| {
        let mut state = fixture::game(&rules, vec![], |s| {
            equipped(&rules, s, (&[(2, OTHER)], &[]));
            spares(&rules, s);
            s.heroes[1].pos = p(10, 10);
            s.players[1].team = s.players[0].team;
        })
        .endless_if_one_team();
        let (mut memory, mut rng) = (Memory::new(), stream());
        whole_turn(&mut state, &rules, &mut memory, crate::computer::choose);
        for gives in [
            h3_heroes::HeroChange::AddArtifact(item(RING)),
            h3_heroes::HeroChange::GainExperience(experience),
        ] {
            state.change_hero(rules.core(), HERO, Some(RED), gives, &mut Vec::new());
        }
        assert_eq!(rings(&state, HERO), ([Some(OTHER), Some(RING)], vec![]));
        let blue = Actor::Player(BLUE);
        let mut events: Vec<GameEvent> = Vec::new();
        apply(&mut state, &rules, blue, GameCommand::EndTurn, &mut events).unwrap();
        let first = crate::computer::choose(&state, &rules, RED, &mut memory, &mut rng);
        managed(&[first.unwrap()])
    };
    assert_eq!(play(0), []);
    assert_eq!(play(500), [assemble(3)]);
}

// covers: CPU-ART-015, CPU-ANS-010
#[test]
fn a_meeting_leaves_the_walk_no_gain_to_deal_with() {
    // As at a gate's other end, where the step's tile is the gate's, not the hero's met: the walk
    // kept the artifacts before it, and the exchange that follows arranges by itself.
    let rules = rules();
    let mut state = fixture::game(&rules, vec![], |s| {
        equipped(&rules, s, (&[], &[]));
        spares(&rules, s);
        s.heroes[2].pos = AT;
    });
    fixture::play(&mut state, &rules, fixture::walk(&[AT]));
    assert!(state.meeting(RED).is_some());
    let mut walking = walk(vec![node(AT, STEP, 100)]);
    walking.held = Some(Held::of(state.hero(HERO).unwrap(), true));
    let mut memory = Memory::new();
    let turn = Turn {
        walk: Some(walking),
        ..turn()
    };
    memory.turn_of(state.day(), |_| turn, |_| true);
    let mut rng = stream();
    assert!(crate::computer::choose(&state, &rules, RED, &mut memory, &mut rng).is_some());
    assert_eq!(memory.today(1).unwrap().walk.as_ref().unwrap().held, None);
}

// covers: CPU-ART-015, CPU-ANS-009
#[test]
fn a_black_market_s_parts_are_built_once_it_is_left_then_arranged_unless_the_backpack_is_full() {
    let rules = rules();
    let play = |spare: usize| {
        let market = vec![object(&rules, "t:black_market", AT)];
        let (mut state, turn) = stepped(&rules, market, |s| {
            let most = usize::from(rules.core().hero_params().unwrap().backpack);
            equipped(&rules, s, (&[(2, OTHER)], &vec![CURSE; most - spare]));
        });
        assert!(state.market(RED).is_some());
        assert_eq!(
            kept(&turn).held.as_ref().map(|held| held.arranges),
            Some(false)
        );
        let mut memory = Memory::new();
        memory.turn_of(state.day(), |_| turn, |_| true);
        let mut rng = stream();
        // Red buys the ring by its own hand: what the purchases choose is CPU-ANS-009's test.
        let gives = h3_heroes::HeroChange::AddArtifact(item(RING));
        state.change_hero(rules.core(), HERO, Some(RED), gives, &mut Vec::new());
        let command = crate::computer::choose(&state, &rules, RED, &mut memory, &mut rng).unwrap();
        let leave = GameCommand::Answer(Answer::Market(MarketAnswer::Leave));
        assert_eq!(command, leave);
        fixture::play(&mut state, &rules, command);
        assert_eq!(memory.today(1).unwrap().walk.as_ref().unwrap().held, None);
        let errand = memory.today(1).unwrap().errand.clone().unwrap();
        (errand, state, memory)
    };
    let (errand, ..) = play(2);
    let arrange = |arranges| Errand {
        queue: vec![Step::Assemble(HERO, Position(3))],
        routine: Routine::Arrange(Arrange::new(HERO, arranges)),
    };
    assert_eq!(errand, arrange(true));
    let (errand, ..) = play(0);
    assert_eq!(errand, arrange(false));
}
