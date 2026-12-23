//! What the engine tells a player of its own alone (E24 M6 T9, design-m6 §6.66; protocol v165), as
//! play reads it on one machine and over a server alike: whether a hero can still move after a
//! jump (ADV-MOV-018), its player's faction in its hero's popup under Expert Disguise (TWN-SET-001,
//! ADV-INF-008) and the Angelic Alliance another of a hero's owner's heroes wears in its stacks'
//! morale (GAM-HER-005). On the installation's archives (skipped without them).

use std::path::PathBuf;
use std::time::Duration;

use h3_contracts::PlayerId;
use h3_map_view::art::told::ToldArt;
use h3_map_view::casts::{Answered, played};
use h3_map_view::creature::{self, Sources};
use h3_map_view::engine;
use h3_map_view::hero as hero_view;
use h3_map_view::live::Cast;
use h3_map_view::timeline::Sea;
use h3_protocol::wire::game::{Decision, GameManifest, GameObservation, HeroInfo, Pos as WirePos};
use h3_render::Bugs;

use super::end::{kept as kept_of, seen};
use super::town::{Drawn, with_drawn, with_game};
use super::{Kept, online_view, red_view};
use crate::hot_seat::{HotSeat, UNLIMITED};
use crate::play::begin;
use crate::remote::tests::{rules as host_rules, uploaded_pair, uploaded_three};
use crate::window::Session;

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);
const BEGAN: u64 = 1_000;

/// Red's Elementalist of Expert Air Magic that knows Disguise and Dimension Door, seven Pikemen
/// and three Archers, west of a pond with one tile of land in it; Blue's hero in its sight.
const DOORS: &str = "size = 36\nterrain = \"grass\"\npatches = [{ terrain = \"water\", from = \
    [16, 10], to = [20, 14] }, { terrain = \"grass\", from = [18, 12], to = [18, 12] }]\n\
    heroes = [{ at = [14, 12], class = 17, spells = [4, 8], map_army = [[0, 7], [2, 3]], \
    map_primary = [1, 1, 10, 20], map_secondary = [[15, 3]] }, { at = [12, 9], owner = 1, \
    class = 9, map_army = [[0, 5]] }]\ntowns = [{ at = [6, 30], faction = 0, owner = 0, \
    buildings = \"fort\" }]\nview = [3, 6, 0]\n";
const ISLE: WirePos = at(18, 12);

/// Red's Knight beside Blue's Ranger, its ally, whose Minotaur, Dendroid and Archangel are of
/// three alignments; Blue's other hero, far off, wears the Angelic Alliance.
const ALLIES: &str = "size = 36\nterrain = \"grass\"\nheroes = [{ at = [10, 10], class = 0, \
    map_army = [[0, 10], [2, 6]] }, { at = [11, 10], owner = 1, class = 2, map_army = [[78, 4], \
    [22, 5], [13, 1]] }, { at = [30, 6], owner = 1, class = 0, map_army = [[0, 5]], worn = \
    [[3, 129]] }, { at = [30, 30], owner = 2, class = 9 }]\ntowns = [{ at = [31, 12], faction = 0, \
    owner = 2, buildings = \"fort\" }]\nteams = [0, 0, 1, 2, 3, 4, 5, 6]\nteams_in_map = true\n\
    view = [0, 0, 0]\n";

const fn at(x: u16, y: u16) -> WirePos {
    WirePos { x, y, level: 0 }
}

/// The view's first own hero.
fn first(view: &GameObservation) -> u16 {
    view.hero_list[0]
}

/// Own hero `hero`'s points left and whether it can still move, as the view has them.
fn left(s: &dyn Session, hero: u16) -> (u32, bool) {
    let view = s.view().unwrap();
    let on_map = view.adventure.heroes.iter().find(|h| h.id == hero);
    let own = on_map.unwrap().own.as_ref().unwrap();
    (own.movement, own.can_move)
}

/// Whether the reach of `hero` holds a tile, asked until the session answers.
fn reaches(s: &mut dyn Session, hero: u16) -> bool {
    for _ in 0..1_000 {
        if let Some(moves) = s.moves(hero).unwrap() {
            return !moves.unwrap().steps.is_empty();
        }
        s.tick(BEGAN).unwrap();
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("no reach");
}

/// `hero` casts the core's spell `key` at `target`: the cast as the map's loop takes it.
fn cast(
    s: &mut dyn Session,
    drawn: &Drawn<'_>,
    (hero, key, original): (u16, &str, u8),
    target: Option<WirePos>,
) -> Cast {
    let spell = drawn.rules.core().spell_by_key(key).unwrap().raw();
    let before = s.view().unwrap();
    let events = s.cast(BEGAN, hero, spell, target).unwrap();
    let events = events.unwrap_or_else(|refusal| panic!("{key}: {refusal:?}"));
    let after = s.view().unwrap();
    let asked = (original, 0, hero);
    played(asked, Answered::Taken(&events), (&before, &after)).unwrap()
}

#[test]
fn after_a_door_the_hero_can_move_by_its_own_tile_s_price_in_both_games() {
    // The original's `hero_can_move` 0x4E5F30: on a tile of land in a pond, whose reach holds no
    // tile, the points left pay a step and the hero still counts (the Move Reminder, Next Hero);
    // with fewer than a step's left it does not, though it has some.
    let run = |s: &mut dyn Session, drawn: &Drawn<'_>| {
        let hero = first(&s.view().unwrap());
        let door = (hero, "base:dimension_door", 8);
        let (day, moves) = left(s, hero);
        assert!(moves && day % 100 != 0, "{day}");
        let landed = cast(s, drawn, door, Some(ISLE));
        assert_eq!(landed.points, Some(day - 200));
        assert!(landed.can_move && !reaches(s, hero));
        assert_eq!(left(s, hero), (day - 200, true));
        let back = cast(s, drawn, door, Some(at(14, 15)));
        assert!(back.can_move && reaches(s, hero));
        // Steps left until the next door leaves some points, fewer than a step's.
        let steps = u16::try_from((day - 400 - 200) / 100).unwrap();
        for k in 1..=steps {
            let path = vec![at(14 + k, 15)];
            assert_eq!(s.walk(BEGAN, hero, path).unwrap(), None);
        }
        let (rest, moves) = left(s, hero);
        assert!(moves && (201..300).contains(&rest), "{rest}");
        let stuck = cast(s, drawn, door, Some(at(14 + steps, 19)));
        assert_eq!((stuck.points, stuck.can_move), (Some(rest - 200), false));
        assert_eq!(left(s, hero), (rest - 200, false));
        assert!(!reaches(s, hero));
        (day, rest)
    };
    with_game(DOORS, "facts-doors", UNLIMITED, |drawn, s| {
        let map = s.map().to_path_buf();
        let (mut online, _blue, _host) = uploaded_pair("facts-doors", &map, None);
        let rules = host_rules();
        let mut kept = Kept::default();
        let mut served = online_view(&mut online, (&map, &rules), (RED, 0), &mut kept);
        assert_eq!(run(&mut served, drawn), run(s, drawn));
    });
}

/// Red's Knight west of a pond, a boat on its shore; `HAT` its Admiral's Hat.
const SHORE: &str = "size = 36\nterrain = \"grass\"\npatches = [{ terrain = \"water\", from = \
    [16, 10], to = [20, 14] }]\nboats = [{ at = [16, 12], kind = 1, facing = 2 }]\nheroes = \
    [{ at = [14, 12], class = 0, map_army = [[0, 7]]HAT }, { at = [32, 32], owner = 1 }]\n\
    towns = [{ at = [6, 30], faction = 0, owner = 0, buildings = \"fort\" }]\nview = [3, 6, 0]\n";

#[test]
fn a_boarding_and_a_landing_leave_the_admiral_s_hat_s_share_in_both_games() {
    // The original's `hero_boards_boat` 0x4A1010 and `hero_lands_from_boat` 0x49E670: with the
    // Admiral's Hat the points left at the new surface's share, else 0. The view's walk has the
    // engine's (E24 M6 T9: `Loop::moored` set 0 until the lists were told again).
    let last = |s: &dyn Session| {
        let (record, live) = s.record().unwrap();
        let loaded = engine::live(record, s.rules(), live).unwrap();
        let told = ToldArt::of(&loaded.first().unwrap().adventure).unwrap();
        let art = engine::Art::Told(&told);
        let played = engine::played(&loaded, art, s.rules(), &[]).unwrap();
        let walk = played.moves.last().unwrap();
        (
            walk.sea,
            walk.points.last().copied().flatten(),
            walk.can_move,
        )
    };
    let run = |s: &mut dyn Session, hat: bool| {
        let hero = first(&s.view().unwrap());
        assert_eq!(s.walk(BEGAN, hero, vec![at(15, 12)]).unwrap(), None);
        let (before, _) = left(s, hero);
        assert_eq!(s.walk(BEGAN, hero, vec![at(16, 12)]).unwrap(), None);
        let (sailing, moves) = left(s, hero);
        assert_eq!((sailing > 0, moves), (hat, hat));
        let (sea, points, can_move) = last(s);
        assert!(matches!(sea, Some(Sea::Board(_))), "{sea:?}");
        assert_eq!(points, i32::try_from(sailing).ok());
        assert_eq!(can_move, Some(moves));
        if !hat {
            return (before, sailing, 0);
        }
        // At sea and onto the land again the same day.
        assert_eq!(s.walk(BEGAN, hero, vec![at(16, 11)]).unwrap(), None);
        assert_eq!(s.walk(BEGAN, hero, vec![at(15, 11)]).unwrap(), None);
        let (ashore, moves) = left(s, hero);
        assert!(ashore > 0 && moves);
        let (sea, points, can_move) = last(s);
        assert!(matches!(sea, Some(Sea::Land(_))), "{sea:?}");
        assert_eq!((points, can_move), (i32::try_from(ashore).ok(), Some(true)));
        (before, sailing, ashore)
    };
    for (hat, worn) in [(true, ", worn = [[0, 136]]"), (false, "")] {
        let name = format!("facts-hat-{hat}");
        with_game(&SHORE.replace("HAT", worn), &name, UNLIMITED, |_, s| {
            let map = s.map().to_path_buf();
            let (mut online, _blue, _host) = uploaded_pair(&name, &map, None);
            let rules = host_rules();
            let mut kept = Kept::default();
            let mut served = online_view(&mut online, (&map, &rules), (RED, 0), &mut kept);
            assert_eq!(run(&mut served, hat), run(s, hat));
        });
    }
}

/// The original's most valuable creature of each faction (Castle to Conflux).
const BEST: [u16; 9] = [13, 27, 41, 55, 69, 83, 97, 111, 131];

#[test]
fn expert_disguise_shows_its_owner_its_faction_s_best_creature_in_both_games() {
    // MCL-Q291 (a): the owner's own popup as its foes', by the faction the view tells it alone;
    // over a server Blue sees the same creature and is told its own faction, not Red's.
    let run = |s: &mut dyn Session, drawn: &Drawn<'_>, manifest: &GameManifest| {
        let sources = Sources {
            manifest,
            rules: drawn.rules,
            tables: drawn.battle,
            catalogue: drawn.texts,
        };
        let large = vec![String::new(); 200];
        let view = s.view().unwrap();
        let hero = first(&view);
        let info = |view: &GameObservation| -> HeroInfo {
            view.heroes.iter().find(|h| h.id == hero).unwrap().clone()
        };
        let index = u8::try_from(info(&view).hero_type).unwrap();
        let shown = |view: &GameObservation| {
            let quick = hero_view::glanced(&sources, view, index, &large).unwrap();
            let army = quick.status.army.iter().flatten();
            army.map(|s| (s.creature, s.count)).collect::<Vec<_>>()
        };
        assert_eq!(shown(&view), [(0, 7), (2, 3)]);
        cast(s, drawn, (hero, "base:disguise", 4), None);
        let view = s.view().unwrap();
        assert_eq!(view.players[1].faction, None);
        let faction = view.players[0].faction.unwrap();
        let best = BEST[usize::from(faction)];
        assert_eq!(shown(&view), [(best, 0), (best, 0)]);
        // The hero screen's army stays the true one.
        let own = view.adventure.heroes.iter().find(|h| h.id == hero);
        let army = &own.unwrap().own.as_ref().unwrap().army;
        assert_eq!(army.iter().map(|s| s.count).collect::<Vec<_>>(), [7, 3]);
        (hero, best)
    };
    with_game(DOORS, "facts-disguise", UNLIMITED, |drawn, s| {
        run(s, drawn, drawn.manifest);
        let map = s.map().to_path_buf();
        let (mut online, blue, _host) = uploaded_pair("facts-disguise", &map, None);
        let rules = host_rules();
        let mut kept = Kept::default();
        let mut served = online_view(&mut online, (&map, &rules), (RED, 0), &mut kept);
        let manifest = served.record().unwrap().0.header.manifest;
        let (hero, best) = run(&mut served, drawn, &manifest);
        let mut blue = blue.seated();
        seen(&mut blue);
        let mut kept_blue = kept_of(&blue);
        let mut other = online_view(&mut blue, (&map, &rules), (BLUE, 1), &mut kept_blue);
        for _ in 0..200 {
            other.waited(BEGAN).unwrap();
            std::thread::sleep(Duration::from_millis(5));
        }
        let view = other.view().unwrap();
        assert!(view.players[0].faction.is_none() && view.players[1].faction.is_some());
        let told = view.heroes.iter().find(|h| h.id == hero).unwrap();
        let stacks = &told.quick.as_ref().unwrap().stacks;
        let original = |creature: u16| {
            let key = &manifest.keys.creatures[usize::from(creature)];
            drawn.battle.creatures.get(key).unwrap().original
        };
        assert_eq!(stacks.len(), 2);
        assert!(stacks.iter().all(|s| original(s.creature) == best));
    });
}

#[test]
fn the_alliance_an_ally_s_other_hero_wears_joins_its_met_hero_s_alignments_in_both_games() {
    // GAM-HER-005, GAM-TEM-003: the met Ranger's facts carry the flag of all Blue's heroes, so
    // its Minotaurs' description joins the Dendroid's and the Archangel's alignments, which their
    // morale, held to its least, does not tell.
    let run = |s: &mut dyn Session, drawn: &Drawn<'_>, manifest: &GameManifest| {
        let sources = Sources {
            manifest,
            rules: drawn.rules,
            tables: drawn.battle,
            catalogue: drawn.texts,
        };
        let view = s.view().unwrap();
        let knight = first(&view);
        assert_eq!(s.walk(BEGAN, knight, vec![at(11, 10)]).unwrap(), None);
        let view = s.view().unwrap();
        let Some(Decision::Meeting { heroes: [_, met] }) = view.decision else {
            panic!("{:?}", view.decision)
        };
        let flag = |hero: u16| {
            let info = view.heroes.iter().find(|h| h.id == hero).unwrap();
            info.facts.as_ref().map(|facts| facts.alliance)
        };
        assert_eq!((flag(knight), flag(met)), (Some(false), Some(true)));
        let alignments = |hero: u16, slot: u8| {
            let asked = (hero, slot).into();
            let shown =
                creature::of(&sources, &view, asked, false, (false, None), Bugs::Fixed).unwrap();
            shown.account.alignments
        };
        assert_eq!([0, 1, 2].map(|slot| alignments(met, slot)), [2, 2, 2]);
        assert_eq!(alignments(knight, 0), 1);
    };
    with_drawn(ALLIES, "facts-allies", |drawn, file| {
        let game = begin(&file.0, None, (4, UNLIMITED), drawn.rules).unwrap();
        let mut hot = HotSeat::start(&game, drawn.rules).unwrap();
        let mut kept = Kept::default();
        let mut own = red_view(&mut hot, (&file.0, drawn.rules), &mut kept);
        run(&mut own, drawn, drawn.manifest);
        let map = PathBuf::from("game 1");
        let (mut online, _others, _host) = uploaded_three("facts-allies", &file.0);
        let rules = host_rules();
        let mut kept = kept_of(&online);
        let mut served = online_view(&mut online, (&map, &rules), (RED, 0), &mut kept);
        let manifest = served.record().unwrap().0.header.manifest;
        run(&mut served, drawn, &manifest);
    });
}
