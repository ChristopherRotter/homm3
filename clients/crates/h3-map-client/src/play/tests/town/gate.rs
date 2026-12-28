//! Play's Castle Gate (E24 M7 T6e4, design-m7 §7.81) on `inferno-gates`' map: Ashford's visitor,
//! its destinations Briarwood (the Order of Fire's box at the arrival) and Elmgrave. On the
//! installation's archives (skipped without them).

use h3_map_view::town::sequence::Window;

use super::*;

const INFERNO_GATES: &str =
    include_str!("../../../../../../map/town/situations/inferno-gates.toml");

/// The gate, the list's first and second rows, its OK and Cancel, the town list's first slot.
const GATE: (i32, i32) = (258, 215);
const ROWS: [(i32, i32); 2] = [(392, 230), (392, 255)];
const OK: (i32, i32) = (294, 482);
const CANCEL: (i32, i32) = (507, 482);
const SLOT: (i32, i32) = (768, 446);

/// Red's hero on the tile left of the anchor of its town named `name` in `s`'s view, none.
fn visitor_of(s: &dyn Session, name: &str) -> Option<u16> {
    let view = s.view().unwrap();
    let town = view.towns.iter().find(|t| t.name == name).unwrap();
    let at = (town.anchor.x - 2, town.anchor.y);
    (view.adventure.heroes.iter())
        .find(|h| (h.pos.x, h.pos.y) == at)
        .map(|h| h.id)
}

/// The host's passes from `now` until the screen's switch ended: the millisecond.
fn switched(town: &mut Hosted<'_, '_>, mut now: u64) -> u64 {
    while town.screen().switching() {
        now += 10;
        town.tick(now);
    }
    now
}

#[test]
fn the_gate_sends_the_visitor_and_the_screen_follows() {
    with_town(INFERNO_GATES, "gate-sends", |drawn, viewed| {
        open_first(drawn, viewed);
        let hero = visitor_of(viewed, "Ashford").unwrap();
        let spell_power = |s: &dyn Session| {
            let view = s.view().unwrap();
            let info = view.heroes.iter().find(|h| h.id == hero).unwrap();
            info.details.as_ref().unwrap().primary[2]
        };
        let power = spell_power(viewed);
        let mut pixels =
            h3_render::screen::Screen::new(800, 600, h3_map_view::compose::FORMAT).unwrap();
        let (chain, kit, halls) = drawn.opened(viewed, &[]);
        let place = |name: &str| {
            (chain.item.list.iter())
                .position(|l| l.name == name)
                .unwrap()
        };
        let (briarwood, elmgrave) = (place("Briarwood"), place("Elmgrave"));
        let entrance = |p: usize| chain.item.list[p].entrance;
        let s: &mut dyn Session = &mut *viewed;
        let given = (s, drawn.fixed(&halls));
        let mut town = Hosted::open(&chain, kit, given, AT, (true, Bugs::Original), &[]).unwrap();
        town.tick(400);
        town.report();
        // The list over the screen; the OK before a row nothing; Cancel closes it, nothing sent.
        click(&mut town, 500, GATE);
        assert_eq!(town.screen().window(), Some(Window::Gate));
        town.draw(&mut pixels).unwrap();
        click(&mut town, 510, OK);
        assert_eq!(town.screen().window(), Some(Window::Gate));
        assert!(town.sounds().is_empty(), "the disabled OK's press silent");
        click(&mut town, 520, CANCEL);
        assert_eq!(town.screen().window(), None);
        assert_eq!(town.sounds().len(), 1, "the Cancel's press");
        let lines = town.report();
        assert!(told(&lines, "the Castle Gate's list opened"), "{lines:?}");
        assert!(!told(&lines, "CastleGate {"), "{lines:?}");
        // The first row, the OK: the jump, the old town's panel until the load, then Briarwood's
        // with the arrival's box.
        click(&mut town, 600, GATE);
        click(&mut town, 610, ROWS[0]);
        click(&mut town, 620, OK);
        let lines = town.report();
        assert!(
            told(&lines, "CastleGate {") && told(&lines, "taken"),
            "{lines:?}"
        );
        assert!(told(&lines, "the arrival's boxes: [Primary"), "{lines:?}");
        assert!(town.screen().switching());
        assert_eq!(
            town.visitor(),
            entrance(0),
            "the old town's facts until the load"
        );
        let now = switched(&mut town, 620);
        town.draw(&mut pixels).unwrap();
        assert_eq!(town.screen().shown_place(), Some(briarwood));
        assert_eq!(
            town.screen().list().1,
            Some(0),
            "the frame on the town left"
        );
        assert_eq!(town.visitor(), entrance(briarwood));
        assert!(town.screen().popup.is_some(), "the Order of Fire's box");
        key(&mut town, now + 10, Key::Return);
        assert!(town.screen().popup.is_none());
        // From there on to Elmgrave (no box), then a switch by the list to the town after the one
        // first left: the close selects the hero still, on Elmgrave's entrance.
        click(&mut town, now + 100, GATE);
        click(&mut town, now + 110, ROWS[1]);
        key(&mut town, now + 120, Key::Return);
        let now = switched(&mut town, now + 120);
        assert_eq!(town.screen().shown_place(), Some(elmgrave));
        assert!(town.screen().popup.is_none());
        click(&mut town, now + 10, SLOT);
        assert!(
            !town.screen().switching(),
            "the slot of the town first left"
        );
        key(&mut town, now + 20, Key::Down);
        let now = switched(&mut town, now + 20);
        assert_eq!(town.screen().shown_place(), Some(1));
        assert_eq!(town.screen().list().1, Some(1));
        assert_eq!(town.visitor(), entrance(elmgrave), "the hero sent last");
        town.tick(now + 10);
        drop(town);
        assert_eq!(visitor_of(viewed, "Elmgrave"), Some(hero));
        assert_eq!(visitor_of(viewed, "Ashford"), None);
        assert_eq!(spell_power(viewed), power + 1);
    });
}

#[test]
fn on_another_players_turn_the_gates_ok_sends_nothing() {
    // Blue's turn on the game fresh, Red's hero still in Ashford: the list opens and a row
    // selects, its OK never enabled (design-m8 §8.25); on the own turn the same clicks send it
    // (the test above). A message kept then drops the list with the screen (`Hosted::cancel`).
    with_town(INFERNO_GATES, "gate-waits", |drawn, viewed| {
        let hero = visitor_of(viewed, "Ashford").unwrap();
        assert_eq!(viewed.end_turn(0).unwrap(), Ended::Left);
        let (chain, kit, halls) = drawn.opened(viewed, &[]);
        let fixed = Fixed {
            waiting: true,
            ..drawn.fixed(&halls)
        };
        let s: &mut dyn Session = &mut *viewed;
        let given = (s, fixed);
        let mut town = Hosted::open(&chain, kit, given, AT, (true, Bugs::Original), &[]).unwrap();
        town.input(&point(GATE), 390);
        for (now, at) in [(400, GATE), (410, ROWS[0]), (420, OK)] {
            click(&mut town, now, at);
        }
        key(&mut town, 430, Key::Return);
        assert_eq!(town.screen().window(), Some(Window::Gate), "still open");
        let lines = town.report();
        assert!(!told(&lines, "CastleGate {"), "{lines:?}");
        assert!(town.over_shown());
        town.cancel(440, "the test's message");
        assert!(!town.over_shown());
        assert!(town.screen().closed.is_some());
        drop(town);
        assert_eq!(visitor_of(viewed, "Ashford"), Some(hero));
    });
}

#[test]
fn a_refused_jump_closes_the_list_and_a_late_answer_waits_for_the_arrival() {
    with_town(INFERNO_GATES, "gate-late", |drawn, viewed| {
        open_first(drawn, viewed);
        let (chain, kit, halls) = drawn.opened(viewed, &[]);
        let plan = Plan::default();
        let mut late = Late {
            inner: viewed,
            plan: &plan,
        };
        let given = (&mut late as &mut dyn Session, drawn.fixed(&halls));
        let mut town = Hosted::open(&chain, kit, given, AT, (true, Bugs::Original), &[]).unwrap();
        town.tick(400);
        town.report();
        // Refused by the host: told, the list closed as by its Cancel, the town the same.
        let gates = |c: &GameCommand| {
            matches!(
                c,
                GameCommand::Town {
                    command: TownCommand::CastleGate { .. }
                }
            )
        };
        plan.refused.set(Some(gates));
        for (now, at) in [(500, GATE), (510, ROWS[0]), (520, OK)] {
            click(&mut town, now, at);
        }
        let lines = town.report();
        assert!(
            told(&lines, "CastleGate {") && told(&lines, "refused"),
            "{lines:?}"
        );
        assert_eq!(town.screen().window(), None);
        assert!(!town.screen().switching());
        assert_eq!(town.screen().shown_place(), Some(0));
        // Taken, the new town's screen's answer late: not asked again until the arrival's box
        // closed (T6E-6: nothing of the facts replaced under it), then once.
        plan.refused.set(None);
        click(&mut town, 600, GATE);
        click(&mut town, 610, ROWS[0]);
        plan.screens.set(1);
        plan.asked.set(0);
        click(&mut town, 620, OK);
        assert_eq!(plan.asked.get(), 1);
        let now = switched(&mut town, 620);
        town.tick(now + 50);
        assert!(town.screen().popup.is_some());
        assert_eq!(plan.asked.get(), 1, "not under the box");
        key(&mut town, now + 60, Key::Return);
        town.tick(now + 70);
        assert_eq!(plan.asked.get(), 2);
        town.tick(now + 80);
        assert_eq!(plan.asked.get(), 2, "come: not asked again");
    });
}

#[test]
fn the_gate_without_a_visitor_shows_its_box_in_play() {
    with_town(INFERNO_GATES, "gate-none", |drawn, viewed| {
        open_first(drawn, viewed);
        let (chain, kit, halls) = drawn.opened(viewed, &[]);
        let s: &mut dyn Session = &mut *viewed;
        let given = (s, drawn.fixed(&halls));
        let mut town = Hosted::open(&chain, kit, given, AT, (true, Bugs::Original), &[]).unwrap();
        town.tick(400);
        // Briarwood, by the list's Down: no visitor there.
        key(&mut town, 500, Key::Down);
        let now = switched(&mut town, 500);
        click(&mut town, now + 10, GATE);
        assert_eq!(town.screen().window(), None);
        assert!(town.screen().popup.is_some());
        let lines = town.report();
        assert!(!told(&lines, "its notice"), "{lines:?}");
        assert!(!told(&lines, "CastleGate {"), "{lines:?}");
    });
}
