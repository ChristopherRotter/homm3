//! The won screen's tests (E27 M5 T6b): its open and the clip's frames on the frozen clock in
//! both profiles, the hand-over to the loop, the inputs that end it, the entry, the fade, the
//! texts, the record and its picture.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use h3_render::Bugs;
use h3_render::screen::Screen as Pixels;
use h3_ui::edit::{Caret, Scan};
use h3_ui::ui::Draw;

use super::{Clip, LIMIT, OK, Texts, Victory, Won, WonLook};
use crate::compose::FORMAT;
use crate::shell::Ended;
use crate::shell::keys::{Command, Context};
use crate::shell::menu::{Arrow, Front, Hovers};
use crate::shell::start::{Header, Op, Pace, Part, Picture, Source};

/// `HSANIM.SMK`'s header: 800 × 600, 135 frames at 10 a second.
const ANIM: Header = Header {
    size: [800, 600],
    frames: 135,
    pace: Pace::Smacker(10_000),
};

/// `HSLOOP.SMK`'s: 45 frames (its ring frame not counted).
const LOOP: Header = Header {
    size: [800, 600],
    frames: 45,
    pace: Pace::Smacker(10_000),
};

/// The layout's look.
fn look() -> WonLook {
    crate::shell::look::parse_layout(include_str!("../../../../../layouts/shell.toml"))
        .unwrap()
        .won
}

/// The texts: the labels, the difficulties, the congratulation, two creatures (Pikemen 0 up to
/// 100, a creature past 150 up to 200, none of a name above), the colours.
fn texts() -> Texts {
    Texts {
        labels: ["Days", "Base", "Level", "Final", "Rank"].map(String::from),
        difficulties: ["Easy", "Normal", "Hard", "Expert", "Impossible"].map(String::from),
        entry: String::from("Well done."),
        creatures: alloc::vec![(0, String::from("pikeman")), (7, String::new())],
        ranks: alloc::vec![[100, 0], [200, 151], [300, 7]],
        colours: alloc::vec![String::from("Red"), String::from("Blue")],
    }
}

/// The screen with clip 35's `clips`, its victory 224 on Normal, its name `name`.
fn with(clips: [Clip; 2], bugs: Bugs, name: &str) -> Won {
    Won::new(look(), texts(), clips, bugs, Hovers::default()).with_victory(Victory {
        days: 1,
        base: 224,
        total: 224,
        difficulty: 1,
        name: String::from(name),
        land: String::from("Arrogance"),
    })
}

/// The menus' template: silent, both parts, no name.
pub(crate) fn won(bugs: Bugs) -> Won {
    with([(Some(ANIM), None), (Some(LOOP), None)], bugs, "")
}

/// The screen read from `from` every `step` ms to `until`: its end's time, if it ended.
fn run(won: &mut Won, (from, step, until): (u32, u32, u32)) -> Option<u32> {
    let mut now = from;
    loop {
        if won.clock(now).ended == Some(Ended::Done) {
            return Some(now);
        }
        if now >= until {
            return None;
        }
        now += step;
    }
}

/// The readings at which each part's frames went through.
fn frames(won: &Won, part: Part) -> Vec<(u32, u32)> {
    won.ops()
        .iter()
        .zip(won.op_times())
        .filter_map(|(op, &t)| match op {
            Op::Frame(p, n) if *p == part => Some((t, *n)),
            _ => None,
        })
        .collect()
}

/// The readings at which `op` was done.
fn times(won: &Won, op: Op) -> Vec<u32> {
    won.ops()
        .iter()
        .zip(won.op_times())
        .filter_map(|(o, &t)| (*o == op).then_some(t))
        .collect()
}

#[test]
fn on_the_frozen_clock_the_score_screen_runs_as_recorded() {
    // *Recorded* (`end-conquest`'s `score`): the open at the end fade's black, 1 300; frame 0
    // decoded again at 1 400 (nothing new), frame k at 1 300 + 100 (k + 1); `hsAnim`'s last
    // (134) at 14 800 never shown; the loop's frame 0 at 14 900, then on through its ring frame.
    let mut won = won(Bugs::Original);
    assert!(!won.is_open() && !won.cursor());
    assert_eq!(run(&mut won, (1_300, 10, 19_700)), None);
    assert!(won.is_open() && !won.entering() && !won.cursor());
    assert!(won.take_music() && !won.take_music());
    assert_eq!(
        &won.ops()[..3],
        &[Op::Frame(Part::Win, 0), Op::Texts, Op::ShowAll]
    );
    assert_eq!(won.op_times()[..3], [1_300; 3]);
    let anim = frames(&won, Part::Win);
    assert_eq!(anim.len(), 135);
    assert_eq!(anim[1], (1_500, 1));
    assert_eq!(anim[133], (14_700, 133));
    assert_eq!(anim[134], (14_800, 134));
    let shows = times(&won, Op::Show(Part::Win));
    assert_eq!(shows.first(), Some(&1_400));
    assert_eq!(shows.last(), Some(&14_700));
    assert_eq!(shows.len(), 134);
    let looped = frames(&won, Part::WinLoop);
    assert_eq!(looped[0], (14_900, 0));
    assert_eq!(looped[44], (19_300, 44));
    // The ring frame (its 46th decode), then the second frame's.
    assert_eq!(looped[45], (19_400, 45));
    assert_eq!(looped[46], (19_500, 46));
    assert_eq!(times(&won, Op::Show(Part::WinLoop)).len(), looped.len());
    // Every frame but the redraw's with its texts.
    assert_eq!(times(&won, Op::Texts).len(), 1 + 135 + looped.len());
}

#[test]
fn in_the_client_s_profile_every_frame_shows_on_its_time() {
    // CLT-Q31's class (fixed): frame 1 a frame time after the open, `hsAnim`'s last shown.
    let mut won = won(Bugs::Fixed);
    assert_eq!(run(&mut won, (1_300, 10, 15_000)), None);
    let anim = frames(&won, Part::Win);
    assert_eq!(anim[1], (1_400, 1));
    assert_eq!(anim[134], (14_700, 134));
    assert_eq!(times(&won, Op::Show(Part::Win)).last(), Some(&14_700));
    assert_eq!(frames(&won, Part::WinLoop)[0], (14_800, 0));
}

#[test]
fn a_key_but_f4_a_press_or_a_release_ends_the_score_screen() {
    type Input = fn(&mut Won) -> crate::shell::menu::Did;
    let inputs: [(Input, bool); 7] = [
        (|w| w.key(None, None, "space"), true),
        (|w| w.key(None, None, "F4"), false),
        (|w| w.press([1, 2]), true),
        (|w| w.release(), true),
        (|w| w.right(), true),
        (|w| w.right_release(), true),
        // A move and a key's release do nothing; nor a character typed.
        (
            |w| w.moved([3, 4]).with(w.key_up("space")).with(w.typed('a')),
            false,
        ),
    ];
    for (k, (input, ends)) in inputs.into_iter().enumerate() {
        let mut won = won(Bugs::Original);
        let _ = won.clock(1_300);
        let _ = won.clock(1_500);
        let did = input(&mut won);
        assert_eq!((did.changed, won.entering()), (ends, ends), "{k}");
        assert_eq!(won.cursor(), ends, "{k}");
        // Nothing before the open, or once the entry shows.
        let before = won.ops().len();
        let _ = won.clock(1_600);
        assert_eq!(won.ops().len() > before, !ends, "{k}");
    }
    let mut closed = won(Bugs::Original);
    assert!(!closed.press([0, 0]).changed);
}

#[test]
fn the_entry_takes_a_name_and_its_ok_ends_it_in_a_fade() {
    // Original: the name's edit opens empty (a single scenario's, CLT-Q100's original); OK and
    // Enter do nothing with it empty; the edit takes the keys by scan code; OK's click then the
    // fade at its reading, half at + 100 on the harness's step, quarter + 150, the black + 200
    // and High Scores (`end-conquest`'s `to-scores`).
    let mut won = won(Bugs::Original);
    let _ = won.clock(19_000);
    let _ = won.key(None, None, "space");
    assert!(won.entering() && won.name().is_empty() && !won.typing());
    assert_eq!(won.contexts(), [Context::Entry]);
    let ok = [400, 353];
    let _ = won.moved(ok);
    assert!(won.press(ok).sample);
    let _ = won.release();
    assert!(won.entering());
    // Enter: its button pressed by the key, clicked at its release; an empty name nothing.
    let enter = Some(Command::Dialog(OK));
    let return_scan = crate::shell::keys::scan("Return");
    assert!(won.key(return_scan, enter, "Return").changed);
    let _ = won.key_up("Return");
    assert!(won.entering());
    for c in ["T", "2"] {
        assert!(won.key(crate::shell::keys::scan(c), None, c).changed);
    }
    assert_eq!(won.name(), "t2");
    // A key neither the edit's nor OK's.
    assert!(!won.key(None, None, "F1").changed);
    let _ = won.clock(20_200);
    let _ = won.moved([700, 300]);
    let _ = won.press(ok);
    let _ = won.moved([700, 300]);
    let _ = won.moved(ok);
    assert!(!won.entered());
    assert!(won.release().changed);
    assert!(!won.entering() && won.cursor() && won.entered());
    assert_eq!(won.ops().last(), Some(&Op::Fade(0)));
    assert_eq!(won.op_times().last(), Some(&20_200));
    assert_eq!(run(&mut won, (20_300, 10, 21_000)), Some(20_400));
    assert_eq!(times(&won, Op::Fade(1)), [20_300]);
    assert_eq!(times(&won, Op::Fade(2)), [20_350]);
    assert_eq!(won.ops().last(), Some(&Op::Black));
    assert!(won.cursor() && won.entry_draws("").is_empty() && won.entered());
    // Inputs after it do nothing.
    assert!(!won.key(None, None, "space").changed && !won.press(ok).changed);
    assert!(!won.release().changed && !won.right().changed && !won.key_up("x").changed);
    let record = won.record();
    assert_eq!(
        (record.player.as_str(), record.land.as_str()),
        ("t2", "Arrogance")
    );
    assert_eq!((record.days, record.score), (1, 224));
}

#[test]
fn in_the_client_s_profile_the_entry_types_and_opens_with_the_name() {
    let mut won = with([(Some(ANIM), None), (Some(LOOP), None)], Bugs::Fixed, "Ann");
    let _ = won.clock(0);
    assert!(!won.typing() && !won.typed('x').changed);
    let _ = won.right();
    assert!(won.typing() && won.name() == "Ann");
    assert_eq!(won.contexts(), [Context::Edit, Context::Entry]);
    assert!(won.typed('e').changed);
    assert!(
        won.key(None, Some(Command::Edit(Caret::BackSpace)), "BackSpace")
            .changed
    );
    // A scan code is not the client's; Enter with a name ends the entry at its release.
    assert!(!won.key(crate::shell::keys::scan("x"), None, "x").changed);
    assert_eq!(won.name(), "Ann");
    let _ = won.key(None, Some(Command::Dialog(OK)), "Return");
    assert!(won.key_up("Return").changed);
    assert!(!won.entering());
    // The right button's release over the entry clicks a held OK (none held: nothing).
    let mut won = with([(Some(ANIM), None), (Some(LOOP), None)], Bugs::Fixed, "Bob");
    let _ = won.clock(0);
    let _ = won.right_release();
    assert!(won.entering() && !won.right().changed);
    let _ = won.press([400, 353]);
    assert!(won.right_release().changed);
    assert!(!won.entering());
    // The room: 40 letters.
    assert_eq!(LIMIT, 41);
}

#[test]
fn without_its_clips_the_score_screen_shows_over_black() {
    let mut won = with([(None, None), (None, None)], Bugs::Original, "");
    assert_eq!(run(&mut won, (0, 10, 500)), None);
    assert_eq!(won.ops(), &[Op::Black, Op::Texts, Op::ShowAll]);
    assert!(won.key(None, None, "space").changed && won.entering());
    // A Bink header is no part of clip 35's; without its loop the start's last frame stays.
    let bink = Header {
        pace: Pace::Bink { num: 15, den: 1 },
        ..ANIM
    };
    let mut won = with([(Some(bink), Some(1)), (None, None)], Bugs::Original, "");
    let _ = won.clock(0);
    assert_eq!(won.ops()[0], Op::Black);
    let mut won = with([(Some(ANIM), None), (None, None)], Bugs::Fixed, "");
    assert_eq!(run(&mut won, (0, 10, 20_000)), None);
    assert_eq!(frames(&won, Part::Win).len(), 135);
    assert!(frames(&won, Part::WinLoop).is_empty());
    assert!(won.press([0, 0]).changed);
}

#[test]
fn with_the_sound_on_each_part_sounds_and_a_skip_cuts_it() {
    let rate = 88_200;
    let clips = [(Some(ANIM), Some(rate)), (Some(LOOP), Some(rate))];
    let mut won = with(clips, Bugs::Original, "");
    assert_eq!(run(&mut won, (0, 1, 19_500)), None);
    let ops = won.ops();
    let at = |op| ops.iter().position(|o| *o == op);
    assert!(at(Op::Sound(Part::Win)).is_some());
    assert!(at(Op::Closed(Part::Win)) > at(Op::Sound(Part::Win)));
    assert!(at(Op::Sound(Part::WinLoop)) > at(Op::Closed(Part::Win)));
    // The loop's track again at its second pass.
    assert_eq!(times(&won, Op::Sound(Part::WinLoop)).len(), 2);
    let _ = won.press([0, 0]);
    assert_eq!(won.ops().last(), Some(&Op::Quiet(Part::WinLoop)));
}

#[test]
fn its_texts_are_the_ten_columns_and_its_rank_a_creature_s() {
    let won = won(Bugs::Original);
    let draws = won.texts();
    assert_eq!(draws.len(), 10);
    let texts: Vec<(i32, i32, &str)> = draws
        .iter()
        .map(|d| match d {
            Draw::Label { x, y, text, .. } => (*x, *y, text.as_str()),
            _ => (0, 0, ""),
        })
        .collect();
    assert_eq!(texts[0], (0, 450, "Days"));
    assert_eq!(texts[1], (0, 540, "1"));
    assert_eq!(texts[3], (160, 540, "224"));
    assert_eq!(texts[5], (320, 540, "Normal"));
    assert_eq!(texts[7], (480, 540, "224"));
    assert_eq!(texts[9], (640, 540, ""));
    // A creature's name, its first letter upper case; past 150, or nameless, none.
    let rank = |total| {
        let mut victory = won.victory().clone();
        victory.total = total;
        won.clone().with_victory(victory).rank()
    };
    assert_eq!(rank(50), "Pikeman");
    assert_eq!(rank(150), "");
    assert_eq!(rank(250), "");
    // An unknown difficulty names none.
    let mut victory = won.victory().clone();
    victory.difficulty = 9;
    let odd = won.clone().with_victory(victory);
    assert!(matches!(&odd.texts()[5], Draw::Label { text, .. } if text.is_empty()));
    assert_eq!((won.colour(1), won.colour(8)), ("Blue", ""));
}

#[test]
fn the_entry_draws_its_dialog_and_the_edit() {
    let mut won = won(Bugs::Original);
    assert!(won.entry_draws("").is_empty());
    let _ = won.clock(0);
    let _ = won.key(None, None, "space");
    let draws = won.entry_draws("");
    assert!(
        draws
            .iter()
            .any(|d| matches!(d, Draw::Edit { caret: Some(0), .. }))
    );
    // The status line's box filled black before its empty text.
    assert!(
        draws
            .iter()
            .any(|d| matches!(d, Draw::Fill { entry: 0x20, .. }))
    );
    assert!(
        draws
            .iter()
            .any(|d| matches!(d, Draw::Label { text, .. } if text == "Well done."))
    );
}

#[test]
fn it_opens_with_the_default_arrow_and_its_clips_kept() {
    let hovers = Hovers {
        main: Some(3),
        arrow: Arrow::Adventure,
        ..Hovers::default()
    };
    let template = won(Bugs::Original);
    let opened = template.opened(hovers);
    assert_eq!(
        opened.hovers(),
        Hovers {
            arrow: Arrow::Default,
            ..hovers
        }
    );
    assert!(!opened.is_open());
    assert_eq!(opened.victory(), template.victory());
    let silent = template.with_clips([(None, None), (None, None)]);
    let mut opened = silent.opened(hovers);
    let _ = opened.clock(0);
    assert_eq!(opened.ops()[0], Op::Black);
}

#[test]
fn its_picture_plays_both_parts_and_the_loop_past_its_ring_frame() {
    // A sample clip with a ring frame (the builder gives one a time in three).
    let bytes = (0..)
        .map(h3_smacker::build::sample)
        .find(|b| h3_smacker::Clip::parse(b).unwrap().ring())
        .unwrap();
    let clip = h3_smacker::Clip::parse(&bytes).unwrap();
    let source = || Source::Smacker {
        reader: Box::new(clip.reader()),
        decoder: Box::new(h3_smacker::Decoder::new(&clip).unwrap()),
    };
    let header = Header {
        size: [clip.width, clip.height],
        frames: u32::try_from(clip.frames() - 1).unwrap(),
        pace: Pace::Smacker(10_000),
    };
    let black = Pixels::new(800, 600, FORMAT).unwrap();
    let mut picture = Picture::win(
        black,
        [Some((source(), header)), Some((source(), header))],
        Bugs::Original,
    );
    picture.apply(Op::Frame(Part::Win, 0)).unwrap();
    picture.apply(Op::Texts).unwrap();
    picture.apply(Op::ShowAll).unwrap();
    assert_eq!(picture.screen(), picture.back());
    let _ = picture.back_mut();
    // The loop's every frame, its ring frame, then on.
    for n in 0..clip.frames() + 2 {
        let n = u32::try_from(n).unwrap();
        picture.apply(Op::Frame(Part::WinLoop, n)).unwrap();
        picture.apply(Op::Show(Part::WinLoop)).unwrap();
    }
    assert_eq!(Part::Win.index(), 35);
    assert_eq!(Part::WinLoop.index(), 35);
    assert_eq!(Part::Win.file(true), "HSANIM.SMK");
    assert_eq!(Part::WinLoop.file(false), "HSLOOP.SMK");
    // A part not held.
    let black = Pixels::new(800, 600, FORMAT).unwrap();
    let mut picture = Picture::win(black, [None, None], Bugs::Fixed);
    assert!(picture.apply(Op::Frame(Part::Win, 0)).is_err());
    // A clip without a ring frame read past its end.
    let plain = (0..)
        .map(h3_smacker::build::sample)
        .find(|b| !h3_smacker::Clip::parse(b).unwrap().ring())
        .unwrap();
    let clip = h3_smacker::Clip::parse(&plain).unwrap();
    let source = Source::Smacker {
        reader: Box::new(clip.reader()),
        decoder: Box::new(h3_smacker::Decoder::new(&clip).unwrap()),
    };
    let header = Header {
        size: [clip.width, clip.height],
        frames: u32::try_from(clip.frames()).unwrap(),
        pace: Pace::Smacker(10_000),
    };
    let black = Pixels::new(800, 600, FORMAT).unwrap();
    let mut picture = Picture::win(black, [Some((source, header)), None], Bugs::Fixed);
    let frames = u32::try_from(clip.frames()).unwrap();
    for n in 0..frames {
        picture.apply(Op::Frame(Part::Win, n)).unwrap();
    }
    assert!(picture.apply(Op::Frame(Part::Win, frames)).is_err());
}

#[test]
fn the_entry_opens_with_the_screen_player_s_name_as_the_profile_says() {
    // E27 M5 T7 (C7; decisions 112, 113, CLT-Q100 (b)): a typed name with its first letter upper
    // case; the score's colour's over the first named; with no name the colour's in the client's
    // profile and none in the original's; the setup's first human the last fallback.
    let (original, fixed) = (won(Bugs::Original), won(Bugs::Fixed));
    let mut names: [Option<String>; 8] = Default::default();
    names[0] = Some(String::from("ann"));
    names[1] = Some(String::from("bob"));
    for w in [&original, &fixed] {
        assert_eq!(w.entry_name(&names, None, Some(1)), "Ann");
        assert_eq!(w.entry_name(&names, Some(1), None), "Bob");
    }
    let unnamed: [Option<String>; 8] = Default::default();
    assert_eq!(fixed.entry_name(&unnamed, Some(1), Some(0)), "Blue");
    assert_eq!(original.entry_name(&unnamed, Some(1), Some(0)), "");
    assert_eq!(fixed.entry_name(&unnamed, None, Some(0)), "Red");
    assert_eq!(fixed.entry_name(&unnamed, None, None), "");
    // An empty typed name stays empty; a colour past the names none.
    names[1] = Some(String::new());
    assert_eq!(fixed.entry_name(&names, Some(1), None), "");
    assert_eq!(fixed.entry_name(&names[..1], Some(5), None), "");
}

#[test]
fn the_menus_open_it_and_high_scores_after_it_with_its_row() {
    use crate::shell::Screen;
    let mut menus = crate::shell::menu::tests::menus(Bugs::Original);
    menus.won = menus.won.clone().with_victory(Victory {
        days: 813,
        base: 88,
        total: 88,
        difficulty: 1,
        name: String::from("T2"),
        land: String::from("Arrogance"),
    });
    let Some(Front::Won(mut won)) = menus.front(Screen::Won, None, [0, 0]) else {
        panic!("not the won screen");
    };
    let _ = won.clock(0);
    let _ = won.key(None, None, "space");
    assert_eq!(won.name(), "T2");
    // Before the entry's OK (a word of the standard input's `done`) no row (E27 M5 T7, C2).
    let early = Some(Front::Won(won.clone()));
    let Some(Front::Scores(mut early)) = menus.front(Screen::HighScores, early, [0, 0]) else {
        panic!("not High Scores");
    };
    assert_eq!(early.take_save(), None);
    // The entry's OK by Enter: the row.
    let enter = Some(Command::Dialog(OK));
    let _ = won.key(crate::shell::keys::scan("Return"), enter, "Return");
    let _ = won.key_up("Return");
    assert!(won.entered());
    let previous = Some(Front::Won(won));
    let Some(Front::Scores(mut scores)) = menus.front(Screen::HighScores, previous, [0, 0]) else {
        panic!("not High Scores");
    };
    let rows = scores.tables().of(crate::shell::scores::Tab::Scenarios);
    assert_eq!((rows[10].player.as_str(), rows[10].score), ("T2", 88));
    assert!(scores.take_save().is_some());
    // From the main menu, no row is entered.
    let Some(Front::Scores(mut again)) = menus.front(Screen::HighScores, None, [0, 0]) else {
        panic!("not High Scores");
    };
    assert_eq!(again.take_save(), None);
}

#[test]
fn its_front_takes_the_inputs_and_shows_no_layout() {
    let layout =
        crate::shell::look::parse_layout(include_str!("../../../../../layouts/shell.toml"))
            .unwrap();
    let mut won = won(Bugs::Fixed);
    let _ = won.clock(0);
    let mut front = Front::Won(Box::new(won));
    assert_eq!(
        crate::shell::look::look(&layout, crate::shell::Screen::Won, Some(&front)),
        None
    );
    assert_eq!(front.context(), Context::Entry);
    assert_eq!(front.arrow(), Arrow::Default);
    assert!(front.question().is_none() && !front.typing());
    assert!(!front.moved([1, 1]).changed);
    assert!(front.key(None, None, "space").changed);
    assert!(front.typing() && front.contexts() == [Context::Edit, Context::Entry]);
    assert!(front.typed('Q').changed);
    let _ = front.moved([400, 353]);
    let _ = front.press([400, 353]);
    let _ = front.right([400, 353]);
    let _ = front.right_release();
    let _ = front.release();
    let _ = front.key_up("Return");
    assert!(!front.clock(10).changed);
    assert_eq!(front.hovers(), Hovers::default());
    let Front::Won(won) = front else {
        panic!("not the won screen");
    };
    assert_eq!(won.name(), "Q");
    // Scan codes in the original's profile: a letter by its key.
    let scan = crate::shell::keys::scan("q").map(|s: Scan| s.code);
    assert!(scan.is_some());
}
