//! The system options as play's map reads them (E24 M8 T10, item 19; `docs/epics/E24-design-m8.md`
//! §8.60): the host's settings (`crate::dialogs::Settings`, the shell's `settings.toml`) given to
//! the timeline as a view starts and as a hosted dialog closes with others.

use h3_map_view::replay::Replay;
use h3_map_view::timeline::{Computer, Options, Start};

use super::{Settings, hosted};

/// The settings the timeline reads. Quick Combat goes to the game (`Viewed::dialog_closed`), Town
/// Outlines to the town screen as it opens, how loud each volume is to the sound; Video Subtitles has no
/// reader on the map (`sub_488FB0`'s callers: the campaign's clips).
// stub: MCL-STUB-96 (Animate SpellBook in a battle: its book's pages turn without their clip)
const fn of(settings: Settings) -> Options {
    Options {
        hero_speed: settings.walk_speed as usize,
        computer: Computer {
            speed: settings.computer_walk_speed as usize,
            // The dialog sets Blackout Computer with speed 5 (0x5B3366).
            blackout: settings.computer_walk_speed == 5,
        },
        scroll_speed: settings.scroll_speed as usize,
        show_route: settings.show_route,
        move_reminder: settings.move_reminder,
        effects: settings.effects > 0,
    }
}

/// The view's start with the host's `settings`; as it was without them (a map viewed alone).
pub(super) fn begin(start: &mut Start, settings: Option<Settings>) {
    let given = settings.map(|s| (0, of(s)));
    hosted(start).options = given.into_iter().collect();
}

/// The `settings` as a hosted dialog closed at `at`: given to the running timeline and kept in its
/// start where they are not those it plays by.
pub(super) fn closed(
    (start, replay): (&mut Start, &mut Replay),
    at: u32,
    settings: Option<Settings>,
) {
    let host = hosted(start);
    let Some(options) = settings.map(of) else {
        return;
    };
    if host.options.last().is_none_or(|&(_, o)| o != options) {
        let at = at.max(1);
        host.options.push((at, options));
        replay.set_options(at, options);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_setting_reaches_the_timeline() {
        // A first run's: the original's (`settings_first_run` 0x50B4D0).
        assert_eq!(
            of(Settings::default()),
            Options {
                hero_speed: 2,
                computer: Computer::default(),
                scroll_speed: 1,
                show_route: true,
                move_reminder: true,
                effects: true,
            }
        );
        for (speed, blackout) in [(2, false), (3, false), (4, false), (5, true)] {
            let options = of(Settings {
                computer_walk_speed: speed,
                walk_speed: speed - 1,
                scroll_speed: speed % 3,
                show_route: blackout,
                move_reminder: !blackout,
                effects: speed - 2,
                ..Settings::default()
            });
            assert_eq!(
                options.computer,
                Computer {
                    speed: usize::from(speed),
                    blackout
                }
            );
            assert_eq!(options.hero_speed, usize::from(speed) - 1);
            assert_eq!(options.scroll_speed, usize::from(speed) % 3);
            assert_eq!(
                (options.show_route, options.move_reminder, options.effects),
                (blackout, !blackout, speed > 2)
            );
        }
    }
}
