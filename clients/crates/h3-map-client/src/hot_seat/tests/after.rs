//! What a battle a walk began, with no question, leaves its winner in play (E24 L4,
//! `docs/epics/E24-design-last.md` §9.41, §9.42): the hosted game's record read back.

use h3_map_view::engine::visits::{self, Spoils};
use h3_map_view::engine::{Visit, follow};
use h3_map_view::finds::Find;
use h3_map_view::finds::spoils::Treasure;
use h3_protocol::wire::game::{AdventureEvent, Answer, Consent, GameEvent, OfferKind, SkillOffer};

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
    let (visits, open) = visits_through(name, objects, templates, |hot| beaten(hot, name));
    assert_eq!(open, None, "{name}: nothing left open");
    visits
}

/// The battle Red's step of `name`'s map began at once, won, its level-ups answered.
fn beaten(hot: &mut HotSeat<'_>, name: &str) {
    let red = PlayerId::new(0);
    assert_eq!(hot.fighting(), Some(red), "{name}: fought at once");
    let mut seat = hot.battle().unwrap();
    fight(&mut seat, |s| hot.serve(s).unwrap(), strike);
    assert_eq!(hot.returned(), Some(red), "{name}");
    while let Some(Decision::LevelUp { .. }) = hot.decision(red) {
        let offer = SkillOffer::First;
        let answer = Answer::LevelUp { offer };
        assert_eq!(hot.play(red, GameCommand::Answer { answer }).unwrap(), None);
    }
}

/// The visits of the first walk of Red's hero, north of (5, 5) onto `objects`, taken `through` what it
/// meets, and what the engine holds open after it.
fn visits_through(
    name: &str,
    objects: &str,
    templates: &[&str],
    through: impl FnOnce(&mut HotSeat<'_>),
) -> (Vec<Visit>, Option<Decision>) {
    let rules = h3_battle_client::maps::rules().unwrap();
    let file = MapFile::with(&format!("after-{name}"), &guarded(objects), templates);
    let bytes = std::fs::read(&file.0).unwrap();
    let game = begin(&file.0, Some(&[0]), (4, UNLIMITED), &rules).unwrap();
    let mut hot = HotSeat::start(&game, &rules).unwrap();
    let red = PlayerId::new(0);
    let (ours, at) = hero(&hot, red);
    let north = WirePos { y: at.y - 1, ..at };
    assert_eq!(hot.play(red, walk(ours, vec![north])).unwrap(), None);
    through(&mut hot);
    let open = hot.decision(red);
    let (record, live) = hot.since(red, None).unwrap();
    let loaded = engine::live_on_file(record, &bytes, &rules, live).unwrap();
    let art = h3_map_view::art::MapArt::from_raw(&loaded.file.as_ref().unwrap().raw).unwrap();
    let played = engine::played(&loaded, engine::Art::File(&art), &rules, &[]).unwrap();
    (played.visits, open)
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
    let objects = "{ def = \"AVMsawg0.def\", at = [6, 4] }, { def = \"AVWpeas.def\", at = [4, 5], \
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

/// A Seer's Hut whose entrance lies one column left of its anchor, a Keymaster's Tent on its tile.
const HUT: &str = "AVXseer0.def 101111111111111111111111111111111111111111111111 \
    010000000000000000000000000000000000000000000000 111111111 000000100 83 0 0 0";
const TENT: &str = "AVXkey00.def 011111111111111111111111111111111111111111111111 \
    100000000000000000000000000000000000000000000000 111111111 000000100 10 0 0 0";

/// The visit of `object`, on whose entrance Red's hero stepped beside 10 Peasants of the `disposition`,
/// after what it met there (`through`), and what the engine holds open.
fn beside_peasants(
    name: &str,
    (object, disposition): (&str, u8),
    through: impl FnOnce(&mut HotSeat<'_>),
) -> (Visit, Option<Decision>) {
    let objects = format!(
        "{object}, {{ def = \"AVWpeas.def\", at = [4, 5], \
         monster = {{ count = 10, disposition = {disposition}, never_flees = true }} }}"
    );
    let (visits, open) = visits_through(name, &objects, &[HUT, TENT, PEASANTS], through);
    let [guard, own] = &visits[..] else {
        panic!("{name}: two visits: {visits:?}");
    };
    assert_eq!((guard.walk, own.walk), (0, follow(0)), "{name}");
    assert_eq!(guard.errand, None, "{name}");
    (own.clone(), open)
}

#[test]
fn a_guarded_hut_tells_its_quest_after_its_guard() {
    // R-l9b-2: the monster beside its entrance first, beaten or joined; then the seer's words, his
    // question, a tent's key.
    let hut = |quest: &str| format!("{{ def = \"AVXseer0.def\", at = [6, 4], quest = {quest} }}");
    let joined = |hot: &mut HotSeat<'_>| {
        let red = PlayerId::new(0);
        assert!(matches!(hot.decision(red), Some(Decision::Offer { .. })));
        let consent = Consent::Accept;
        let answer = Answer::Offer { consent };
        assert_eq!(hot.play(red, GameCommand::Answer { answer }).unwrap(), None);
    };
    let asks = hut("{ level = 10 }");
    let beat = |hot: &mut HotSeat<'_>| beaten(hot, "hut");
    let (fought, open) = beside_peasants("hut", (&asks, 4), beat);
    let (met, held) = beside_peasants("hut-joined", (&asks, 0), joined);
    assert_eq!((open, held), (None, None));
    for own in [&fought, &met] {
        let errand = own.errand.as_ref().expect("the hut's errand");
        assert!(errand.asked.is_some() && errand.seer.is_some());
        let told = visits::told(own, [83, 0], "");
        assert!(matches!(told, Some(visits::Told::Errand)), "{told:?}");
    }
    // What he asks is met: his question open, with its own words.
    let meets = "{ player = 0 }, reward = { luck = 1 }";
    let beat = |hot: &mut HotSeat<'_>| beaten(hot, "hut-met");
    let (own, open) = beside_peasants("hut-met", (&hut(meets), 4), beat);
    let Some(Decision::Offer { offer }) = &open else {
        panic!("the seer's question: {open:?}");
    };
    assert!(matches!(offer.kind, OfferKind::Quest { .. }));
    let errand = own.errand.as_ref().expect("the hut's errand");
    assert_eq!(errand.object, (offer.object_type, offer.anchor));
    assert_eq!(errand.reward.as_ref().map(|r| r.luck), Some(1));
    let beat = |hot: &mut HotSeat<'_>| beaten(hot, "tent");
    let tent = "{ def = \"AVXkey00.def\", at = [5, 4] }";
    let (own, open) = beside_peasants("tent", (tent, 4), beat);
    assert_eq!(open, None);
    // Its box is laid out by that (`visits::lay`'s borders).
    let given = |e: &GameEvent| {
        matches!(
            e,
            GameEvent::Adventure {
                event: AdventureEvent::KeyGained { .. }
            }
        )
    };
    assert!(own.events.iter().any(given), "{:?}", own.events);
}

#[test]
fn a_monster_pursued_after_its_join_was_declined_leaves_its_treasure() {
    // R-l4-1: its offer to join declined, its flight pursued: the battle is the visit's second answer's, and
    // leaves what any other does (`monster_flee_offer` 0x4A7998 to `monster_fight` 0x4A6C60).
    let red = PlayerId::new(0);
    let answers = |hot: &mut HotSeat<'_>, consent| {
        let answer = Answer::Offer { consent };
        assert_eq!(hot.play(red, GameCommand::Answer { answer }).unwrap(), None);
    };
    let pursued = |hot: &mut HotSeat<'_>| {
        answers(hot, Consent::Decline);
        let Some(Decision::Offer { offer }) = hot.decision(red) else {
            panic!("its flight's offer: {:?}", hot.decision(red));
        };
        assert!(matches!(offer.kind, OfferKind::Pursue {}));
        answers(hot, Consent::Accept);
        beaten(hot, "pursued");
        replied(hot, red);
    };
    let monster = "{ def = \"AVWpeas.def\", at = [5, 4], monster = { count = 10, disposition = 0, \
        treasure = { artifact = 7, resources = [5, 0, 0, 0, 0, 0, 0] } } }";
    let (visits, open) = visits_through("pursued", monster, &[PEASANTS], pursued);
    assert_eq!(open, None);
    let [visit] = &visits[..] else {
        panic!("one visit: {visits:?}");
    };
    assert_eq!(visit.answers.len(), 2);
    assert!(visits::answer_fight(visit, 0).is_none() && visits::answer_fight(visit, 1).is_some());
    let Some(Spoils::Monster(treasure)) = visits::spoils(visit, [54, 139]) else {
        panic!("its treasure");
    };
    assert_eq!((treasure.artifact, treasure.resources[0]), (Some(7), 5));
}

/// What the view lays out of the second answer of `red`'s visit in `hot` (`crate::paint::live_reply`): the
/// battle's own and its treasure's boxes (skipped without the installation).
fn replied(hot: &mut HotSeat<'_>, red: PlayerId) {
    let install = crate::files::default_install();
    if !install.join("Data").exists() {
        return;
    }
    let rules = h3_battle_client::maps::rules().unwrap();
    let dir = crate::files::default_map();
    let mut tables = crate::files::load_tables(&dir).unwrap();
    let layout = crate::files::load_layout(&dir).unwrap();
    let bytes = crate::files::read_archives(&install).unwrap();
    let archives = crate::files::parse_archives(&bytes).unwrap();
    tables.texts = crate::texts::catalogue(&install, &dir, &archives).unwrap();
    let templates = crate::files::templates(&archives).unwrap();
    let assets = crate::paint::Assets {
        tables: &tables,
        layout: &layout,
        archives: &archives,
        templates: &templates,
        bugs: h3_render::Bugs::default(),
    };
    let (record, live) = hot.since(red, None).unwrap();
    let (mut setup, _) =
        crate::paint::for_live(&assets, (record, &rules, live), "pursued".to_owned()).unwrap();
    let hover = setup.start.hover.clone().unwrap();
    let (record, live) = hot.since(red, None).unwrap();
    let asked = (record, &rules, live);
    let reply = crate::paint::live_reply(
        &mut setup.painter,
        asked,
        (&hover, 0, 1),
        "pursued".to_owned(),
    )
    .unwrap()
    .unwrap();
    assert!(reply.fight.is_some_and(|f| f.wake.again));
    assert_eq!((reply.boxes.len(), reply.prize), (2, Some(7)));
    assert_eq!(reply.gain.resources[0], 5);
}
