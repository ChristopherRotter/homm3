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

fn rules() -> GameRuleset {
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
    let positions = |rules: &GameRuleset| walked(rules.core());
    assert_eq!(positions(&rules), [Position(1), Position(2), Position(3)]);
    let five = rules_edited(|pack| {
        pack.artifact_slots[2].count = 5;
    });
    assert_eq!(positions(&five), (1..=5).map(Position).collect::<Vec<_>>());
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
