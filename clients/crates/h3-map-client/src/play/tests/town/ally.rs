//! Play's town screen with an ally's hero on its bars (E24 M7 T9, design-m7 §7.93 to §7.95): its
//! hero screen and quick view from its portrait, read-only; the guild's book offered to it for the
//! viewer's gold; a hot seat's human ally's visit's boxes and level-ups in the viewer's turn, a
//! computer ally's none. On the installation's archives (skipped without them).

use h3_contracts::PlayerId;
use h3_map_view::town::played;
use h3_protocol::wire::game::{Artifact, Manage, SkillLevel};

use super::*;

/// Red's Ashford, Blue's Knight (Red's ally's) on its entrance: no spell book.
const CASTLE_ALLY: &str = include_str!("../../../../../../map/town/situations/castle-ally.toml");

/// Red's Fenhollow with the Stables' and the Academy's faction's buildings but the Vortex, Blue's
/// hero (Red's ally's, at level 1) on its entrance from the start, not visited yet.
const ALLY_SCHOLARS: &str = r#"
size = 36
terrain = "grass"
explored = "start"
view = [8, 12, 0]
heroes = [
    { at = [5, 8], map_army = [[0, 10]] },
    { at = [18, 20], owner = 1, experience = 50, map_army = [[0, 10]] },
    { at = [33, 33], owner = 2 },
]
towns = [
    { at = [20, 20], faction = 5, owner = 0, buildings = "capitol", name = "Fenhollow", bits = [
        20] },
]
teams = [0, 0, 1, 2, 3, 4, 5, 6]
teams_in_map = true
select = { hero = [5, 8] }
"#;

/// The lower portrait; the guild's building.
const PORTRAIT: (i32, i32) = (270, 515);
const GUILD: (i32, i32) = (752, 172);

/// Blue's hero of `s`'s view.
fn blue(s: &dyn Session) -> u16 {
    let view = s.view().unwrap();
    let hero = view.adventure.heroes.iter().find(|h| h.owner == 1);
    hero.unwrap().id
}

/// The town's screen's answer in `s`, as play asks it at the opening.
fn answer(s: &mut dyn Session, town: u16) -> [(u16, TownScreen); 1] {
    [(town, s.town_screen(town).unwrap().unwrap().unwrap())]
}

#[test]
fn an_ally_s_portrait_opens_its_hero_screen_which_changes_nothing() {
    // `castle-ally`'s Ashford: Blue's Knight's portrait selected and clicked again: its hero screen
    // as the engine tells it with the town's facts (its skills, artifacts, army), every change
    // disabled (a stack's press, the formation's button): no command; its quick view and its
    // stack's dialog held.
    with_town(CASTLE_ALLY, "ally-hero", |drawn, viewed| {
        let town = open_first(drawn, viewed);
        let hero = blue(viewed);
        let screens = answer(viewed, town);
        let told_hero = screens[0].1.allies[0].clone();
        assert_eq!((told_hero.hero, screens[0].1.allies.len()), (hero, 1));
        let skill = |skill, level| SkillLevel { skill, level };
        assert_eq!(told_hero.skills, [skill(6, 2), skill(19, 1)]);
        let worn: Vec<Artifact> = told_hero.worn.iter().flatten().copied().collect();
        assert!(worn.iter().any(|a| a.artifact == 19), "{worn:?}");
        assert_eq!(told_hero.army.len(), 2);
        let (chain, kit, halls) = drawn.opened(viewed, &screens);
        assert_eq!(chain.item.heroes, [None, Some(hero)]);
        let given = (viewed, drawn.fixed(&halls));
        let mut town = Hosted::open(&chain, kit, given, AT, (true, Bugs::Original), &[]).unwrap();
        town.tick(400);
        click(&mut town, 500, PORTRAIT);
        click(&mut town, 600, PORTRAIT);
        let lines = town.report();
        let opened = format!("the hero screen of hero {hero} opened");
        assert!(told(&lines, &opened), "{lines:?}");
        // Its first stack, then its third slot; Tight; its worn artifact: nothing sent.
        for (now, at) in [(700, (108, 524)), (740, (240, 524)), (780, (572, 542))] {
            click(&mut town, now, at);
        }
        let lines = town.report();
        assert!(
            !told(&lines, "taken") && !told(&lines, "refused"),
            "{lines:?}"
        );
        let mut pixels =
            h3_render::screen::Screen::new(800, 600, h3_map_view::compose::FORMAT).unwrap();
        town.draw(&mut pixels).unwrap();
        // A stack held: its creature dialog.
        town.input(&point((108, 524)), 800);
        town.input(&Input::Event(Event::Key(Key::RightButton), None), 800);
        assert!(town.hides_cursor());
        town.draw(&mut pixels).unwrap();
        town.input(&Input::Event(Event::KeyUp(Key::RightButton), None), 850);
        key(&mut town, 900, Key::Escape);
        let lines = town.report();
        assert!(told(&lines, "the hero screen closed"), "{lines:?}");
        // On the bars: its quick view and its stack's dialog held.
        for (now, at, ask) in [
            (1_000, PORTRAIT, "Quick(Lower)"),
            (1_100, (334, 515), "Held((Lower, 0))"),
        ] {
            town.input(&point(at), now);
            town.input(&Input::Event(Event::Key(Key::RightButton), None), now);
            assert!(town.hides_cursor(), "{ask}");
            town.input(
                &Input::Event(Event::KeyUp(Key::RightButton), None),
                now + 50,
            );
            let lines = town.report();
            assert!(told(&lines, ask), "{lines:?}");
            assert!(!told(&lines, "not laid out"), "{lines:?}");
        }
    });
}

#[test]
fn an_ally_s_hero_is_not_managed_from_a_town_s_screen() {
    // MCL-Q330: what the original's hero screen would let the current player change of its ally's
    // hero the engine refuses, whatever a client sends.
    with_town(CASTLE_ALLY, "ally-manage", |drawn, viewed| {
        open_first(drawn, viewed);
        let hero = blue(viewed);
        for manage in [Manage::Tactics { hero, on: true }, Manage::Dismiss { hero }] {
            let refused = viewed.manage(0, GameCommand::Manage { manage }).unwrap();
            assert!(refused.is_some());
        }
    });
}

#[test]
fn the_guild_offers_the_book_to_an_ally_s_visitor_for_the_viewer_s_gold() {
    // `castle-ally`'s guild: GENRLTXT 215 for Blue's Knight, Yes by Enter: Red's 500 gold, the book
    // Blue's hero's; the guild; clicked again no question more. Without the town's answer (a
    // server's not come) no offer.
    with_drawn(CASTLE_ALLY, "ally-book", |drawn, file| {
        let game = begin(&file.0, None, (4, hot_seat::UNLIMITED), drawn.rules).unwrap();
        let mut hot = HotSeat::start(&game, drawn.rules).unwrap();
        let mut kept = Kept::default();
        let mut viewed = red_view(&mut hot, (&file.0, drawn.rules), &mut kept);
        let viewed = &mut viewed;
        let town = open_first(drawn, viewed);
        let hero = blue(viewed);
        let view = viewed.view().unwrap();
        let (_, early) = played::guild(&view, (town, [None, Some(hero)]), drawn.rules, 0).unwrap();
        assert_eq!(early, None);
        let gold = |s: &dyn Session| s.view().unwrap().treasury[6];
        let before = gold(viewed);
        let screens = answer(viewed, town);
        let (chain, kit, halls) = drawn.opened(viewed, &screens);
        let given = (&mut *viewed as &mut dyn Session, drawn.fixed(&halls));
        let mut hosted = Hosted::open(&chain, kit, given, AT, (true, Bugs::Original), &[]).unwrap();
        hosted.tick(400);
        click(&mut hosted, 450, GUILD);
        hosted.tick(500);
        assert!(hosted.screen().popup.is_some());
        key(&mut hosted, 600, Key::Return);
        hosted.tick(700);
        let lines = hosted.report();
        assert!(told(&lines, "Offered"), "{lines:?}");
        assert!(
            told(&lines, "BuySpellBook") && told(&lines, "taken"),
            "{lines:?}"
        );
        assert!(hosted.screen().window_open().is_some());
        key(&mut hosted, 800, Key::Return);
        hosted.tick(900);
        click(&mut hosted, 1_000, GUILD);
        hosted.tick(1_100);
        let lines = hosted.report();
        assert!(told(&lines, "the book's offer None"), "{lines:?}");
        drop(hosted);
        assert_eq!(gold(viewed), before - 500);
        let now = answer(viewed, town);
        let ally = &now[0].1.allies[0];
        assert!(ally.worn[17].is_some(), "{:?}", ally.worn);
        // Its spells are the engine's for Red too, as its hero screen's Spell Book shows them.
        let book = viewed.book(hero).unwrap().unwrap().unwrap();
        assert!(!book.is_empty());
    });
}

#[test]
fn a_hot_seat_s_ally_s_boxes_and_level_up_show_in_the_viewer_s_turn() {
    // MCL-Q325 (b) (`town_visit_buildings` 0x5BDC25: the hero's owner human here): Red's opening of
    // its Fenhollow, Blue's hero its visitor: with Blue a human of the hot seat the Academy's box
    // and its hero's level-up in Red's turn, answered as Blue's; with Blue a computer none.
    for (humans, name) in [(vec![0, 1], "ally-humans"), (vec![0], "ally-computer")] {
        with_drawn(ALLY_SCHOLARS, name, |drawn, file| {
            let duration = (4, hot_seat::UNLIMITED);
            let game = begin(&file.0, Some(&humans), duration, drawn.rules).unwrap();
            let mut hot = HotSeat::start(&game, drawn.rules).unwrap();
            let mut kept = Kept::default();
            let mut viewed = red_view(&mut hot, (&file.0, drawn.rules), &mut kept);
            let human = humans.contains(&1);
            open_first(drawn, &mut viewed);
            let hero = blue(&viewed);
            let events = viewed.last_events();
            let lent = Session::lent(&viewed, hero);
            assert_eq!(lent.is_some(), human);
            assert!(Session::lent(&viewed, u16::MAX).is_none());
            let (chain, kit, halls) = drawn.opened(&viewed, &[]);
            let given = (&mut viewed as &mut dyn Session, drawn.fixed(&halls));
            let mut town =
                Hosted::open(&chain, kit, given, AT, (true, Bugs::Original), &events).unwrap();
            town.tick(400);
            let lines = town.report();
            assert_eq!(told(&lines, "Scholars(1000)"), human, "{lines:?}");
            assert_eq!(told(&lines, &format!("[({hero}, 2)]")), human, "{lines:?}");
            if !human {
                assert!(town.screen().popup.is_none());
                return;
            }
            key(&mut town, 500, Key::Return);
            let lines = town.report();
            let shown = format!("hero {hero}'s level-up to level 2 shown");
            assert!(told(&lines, &shown), "{lines:?}");
            let mut pixels =
                h3_render::screen::Screen::new(800, 600, h3_map_view::compose::FORMAT).unwrap();
            town.draw(&mut pixels).unwrap();
            // The left offer, then the OK: Blue's decision answered through its seat.
            click(&mut town, 600, (353, 413));
            key(&mut town, 700, Key::Return);
            let lines = town.report();
            assert!(
                told(&lines, "level-up to level 2 taken: First"),
                "{lines:?}"
            );
            drop(town);
            assert_eq!(viewed.held_level(), None);
            drop(viewed);
            let view = hot.seat(PlayerId::new(1)).unwrap().view.clone().unwrap();
            let info = view.heroes.iter().find(|h| h.id == hero).unwrap();
            assert_eq!(info.details.as_ref().unwrap().level, 2);
        });
    }
}
