//! What a battle a walk began, with no question, leaves its winner in play (E24 L4,
//! `docs/epics/E24-design-last.md` §9.41, §9.42): the hosted game's record read back.

use h3_map_view::engine::visits::{self, Spoils};
use h3_map_view::engine::{Visit, follow};
use h3_map_view::finds::Find;
use h3_map_view::finds::spoils::Treasure;
use h3_protocol::wire::game::{Answer, SkillOffer};

use super::*;

/// A template of `Objects.txt` whose anchor's tile alone is blocked and visited.
fn on_its_tile(def: &str, class: u32, subclass: u32) -> String {
    format!(
        "{def} 0{} 1{} 111111111 000000001 {class} {subclass} 0 0",
        "1".repeat(47),
        "0".repeat(47)
    )
}

/// The visits of the first walk of Red's hero, north of (5, 5) into a battle at once on `objects`, won
/// by Red with 150 Marksmen, its level-ups answered.
fn visits_of(name: &str, objects: &str, templates: &[&str]) -> Vec<Visit> {
    let rules = h3_battle_client::maps::rules().unwrap();
    let file = MapFile::with(&format!("after-{name}"), &guarded(objects), templates);
    let bytes = std::fs::read(&file.0).unwrap();
    let game = begin(&file.0, Some(&[0]), (4, UNLIMITED), &rules).unwrap();
    let mut hot = HotSeat::start(&game, &rules).unwrap();
    let red = PlayerId::new(0);
    let (ours, at) = hero(&hot, red);
    let north = WirePos { y: at.y - 1, ..at };
    assert_eq!(hot.play(red, walk(ours, vec![north])).unwrap(), None);
    assert_eq!(hot.fighting(), Some(red), "{name}: fought at once");
    let mut seat = hot.battle().unwrap();
    fight(&mut seat, |s| hot.serve(s).unwrap(), strike);
    assert_eq!(hot.returned(), Some(red), "{name}");
    while let Some(Decision::LevelUp { .. }) = hot.decision(red) {
        let offer = SkillOffer::First;
        let answer = Answer::LevelUp { offer };
        assert_eq!(hot.play(red, GameCommand::Answer { answer }).unwrap(), None);
    }
    assert_eq!(hot.decision(red), None, "{name}: nothing left open");
    let (record, live) = hot.since(red, None).unwrap();
    let loaded = engine::live_on_file(record, &bytes, &rules, live).unwrap();
    let art = h3_map_view::art::MapArt::from_raw(&loaded.file.as_ref().unwrap().raw).unwrap();
    let played = engine::played(&loaded, engine::Art::File(&art), &rules, &[]).unwrap();
    played.visits
}

#[test]
fn a_battle_begun_by_a_walk_leaves_what_its_guards_kept() {
    // (`MCL-STUB-22`, `-14` lifted): a pile's gold, a scroll's spell, an event's text and rewards, a
    // monster's treasure.
    let bare = "guards = { army = [[0, 10]] }";
    let of = |name: &str, object: String, template: String, class| {
        let visits = visits_of(name, &object, &[&template]);
        let [visit] = &visits[..] else {
            panic!("{name}: {visits:?}");
        };
        let warned = visits::warned(visit, class);
        (visits::spoils(visit, [class, 0]), warned)
    };
    let (pile, _) = of(
        "pile",
        format!("{{ def = \"AVTgold0.def\", at = [5, 4], amount = 5, {bare} }}"),
        on_its_tile("AVTgold0.def", 79, 6),
        79,
    );
    assert!(
        matches!(pile, Some(Spoils::Find(Find::Pile { .. }, gain)) if gain.resources[6] == 500),
        "{pile:?}"
    );
    let (scroll, _) = of(
        "scroll",
        format!("{{ def = \"AVA0001.def\", at = [5, 4], spell = 53, {bare} }}"),
        on_its_tile("AVA0001.def", 93, 0),
        93,
    );
    assert!(
        matches!(scroll, Some(Spoils::Prize((1, Some(_)), _))),
        "{scroll:?}"
    );
    let rewards = "rewards = { resources = [0, 0, 0, 0, 0, 0, 1500] }";
    let warning = "guards = { army = [[0, 10]], text = \"Someone waits.\" }";
    for (guards, text) in [(bare, ""), (warning, "Someone waits.")] {
        let (event, warned) = of(
            "event",
            format!("{{ def = \"AVZevnt0.def\", at = [5, 4], {rewards}, {guards} }}"),
            on_its_tile("AVZevnt0.def", 26, 0),
            26,
        );
        assert!(
            matches!(&event, Some(Spoils::Event(r)) if r.resources[6] == 1500),
            "{event:?}"
        );
        assert_eq!(warned.as_deref(), Some(text));
    }
    let monster = "monster = { count = 10, disposition = 4, never_flees = true, \
        treasure = { artifact = 7, resources = [5, 0, 0, 0, 0, 0, 500] } }";
    let (monster, _) = of(
        "monster",
        format!("{{ def = \"AVWpeas.def\", at = [5, 4], {monster} }}"),
        PEASANTS.to_owned(),
        54,
    );
    let mut resources = [0; 7];
    (resources[0], resources[6]) = (5, 500);
    let treasure = Treasure {
        artifact: Some(7),
        lost: false,
        resources,
    };
    assert_eq!(monster, Some(Spoils::Monster(treasure)));
}

#[test]
fn a_mine_beside_a_monster_is_its_own_visit_after_the_battle() {
    // R-l1-5 (a): Red's hero steps onto a Sawmill's entrance in the zone of 10 savage Peasants.
    let mine = "AVMsawg0.def 000111111111111111111111111111111111111111111111 \
        010000000000000000000000000000000000000000000000 111111111 000000100 53 0 0 0";
    let objects = "{ def = \"AVMsawg0.def\", at = [6, 4] }, { def = \"AVWpeas.def\", at = [4, 3], \
        monster = { count = 10, disposition = 4, never_flees = true } }";
    let visits = visits_of("mine", objects, &[mine, PEASANTS]);
    let [guard, own] = &visits[..] else {
        panic!("two visits: {visits:?}");
    };
    assert_eq!((guard.walk, own.walk), (0, follow(0)));
    assert_eq!((guard.flag, own.flag), (None, Some(0)));
    assert!(guard.battle.is_some() && own.battle.is_none());
    assert_eq!(
        visits::spoils(guard, [54, 139]),
        Some(Spoils::Monster(Treasure::default()))
    );
}
