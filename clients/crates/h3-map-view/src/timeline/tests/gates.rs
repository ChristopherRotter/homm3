//! Town Portal's town list from Advanced (E24 M6 T5e part B, design-m6 §6.28): the dialog over
//! the map from the book's click, a town chosen and OK'd (the landing as below Advanced), the
//! Cancel (nothing shown, free), the caster's own town listed and the list scrolled. Luna at (9,
//! 12), the view's corner (0, 4); Red's towns' entrances (14, 15), (10, 26) and (28, 20) in the
//! game's order (`seq-cast-portal-list-many`: ten).

use super::*;

use super::casts::{VIEW_RECT, run_to, tile};
use crate::live::GateTown;
use h3_ui::town_gate::{self, Caller, Gate, GateLayout, Town};

/// The list open on `towns` as the adapter lays it out, each named by its record.
pub(super) fn opened(towns: &[GateTown]) -> Arc<TownGate> {
    let layout = GateLayout {
        picture: String::from("TPGate.pcx"),
        selection: String::from("TPGateS.pcx"),
        title_font: String::from("bigfont.fnt"),
        font: String::from("smalfont.fnt"),
        font_palette: String::from("game.pal"),
        spell: String::from("SpellScr.def"),
        building: String::from("hallinfr.def"),
        bar: h3_ui::scrollbar::Look {
            id: town_gate::BAR,
            at: [277, 120],
            size: [16, 258],
            def: String::from("OvButn2.def"),
            track: String::from("sliderV.pcx"),
            button: 16,
            step: 9,
        },
        ok: String::from("iOkay.def"),
        cancel: String::from("iCancel.def"),
    };
    let gate = Gate {
        caller: Caller::TownPortal,
        title: String::from("9"),
        subtitle: String::from("687"),
        towns: towns
            .iter()
            .map(|t| Town {
                name: alloc::format!("{:?}", t.name),
                takes: true,
            })
            .collect(),
    };
    let window = town_gate::layout(&layout, &gate, (town_gate::PLACE, 0));
    Arc::new(TownGate::new(window, &gate, (layout.bar, Bugs::Original)))
}

/// The list shown at `t`, none without one.
fn shown(l: &Loop) -> Option<Arc<TownGate>> {
    l.drawn().gate.clone()
}

#[test]
fn the_list_opens_at_the_books_click_the_map_standing_still() {
    // The book's close at 300 opens the list in that millisecond, its OK disabled, nothing
    // selected, the book's cursor kept; under it no objects' step until its close.
    let l = run_to("cast-portal-list", 300);
    let gate = shown(&l).unwrap();
    assert!(l.gating.is_some() && !l.book && l.boxed.is_none());
    // Its Enter and Escape the list's, not the window's (E24 M6 T6b's side check).
    assert!(l.box_keys());
    assert_eq!(gate.selected(), None);
    assert!(gate.window.message.shown.state(town_gate::OK).disabled);
    assert_eq!(
        (l.cursor.kind, l.cursor.frame),
        (DEFAULT_CURSOR, l.rules.book)
    );
    assert_eq!(run_to("cast-portal-list-cancel", 559).state(559).objects, 0);
}

#[test]
fn a_town_chosen_and_okd_lands_on_its_entrance() {
    // The third row's press at 400 selects the far town; the OK's click at 500 closes the list
    // and lands as below Advanced: the view's corner (19, 12), the view dissolved in; at the
    // dissolve's end (764) the points less 300 and the cost (12 at Advanced) spent.
    let l = run_to("cast-portal-list", 400);
    assert_eq!(shown(&l).and_then(|g| g.selected()), Some(2));
    let l = run_to("cast-portal-list", 500);
    let s = l.state(500);
    assert!(l.gating.is_none() && s.drawn.gate.is_none());
    assert_eq!(s.view, ViewAt { x: 19, y: 12, z: 0 });
    assert_eq!(s.hero.map(|h| h.at), Some(tile(28, 20)));
    assert_eq!(s.drawn.dissolve.as_ref().map(|d| d.rect), Some(VIEW_RECT));
    let l = run_to("cast-portal-list", 764);
    assert_eq!(l.state(764).points, Some(1460));
    let i = l.selected_hero().unwrap();
    assert_eq!(l.kingdom.heroes[i].mana, 18);
}

#[test]
fn the_cancel_shows_nothing_and_costs_nothing() {
    // Escape's key down at 500 presses the Cancel; its key up at 560 closes the list: no box,
    // the objects' step due since the list opened, the mana and the points as they were, the
    // book's cursor kept.
    let l = run_to("cast-portal-list-cancel", 500);
    assert!(shown(&l).is_some_and(|g| g.window.message.shown.state(town_gate::CANCEL).pressed));
    let l = run_to("cast-portal-list-cancel", 560);
    let s = l.state(560);
    assert!(l.gating.is_none() && l.boxed.is_none() && s.drawn.gate.is_none());
    assert_eq!(s.objects, 2);
    let i = l.selected_hero().unwrap();
    assert_eq!(l.kingdom.heroes[i].mana, 30);
    assert_eq!(
        (l.cursor.kind, l.cursor.frame),
        (DEFAULT_CURSOR, l.rules.book)
    );
}

#[test]
fn the_casters_own_town_is_listed_and_chosen_by_enter() {
    // The caster in Red's first town: listed (the book's lift clears its visitor, MCL-Q218), its
    // row 0 chosen at once at 400, Enter's key up at 560 lands on the same entrance.
    let l = run_to("cast-portal-list-own", 400);
    assert_eq!(shown(&l).and_then(|g| g.selected()), Some(0));
    let l = run_to("cast-portal-list-own", 560);
    assert!(l.gating.is_none());
    assert_eq!(l.state(560).hero.map(|h| h.at), Some(tile(14, 15)));
}

#[test]
fn ten_towns_scroll_by_the_bars_arrow_and_the_last_is_chosen() {
    // The bottom arrow's click at 400 scrolls by one (ten towns, two ticks); row 8 at 500 is the
    // tenth town; the OK at 600 lands on its entrance (10, 28).
    let l = run_to("cast-portal-list-scrolled", 400);
    assert_eq!(shown(&l).map(|g| g.scroll()), Some(1));
    let l = run_to("cast-portal-list-scrolled", 500);
    assert_eq!(shown(&l).and_then(|g| g.selected()), Some(9));
    let l = run_to("cast-portal-list-scrolled", 600);
    assert_eq!(l.state(600).hero.map(|h| h.at), Some(tile(10, 28)));
}

#[test]
fn a_choice_the_facts_did_not_land_on_is_refused() {
    // The facts' `to` another town's entrance than the one OK'd: refused at the OK.
    let (mut start, actions, _, _) = casts::casting("cast-portal-list");
    start.casts[0].to = Some(tile(14, 15));
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    let mut refused = None;
    for t in 1..=600 {
        if let Err(e) = l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice)) {
            refused = Some((t, e));
            break;
        }
    }
    assert_eq!(refused, Some((500, Unplayable::Cast(500))));
    // No list laid out for it: refused at the book's click.
    let (mut start, actions, _, _) = casts::casting("cast-portal-list");
    start.cast_gates = Vec::new();
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    let mut refused = None;
    for t in 1..=400 {
        if let Err(e) = l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice)) {
            refused = Some((t, e));
            break;
        }
    }
    assert_eq!(refused, Some((300, Unplayable::Spell(9))));
}

/// The loop of `id` with its actions changed by `change`, run to `until`: the first refusal.
fn refused_with(
    id: &str,
    until: u32,
    change: impl FnOnce(&mut Start, &mut BTreeMap<u32, Vec<Action>>),
) -> (Loop, Option<(u32, Unplayable)>) {
    let (mut start, mut actions, _, _) = casts::casting(id);
    change(&mut start, &mut actions);
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    for t in 1..=until {
        if let Err(e) = l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice)) {
            return (l, Some((t, e)));
        }
    }
    (l, None)
}

#[test]
fn a_rows_press_and_release_apart_and_the_right_button_ignored() {
    // The third row pressed at 400 and released at 410 (a click's two halves), the right
    // button's press over it at 420: the far town selected, nothing else.
    let (l, refused) = refused_with("cast-portal-list", 420, |_, actions| {
        actions.insert(400, alloc::vec![Action::Press([392, 280])]);
        actions.insert(410, alloc::vec![Action::Release([392, 280])]);
        actions.insert(420, alloc::vec![Action::RightPress]);
    });
    assert_eq!(refused, None);
    assert!(l.gating.is_some());
    assert_eq!(shown(&l).and_then(|g| g.selected()), Some(2));
}

#[test]
fn a_cancel_the_facts_charged_is_refused() {
    let (_, refused) = refused_with("cast-portal-list-cancel", 600, |start, _| {
        start.casts[0].spent = Some(560);
    });
    assert_eq!(refused, Some((560, Unplayable::Cast(560))));
}

#[test]
fn the_oks_click_sounds_as_a_buttons_press() {
    let press = |t: u32| alloc::format!("{t} effect button.wav");
    assert_eq!(
        casts::effects("cast-portal-list", 600),
        [
            press(100),
            press(500),
            "500 effect telptout.wav".to_string()
        ]
    );
}
