//! The chat through a battle: its lines' lives across the hand-over, and their sounds.

use alloc::string::{String, ToString as _};
use alloc::vec::Vec;

use super::BattleChat;
use crate::clock::{ChatLine, ClockArt, Line, Linked, Said, Warning};

fn art() -> ClockArt {
    ClockArt {
        tick: 60,
        life: 20_000,
        entries: 3,
        sound: "timeover.wav".to_string(),
        more: 10_000,
        chat: "chat.wav".to_string(),
        system: "sysmsg.wav".to_string(),
        exit: "playexit.wav".to_string(),
        deadline: 15_000,
    }
}

fn player(text: &str) -> Said {
    Said::Player(Line {
        from: 1,
        to: None,
        whisper: false,
        text: text.to_string(),
    })
}

#[test]
fn the_map_s_lines_go_on_through_the_battle_and_back() {
    // Handed over at the map's 5 000 with a line drawn at 1 000; the battle takes 18 s.
    let lines = [ChatLine {
        said: player("before"),
        drawn: Some(1_000),
    }];
    let mut chat = BattleChat::new(&art(), &lines, [None; 4]);
    // The first draw always tells what it shows; then only what changes.
    assert!(chat.draw(5_000));
    assert_eq!(chat.shown(), [player("before")]);
    assert!(!chat.draw(5_100));
    chat.say(15_000, Said::Warning(Warning::Seconds(9)));
    assert!(chat.draw(15_020) && !chat.draw(21_000));
    // The map's line's 20 s end in the battle; the warning's go on over the map: drawn 7 980 ms
    // before the hand-over's millisecond by its clock.
    assert!(chat.draw(21_001));
    assert_eq!(chat.shown(), [Said::Warning(Warning::Seconds(9))]);
    chat.say(22_990, Said::Out);
    let left = [
        ChatLine {
            said: Said::Warning(Warning::Seconds(9)),
            drawn: Some(-2_980),
        },
        ChatLine {
            said: Said::Out,
            drawn: None,
        },
    ];
    assert_eq!(chat.left(18_000), left);
    // No line at all is a chat too: its first draw tells it.
    let mut empty = BattleChat::new(&art(), &[], [None; 4]);
    assert!(empty.draw(0) && !empty.draw(1));
    assert_eq!(empty.left(1), []);
}

#[test]
fn each_line_plays_its_sound_but_over_the_chat_s_last() {
    let lengths = [Some(400), Some(300), None, Some(1_000)];
    let mut chat = BattleChat::new(&art(), &[], lengths);
    let plays = |chat: &mut BattleChat, t, said| chat.say(t, said);
    let said = [
        (0, player("a"), Some("chat.wav")),
        (399, Said::Warning(Warning::Minute), None),
        (
            400,
            Said::Warning(Warning::Seconds(9)),
            Some("timeover.wav"),
        ),
        (1_400, Said::Out, Some("timeover.wav")),
        (2_400, Said::Link(Linked::Lost), Some("sysmsg.wav")),
        // A sound the installation lacks.
        (9_000, Said::Link(Linked::Left(1)), None),
        (9_000, Said::Turn(1), Some("sysmsg.wav")),
    ];
    for (t, line, sound) in said {
        assert_eq!(plays(&mut chat, t, line).as_deref(), sound, "{t}");
    }
    // The ring's oldest dropped.
    let last: Vec<Said> = [
        Said::Link(Linked::Lost),
        Said::Link(Linked::Left(1)),
        Said::Turn(1),
    ]
    .into();
    assert_eq!(chat.shown(), last);
}

#[test]
fn a_quiet_chat_tells_its_lines_at_their_next_change_and_the_newest_that_fit_are_built() {
    // E24 M6 T9 (design-m6 §6.61): the exchange screen's: a line of the map's drawn before shows
    // once another comes, or as its time is over.
    let lines = [ChatLine {
        said: player("before"),
        drawn: Some(1_000),
    }];
    let quiet = || BattleChat::new(&art(), &lines, [None; 4]).quiet();
    let mut chat = quiet();
    assert!(!chat.draw(5_000));
    assert_eq!(chat.say(6_000, player("now")), None);
    assert!(chat.draw(6_000));
    assert_eq!(chat.shown().len(), 2);
    let mut chat = quiet();
    assert!(!chat.draw(21_000));
    assert!(chat.draw(21_001));
    assert!(chat.shown().is_empty());
    // The newest lines, oldest first, of three wrapped lines at most.
    let lines = ["a long one", "one", "two two"].map(String::from);
    let words = |line: &str| i64::try_from(line.split(' ').count()).unwrap();
    assert_eq!(super::built(&lines, words, 3), "one\ntwo two");
    assert_eq!(super::built(&lines, words, 6), "a long one\none\ntwo two");
    assert_eq!(super::built(&lines, words, 1), "");
    assert_eq!(super::built(&[], words, 1), "");
}
