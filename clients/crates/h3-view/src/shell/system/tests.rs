//! The system options' tests (E27 M5 T2b1), on an invented pack (the original's text never
//! enters git, ADR-0009): the items as `opt-rows` and `opt-bars` show them, the clicks, the
//! no-sound box, the keys, the settings file.

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use h3_render::Bugs;
use h3_ui::text::Catalogue;
use h3_ui::text::pack::Pack;
use h3_ui::ui::Item;

use super::{
    BACKGROUND, BOXES, Did, EFFECTS, ENEMY_SPEEDS, HERO_SPEEDS, HIGH, LOAD, LOW, MAIN_MENU, MUSIC,
    NO_SOUND, Open, QUESTION, QUIT, RESTART, RESTART_QUESTION, RETURN, SAVE, SCROLL_SPEEDS,
    Settings, SystemLayout, TEXTS, Texts, help_key,
};
use crate::options;
use crate::shell::look::parse_layout;

const LAYOUT: &str = include_str!("../../../../../layouts/shell.toml");

const PACK: &str = r#"{
    "shell": { "system": { "title": "Options", "spell-book": "Pages", "no-sound": "Mute",
        "question": "Sure?", "restart-question": "Again?",
        "help": { "return": "Back", "music-0": "Silence", "low": "Slow" } } }
}"#;

fn catalogue() -> Catalogue {
    Catalogue {
        packs: vec![Pack::from_json("en", PACK).unwrap()],
    }
}

fn layout() -> SystemLayout {
    parse_layout(LAYOUT).unwrap().system_options
}

/// The dialog open with `settings` in `bugs`' profile, the audio device opened or not.
fn open(settings: Settings, audio: bool, bugs: Bugs) -> Open {
    Open::new(
        &layout(),
        &Texts::new(&catalogue()),
        settings,
        (5, audio, bugs),
    )
}

/// Item `id`'s middle on the screen.
fn centre(open: &Open, id: u16) -> [i32; 2] {
    let item = open.window.dialog.item(id).unwrap();
    let ([x, y], [w, h]) = item.area().unwrap();
    let [px, py] = open.window.dialog.place;
    [px + x + w / 2, py + y + h / 2]
}

/// A press and a release at item `id`'s middle.
fn click(open: &mut Open, id: u16) -> (Did, Did) {
    let point = centre(open, id);
    let pressed = open.press(point);
    (pressed, open.release())
}

const CHANGED: Did = Did {
    changed: true,
    button_sound: false,
    box_sound: false,
    no_sound: false,
    asked: None,
    closed: None,
};

#[test]
fn the_layout_holds_the_executables_items() {
    // Design §4.1: at (159, 56) with its shadow, the picture, the six buttons, the 20 bars, the
    // speeds, scroll speeds and qualities, the six boxes and the 13 texts, in the build's order;
    // the recipes' points (`clients/capture/shell/options.toml`) at their items' middles.
    let layout = layout();
    let dialog = &layout.dialog;
    assert_eq!(layout.sound, "button.wav");
    assert_eq!((dialog.place, dialog.shadow), ([159, 56], Some([481, 487])));
    let ids: Vec<u16> = dialog.items.iter().map(Item::id).collect();
    let mut expected = vec![BACKGROUND, LOAD, SAVE, RESTART, MAIN_MENU, QUIT, RETURN];
    expected.extend(MUSIC..EFFECTS + 10);
    expected.extend(HERO_SPEEDS..=SCROLL_SPEEDS + 2);
    expected.extend([HIGH, LOW]);
    expected.extend(BOXES);
    expected.extend(TEXTS..TEXTS + 13);
    assert_eq!(ids, expected);
    let o = open(Settings::FIRST_RUN, false, Bugs::Original);
    let points = [
        (LOAD, [455, 378]),
        (RETURN, [566, 495]),
        (MUSIC + 3, [254, 433]),
        (EFFECTS + 9, [368, 499]),
        (HERO_SPEEDS, [210, 149]),
        (ENEMY_SPEEDS + 3, [354, 216]),
        (SCROLL_SPEEDS + 2, [346, 282]),
        (HIGH, [234, 348]),
        (LOW, [330, 348]),
        (BOXES[0], [421, 123]),
        (BOXES[5], [421, 283]),
    ];
    for (id, point) in points {
        assert_eq!(o.window.dialog.item_at(point).map(Item::id), Some(id));
    }
}

#[test]
fn the_fill_shows_the_settings() {
    // A first run's (`opt-rows`' dialog): each row's chosen button disabled (Walk Speed 2,
    // Computer Walk Speed 3, Window Scroll Speed 1, High), every box on but Quick Combat, each
    // column's bar 5 alone shown with frame 5; the background in the player's colours; the texts
    // from the catalogue (a key the pack lacks shows its name).
    let o = open(Settings::FIRST_RUN, false, Bugs::Original);
    let shown = &o.window.shown;
    assert_eq!(shown.players.get(&BACKGROUND), Some(&5));
    assert_eq!(shown.texts.get(&TEXTS).map(String::as_str), Some("Options"));
    assert_eq!(
        shown.texts.get(&(TEXTS + 12)).map(String::as_str),
        Some("Pages")
    );
    assert_eq!(shown.texts.len(), 13);
    let disabled: Vec<u16> = (HERO_SPEEDS..=HIGH)
        .filter(|&id| shown.state(id).disabled)
        .collect();
    assert_eq!(disabled, [225, 229, 233, HIGH]);
    let frame = |id: u16| shown.frames.get(&id).copied();
    let boxes: Vec<Option<u32>> = BOXES.into_iter().map(frame).collect();
    assert_eq!(
        boxes,
        [Some(1), Some(1), Some(0), Some(1), Some(1), Some(1)]
    );
    for column in [MUSIC, EFFECTS] {
        for k in 0..10 {
            assert_eq!(shown.state(column + k).hidden, k != 5, "{column} + {k}");
        }
        assert_eq!(frame(column + 5), Some(5));
    }
    // The draws: the shadow, then the shown items (18 bars hidden).
    let draws = o.window.dialog.draws(shown, "PLAYERS.PAL");
    assert_eq!(draws.len(), 4 + o.window.dialog.items.len() - 18);
    assert!(!o.changed);
}

#[test]
fn the_rows_buttons_choose_their_setting() {
    // §4.2 (`opt-rows`): each row's button sets its setting, the row's chosen one disabled after
    // (its frame 2); each click marks the dialog changed. The chosen one takes no press.
    let mut o = open(Settings::FIRST_RUN, false, Bugs::Original);
    let pressed = o.press(centre(&o, HERO_SPEEDS));
    assert_eq!(
        pressed,
        Did {
            button_sound: true,
            ..CHANGED
        }
    );
    assert_eq!(o.release(), CHANGED);
    assert!(o.changed);
    let s = |o: &Open| {
        let s = o.settings;
        (
            s.walk_speed,
            s.computer_walk_speed,
            s.scroll_speed,
            s.bink_video,
        )
    };
    assert_eq!(s(&o), (1, 3, 1, true));
    for (id, expected) in [
        (HERO_SPEEDS + 3, (4, 3, 1, true)),
        (ENEMY_SPEEDS, (4, 2, 1, true)),
        (ENEMY_SPEEDS + 3, (4, 5, 1, true)),
        (SCROLL_SPEEDS, (4, 5, 0, true)),
        (SCROLL_SPEEDS + 2, (4, 5, 2, true)),
        (LOW, (4, 5, 2, false)),
    ] {
        assert_eq!(click(&mut o, id).1, CHANGED, "{id}");
        assert_eq!(s(&o), expected, "{id}");
        assert!(o.window.shown.state(id).disabled);
    }
    assert!(!o.window.shown.state(HIGH).disabled);
    // The chosen Low: no press, no click.
    assert_eq!(click(&mut o, LOW), (Did::default(), Did::default()));
    assert_eq!(click(&mut o, HIGH).1, CHANGED);
    assert!(o.settings.bink_video);
}

#[test]
fn the_boxes_toggle_and_sound_as_pressed() {
    // §4.2: a box's press holds it with the procedure's sample, its release toggles it.
    let mut o = open(Settings::FIRST_RUN, false, Bugs::Fixed);
    let (pressed, released) = click(&mut o, BOXES[2]);
    assert_eq!(
        pressed,
        Did {
            box_sound: true,
            ..Did::default()
        }
    );
    assert_eq!(released, CHANGED);
    assert!(o.settings.quick_combat);
    assert_eq!(o.window.shown.frames.get(&BOXES[2]), Some(&1));
    for id in BOXES {
        click(&mut o, id);
    }
    let s = o.settings;
    let boxes = [
        s.show_route,
        s.move_reminder,
        s.quick_combat,
        s.subtitles,
        s.town_outlines,
        s.spell_book,
    ];
    assert_eq!(boxes, [false; 6]);
    // A bar's press sounds nothing.
    let pressed = o.press(centre(&o, MUSIC + 2));
    assert_eq!(pressed, Did::default());
    assert_eq!(o.release(), CHANGED);
    assert_eq!(o.settings.music, 2);
}

#[test]
fn a_box_acts_on_its_release_anywhere_in_the_original_s_profile() {
    // CLT-Q102: in the original's profile a box's or a bar's release anywhere clicks it; in the
    // client's over it alone.
    for (bugs, clicks) in [(Bugs::Original, true), (Bugs::Fixed, false)] {
        let mut o = open(Settings::FIRST_RUN, true, bugs);
        o.press(centre(&o, BOXES[0]));
        assert_eq!(o.moved([700, 300]), Did::default());
        let released = o.release();
        assert_eq!(released.changed, clicks);
        assert_eq!(o.settings.show_route, !clicks);
        o.press(centre(&o, EFFECTS + 3));
        o.moved([700, 300]);
        o.release();
        assert_eq!(o.settings.effects, if clicks { 3 } else { 5 });
    }
}

#[test]
fn the_bars_set_their_volumes_but_at_volume_0_without_the_audio_device() {
    // §4.2 (`opt-bars`): a bar sets its column's volume. At the column's volume 0 without the
    // audio device the original's profile opens GENRLTXT 151 and changes nothing; with the
    // device, or in the client's profile (CLT-Q44 (c)), it sets the volume.
    let mut o = open(Settings::FIRST_RUN, false, Bugs::Original);
    assert_eq!(NO_SOUND, "shell.system.no-sound");
    assert_eq!(Texts::new(&catalogue()).no_sound, "Mute");
    for (id, music, effects) in [(MUSIC + 1, 1, 5), (MUSIC, 0, 5), (EFFECTS, 0, 0)] {
        assert_eq!(click(&mut o, id).1, CHANGED);
        assert_eq!((o.settings.music, o.settings.effects), (music, effects));
    }
    let refused = Did {
        no_sound: true,
        ..Did::default()
    };
    for id in [MUSIC + 3, EFFECTS + 3] {
        assert_eq!(click(&mut o, id).1, refused);
    }
    assert_eq!((o.settings.music, o.settings.effects), (0, 0));
    assert_eq!(o.window.shown.frames.get(&MUSIC), Some(&0));
    for (audio, bugs) in [(true, Bugs::Original), (false, Bugs::Fixed)] {
        let mut o = open(o.settings, audio, bugs);
        assert_eq!(click(&mut o, MUSIC + 3).1, CHANGED);
        assert_eq!(click(&mut o, EFFECTS + 4).1, CHANGED);
        assert_eq!((o.settings.music, o.settings.effects), (3, 4));
    }
}

#[test]
fn return_and_save_close_and_the_others_ask() {
    // §4.2: Return and Save close the dialog with their ids; Load, Main Menu, Quit and Restart
    // ask their questions first (the host's), the dialog open and unchanged.
    for id in [RETURN, SAVE] {
        let mut o = open(Settings::FIRST_RUN, false, Bugs::Original);
        assert_eq!(
            click(&mut o, id).1,
            Did {
                changed: true,
                closed: Some(id),
                ..Did::default()
            }
        );
        assert!(!o.changed);
    }
    let mut o = open(Settings::FIRST_RUN, false, Bugs::Original);
    for id in [LOAD, MAIN_MENU, QUIT, RESTART] {
        assert_eq!(
            click(&mut o, id).1,
            Did {
                changed: true,
                asked: Some(id),
                ..Did::default()
            }
        );
    }
    assert_eq!(o.settings, Settings::FIRST_RUN);
    // E27 M5 T3a: the questions they ask (GENRLTXT 579 for the first three, 68 for Restart);
    // none for another item.
    let texts = Texts::new(&catalogue());
    assert_eq!(
        (QUESTION, RESTART_QUESTION),
        ("shell.system.question", "shell.system.restart-question")
    );
    for (id, question) in [
        (LOAD, "Sure?"),
        (MAIN_MENU, "Sure?"),
        (QUIT, "Sure?"),
        (RESTART, "Again?"),
    ] {
        assert_eq!(texts.question(id), Some(question));
    }
    assert_eq!(texts.question(RETURN), None);
    // A click on the picture or a text: nothing (neither takes the mouse; nor does the switch).
    assert_eq!(click(&mut o, TEXTS), (Did::default(), Did::default()));
    assert_eq!(o.click(BACKGROUND), Did::default());
    assert!(!o.changed);
}

#[test]
fn a_network_game_s_load_and_restart_are_disabled() {
    // E24 M8 T8b, design-m8 §8.49 (0x5B1790): neither a click nor a hotkey; the others ask.
    let mut o = open(Settings::FIRST_RUN, false, Bugs::Original).online(true);
    for id in [LOAD, RESTART] {
        assert!(o.window.shown.state(id).disabled);
        assert_eq!(click(&mut o, id), (Did::default(), Did::default()));
    }
    assert_eq!(o.key(LOAD, "L"), Did::default());
    for id in [MAIN_MENU, QUIT] {
        assert_eq!(click(&mut o, id).1.asked, Some(id));
    }
    // A row's click fills the items again: both stay disabled; a game on this machine alone
    // has them.
    click(&mut o, HIGH);
    assert!(o.window.shown.state(LOAD).disabled);
    let o = o.online(false);
    assert!(!o.window.shown.state(LOAD).disabled);
}

#[test]
fn a_hotkey_presses_its_button_and_its_release_clicks_it() {
    // Return's Escape (`opt-rows`' `escaped`): the key down presses it with its sample, the key
    // up closes the dialog; a key up of another key nothing.
    let mut o = open(Settings::FIRST_RUN, false, Bugs::Original);
    let pressed = o.key(RETURN, "Escape");
    assert_eq!(
        pressed,
        Did {
            button_sound: true,
            ..CHANGED
        }
    );
    assert!(o.window.shown.state(RETURN).pressed);
    assert_eq!(o.key_up("Return"), Did::default());
    assert_eq!(o.key_up("Escape").closed, Some(RETURN));
    // Load's L asks; a disabled button takes no key.
    assert!(o.key(LOAD, "L").changed);
    assert_eq!(o.key_up("L").asked, Some(LOAD));
    assert_eq!(o.key(HIGH, "H"), Did::default());
    // What a key holds is let go without its click (a box over the dialog took the release).
    o.key(SAVE, "S");
    assert_eq!(o.let_go(Some("S")), CHANGED);
    assert_eq!(o.key_up("S"), Did::default());
}

#[test]
fn the_right_button_s_release_ends_a_button_s_hold() {
    // CLT-Q72 (a): the right release clicks the DEF button the mouse holds when over it.
    let mut o = open(Settings::FIRST_RUN, false, Bugs::Original);
    o.press(centre(&o, SCROLL_SPEEDS));
    assert_eq!(o.right_release(), CHANGED);
    assert_eq!(o.settings.scroll_speed, 0);
    // Off it: the button goes up, no click.
    o.press(centre(&o, SCROLL_SPEEDS + 2));
    assert_eq!(o.moved([700, 300]), CHANGED);
    assert_eq!(o.right_release().closed, None);
    assert_eq!(o.settings.scroll_speed, 0);
    assert!(!o.window.shown.state(SCROLL_SPEEDS + 2).pressed);
}

#[test]
fn each_item_s_help_is_its_help_txt_record() {
    // §4.2: 320 to 325 for the six buttons, 326 + (id − 201) for 201 to 242.
    let record = |key: &str| {
        let names = ["main-menu", "load", "save", "restart", "quit", "return"];
        let name = key.strip_prefix("shell.system.help.").unwrap();
        names.iter().position(|&n| n == name).map(|k| 320 + k)
    };
    let buttons = [MAIN_MENU, LOAD, SAVE, RESTART, QUIT, RETURN];
    for (k, id) in buttons.into_iter().enumerate() {
        assert_eq!(record(&help_key(id).unwrap()), Some(320 + k));
    }
    let named = |id| help_key(id).unwrap().replace("shell.system.help.", "");
    assert_eq!(named(MUSIC), "music-0");
    assert_eq!(named(MUSIC + 9), "music-9");
    assert_eq!(named(EFFECTS + 3), "effects-3");
    assert_eq!(named(HERO_SPEEDS), "hero-1");
    assert_eq!(named(ENEMY_SPEEDS + 3), "enemy-5");
    assert_eq!(named(SCROLL_SPEEDS + 2), "scroll-2");
    let items = [235, 236, 237, 238, LOW, HIGH, 241, 242].map(named);
    let names = [
        "route",
        "reminder",
        "quick-combat",
        "subtitles",
        "low",
        "high",
        "outlines",
        "spell-book",
    ];
    assert_eq!(items, names);
    // No item has 346 to 348's (221 to 223); none over the background or the texts.
    for id in [221, 222, 223, BACKGROUND, TEXTS, 0, 243] {
        assert_eq!(help_key(id), None, "{id}");
    }
}

#[test]
fn the_right_press_shows_an_item_s_help_but_over_a_held_button() {
    let texts = Texts::new(&catalogue());
    assert_eq!(texts.help(RETURN), Some("Back"));
    assert_eq!(texts.help(MUSIC), Some("Silence"));
    assert_eq!(texts.help(LOW), Some("Slow"));
    assert_eq!(texts.help(221), None);
    let mut o = open(Settings::FIRST_RUN, false, Bugs::Original);
    // A hidden bar, a row's chosen button (disabled), a box, a button.
    assert_eq!(o.help_at(centre(&o, MUSIC)), Some(MUSIC));
    assert_eq!(
        o.help_at(centre(&o, HERO_SPEEDS + 1)),
        Some(HERO_SPEEDS + 1)
    );
    assert_eq!(o.help_at(centre(&o, BOXES[0])), Some(BOXES[0]));
    assert_eq!(o.help_at(centre(&o, LOAD)), Some(LOAD));
    // The title, a box's name, outside the dialog: none.
    assert_eq!(o.help_at(centre(&o, TEXTS)), None);
    assert_eq!(o.help_at(centre(&o, TEXTS + 7)), None);
    assert_eq!(o.help_at([700, 300]), None);
    // A DEF button held by the mouse: its own loop drops the right press.
    o.press(centre(&o, SAVE));
    assert_eq!(o.help_at(centre(&o, LOAD)), None);
    o.release();
    // A box held: the popup's left release lets it go without its click.
    o.press(centre(&o, BOXES[0]));
    assert_eq!(o.help_at(centre(&o, BOXES[1])), Some(BOXES[1]));
    o.let_go(None);
    assert!(o.release().closed.is_none());
    assert!(o.settings.show_route);
}

#[test]
fn the_settings_file_holds_both_dialogs_tables() {
    // *Provisional* (§4.7): no file, a first run's; the combat options' `[battle]` alone, its
    // volumes and spell book with a first run's rest; `[system]` checked as `settings_check`
    // does.
    assert_eq!(
        Settings::read(None).unwrap(),
        (Settings::FIRST_RUN, Vec::new())
    );
    let battle = "[battle]\nmusic_volume = 2\nsound_volume = 7\nanimate_spellbook = 0\n";
    let (s, notes) = Settings::read(Some(battle)).unwrap();
    assert!(notes.is_empty());
    assert_eq!(
        s,
        Settings {
            music: 2,
            effects: 7,
            spell_book: false,
            ..Settings::FIRST_RUN
        }
    );
    let text = format!(
        "{battle}[system]\nwalk_speed = 9\ncomputer_walk_speed = 5\nwindow_scroll_speed = -1\n\
         show_route = 3\nmove_reminder = 2\nbink_video = 1\nautosave = 1\nfoo = 1\n\
         town_outlines = \"x\"\n"
    );
    let (s, notes) = Settings::read(Some(&text)).unwrap();
    assert_eq!(
        notes,
        [
            "system: no setting `foo`, left out",
            "system.town_outlines: not an integer, taken as missing"
        ]
    );
    assert_eq!(
        s,
        Settings {
            walk_speed: 2,
            computer_walk_speed: 5,
            scroll_speed: 1,
            music: 2,
            effects: 7,
            show_route: true,
            move_reminder: false,
            quick_combat: false,
            subtitles: false,
            town_outlines: false,
            spell_book: false,
            bink_video: true,
            autosave: true,
        }
    );
    // A missing value is the registry's 0: Window Scroll Speed 0 is in its range.
    let (s, _) = Settings::read(Some("[system]\nwalk_speed = 4\n")).unwrap();
    assert_eq!(
        (s.walk_speed, s.computer_walk_speed, s.scroll_speed),
        (4, 3, 0)
    );
    assert!(Settings::read(Some("[system")).is_err());
    assert!(Settings::read(Some("system = 1")).is_err());
    assert!(Settings::read(Some("battle = 1")).is_err());
}

#[test]
fn the_settings_are_written_with_the_combat_options_and_the_other_tables() {
    // The `[battle]` table with the shared values set (the effects' last copy with the effects),
    // then `[system]` (Blackout Computer at speed 5), then the file's other tables as they were;
    // read back the same.
    let set = Settings {
        walk_speed: 4,
        computer_walk_speed: 5,
        music: 1,
        effects: 8,
        spell_book: false,
        autosave: false,
        ..Settings::FIRST_RUN
    };
    let file = "# Mine.\n[battle]\nmusic_volume = 2\nsound_volume = 7\ncombat_speed = 2\n\n\
                [system]\nwalk_speed = 1\n\n[hd]\nsize = 3\n";
    let text = set.write(Some(file));
    assert_eq!(Settings::read(Some(&text)).unwrap(), (set, Vec::new()));
    let (battle, _) = options::Settings::read(Some(&text)).unwrap();
    assert_eq!(
        (
            battle.speed,
            battle.music,
            battle.effects,
            battle.last_effects
        ),
        (2, 1, 8, 8)
    );
    assert!(text.contains("blackout_computer = 1\n"));
    assert!(text.ends_with("\n[hd]\nsize = 3\n"));
    assert!(!text.contains("Mine") && !text.contains("walk_speed = 1"));
    // No file, or one that does not read: a first run's combat options under the set values.
    for file in [None, Some("[battle")] {
        let text = set.write(file);
        let (battle, _) = options::Settings::read(Some(&text)).unwrap();
        assert_eq!(battle.speed, options::Settings::FIRST_RUN.speed);
        assert_eq!(Settings::read(Some(&text)).unwrap().0, set);
        assert!(text.contains("blackout_computer = 1\n"));
    }
    let text = Settings::FIRST_RUN.write(None);
    assert!(text.contains("blackout_computer = 0\n"));
}

#[test]
fn the_combat_options_keep_the_system_options_table() {
    // `options::Settings::write_over`: `[battle]` new, the file's `[system]` (and any other
    // table, `[[x]]` arrays and dotted headers by their first name) kept; none from no file or one
    // that is not TOML.
    let file = "# head\nx = 1\n[battle]\nmusic_volume = 2\n[system]\nwalk_speed = 4\n\
                [\"q\".r]\ns = 1\n[[list]]\nt = 1\n";
    let battle = options::Settings::FIRST_RUN;
    let text = battle.write_over(Some(file));
    assert!(text.starts_with(&battle.write()));
    assert!(text.ends_with("\n[system]\nwalk_speed = 4\n\n[\"q\".r]\ns = 1\n\n[[list]]\nt = 1\n"));
    assert_eq!(Settings::read(Some(&text)).unwrap().0.walk_speed, 4);
    assert_eq!(battle.write_over(None), battle.write());
    assert_eq!(battle.write_over(Some("[system")), battle.write());
    assert_eq!(options::others(Some("[battle]\na = 1\n"), &["battle"]), "");
}
