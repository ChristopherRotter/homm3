//! What a visit of the viewer's changes of its own heroes on the map (E24 L1, design-last §9.16,
//! §9.17), as play reads its record: a prisoner freed, a teleporter's jump.

use h3_map::model::Pos;
use h3_map_view::engine::{self, Creatures, Taught};
use h3_map_view::hover::{Content, SEVERAL, Visit};
use h3_protocol::wire::game::{
    AdventureCommand, AdventureEvent, Amount, Artifact, Formation, GameCommand, GameEvent,
    GameObservation, HeroChange, Known, KnownObject, Object, Pos as WirePos, TavernHeroHead,
};
use h3_protocol::wire::{Command as BattleCommand, Outcome, ServerMessage, Side, WireU64};

use super::changes::{MAP, first, read, reveal, revealed};
use super::{accepted, events, game_on, map_file, rules};

fn pos(x: u16, y: u16) -> WirePos {
    WirePos { x, y, level: 0 }
}

/// Red's hero `hero` walks to `to`, which tells `told`.
fn walk(hero: u16, to: WirePos, told: Vec<GameEvent>) -> Vec<ServerMessage> {
    let command = AdventureCommand::MoveHero {
        hero,
        path: vec![to],
    };
    vec![accepted(GameCommand::Adventure { command }), events(told)]
}

#[test]
fn a_prison_s_visit_tells_the_hero_it_freed() {
    // ADV-PRI-002: the hero come on the Prison's tile and the kingdom's heroes with it last, the rest
    // the visit's own; another player's freed is none of the viewer's.
    let g = game_on(map_file(MAP));
    let view = first(&g);
    let red = (view.adventure.heroes.iter().find(|h| h.owner == 0)).unwrap();
    let hero_type = (view.heroes.iter().find(|h| h.id == red.id))
        .unwrap()
        .hero_type;
    let freed = |player| GameEvent::PrisonerFreed {
        player,
        hero: 91,
        hero_type: hero_type + 1,
        pos: pos(11, 10),
        view: Some(TavernHeroHead {
            id: 91,
            hero_type: hero_type + 1,
            level: 1,
            experience: 50,
            primary: [1, 2, 3, 4],
            mana: 40,
            carried: 0,
            formation: Formation::Loose,
            tactics: false,
        }),
    };
    let (played, _) = read(&g, &view, walk(red.id, pos(11, 10), vec![freed(0)]));
    let [(walked, after)] = &played.freed[..] else {
        panic!("one hero freed: {:?}", played.freed);
    };
    assert_eq!(*walked, 0);
    let [came] = &after.came[..] else {
        panic!("one hero come: {:?}", after.came);
    };
    assert_eq!(came.hero.at, Pos { x: 11, y: 10, z: 0 });
    assert_eq!(u16::from(came.id), hero_type + 1);
    let listed: Vec<u16> = after.heroes.iter().map(|h| u16::from(h.0)).collect();
    assert_eq!(listed, [hero_type, hero_type + 1]);
    assert_eq!(after.heroes[1].2.skills, [1, 2, 3, 4]);
    assert!(after.gone.is_empty() && after.towns.is_empty() && after.resources.is_none());
    let (other, _) = read(&g, &view, walk(red.id, pos(11, 10), vec![freed(1)]));
    assert_eq!(other.freed, []);
}

#[test]
fn a_teleporter_s_visit_tells_where_its_hero_stands() {
    // `HeroTeleported` of the visit's own hero with its exit in sight; not another's, nor one whose exit
    // the viewer does not see.
    let g = game_on(map_file(MAP));
    let view = first(&g);
    let red = (view.adventure.heroes.iter().find(|h| h.owner == 0)).unwrap();
    let jump = |hero, to| GameEvent::Adventure {
        event: AdventureEvent::HeroTeleported {
            hero,
            from: Some(pos(11, 10)),
            to,
        },
    };
    let leaps = |told| {
        let (played, _) = read(&g, &view, walk(red.id, pos(11, 10), told));
        let ended = played.ends[0];
        let leaps = played.leaps.into_iter().map(|(walk, leap)| (walk, leap.to));
        (leaps.collect::<Vec<_>>(), ended)
    };
    let exit = Pos { x: 20, y: 4, z: 0 };
    // The record's next walk starts there.
    let told = leaps(vec![jump(red.id, Some(pos(20, 4)))]);
    assert_eq!(told, (vec![(0, exit)], Some(exit)));
    // Space's visit on the entrance: before the walk after it, its walks' ends their own.
    let space = |mut before: Vec<ServerMessage>| {
        let command = AdventureCommand::Revisit { hero: red.id };
        before.push(accepted(GameCommand::Adventure { command }));
        before.push(events(vec![jump(red.id, Some(pos(20, 4)))]));
        let (played, _) = read(&g, &view, before);
        let last = played.commands.last().copied();
        assert_eq!(last, Some(engine::Command::Visit { hero: red.id }));
        let leaps = played.leaps.into_iter().map(|(_, leap)| leap.to);
        (leaps.collect::<Vec<_>>(), played.ends, played.sent)
    };
    let walked = walk(red.id, pos(11, 10), Vec::new());
    let sent = |before| vec![(before, red.id, exit)];
    assert_eq!(space(walked), (vec![exit], vec![None], sent(1)));
    assert_eq!(space(Vec::new()), (vec![exit], vec![], sent(0)));
    assert_eq!(leaps(vec![jump(red.id, None)]).0, []);
    assert_eq!(leaps(vec![jump(red.id + 1, Some(pos(20, 4)))]).0, []);
    assert_eq!(leaps(Vec::new()).0, []);
}

#[test]
fn a_jump_with_no_walk_under_way_shows_the_exit_s_tiles_itself() {
    // R-l1-4: the reveal after a `HeroTeleported` that no walk is open for (a battle's command closed
    // it, Space opens none) is the jump's, told apart as before too; the walk's own reply's is the
    // walk's; one after other events is not the jump's.
    let g = game_on(map_file(MAP));
    let view = first(&g);
    let red = (view.adventure.heroes.iter().find(|h| h.owner == 0)).unwrap();
    let jump = GameEvent::Adventure {
        event: AdventureEvent::HeroTeleported {
            hero: red.id,
            from: Some(pos(11, 10)),
            to: Some(pos(20, 4)),
        },
    };
    let shown = || revealed(reveal((20, 20), (2, 1), true));
    let tiles = [Pos { x: 20, y: 20, z: 0 }, Pos { x: 21, y: 20, z: 0 }];
    let space = |after: Vec<ServerMessage>| {
        let command = AdventureCommand::Revisit { hero: red.id };
        let mut all = vec![accepted(GameCommand::Adventure { command })];
        all.push(events(vec![jump.clone()]));
        all.extend(after);
        read(&g, &view, all).0
    };
    let played = space(vec![shown()]);
    assert_eq!(played.leaps[0].1.revealed, tiles);
    assert_eq!(played.loose[0].explored, tiles);
    let played = space(vec![events(Vec::new()), shown()]);
    assert_eq!(played.leaps[0].1.revealed, []);
    // A guard beaten on the entrance (the battle's first command closed the walk): the walk's end is
    // the exit, where the record's next walk starts.
    let mut fought = walk(
        red.id,
        pos(11, 10),
        vec![GameEvent::BattleStarted {
            heroes: [Some(red.id), None],
            tile: pos(12, 10),
            hidden: false,
        }],
    );
    fought.push(accepted(GameCommand::Battle {
        command: BattleCommand::Defend {},
    }));
    let ended = GameEvent::BattleEnded {
        heroes: [Some(red.id), None],
        result: Outcome::Victory {
            side: Side::Attacker,
        },
    };
    fought.extend([events(vec![ended, jump.clone()]), shown()]);
    let (played, _) = read(&g, &view, fought);
    assert_eq!(played.leaps[0].1.revealed, tiles);
    assert_eq!(played.ends, [Some(Pos { x: 20, y: 4, z: 0 })]);
    assert_eq!(played.sent, []);
    let mut walked = walk(red.id, pos(11, 10), vec![jump.clone()]);
    walked.push(shown());
    let (played, _) = read(&g, &view, walked);
    assert_eq!(played.leaps[0].1.revealed, []);
    assert!(played.moves[0].revealed.concat().contains(&tiles[0]));
}

/// An object of the type handle `object_type` anchored at (11, 10), visited from its own tile and the
/// one left of it.
fn object(object_type: u16) -> Object {
    Object {
        object_type,
        anchor: pos(11, 10),
        blocked: WireU64(0),
        visitable: WireU64(0b11),
        drawn: WireU64(0),
        monster: None,
        artifact: None,
        owner: None,
        production: None,
        guards: None,
        visited: false,
        boat_tile: None,
        town: None,
    }
}

/// `view` with the object of type 900 at (11, 10) known as `known`.
fn knowing(view: &GameObservation, known: Option<Known>) -> GameObservation {
    let mut view = view.clone();
    let object = object(900);
    view.adventure.known.retain(|k| k.object_type != 900);
    view.adventure.known.extend(known.map(|known| KnownObject {
        object_type: object.object_type,
        anchor: object.anchor,
        known,
    }));
    view.adventure.objects.push(object);
    view
}

#[test]
fn a_visit_knows_what_its_object_teaches_as_the_view_holds_it_after() {
    // E24 L1 (design-last §9.12): the known part of the object the walk's last tile visits, the
    // walk come to it (from beside too); nothing for an object not known, none there, or a walk
    // stopped on the way.
    let g = game_on(map_file(MAP));
    let view = first(&g);
    let red = (view.adventure.heroes.iter().find(|h| h.owner == 0)).unwrap();
    let creatures = Creatures::new(rules());
    let step = |to| GameEvent::Adventure {
        event: AdventureEvent::HeroStepped {
            hero: red.id,
            from: None,
            to: Some(to),
            points: Some(900),
            unseen: None,
        },
    };
    let taught = |known, to: WirePos| {
        let (played, _) = read(&g, &knowing(&view, known), walk(red.id, to, Vec::new()));
        played.visits[0].held.taught
    };
    let there = pos(11, 10);
    assert_eq!(taught(None, there), Some(Taught::Nothing));
    assert_eq!(
        taught(Some(Known::Emptied { emptied: true }), there),
        Some(Taught::Emptied)
    );
    assert_eq!(
        taught(Some(Known::Emptied { emptied: false }), there),
        Some(Taught::Nothing)
    );
    let spell = Known::Spell { spell: Some(3) };
    assert_eq!(
        taught(Some(spell.clone()), there),
        Some(Taught::Spell(Some(creatures.spell(3))))
    );
    let skill = Known::Skill { skill: Some(5) };
    assert_eq!(taught(Some(skill), there), Some(Taught::Skill(Some(5))));
    // A Tree's price (E24 L5b): in gems or in gold; free, nothing told.
    let price = |price: &[(u16, u32)]| Known::Price {
        price: (price.iter())
            .map(|&(resource, amount)| Amount { resource, amount })
            .collect(),
    };
    for (paid, told) in [
        (&[(5, 10)][..], Taught::Price { gems: true }),
        (&[(6, 2000)], Taught::Price { gems: false }),
        (&[], Taught::Nothing),
    ] {
        assert_eq!(taught(Some(price(paid)), there), Some(told));
    }
    // Its other tile (the hero's own, its walk there none), a tile it does not hold, one past its
    // anchor.
    let far = |to, told: Vec<GameEvent>| {
        let known = knowing(&view, Some(spell.clone()));
        let mut messages = walk(red.id, to, told);
        if let ServerMessage::GameAccepted {
            command:
                GameCommand::Adventure {
                    command: AdventureCommand::MoveHero { path, .. },
                },
            ..
        } = &mut messages[0]
        {
            *path = vec![pos(10, 9), pos(11, 9), to];
        }
        read(&g, &known, messages).0.visits[0].held.taught
    };
    let two = || vec![step(pos(10, 9)), step(pos(11, 9))];
    assert_eq!(
        far(there, two()),
        Some(Taught::Spell(Some(creatures.spell(3))))
    );
    assert_eq!(far(pos(12, 10), two()), Some(Taught::Nothing));
    assert_eq!(far(there, vec![step(pos(10, 9))]), None);
}

#[test]
fn the_hints_of_a_later_view_with_a_hero_or_a_town_chosen() {
    // E24 L1 (`MCL-STUB-23` lifted, design-last §9.15): each class's mark by its rule, with the hero
    // selected and with none; an index past the map's with contents reads none.
    let g = game_on(map_file(MAP));
    let mut view = first(&g);
    let red = (view.adventure.heroes.iter().find(|h| h.owner == 0))
        .unwrap()
        .id;
    view.adventure.keys = 1 << 2;
    let creatures = Creatures::new(rules());
    let mut seen = object(900);
    seen.visited = true;
    let blank = object(901);
    // A fountain, a red tent, a blue tent, a player's (a Corpse), a hero's (a Swan Pond), a weekly one
    // visited and not, one of the team's, one with no mark.
    let laid = [
        (30, 0, &blank),
        (10, 2, &blank),
        (10, 5, &blank),
        (22, 0, &seen),
        (14, 0, &seen),
        (109, 0, &seen),
        (109, 0, &blank),
        (105, 0, &seen),
        (155, 0, &blank),
    ];
    let marks = |hero, count| {
        let objects = laid.iter().enumerate();
        let objects = objects.map(|(i, &(class, subclass, object))| (i, class, subclass, object));
        engine::learnt(&view, hero, (rules(), &creatures), objects, count)
    };
    let with = |hero| {
        let learnt = marks(hero, 10).unwrap();
        let visits: Vec<Option<bool>> = learnt.visits.iter().map(|v| v.visited).collect();
        assert_eq!(learnt.visits.len(), 10);
        visits
    };
    let hero = with(Some(red));
    assert_eq!(
        hero[..4],
        [Some(false), Some(true), Some(false), Some(true)]
    );
    assert_eq!(hero[4..7], [Some(false), Some(true), None]);
    assert_eq!(hero[7..], [Some(true), None, None]);
    let town = with(None);
    assert_eq!(town[..5], [None, Some(true), Some(false), None, None]);
    assert_eq!(town[5..], hero[5..]);
    // An unknown hero is no view of its own.
    assert_eq!(with(Some(999))[4], Some(false));
    let mine = [(3, 53, 0, &blank)];
    let of = |count| {
        let numbered = (rules(), &creatures);
        engine::learnt(&view, None, numbered, mine.iter().copied(), count)
    };
    assert!(matches!(
        of(4).unwrap().contents.get(&3),
        Some(Content::Mine { .. })
    ));
    assert_eq!(of(4).unwrap().visits[3], Visit::default());
    assert_eq!(of(3), None);
}

#[test]
fn a_mine_s_guards_are_told_as_they_stand() {
    // `MCL-STUB-25` lifted: `GuardsChanged` of the map's sawmill: beaten, a stack of a creature,
    // several kinds; of an object the art does not hold, nothing.
    let g = game_on(map_file(MAP));
    let view = first(&g);
    let red = (view.adventure.heroes.iter().find(|h| h.owner == 0)).unwrap();
    let mine = (view
        .adventure
        .objects
        .iter()
        .find(|o| o.anchor == pos(6, 10)))
    .unwrap();
    let guards = |anchor, creature, count_word| {
        let changed = GameEvent::Adventure {
            event: AdventureEvent::GuardsChanged {
                object_type: mine.object_type,
                anchor,
                creature,
                count_word,
            },
        };
        let (played, told) = read(&g, &view, walk(red.id, pos(11, 10), vec![changed]));
        let index = told.find(mine, &[]).unwrap();
        let own: Vec<_> = (played.loose.iter())
            .flat_map(|told| told.guards.clone())
            .collect();
        own.into_iter()
            .map(|(object, now)| {
                assert_eq!(object, index);
                now
            })
            .collect::<Vec<_>>()
    };
    let creatures = Creatures::new(rules());
    let numbered = u32::from(creatures.number(4));
    assert_eq!(guards(mine.anchor, None, None), [None]);
    let stack = guards(mine.anchor, Some(4), Some(1));
    assert_eq!(stack[0].map(|g| g.0), Some(numbered));
    let several = guards(mine.anchor, None, Some(2));
    assert_eq!(several[0].map(|g| g.0), Some(SEVERAL));
    assert_eq!(guards(pos(1, 1), None, None), []);
}

#[test]
fn a_scroll_s_spell_is_told_by_the_original_s_number() {
    let g = game_on(map_file(MAP));
    let view = first(&g);
    let red = (view.adventure.heroes.iter().find(|h| h.owner == 0)).unwrap();
    let creatures = Creatures::new(rules());
    let given = |spell| GameEvent::HeroChanged {
        player: 0,
        hero: red.id,
        change: HeroChange::AddArtifact {
            artifact: Artifact { artifact: 1, spell },
        },
    };
    let told = walk(red.id, pos(11, 10), vec![given(Some(3)), given(None)]);
    let (played, _) = read(&g, &view, told);
    let spell = Some(creatures.spell(3));
    assert_eq!(played.visits[0].events, [given(spell), given(None)]);
}
