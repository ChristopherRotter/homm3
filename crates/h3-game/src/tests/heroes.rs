//! Tests of the store of heroes (GAM-HER-001, E08 T18b): the defaults and the setup's
//! customisations, the war machines a starting army gives, full spell points, validation by the
//! hero model, the hash and the observation.

use std::string::String;
use std::sync::Arc;

use h3_content::SkillId;
use h3_heroes::{ArtifactInstance, DetailsError, HeroDetails, PrimarySkill, wearing};
use h3_kernel::hash::hash_of;

use super::*;
use crate::{HeroLook, HeroLooks, biography};

const GUNNER: HeroTypeId = HeroTypeId::from_raw(3);
const SAGE: HeroTypeId = HeroTypeId::from_raw(4);
const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);
const ONE: HeroId = HeroId::new(1);

fn art(rules: &GameRuleset, k: &str) -> ArtifactInstance {
    rules.core().artifact_by_key(k).unwrap().into()
}

/// Blue's hero's details when it is of `hero_type`, with the setup edited by `edit`.
fn details(
    rules: &GameRuleset,
    hero_type: HeroTypeId,
    seed: u64,
    edit: impl FnOnce(&mut GameHeroSetup),
) -> HeroDetails {
    let mut setup = setup();
    setup.heroes[1].hero_type = Some(hero_type);
    edit(&mut setup.heroes[1]);
    GameState::new(rules, &setup, seed)
        .unwrap()
        .hero(ONE)
        .unwrap()
        .clone()
}

// covers: GAM-HER-001, HER-MAN-001
#[test]
fn a_hero_without_customisations_gets_its_types_and_classs_defaults() {
    let rules = rules();
    let sage = details(&rules, SAGE, 3, |_| {});
    assert_eq!((sage.hero_type, sage.level), (SAGE, 1));
    assert_eq!(sage.primary, [1, 1, 1, 1], "the class's");
    let wits = rules.core().skill_by_key("t:wits").unwrap();
    assert_eq!(sage.skills, [(wits, 3)]);
    // Positions: the book 0, the machine 1, the rings 2 and 3.
    assert_eq!(
        sage.worn,
        [Some(art(&rules, "t:book")), None, None, None],
        "its type starts with a spell book"
    );
    assert!(sage.backpack.is_empty() && sage.spells.is_empty());
    // Spell points full: Knowledge 1 and Expert Wits (+100 %).
    assert_eq!(sage.mana, 20);
    let orrin = details(&rules, ORRIN, 3, |_| {});
    assert!(orrin.worn.iter().all(Option::is_none) && orrin.skills.is_empty());
    assert_eq!(orrin.mana, 10);
    // The experience is 40 to 90, drawn from the setup stream: the same seed, the same draw.
    let drawn: Vec<u32> = (0..200)
        .map(|seed| details(&rules, ORRIN, seed, |_| {}).experience)
        .collect();
    assert!(drawn.iter().all(|e| (40..=90).contains(e)));
    assert!(drawn.contains(&40) && drawn.contains(&90));
    assert_eq!(details(&rules, ORRIN, 7, |_| {}).experience, drawn[7]);
}

// covers: GAM-HER-001, GAM-SET-001
#[test]
fn a_war_machine_its_starting_army_gives_is_worn_as_its_artifact() {
    // The gunner's slots: imp, the cart, gog; the cart's roll gives its artifact.
    let cart = |chances: Vec<u8>, worn: Option<Vec<ArtifactInstance>>| {
        let rules = rules_with(chances, 2);
        details(&rules, GUNNER, 3, |hero| {
            hero.details.artifacts = worn.map(|worn| HeroArtifactsSetup {
                worn: wearing(rules.core(), &worn),
                backpack: vec![],
            });
        })
        .worn
    };
    let rules = rules();
    let cart_art = art(&rules, "t:cart_art");
    assert_eq!(
        cart(vec![100, 100], None),
        [None, Some(cart_art), None, None]
    );
    assert_eq!(cart(vec![0, 100], None), [None; 4]);
    // A custom army draws nothing: no machine.
    let custom = details(&rules, GUNNER, 3, |hero| {
        hero.army = HeroArmy::Custom(vec![ArmyStack {
            slot: 0,
            creature: IMP,
            count: 1,
        }]);
    });
    assert!(custom.worn.iter().all(Option::is_none));
    // A machine whose slot a worn artifact takes is not given twice.
    assert_eq!(
        cart(vec![100, 100], Some(vec![cart_art])),
        [None, Some(cart_art), None, None],
        "the slot is taken"
    );
}

/// The tests' rules with a Catapult (E12 T43): `t:catapult`, a war machine with the `catapult`
/// flag and its battle row, and its artifact in a slot of its own, after the others' positions.
fn catapult_rules() -> GameRuleset {
    let mut pack = core_pack(true);
    let mut machine = war_machine("t:catapult");
    machine.info.flags.push("catapult".into());
    pack.creatures.push(machine);
    pack.artifact_slots.push(ArtifactSlotDef {
        key: key("t:siege"),
        name: "Slot".into(),
        count: 1,
        backpack: false,
    });
    pack.artifacts.push(ArtifactDef {
        war_machine: Some(key("t:catapult")),
        ..artifact("t:catapult_art", "t:siege")
    });
    let core = Arc::new(Ruleset::compile(&[pack], "t:faithful").unwrap());
    let battle = battle_part_with(&core, 7, |pack| {
        // The cart's row, without its supply.
        let mut row = pack.creatures[2].clone();
        row.key = key("t:catapult");
        row.abilities.clear();
        pack.creatures.push(row);
    });
    GameRuleset::new(
        Arc::clone(&core),
        Arc::new(part(&core)),
        Arc::new(battle),
        no_towns(&core),
    )
    .unwrap()
}

// covers: GAM-HER-001, HER-WAR-001
#[test]
fn every_hero_wears_the_catapult_the_maps_own_artifacts_or_not() {
    let rules = catapult_rules();
    let [book, ring, catapult] = ["t:book", "t:ring", "t:catapult_art"].map(|k| art(&rules, k));
    let sage = |own: Option<&[ArtifactInstance]>| {
        let hero = details(&rules, SAGE, 3, |hero| {
            hero.details.artifacts = own.map(|own| HeroArtifactsSetup {
                worn: wearing(rules.core(), own),
                backpack: vec![],
            });
        });
        // No battle gets it by the artifact: the siege's Catapult is the battle's own.
        assert!(h3_heroes::war_machines(&hero, rules.core()).is_empty());
        hero.worn
    };
    // Positions: the book 0, the machine 1, the rings 2 and 3, the Catapult 4. The type's own
    // artifacts (E24 M6 T3b3), a map's, and a map's that names it: worn once.
    let worn = [Some(book), None, None, None, Some(catapult)];
    assert_eq!(sage(None), worn, "beside its type's spell book");
    let worn = [None, None, Some(ring), None, Some(catapult)];
    assert_eq!(sage(Some(&[ring])), worn, "beside the map's ring");
    assert_eq!(sage(Some(&[catapult, ring])), worn, "its place taken");
}

// covers: GAM-HER-001, HER-MAN-001
#[test]
fn the_setups_customisations_replace_the_defaults() {
    let rules = rules();
    let wits = rules.core().skill_by_key("t:wits").unwrap();
    let charm = art(&rules, "t:charm");
    let custom = details(&rules, SAGE, 3, |hero| {
        hero.details = HeroDetailsSetup {
            experience: Some(999),
            primary: Some([2, 3, 4, 8]),
            skills: Some(vec![(wits, 1)]),
            artifacts: Some(HeroArtifactsSetup {
                worn: wearing(rules.core(), &[]),
                backpack: vec![charm],
            }),
            spells: Some(vec![]),
            sex: None,
            look: HeroLook::default(),
            biography: None,
        };
    });
    assert_eq!(custom.experience, 999);
    assert_eq!(custom.primary, [2, 3, 4, 8]);
    assert_eq!(custom.skills, [(wits, 1)]);
    // Custom artifacts replace the type's spell book.
    assert!(custom.worn.iter().all(Option::is_none));
    assert_eq!(custom.backpack, [charm]);
    // Knowledge 8 and Basic Wits: 80 × 1.25.
    assert_eq!(custom.mana, 100);
}

// covers: GAM-HER-001
#[test]
fn the_hero_model_validates_the_details() {
    let mut setup = setup();
    setup.heroes[1].details.primary = Some([0, 0, 0, 100]);
    assert_eq!(
        setup.validate(&rules()),
        Err(GameSetupError::Hero(
            ONE,
            DetailsError::PrimaryAboveLimit(PrimarySkill::Knowledge)
        ))
    );
}

// covers: GAM-HER-001
#[test]
fn the_store_is_in_the_hash_and_shared_by_forks() {
    let rules = rules();
    let mut setup = setup();
    setup.heroes[0].details.experience = Some(100);
    let state = GameState::new(&rules, &setup, 3).unwrap();
    assert_eq!(state.heroes().len(), 2);
    assert_eq!(state.hero(HeroId::new(0)).unwrap().experience, 100);
    assert_eq!(state.hero(HeroId::new(2)), None);
    let fork = state.clone();
    assert!(Arc::ptr_eq(&fork.heroes()[0], &state.heroes()[0]));
    assert_eq!(fork.state_hash(), state.state_hash());
    assert_eq!(state.state_hash(), hash_of(&state));
    let changes: Vec<fn(&mut GameHeroSetup)> = vec![
        |h| h.details.experience = Some(101),
        |h| h.details.primary = Some([1, 1, 1, 2]),
        |h| h.details.skills = Some(vec![(SkillId::from_raw(0), 1)]),
        |h| {
            h.details.artifacts = Some(HeroArtifactsSetup {
                // The book on its position 0 of four.
                worn: vec![
                    Some(ArtifactInstance::from(ArtifactTypeId::from_raw(0))),
                    None,
                    None,
                    None,
                ],
                backpack: vec![],
            });
        },
        |h| {
            h.details.artifacts = Some(HeroArtifactsSetup {
                worn: vec![None; 4],
                backpack: vec![ArtifactInstance::from(ArtifactTypeId::from_raw(2))],
            });
        },
        |h| {
            h.details.artifacts = Some(HeroArtifactsSetup {
                worn: vec![None; 4],
                backpack: vec![ArtifactInstance::scroll(
                    ArtifactTypeId::from_raw(3),
                    SpellId::from_raw(0),
                )],
            });
        },
        |h| h.details.spells = Some(vec![SpellId::from_raw(0)]),
        |h| h.hero_type = Some(SAGE),
        |h| h.formation = Formation::Tight,
        // The heroes' looks (v47, E24 M6 T3a).
        |h| h.details.look.name = Some("Ser Bob".into()),
        |h| h.details.look.portrait = Some(0),
    ];
    for (i, change) in changes.iter().enumerate() {
        let mut other = setup.clone();
        change(&mut other.heroes[0]);
        let other = GameState::new(&rules, &other, 3).unwrap();
        assert_ne!(other.state_hash(), state.state_hash(), "change {i}");
    }
    // The battle bonuses (v15, E08 T60a) left the details with E08 T115a: the hero on the map's
    // (the adventure state hash v23).
}

// covers: GAM-HER-006
#[test]
fn every_viewer_sees_the_maps_looks_each_hero_its_own_over_its_types() {
    let rules = rules();
    let mut setup = setup();
    let look = |name: Option<&str>, portrait| HeroLook {
        name: name.map(String::from),
        portrait,
    };
    // Blue's Sage named on its body, its portrait its disposed type's; the Gunner's type a name
    // and a portrait, nothing of its own; an empty look of Orrin's type left out; a prisoner of
    // the Gunner's type with a portrait of its own; red's Orrin a portrait of its own alone.
    setup.heroes[0].details.look = look(None, Some(3));
    setup.heroes[1].hero_type = Some(SAGE);
    setup.heroes[1].details.look = look(Some("Ser Bob"), None);
    setup.hero_looks = vec![
        (SAGE, look(Some("Sage"), Some(5))),
        (ORRIN, HeroLook::default()),
        (GUNNER, look(Some("Gunnar"), Some(77))),
    ];
    let mut held = held(GUNNER);
    held.details.look = look(None, Some(9));
    imprison(&rules, &mut setup, (2, 0), held);
    let state = GameState::new(&rules, &setup, 3).unwrap();
    let looks = state.hero_looks();
    let prisoner = HeroId::new(2);
    // The hero a quest names the prisoner by is the build's (E12 T19, ADV-QST-009).
    assert_eq!(setup.prisoner_hero(0), prisoner);
    assert_eq!(
        **looks,
        HeroLooks {
            types: vec![
                (SAGE, look(Some("Sage"), Some(5))),
                (GUNNER, look(Some("Gunnar"), Some(77))),
            ],
            heroes: vec![
                (HeroId::new(0), look(None, Some(3))),
                (ONE, look(Some("Ser Bob"), None)),
                (prisoner, look(None, Some(9))),
            ],
        }
    );
    assert_eq!(looks.of(ONE, SAGE), look(Some("Ser Bob"), Some(5)));
    assert_eq!(looks.of(prisoner, GUNNER), look(Some("Gunnar"), Some(9)));
    assert_eq!(looks.of(HeroId::new(0), ORRIN), look(None, Some(3)));
    assert_eq!(looks.of(HeroId::new(8), ORRIN), HeroLook::default());
    assert_eq!(
        looks.of(HeroId::new(9), GUNNER),
        look(Some("Gunnar"), Some(77))
    );
    // Public and shared: each viewer's observation holds the game's table itself.
    for viewer in [RED, BLUE] {
        let seen = observe(&state, &rules, Viewer::Player(viewer)).hero_looks;
        assert!(Arc::ptr_eq(&seen, looks), "{viewer:?}");
    }
    assert!(HeroLooks::default().is_empty() && !looks.is_empty());
    // The state hash covers the types' looks (v47): without the disposed heroes' it differs.
    let mut bare = setup.clone();
    bare.hero_looks.clear();
    let bare = GameState::new(&rules, &bare, 3).unwrap();
    assert_ne!(bare.state_hash(), state.state_hash());
    assert_eq!(state.state_hash(), hash_of(&state));
}

// covers: GAM-HER-008
#[test]
fn a_hero_s_biography_of_the_map_s_is_told_to_its_owner_alone_its_own_over_its_type_s() {
    let rules = rules();
    let mut setup = setup();
    // Red's Orrin an empty text of its own over its type's; blue's Sage its type's.
    setup.heroes[0].details.biography = Some(String::new());
    setup.heroes[1].hero_type = Some(SAGE);
    setup.biographies = vec![
        (ORRIN, "A knight.".to_string()),
        (SAGE, "A sage.".to_string()),
        (SAGE, "Another.".to_string()),
    ];
    let state = GameState::new(&rules, &setup, 3).unwrap();
    let zero = HeroId::new(0);
    assert_eq!(biography(&state, RED, zero), Some(""));
    assert_eq!(biography(&state, BLUE, ONE), Some("A sage."));
    // Another player's hero, one the game has not: nothing, nor in the observation's looks.
    assert_eq!(biography(&state, BLUE, zero), None);
    assert_eq!(biography(&state, RED, ONE), None);
    assert_eq!(biography(&state, RED, HeroId::new(9)), None);
    assert!(state.hero_looks().is_empty());
    // A map that gives none: the client's own text. The state is the same game (no rule reads
    // one, so the hash holds none), a player's world keeps none.
    let mut bare = setup.clone();
    bare.heroes[0].details.biography = None;
    bare.biographies.clear();
    let bare = GameState::new(&rules, &bare, 3).unwrap();
    assert_eq!(biography(&bare, RED, zero), None);
    assert_eq!(bare.state_hash(), state.state_hash());
    assert_eq!(biography(&state.world(&rules, RED, 5), RED, zero), None);
}

// covers: GAM-HER-001
#[test]
fn a_player_sees_its_heroes_details_and_the_others_types() {
    let rules = rules();
    let mut setup = setup();
    setup.heroes[1].hero_type = Some(SAGE);
    let state = GameState::new(&rules, &setup, 3).unwrap();
    let red = observe(&state, &rules, Viewer::Player(RED));
    let blue = observe(&state, &rules, Viewer::Player(BLUE));
    let info = |o: &GameObservation, id: u16| {
        o.heroes
            .iter()
            .find(|h| h.id == HeroId::new(id))
            .unwrap()
            .clone()
    };
    assert_eq!(red.heroes.len(), 2);
    assert_eq!(info(&red, 0).details.as_deref(), state.hero(HeroId::new(0)));
    assert_eq!(info(&red, 1).hero_type, SAGE);
    assert_eq!(info(&red, 1).details, None);
    assert_eq!(info(&blue, 1).details.as_deref(), state.hero(ONE));
    assert_eq!(info(&blue, 0).details, None);
}
