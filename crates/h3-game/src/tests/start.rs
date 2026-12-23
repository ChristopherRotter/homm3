//! Tests of the build's per-player step (E10 T15a; increment 3's design note §40 to §46): each
//! seat's starting row (GAM-RES-002), the starting bonus (GAM-BON-001 to -004), the handicap's cut
//! (GAM-HCP-001) against the original's 53-bit doubles, the drawn bonus and the handicap kept and
//! hashed only when set, and a part without the start's parameters.

use h3_adventure::{AdventurePack, BonusResourceDef, StartParamsDef};
use h3_content::{ArtifactClass, ArtifactTypeId, FactionId};
use h3_contracts::TownId;
use h3_kernel::arith::X87;
use h3_kernel::hash::hash_of;
use proptest::prelude::*;

use super::*;
use crate::start::share;
use crate::town::tests::{rules_with_adventure, town_pack, towns_core_pack, towns_setup};
use crate::town::{FactionChoice, FactionSet, MainTown};
use crate::{Bonus, BonusChoice, Handicap};
use h3_towns::TownFaction;

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);

/// The original's 85 and 70 percent doubles' mantissas (`new_game_heroes` 0x4C03B1: the doubles
/// 0x3FEB333333333333 and 0x3FE6666666666666, each below 1 and above one half, so its value is
/// the 53-bit mantissa over 2⁵³).
const MILD_MANTISSA: u64 = 0x001B_3333_3333_3333;
const SEVERE_MANTISSA: u64 = 0x0016_6666_6666_6666;

/// The base pack's start parameters on the test core: gold `t:gold` by 100 × 5 to 10, a
/// treasure, 85 and 70 percent kept.
fn start_params() -> StartParamsDef {
    StartParamsDef {
        gold: key("t:gold"),
        gold_unit: 100,
        gold_range: [5, 10],
        artifact: ArtifactClass::Treasure,
        handicaps: [85, 70],
    }
}

/// Adds the start's parameters and the town faction's bonus Resource (3 to 6 gold: the test core
/// has one resource) to `pack`.
fn with_start(pack: &mut AdventurePack) {
    if let Some(params) = pack.params.as_mut() {
        params.start = Some(start_params());
    }
    pack.bonus_resources = vec![BonusResourceDef {
        faction: key("t:town"),
        resources: vec![key("t:gold")],
        range: [3, 6],
    }];
}

/// The towns' rules (a faction, its towns and heroes) with the start's parameters.
fn start_rules() -> GameRuleset {
    rules_with_adventure(towns_core_pack(false), &town_pack(false), with_start)
}

/// The base test rules ([`rules`]: no towns, no faction choices) with the start's parameters.
pub(super) fn plain_start_rules() -> GameRuleset {
    let core = Arc::new(core(false));
    let mut pack = adventure_pack(vec![88, 25], 2);
    with_start(&mut pack);
    let part = AdventureRuleset::compile(&core, &[pack]).unwrap();
    let battle = battle_part(&core, 7);
    GameRuleset::new(
        Arc::clone(&core),
        Arc::new(part),
        Arc::new(battle),
        no_towns(&core),
    )
    .unwrap()
}

/// The towns' setup, both players without a choice of bonus; the test core's spell book, cart
/// and scroll, its "treasures" a hero may already hold or a draw never gives in the packs, banned
/// (a refused give gives nothing: design note §44).
fn start_setup(rules: &GameRuleset) -> GameSetup {
    let mut setup = towns_setup(rules);
    setup.banned_artifacts = ["t:book", "t:cart_art", "t:scroll"]
        .iter()
        .map(|k| rules.core().artifact_by_key(k).unwrap())
        .collect();
    setup
}

/// The test core's faction.
fn town(rules: &GameRuleset) -> FactionId {
    rules.core().faction_by_key("t:town").unwrap()
}

/// `player`'s gold at the start.
fn gold(state: &GameState, player: PlayerId) -> u32 {
    state.treasury(player).unwrap()[0]
}

/// Every artifact `hero` holds, worn and in the backpack.
fn held(state: &GameState, hero: u16) -> Vec<ArtifactTypeId> {
    let details = state.hero(HeroId::new(hero)).unwrap();
    details
        .worn
        .iter()
        .flatten()
        .chain(&details.backpack)
        .map(|item| item.artifact)
        .collect()
}

// covers: GAM-RES-002
#[test]
fn each_seat_starts_with_its_row() {
    let rules = rules();
    let mut setup = setup();
    setup.players[1].human = false;
    let state = GameState::new(&rules, &setup, 1).unwrap();
    // Difficulty 1: the human row's 2 000 gold, the computer row's 1 (E10 decision 54).
    assert_eq!(state.treasury(RED), Some(&[2000][..]));
    assert_eq!(state.treasury(BLUE), Some(&[1][..]));
}

// covers: GAM-BON-001, GAM-HCP-001
#[test]
fn a_part_without_the_starts_parameters_gives_no_bonus_and_cuts_nothing() {
    let rules = rules();
    let mut setup = setup();
    setup.players[0].bonus = Some(BonusChoice::Gold);
    setup.players[0].handicap = Handicap::Severe;
    let plain = GameState::new(&rules, &self::setup(), 3).unwrap();
    let state = GameState::new(&rules, &setup, 3).unwrap();
    assert_eq!(state.treasury(RED), Some(&[2000][..]));
    assert_eq!(state.bonus(RED), None);
    assert_eq!(state.handicap(RED), Some(Handicap::Severe));
    assert_eq!(state.handicap(PlayerId::new(2)), None);
    // Nothing drawn: the heroes and the adventure as without the choices.
    assert_eq!(state.adventure(), plain.adventure());
}

// covers: GAM-BON-002
#[test]
fn the_bonus_gold_adds_a_hundred_times_five_to_ten() {
    let rules = start_rules();
    let plain = start_setup(&rules);
    let mut setup = plain.clone();
    setup.players[0].bonus = Some(BonusChoice::Gold);
    let mut seen = [false; 11];
    for seed in 0..64 {
        let before = gold(&GameState::new(&rules, &plain, seed).unwrap(), RED);
        let state = GameState::new(&rules, &setup, seed).unwrap();
        let added = gold(&state, RED) - before;
        assert_eq!(added % 100, 0);
        seen[usize::try_from(added / 100).unwrap()] = true;
        assert_eq!(state.bonus(RED), Some(Bonus::Gold));
        assert_eq!(state.bonus(BLUE), None);
    }
    assert_eq!(
        seen,
        [
            false, false, false, false, false, true, true, true, true, true, true
        ]
    );
}

// covers: GAM-BON-003
#[test]
fn the_bonus_resource_adds_the_factions_draw() {
    let rules = start_rules();
    let plain = start_setup(&rules);
    let mut setup = plain.clone();
    setup.players[0].bonus = Some(BonusChoice::Resource);
    let mut seen = [false; 7];
    for seed in 0..64 {
        let before = gold(&GameState::new(&rules, &plain, seed).unwrap(), RED);
        let state = GameState::new(&rules, &setup, seed).unwrap();
        seen[usize::try_from(gold(&state, RED) - before).unwrap()] = true;
        assert_eq!(state.bonus(RED), Some(Bonus::Resource));
    }
    assert_eq!(seen, [false, false, false, true, true, true, true]);
}

// covers: GAM-BON-003
#[test]
fn a_random_faction_the_resource_reads_is_drawn_at_the_build_and_kept() {
    let rules = start_rules();
    let plain = start_setup(&rules);
    // Blue's Random choice no start reads: drawn at its first tavern fill without the bonus.
    assert_eq!(plain.players[1].start.choice, Some(FactionChoice::Random));
    let mut setup = plain.clone();
    setup.players[1].bonus = Some(BonusChoice::Resource);
    for seed in 0..8 {
        let state = GameState::new(&rules, &setup, seed).unwrap();
        let faction = state.player_tavern(BLUE).unwrap().faction;
        assert_eq!(faction, Some(town(&rules)));
        let before = gold(&GameState::new(&rules, &plain, seed).unwrap(), BLUE);
        assert!((3..=6).contains(&(gold(&state, BLUE) - before)));
    }
    // A player without a choice gets nothing, and the bonus stays Resource.
    let plain_rules = plain_start_rules();
    let mut setup = self::setup();
    assert_eq!(setup.players[1].start.factions, FactionSet::EMPTY);
    setup.players[1].bonus = Some(BonusChoice::Resource);
    let state = GameState::new(&plain_rules, &setup, 5).unwrap();
    assert_eq!(state.treasury(BLUE), Some(&[2000][..]));
    assert_eq!(state.bonus(BLUE), Some(Bonus::Resource));
    // A faction without an entry gets nothing either.
    let bare = rules_with_adventure(towns_core_pack(false), &town_pack(false), |pack| {
        with_start(pack);
        pack.bonus_resources.clear();
    });
    let mut setup = start_setup(&bare);
    let before = gold(&GameState::new(&bare, &setup, 5).unwrap(), RED);
    setup.players[0].bonus = Some(BonusChoice::Resource);
    assert_eq!(
        gold(&GameState::new(&bare, &setup, 5).unwrap(), RED),
        before
    );
}

// covers: GAM-BON-004
#[test]
fn the_bonus_artifact_is_a_treasure_on_the_first_hero_marked_before_the_merchants() {
    let rules = start_rules();
    let plain = start_setup(&rules);
    let mut setup = plain.clone();
    setup.players[0].bonus = Some(BonusChoice::Artifact);
    // The ring is worn, the charm carried.
    let mut worn = 0;
    for seed in 0..16 {
        let before = held(&GameState::new(&rules, &plain, seed).unwrap(), 0);
        let state = GameState::new(&rules, &setup, seed).unwrap();
        let after = held(&state, 0);
        assert_eq!(after.len(), before.len() + 1);
        let given = *after.iter().find(|a| !before.contains(a)).unwrap();
        assert_eq!(
            rules.core().artifact(given).unwrap().class,
            ArtifactClass::Treasure
        );
        assert_eq!(state.bonus(RED), Some(Bonus::Artifact));
        // Which it is and where is told its owner alone (E24 M6 T9), and hidden in another's believed
        // world; the hash is the hero's artifacts' alone.
        let told = state.bonus_artifact(RED).unwrap();
        assert_eq!((told.hero, told.artifact), (HeroId::new(0), given));
        let details = state.hero(told.hero).unwrap();
        let at = match told.place {
            ArtifactPlace::Worn(at) => details.worn[at.0],
            ArtifactPlace::Backpack(at) => details.backpack.get(at).copied(),
        };
        assert_eq!(at.map(|item| item.artifact), Some(given));
        worn += usize::from(matches!(told.place, ArtifactPlace::Worn(_)));
        let sees = |player| observe(&state, &rules, Viewer::Player(player)).bonus_artifact;
        assert_eq!([sees(RED), sees(BLUE)], [Some(told), None]);
        assert_eq!(state.bonus_artifact(BLUE), None);
        let believed = |player| state.world(&rules, player, seed).bonus_artifact(RED);
        assert_eq!([believed(RED), believed(BLUE)], [Some(told), None]);
        // Marked given before the merchants' first treasure, drawn from the other unbanned one
        // (the charm and the ring).
        assert_ne!(state.adventure().merchants_stock()[0], Some(given));
    }
    assert!((1..16).contains(&worn), "{worn}");
}

// covers: GAM-BON-003
#[test]
fn a_random_faction_no_start_reads_is_drawn_for_the_resource() {
    let rules = start_rules();
    let mut plain = start_setup(&rules);
    // Blue's Random choice: its town fixed, no random hero, so the build draws none.
    plain.towns[1].faction = TownFaction::Fixed(town(&rules));
    let untouched = GameState::new(&rules, &plain, 0).unwrap();
    assert_eq!(
        untouched.player_tavern(BLUE).unwrap().faction,
        Some(town(&rules))
    );
    let mut setup = plain.clone();
    setup.players[1].bonus = Some(BonusChoice::Resource);
    for seed in 0..8 {
        let state = GameState::new(&rules, &setup, seed).unwrap();
        assert_eq!(
            state.player_tavern(BLUE).unwrap().faction,
            Some(town(&rules))
        );
        let before = gold(&GameState::new(&rules, &plain, seed).unwrap(), BLUE);
        assert!((3..=6).contains(&(gold(&state, BLUE) - before)));
    }
}

// covers: GAM-BON-004
#[test]
fn a_draw_that_finds_no_artifact_gives_nothing() {
    let rules = start_rules();
    let mut setup = start_setup(&rules);
    // Every artifact banned: the picker's fallback finds none.
    setup.banned_artifacts = (0..rules.core().artifacts().len())
        .filter_map(ArtifactTypeId::from_index)
        .collect();
    let plain = GameState::new(&rules, &setup, 3).unwrap();
    setup.players[0].bonus = Some(BonusChoice::Artifact);
    let state = GameState::new(&rules, &setup, 3).unwrap();
    assert_eq!(held(&state, 0), held(&plain, 0));
    assert_eq!(state.bonus(RED), Some(Bonus::Artifact));
    assert_eq!(state.bonus_artifact(RED), None);
}

// covers: GAM-BON-004
#[test]
fn the_first_hero_is_the_first_placed_not_the_lists_first() {
    let rules = plain_start_rules();
    let mut setup = setup();
    // Red's first placed hero is the sage (id 0), its list's first the earlier type (id 1).
    let sage = rules.core().hero_type_by_key("t:sage").unwrap();
    let mut second = setup.heroes[0].clone();
    second.pos = Pos::new(0, 2, 0);
    setup.heroes[0].hero_type = Some(sage);
    setup.heroes.insert(1, second);
    let plain = GameState::new(&rules, &setup, 2).unwrap();
    setup.players[0].bonus = Some(BonusChoice::Artifact);
    let state = GameState::new(&rules, &setup, 2).unwrap();
    assert_eq!(
        state.adventure().hero_list(RED).first(),
        Some(&HeroId::new(1))
    );
    assert_eq!(held(&state, 0).len(), held(&plain, 0).len() + 1);
    assert_eq!(held(&state, 1), held(&plain, 1));
}

// covers: GAM-BON-004
#[test]
fn a_human_picks_hero_at_a_generating_main_town_is_its_first() {
    let rules = start_rules();
    let mut setup = start_setup(&rules);
    let sage = rules.core().hero_type_by_key("t:sage").unwrap();
    setup.players[0].start.main_town = Some(MainTown {
        town: TownId::new(0),
        generates_hero: true,
    });
    setup.players[0].start.random_hero = false;
    setup.players[0].start.pick = Some(sage);
    setup.players[0].bonus = Some(BonusChoice::Artifact);
    // The types a main town's draw may take (as the town tests' `generating`).
    setup.allowed_heroes = ["t:gunner", "t:sage"]
        .iter()
        .map(|k| rules.core().hero_type_by_key(k).unwrap())
        .collect();
    let state = GameState::new(&rules, &setup, 4).unwrap();
    // The placed hero 0 keeps its own; the main town's (id 2, the pick) gets the treasure.
    let plain = {
        let mut plain = setup.clone();
        plain.players[0].bonus = None;
        GameState::new(&rules, &plain, 4).unwrap()
    };
    assert_eq!(state.hero(HeroId::new(2)).unwrap().hero_type, sage);
    assert_eq!(held(&state, 0), held(&plain, 0));
    assert_eq!(held(&state, 2).len(), held(&plain, 2).len() + 1);
    // A Random pick (none): the first placed hero.
    setup.players[0].start.pick = None;
    let state = GameState::new(&rules, &setup, 4).unwrap();
    assert_eq!(held(&state, 0).len(), held(&plain, 0).len() + 1);
}

// covers: GAM-BON-004
#[test]
fn an_artifact_bonus_without_a_hero_gives_nothing_and_stays_artifact() {
    let rules = start_rules();
    let mut setup = start_setup(&rules);
    setup.heroes.retain(|hero| hero.owner != RED);
    let before = GameState::new(&rules, &setup, 6).unwrap();
    setup.players[0].bonus = Some(BonusChoice::Artifact);
    let state = GameState::new(&rules, &setup, 6).unwrap();
    assert_eq!(state.bonus(RED), Some(Bonus::Artifact));
    // Nothing drawn: the merchants' stock and every hero as without the bonus (ADV-QUIRK-70).
    assert_eq!(
        state.adventure().merchants_stock(),
        before.adventure().merchants_stock()
    );
    assert_eq!(state.treasury(RED), before.treasury(RED));
}

// covers: GAM-BON-001
#[test]
fn random_draws_every_kind_with_a_hero_and_gold_or_resource_without() {
    let rules = start_rules();
    let mut setup = start_setup(&rules);
    setup.players[0].bonus = Some(BonusChoice::Random);
    let kinds = |setup: &GameSetup| {
        let mut kinds: Vec<Bonus> = (0..48)
            .filter_map(|seed| GameState::new(&rules, setup, seed).unwrap().bonus(RED))
            .collect();
        kinds.sort_by_key(|&kind| kind as u8);
        kinds.dedup();
        kinds
    };
    assert_eq!(
        kinds(&setup),
        [Bonus::Artifact, Bonus::Gold, Bonus::Resource]
    );
    // D-91 (decision 55): without a first hero never the Artifact.
    setup.heroes.retain(|hero| hero.owner != RED);
    assert_eq!(kinds(&setup), [Bonus::Gold, Bonus::Resource]);
}

// covers: GAM-HCP-001
#[test]
fn a_handicap_keeps_85_or_70_percent_of_each_amount_after_the_bonus() {
    let rules = start_rules();
    let plain = start_setup(&rules);
    let row = gold(&GameState::new(&rules, &plain, 0).unwrap(), RED);
    for (handicap, kept) in [(Handicap::Mild, 85_u8), (Handicap::Severe, 70)] {
        let mut setup = plain.clone();
        setup.players[0].handicap = handicap;
        let state = GameState::new(&rules, &setup, 0).unwrap();
        assert_eq!(gold(&state, RED), row * u32::from(kept) / 100);
        assert_eq!(state.handicap(RED), Some(handicap));
        assert_eq!(state.handicap(BLUE), Some(Handicap::None));
        // The bonus first, then the cut of the sum.
        setup.players[0].bonus = Some(BonusChoice::Gold);
        let state = GameState::new(&rules, &setup, 0).unwrap();
        let mut bonus = plain.clone();
        bonus.players[0].bonus = Some(BonusChoice::Gold);
        let sum = gold(&GameState::new(&rules, &bonus, 0).unwrap(), RED);
        let cut = X87::int(u64::from(sum)).times(share(kept)).trunc();
        assert_eq!(u64::from(gold(&state, RED)), cut);
    }
}

// covers: GAM-HCP-001, GAM-BON-001
#[test]
fn every_viewer_sees_each_players_handicap_and_drawn_bonus() {
    // E10 T15c (increment 3's design note §46): public, as the original's in-play scenario
    // information shows every colour's; a player without a choice shows none.
    let rules = start_rules();
    let mut setup = start_setup(&rules);
    setup.players[0].bonus = Some(BonusChoice::Random);
    setup.players[0].handicap = Handicap::Mild;
    setup.players[1].handicap = Handicap::Severe;
    let state = GameState::new(&rules, &setup, 3).unwrap();
    let drawn = state.bonus(RED);
    assert!(drawn.is_some());
    for viewer in [RED, BLUE] {
        let seen = observe(&state, &rules, Viewer::Player(viewer));
        let choices: Vec<_> = seen.players.iter().map(|p| (p.handicap, p.bonus)).collect();
        assert_eq!(choices, [(Handicap::Mild, drawn), (Handicap::Severe, None)]);
    }
}

// covers: GAM-HCP-001
#[test]
fn the_shares_are_the_originals_doubles() {
    // A double below 1 and at least one half is its mantissa over 2⁵³: multiplying by 2⁵³ is
    // exact in the x87's 53 bits.
    let mantissa = |kept| share(kept).times(X87::int(1 << 53)).trunc();
    assert_eq!(mantissa(85), MILD_MANTISSA);
    assert_eq!(mantissa(70), SEVERE_MANTISSA);
}

// covers: GAM-HCP-001
#[test]
fn severes_share_truncates_one_below_seventy_percent_for_some_amounts() {
    // A-65 accepted (`ADV-QUIRK-69`): 90, 170, 180 and 330 give one less than 7r/10; 100 and
    // 20 000 give it; Mild's never.
    let cut = |r: u64, kept| X87::int(r).times(share(kept)).trunc();
    for (r, cut70) in [
        (90, 62),
        (170, 118),
        (180, 125),
        (330, 230),
        (100, 70),
        (20_000, 14_000),
    ] {
        assert_eq!(cut(r, 70), cut70);
    }
    assert_eq!(cut(20, 85), 17);
}

proptest! {
    // covers: GAM-HCP-001
    /// The cut equals the exact product of the amount and the double, truncated: Mild's
    /// floor(85 r / 100) below 2 000 000 (survey `E10-bonus.md` §1.6), Severe's floor(7 r / 10)
    /// or one less.
    #[test]
    fn the_handicaps_cut_equals_the_53_bit_product(r in 0_u64..2_000_000) {
        let cut = |kept| X87::int(r).times(share(kept)).trunc();
        prop_assert_eq!(cut(85), r * 85 / 100);
        let exact = r * 7 / 10;
        prop_assert!(cut(70) == exact || cut(70) + 1 == exact);
        // The product of the mantissa, exact in integers, truncated by the same bound.
        let product = u128::from(r) * u128::from(SEVERE_MANTISSA);
        let floor = u64::try_from(product >> 53).unwrap();
        prop_assert!(cut(70) == floor || cut(70) == floor + 1);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]
    // covers: GAM-BON-001, GAM-HCP-001
    /// Increment 3's design note §50 (decision 58; E10 T17's audit): with no bonus and no handicap
    /// a game plays as before. On random setups (the seed, the difficulty, each seat human or a
    /// computer), the start's parameters draw nothing at the build and cut nothing on any day: the
    /// state is the one a part without them builds, day after day through a week's start. The
    /// towns' rows have no computer factors (1/1, no quarter, no sevenths), so only the start's
    /// parameters differ.
    #[test]
    fn without_a_choice_the_starts_parameters_change_nothing(
        seed in any::<u64>(),
        difficulty in 0_u8..2,
        humans in proptest::array::uniform2(any::<bool>()),
        days in 1_usize..10,
    ) {
        let with = start_rules();
        let without = rules_with_adventure(towns_core_pack(false), &town_pack(false), |_| {});
        let mut setup = start_setup(&with);
        setup.difficulty = difficulty;
        for (player, human) in setup.players.iter_mut().zip(humans) {
            player.human = human;
        }
        let mut chosen = GameState::new(&with, &setup, seed).unwrap();
        let mut plain = GameState::new(&without, &setup, seed).unwrap();
        prop_assert_eq!(hash_of(&chosen), hash_of(&plain));
        for _ in 0..days {
            for player in [RED, BLUE] {
                chosen.end_turn(&with, player, &mut Vec::new()).unwrap();
                plain.end_turn(&without, player, &mut Vec::new()).unwrap();
            }
            prop_assert_eq!(hash_of(&chosen), hash_of(&plain));
        }
        prop_assert_eq!(chosen.bonus(RED), None);
        prop_assert_eq!(chosen.handicap(BLUE), Some(Handicap::None));
    }
}

// covers: GAM-BON-001, GAM-HCP-001
#[test]
fn the_handicap_and_the_drawn_bonus_hash_only_when_set() {
    let rules = start_rules();
    let plain = start_setup(&rules);
    let hash = |state: &GameState| hash_of(state);
    let base = GameState::new(&rules, &plain, 9).unwrap();
    for edit in [
        (|s: &mut GameSetup| s.players[0].handicap = Handicap::Mild) as fn(&mut GameSetup),
        |s| s.players[0].handicap = Handicap::Severe,
        |s| s.players[1].bonus = Some(BonusChoice::Artifact),
    ] {
        let mut setup = plain.clone();
        edit(&mut setup);
        let state = GameState::new(&rules, &setup, 9).unwrap();
        assert_ne!(hash(&state), hash(&base));
    }
    // The same treasuries and heroes, a different drawn kind or handicap: a different hash.
    let mut mild = GameState::new(&rules, &plain, 9).unwrap();
    let mut severe = mild.clone();
    mild.set_start_choices(RED, Handicap::Mild, None);
    severe.set_start_choices(RED, Handicap::Severe, None);
    assert_ne!(hash(&mild), hash(&severe));
    let mut gold = mild.clone();
    let mut resource = mild.clone();
    gold.set_start_choices(BLUE, Handicap::None, Some(Bonus::Gold));
    resource.set_start_choices(BLUE, Handicap::None, Some(Bonus::Resource));
    assert_ne!(hash(&gold), hash(&resource));
    // Neither set: the encoding of a player before E10 T15a.
    let mut cleared = mild;
    cleared.set_start_choices(RED, Handicap::None, None);
    assert_eq!(hash(&cleared), hash(&base));
}
