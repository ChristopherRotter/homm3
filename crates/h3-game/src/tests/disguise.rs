//! Tests of Disguise on the hero quick view (ADV-INF-008; E12 T33, increment 3's design note §46,
//! E12 decision 16): the stacks a disguised hero shows ([`shown_stacks`]) at each Disguise level
//! and both view levels; to an enemy always, to an ally under `ADV-QUIRK-83` (its army by slot
//! withheld) but in its open meeting, never to the owner; the views told after a cast, a lower
//! recast and the new day's clear. The shipped packs' AI values (`ADV-QUIRK-84`) and Expert's
//! factions there: `h3-map`'s `tests/disguise.rs`. Since E12 T35 the property of increment 3's
//! design note §52 (criterion 6): random armies, Disguise and Visions levels, every viewer.

use h3_adventure::AdventureSpell;
use h3_content::{CreatureFlag, HeroEffectDef};
use h3_heroes::HeroChange;
use proptest::prelude::*;

use super::casts::{cast, cast_core_with, cast_rules_edited, cast_rules_on, ground};
use super::decisions::{CLOSE, move_hero};
use super::glance::{glanced, quick, told, told_at};
use super::*;
use crate::shown_stacks;

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);
/// Red's hero, the caster.
const HERO: HeroId = HeroId::new(0);
const GOG: CreatureTypeId = CreatureTypeId::from_raw(1);
const CART: CreatureTypeId = CreatureTypeId::from_raw(2);
const ELF: CreatureTypeId = CreatureTypeId::from_raw(3);

/// The casts' core ([`cast_core_with`]) with the creatures' AI values and factions: the imp and
/// the elf the town's, worth 50 each; the gog factionless, worth 200; the cart a factionless war
/// machine worth 900; and the profile `t:disguise` with `ADV-QUIRK-83` on.
fn disguise_core(profile: &str) -> Arc<Ruleset> {
    Arc::new(cast_core_with(profile, |pack| {
        disguise_pack(pack, [50, 200, 900, 50]);
    }))
}

/// [`disguise_core`]'s changes to the casts' pack, the imp, the gog, the cart and the elf worth
/// `values` in that order.
fn disguise_pack(pack: &mut ContentPack, [imp, gog, cart, elf]: [u32; 4]) {
    let worth = |def: &mut CreatureDef, faction: Option<&str>, value| {
        def.info.faction = faction.map(key);
        def.info.ai_value = value;
    };
    worth(&mut pack.creatures[0], Some("t:town"), imp);
    worth(&mut pack.creatures[1], None, gog);
    worth(&mut pack.creatures[2], None, cart);
    pack.creatures.push(CreatureDef {
        key: key("t:elf"),
        speed: 5,
        info: CreatureInfoDef {
            faction: Some(key("t:town")),
            ai_value: elf,
            ..CreatureInfoDef::default()
        },
    });
    pack.profiles.push(ProfileDef {
        key: key("t:disguise"),
        quirks: vec![("quirk.adventure.disguise_to_allies".to_string(), true)],
    });
}

/// The casts' rules over [`disguise_core`] under `profile`, Disguise bound to `t:summon` (an air
/// spell of level 1, 8 points).
fn disguise_rules(profile: &str) -> GameRuleset {
    cast_rules_on(disguise_core(profile), |spells| {
        spells[2].effect = AdventureSpell::Disguise;
    })
}

/// [`setup`]'s game: red's hero on (0, 0) with 10 imps and 120 gogs knows Disguise with 30
/// points, on Magic Plains when `plains` (an Expert cast); red without a faction (a choice needs
/// a town record, which the casts' rules lack: the faction's best is the first test's); blue's
/// hero on (2, 2), on red's team when `allied`.
fn disguised_game(rules: &GameRuleset, plains: bool, allied: bool) -> GameState {
    let core = rules.core();
    let mut setup = setup();
    setup.heroes[0].details.spells = Some(vec![core.spell_by_key("t:summon").unwrap()]);
    setup.heroes[0].army = HeroArmy::Custom(vec![
        ArmyStack {
            slot: 0,
            creature: IMP,
            count: 10,
        },
        ArmyStack {
            slot: 1,
            creature: GOG,
            count: 120,
        },
    ]);
    if plains {
        setup.map.objects = vec![ground(rules, "t:plains_ground", Pos::new(0, 0, 0))];
    }
    if allied {
        setup.players[1].team = 0;
    }
    let mut state = GameState::new(rules, &setup, 7).unwrap();
    let points = HeroChange::SetSpellPoints(30);
    state.change_hero(core, HERO, None, points, &mut NoopSink);
    if allied {
        // E10 decision 27: the allied pair's game would end at its first check.
        state = state.endless_if_one_team();
    }
    state
}

/// Red's Disguise cast.
fn disguise(rules: &GameRuleset) -> GameCommand {
    cast(rules, "t:summon", None)
}

/// The view `army` shows at `level` with every stack as `creature`, its counts 0 when `hidden`.
fn as_one(
    rules: &GameRuleset,
    army: &[ArmyStack],
    (creature, hidden): (CreatureTypeId, bool),
    level: u8,
) -> Vec<GarrisonStackView> {
    let words = rules.adventure().params().monsters().unwrap();
    (army.iter())
        .map(|stack| {
            let count = if hidden { 0 } else { stack.count };
            GarrisonStackView {
                creature,
                count_word: Some(words.count_word(count)),
                count: (level == QUICK_TOP).then_some(count),
            }
        })
        .collect()
}

/// Red's hero's army.
fn red_army(state: &GameState) -> Vec<ArmyStack> {
    state.adventure().hero(HERO).unwrap().army.clone()
}

// covers: ADV-INF-008, ADV-INF-007
#[test]
fn each_disguise_level_shows_its_stacks_at_both_view_levels() {
    // `hero_displayed_army` 0x52EAD0 from 0x52EF5C: off the true stacks; 0 to 2 every stack the
    // army's most valuable type; 3 the owner's faction's most valuable creature; the count 0 from
    // 2 (0x52F12A), at level 1 the word of 0 (the first).
    let rules = disguise_rules("t:faithful");
    let (core, part) = (rules.core(), rules.adventure());
    let town = core.faction_by_key("t:town");
    let army = [
        ArmyStack {
            slot: 0,
            creature: IMP,
            count: 4,
        },
        ArmyStack {
            slot: 2,
            creature: GOG,
            count: 999,
        },
        ArmyStack {
            slot: 5,
            creature: IMP,
            count: 1000,
        },
    ];
    for level in [1, QUICK_TOP] {
        let shown =
            |disguise, faction| shown_stacks((core, part), (&army, disguise, faction), level);
        let words = part.params().monsters().unwrap();
        let true_view: Vec<_> = (army.iter())
            .map(|stack| GarrisonStackView {
                creature: stack.creature,
                count_word: Some(words.count_word(stack.count)),
                count: (level == QUICK_TOP).then_some(stack.count),
            })
            .collect();
        assert_eq!(shown(None, town), true_view);
        // None's and Basic's: the gog (200 to the imp's 50), the counts as they are.
        for disguise in [0, 1] {
            let view = shown(Some(disguise), town);
            assert_eq!(view, as_one(&rules, &army, (GOG, false), level));
        }
        // Advanced's: the counts 0, the first word.
        let view = shown(Some(2), town);
        assert_eq!(view, as_one(&rules, &army, (GOG, true), level));
        assert!(view.iter().all(|stack| stack.count_word == Some(0)));
        // Expert's: the town's best, the imp and the elf tied at 50, so the higher id, the elf;
        // a player without a faction the factionless creatures' best, the gog: the cart, worth
        // more, a war machine (0x52EFDF: the owner's faction −1 against each creature's −1).
        assert_eq!(
            shown(Some(3), town),
            as_one(&rules, &army, (ELF, true), level)
        );
        assert_eq!(
            shown(Some(3), None),
            as_one(&rules, &army, (GOG, true), level)
        );
        // Level 0 shows nothing, disguised or not.
        assert!(shown_stacks((core, part), (&army, Some(1), town), 0).is_empty());
    }
    // A tie below Expert: the first in slot order (0x52EF91's strict comparison).
    let pair = |first, second| {
        [(0, first), (1, second)].map(|(slot, creature)| ArmyStack {
            slot,
            creature,
            count: 7,
        })
    };
    let first =
        |army: &[ArmyStack]| shown_stacks((core, part), (army, Some(1), town), 1)[1].creature;
    assert_eq!(first(&pair(ELF, IMP)), ELF);
    assert_eq!(first(&pair(IMP, ELF)), IMP);
    // An empty army shows nothing; a lone war machine below Expert itself.
    assert!(shown_stacks((core, part), (&[], Some(3), town), 1).is_empty());
    let cart = [ArmyStack {
        slot: 0,
        creature: CART,
        count: 1,
    }];
    assert_eq!(
        shown_stacks((core, part), (&cart, Some(1), town), 1)[0].creature,
        CART
    );
}

// covers: ADV-INF-008, ADV-INF-007, ADV-SPL-002
#[test]
fn an_enemy_sees_a_disguised_hero_as_its_army_s_best_type_until_the_new_day() {
    let rules = disguise_rules("t:faithful");
    let mut state = disguised_game(&rules, false, false);
    let army = red_army(&state);
    let before = quick(&state, &rules, BLUE, HERO);
    assert_eq!(before.level, 1);
    assert_eq!(
        (before.stacks.iter().map(|s| s.creature)).collect::<Vec<_>>(),
        (army.iter().map(|s| s.creature)).collect::<Vec<_>>()
    );
    // A cast at None (level 0): blue sees every stack as the gog, its count's true word, told
    // after the cast's events.
    let events = told(&mut state, &rules, RED, disguise(&rules));
    assert_eq!(state.adventure().day_spells(HERO).disguise, Some(0));
    let view = quick(&state, &rules, BLUE, HERO);
    assert_eq!(
        view,
        HeroQuickView {
            level: 1,
            stacks: as_one(&rules, &army, (GOG, false), 1),
            facts: None,
            army: None,
        }
    );
    let at = told_at(&events, BLUE, HERO).unwrap();
    let glance = glanced(BLUE, HERO, &view);
    assert_eq!(events[at..at + glance.len()], glance[..]);
    // The owner's views stay true (`ADV-QUIRK-85`): no quick view of its own hero, its army as
    // it is.
    let own = observe(&state, &rules, Viewer::Player(RED));
    let info = own.heroes.iter().find(|info| info.id == HERO).unwrap();
    assert_eq!(info.quick, None);
    let mine = (own.adventure.heroes.iter()).find(|seen| seen.id == HERO);
    assert_eq!(mine.and_then(|seen| seen.own.as_ref()).unwrap().army, army);
    // Blue's world keeps red's hero's army as the view shows it (no count of 0).
    world::holds(&state, &rules);
    let seen = state.world(&rules, BLUE, world::WORLD_SEED);
    let kept = &seen.adventure().hero(HERO).unwrap().army;
    assert!(kept.iter().all(|stack| stack.creature == GOG));
    // The new day clears it: blue is told the true view again.
    told(&mut state, &rules, RED, GameCommand::EndTurn);
    let events = told(&mut state, &rules, BLUE, GameCommand::EndTurn);
    assert_eq!(state.adventure().day_spells(HERO).disguise, None);
    assert_eq!(quick(&state, &rules, BLUE, HERO), before);
    let at = told_at(&events, BLUE, HERO).unwrap();
    let glance = glanced(BLUE, HERO, &before);
    assert_eq!(events[at..at + glance.len()], glance[..]);
}

// covers: ADV-INF-008, ADV-INF-004
#[test]
fn expert_disguise_shows_the_owner_s_faction_s_best_with_the_counts_0_and_a_lower_recast_lowers_it()
{
    let rules = disguise_rules("t:faithful");
    let mut state = disguised_game(&rules, true, false);
    let army = red_army(&state);
    // On Magic Plains, Expert: red without a faction, the factionless creatures' best, the gog
    // (the cart a war machine), every count 0, at blue's level 1 the first word.
    assert_eq!(state.player_tavern(RED).unwrap().faction, None);
    told(&mut state, &rules, RED, disguise(&rules));
    assert_eq!(state.adventure().day_spells(HERO).disguise, Some(3));
    let view = quick(&state, &rules, BLUE, HERO);
    assert_eq!(view.stacks, as_one(&rules, &army, (GOG, true), 1));
    world::holds(&state, &rules);
    // Off the plains a recast at None lowers it (no recast is refused: ADV-QUIRK-54 is Fly's and
    // Water Walk's): the gog again, the true words, told.
    let step = Pos::new(1, 0, 0);
    told(&mut state, &rules, RED, move_hero(0, &[step]));
    let events = told(&mut state, &rules, RED, disguise(&rules));
    assert_eq!(state.adventure().day_spells(HERO).disguise, Some(0));
    let lower = quick(&state, &rules, BLUE, HERO);
    assert_eq!(lower.stacks, as_one(&rules, &army, (GOG, false), 1));
    let at = told_at(&events, BLUE, HERO).unwrap();
    let glance = glanced(BLUE, HERO, &lower);
    assert_eq!(events[at..at + glance.len()], glance[..]);
    world::holds(&state, &rules);
}

// covers: ADV-INF-008, GAM-TEM-004
// quirk: ADV-QUIRK-83
#[test]
fn an_ally_sees_the_disguise_without_the_army_by_slot_under_adv_quirk_83_and_true_without_it() {
    for (profile, flag) in [("t:disguise", true), ("t:faithful", false)] {
        let rules = disguise_rules(profile);
        let mut state = disguised_game(&rules, false, true);
        let army = red_army(&state);
        let before = quick(&state, &rules, BLUE, HERO);
        assert_eq!(
            (before.level, before.army.as_ref()),
            (QUICK_TOP, Some(&army))
        );
        let events = told(&mut state, &rules, RED, disguise(&rules));
        let view = quick(&state, &rules, BLUE, HERO);
        assert_eq!(view.level, QUICK_TOP);
        // The facts are not disguised: the hero's, its spell points after the cast.
        let facts = hero_facts_of(&state, &rules, HERO).unwrap();
        let quick_facts = QuickFacts {
            primary: facts.primary,
            mana: state.hero(HERO).unwrap().mana,
            morale: facts.morale,
            luck: facts.luck,
        };
        assert_eq!(view.facts, Some(quick_facts));
        if flag {
            // Under the flag: every stack the gog at its count (None's cast), the army withheld.
            assert_eq!(view.stacks, as_one(&rules, &army, (GOG, false), QUICK_TOP));
            assert_eq!(view.army, None);
        } else {
            // Without it: the true view, the army by slot.
            assert_eq!(
                (&view.stacks, view.army.as_ref()),
                (&before.stacks, Some(&army))
            );
        }
        let at = told_at(&events, BLUE, HERO).unwrap();
        let glance = glanced(BLUE, HERO, &view);
        assert_eq!(events[at..at + glance.len()], glance[..]);
        world::holds(&state, &rules);
    }
}

// covers: ADV-INF-008, GAM-TEM-003
// quirk: ADV-QUIRK-83
#[test]
fn an_ally_s_open_meeting_with_the_disguised_hero_shows_it_true_until_it_closes() {
    // E12 T33's agent's call: the exchange screen shows the army as it is, and the viewer's fold
    // builds the army by slot from the view's stacks, so the view is true while the meeting holds
    // the hero; disguised again at its close, each told after the command's events.
    let rules = disguise_rules("t:disguise");
    let mut state = disguised_game(&rules, true, true);
    let army = red_army(&state);
    told(&mut state, &rules, RED, disguise(&rules));
    let disguised = quick(&state, &rules, BLUE, HERO);
    assert_eq!(
        disguised.stacks,
        as_one(&rules, &army, (GOG, true), QUICK_TOP)
    );
    assert_eq!(disguised.army, None);
    told(&mut state, &rules, RED, GameCommand::EndTurn);
    // Blue's hero steps onto red's: blue's meeting with red's hero.
    let path = [Pos::new(1, 1, 0), Pos::new(0, 0, 0)];
    let events = told(&mut state, &rules, BLUE, move_hero(1, &path));
    assert_eq!(state.meeting_ally_of(BLUE), Some(HERO));
    let met = quick(&state, &rules, BLUE, HERO);
    let true_stacks = shown_stacks(
        (rules.core(), rules.adventure()),
        (&army, None, None),
        QUICK_TOP,
    );
    assert_eq!(
        (&met.stacks, met.army.as_ref()),
        (&true_stacks, Some(&army))
    );
    let parts = events
        .iter()
        .rposition(|e| matches!(e, GameEvent::MeetingPartSeen { .. }));
    let at = told_at(&events, BLUE, HERO).unwrap();
    assert!(parts.unwrap() < at);
    let glance = glanced(BLUE, HERO, &met);
    assert_eq!(events[at..at + glance.len()], glance[..]);
    world::holds(&state, &rules);
    // Closed: disguised again, told.
    let events = told(&mut state, &rules, BLUE, CLOSE);
    assert_eq!(state.meeting_ally_of(BLUE), None);
    assert_eq!(quick(&state, &rules, BLUE, HERO), disguised);
    let at = told_at(&events, BLUE, HERO).unwrap();
    let glance = glanced(BLUE, HERO, &disguised);
    assert_eq!(events[at..at + glance.len()], glance[..]);
    world::holds(&state, &rules);
}

/// Green, red's ally, in [`viewers_game`].
const GREEN: PlayerId = PlayerId::new(2);
/// Blue's hero, the enemy's, in [`viewers_game`].
const BLUES: HeroId = HeroId::new(1);
/// The creatures an army of the property holds (the cart, a war machine, in none).
const KINDS: [CreatureTypeId; 3] = [IMP, GOG, ELF];
/// The original's count words' thresholds (`creature_quantity_word` 0x44ADE0: below 5 the first,
/// from 1000 the ninth), [`viewers_rules`]' words.
const THRESHOLDS: [u32; 8] = [5, 10, 20, 50, 100, 250, 500, 1000];

/// The word of `count`: how many thresholds it reaches.
fn word(count: u32) -> Option<u8> {
    let reached = THRESHOLDS.iter().filter(|&&at| count >= at).count();
    u8::try_from(reached).ok()
}

/// The casts' rules over [`disguise_pack`]'s core, the imp, the gog and the elf worth `values` in
/// that order, the elf factionless here (so the gog and the elf are the factionless creatures but
/// the cart, a war machine worth 900), with Air Magic (the air school's mastery at its level),
/// under `t:disguise` (`ADV-QUIRK-83` on) when `flag`, else `t:faithful` (off); Visions bound to
/// `t:summon` and Disguise to `t:scuttle`, seven army slots and the original's count words.
fn viewers_rules(flag: bool, [imp, gog, elf]: [u32; 3]) -> GameRuleset {
    let profile = if flag { "t:disguise" } else { "t:faithful" };
    let core = cast_core_with(profile, |pack| {
        disguise_pack(pack, [imp, gog, 900, elf]);
        pack.creatures[3].info.faction = None;
        pack.skills.push(SecondarySkillDef {
            key: key("t:air_magic"),
            name: "Air".into(),
            levels: [1, 2, 3].map(|level| {
                vec![HeroEffectDef::SchoolMastery {
                    school: key("t:air"),
                    level,
                }]
            }),
        });
    });
    cast_rules_edited(Arc::new(core), |pack| {
        pack.spells[2].effect = AdventureSpell::Visions;
        pack.spells[3].effect = AdventureSpell::Disguise;
        let params = pack.params.as_mut().unwrap();
        params.army_slots = NonZeroU8::new(7).unwrap();
        params.monsters.as_mut().unwrap().count_words = THRESHOLDS.to_vec();
    })
}

/// [`setup`]'s game on [`viewers_rules`] with a third player, green, on red's team: red's hero on
/// (0, 0) with `army` knows Disguise, blue's on (2, 2) Visions, each with Air Magic at its level
/// (none at 0) and 30 spell points; green's hero on (0, 3). Red without a faction.
fn viewers_game(
    rules: &GameRuleset,
    army: &[ArmyStack],
    (disguise, visions): (u8, u8),
) -> GameState {
    let core = rules.core();
    let air = core.skill_by_key("t:air_magic").unwrap();
    let mut setup = setup();
    let mut green = setup.players[0];
    green.colour = 2;
    setup.players.push(green);
    let mut ally = setup.heroes[1].clone();
    ally.owner = GREEN;
    ally.pos = Pos::new(0, 3, 0);
    setup.heroes.push(ally);
    for (at, spell, level) in [(0, "t:scuttle", disguise), (1, "t:summon", visions)] {
        let details = &mut setup.heroes[at].details;
        details.spells = Some(vec![core.spell_by_key(spell).unwrap()]);
        details.skills = Some(if level == 0 {
            vec![]
        } else {
            vec![(air, level)]
        });
    }
    setup.heroes[0].army = HeroArmy::Custom(army.to_vec());
    let mut state = GameState::new(rules, &setup, 7).unwrap();
    for hero in [HERO, BLUES] {
        let points = HeroChange::SetSpellPoints(30);
        state.change_hero(core, hero, None, points, &mut NoopSink);
    }
    state
}

/// [`viewers_game`] played: red casts Disguise at `disguise` (none: no cast) and ends its turn,
/// then blue casts Visions at `visions` (none: no cast).
fn viewers_played(
    rules: &GameRuleset,
    army: &[ArmyStack],
    (disguise, visions): (Option<u8>, Option<u8>),
) -> GameState {
    let levels = (disguise.unwrap_or(0), visions.unwrap_or(0));
    let mut state = viewers_game(rules, army, levels);
    let core = rules.core();
    let cast = |hero, spell| GameCommand::Cast {
        hero,
        spell: core.spell_by_key(spell).unwrap(),
        target: None,
    };
    if disguise.is_some() {
        told(&mut state, rules, RED, cast(HERO, "t:scuttle"));
    }
    told(&mut state, rules, RED, GameCommand::EndTurn);
    if visions.is_some() {
        told(&mut state, rules, BLUE, cast(BLUES, "t:summon"));
    }
    state
}

/// What `viewer` observes of red's hero: its quick view, and its army as the map's hero view
/// holds it (the owner's alone, `OwnHeroView`).
fn seen_by(
    state: &GameState,
    rules: &GameRuleset,
    viewer: PlayerId,
) -> (Option<HeroQuickView>, Option<Vec<ArmyStack>>) {
    let seen = observe(state, rules, Viewer::Player(viewer));
    let quick = (seen.heroes.iter())
        .find(|info| info.id == HERO)
        .and_then(|info| info.quick.clone());
    let own = (seen.adventure.heroes.iter())
        .find(|hero| hero.id == HERO)
        .and_then(|hero| hero.own.as_ref())
        .map(|own| own.army.clone());
    (quick, own)
}

/// A random army of 1 to 7 stacks in the seven slots, empty slots between allowed, of
/// [`KINDS`]' creatures, the counts around the words' thresholds or up to 1500.
fn random_army() -> impl Strategy<Value = Vec<ArmyStack>> {
    let count = prop_oneof![1u32..=12, 1u32..=1500];
    let stack = (0..KINDS.len(), count);
    proptest::collection::vec(proptest::option::of(stack), 7)
        .prop_filter("a stack", |slots| slots.iter().any(Option::is_some))
        .prop_map(|slots| {
            (slots.into_iter().zip(0u8..))
                .filter_map(|(stack, slot)| {
                    stack.map(|(kind, count)| ArmyStack {
                        slot,
                        creature: KINDS[kind],
                        count,
                    })
                })
                .collect()
        })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// E12 T35, increment 3's design note §52 (criterion 6): random armies, Disguise and Visions
    /// levels and viewers. Red's hero holds a random army (1 to 7 stacks, empty slots between)
    /// and casts Disguise at a random level (off, or 0 to 3 by its Air Magic); blue, the enemy,
    /// casts Visions at a random level (none, or 0 to 3), so its view is at level 1 or 2; green
    /// is red's ally; `ADV-QUIRK-83` on (`t:disguise`) or off (`t:faithful`); the creatures' AI
    /// values random among 15, 50 and 200 (ties). Every view is the game's own projection
    /// (`observe`). (1) The owner's views are the true army, and it has no quick view of its own
    /// hero (ADV-INF-007, `ADV-QUIRK-85`). (2) A hero disguised to the viewer (an enemy always, an
    /// ally under `ADV-QUIRK-83`; ADV-INF-008) shows one type for every stack: below Expert a type
    /// of its army worth the most by the core's AI value, the first slot's on a tie; at Expert
    /// one chosen without its army (another army's view shows the same), for red, without a
    /// faction, the most valuable factionless creature but the cart, a war machine (the elf on
    /// a tie with the gog, the higher id); the counts 0 from Advanced; the army by slot withheld; the facts
    /// the hero's true ones (GAM-TEM-004 amended). (3) Not disguised to it (no Disguise, an ally
    /// with the flag off): the true types in slot order, the counts true at level 2, their words
    /// at level 1, an ally's army by slot exact. (4) At level 1 no view holds a count (the words
    /// alone), no facts and no army by slot. Level 2 for the team or Visions at Advanced or
    /// better (ADV-INF-005). Not built here: an owner with a faction (the casts' rules have no
    /// town part, and a chosen faction needs a town record, TWN-SET-001; the unit test above
    /// covers the faction's best) and an ally's open meeting (the unit test above).
    // covers: ADV-INF-007, ADV-INF-008, GAM-TEM-004
    // quirk: ADV-QUIRK-83
    #[test]
    fn a_disguised_hero_s_views_hide_its_army_from_the_viewers_it_is_disguised_to_alone(
        army in random_army(),
        other in random_army(),
        disguise in proptest::option::weighted(0.8, 0u8..4),
        visions in proptest::option::weighted(0.75, 0u8..4),
        flag in any::<bool>(),
        values in proptest::array::uniform3(proptest::sample::select(vec![15u32, 50, 200])),
    ) {
        let rules = viewers_rules(flag, values);
        let core = rules.core();
        let state = viewers_played(&rules, &army, (disguise, visions));
        // The fixture: the army as generated, the levels as cast, red without a faction.
        prop_assert_eq!(&red_army(&state), &army);
        prop_assert_eq!(state.adventure().day_spells(HERO).disguise, disguise);
        prop_assert_eq!(state.adventure().day_spells(BLUES).visions, visions);
        prop_assert_eq!(state.player_tavern(RED).and_then(|tavern| tavern.faction), None);
        let value = |creature| core.creature(creature).unwrap().ai_value;
        // (1) The owner: the true army, no quick view of its own hero.
        prop_assert_eq!(seen_by(&state, &rules, RED), (None, Some(army.clone())));
        // Expert's type as another army shows it, the owner and its faction the same.
        let expert = (disguise == Some(3)).then(|| {
            let again = viewers_played(&rules, &other, (disguise, None));
            seen_by(&again, &rules, BLUE).0.map(|view| view.stacks[0].creature)
        });
        let facts = hero_facts_of(&state, &rules, HERO).unwrap();
        let true_facts = QuickFacts {
            primary: facts.primary,
            mana: state.hero(HERO).unwrap().mana,
            morale: facts.morale,
            luck: facts.luck,
        };
        for viewer in [GREEN, BLUE] {
            let ally = viewer == GREEN;
            let (quick, own) = seen_by(&state, &rules, viewer);
            prop_assert_eq!(own, None);
            prop_assert!(quick.is_some());
            let view = quick.unwrap();
            let top = ally || visions.is_some_and(|level| level >= 2);
            prop_assert_eq!(view.level, if top { QUICK_TOP } else { 1 });
            prop_assert_eq!(view.facts, top.then_some(true_facts));
            prop_assert_eq!(view.stacks.len(), army.len());
            let disguised = disguise.filter(|_| !ally || flag);
            let by_slot = (ally && disguised.is_none()).then(|| army.clone());
            prop_assert_eq!(&view.army, &by_slot);
            let hidden = disguised.is_some_and(|level| level >= 2);
            for (shown, stack) in view.stacks.iter().zip(&army) {
                let count = if hidden { 0 } else { stack.count };
                prop_assert_eq!(shown.count_word, word(count));
                prop_assert_eq!(shown.count, top.then_some(count));
            }
            match disguised {
                // (3) The true types in slot order.
                None => {
                    for (shown, stack) in view.stacks.iter().zip(&army) {
                        prop_assert_eq!(shown.creature, stack.creature);
                    }
                }
                // (2) One type for every stack.
                Some(level) => {
                    let one = view.stacks[0].creature;
                    prop_assert!(view.stacks.iter().all(|shown| shown.creature == one));
                    if level < 3 {
                        let most = army.iter().map(|stack| value(stack.creature)).max();
                        let first = army.iter().find(|stack| Some(value(stack.creature)) == most);
                        prop_assert_eq!(Some(one), first.map(|stack| stack.creature));
                    } else {
                        let best = if value(GOG) > value(ELF) { GOG } else { ELF };
                        prop_assert_eq!(one, best);
                        let info = core.creature(one).unwrap();
                        prop_assert_eq!(info.faction, None);
                        prop_assert!(!info.flags.contains(CreatureFlag::WarMachine));
                        prop_assert_eq!(expert, Some(Some(one)));
                    }
                }
            }
            // (4) Level 1: the words alone.
            if !top {
                prop_assert!(view.stacks.iter().all(|shown| shown.count.is_none()));
                prop_assert!(view.stacks.iter().all(|shown| shown.count_word.is_some()));
                prop_assert_eq!((view.facts, &view.army), (None, &None));
            }
        }
    }
}
