//! Play's town screen with an ally's hero on its bars (E24 M7 T9, design-m7 §7.93 to §7.95): a
//! visitor's quick view and dialogs, a garrison hero's hero screen, read-only; the guild's book
//! offered to a visitor for the viewer's gold; a hot seat's human ally's visit's boxes and
//! level-ups in the viewer's turn, a computer ally's none. On the installation's archives (skipped
//! without them).

use h3_contracts::PlayerId;
use h3_map_view::town::played;
use h3_protocol::wire::ServerMessage;
use h3_protocol::wire::game::{
    AdventureCommand, AllySeen, Answer as WireAnswer, HeroChange, Manage, Pos as WirePos,
    SkillLevel, SkillOffer,
};

use super::*;
use crate::hero_play::HeroScreen;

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

/// Blue's Castle Elmwood (a guild of level 1), Blue's Cleric with its spell book on its entrance,
/// Red's hero below it, Red's ally.
const ALLY_GARRISON: &str = r#"
size = 36
terrain = "grass"
explored = "start"
view = [8, 12, 0]
heroes = [
    { at = [18, 21], map_army = [[0, 10]] },
    { at = [18, 20], owner = 1, class = 1, map_army = [[0, 20], [4, 6]], map_secondary = [[6, 2], [19, 1]] },
    { at = [33, 33], owner = 2 },
]
towns = [
    { at = [20, 20], faction = 0, owner = 1, buildings = "fort", name = "Elmwood", bits = [
        6, 11] },
]
teams = [0, 0, 1, 2, 3, 4, 5, 6]
teams_in_map = true
"#;

/// A right press at `at` at the host's `now` held (the cursor hidden), then released: what it asked,
/// laid out.
fn held(town: &mut Hosted<'_, '_>, now: u64, at: (i32, i32), ask: &str) {
    let mut pixels =
        h3_render::screen::Screen::new(800, 600, h3_map_view::compose::FORMAT).unwrap();
    town.input(&point(at), now);
    town.input(&Input::Event(Event::Key(Key::RightButton), None), now);
    assert!(town.hides_cursor(), "{ask}");
    town.draw(&mut pixels).unwrap();
    town.input(
        &Input::Event(Event::KeyUp(Key::RightButton), None),
        now + 50,
    );
    let lines = town.report();
    assert!(told(&lines, ask), "{lines:?}");
    assert!(!told(&lines, "not laid out"), "{lines:?}");
}

#[test]
fn an_ally_s_visitor_s_portrait_opens_nothing_its_quick_view_and_dialogs_are_held() {
    // `castle-ally`'s Ashford, Blue's Knight its visitor (recorded, `ally-hero`): its portrait and
    // its stack clicked twice each are only selected (0x5C7A83, 0x5C7B55: the bar's owner not the
    // player); the right button holds its quick view and its stack's dialog.
    with_town(CASTLE_ALLY, "ally-hero", |drawn, viewed| {
        let town = open_first(drawn, viewed);
        let hero = blue(viewed);
        let screens = answer(viewed, town);
        let told_hero = screens[0].1.allies[0].clone();
        assert_eq!((told_hero.hero, screens[0].1.allies.len()), (hero, 1));
        assert_eq!(told_hero.army.len(), 2);
        assert!(matches!(
            told_hero.seen,
            AllySeen::Visitor { book: true, ref stacks, .. } if stacks.len() == 2
        ));
        let (chain, kit, halls) = drawn.opened(viewed, &screens);
        assert_eq!(chain.item.heroes, [None, Some(hero)]);
        let given = (viewed, drawn.fixed(&halls));
        let mut town = Hosted::open(&chain, kit, given, AT, (true, Bugs::Original), &[]).unwrap();
        town.tick(400);
        town.report();
        for (now, at) in [
            (500, PORTRAIT),
            (600, PORTRAIT),
            (700, (334, 515)),
            (800, (334, 515)),
        ] {
            click(&mut town, now, at);
        }
        let lines = town.report();
        assert!(
            lines.iter().all(|l| l.contains("town 0's screen")),
            "{lines:?}"
        );
        held(&mut town, 1_000, PORTRAIT, "Quick(Lower)");
        held(&mut town, 1_100, (334, 515), "Held((Lower, 0))");
    });
}

#[test]
fn an_ally_s_garrison_hero_s_portrait_opens_its_hero_screen_which_changes_nothing() {
    // A hot seat: Blue's Cleric into its Elmwood's garrison in Blue's turn, then Red's hero onto its
    // entrance: the upper portrait (0x5C797E tests no owner) opens Blue's hero's screen as the
    // engine tells it with the town's facts, every change disabled (a stack's press, Tight): no
    // command; its Spell Book, its quick view and its stack's dialog.
    with_drawn(ALLY_GARRISON, "ally-garrison", |drawn, file| {
        let [red, blue] = [0, 1].map(PlayerId::new);
        let duration = (4, hot_seat::UNLIMITED);
        let game = begin(&file.0, Some(&[0, 1]), duration, drawn.rules).unwrap();
        let mut hot = HotSeat::start(&game, drawn.rules).unwrap();
        let enter = GameCommand::Town {
            command: TownCommand::Heroes {
                town: 0,
                change: TownHeroChange::Enter {},
            },
        };
        for (player, command) in [
            (red, GameCommand::EndTurn {}),
            (blue, enter),
            (blue, GameCommand::EndTurn {}),
        ] {
            assert_eq!(hot.play(player, command).unwrap(), None);
        }
        let mut kept = Kept::default();
        let mut viewed = red_view(&mut hot, (&file.0, drawn.rules), &mut kept);
        let view = viewed.view().unwrap();
        let visitor = view.adventure.heroes.iter().find(|h| h.owner == 0).unwrap();
        let (visitor, mut entrance) = (visitor.id, visitor.pos);
        entrance.y -= 1;
        assert_eq!(viewed.walk(0, visitor, vec![entrance]).unwrap(), None);
        let screens = answer(&mut viewed, 0);
        let told_hero = &screens[0].1.allies[0];
        let AllySeen::Held { skills, worn, .. } = &told_hero.seen else {
            panic!("{told_hero:?}");
        };
        let skill = |skill, level| SkillLevel { skill, level };
        assert_eq!(skills, &[skill(6, 2), skill(19, 1)]);
        assert!(worn[17].is_some());
        let hero = told_hero.hero;
        let object = (drawn.map.objects.iter())
            .position(|o| (o.anchor.x, o.anchor.y) == (20, 20))
            .unwrap();
        let opened = TownOpened::Entered(object);
        let view = viewed.view().unwrap();
        let facts = Facts::of(&view, opened, &drawn.sources(&screens), 0).unwrap();
        assert_eq!(facts.heroes, [Some(hero), Some(visitor)]);
        let mut kit = Kit::new(
            drawn.town.clone(),
            (drawn.layout, drawn.tables, drawn.texts),
            drawn.archives,
        )
        .unwrap();
        let halls = Halls::of(&facts, drawn.rules, &mut kit).unwrap();
        let chain = Chain::new(facts);
        let given = (&mut viewed as &mut dyn Session, drawn.fixed(&halls));
        let mut town = Hosted::open(&chain, kit, given, AT, (true, Bugs::Original), &[]).unwrap();
        town.tick(400);
        let portrait = (270, 419);
        click(&mut town, 500, portrait);
        click(&mut town, 600, portrait);
        let lines = town.report();
        let opened = format!("the hero screen of hero {hero} opened");
        assert!(told(&lines, &opened), "{lines:?}");
        // Its first stack, then its third slot; Tight: nothing sent.
        for (now, at) in [(700, (108, 524)), (740, (240, 524)), (780, (572, 542))] {
            click(&mut town, now, at);
        }
        let lines = town.report();
        assert!(
            !told(&lines, "taken") && !told(&lines, "refused"),
            "{lines:?}"
        );
        held(&mut town, 800, (108, 524), "");
        // Its Spell Book: the engine's spells of it.
        click(&mut town, 900, (631, 332));
        let lines = town.report();
        assert!(told(&lines, "spell book opened"), "{lines:?}");
        key(&mut town, 950, Key::Escape);
        key(&mut town, 1_000, Key::Escape);
        let lines = town.report();
        assert!(told(&lines, "the hero screen closed"), "{lines:?}");
        held(&mut town, 1_100, portrait, "Quick(Upper)");
        held(&mut town, 1_200, (334, 419), "Held((Upper, 0))");
    });
}

#[test]
fn an_ally_s_garrison_hero_s_quest_log_opens_its_owner_s_quests() {
    // E24 L9, MCL-Q331 (b) (`MCL-STUB-220` lifted): Blue's Cleric visits a Seer's Hut beside its town
    // and goes into its garrison; Red's hero visits the town, opens Blue's hero's screen, and its
    // Quest Log lists Blue's quest as the town's answer tells it, Red's own none.
    let hut = r#"
objects = [
    { def = "AVXseer0.def", at = [21, 21], quest = { level = 30 } },
]
"#;
    let text = format!("{ALLY_GARRISON}{hut}");
    with_drawn(&text, "ally-quests", |drawn, file| {
        let [red, blue] = [0, 1].map(PlayerId::new);
        let duration = (4, hot_seat::UNLIMITED);
        let game = begin(&file.0, Some(&[0, 1]), duration, drawn.rules).unwrap();
        let mut hot = HotSeat::start(&game, drawn.rules).unwrap();
        assert_eq!(hot.play(red, GameCommand::EndTurn {}).unwrap(), None);
        let own = hot.seat(blue).unwrap().view.as_ref().unwrap();
        let cleric = own.hero_list[0];
        let home = (own.adventure.heroes.iter())
            .find(|h| h.id == cleric)
            .unwrap()
            .pos;
        // The hut's entrance beside the tile right below the town's (it is not entered from above).
        let [below, seer] = [19, 20].map(|x| WirePos { x, y: 21, ..home });
        let walk = |to: WirePos| GameCommand::Adventure {
            command: AdventureCommand::MoveHero {
                hero: cleric,
                path: vec![to],
            },
        };
        let enter = GameCommand::Town {
            command: TownCommand::Heroes {
                town: 0,
                change: TownHeroChange::Enter {},
            },
        };
        let walks = [below, seer, below, home].map(walk);
        for command in walks.into_iter().chain([enter, GameCommand::EndTurn {}]) {
            assert_eq!(hot.play(blue, command).unwrap(), None);
        }
        let mut kept = Kept::default();
        let mut viewed = red_view(&mut hot, (&file.0, drawn.rules), &mut kept);
        let view = viewed.view().unwrap();
        let visitor = view.adventure.heroes.iter().find(|h| h.owner == 0).unwrap();
        let (visitor, mut entrance) = (visitor.id, visitor.pos);
        entrance.y -= 1;
        assert_eq!(viewed.walk(0, visitor, vec![entrance]).unwrap(), None);
        assert!(viewed.view().unwrap().quests.is_empty());
        let screens = answer(&mut viewed, 0);
        let told_hero = screens[0].1.allies[0].clone();
        let AllySeen::Held { quests, .. } = &told_hero.seen else {
            panic!("{told_hero:?}");
        };
        assert_eq!(quests.len(), 1);
        let fixed = super::super::hosted::screen(drawn);
        let ally = Some((0, told_hero.clone()));
        let opened = HeroScreen::open_told(&viewed, fixed, told_hero.hero, ally);
        let mut screen = opened.unwrap();
        screen.report();
        for event in [Event::Key(Key::Q), Event::KeyUp(Key::Q)] {
            screen.input(&mut viewed, &Input::Event(event, None), 100);
        }
        let lines = screen.report();
        assert!(told(&lines, "opened Quests (1)"), "{lines:?}");
        // R-l9-1: Red's own hero in the list at the right: its Quest Log is Red's, empty.
        screen.input(
            &mut viewed,
            &Input::Event(Event::Key(Key::Return), None),
            110,
        );
        screen.input(
            &mut viewed,
            &Input::Event(Event::KeyUp(Key::Return), None),
            120,
        );
        let own = (699, 110);
        for event in [
            Event::Click {
                down: true,
                at: own,
            },
            Event::Click {
                down: false,
                at: own,
            },
        ] {
            screen.input(&mut viewed, &point(own), 130);
            screen.input(&mut viewed, &Input::Event(event, None), 130);
        }
        for event in [Event::Key(Key::Q), Event::KeyUp(Key::Q)] {
            screen.input(&mut viewed, &Input::Event(event, None), 140);
        }
        let lines = screen.report();
        assert!(
            told(&lines, &format!("the hero screen shows hero {visitor}")),
            "{lines:?}"
        );
        assert!(told(&lines, "opened Quests (0)"), "{lines:?}");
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
        let asked = (town, [None, Some(hero)], &[][..]);
        let (_, early) = played::guild(&view, asked, drawn.rules, 0).unwrap();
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
        let seen = &now[0].1.allies[0].seen;
        assert!(matches!(seen, AllySeen::Visitor { book: false, .. }));
        // The town opens no hero screen of an ally's visitor, the Kingdom Overview does, with its
        // book (TWN-VEW-009): read where the hero has one.
        assert!(viewed.book(hero, &[]).unwrap().flatten().is_some());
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

/// Red's Fenhollow, whose event of Red's on day 2 builds the Academy, Blue's hero (Red's ally's) on
/// its entrance.
const ALLY_EVENTS: &str = include_str!("../../../../../../map/town/situations/ally-events.toml");

#[test]
fn a_hot_seat_s_ally_s_gifts_of_a_town_event_s_building_are_lent_to_the_turn_s_start() {
    // E24 L11 (`MCL-STUB-219` lifted; design-last §9.118): Red's record of its day-2 start tells the
    // Academy built and nothing of Blue's hero; what Blue's seat was told of the same command comes
    // beside it, by Red's message's number. The level it gave holds the game: Blue's to answer.
    with_drawn(ALLY_EVENTS, "ally-events", |drawn, file| {
        let duration = (4, hot_seat::UNLIMITED);
        let game = begin(&file.0, Some(&[0, 1]), duration, drawn.rules).unwrap();
        let mut hot = HotSeat::start(&game, drawn.rules).unwrap();
        let blue_s = PlayerId::new(1);
        assert_eq!(hot.end_turn().unwrap(), Some(blue_s));
        // Red's turn runs, and Red's view shows it, though Blue alone may act.
        assert_eq!(hot.end_turn().unwrap(), Some(blue_s));
        assert_eq!(hot.viewer(), Some(PlayerId::new(0)));
        let mut kept = Kept::default();
        let mut viewed = red_view(&mut hot, (&file.0, drawn.rules), &mut kept);
        let hero = blue(&viewed);
        let (record, live) = viewed.record().unwrap();
        let [(n, lent)] = &live.lent[..] else {
            panic!("{:?}", live.lent);
        };
        let gained = |e: &GameEvent| {
            matches!(e, GameEvent::HeroChanged {
                hero: h,
                change: HeroChange::GainExperience { amount: 1000 },
                ..
            } if *h == hero)
        };
        assert!(lent.iter().any(gained), "{lent:?}");
        let own = record.messages.iter().find_map(|m| match m {
            ServerMessage::GameEvents { n: at, events } if at == n => Some(events),
            _ => None,
        });
        let own = own.unwrap();
        let built = |e: &GameEvent| matches!(e, GameEvent::TownBuilt { event: Some(_), .. });
        assert!(own.iter().any(built) && !own.iter().any(gained));
        let (leveled, colour) = viewed.held_level().unwrap();
        assert_eq!((leveled.up.level, colour), (2, 1));
        assert!(viewed.decision().is_none());
        let first = WireAnswer::LevelUp {
            offer: SkillOffer::First,
        };
        assert_eq!(viewed.answer(0, first).unwrap(), None);
        assert_eq!(viewed.held_level(), None);
    });
}
