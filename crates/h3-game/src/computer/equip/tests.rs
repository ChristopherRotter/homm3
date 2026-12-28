//! Tests of the artifacts' arrangement (E31 T3f) on the artifact values' fixture
//! (`artifacts::tests::rules_of`: the book's, the machine's and two ring positions, every artifact
//! from 5 a ring, the gog worth 40, `t:c5` (the core's sixth creature) given the battle's least
//! morale and `t:c6` its least luck, `t:c7` no morale). Red's hero holds 250 gogs (10 000) with
//! Attack and Defense 0 (the factor 1) unless a test says; its own morale from artifacts 10 (−1),
//! 11 (+1) and 14 (+3), its luck from 15 (+2) and 16 (the Hourglass's cap), on its own side. The
//! army's base morale is 1 (one alignment): a stack's morale 1 is worth trunc(1.0173 × 10 000)
//! = 10 173, 2 is 10 346, 3 is 10 519 (each the change's value from 0, `change_value`, tested at
//! T2f; the numbers checked against an IEEE double model of the reading, `E31-log.md` T3f).

use alloc::vec;
use alloc::vec::Vec;

use h3_adventure::SearchFog;
use h3_content::{Affects, ContentPack, HeroEffectDef};
use h3_content_battle::{AbilityDef, BattlePack};
use h3_contracts::ArmyStack;
use h3_heroes::ArtifactPlace::{Backpack, Worn};

use super::*;
use crate::computer::artifacts::tests::{RED, item, rules_and_battle};
use crate::computer::trades::tests::run;
use crate::{GameSetup, HeroArmy, HeroArtifactsSetup};

const HERO: HeroId = HeroId::new(0);
const GOG: CreatureTypeId = CreatureTypeId::from_raw(1);

/// The fixture's rules (see the module's doc), `edit` made to the core after.
fn rules_edited(edit: impl FnOnce(&mut ContentPack)) -> GameRuleset {
    let own = |morale: bool, amount| {
        if morale {
            HeroEffect::Morale {
                amount,
                affects: Affects::Own,
            }
        } else {
            HeroEffect::Luck {
                amount,
                affects: Affects::Own,
            }
        }
    };
    rules_and_battle(
        141,
        |pack| {
            let effects: [(usize, Vec<HeroEffectDef>); 6] = [
                (10, vec![own(true, -1)]),
                (11, vec![own(true, 1)]),
                (12, vec![own(true, 1)]),
                (14, vec![own(true, 3)]),
                (15, vec![own(false, 2)]),
                (
                    16,
                    vec![HeroEffect::LuckAtMost {
                        value: 0,
                        affects: Affects::Both,
                    }],
                ),
            ];
            for (at, list) in effects {
                pack.artifacts[at].effects = list;
            }
            for creature in &mut pack.creatures[5..8] {
                creature.info.ai_value = 40;
            }
            pack.creatures[7].info.flags.push("no_morale".into());
            edit(pack);
        },
        |battle: &mut BattlePack| {
            battle.creatures[5].abilities = vec![AbilityDef::MinimumMorale { value: 1 }];
            battle.creatures[6].abilities = vec![AbilityDef::MinimumLuck { value: 1 }];
        },
    )
}

pub(in crate::computer) fn rules() -> GameRuleset {
    rules_edited(|_| {})
}

/// The game on `rules` with red's hero holding `army` (by slot), `worn` (position, artifact) and
/// `backpack`, Attack and Defense `ad`, Spell Power 3 and Knowledge 2, no spells.
fn game(
    rules: &GameRuleset,
    army: &[(CreatureTypeId, u32)],
    (worn, backpack): (&[(usize, u16)], &[u16]),
    ad: u8,
) -> GameState {
    let mut setup: GameSetup = crate::tests::setup();
    let hero = &mut setup.heroes[0];
    let stacks = (0..).zip(army).map(|(slot, &(creature, count))| ArmyStack {
        slot,
        creature,
        count,
    });
    hero.army = HeroArmy::Custom(stacks.collect());
    let mut places = vec![None; h3_heroes::positions(rules.core()).len()];
    for &(at, raw) in worn {
        places[at] = Some(item(raw));
    }
    hero.details.artifacts = Some(HeroArtifactsSetup {
        worn: places,
        backpack: backpack.iter().map(|&raw| item(raw)).collect(),
    });
    hero.details.primary = Some([ad, ad, 3, 2]);
    hero.details.spells = Some(Vec::new());
    GameState::new(rules, &setup, 3).unwrap()
}

/// The equipped value of red's hero on `state` with the Alliance's flag `alliance`.
fn value_of(state: &GameState, rules: &GameRuleset, alliance: bool) -> i32 {
    let on_map = state.adventure().hero(HERO).unwrap();
    let details = state.hero(HERO).unwrap();
    let fighter = Fighter { on_map, details };
    let record = Record::default();
    let v = Valued::with(
        state,
        rules,
        (&record, &[]),
        (fighter, spells::record(state, rules, fighter)),
    );
    equipped(&v, alliance)
}

/// The moves of red's hero's arrangement, each applied: the moves.
fn arrange(state: &mut GameState, rules: &GameRuleset) -> Vec<Step> {
    let steps = received(state, rules, (RED, &Record::default()), HERO);
    for &step in &steps {
        run(state, rules, step.command());
    }
    steps
}

/// A move of red's hero's artifact from `from` to `to`.
const fn moved(from: ArtifactPlace, to: ArtifactPlace) -> Step {
    Step::Artifact((HERO, from), (HERO, to))
}

/// Red's hero's worn artifacts by position (their raw ids) and its backpack.
fn held(state: &GameState) -> (Vec<Option<u16>>, Vec<u16>) {
    let details = state.hero(HERO).unwrap();
    let worn = details.worn.iter().map(|i| i.map(|i| i.artifact.raw()));
    let backpack = details.backpack.iter().map(|i| i.artifact.raw());
    (worn.collect(), backpack.collect())
}

fn c(raw: u16) -> CreatureTypeId {
    CreatureTypeId::from_raw(raw)
}

// covers: CPU-ART-012
#[test]
fn a_stacks_morale_and_luck_are_the_heros_and_the_creatures() {
    let rules = rules();
    // No morale: 0; else held to −3..3.
    assert_eq!(stack_morale(&rules, c(7), 3, false), 0);
    assert_eq!(stack_morale(&rules, GOG, 5, false), 3);
    assert_eq!(stack_morale(&rules, GOG, -5, false), -3);
    // The least morale (the Minotaurs'), then the Spirit of Oppression on a positive one.
    assert_eq!(stack_morale(&rules, c(5), -2, false), 1);
    assert_eq!(stack_morale(&rules, c(5), -2, true), 0);
    assert_eq!(stack_morale(&rules, GOG, 2, true), 0);
    assert_eq!(stack_morale(&rules, GOG, -1, true), -1);
    // A creature's least luck is no least morale.
    assert_eq!(stack_morale(&rules, c(6), 2, false), 2);
    // The least luck (the Halfling's), held to 3.
    assert_eq!(stack_luck(&rules, c(6), -1), 1);
    assert_eq!(stack_luck(&rules, GOG, 4), 3);
    assert_eq!(stack_luck(&rules, GOG, -2), -2);
}

// covers: CPU-ART-012
#[test]
fn the_equipped_value_is_the_armys_with_its_factors_the_spells_and_the_worn_artifacts() {
    let rules = rules();
    let gogs = [(GOG, 250)];
    // Morale 1 (the army's base), luck 0, the factor 1, no book: 10 173.
    let state = game(&rules, &gogs, (&[], &[]), 0);
    assert_eq!(value_of(&state, &rules, false), 10_173);
    // Attack and Defense 4: f32(10 173) × f32(1.2), truncated: 12 207.
    let state = game(&rules, &gogs, (&[], &[]), 4);
    assert_eq!(value_of(&state, &rules, false), 12_207);
    // Its own morale +1 and luck +2: 1.0346 × 1.0346 (the luck's singles) × 10 000.
    let state = game(&rules, &gogs, (&[(2, 11), (3, 15)], &[]), 0);
    assert_eq!(value_of(&state, &rules, false), 10_703);
    // The Hourglass's cap: the luck 0.
    let state = game(&rules, &gogs, (&[(2, 15), (3, 16)], &[]), 0);
    assert_eq!(value_of(&state, &rules, false), 10_173);
    // The Spirit of Oppression (84): the stacks' morale 0, its own value counted (the enemy's
    // base morale 2 at 0.0173: 346).
    let state = game(&rules, &gogs, (&[(2, 84)], &[]), 0);
    assert_eq!(value_of(&state, &rules, false), 10_346);
    // A stack each, the sum truncated at each: the 5 of no morale add their 200.
    let state = game(&rules, &[(GOG, 250), (c(7), 5)], (&[], &[]), 0);
    assert_eq!(value_of(&state, &rules, false), 10_373);
    // The book and the spells: the best of the battle's kinds and of the map's, the worn values.
    let mut setup: GameSetup = crate::tests::setup();
    setup.heroes[0].army = HeroArmy::Custom(vec![ArmyStack {
        slot: 0,
        creature: GOG,
        count: 250,
    }]);
    setup.heroes[0].details.primary = Some([0, 0, 3, 2]);
    let core = rules.core();
    let spell = |k: &str| core.spell_by_key(k).unwrap();
    setup.heroes[0].details.spells = Some(vec![spell("t:blaze"), spell("t:ember")]);
    let mut worn = vec![None; h3_heroes::positions(core).len()];
    worn[0] = Some(core.artifact_by_key("t:book").unwrap().into());
    worn[2] = Some(item(84));
    setup.heroes[0].details.artifacts = Some(HeroArtifactsSetup {
        worn,
        backpack: vec![],
    });
    let state = GameState::new(&rules, &setup, 3).unwrap();
    let on_map = state.adventure().hero(HERO).unwrap();
    let details = state.hero(HERO).unwrap();
    let fighter = Fighter { on_map, details };
    let record = Record::default();
    let caster = spells::record(&state, &rules, fighter);
    let v = Valued::with(&state, &rules, (&record, &[]), (fighter, caster));
    let battle = rules.battle();
    let spells = v
        .caster
        .best(battle, SpellAiKinds::default().with(SpellAiKind::Damage))
        .wrapping_add(
            v.caster
                .best(battle, SpellAiKinds::default().with(SpellAiKind::Special)),
        );
    let worn = details.worn.iter().flatten().fold(0_i32, |sum, &item| {
        sum.wrapping_add(artifacts::hero_value(&v, item, true, true))
    });
    assert!(spells > 0 && worn != 0);
    assert_eq!(equipped(&v, false), 10_000 + spells + worn);
}

// covers: CPU-ART-013
#[test]
fn the_walk_skips_the_books_slot_and_a_slots_positions_past_its_fourth() {
    let rules = rules();
    let positions = |rules: &GameRuleset| walked(rules.core(), true);
    assert_eq!(positions(&rules), [Position(1), Position(2), Position(3)]);
    let five = rules_edited(|pack| {
        pack.artifact_slots[2].count = 5;
    });
    assert_eq!(positions(&five), (1..=5).map(Position).collect::<Vec<_>>());
    // Without AI-QUIRK-1 (survey §5.5 #30) the ring's fifth position (6) too, never the book's.
    assert_eq!(walked(rules.core(), false), positions(&rules));
    assert_eq!(
        walked(five.core(), false),
        (1..=6).map(Position).collect::<Vec<_>>()
    );
}

// covers: CPU-ART-013
#[test]
fn a_gain_sheds_the_harmful_and_puts_on_the_best_with_the_humans_moves() {
    let rules = rules();
    let gogs = [(GOG, 250)];
    // Ring 2's −1 off (10 000 to 10 173) to the backpack's end; the backpack from its last: the
    // −1 refused at the first empty ring, the +1 put on there (10 346).
    let mut state = game(&rules, &gogs, (&[(2, 10)], &[11]), 0);
    let steps = arrange(&mut state, &rules);
    assert_eq!(
        steps,
        [
            moved(Worn(Position(2)), Backpack(1)),
            moved(Backpack(0), Worn(Position(2))),
        ]
    );
    assert_eq!(held(&state), (vec![None, None, Some(11), None], vec![10]));
    assert_eq!(arrange(&mut state, &rules), []);
    // Both rings worn (+1 each: morale 3): the luck +2 gains most at ring 2 (the first of the
    // two equal gains), its +1 to the backpack's end first.
    let mut state = game(&rules, &gogs, (&[(2, 11), (3, 12)], &[15]), 0);
    let steps = arrange(&mut state, &rules);
    assert_eq!(
        steps,
        [
            moved(Worn(Position(2)), Backpack(1)),
            moved(Backpack(0), Worn(Position(2))),
        ]
    );
    assert_eq!(
        held(&state),
        (vec![None, None, Some(15), Some(12)], vec![11])
    );
    // A +3 over the two +1 gains nothing (morale held to 3): it stays.
    let mut state = game(&rules, &gogs, (&[(2, 11), (3, 12)], &[14]), 0);
    assert_eq!(arrange(&mut state, &rules), []);
}

// covers: CPU-ART-013
#[test]
fn a_full_backpack_sheds_nothing_and_takes_nothing_and_the_machines_stay() {
    let rules = rules();
    let gogs = [(GOG, 250)];
    let most = usize::from(rules.core().hero_params().unwrap().backpack);
    let full: Vec<u16> = core::iter::repeat_n(11, most).collect();
    let mut state = game(&rules, &gogs, (&[(2, 10)], &full), 0);
    assert_eq!(arrange(&mut state, &rules), []);
    // One place left: the −1 off fills it, then nothing is offered.
    let mut state = game(&rules, &gogs, (&[(2, 10)], &full[1..]), 0);
    assert_eq!(
        arrange(&mut state, &rules),
        [moved(Worn(Position(2)), Backpack(most - 1))]
    );
    // The machine's position with a harmful machine: the backpack does not carry it.
    let cart = rules.core().artifact_by_key("t:cart_art").unwrap();
    let machine = rules_edited(|pack| {
        pack.artifacts[usize::from(cart.raw())].effects = vec![HeroEffect::Morale {
            amount: -1,
            affects: Affects::Own,
        }];
    });
    let mut state = game(&machine, &gogs, (&[(1, cart.raw())], &[]), 0);
    assert_eq!(arrange(&mut state, &machine), []);
    assert!(!carried(machine.core(), cart) && carried(machine.core(), item(11).artifact));
}

/// A hero's gogs, its worn artifacts by position and its backpack.
type Hands<'a> = (u32, &'a [(usize, u16)], &'a [u16]);

/// Red's hero (its gogs, worn (position, artifact) and backpack: `mine`) stepped toward red's
/// second hero on (1, 0) (`theirs`), Attack and Defense 0: their meeting open. The second's id.
fn meeting(rules: &GameRuleset, mine: Hands<'_>, theirs: Hands<'_>) -> (GameState, HeroId) {
    meeting_of(rules, (mine, theirs), RED)
}

/// [`meeting`] with the second hero `owner`'s: red's, or blue's, then an ally's, red's seat a
/// computer's (E12 T41).
fn meeting_of(
    rules: &GameRuleset,
    (mine, theirs): (Hands<'_>, Hands<'_>),
    owner: PlayerId,
) -> (GameState, HeroId) {
    let positions = h3_heroes::positions(rules.core()).len();
    let hero = |setup: &mut crate::GameHeroSetup, (gogs, worn, backpack): Hands<'_>| {
        setup.army = HeroArmy::Custom(vec![ArmyStack {
            slot: 0,
            creature: GOG,
            count: gogs,
        }]);
        let mut places = vec![None; positions];
        for &(at, raw) in worn {
            places[at] = Some(item(raw));
        }
        setup.details.artifacts = Some(HeroArtifactsSetup {
            worn: places,
            backpack: backpack.iter().map(|&raw| item(raw)).collect(),
        });
        setup.details.primary = Some([0, 0, 3, 2]);
        setup.details.spells = Some(Vec::new());
    };
    let mut setup: GameSetup = crate::tests::setup();
    hero(&mut setup.heroes[0], mine);
    let mut second = setup.heroes[0].clone();
    second.owner = owner;
    if owner != RED {
        setup.players[0].human = false;
        setup.players[1].team = 0;
    }
    let second_at = h3_adventure::Pos::new(1, 0, 0);
    second.pos = second_at;
    second.hero_type = Some(h3_content::HeroTypeId::from_raw(2));
    hero(&mut second, theirs);
    setup.heroes.push(second);
    setup.allowed_heroes = (0..rules.core().hero_types().len())
        .filter_map(h3_content::HeroTypeId::from_index)
        .collect();
    let mut state = GameState::new(rules, &setup, 3)
        .unwrap()
        .endless_if_one_team();
    let other = state
        .adventure()
        .heroes()
        .iter()
        .find(|h| h.pos == second_at)
        .unwrap()
        .id;
    let step = h3_adventure::AdventureCommand::MoveHero {
        hero: HERO,
        path: vec![second_at],
    };
    run(&mut state, rules, crate::GameCommand::Adventure(step));
    assert_eq!(state.meeting(RED), Some([HERO, other]));
    (state, other)
}

/// The moves of `giver`'s artifacts offered to `receiver` on `state`, each applied in the meeting.
fn offered(
    state: &mut GameState,
    rules: &GameRuleset,
    (giver, receiver): (HeroId, HeroId),
) -> Vec<Step> {
    let mut record = Record::default();
    let ctx = Ctx {
        state,
        rules,
        player: RED,
        record: &mut record,
        kept: &[],
        fog: SearchFog::Computer,
    };
    let steps = exchanged(&ctx, (giver, receiver));
    for &step in &steps {
        run(state, rules, step.command());
    }
    steps
}

/// The worn artifacts (their raw ids by position) and the backpack of `hero`.
fn held_by(state: &GameState, hero: HeroId) -> (Vec<Option<u16>>, Vec<u16>) {
    let details = state.hero(hero).unwrap();
    let worn = details.worn.iter().map(|i| i.map(|i| i.artifact.raw()));
    let backpack = details.backpack.iter().map(|i| i.artifact.raw());
    (worn.collect(), backpack.collect())
}

/// A move of an artifact from `from` of `a` to `to` of `b`.
const fn across(a: HeroId, from: ArtifactPlace, b: HeroId, to: ArtifactPlace) -> Step {
    Step::Artifact((a, from), (b, to))
}

// covers: CPU-ART-014
#[test]
fn an_artifact_passes_when_the_receiver_gains_more_than_the_giver_loses() {
    let rules = rules();
    // The +1 ring is worth 173 to either army of 250 gogs: a gain equal to the loss, refused and
    // put back where it was.
    let (mut state, other) = meeting(&rules, (250, &[(2, 11)], &[]), (250, &[], &[]));
    assert_eq!(offered(&mut state, &rules, (HERO, other)), []);
    // Worn at ring 3 with ring 2 empty: put back at the first ring that places it.
    let (mut state, other) = meeting(&rules, (250, &[(3, 11)], &[]), (250, &[], &[]));
    assert_eq!(
        offered(&mut state, &rules, (HERO, other)),
        [moved(Worn(Position(3)), Worn(Position(2)))]
    );
    assert_eq!(held_by(&state, HERO).0, vec![None, None, Some(11), None]);
    // To an army of 500 gogs it is worth 346: passed into its first empty ring; and the backpack's
    // +1 after it (a bar of 0) into the second.
    let (mut state, other) = meeting(&rules, (250, &[(2, 11)], &[12]), (500, &[], &[]));
    assert_eq!(
        offered(&mut state, &rules, (HERO, other)),
        [
            across(HERO, Worn(Position(2)), other, Worn(Position(2))),
            across(HERO, Backpack(0), other, Worn(Position(3))),
        ]
    );
    assert_eq!(held_by(&state, HERO), (vec![None; 4], vec![]));
    assert_eq!(
        held_by(&state, other).0,
        vec![None, None, Some(11), Some(12)]
    );
    // The receiver's backpack full: nothing offered is taken.
    let most = usize::from(rules.core().hero_params().unwrap().backpack);
    let full: Vec<u16> = core::iter::repeat_n(16, most).collect();
    let (mut state, other) = meeting(&rules, (250, &[(2, 11)], &[12]), (500, &[], &full));
    assert_eq!(offered(&mut state, &rules, (HERO, other)), []);
}

// covers: CPU-ART-014
#[test]
fn the_receivers_displaced_artifact_goes_back_to_the_giver_when_it_gains() {
    let rules = rules();
    // The giver's luck +2 to a receiver of 500 gogs wearing two +1 rings: at ring 2 the receiver
    // gains the luck less a morale point, and the giver gains wearing the +1 in its emptied ring:
    // one move, the engine's swap.
    let (mut state, other) = meeting(
        &rules,
        (250, &[(2, 15)], &[]),
        (500, &[(2, 11), (3, 12)], &[]),
    );
    assert_eq!(
        offered(&mut state, &rules, (HERO, other)),
        [across(HERO, Worn(Position(2)), other, Worn(Position(2)))]
    );
    assert_eq!(held_by(&state, HERO).0, vec![None, None, Some(11), None]);
    assert_eq!(
        held_by(&state, other).0,
        vec![None, None, Some(15), Some(12)]
    );
    // Over the Hourglass (no luck to cap on the receiver, none to the giver after): the Hourglass
    // to the receiver's backpack first.
    let (mut state, other) = meeting(
        &rules,
        (250, &[(2, 15)], &[]),
        (500, &[(2, 16), (3, 11)], &[]),
    );
    assert_eq!(
        offered(&mut state, &rules, (HERO, other)),
        [
            across(other, Worn(Position(2)), other, Backpack(0)),
            across(HERO, Worn(Position(2)), other, Worn(Position(2))),
        ]
    );
    assert_eq!(
        held_by(&state, other),
        (vec![None, None, Some(15), Some(11)], vec![16])
    );
}

// covers: CPU-ART-014
#[test]
fn a_giver_takes_back_only_what_its_place_takes() {
    let rules = rules();
    let (state, other) = meeting(&rules, (250, &[], &[]), (250, &[], &[]));
    let record = Record::default();
    let found = |id| {
        let on_map = state.adventure().hero(id).unwrap();
        Arranged {
            id,
            on_map,
            details: state.hero(id).unwrap().clone(),
        }
    };
    let arranger = Arranger {
        state: &state,
        rules: &rules,
        own: Owner {
            player: PlayerId::new(0),
            record: &record,
            weights: Vec::new(),
            others: false,
        },
        ally: None,
        positions: walked(rules.core(), true),
        most: 64,
    };
    let (mut giver, receiver) = (found(HERO), found(other));
    // The cart's machine in a ring's place: not taken, its value as it was.
    let cart = rules.core().artifact_by_key("t:cart_art").unwrap();
    let own = ArtifactInstance::from(cart);
    assert_eq!(
        arranger.worn_back(&mut giver, (own, Position(2), 77), &receiver),
        (77, false)
    );
    // A ring there: its value with it, and whether it rose.
    let ring = item(11);
    let (with, risen) = arranger.worn_back(&mut giver, (ring, Position(2), 0), &receiver);
    assert!(risen && with > 0);
    assert_eq!(giver.details.worn[2], None);
}

// covers: CPU-ART-014
#[test]
fn a_machine_offered_onto_the_receiver_s_own_is_not_taken_the_original_losing_it() {
    // Both heroes wear a harmful cart in the machine's position: the giver loses by its cart (a
    // bar below 0) and the receiver gains 0 by the same cart, so the original takes the offer, and
    // its own cart, which the backpack does not carry, is lost (survey §5.5 #89). Fixed: the
    // position is passed, both keep their carts, no move.
    let cart = rules().core().artifact_by_key("t:cart_art").unwrap();
    let machine = rules_edited(|pack| {
        pack.artifacts[usize::from(cart.raw())].effects = vec![HeroEffect::Morale {
            amount: -1,
            affects: Affects::Own,
        }];
    });
    let worn: &[(usize, u16)] = &[(1, cart.raw())];
    let (mut state, other) = meeting(&machine, (250, worn, &[]), (250, worn, &[]));
    assert_eq!(offered(&mut state, &machine, (HERO, other)), []);
    let both = (vec![None, Some(cart.raw()), None, None], vec![]);
    assert_eq!(
        (held_by(&state, HERO), held_by(&state, other)),
        (both.clone(), both)
    );
    // A receiver without a cart, of fewer gogs (losing less by it than the giver gains), takes it.
    let (mut state, other) = meeting(&machine, (250, worn, &[]), (100, &[], &[]));
    assert_eq!(
        offered(&mut state, &machine, (HERO, other)),
        [across(HERO, Worn(Position(1)), other, Worn(Position(1)))]
    );
}

/// The fixture's rules with two combinations, rings themselves: artifact 20 of the rings 11 and 12,
/// artifact 21 of 13 and 14.
fn combining() -> GameRuleset {
    rules_edited(|pack| {
        let parts =
            |pack: &ContentPack, list: [usize; 2]| list.map(|n| pack.artifacts[n].key.clone());
        pack.artifacts[20].parts = parts(pack, [11, 12]).into();
        pack.artifacts[21].parts = parts(pack, [13, 14]).into();
    })
}

// covers: CPU-ART-015
#[test]
fn a_gain_s_builds_are_the_combinations_its_equipped_parts_complete() {
    let rules = combining();
    let core = rules.core();
    let army: &[(CreatureTypeId, u32)] = &[(GOG, 250)];
    let of = |worn: &[(usize, u16)], backpack: &[u16]| {
        let state = game(&rules, army, (worn, backpack), 0);
        state.hero(HERO).unwrap().clone()
    };
    let builds = |before: &HeroDetails, after: &HeroDetails| {
        Held::of(before, true).builds(core, (HERO, after))
    };
    let set = of(&[(2, 12), (3, 11)], &[]);
    let build = Step::Assemble(HERO, Position(3));
    // Either part given last, or both at once: one build, at the highest part's position.
    for before in [of(&[(2, 12)], &[]), of(&[(3, 11)], &[]), of(&[], &[])] {
        assert_eq!(builds(&before, &set), [build]);
    }
    // All worn before: a gain elsewhere builds nothing (the original tests the given part).
    let more = of(&[(2, 12), (3, 11)], &[7]);
    assert_eq!(builds(&set, &more), []);
    // The last part in the backpack, an incomplete set, a set without a combination.
    let carried = of(&[(2, 12), (3, 7)], &[11]);
    assert_eq!(builds(&of(&[(2, 12), (3, 7)], &[]), &carried), []);
    assert_eq!(
        builds(&of(&[(2, 12)], &[]), &of(&[(2, 12), (3, 13)], &[])),
        []
    );
    let plain = rules_edited(|_| {});
    let before = Held::of(&of(&[(2, 12)], &[]), true);
    assert_eq!(before.builds(plain.core(), (HERO, &set)), []);
    // A purchase's, told before it: the position the part would take, none for another ring, for
    // one that goes to the backpack and in a ruleset without combinations.
    let ring = ArtifactTypeId::from_raw(11);
    let after = |details: &HeroDetails, raw| {
        build_after(core, (HERO, details), ArtifactTypeId::from_raw(raw))
    };
    assert_eq!(after(&of(&[(2, 12)], &[]), 11), Some(build));
    assert_eq!(after(&of(&[(3, 12)], &[]), 11), Some(build));
    assert_eq!(after(&of(&[(2, 12)], &[]), 13), None);
    assert_eq!(after(&of(&[(2, 12), (3, 7)], &[]), 11), None);
    let details = of(&[(2, 12)], &[]);
    assert_eq!(build_after(plain.core(), (HERO, &details), ring), None);
}

// covers: CPU-ART-015
#[test]
fn a_gain_is_followed_by_an_errand_only_when_there_is_one() {
    let rules = combining();
    let core = rules.core();
    let of = |worn: &[(usize, u16)], backpack: &[u16]| {
        let state = game(&rules, &[(GOG, 250)], (worn, backpack), 0);
        state.hero(HERO).unwrap().clone()
    };
    let errand = |arranges, before: &HeroDetails, after: &HeroDetails| {
        Held::of(before, arranges).errand(core, (HERO, after))
    };
    let arrange = |queue, arranges| {
        Some(Errand {
            queue,
            routine: Routine::Arrange(Arrange::new(HERO, arranges)),
        })
    };
    let one = of(&[(2, 12)], &[]);
    let set = of(&[(2, 12), (3, 11)], &[]);
    let build = Step::Assemble(HERO, Position(3));
    // A part gained: the build, then the arrangement where the original arranges.
    assert_eq!(errand(true, &one, &set), arrange(vec![build], true));
    assert_eq!(errand(false, &one, &set), arrange(vec![build], false));
    // Another artifact: the arrangement alone, or nothing. One more of a kind is a gain too.
    let carrying = of(&[(2, 12)], &[7]);
    assert_eq!(errand(true, &one, &carrying), arrange(vec![], true));
    assert_eq!(errand(false, &one, &carrying), None);
    let two = of(&[(2, 12)], &[7, 7]);
    assert_eq!(errand(true, &carrying, &two), arrange(vec![], true));
    // The same artifacts, one lost, one only moved: no gain.
    assert_eq!(errand(true, &one, &one), None);
    assert_eq!(errand(true, &two, &carrying), None);
    assert_eq!(errand(true, &carrying, &of(&[(2, 7)], &[12])), None);
    // One lost and one gained (a quest's artifact handed in for another).
    let swapped = of(&[(2, 12)], &[8]);
    assert_eq!(errand(true, &carrying, &swapped), arrange(vec![], true));
}

// covers: CPU-ART-014, GAM-TEM-003
#[test]
fn an_allys_hero_gives_and_takes_artifacts_as_an_own_one() {
    // E12 T41 (`ADV-QUIRK-90`): the first test's exchange with blue's hero, an ally's: red's +1
    // rings pass to its 500 gogs, and back from it to red's 500, each move taken by the engine.
    let rules = rules();
    let few: Hands<'_> = (250, &[(2, 11)], &[12]);
    let many: Hands<'_> = (500, &[], &[]);
    let (mut state, blues) = meeting_of(&rules, (few, many), PlayerId::new(1));
    let passed = |from, to| {
        [
            across(from, Worn(Position(2)), to, Worn(Position(2))),
            across(from, Backpack(0), to, Worn(Position(3))),
        ]
    };
    assert_eq!(
        offered(&mut state, &rules, (HERO, blues)),
        passed(HERO, blues)
    );
    let both = vec![None, None, Some(11), Some(12)];
    assert_eq!(held_by(&state, blues).0, both);
    let (mut state, blues) = meeting_of(&rules, (many, few), PlayerId::new(1));
    assert_eq!(
        offered(&mut state, &rules, (blues, HERO)),
        passed(blues, HERO)
    );
    assert_eq!(held_by(&state, HERO).0, both);
    // Worn at ring 3 with ring 2 empty and refused: moved within the ally's hero.
    let kept: Hands<'_> = (250, &[(3, 11)], &[]);
    let equal: Hands<'_> = (250, &[], &[]);
    let (mut state, blues) = meeting_of(&rules, (equal, kept), PlayerId::new(1));
    assert_eq!(
        offered(&mut state, &rules, (blues, HERO)),
        [across(blues, Worn(Position(3)), blues, Worn(Position(2)))]
    );
}

// covers: CPU-ART-012, CPU-ART-014
#[test]
fn each_hero_of_an_exchange_is_valued_by_its_own_owners_reads() {
    // E12 T41: blue's hero, an ally's, wears artifact 115 (1 000 gold a day, worth three times its
    // owner's gold weight, CPU-ART-005) and red's the Angelic Alliance (129), which joins the
    // imp's faction and the gog's.
    let blue = PlayerId::new(1);
    let rules = rules_edited(|pack| {
        let (town, other) = (crate::tests::key("t:town"), crate::tests::key("t:other"));
        let faction = pack.factions[0].clone();
        pack.factions.push(h3_content::FactionDef {
            key: other.clone(),
            ..faction
        });
        pack.creatures[0].info.faction = Some(town.clone());
        pack.creatures[1].info.faction = Some(other.clone());
        pack.artifacts[129].effects = vec![HeroEffectDef::AlignmentGroup {
            factions: vec![town, other],
        }];
    });
    let mine: Hands<'_> = (250, &[(2, 129)], &[]);
    let theirs: Hands<'_> = (250, &[(2, 115)], &[]);
    let (state, other) = meeting_of(&rules, (mine, theirs), blue);
    // Both armies of two alignments: 250 gogs and an imp.
    let on_map = [HERO, other].map(|id| {
        let mut on_map = state.adventure().hero(id).unwrap().clone();
        on_map.army.push(ArmyStack {
            slot: 1,
            creature: CreatureTypeId::from_raw(0),
            count: 1,
        });
        on_map
    });
    let found = |at: usize| Arranged {
        id: on_map[at].id,
        on_map: &on_map[at],
        details: state.hero(on_map[at].id).unwrap().clone(),
    };
    let record = Record::default();
    let owner = |player, weight: i64| Owner {
        player,
        record: &record,
        weights: vec![SignedX87::int(weight); 7],
        others: false,
    };
    let arranger = |ally| Arranger {
        state: &state,
        rules: &rules,
        own: owner(RED, 1),
        ally,
        positions: walked(rules.core(), true),
        most: 64,
    };
    let (red, blues) = (found(0), found(1));
    let value = |ally, hero, partner| arranger(ally).value(hero, Some(partner));
    // Blue's hero by blue's weights (0, then 2), red's by red's.
    let without = value(Some(owner(blue, 0)), &blues, &red);
    assert_eq!(value(Some(owner(blue, 2)), &blues, &red), without + 6000);
    let own = value(Some(owner(blue, 0)), &red, &blues);
    assert_eq!(value(Some(owner(blue, 2)), &red, &blues), own);
    // The Alliance red's hero wears is none of blue's hero's; one of blue's other heroes' is.
    let joined = Owner {
        others: true,
        ..owner(blue, 0)
    };
    assert_ne!(value(Some(joined), &blues, &red), without);
    // Between two of red's own it counts for both.
    let mut own = found(1);
    let mut colleague = on_map[1].clone();
    colleague.owner = RED;
    own.on_map = &colleague;
    let apart = arranger(None).value(&own, None);
    assert_ne!(arranger(None).value(&own, Some(&red)), apart);
}

// covers: CPU-ART-012, CPU-STA-003
#[test]
fn an_allys_record_is_a_computers_weights_now_and_a_humans_none() {
    use crate::computer::objects::tests as fixture;
    let rules = fixture::rules();
    let blue = PlayerId::new(1);
    for human in [false, true] {
        let state = fixture::game(&rules, vec![], |s| s.players[1].human = human);
        let record = ally_record(&state, &rules, blue);
        let expected = if human {
            Record::default()
        } else {
            start::weights(&state, &rules, blue)
        };
        assert_eq!(record, expected);
        assert_eq!(record.weights(&rules).is_empty(), human);
    }
}
