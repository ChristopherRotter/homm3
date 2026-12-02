//! The shell's dialogs in play (E27 M5 T1b, decision 79): the shell's side of play's trait
//! (`h3_map_client::play::Dialogs`), its dialogs hosted by play over the running map.
//!
//! Until M5 T2b builds the system options and T4 Save's screen, each is the client's notice in
//! its own words (`shell.stub.system-options`, `shell.stub.save`; a box of style 1 in the viewing
//! player's colours, `CLT-STUB-17`): its OK (a click, Enter) closes it and play goes on. The
//! settings are the shell's, handed to play as they stand and read back after it (none changes
//! yet: T2 writes them in the client's `settings.toml`).

use h3_map_client::play::{Closed, Dialog, Dialogs, Game, Input, Settings};
use h3_render::Bugs;
use h3_render::screen::Screen as Pixels;
use h3_sdl::{Event, Key};
use h3_ui::keys::Keys;
use h3_view::batch::Batch;
use h3_view::message::{self, MessageLayout, Open, Outcome, Style};
use h3_view::shell::keys::{self as shell_keys, Command, Context};

/// What the shell's dialogs in play are made from: the box's layout and fonts, the assets, the
/// players' palette, the texts (the system options', Save's), the key table, the drawing.
pub(crate) struct InPlay<'d> {
    layout: &'d MessageLayout,
    batch: &'d Batch,
    players: &'d str,
    texts: [&'d str; 2],
    keys: &'d Keys<Command>,
    bugs: Bugs,
    /// The settings as the shell holds them.
    pub settings: Settings,
}

impl<'d> InPlay<'d> {
    /// The dialogs drawn with `batch`'s assets in `players`' colours, the box laid out as
    /// `layout` says, their texts `texts` (the system options', Save's), their keys `keys`'s, in
    /// the profile `bugs`; the settings `settings`.
    pub(crate) const fn new(
        (layout, batch, players): (&'d MessageLayout, &'d Batch, &'d str),
        texts: [&'d str; 2],
        keys: &'d Keys<Command>,
        bugs: Bugs,
        settings: Settings,
    ) -> Self {
        Self {
            layout,
            batch,
            players,
            texts,
            keys,
            bugs,
            settings,
        }
    }

    /// The notice of text `text` framed in `colour`'s colours.
    ///
    /// # Errors
    /// The box's fonts are not loaded.
    fn notice(&self, text: &str, colour: u8) -> Result<Notice<'d>, String> {
        let font = |name: &str| {
            self.batch
                .font(name)
                .ok_or_else(|| format!("{name}: not loaded"))
        };
        let fonts = (font(&self.layout.font)?, font(&self.layout.caption_font)?);
        // stub: CLT-STUB-17 (the system options and Save's screen in play a notice until M5 T2b, T4)
        let laid = message::layout(
            self.layout,
            fonts,
            text,
            Style::Ok,
            None,
            (colour, self.bugs),
        );
        Ok(Notice {
            open: Open::new(laid),
            batch: self.batch,
            players: self.players,
            keys: self.keys,
            bugs: self.bugs,
            changed: true,
            closed: false,
        })
    }
}

impl Dialogs for InPlay<'_> {
    fn settings(&self) -> Settings {
        self.settings
    }

    fn system_options(&mut self, colour: u8, _now: u64) -> Result<Box<dyn Dialog + '_>, String> {
        Ok(Box::new(self.notice(self.texts[0], colour)?))
    }

    fn save(
        &mut self,
        _game: &Game,
        colour: u8,
        _now: u64,
    ) -> Result<Box<dyn Dialog + '_>, String> {
        Ok(Box::new(self.notice(self.texts[1], colour)?))
    }
}

/// A notice over the map: the open box and how it draws; whether it changed since drawn, and
/// whether its OK closed it.
pub(crate) struct Notice<'d> {
    open: Open,
    batch: &'d Batch,
    players: &'d str,
    keys: &'d Keys<Command>,
    bugs: Bugs,
    changed: bool,
    closed: bool,
}

impl Dialog for Notice<'_> {
    fn input(&mut self, input: &Input, _now: u64) {
        let Input::Event(event, scan) = input else {
            return;
        };
        let did = match *event {
            Event::Click {
                down: true,
                at: (x, y),
            } => self.open.press([x, y]),
            Event::Click { down: false, .. } => self.open.release(),
            Event::Pointer(Some((x, y))) => self.open.moved([x, y]),
            // The right button's release lets a held button click (CLT-Q72 (a)).
            Event::KeyUp(Key::RightButton) if self.open.holds_mouse() => self.open.release(),
            Event::Key(key) if key != Key::RightButton => {
                let shift = scan.is_some_and(|s| s.shift);
                let contexts = [Context::Question];
                match shell_keys::command_for(self.keys, &contexts, shift, key.name()) {
                    Some(Command::Message(k)) => self.open.key(k, key.name()),
                    _ => Outcome::Nothing,
                }
            }
            Event::KeyUp(key) => self.open.key_up(key.name()),
            _ => Outcome::Nothing,
        };
        match did {
            Outcome::Nothing => {}
            Outcome::Changed => self.changed = true,
            Outcome::Closed(_) => (self.changed, self.closed) = (true, true),
        }
    }

    fn changed(&self) -> bool {
        self.changed
    }

    fn draw(&mut self, screen: &mut Pixels) -> Result<(), String> {
        let shown = &self.open.message;
        for draw in shown.dialog.draws(&shown.shown, self.players) {
            h3_ui::paint::draw(screen, &draw, self.batch, self.bugs)?;
        }
        self.changed = false;
        Ok(())
    }

    fn closed(&self) -> Option<Closed> {
        self.closed.then_some(Closed::Return)
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use h3_battle_client::assets;
    use h3_battle_client::lods::Lods;
    use h3_view::compose::FORMAT;
    use h3_view::shell::look;

    use super::*;

    /// The installation copy (`$H3_INSTALL`, else the repository's `original-data/install`).
    fn install() -> std::path::PathBuf {
        std::env::var_os("H3_INSTALL").map_or_else(
            || Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../original-data/install"),
            Into::into,
        )
    }

    #[test]
    fn the_dialogs_in_play_are_the_client_s_notices_closed_by_their_ok() {
        // E27 M5 T1b (CLT-STUB-17): each dialog play hosts is a notice in the viewer's colours,
        // drawn over the map's screen; Enter or a click on its OK closes it back to the map. The
        // staged installation's archives (none: skipped).
        let install = install();
        if !install.join("Data/H3bitmap.lod").is_file() {
            eprintln!("skipped: no staged installation");
            return;
        }
        let text =
            std::fs::read_to_string(assets::clients_dir().join("layouts/shell.toml")).unwrap();
        let layout = look::parse_layout(&text).unwrap();
        let lods = Lods::open(&install).unwrap();
        let names = look::names(&layout);
        let mut batch = Batch::with_bugs(Bugs::Fixed);
        for (name, bytes) in names.iter().zip(lods.batch(&names).unwrap()) {
            batch.add(name, &bytes).unwrap();
        }
        let (keys, _) = h3_battle_client::window::load_keys::<Command>(None).unwrap();
        let first = Settings::default();
        let mut in_play = InPlay::new(
            (&layout.message, &batch, &layout.player_palette),
            ["{System Options}\n\nOptions.", "{Save Game}\n\nSave."],
            &keys,
            Bugs::Fixed,
            first,
        );
        assert_eq!(in_play.settings(), first);
        // The system options' notice: drawn over the screen once, closed by Enter.
        let mut dialog = in_play.system_options(2, 0).unwrap();
        assert!(dialog.changed() && dialog.closed().is_none() && !dialog.types());
        let mut screen = Pixels::new(800, 600, FORMAT).unwrap();
        dialog.draw(&mut screen).unwrap();
        assert!(!dialog.changed());
        assert!(screen.pixels().iter().any(|&p| p != 0));
        dialog.input(&Input::Typed('x'), 1);
        dialog.input(&Input::Event(Event::Key(Key::Escape), None), 1);
        assert!(!dialog.changed() && dialog.closed().is_none());
        dialog.input(&Input::Event(Event::Key(Key::Return), None), 2);
        assert!(dialog.changed() && dialog.closed().is_none());
        dialog.input(&Input::Event(Event::KeyUp(Key::Return), None), 3);
        assert_eq!(dialog.closed(), Some(Closed::Return));
        drop(dialog);
        // Save's: the mouse onto its OK, pressed, held off it and back, released there.
        let rules = h3_battle_client::maps::rules().unwrap();
        let duel =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/maps/e08-duel-36.h3m");
        let game = h3_map_client::play::begin(&duel, None, (1, 10), &rules).unwrap();
        let mut notice = in_play.notice(in_play.texts[1], 1).unwrap();
        let dialog = &notice.open.message.dialog;
        let ok = (0..600)
            .flat_map(|y| (0..800).map(move |x| [x, y]))
            .find(|&p| dialog.button_at(p) == Some(message::OK))
            .unwrap();
        let at = |[x, y]: [i32; 2]| (x, y);
        notice.input(&Input::Event(Event::Pointer(Some(at(ok))), None), 0);
        notice.input(
            &Input::Event(
                Event::Click {
                    down: true,
                    at: at(ok),
                },
                None,
            ),
            1,
        );
        assert!(notice.changed && notice.open.holds_mouse());
        notice.input(&Input::Event(Event::Pointer(Some((0, 0))), None), 2);
        notice.input(&Input::Event(Event::Pointer(Some(at(ok))), None), 3);
        notice.input(
            &Input::Event(
                Event::Click {
                    down: false,
                    at: at(ok),
                },
                None,
            ),
            4,
        );
        assert_eq!(notice.closed(), Some(Closed::Return));
        // The right button's release clicks a button the mouse holds.
        let mut notice = in_play.notice(in_play.texts[1], 1).unwrap();
        notice.input(
            &Input::Event(
                Event::Click {
                    down: true,
                    at: at(ok),
                },
                None,
            ),
            1,
        );
        notice.input(&Input::Event(Event::Key(Key::RightButton), None), 2);
        assert!(notice.closed().is_none());
        notice.input(&Input::Event(Event::KeyUp(Key::RightButton), None), 3);
        assert_eq!(notice.closed(), Some(Closed::Return));
        // Save's through the trait.
        assert!(in_play.save(&game, 1, 0).unwrap().closed().is_none());
    }
}
