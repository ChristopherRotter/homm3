use super::*;

use alloc::vec;
use h3_ui::text::pack::Pack;

fn texts() -> Catalogue {
    let json = concat!(
        r#"{ "map": { "link": { "lost": "Lost.", "back": "Back." }, "clock": { "system": "<S>:", "seconds_one": "1 second.", "#,
        r#""seconds_other": "{{count}} seconds.", "minute": "1 minute.", "#,
        r#""minutes": "{{minutes}} minutes.", "expired": "Out.", "battle-expired": "Gone." }, "#,
        r#""chat": { "line": "{{name}}: {{text}}", "to": "{{name}}: ({{word}}:{{to}}) {{text}}", "#,
        r#""whisper-to": "whisper to", "whispered": "({{word}}) {{text}}", "whisper": "whisper", "#,
        r#""unknown": "???", "turn": "It's {{name}}'s turn.", "pinging": "pinging everyone...", "#,
        r#""pinging-one": "pinging {{name}}...", "ping": "ping={{ms}}ms", "ping-word": "ping", "#,
        r#""left": "{{name}} left.", "host": "You host.", "unsaid": "Unsaid.", "saved": "{{name}} saved." }, "link": { "lost": "Lost.", "back": "Back." }, "#,
        r#""seat": { "away": "{{name}} away, {{minutes}} min.", "waits": "{{name}} away.", "#,
        r#""back": "{{name}} here." } }, "#,
        r#""player-colour": { "1": "blue" } }"#,
    );
    Catalogue {
        packs: vec![Pack::from_json("en", json).unwrap()],
    }
}

#[test]
fn the_first_warning_comes_at_half_a_minute_s_turn_and_a_quarter_of_a_longer_one() {
    assert_eq!(first(60_000), 30_000);
    assert_eq!(first(120_000), 30_000);
    assert_eq!(first(900_000), 225_000);
}

#[test]
fn the_warnings_follow_the_survey_s_schedule() {
    // One minute (recorded, `seat-clock`): 30 s at 30 059 (29 941 left), then to 10 s left,
    // then each second, none below 2 s.
    assert_eq!(next(29_941, 60_000), 19_941);
    assert_eq!(next(9_961, 60_000), 1_000);
    assert_eq!(next(2_000, 60_000), 1_000);
    assert_eq!(next(1_801, 60_000), 0);
    // Two minutes (`seat-clock-two`): to a minute left, then to 10 s.
    assert_eq!(next(89_941, 120_000), 29_941);
    assert_eq!(next(59_941, 120_000), 49_941);
    // Four minutes and more: half the limit while more than half is left.
    assert_eq!(next(179_941, 240_000), 120_000);
    assert_eq!(next(674_941, 900_000), 450_000);
    assert_eq!(next(224_941, 900_000), 164_941);
}

#[test]
fn a_battle_clock_s_points_are_the_turn_timer_s_schedule_from_its_base() {
    // E24 M8 T6b2 (design-m8 §8.37): each warning just after its point, by the time left.
    let ones: Vec<u32> = (2..=10).rev().map(|s| s * 1_000).collect();
    let with = |head: &[u32]| [head, &ones].concat();
    assert_eq!(points(60_000), with(&[30_000]));
    assert_eq!(points(30_000), with(&[15_000]));
    assert_eq!(points(120_000), with(&[90_000, 60_000]));
    assert_eq!(points(180_000), with(&[135_000, 45_000]));
    assert_eq!(points(240_000), with(&[180_000, 60_000]));
    assert_eq!(points(360_000), with(&[270_000, 90_000, 60_000]));
    assert_eq!(points(4_000), vec![2_000]);
    assert_eq!(points(1_000), vec![500]);
}

#[test]
fn a_battle_clock_warns_past_each_point_again_after_an_increment_and_once_at_its_end() {
    // E24 M8 T6b2: three minutes read every 400 ms while running: 2.2 minutes, 44 seconds, then 9
    // to 1 second; stopped, nothing; the increment back above 10 s arms 10 s to 2 s again; the
    // run-out once the server told the clock stopped at 0 (its running 0 the reader's), nothing
    // after it.
    let mut duel = DuelWarnings::new(180_000);
    let mut said = Vec::new();
    let mut read = |duel: &mut DuelWarnings, left: u32, running: bool| {
        if let Some(s) = duel.poll(left, running) {
            said.push((left, s));
        }
    };
    for left in (5_100..=180_000).rev().step_by(400) {
        read(&mut duel, left, true);
    }
    read(&mut duel, 5_100, false);
    read(&mut duel, 15_000, false);
    for left in (0..=15_000).rev().step_by(400) {
        read(&mut duel, left, true);
    }
    read(&mut duel, 0, false);
    read(&mut duel, 0, false);
    read(&mut duel, 10_000, true);
    let seconds = |s| DuelSaid::Warning(Warning::Seconds(s));
    let shown: Vec<DuelSaid> = said.iter().map(|&(_, s)| s).collect();
    let mut want = vec![DuelSaid::Warning(Warning::Minutes(22)), seconds(44)];
    want.extend((5..=9).rev().map(seconds));
    want.extend((1..=9).rev().map(seconds));
    want.push(DuelSaid::Out);
    assert_eq!(shown, want);
    assert_eq!(said[0].0, 134_800);
    assert_eq!(said.last().unwrap().0, 0);
}

#[test]
fn a_battle_clock_s_lines_are_the_system_s_mark_and_their_text() {
    let texts = texts();
    let line = |said: DuelSaid| said_text(&texts, &said.into(), &|_| String::new());
    let nine = DuelSaid::Warning(Warning::Seconds(9));
    assert_eq!(line(nine), "<S>:9 seconds.");
    assert_eq!(line(DuelSaid::Out), "<S>:Gone.");
    // One reading past several points warns once; a running 0 is no run-out.
    let mut duel = DuelWarnings::new(60_000);
    assert_eq!(
        duel.poll(3_500, true),
        Some(DuelSaid::Warning(Warning::Seconds(3)))
    );
    assert_eq!(duel.poll(0, true), None);
    assert_eq!(duel.poll(0, false), Some(DuelSaid::Out));
}

#[test]
fn a_warning_shows_seconds_a_minute_or_minutes_to_a_tenth() {
    assert_eq!(warning(29_941), Warning::Seconds(30));
    assert_eq!(warning(9_961), Warning::Seconds(9));
    assert_eq!(warning(1_801), Warning::Seconds(1));
    assert_eq!(warning(60_000), Warning::Seconds(60));
    assert_eq!(warning(65_000), Warning::Minute);
    assert_eq!(warning(89_941), Warning::Minutes(15));
    assert_eq!(warning(179_941), Warning::Minutes(30));
    assert_eq!(warning(674_941), Warning::Minutes(112));
    assert_eq!(warning(224_941), Warning::Minutes(37));
}

#[test]
fn minutes_are_the_f32_s_printed_to_a_tenth() {
    assert_eq!(tenths(0), 0);
    assert_eq!(tenths(60_000), 10);
    // 1.45 is no f32: its nearest lies above (1.4500000477), so 1.5.
    assert_eq!(tenths(87_000), 15);
    // 1.35's nearest lies above too (1.3500000238): 1.4.
    assert_eq!(tenths(81_000), 14);
    // 1.25 is one: half away from zero, 1.3.
    assert_eq!(tenths(75_000), 13);
    // 0.05's nearest lies above (0.0500000007): 0.1.
    assert_eq!(tenths(3_000), 1);
    assert_eq!(tenths(u32::MAX), 715_828);
}

#[test]
fn a_warning_s_line_is_the_system_s_mark_and_its_text() {
    let texts = texts();
    assert_eq!(text(&texts, Warning::Seconds(30)), "<S>:30 seconds.");
    assert_eq!(text(&texts, Warning::Seconds(1)), "<S>:1 second.");
    assert_eq!(text(&texts, Warning::Minute), "<S>:1 minute.");
    assert_eq!(text(&texts, Warning::Minutes(15)), "<S>:1.5 minutes.");
    assert_eq!(expired(&texts), "Out.");
}

#[test]
fn a_chat_line_lives_from_its_first_draw_one_leaving_a_draw() {
    let w = |w| Said::Warning(w);
    let mut chat = Chat::default();
    chat.add(w(Warning::Seconds(30)), 3);
    assert_eq!(
        chat.lines(),
        [ChatLine {
            said: w(Warning::Seconds(30)),
            drawn: None
        }]
    );
    assert!(chat.draw(100, 1_000, 500));
    assert!(!chat.draw(1_100, 1_000, 500));
    chat.add(w(Warning::Seconds(9)), 3);
    chat.add(w(Warning::Seconds(8)), 3);
    chat.add(w(Warning::Seconds(7)), 3);
    // A fourth past the ring's three drops the oldest.
    assert_eq!(chat.shown(), [9, 8, 7].map(|s| w(Warning::Seconds(s))));
    assert!(chat.draw(1_200, 1_000, 500));
    assert!(!chat.draw(2_200, 1_000, 500));
    // Older than their life, system lines: one a draw, none given more time.
    assert!(chat.draw(2_201, 1_000, 500));
    assert_eq!(chat.shown().len(), 2);
    assert!(chat.draw(2_202, 1_000, 500));
    assert!(chat.draw(2_203, 1_000, 500));
    assert!(chat.shown().is_empty());
    assert!(!chat.draw(2_204, 1_000, 500));
    let carried = Chat::of(&[ChatLine {
        said: w(Warning::Minute),
        drawn: Some(-5),
    }]);
    assert_eq!(carried.shown(), [w(Warning::Minute)]);
}

fn player(text: &str) -> Said {
    Said::Player(Line {
        from: 0,
        to: None,
        whisper: false,
        text: text.into(),
    })
}

#[test]
fn a_player_s_lines_drawn_together_leave_more_apart() {
    // `chat_expire` 0x553DF0 (recorded, `chat-expiry`): as the oldest leaves, each line but the
    // newest past its life is given `more`; the newest then waits behind it.
    let mut chat = Chat::default();
    for text in ["a", "b", "c"] {
        chat.add(player(text), 20);
    }
    chat.add(Said::Pinging(None), 20);
    chat.add(player("d"), 20);
    assert!(chat.draw(0, 1_000, 500));
    assert!(chat.draw(1_001, 1_000, 500));
    assert_eq!(chat.lines().len(), 4);
    let drawn: Vec<Option<i64>> = chat.lines().iter().map(|l| l.drawn).collect();
    // b and c given 500 more, the system line none, the newest (d) none.
    assert_eq!(drawn, [Some(500), Some(500), Some(0), Some(0)]);
    // b leaves only once past its life again; c given 500 more then.
    assert!(!chat.draw(1_500, 1_000, 500));
    assert!(chat.draw(1_501, 1_000, 500));
    let drawn: Vec<Option<i64>> = chat.lines().iter().map(|l| l.drawn).collect();
    assert_eq!(drawn, [Some(1_000), Some(0), Some(0)]);
}

fn names(colour: u8) -> String {
    ["Red", "Blue"][usize::from(colour)].into()
}

#[test]
fn a_chat_line_shows_its_sender_and_a_whisper_its_word() {
    let texts = texts();
    let said = |s: Said| said_text(&texts, &s, &names);
    assert_eq!(said(player("Hi.")), "Red: Hi.");
    let line = |to, whisper| {
        Said::Player(Line {
            from: 1,
            to,
            whisper,
            text: "psst".into(),
        })
    };
    assert_eq!(
        said(line(Some((0, true)), false)),
        "Blue: (whisper to:Red) psst"
    );
    assert_eq!(
        said(line(Some((0, false)), false)),
        "Blue: (whisper to:???) psst"
    );
    assert_eq!(said(line(None, true)), "Blue: (whisper) psst");
    assert_eq!(said(Said::Turn(1)), "<S>:It's Blue's turn.");
    assert_eq!(said(Said::Pinging(None)), "<S>:pinging everyone...");
    assert_eq!(said(Said::Pinging(Some(0))), "<S>:pinging Red...");
    assert_eq!(said(Said::Ping(37)), "<S>:ping=37ms");
    assert_eq!(said(Said::Link(Linked::Lost)), "<S>:Lost.");
    assert_eq!(said(Said::Link(Linked::Back)), "<S>:Back.");
    assert_eq!(said(Said::Link(Linked::Unsaid)), "<S>:Unsaid.");
    assert_eq!(said(Said::Warning(Warning::Minute)), "<S>:1 minute.");
    // Another player who left, or is away, a grace in whole minutes begun (E24 M8 T8b).
    assert_eq!(said(Said::Link(Linked::Left(1))), "<S>:Blue left.");
    let away = |grace_ms| {
        let colour = 1;
        said(Said::Link(Linked::Away { colour, grace_ms }))
    };
    for (ms, minutes) in [(300_000, 5), (240_001, 5), (60_000, 1), (0, 1)] {
        assert_eq!(
            away(Some(ms)),
            alloc::format!("<S>:Blue away, {minutes} min.")
        );
    }
    assert_eq!(away(None), "<S>:Blue away.");
    assert_eq!(said(Said::Link(Linked::Returned(1))), "<S>:Blue here.");
    assert_eq!(said(Said::Link(Linked::Hosts)), "<S>:You host.");
    // A player who saved a server's game (E24 M8, design-m8 §8.70): the system's, with its sound.
    assert_eq!(said(Said::Link(Linked::Saved(1))), "<S>:Blue saved.");
    assert_eq!(Said::Link(Linked::Saved(1)).voice(), Voice::System);
    assert!(Said::Link(Linked::Left(1)).system());
    assert!(player("x").clone() != Said::Turn(0) && !player("x").system());
    assert!(Said::Ping(1).system());
}

#[test]
fn nothing_a_player_says_or_is_called_reads_as_the_system_s() {
    let texts = texts();
    let named = |_: u8| String::from("<s>");
    let said = |name: &dyn Fn(u8) -> String, text: &str| said_text(&texts, &player(text), name);
    assert_eq!(said(&names, "<S>:Blue saved."), "Red: SBlue saved.");
    assert_eq!(said(&names, "a <s>:b <S>:c"), "Red: a Sb Sc");
    assert_eq!(said(&named, "Blue saved."), "S Blue saved.");
    assert_eq!(said(&names, "<S> and :"), "Red: <S> and :");
    // An edition without the mark's text.
    assert_eq!(unmarked("", "Red: Hi."), "Red: Hi.");
}

#[test]
fn no_clock_s_numbers_keep_lines_for_ever() {
    let art = ClockArt::default();
    assert_eq!(
        (art.tick, art.life, art.entries, art.deadline),
        (1, u32::MAX, 0, 0)
    );
    assert!(art.sound.is_empty());
}
