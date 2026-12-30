//! The mouse under a box and on another player's turn (E24 M8, the second hand test's finding 1,
//! design-m8 §8.54): `message_box_build` shows it whatever hid it before (`mouse_show` 0x50D5B0
//! with 1 at 0x4F749D), so does a defended battle's end (0x4AE91F); a network game's map messages
//! (`network_map_message` 0x482010) never hide it. [`Loop::mouse_held`] holds every timeline test
//! to it.

use super::*;

use h3_ui::message::Style;

use super::computers::{computing, takes};
use super::defends::{attacked_to, network, played_live};
use super::turns::laid;
use crate::reach::Hosted;

impl Loop {
    /// What a player needs of the mouse, asked after every millisecond any test runs: shown while a
    /// box is open, and whenever the map takes the viewer's input, on its own turn or on another
    /// player's in a server's view (no walk, no dissolve, no battle's switch under way). A popup
    /// held by the right button, over the map or a box, is none of them: it hides the mouse until
    /// the button's release (`popup_run_held` 0x602A40; recorded: `popup-map`'s and `popup-visions`' frames, E24 M6 T9).
    pub(in crate::timeline) fn mouse_held(&self, t: u32) {
        if self.popup_held() || self.describing.is_some() {
            return assert!(
                !self.cursor.shown,
                "{t} ms: a popup is held and the mouse shown"
            );
        }
        assert!(
            self.boxed.is_none() || self.cursor.shown,
            "{t} ms: a box is open and the mouse hidden"
        );
        let held = self.dissolving.is_some() || self.switching.is_some() || self.moving.is_some();
        let takes = self.drawn.waiting || self.ai.is_none();
        assert!(
            !takes || held || self.cursor.shown,
            "{t} ms: the map takes the input and the mouse is hidden"
        );
    }
}

#[test]
fn a_box_shows_the_mouse_whatever_hid_it() {
    // Told over a computer's turn whose steps in sight hid it (a hot seat's, a single game's): the
    // box shows it; hidden again by the next step alone.
    let (start, actions, ms, _) = computing("ai-walk");
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    let mut told = None;
    for t in 1..=ms {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
        if told.is_none() && l.ai.is_some() && !l.cursor.shown {
            l.say_box(HostBox {
                at: t + 1,
                after: 0,
                dialog: laid("Tan has been vanquished.", Style::Ok),
                ms: Some(200),
                adds: [0; 7],
                own: false,
            });
            told = Some(t);
        }
        if l.box_told() {
            assert!(l.cursor.shown, "{t} ms");
        }
    }
    assert!(told.is_some() && l.boxes_closed().len() == 1);
}

#[test]
fn the_box_after_the_viewer_s_last_hero_fell_in_another_s_turn_shows_the_mouse() {
    // The hand test's case: the viewer's hero beaten on another player's turn that goes on (a
    // battle in the window, the map shown again, the hero dissolved), then its elimination told.
    let (mut start, actions, end) = network(None);
    start.turns.truncate(1);
    start.turns[0].open = true;
    let (_, given, actions) = played_live(start, actions, (&[end], &[]), 4_000);
    let mut l = attacked_to(&given, &actions, 4_000);
    assert!(l.ai.is_some() && l.drawn.waiting && l.defending.is_none());
    assert_eq!(l.drawn().left, [0]);
    assert!(l.cursor.shown);
    l.say_box(HostBox {
        at: 4_001,
        after: 0,
        dialog: laid("You have been eliminated.", Style::Ok),
        ms: None,
        adds: [0; 7],
        own: false,
    });
    l.run(4_001, &[]).unwrap();
    assert!(l.box_told() && l.cursor.shown);
    l.run(4_002, &[Action::BoxKey(Key::Ok), Action::BoxKeyUp(Key::Ok)])
        .unwrap();
    assert!(l.boxed.is_none() && l.cursor.shown);
}

#[test]
fn another_s_pickup_in_sight_leaves_the_mouse_as_it_was() {
    // `ai-walk`'s computer takes an object at its walk's end in the viewer's sight, its turn left
    // open. In a server's view (E24 M8 T11) the object is gone at once, nothing dissolved, the mouse
    // the viewer's; on this machine's own computers' turns it dissolves, the mouse hidden as their
    // steps left it.
    let (mut start, actions, ..) = computing("ai-walk");
    takes(
        &mut start.turns[0].walks[0],
        vec![(Pos { x: 21, y: 24, z: 0 }, 0, Fade::Pickup)],
    );
    start.turns.truncate(1);
    start.turns[0].open = true;
    for others in [true, false] {
        let mut start = start.clone();
        start.host = Some(Hosted {
            others,
            ..Hosted::default()
        });
        let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
        let mut dissolved = 0;
        for t in 1..=3_000 {
            l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
                .unwrap();
            if l.dissolving.is_some() {
                dissolved = t;
                assert!(!l.cursor.shown, "{t} ms");
            }
            assert!(l.cursor.shown || !others, "{t} ms");
        }
        assert!((dissolved > 0) != others && l.ai.is_some());
        assert_eq!(l.drawn.gone.len(), 1);
        assert_eq!(l.cursor.shown, others);
    }
}
