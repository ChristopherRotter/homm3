//! Tests of the held artifact's read (GAM-HER-004, HER-ART-001, -005; E24 M6 T9, design note
//! `docs/epics/E24-design-m6.md` §6.61): the hero without it, where it goes, what refuses it, of the
//! player's own heroes and onto its open meeting's ally's alone.

use h3_heroes::{ArtifactPlace, Position, wearing};

use super::allies::{meet, setup_of};
use super::manage::{RED, RED_HERO, SECOND, art, game, manage_rules, manage_setup};
use super::*;

const fn worn(at: usize) -> ArtifactPlace {
    ArtifactPlace::Worn(Position(at))
}

const fn carried(at: usize) -> ArtifactPlace {
    ArtifactPlace::Backpack(at)
}

// covers: GAM-HER-004, HER-ART-001, HER-ART-005
#[test]
fn a_held_artifact_is_off_its_hero_and_goes_where_its_moves_do() {
    let rules = manage_rules();
    let state = game(&rules);
    let before = state.state_hash();
    let hero = |id| state.hero(id).unwrap();
    // The worn ring: off, its position takes it again, and it goes back there.
    let ring = held_artifact(&state, &rules, RED, (RED_HERO, worn(2)), RED_HERO).unwrap();
    assert_eq!(hero(RED_HERO).worn[2], Some(art(&rules, "t:ring")));
    assert_eq!(ring.details.worn[2], None);
    assert_eq!(ring.details.backpack, hero(RED_HERO).backpack);
    assert_eq!((ring.refusal, ring.back), (None, worn(2)));
    assert!(ring.takes.windows(2).all(|pair| pair[0] < pair[1]));
    // A carried one closes up, and is taken by the backpack it is off, full or not.
    let band = held_artifact(&state, &rules, RED, (RED_HERO, carried(0)), RED_HERO).unwrap();
    assert_eq!(band.details.backpack, hero(RED_HERO).backpack[1..]);
    assert_eq!(band.refusal, None);
    // Onto the player's other hero: its places, what it does without it.
    let other = held_artifact(&state, &rules, RED, (RED_HERO, carried(1)), SECOND).unwrap();
    assert_eq!(other.details.backpack, hero(RED_HERO).backpack[..1]);
    assert_eq!(other.refusal, None);
    // What the player sees of its heroes changes with it alone.
    let facts = observe(&state, &rules, Viewer::Player(RED));
    for (changed, now) in &ring.facts {
        let seen = facts.heroes.iter().find(|info| info.id == *changed);
        assert_ne!(seen.and_then(|info| info.facts.as_ref()), Some(now));
    }
    // Nothing there, no place at all, a hero not the player's, none such.
    let foreign = HeroId::new(1);
    let nobody = HeroId::new(99);
    for (off, onto) in [
        ((RED_HERO, worn(1)), RED_HERO),
        ((RED_HERO, worn(99)), RED_HERO),
        ((RED_HERO, carried(2)), RED_HERO),
        ((foreign, worn(2)), RED_HERO),
        ((nobody, worn(2)), RED_HERO),
        ((RED_HERO, worn(2)), foreign),
        ((RED_HERO, worn(2)), nobody),
    ] {
        assert_eq!(held_artifact(&state, &rules, RED, off, onto), None);
    }
    assert_eq!(state.state_hash(), before);
}

// covers: HER-ART-005, GAM-TEM-003
#[test]
fn a_held_artifact_goes_onto_a_combination_by_two_moves() {
    // E24 M6 T9 (design note §6.57): red's hero wears the ring and the band, its other hero the
    // pair, whose second position the band's stays worn on red's: the pair goes to a backpack
    // first, the wearer's, else the other's when that one is full, else nowhere.
    let rules = manage_rules();
    let most = usize::from(rules.core().hero_params().unwrap().backpack);
    let full = vec![art(&rules, "t:charm"); most];
    let lifted = |bags: [&[_]; 2], met: bool| {
        let mut setup = if met {
            setup_of(&rules, true)
        } else {
            manage_setup(&rules)
        };
        let worn = [vec!["t:ring", "t:band"], vec!["t:pair"]];
        for (hero, (worn, bag)) in [0, 2].into_iter().zip(worn.iter().zip(bags)) {
            let worn: Vec<_> = worn.iter().map(|key| art(&rules, key)).collect();
            setup.heroes[hero].details.artifacts = Some(HeroArtifactsSetup {
                worn: wearing(rules.core(), &worn),
                backpack: bag.to_vec(),
            });
        }
        let mut state = GameState::new(&rules, &setup, 1)
            .unwrap()
            .endless_if_one_team();
        if met {
            meet(&mut state, &rules);
        }
        let held = held_artifact(&state, &rules, RED, (RED_HERO, worn_at(&state)), SECOND).unwrap();
        (held.takes, held.lifts)
    };
    let at = Position(2);
    let one = &full[..1];
    let lift = |bag, index| vec![HeldLift { at, bag, index }];
    assert_eq!(lifted([one, one], false), (vec![], lift(SECOND, 1)));
    assert_eq!(lifted([one, &full], false), (vec![], lift(RED_HERO, 1)));
    assert_eq!(lifted([&full, &full], false), (vec![], vec![]));
    // Nothing goes off the met ally's hero.
    assert_eq!(lifted([one, one], true), (vec![], vec![]));
}

/// Where red's hero wears the ring.
fn worn_at(state: &GameState) -> ArtifactPlace {
    let hero = state.hero(RED_HERO).unwrap();
    worn(hero.worn.iter().position(Option::is_some).unwrap())
}

// covers: GAM-HER-004, GAM-TEM-003, HER-ART-005
#[test]
fn a_held_artifact_is_given_to_the_met_ally_and_a_full_backpack_refuses_it() {
    let rules = manage_rules();
    let most = usize::from(rules.core().hero_params().unwrap().backpack);
    let machine = art(&rules, "t:cart_art");
    for full in [false, true] {
        let mut setup = setup_of(&rules, true);
        let red = setup.heroes[0].details.artifacts.as_mut().unwrap();
        red.worn = wearing(rules.core(), &[machine]);
        if full {
            let artifacts = setup.heroes[2].details.artifacts.as_mut().unwrap();
            artifacts.backpack = vec![art(&rules, "t:charm"); most];
        }
        let mut state = GameState::new(&rules, &setup, 1)
            .unwrap()
            .endless_if_one_team();
        let off = (RED_HERO, carried(1));
        let asked = |state: &GameState| held_artifact(state, &rules, RED, off, SECOND);
        assert_eq!(asked(&state), None);
        meet(&mut state, &rules);
        let held = asked(&state).unwrap();
        assert_eq!(held.refusal, full.then_some(HeldRefusal::Full));
        // A war machine no backpack carries, its hero's own neither; its position takes it.
        for (onto, full) in [(SECOND, full), (RED_HERO, false)] {
            let off = (RED_HERO, worn(1));
            let held = held_artifact(&state, &rules, RED, off, onto).unwrap();
            let refusal = if full {
                HeldRefusal::Full
            } else {
                HeldRefusal::Large
            };
            assert_eq!(held.refusal, Some(refusal));
            // Its own place is no move (HER-ART-005): its screen's own to light.
            let takes = if onto == SECOND {
                vec![Position(1)]
            } else {
                vec![]
            };
            assert_eq!((held.takes, held.back), (takes, worn(1)));
        }
        // Nothing is taken off the ally's hero.
        let theirs = (SECOND, carried(0));
        assert_eq!(held_artifact(&state, &rules, RED, theirs, RED_HERO), None);
    }
}

// covers: GAM-TEM-005, GAM-TEM-003
#[test]
fn a_trade_s_other_player_sees_the_acting_one_s_hero_without_what_it_holds() {
    let rules = manage_rules();
    let mut state = trades::met(&rules);
    let hash = state.state_hash();
    let (ring, bag) = (worn(2), carried(0));
    // Red acts: its hero without the artifact, its facts as red reads them itself.
    for place in [ring, bag] {
        let seen = trade_held(&state, &rules, RED, place).unwrap();
        let own = held_artifact(&state, &rules, RED, (RED_HERO, place), RED_HERO).unwrap();
        assert_eq!((seen.hero, &seen.details), (RED_HERO, &own.details));
        let now = hero_facts_of(&state, &rules, RED_HERO);
        let without = own.facts.into_iter().find(|(hero, _)| *hero == RED_HERO);
        assert_eq!(seen.facts, without.map(|(_, facts)| facts).or(now));
    }
    // Nothing there; blue, who waits; then red, the action passed.
    assert_eq!(trade_held(&state, &rules, RED, worn(1)), None);
    let blues = carried(0);
    assert!(!state.hero(SECOND).unwrap().backpack.is_empty());
    assert_eq!(trade_held(&state, &rules, manage::BLUE, blues), None);
    trades::pass(&mut state, &rules, RED);
    let seen = trade_held(&state, &rules, manage::BLUE, blues).unwrap();
    assert_eq!(seen.hero, SECOND);
    assert_eq!(
        seen.details.backpack,
        state.hero(SECOND).unwrap().backpack[1..]
    );
    assert_eq!(trade_held(&state, &rules, RED, ring), None);
    trades::pass(&mut state, &rules, manage::BLUE);
    assert_eq!(state.state_hash(), hash);
    // No trade: the same two heroes met on one machine.
    let mut alone = game(&rules);
    assert_eq!(trade_held(&alone, &rules, RED, ring), None);
    alone = GameState::new(&rules, &setup_of(&rules, true), 1).unwrap();
    meet(&mut alone, &rules);
    assert_eq!(trade_held(&alone, &rules, RED, ring), None);
}

// covers: GAM-SPL-002, GAM-HER-004
#[test]
fn a_book_over_a_window_lists_what_the_hero_wears_there() {
    // E24 M6 T9 (`altar_worn_click` 0x5632A0): the ring grants a spell. Worn, off the hero its spell is
    // gone, on its other position there still; carried, put on it is there.
    let rules = manage::manage_rules_edited(&[], |pack| {
        let ring = pack.artifacts.iter_mut().find(|a| a.key == key("t:ring"));
        let grant = h3_content::SpellGrant::Spell(key("t:gate"));
        ring.unwrap().effects = vec![HeroEffect::Spells { grant }];
    });
    let book = |state: &GameState, moved: &[(ArtifactPlace, Option<Position>)]| {
        let book = book_with(state, &rules, RED, RED_HERO, moved)?;
        Some(book.iter().map(|s| s.spell).collect::<Vec<_>>())
    };
    let gate = vec![rules.core().spell_by_key("t:gate").unwrap()];
    let off = |place| (place, None);
    let on = |place, at| (place, Some(Position(at)));
    let mut state = game(&rules);
    let hash = state.state_hash();
    let (ring, band, charm) = (worn(2), carried(0), carried(1));
    assert_eq!(book(&state, &[]), Some(gate.clone()));
    assert_eq!(book(&state, &[off(ring)]), Some(vec![]));
    assert_eq!(book(&state, &[off(band)]), Some(gate.clone()));
    let both = [on(band, 2), on(ring, 3)];
    assert_eq!(book(&state, &both), Some(gate.clone()));
    // The charm, carried after the band, off with it: each by its own place.
    let all = [off(band), off(charm), off(ring)];
    assert_eq!(book(&state, &all), Some(vec![]));
    // Refused whole: nothing there, one named twice, more than it has, a position that does not
    // take it or is taken, another player's hero or none.
    let many = vec![off(band); 99];
    for moved in [
        &[off(worn(1))][..],
        &[off(carried(2))],
        &[off(ring), off(ring)],
        &many,
        &[on(band, 0)],
        &[on(band, 2)],
        &[on(band, 99)],
        &[on(worn(1), 3)],
    ] {
        assert_eq!(book(&state, moved), None, "{moved:?}");
    }
    for hero in [HeroId::new(1), HeroId::new(99)] {
        assert_eq!(book_with(&state, &rules, RED, hero, &[off(ring)]), None);
    }
    assert_eq!(state.state_hash(), hash);
    // The same as with the moves made, as the Altar's leave does; then the ring put on from there.
    let command = manage::artifact_move((RED_HERO, ring), (RED_HERO, carried(2)));
    let before = book(&state, &[off(ring)]);
    manage::run(&mut state, &rules, Actor::Player(RED), command).unwrap();
    assert_eq!(book(&state, &[]), before);
    assert_eq!(book(&state, &[on(carried(2), 3)]), Some(gate));
}
