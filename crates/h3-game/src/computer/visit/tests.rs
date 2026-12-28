//! Tests of the town visit (E31 T3e) on the build fixture (`build::tests::rules_with`: the gold
//! (resource 0) and the wood (1), the imp worth 10 and 10 gold, the gog worth 40 and 10 gold and 3
//! wood; `t:town`'s buildings with the original's ids: the halls, the three guilds (13 to 15: the
//! original's 0 to 2), the imps' and the gogs' dwellings (7, 8: 30, 31), the University (16, map
//! slot 22, `t:wits` for 2 000 gold)) with the gogs' dwelling at 1 000 gold, the second guild at
//! 1 000 gold, the cart costing 300 gold as the war machine of the core's artifact 4 (the
//! original's Ballista), a Blacksmith (the original's 16, map slot 16, 1 000 gold) selling it and
//! the core's skills padded to eight (the eighth the original's Wisdom). Red
//! (a computer) holds T0 at (1, 1) with its hero on the entrance; blue (human) T1. Each visit is
//! driven to its end with its errand's encoding read back after every call.

use alloc::vec;
use alloc::vec::Vec;

use h3_adventure::Pos;
use h3_content::{ArtifactClass, ContentPack, CreatureTypeId};
use h3_contracts::ArmyStack;
use h3_heroes::ArtifactPlace;
use h3_kernel::arith::SignedX87;
use h3_towns::{
    BuildingDef, BuildingRoles, GarrisonCreature, GarrisonStack, TownCommand, TownPack,
};

use super::*;
use crate::computer::build::tests::{b, even, on_day, players, rules_with as build_rules};
use crate::computer::errand::{At, Bar, Errand, Routine};
use crate::computer::memory::Reader;
use crate::computer::start::Record;
use crate::computer::towns::tests::built;
use crate::computer::trades::tests::{RED, T0, run};
use crate::tests::key;
use crate::{GameCommand, GameRuleset, GameSetup, GameState, HeroArmy};

const HERO: HeroId = HeroId::new(0);
const ENTRANCE: Pos = Pos::new(1, 1, 0);
const IMP: CreatureTypeId = CreatureTypeId::from_raw(0);
const GOG: CreatureTypeId = CreatureTypeId::from_raw(1);
const T1: TownId = TownId::new(1);
const ELF: CreatureTypeId = CreatureTypeId::from_raw(3);

/// A list of stacks: the slot, the creature, the count.
type Stacks<'s> = &'s [(u8, CreatureTypeId, u32)];

/// The fixture's rules (see the module's doc).
fn rules() -> GameRuleset {
    rules_and(|_, _| {})
}

/// The fixture's rules with `more` made to the packs after its own edits.
fn rules_and(more: impl FnOnce(&mut ContentPack, &mut TownPack)) -> GameRuleset {
    build_rules(|core, towns| {
        let cart = core.creatures.iter_mut().find(|c| c.key == key("t:cart"));
        cart.unwrap().info.cost = vec![(key("t:gold"), 300)];
        core.artifacts[4].war_machine = Some(key("t:cart"));
        let ballista = core.artifacts[4].key.clone();
        for at in core.skills.len()..8 {
            let skill = h3_content::SecondarySkillDef {
                key: key(&alloc::format!("t:skill{at}")),
                ..core.skills[0].clone()
            };
            core.skills.push(skill);
        }
        let record = &mut towns.towns[0];
        record.buildings[8].cost = vec![(key("t:gold"), 1000)];
        record.buildings[14].cost = vec![(key("t:gold"), 1000)];
        record.buildings.push(BuildingDef {
            key: "smith".into(),
            name: "Blacksmith".into(),
            slot: Some(16),
            original_id: Some(16),
            supersedes: vec![],
            forbidden_with: None,
            auto_with: vec![],
            requires: vec![],
            cost: vec![(key("t:gold"), 1000)],
            roles: BuildingRoles::default(),
            war_machine: Some(ballista),
        });
        more(core, towns);
    })
}

/// The Blacksmith's building (the last added).
fn smith(rules: &GameRuleset) -> BuildingId {
    rules.towns().towns()[0]
        .building_by_original_id(16)
        .unwrap()
}

/// `list` as the game's stacks.
fn stacks(list: Stacks<'_>) -> Vec<ArmyStack> {
    list.iter()
        .map(|&(slot, creature, count)| ArmyStack {
            slot,
            creature,
            count,
        })
        .collect()
}

/// The game on day 1 at `difficulty`, red given `gold` and `wood`, T0 built by its map `slots`,
/// red's hero on its entrance with `army`, T0's garrison `garrison`, `edit` made after.
fn game(
    rules: &GameRuleset,
    (gold, wood, difficulty): (u32, u32, u8),
    (slots, army, garrison): (&[u8], Stacks<'_>, Stacks<'_>),
    edit: impl FnOnce(&mut GameSetup),
) -> GameState {
    on_day(rules, 1, (gold, wood), |s| {
        players(difficulty)(s);
        s.towns[0].buildings = built(slots);
        s.heroes[0].pos = ENTRANCE;
        s.heroes[0].army = HeroArmy::Custom(stacks(army));
        let stacks = garrison
            .iter()
            .map(|&(slot, creature, count)| GarrisonStack {
                slot,
                creature: GarrisonCreature::Creature(creature),
                count,
            });
        s.towns[0].garrison = Some(stacks.collect());
        edit(s);
    })
}

/// The visit of T0 by red's hero (with points left when `moves`) on `state` with `record`, driven
/// to its end, each command applied and the errand's encoding read back after each call: the
/// commands.
fn visit(
    state: &mut GameState,
    rules: &GameRuleset,
    record: &mut Record,
    moves: bool,
) -> Vec<GameCommand> {
    drive(state, rules, record, Visit::new(HERO, T0, (moves, false)))
}

/// `visit` on `state` with `record` driven to its end as [`visit`]'s: the commands.
fn drive(
    state: &mut GameState,
    rules: &GameRuleset,
    record: &mut Record,
    visit: Visit,
) -> Vec<GameCommand> {
    drive_in(SearchFog::Computer, (state, rules), record, visit)
}

/// [`drive`] in the variant whose fog is `fog`.
fn drive_in(
    fog: SearchFog,
    (state, rules): (&mut GameState, &GameRuleset),
    record: &mut Record,
    visit: Visit,
) -> Vec<GameCommand> {
    let mut errand = Errand::of(Routine::Visit(visit));
    let mut commands = Vec::new();
    loop {
        let mut ctx = Ctx {
            state,
            rules,
            player: RED,
            record: &mut *record,
            kept: &[],
            fog,
        };
        let Some(command) = errand.resume(&mut ctx) else {
            return commands;
        };
        let mut bytes = Vec::new();
        errand.encode(&mut bytes);
        assert_eq!(Errand::decode(&mut Reader(&bytes)), Some(errand.clone()));
        for end in 0..bytes.len() {
            assert_eq!(Errand::decode(&mut Reader(&bytes[..end])), None, "{end}");
        }
        run(state, rules, command.clone());
        commands.push(command);
        assert!(commands.len() < 40, "{commands:?}");
    }
}

/// The hero's slot `at`.
const fn h(at: u8) -> At {
    At(Bar::Hero(HERO), at)
}

/// The garrison's slot `at`.
const fn g(at: u8) -> At {
    At(Bar::Garrison(T0), at)
}

/// A town command at T0.
fn town(command: TownCommand) -> GameCommand {
    GameCommand::Town(command)
}

/// Whether `commands` build `building` at T0.
fn builds(commands: &[GameCommand], building: BuildingId) -> bool {
    commands.contains(&Step::Build(T0, building).command())
}

// covers: CPU-TWN-016, CPU-TWN-017, CPU-TWN-019, CPU-TWN-021, CPU-ARM-009
#[test]
fn a_visit_exchanges_recruits_builds_its_dwelling_and_ends_in_the_opening() {
    // The garrison's lone 3 gogs swap with the hero's 2 imps (forced, the imps back into the slot
    // they leave), then one imp of the 2 is split off into the hero's empty slot 0 (all but one);
    // the formation puts the slower gogs first. The recruits' run buys the 15 imps (costs not
    // weighed) into the garrison's imp and splits them onto the hero's imp. Of the base dwellings
    // buildable now the gogs' (1 000 gold) is built and its 8 gogs' second run buys 6 (the wood's
    // 20 pays 6). A weak caster buys no second guild level; the book; the Blacksmith waits for the
    // town's mark (the dwelling's); the University's `t:wits`, then, lacking no skill, leaving;
    // the opening.
    let rules = rules();
    let army = [(1, IMP, 2)];
    let mut state = game(
        &rules,
        (9_000, 20, 1),
        (&[0, 22, 30], &army, &[(0, GOG, 3)]),
        |_| {},
    );
    let commands = visit(&mut state, &rules, &mut even(), true);
    let expected = [
        Step::Move(g(0), h(1)),
        Step::Split(g(0), h(0), 1),
        Step::Move(h(1), h(0)),
        Step::Recruit(T0, b(7)),
        Step::Buy(IMP, 15),
        Step::Split(g(0), h(1), 16),
        Step::Build(T0, b(8)),
        Step::Recruit(T0, b(8)),
        Step::Buy(GOG, 6),
        Step::Move(g(1), h(0)),
        Step::Book(T0),
        Step::University(T0, HERO),
        Step::Learn(0),
        Step::Graduate,
        Step::Open(T0),
    ];
    assert_eq!(commands, expected.map(Step::command));
    let hero = state.adventure().hero(HERO).unwrap();
    assert_eq!(
        hero.army,
        stacks(&[(0, GOG, 9), (1, IMP, 16)]),
        "{:?}",
        hero.army
    );
    // Without points the hero buys only what any town sells: the book, the University (`t:wits`
    // learned already, nothing), the opening.
    let commands = visit(&mut state, &rules, &mut even(), false);
    assert_eq!(commands, [town(TownCommand::Open { town: T0 })]);
}

// covers: CPU-TWN-017
#[test]
fn the_visits_dwelling_waits_for_the_towns_mark_its_cost_and_on_easy_for_a_human() {
    let rules = rules();
    let gogs_dwelling = |gold, difficulty, edit: fn(&mut GameSetup), mark: bool| {
        let parts = (&[0, 22, 30][..], &[(0, IMP, 2)][..], &[][..]);
        let mut state = game(&rules, (gold, 20, difficulty), parts, edit);
        if mark {
            run(&mut state, &rules, Step::Build(T0, smith(&rules)).command());
        }
        builds(&visit(&mut state, &rules, &mut even(), true), b(8))
    };
    assert!(gogs_dwelling(9_000, 1, |_| {}, false));
    // The town built in today (the Blacksmith); gold short of its 1 000.
    assert!(!gogs_dwelling(9_000, 1, |_| {}, true));
    assert!(!gogs_dwelling(1_100, 1, |_| {}, false));
    // On Easy a computer-only team builds none, one with a human does.
    assert!(!gogs_dwelling(9_000, 0, |_| {}, false));
    assert!(gogs_dwelling(
        9_000,
        0,
        |s| s.players[0].human = true,
        false
    ));
}

// covers: CPU-TWN-018
#[test]
fn the_guild_buys_its_next_level_for_a_caster_or_a_first_level_and_waits_for_a_higher_guild() {
    let rules = rules();
    let caster = |s: &mut GameSetup| s.heroes[0].details.primary = Some([1, 1, 3, 3]);
    let guild = |gold, (slots, edit): (&[u8], fn(&mut GameSetup)), record: Record| {
        let parts = (slots, &[(0, GOG, 1)][..], &[][..]);
        let mut state = game(&rules, (gold, 100, 1), parts, edit);
        let mut record = record;
        visit(&mut state, &rules, &mut record, true)
    };
    let [first, second, third] = [b(13), b(14), b(15)];
    // No guild: a weak caster buys the first level, then the book it now sells.
    let commands = guild(9_000, (&[22, 30, 31], |_| {}), even());
    assert!(builds(&commands, first));
    assert!(commands.contains(&Step::Book(T0).command()));
    // The second level: none for a weak caster; a caster's (1 000 gold) paid with the wood's
    // trades at the town's Marketplace when the gold is short (the means' wood above its demand:
    // a surplus to sell).
    assert!(!builds(
        &guild(9_000, (&[0, 22, 30, 31], |_| {}), even()),
        second
    ));
    let surplus = Record {
        means: vec![1_000, 100],
        ..even()
    };
    let paid = guild(900, (&[0, 14, 22, 30, 31], caster), surplus);
    assert!(builds(&paid, second), "{paid:#?}");
    assert!(paid.iter().any(|c| matches!(c, GameCommand::Answer(_))));
    // The third: past a hero's levels without Wisdom; with Basic Wisdom bought.
    assert!(!builds(
        &guild(9_000, (&[0, 1, 22, 30, 31], caster), even()),
        third
    ));
    let wise = |s: &mut GameSetup| {
        s.heroes[0].details.primary = Some([1, 1, 3, 3]);
        s.heroes[0].details.skills = Some(vec![(WISDOM, 1)]);
    };
    assert!(builds(
        &guild(9_000, (&[0, 1, 22, 30, 31], wise), even()),
        third
    ));
    // Red's T1 with the first level and the second buyable: T0's first waits while the means fall
    // short of the demand in the first or the third resource (wood and ore in the original).
    let both = |s: &mut GameSetup| {
        s.map.objects[1].owner = Some(RED);
        s.towns[1].buildings = built(&[0, 15, 30]);
    };
    let short = Record {
        means: vec![999, 10],
        ..even()
    };
    assert!(!builds(&guild(9_000, (&[22, 30, 31], both), short), first));
    assert!(builds(&guild(9_000, (&[22, 30, 31], both), even()), first));
}

// covers: CPU-TWN-020
#[test]
fn the_war_machine_is_bought_above_easy_its_smith_first_unless_the_hero_carries_it() {
    let rules = rules();
    let smith = smith(&rules);
    let machine = Step::Machine(T0, smith).command();
    let at = |difficulty, slots: &[u8]| {
        let parts = (slots, &[(0, GOG, 2)][..], &[][..]);
        game(&rules, (9_000, 20, difficulty), parts, |_| {})
    };
    // Its smith standing: the machine; carried, none at the next visit.
    let mut state = at(1, &[16, 30, 31]);
    let commands = visit(&mut state, &rules, &mut even(), true);
    assert!(commands.contains(&machine));
    assert!(!visit(&mut state, &rules, &mut even(), true).contains(&machine));
    // Missing: the smith built first; on Easy neither.
    let mut state = at(1, &[0, 30, 31]);
    let commands = visit(&mut state, &rules, &mut even(), true);
    let built_first = [Step::Build(T0, smith).command(), machine.clone()];
    assert!(commands.windows(2).any(|pair| pair == built_first));
    let mut state = at(0, &[16, 30, 31]);
    assert!(!visit(&mut state, &rules, &mut even(), true).contains(&machine));
    // The machine's 300 covered, the smith's 1 000 not (the recruits' 150 and the book's 500 out
    // of 1 000): neither.
    let parts = (&[0, 30, 31][..], &[(0, GOG, 2)][..], &[][..]);
    let mut state = game(&rules, (1_000, 0, 1), parts, |_| {});
    let commands = visit(&mut state, &rules, &mut even(), true);
    assert!(commands.contains(&Step::Book(T0).command()));
    assert!(!builds(&commands, smith) && !commands.contains(&machine));
}

// covers: CPU-TWN-016
#[test]
fn a_visit_ends_at_once_for_a_hero_off_the_map_and_has_one_encoding_per_stage() {
    let rules = rules();
    let mut state = game(&rules, (9_000, 20, 1), (&[0], &[(0, IMP, 1)], &[]), |_| {});
    let mut gone = Visit::new(HeroId::new(9), T0, (true, false));
    let mut ctx = Ctx {
        state: &mut state,
        rules: &rules,
        player: RED,
        record: &mut even(),
        kept: &[],
        fog: SearchFog::Computer,
    };
    let mut queue = Vec::new();
    assert!(!gone.next(&mut ctx, &mut queue));
    assert!(queue.is_empty());
    let purchase = |after| Purchase {
        building: b(14),
        cost: vec![1000, 0],
        after,
    };
    let stages = [
        Stage::Start,
        Stage::Owner,
        Stage::Merge,
        Stage::Reset,
        Stage::Dwelling,
        Stage::Grow,
        Stage::Guild,
        Stage::Buy(purchase(After::Smith(1))),
        Stage::Buy(purchase(After::Book)),
        Stage::Buy(purchase(After::Stock)),
        Stage::Buy(purchase(After::Merchants)),
        Stage::Book,
        Stage::Upgrades(17),
        Stage::Bonus,
        Stage::Merchants,
        Stage::Stock,
        Stage::Received,
        Stage::Given(HeroId::new(0x0302)),
        Stage::Returned(HeroId::new(0x0302)),
        Stage::Smith(1),
        Stage::Machine(0, b(17)),
        Stage::University,
        Stage::Learning,
        Stage::Open,
        Stage::Over,
    ];
    for stage in stages {
        let visit = Visit {
            stage,
            ..Visit::new(HERO, T1, (false, true))
        };
        let mut bytes = Vec::new();
        visit.encode(&mut bytes);
        assert_eq!(Visit::decode(&mut Reader(&bytes)), Some(visit.clone()));
        for end in 0..bytes.len() {
            assert_eq!(Visit::decode(&mut Reader(&bytes[..end])), None, "{end}");
        }
    }
    // A stage's tag past the last, a building past a record's most.
    let mut bytes = Vec::new();
    Visit::new(HERO, T1, (true, false)).encode(&mut bytes);
    bytes[6] = 27;
    assert_eq!(Visit::decode(&mut Reader(&bytes)), None);
    let mut machine = Vec::new();
    Visit {
        stage: Stage::Machine(0, b(17)),
        ..Visit::new(HERO, T1, (true, false))
    }
    .encode(&mut machine);
    machine[8] = 0xFF;
    assert_eq!(Visit::decode(&mut Reader(&machine)), None);
}

/// The fixture with T0 a Tower (the original's town 2: two factions before `t:town`), its
/// building 11 (the original's 17, 2 000 gold and 2 wood) the Artifact Merchants; the merchants'
/// stock two treasures and a major: of the core's 130 artifacts (the original's ids) 12 (code 0
/// with 9: a ring worth 9 / 40 of the army's value as a candidate) of `cost` gold and 7 (no cost)
/// the only treasures, the rest relics without a cost (the major's draw falls back to any class);
/// `more` made after.
fn tower_rules(cost: u32, more: impl FnOnce(&mut ContentPack)) -> GameRuleset {
    rules_and(|core, towns| {
        for k in ["t:f0", "t:f1"] {
            let mut faction = core.factions[0].clone();
            faction.key = key(k);
            core.factions.insert(0, faction);
        }
        towns.towns[0].buildings[11].roles.artifact_merchants = true;
        let params = towns.params.as_mut().unwrap();
        params.merchants_stock = vec![
            ArtifactClass::Treasure,
            ArtifactClass::Treasure,
            ArtifactClass::Major,
        ];
        for artifact in &mut core.artifacts {
            artifact.class = ArtifactClass::Relic;
        }
        core.artifacts[7].class = ArtifactClass::Treasure;
        core.artifacts[12].class = ArtifactClass::Treasure;
        core.artifacts[12].cost = vec![(key("t:gold"), cost)];
        more(core);
    })
}

/// The gold, the core's first resource.
const GOLD: ResourceId = ResourceId::from_raw(0);

/// The map slots of the Tower's Village Hall, Marketplace, Artifact Merchants and both dwellings.
const MERCHANTS_BUILT: [u8; 5] = [0, 14, 21, 30, 31];
/// The stock's ring (`ring_entry`'s).
const RING: ArtifactTypeId = ArtifactTypeId::from_raw(12);

/// Whether `commands` hold `part` in a row.
fn in_a_row(commands: &[GameCommand], part: &[Step]) -> bool {
    let part: Vec<GameCommand> = part.iter().map(|&step| step.command()).collect();
    commands.windows(part.len()).any(|window| window == part)
}

/// The ring 12's entry in the Artifact Merchants' stock as the build drew it (the setup stream's
/// last draws, which red's kind, drawn before them, moves: GAM-SET-005, E31 T5h).
fn ring_entry(state: &GameState) -> u8 {
    let stock = state.adventure().merchants_stock();
    let ring = |a: &Option<ArtifactTypeId>| a.is_some_and(|a| a.raw() == 12);
    u8::try_from(stock.iter().position(ring).unwrap()).unwrap()
}

/// Red's hero's worn artifacts' raw ids.
fn worn_raws(state: &GameState) -> Vec<u16> {
    let details = state.hero(HERO).unwrap();
    details
        .worn
        .iter()
        .flatten()
        .map(|i| i.artifact.raw())
        .collect()
}

// covers: CPU-TWN-022, CPU-TWN-023, CPU-ART-013
#[test]
fn a_towers_merchants_sell_the_best_entry_the_treasury_pays_at_the_humans_price() {
    // The ring 12 at 10 gold costs 100 gold at one Marketplace (in wood 1, weighed 250): its net
    // to the 250 gogs' hero 2 250 less 100; the treasure 7 and the major's relic have no price. Bought in the window opened for it, then none left: the window left; the ring worn
    // at its first ring position by the purchase, nothing to arrange.
    let rules = tower_rules(10, |_| {});
    let army = [(0, GOG, 250)];
    let mut state = game(
        &rules,
        (9_000, 20, 1),
        (&MERCHANTS_BUILT, &army, &[]),
        |_| {},
    );
    let ring = ring_entry(&state);
    let commands = visit(&mut state, &rules, &mut even(), true);
    let window = [Step::Market(T0), Step::Purchase(ring, GOLD), Step::Leave];
    assert!(in_a_row(&commands, &window), "{commands:?}");
    assert!(worn_raws(&state).contains(&12));
    assert_eq!(state.adventure().merchants_stock()[usize::from(ring)], None);
    // Both rings worn with a morale of −1 each (artifacts 20 and 21: two of one artifact count
    // once): the ring bought goes to the backpack, then the arrangement sheds both (the stacks'
    // morale −1, then 0, then 1) and puts nothing on (the ring 12 is worth no more counted).
    let harmful = tower_rules(10, |core| {
        for at in [20, 21] {
            core.artifacts[at].effects = vec![h3_content::HeroEffect::Morale {
                amount: -1,
                affects: h3_content::Affects::Own,
            }];
        }
    });
    let mut state = game(
        &harmful,
        (9_000, 20, 1),
        (&MERCHANTS_BUILT, &army, &[]),
        |s| {
            let mut worn = vec![None; h3_heroes::positions(harmful.core()).len()];
            worn[2] = Some(ArtifactTypeId::from_raw(20).into());
            worn[3] = Some(ArtifactTypeId::from_raw(21).into());
            s.heroes[0].details.artifacts = Some(crate::HeroArtifactsSetup {
                worn,
                backpack: vec![],
            });
        },
    );
    let ring = ring_entry(&state);
    let commands = visit(&mut state, &harmful, &mut even(), true);
    let shed = |at: usize, to: usize| {
        Step::Artifact(
            (HERO, ArtifactPlace::Worn(h3_heroes::Position(at))),
            (HERO, ArtifactPlace::Backpack(to)),
        )
    };
    let arranged = [
        Step::Purchase(ring, GOLD),
        Step::Leave,
        shed(2, 1),
        shed(3, 2),
    ];
    assert!(in_a_row(&commands, &arranged), "{commands:?}");
    assert!(
        worn_raws(&state)
            .iter()
            .all(|&raw| ![12, 20, 21].contains(&raw))
    );
    // A full backpack: nothing bought, no window.
    let most = usize::from(rules.core().hero_params().unwrap().backpack);
    let mut state = game(
        &rules,
        (9_000, 20, 1),
        (&MERCHANTS_BUILT, &army, &[]),
        |s| {
            s.heroes[0].details.artifacts = Some(crate::HeroArtifactsSetup {
                worn: vec![None; h3_heroes::positions(rules.core()).len()],
                backpack: vec![ArtifactTypeId::from_raw(7).into(); most],
            });
        },
    );
    let commands = visit(&mut state, &rules, &mut even(), true);
    assert!(!commands.contains(&Step::Market(T0).command()));
    // Worth less than its price (10 000 gold for 2 250): not bought.
    let rules = tower_rules(1_000, |_| {});
    let mut state = game(
        &rules,
        (19_000, 20, 1),
        (&MERCHANTS_BUILT, &army, &[]),
        |_| {},
    );
    let commands = visit(&mut state, &rules, &mut even(), true);
    assert!(!commands.contains(&Step::Market(T0).command()));
}

// covers: CPU-TWN-023, CPU-ART-015
#[test]
fn a_part_bought_from_the_merchants_is_built_at_once_and_the_window_opened_again() {
    // The ring 12 completes the ring 20 with the ring 11 worn; the ring 10, worth less (4 points of
    // Attack and Defense for 9), is bought after it: the window left for the build and opened again,
    // the ring 10 worn at the third ring position (the build leaves one free, one locked).
    let rules = tower_rules(10, |core| {
        let parts = [11, 12].map(|n: usize| core.artifacts[n].key.clone());
        core.artifacts[20].parts = parts.into();
        core.artifact_slots[2].count = 3;
        core.artifacts[7].class = ArtifactClass::Relic;
        core.artifacts[10].class = ArtifactClass::Treasure;
        core.artifacts[10].cost = vec![(key("t:gold"), 11)];
    });
    let mut state = game(
        &rules,
        (9_000, 20, 1),
        (&MERCHANTS_BUILT, &[(0, GOG, 250)], &[]),
        |s| {
            let mut worn = vec![None; h3_heroes::positions(rules.core()).len()];
            worn[2] = Some(ArtifactTypeId::from_raw(11).into());
            s.heroes[0].details.artifacts = Some(crate::HeroArtifactsSetup {
                worn,
                backpack: vec![],
            });
        },
    );
    let ring = ring_entry(&state);
    let stock = state.adventure().merchants_stock();
    let other = stock.iter().position(|a| a.is_some_and(|a| a.raw() == 10));
    let other = u8::try_from(other.unwrap()).unwrap();
    let commands = visit(&mut state, &rules, &mut even(), true);
    let window = [
        Step::Market(T0),
        Step::Purchase(ring, GOLD),
        Step::Leave,
        Step::Assemble(HERO, h3_heroes::Position(3)),
        Step::Market(T0),
        Step::Purchase(other, GOLD),
        Step::Leave,
    ];
    assert!(in_a_row(&commands, &window), "{commands:?}");
    let worn = worn_raws(&state);
    assert!(worn.contains(&20) && worn.contains(&10), "{worn:?}");
    assert!(!worn.contains(&11) && !worn.contains(&12), "{worn:?}");
}

// covers: CPU-TWN-022, CPU-TWN-023
#[test]
fn a_tower_builds_its_merchants_when_the_stock_is_worth_their_weighed_cost() {
    // The merchants cost 2 000 gold and 2 wood, weighed 2 500; the ring's net 300 gogs × 40 ×
    // 9 / 40 = 2 700 less 100 reaches it: built (no trade: the treasury pays), then the ring
    // bought; 250 gogs (2 150) do not.
    let rules = tower_rules(10, |_| {});
    let built = [0, 14, 30, 31];
    let mut state = game(
        &rules,
        (9_000, 20, 1),
        (&built, &[(0, GOG, 300)], &[]),
        |_| {},
    );
    let ring = ring_entry(&state);
    let commands = visit(&mut state, &rules, &mut even(), true);
    let bought = [
        Step::Build(T0, b(11)),
        Step::Market(T0),
        Step::Purchase(ring, GOLD),
        Step::Leave,
    ];
    assert!(in_a_row(&commands, &bought), "{commands:?}");
    let mut state = game(
        &rules,
        (9_000, 20, 1),
        (&built, &[(0, GOG, 250)], &[]),
        |_| {},
    );
    let commands = visit(&mut state, &rules, &mut even(), true);
    assert!(!builds(&commands, b(11)));
    // The treasury short of their cost: not built.
    let mut state = game(
        &rules,
        (1_900, 20, 1),
        (&built, &[(0, GOG, 300)], &[]),
        |_| {},
    );
    let commands = visit(&mut state, &rules, &mut even(), true);
    assert!(!builds(&commands, b(11)));
}

/// The visit of T0 by red's hero as the fair variant plays it (CPU-TRN-007): each call on red's
/// world of `state`, what its window shows kept in `record` first (`stock::look`, as
/// `choose_fair`), each command applied to the game, to its end: the commands.
fn fair_visit(state: &mut GameState, rules: &GameRuleset, record: &mut Record) -> Vec<GameCommand> {
    let mut errand = Errand::of(Routine::Visit(Visit::new(HERO, T0, (true, false))));
    let mut commands = Vec::new();
    loop {
        let world = state.world(rules, RED, crate::tests::world::WORLD_SEED);
        stock::look(&world, rules, RED, &mut record.seen);
        let mut ctx = Ctx {
            state: &world,
            rules,
            player: RED,
            record,
            kept: &[],
            fog: SearchFog::Computer,
        };
        let Some(command) = errand.resume(&mut ctx) else {
            return commands;
        };
        run(state, rules, command.clone());
        commands.push(command);
        assert!(commands.len() < 40, "{commands:?}");
    }
}

/// How many of `commands` are `step`'s.
fn times(commands: &[GameCommand], step: Step) -> usize {
    commands.iter().filter(|&c| *c == step.command()).count()
}

// covers: CPU-TWN-029
#[test]
fn a_fair_visit_opens_the_merchants_window_and_buys_from_what_it_shows() {
    let rules = tower_rules(10, |_| {});
    let army = [(0, GOG, 250)];
    let begin = |gold, edit: &dyn Fn(&mut GameSetup)| {
        let slots = (&MERCHANTS_BUILT[..], &army[..], &[][..]);
        game(&rules, (gold, 20, 1), slots, |s| edit(s))
    };
    // The faithful visit's commands: the window opened, the ring bought, the window left.
    let mut state = begin(9_000, &|_| {});
    let mut faithful = state.clone();
    let ring = ring_entry(&state);
    let mut record = even();
    let commands = fair_visit(&mut state, &rules, &mut record);
    let window = [Step::Market(T0), Step::Purchase(ring, GOLD), Step::Leave];
    assert!(in_a_row(&commands, &window), "{commands:?}");
    assert_eq!(
        commands,
        visit(&mut faithful, &rules, &mut even(), true),
        "the faithful visit's"
    );
    // The ring sold out: its buyer knows what it left and opens no window again.
    assert_eq!(state.adventure().merchants_stock()[usize::from(ring)], None);
    let left = record.seen.merchants().unwrap().to_vec();
    assert!(!left.contains(&RING));
    let commands = fair_visit(&mut state, &rules, &mut record);
    assert_eq!(times(&commands, Step::Market(T0)), 0);
    // A player that never looked opens it once (another ring would be worth its price): nothing
    // worth buying in it, left, and the visit goes on to its end. However often it comes back, it
    // opens no window for what it saw is not there (the duel's 41 windows a day before this was
    // kept, E31 T7d).
    let mut record = even();
    let commands = fair_visit(&mut state, &rules, &mut record);
    assert!(in_a_row(&commands, &[Step::Market(T0), Step::Leave]));
    assert_eq!(times(&commands, Step::Market(T0)), 1);
    assert_eq!(commands.last(), Some(&Step::Open(T0).command()));
    assert_eq!(record.seen.merchants(), Some(&left[..]));
    for _ in 0..3 {
        let commands = fair_visit(&mut state, &rules, &mut record);
        assert_eq!(times(&commands, Step::Market(T0)), 0, "{commands:?}");
    }
    // It remembers a ring that another bought since: one window that shows it gone, no second.
    record.seen.see_merchants(vec![RING]);
    let commands = fair_visit(&mut state, &rules, &mut record);
    assert_eq!(times(&commands, Step::Market(T0)), 1);
    let commands = fair_visit(&mut state, &rules, &mut record);
    assert_eq!(times(&commands, Step::Market(T0)), 0);
    // What no artifact of the stock's classes could give is not looked for: a treasury that pays
    // for none (the ring at 100 gold or a wood), a full backpack.
    let most = usize::from(rules.core().hero_params().unwrap().backpack);
    let mut poor = begin(90, &|_| {});
    poor.set_resource(RED, ResourceId::from_raw(1), 0);
    let mut full = begin(9_000, &|s| {
        s.heroes[0].details.artifacts = Some(crate::HeroArtifactsSetup {
            worn: vec![None; h3_heroes::positions(rules.core()).len()],
            backpack: vec![ArtifactTypeId::from_raw(7).into(); most],
        });
    });
    for state in [&mut poor, &mut full] {
        let commands = fair_visit(state, &rules, &mut even());
        assert_eq!(times(&commands, Step::Market(T0)), 0, "{commands:?}");
    }
}

// covers: CPU-TWN-029
#[test]
fn a_fair_visit_opens_no_window_that_shows_no_stock() {
    // Without the merchants standing the town's market window (its Marketplace's) has no stock to
    // show.
    let rules = tower_rules(10, |_| {});
    let state = game(
        &rules,
        (9_000, 20, 1),
        (&MERCHANTS_BUILT, &[(0, GOG, 250)], &[]),
        |_| {},
    );
    let mut record = even();
    let ctx = Ctx {
        state: &state,
        rules: &rules,
        player: RED,
        record: &mut record,
        kept: &[],
        fog: SearchFog::Computer,
    };
    assert!(opens(&ctx, state.towns().get(T0).unwrap()));
    let slots = (&[0, 14, 30, 31][..], &[(0, GOG, 250)][..], &[][..]);
    let without = game(&rules, (9_000, 20, 1), slots, |_| {});
    assert!(!opens(&ctx, without.towns().get(T0).unwrap()));
}

// covers: CPU-TWN-022, CPU-TWN-029
#[test]
fn a_fair_visit_builds_the_merchants_for_their_stocks_mean_worth() {
    // The stock's two treasures are of 7 (no price) and the ring: each entry's mean half the
    // ring's net, so together the ring's; the major's class has no artifact here, nothing. So the
    // bounds are the faithful's: 300 gogs' ring net 2 600 reaches the cost's 2 500, 250's 2 150
    // does not.
    let rules = tower_rules(10, |_| {});
    let unbuilt = [0, 14, 30, 31];
    let begin = |gogs, edit: &dyn Fn(&mut GameSetup)| {
        game(
            &rules,
            (9_000, 20, 1),
            (&unbuilt, &[(0, GOG, gogs)], &[]),
            |s| edit(s),
        )
    };
    let mut state = begin(300, &|_| {});
    let ring = ring_entry(&state);
    let commands = fair_visit(&mut state, &rules, &mut even());
    let bought = [
        Step::Build(T0, b(11)),
        Step::Market(T0),
        Step::Purchase(ring, GOLD),
        Step::Leave,
    ];
    assert!(in_a_row(&commands, &bought), "{commands:?}");
    let commands = fair_visit(&mut begin(250, &|_| {}), &rules, &mut even());
    assert!(!builds(&commands, b(11)));
    // The stock seen before (a town lost since): what was left, not its mean. The ring alone is
    // the same sum, without it nothing.
    for (left, expected) in [(vec![RING], true), (vec![], false)] {
        let mut record = even();
        record.seen.see_merchants(left);
        let commands = fair_visit(&mut begin(300, &|_| {}), &rules, &mut record);
        assert_eq!(builds(&commands, b(11)), expected);
    }
    // Not a second building while another of red's towns sells the one stock.
    let mut second = begin(300, &|s| {
        s.map.objects[1].owner = Some(RED);
        s.towns[1].buildings = built(&MERCHANTS_BUILT);
    });
    assert_eq!(owner(&second, T1), Some(RED));
    let commands = fair_visit(&mut second, &rules, &mut even());
    assert!(!builds(&commands, b(11)), "{commands:?}");
}

// covers: CPU-TWN-023
#[test]
fn the_price_is_the_traders_in_the_resource_cheapest_at_its_weight() {
    // The ring of 10 gold: 100 gold or 1 wood. Weighed alike, the wood when held, else the gold.
    let rules = tower_rules(10, |_| {});
    let state = game(
        &rules,
        (9_000, 20, 1),
        (&MERCHANTS_BUILT, &[(0, GOG, 1)], &[]),
        |_| {},
    );
    let mut record = even();
    let ctx = Ctx {
        state: &state,
        rules: &rules,
        player: RED,
        record: &mut record,
        kept: &[],
        fog: SearchFog::Computer,
    };
    let ring = ArtifactTypeId::from_raw(12);
    let wood = ResourceId::from_raw(1);
    let alike = [SignedX87::ONE, SignedX87::ONE];
    assert_eq!(
        price(ctx.rules, (ring, 1, Trader::Human), (&[100, 1], &alike)),
        Some((1, wood))
    );
    assert_eq!(
        price(ctx.rules, (ring, 1, Trader::Human), (&[100, 0], &alike)),
        Some((100, GOLD))
    );
    let dear = [SignedX87::ONE, SignedX87::int(250)];
    assert_eq!(
        price(ctx.rules, (ring, 1, Trader::Human), (&[100, 1], &dear)),
        Some((100, GOLD))
    );
    // No cost: no price.
    assert_eq!(
        price(
            ctx.rules,
            (ArtifactTypeId::from_raw(7), 1, Trader::Human),
            (&[100, 1], &alike)
        ),
        None
    );
    // E09 T89b2 (TWN-MKT-006): the computer's own price, trunc(10 / f32(0.1)) = 99 gold, and
    // 2 × 99 / 250 = 0 wood, none.
    assert_eq!(
        price(ctx.rules, (ring, 1, Trader::Computer), (&[100, 1], &alike)),
        Some((99, GOLD))
    );
}

/// The goal to capture `town` (standard victory too, computers not).
fn capture(town: TownId) -> crate::conditions::Victory {
    crate::conditions::Victory::Special {
        goal: crate::conditions::Goal::Capture(town),
        standard_also: true,
        computers_too: false,
    }
}

/// The hold's fixture: red's hero 0 (primary skills `visitor`) on T0's entrance with 2 imps
/// (slot 1), T0's garrison `garrison`, the special goal to capture `goal` (none: the standard
/// victory), at `difficulty`; red's
/// other heroes of these primary skills on (0, 3) and (1, 3), the first of them T0's garrison
/// hero when `held` (put on the entrance and entered, hero 0 on (0, 0): the hold's tests read no
/// place).
fn holding(
    rules: &GameRuleset,
    (difficulty, goal): (u8, Option<TownId>),
    (visitor, others, held): ([u8; 4], &[[u8; 4]], bool),
    garrison: Stacks<'_>,
) -> GameState {
    let army = [(1, IMP, 2)];
    let mut state = game(
        rules,
        (9_000, 20, difficulty),
        (&[0, 22, 30], &army, garrison),
        |s| {
            if let Some(town) = goal {
                s.victory = capture(town);
            }
            s.heroes[0].details.primary = Some(visitor);
            for (at, &primary) in (0_u16..).zip(others) {
                let mut other = s.heroes[0].clone();
                other.pos = Pos::new(at, 3, 0);
                other.details.primary = Some(primary);
                other.army = HeroArmy::Custom(stacks(&[(0, IMP, 1)]));
                s.heroes.push(other);
            }
            if held {
                s.heroes[0].pos = Pos::new(0, 0, 0);
                s.heroes[2].pos = ENTRANCE;
            }
        },
    );
    if held {
        let enter = town(TownCommand::Heroes {
            town: T0,
            change: h3_towns::TownHeroChange::Enter,
        });
        run(&mut state, rules, enter);
    }
    state
}

// covers: CPU-TWN-024
#[test]
fn the_victory_town_is_held_by_a_lesser_hero_above_easy_unthreatened_past_a_weaker_keeper() {
    // `ai_victory_town_hold` 0x525200's tests (E31 T5b), each failing alone.
    let rules = rules();
    let none = Record::default();
    let threatened = Record {
        towns: vec![(T0, 1)],
        ..Record::default()
    };
    let five = [5; 4];
    let holds_on =
        |state: &GameState, record: &Record| holds(state, &rules, (RED, record), (HERO, T0));
    // Two heroes, equal: the later one is the strongest, the visitor holds.
    let pair = holding(&rules, (1, Some(T0)), (five, &[five], false), &[]);
    assert_eq!(pair.victory(), capture(T0));
    assert!(holds_on(&pair, &none));
    // Threatened, a single hero, on Easy, no town to capture: none.
    assert!(!holds_on(&pair, &threatened));
    let single = holding(&rules, (1, Some(T0)), (five, &[], false), &[]);
    assert!(!holds_on(&single, &none));
    let easy = holding(&rules, (0, Some(T0)), (five, &[five], false), &[]);
    assert!(!holds_on(&easy, &none));
    let standard = holding(&rules, (1, None), (five, &[five], false), &[]);
    assert!(!holds_on(&standard, &none));
    // The visitor the strongest (its sum above the other's): none.
    let strongest = holding(&rules, (1, Some(T0)), ([6; 4], &[five], false), &[]);
    assert!(!holds_on(&strongest, &none));
    // A garrison hero whose sum is the visitor's or more: none; below it: held.
    let keeper = |primary| holding(&rules, (1, Some(T0)), (five, &[primary, [9; 4]], true), &[]);
    let equal = keeper(five);
    assert!(equal.adventure().town_hero(T0).is_some());
    assert!(!holds_on(&equal, &none));
    let weaker = keeper([4; 4]);
    assert!(holds_on(&weaker, &none));
    // With a garrison hero the exchange alone: no merge, no emptying.
    assert!(hold::merge(&weaker, &rules, (HERO, T0)).is_empty());
    assert!(hold::reset(&weaker, T0, true).is_empty());
}

// covers: CPU-TWN-024, CPU-TWN-016
#[test]
fn a_held_town_takes_the_garrisons_better_stacks_and_buys_nothing_needing_points() {
    // The hold's exchange is the recruits' (the gogs swap with the imps, one imp split off, the
    // formation), then the merge takes the imp left onto the hero's imps; nothing left to empty.
    // No points: no recruits, no dwelling, no guild; the book, the University and the opening.
    let rules = rules();
    let mut state = holding(
        &rules,
        (1, Some(T0)),
        ([5; 4], &[[5; 4]], false),
        &[(0, GOG, 3)],
    );
    let held = Visit::new(HERO, T0, (false, true));
    let commands = drive(&mut state, &rules, &mut even(), held);
    let expected = [
        Step::Move(g(0), h(1)),
        Step::Split(g(0), h(0), 1),
        Step::Move(h(1), h(0)),
        Step::Move(g(0), h(1)),
        Step::Book(T0),
        Step::University(T0, HERO),
        Step::Learn(0),
        Step::Graduate,
        Step::Open(T0),
    ];
    assert_eq!(commands, expected.map(Step::command));
    let hero = state.adventure().hero(HERO).unwrap();
    assert_eq!(hero.army, stacks(&[(0, GOG, 3), (1, IMP, 2)]));
    assert_eq!(state.adventure().upper_bar(T0), &[][..]);
}

// covers: CPU-TWN-024
#[test]
fn what_the_merge_leaves_is_dismissed_with_ai_quirk_1_and_kept_without() {
    // §5.5 #26 (E31 T5b): the garrison's elves worth nothing gain nothing in the merge; as read
    // the garrison is emptied (the human's dismissal), without the flag they stay.
    let worthless = |core: &mut ContentPack| {
        let elf = core.creatures.iter_mut().find(|c| c.key == key("t:elf"));
        elf.unwrap().info.ai_value = 0;
    };
    let elves = [(1, ELF, 4)];
    for slips in [true, false] {
        let rules = rules_and(|core, _| {
            worthless(core);
            if !slips {
                crate::computer::tests::without_slips(core);
            }
        });
        let mut state = holding(&rules, (1, Some(T0)), ([5; 4], &[[5; 4]], false), &elves);
        let held = Visit::new(HERO, T0, (false, true));
        let commands = drive(&mut state, &rules, &mut even(), held);
        let dismiss = Step::Dismiss(g(1)).command();
        assert_eq!(commands.contains(&dismiss), slips, "{commands:?}");
        let left = state.adventure().upper_bar(T0).to_vec();
        assert_eq!(left.is_empty(), slips, "{left:?}");
        assert!(
            !commands
                .iter()
                .any(|c| matches!(c, GameCommand::Town(TownCommand::Recruit { .. })))
        );
    }
}

/// The fixture's rules with the core's artifact 2 (the original's Grail, carried in the backpack
/// only) the Grail; the town record's building 9 (the original's 26) is its building.
fn grail_rules() -> GameRuleset {
    rules_and(|core, _| core.artifacts[2].grail = true)
}

/// The Grail's building of the fixture's town record.
const GRAIL_BUILDING: usize = 9;

/// The setup's hero `hero` given `count` Grails in its backpack (the fixture's four positions
/// empty).
fn grails(s: &mut GameSetup, hero: usize, count: usize) {
    s.heroes[hero].details.artifacts = Some(crate::HeroArtifactsSetup {
        worn: vec![None; 4],
        backpack: vec![ArtifactInstance::from(towns::GRAIL); count],
    });
}

/// How many Grails red's hero carries.
fn grails_carried(state: &GameState) -> usize {
    let details = state.hero(HERO).unwrap();
    let grail = |i: &&ArtifactInstance| i.artifact == towns::GRAIL;
    details.backpack.iter().filter(grail).count()
}

// covers: CPU-TWN-025, CPU-TWN-016
#[test]
fn the_visitors_grail_builds_its_building_first_free_on_any_day_with_points_or_not() {
    // The Grail's building is the visit's first command, before the exchange; its day's mark
    // keeps the gogs' dwelling (built without it, the first test's) for another day.
    let rules = grail_rules();
    let grail = b(GRAIL_BUILDING);
    let army = [(1, IMP, 2)];
    let parts = (&[0, 22, 30][..], &army[..], &[(0, GOG, 3)][..]);
    let mut state = game(&rules, (9_000, 20, 1), parts, |s| grails(s, 0, 1));
    let commands = visit(&mut state, &rules, &mut even(), true);
    assert_eq!(
        commands[..2],
        [
            Step::Build(T0, grail).command(),
            Step::Move(g(0), h(1)).command()
        ]
    );
    assert!(!builds(&commands, b(8)), "{commands:?}");
    assert_eq!(grails_carried(&state), 0);
    assert!(state.towns().get(T0).unwrap().built().contains(grail));
    // Free: an empty treasury; on any day: the town built in today (the Blacksmith); without
    // points too (no test before it but the Grail's).
    let built_with = |(gold, mark, moves): (u32, bool, bool)| {
        let parts = (&[0, 22, 30][..], &army[..], &[][..]);
        let mut state = game(&rules, (gold, 0, 1), parts, |s| grails(s, 0, 1));
        if mark {
            run(&mut state, &rules, Step::Build(T0, smith(&rules)).command());
        }
        let commands = visit(&mut state, &rules, &mut even(), moves);
        commands.first() == Some(&Step::Build(T0, grail).command())
    };
    assert!(built_with((0, false, true)));
    assert!(built_with((9_000, true, true)));
    assert!(built_with((0, false, false)));
}

// covers: CPU-TWN-025
#[test]
fn the_grail_builds_nothing_where_its_building_stands_or_is_forbidden_or_the_visitor_lacks_it() {
    let rules = grail_rules();
    let grail = b(GRAIL_BUILDING);
    let army = [(1, IMP, 2)];
    let parts = (&[0, 22, 30][..], &army[..], &[][..]);
    // No Grail: nothing.
    let mut state = game(&rules, (9_000, 20, 1), parts, |_| {});
    assert!(!builds(
        &visit(&mut state, &rules, &mut even(), true),
        grail
    ));
    // Two Grails: the first visit builds it with one, the second keeps the other (it stands).
    let mut state = game(&rules, (9_000, 20, 1), parts, |s| grails(s, 0, 2));
    assert!(builds(&visit(&mut state, &rules, &mut even(), true), grail));
    assert!(!builds(
        &visit(&mut state, &rules, &mut even(), true),
        grail
    ));
    assert_eq!(grails_carried(&state), 1);
    // A Grail victory naming T1 forbids T0's from the start (`town_building_allowed`).
    let banned = |s: &mut GameSetup| {
        grails(s, 0, 1);
        s.victory = crate::conditions::Victory::Special {
            goal: crate::conditions::Goal::Grail { town: Some(T1) },
            standard_also: true,
            computers_too: false,
        };
    };
    let mut state = game(&rules, (9_000, 20, 1), parts, banned);
    assert!(state.towns().get(T0).unwrap().forbidden().contains(grail));
    assert!(!builds(
        &visit(&mut state, &rules, &mut even(), true),
        grail
    ));
    assert_eq!(grails_carried(&state), 1);
    // The garrison hero's Grail is not the visitor's: red's second hero carries it into the
    // garrison, then red's hero steps onto the entrance without one.
    let keeper = |s: &mut GameSetup| {
        let mut other = s.heroes[0].clone();
        other.pos = ENTRANCE;
        s.heroes.push(other);
        grails(s, 2, 1);
        s.heroes[0].pos = Pos::new(0, 0, 0);
    };
    let mut state = game(&rules, (9_000, 20, 1), parts, keeper);
    let enter = h3_towns::TownHeroChange::Enter;
    run(
        &mut state,
        &rules,
        town(TownCommand::Heroes {
            town: T0,
            change: enter,
        }),
    );
    let step = h3_adventure::AdventureCommand::MoveHero {
        hero: HERO,
        path: vec![ENTRANCE],
    };
    run(&mut state, &rules, GameCommand::Adventure(step));
    assert_eq!(state.adventure().town_visitor(T0), Some(HERO));
    assert!(!builds(
        &visit(&mut state, &rules, &mut even(), true),
        grail
    ));
}

/// The fixture's rules with the ring 20 a morale of +1 to its own side and `TWN-QUIRK-40`'s flag
/// (the town exchange, TWN-ROW-006) on in `t:faithful` when `on` (the test pack's profiles have
/// it off).
fn exchange_rules(on: bool) -> GameRuleset {
    rules_and(|core, _| {
        if on {
            let faithful = core
                .profiles
                .iter_mut()
                .find(|p| p.key == key("t:faithful"));
            let flag = ("quirk.town.computer_town_exchange".into(), true);
            faithful.unwrap().quirks.push(flag);
        }
        core.artifacts[20].effects = vec![h3_content::HeroEffect::Morale {
            amount: 1,
            affects: h3_content::Affects::Own,
        }];
    })
}

/// The game at `difficulty` with no resources: red's hero (500 gogs) entered T0's garrison and
/// red's second hero (250 gogs, the ring 20 worn at its first ring position, 2) stepped from
/// (0, 0) onto T0's entrance: the state and the second (the visitor).
fn garrisoned(rules: &GameRuleset, difficulty: u8) -> (GameState, HeroId) {
    let positions = h3_heroes::positions(rules.core()).len();
    let mut state = game(
        rules,
        (0, 0, difficulty),
        (&[0], &[(0, GOG, 500)], &[]),
        |s| {
            let mut second = s.heroes[0].clone();
            second.pos = Pos::new(0, 0, 0);
            second.hero_type = Some(h3_content::HeroTypeId::from_raw(2));
            second.army = HeroArmy::Custom(stacks(&[(0, GOG, 250)]));
            let mut worn = vec![None; positions];
            worn[2] = Some(ArtifactTypeId::from_raw(20).into());
            second.details.artifacts = Some(crate::HeroArtifactsSetup {
                worn,
                backpack: vec![],
            });
            s.heroes.push(second);
        },
    );
    let enter = TownCommand::Heroes {
        town: T0,
        change: h3_towns::TownHeroChange::Enter,
    };
    run(&mut state, rules, town(enter));
    let visitor = state.adventure().heroes().iter().find(|h| h.owner == RED);
    let visitor = visitor.unwrap().id;
    let step = h3_adventure::AdventureCommand::MoveHero {
        hero: visitor,
        path: vec![ENTRANCE],
    };
    run(&mut state, rules, GameCommand::Adventure(step));
    assert_eq!(state.adventure().town_visitor(T0), Some(visitor));
    assert_eq!(state.adventure().town_hero(T0).map(|h| h.id), Some(HERO));
    (state, visitor)
}

/// The worn artifacts (raw ids by position) of `hero`.
fn worn_by(state: &GameState, hero: HeroId) -> Vec<Option<u16>> {
    let details = state.hero(hero).unwrap();
    details
        .worn
        .iter()
        .map(|i| i.map(|i| i.artifact.raw()))
        .collect()
}

// covers: CPU-TWN-026, CPU-ART-014
#[test]
fn above_easy_the_visitor_and_the_garrison_hero_exchange_artifacts_where_the_engine_admits_it() {
    // The +1 ring is worth more to the garrison hero's 500 gogs than to the visitor's 250: given
    // to it (its first ring position), then not given back.
    let rules = exchange_rules(true);
    let (mut state, visitor) = garrisoned(&rules, 1);
    let commands = drive(
        &mut state,
        &rules,
        &mut even(),
        Visit::new(visitor, T0, (true, false)),
    );
    let ring = ArtifactPlace::Worn(h3_heroes::Position(2));
    let given = Step::Artifact((visitor, ring), (HERO, ring));
    assert!(commands.contains(&given.command()), "{commands:?}");
    assert_eq!(worn_by(&state, HERO)[2], Some(20));
    assert_eq!(worn_by(&state, visitor)[2], None);
    // At Easy, without points left or with the engine's flag off (`strict-fixed`): the policy
    // plays as a human, no artifact moves between the two.
    for (rules, difficulty, moves) in [
        (exchange_rules(true), 0, true),
        (exchange_rules(true), 1, false),
        (exchange_rules(false), 1, true),
    ] {
        let (mut state, visitor) = garrisoned(&rules, difficulty);
        let visit = Visit::new(visitor, T0, (moves, false));
        let commands = drive(&mut state, &rules, &mut even(), visit);
        assert!(!commands.contains(&given.command()), "{commands:?}");
        assert_eq!(worn_by(&state, visitor)[2], Some(20));
    }
}

// covers: CPU-TWN-026, TWN-ROW-006
#[test]
fn the_fair_variant_moves_no_artifact_between_a_town_s_two_heroes() {
    // AI-Q101: where the engine admits a computer player's exchange the faithful variant gives the
    // ring to the garrison hero, the fair one as a human nothing; the visit's other commands are
    // the same.
    let rules = exchange_rules(true);
    let ring = ArtifactPlace::Worn(h3_heroes::Position(2));
    let [faithful, fair] = [SearchFog::Computer, SearchFog::Human].map(|fog| {
        let (mut state, visitor) = garrisoned(&rules, 1);
        let visit = Visit::new(visitor, T0, (true, false));
        let commands = drive_in(fog, (&mut state, &rules), &mut even(), visit);
        let given = Step::Artifact((visitor, ring), (HERO, ring)).command();
        (commands, given, worn_by(&state, visitor)[2])
    });
    assert_eq!((faithful.2, fair.2), (None, Some(20)));
    let moves = |command: &GameCommand| {
        matches!(command, GameCommand::Manage(crate::Manage::Artifact { .. }))
    };
    assert!(faithful.0.contains(&faithful.1), "{faithful:?}");
    assert!(!fair.0.iter().any(moves), "{fair:?}");
    let rest: Vec<_> = faithful.0.into_iter().filter(|c| !moves(c)).collect();
    assert_eq!(rest, fair.0);
}

/// [`upgrade`]'s next upgrade of red's hero at T0 from position `at` on `state`.
fn next_upgrade(state: &GameState, rules: &GameRuleset, at: u8) -> Option<(u8, Step)> {
    let mut record = even();
    let ctx = Ctx {
        state,
        rules,
        player: RED,
        record: &mut record,
        kept: &[],
        fog: SearchFog::Computer,
    };
    upgrade(&ctx, (HERO, T0), state.towns().get(T0).unwrap(), at)
}

// covers: CPU-TWN-027
#[test]
fn the_upgrades_take_the_levels_then_the_slots_each_stack_whole_while_the_treasury_covers_it() {
    let rules = rules();
    // The gogs have no upgrade, the elf is one; each imp is 10 gold short of an elf.
    let army = [(0, GOG, 3), (2, IMP, 5), (4, IMP, 10), (6, ELF, 1)];
    let at = |gold, slots: &[u8], army: Stacks<'_>| {
        game(&rules, (gold, 0, 1), (slots, army, &[]), |_| {})
    };
    // The imps' upgraded dwelling (37) standing, 150 gold: slot 2's 5 (50), then slot 4's 10.
    let mut state = at(150, &[0, 30, 37], &army);
    assert_eq!(
        next_upgrade(&state, &rules, 0),
        Some((3, Step::Upgrade(T0, 2, ELF)))
    );
    run(&mut state, &rules, Step::Upgrade(T0, 2, ELF).command());
    assert_eq!(
        next_upgrade(&state, &rules, 3),
        Some((5, Step::Upgrade(T0, 4, ELF)))
    );
    run(&mut state, &rules, Step::Upgrade(T0, 4, ELF).command());
    assert_eq!(next_upgrade(&state, &rules, 5), None);
    let hero = state.adventure().hero(HERO).unwrap();
    let upgraded = [(0, GOG, 3), (2, ELF, 5), (4, ELF, 10), (6, ELF, 1)];
    assert_eq!(hero.army, stacks(&upgraded));
    // 149 gold: slot 2's, then not slot 4's 100 of the 99 left; past slot 2 none.
    let mut state = at(149, &[0, 30, 37], &army);
    assert_eq!(
        next_upgrade(&state, &rules, 0),
        Some((3, Step::Upgrade(T0, 2, ELF)))
    );
    run(&mut state, &rules, Step::Upgrade(T0, 2, ELF).command());
    assert_eq!(next_upgrade(&state, &rules, 3), None);
    // Without the upgraded dwelling none; a hero off the map none.
    assert_eq!(next_upgrade(&at(150, &[0, 30], &army), &rules, 0), None);
    let mut gone = at(150, &[0, 30, 37], &army);
    let ctx_none = {
        let mut record = even();
        let ctx = Ctx {
            state: &mut gone,
            rules: &rules,
            player: RED,
            record: &mut record,
            kept: &[],
            fog: SearchFog::Computer,
        };
        let record_town = ctx.state.towns().get(T0).unwrap();
        upgrade(&ctx, (HeroId::new(9), T0), record_town, 0)
    };
    assert_eq!(ctx_none, None);
    // A visit with points upgrades after the book, without none.
    let mut state = at(9_000, &[0, 22, 30, 37], &[(0, GOG, 3), (2, IMP, 5)]);
    let commands = visit(&mut state, &rules, &mut even(), true);
    let upgrades = |commands: &[GameCommand]| {
        commands
            .iter()
            .filter(|c| matches!(c, GameCommand::Town(TownCommand::Upgrade { .. })))
            .count()
    };
    assert_eq!(upgrades(&commands), 1, "{commands:?}");
    let book = commands.iter().position(|c| *c == Step::Book(T0).command());
    let first = commands
        .iter()
        .position(|c| matches!(c, GameCommand::Town(TownCommand::Upgrade { .. })));
    assert!(book < first);
    let hero = state.adventure().hero(HERO).unwrap();
    assert!(
        hero.army.iter().all(|s| s.creature != IMP),
        "{:?}",
        hero.army
    );
    let mut state = at(9_000, &[0, 22, 30, 37], &[(0, GOG, 3), (2, IMP, 5)]);
    assert_eq!(upgrades(&visit(&mut state, &rules, &mut even(), false)), 0);
}

/// The map slot of the building a hero visits once [`once_rules`] adds.
const ONCE_SLOT: u8 = 40;

/// The fixture's rules with a building of `roles` for 1 000 gold added to `t:town` at map slot
/// [`ONCE_SLOT`] (none for no role), the University costing `university` gold (none for 0) and
/// offering the core's third skill (`t:dark`), `more` made to the core after.
fn once_rules(
    roles: BuildingRoles,
    university: u32,
    more: impl FnOnce(&mut ContentPack),
) -> GameRuleset {
    rules_and(|core, towns| {
        // `t:dark`, the core's third skill (the original's Logistics by its id): worth 104 to the
        // hero, the fixture's `t:wits` 0.
        towns.params.as_mut().unwrap().university_skills = vec![key("t:dark")];
        let record = &mut towns.towns[0];
        if university > 0 {
            record.buildings[16].cost = vec![(key("t:gold"), university)];
        }
        if roles != BuildingRoles::default() {
            record.buildings.push(BuildingDef {
                key: "once".into(),
                name: "Once".into(),
                slot: Some(ONCE_SLOT),
                original_id: None,
                supersedes: vec![],
                forbidden_with: None,
                auto_with: vec![],
                requires: vec![],
                cost: vec![(key("t:gold"), 1000)],
                roles,
                war_machine: None,
            });
        }
        more(core);
    })
}

/// The building of `rules`' `t:town` at map slot [`ONCE_SLOT`].
fn once_of(rules: &GameRuleset) -> BuildingId {
    let record = &rules.towns().towns()[0];
    let at = record
        .buildings
        .iter()
        .position(|b| b.slot == Some(ONCE_SLOT))
        .unwrap();
    b(at)
}

/// The even record with red's hero's experience weight `experience` (f32 bits) and Knowledge gain
/// `knowledge`.
fn valued(experience: u32, knowledge: i32) -> Record {
    let values = crate::computer::start::HeroValues {
        experience,
        spells: spells::SpellGains {
            knowledge,
            ..spells::SpellGains::default()
        },
    };
    Record {
        heroes: vec![(HERO, values)],
        ..even()
    }
}

// covers: CPU-TWN-028
#[test]
fn a_visit_buys_the_building_a_hero_visits_once_for_its_worth_above_the_weighed_cost() {
    let primary = |skill| BuildingRoles {
        visit_primary: Some(h3_towns::VisitPrimary { skill, amount: 1 }),
        ..BuildingRoles::default()
    };
    let rules = once_rules(primary(h3_heroes::PrimarySkill::Knowledge), 0, |_| {});
    let once = once_of(&rules);
    let bought = |knowledge, moves, mark: bool| {
        let parts = (&[0, 22][..], &[(0, GOG, 1)][..], &[][..]);
        let mut state = game(&rules, (9_000, 0, 0), parts, |_| {});
        if mark {
            run(&mut state, &rules, Step::Build(T0, smith(&rules)).command());
        }
        let commands = visit(&mut state, &rules, &mut valued(0, knowledge), moves);
        builds(&commands, once)
    };
    // On Easy (no dwelling built first, which would mark the town): a Knowledge gain of 1 001
    // above the 1 000 gold's 1 000; not of 1 000, without points, in a town built in today.
    assert!(bought(1001, true, false));
    assert!(!bought(1000, true, false));
    assert!(!bought(1001, false, false));
    assert!(!bought(1001, true, true));
    // An Attack or a Defense point (a level's experience, 1 000 on level 1) at the experience
    // weight: 1.0 makes 1 000, not above; the next f32 is.
    let one = 1.0_f32.to_bits();
    let (attack, defense) = (
        primary(h3_heroes::PrimarySkill::Attack),
        primary(h3_heroes::PrimarySkill::Defense),
    );
    for roles in [attack, defense] {
        let rules = once_rules(roles, 0, |_| {});
        let once = once_of(&rules);
        let next = h3_heroes::next_level_experience(
            game(&rules, (0, 0, 1), (&[], &[(0, GOG, 1)], &[]), |_| {})
                .hero(HERO)
                .unwrap(),
            rules.core(),
        );
        assert_eq!(next, 1000);
        for (weight, expected) in [(one, false), (one + 1, true)] {
            let parts = (&[0, 22][..], &[(0, GOG, 1)][..], &[][..]);
            let mut state = game(&rules, (9_000, 0, 0), parts, |_| {});
            let commands = visit(&mut state, &rules, &mut valued(weight, 0), true);
            assert_eq!(builds(&commands, once), expected);
        }
    }
}

// covers: CPU-TWN-028
#[test]
fn the_university_is_bought_without_its_gold_test_with_ai_quirk_1_and_with_it_without() {
    // No building a hero visits once: the University (1 000 gold) for its value above 0, as read
    // whatever gold it leaves; without the flag only when the gold left holds a skill's 2 000. On
    // Easy (no dwelling built first, which would mark the town) in a town with its first guild
    // level (no second for a weak caster).
    let as_read = once_rules(BuildingRoles::default(), 1000, |_| {});
    let fixed = once_rules(
        BuildingRoles::default(),
        1000,
        crate::computer::tests::without_slips,
    );
    let university = b(16);
    let bought = |rules: &GameRuleset, gold| {
        let parts = (&[0][..], &[(0, GOG, 1)][..], &[][..]);
        let mut state = game(rules, (gold, 0, 0), parts, |_| {});
        let commands = visit(&mut state, rules, &mut even(), true);
        builds(&commands, university)
    };
    // The book's 500 first: 3 499 gold leave 1 999 after the University's 1 000.
    assert!(bought(&as_read, 3_499));
    assert!(!bought(&fixed, 3_499));
    assert!(bought(&fixed, 3_500));
    assert!(bought(&as_read, 3_500));
}
