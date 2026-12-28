//! A server's seat gone for good (E24 M8 T8b, `docs/epics/E24-design-m8.md` §8.50 step b5,
//! *provisional*): why, in a box over play's last frame, whatever showed then (the map, a battle, a
//! town), and then the main menu: never the program's end (MCL-Q115 (b)). The box laid out and
//! drawn from the installation's files read anew: play's own are gone with its view, and the mouse
//! may be hidden as it left it (a walk, another player's turn): the box shows its arrow, as any
//! message box does (`message_box_build` 0x4F749D; E24 M8, design-m8 §8.54).

use h3_map_view::batch::{self, Batch};
use h3_map_view::compose::FORMAT;
use h3_map_view::scene::{Draw, Scene};
use h3_protocol::wire::Refusal;
use h3_render::screen::{Screen, Widening};
use h3_sdl::{Event, Key, Window};
use h3_ui::cursor::Cursor;
use h3_ui::message::{self, Key as BoxKey, Open, Outcome, Style};
use h3_ui::text::{Args, Catalogue};

use crate::army_play::decode;
use crate::files;
use crate::play::End;
use crate::remote::Gone;
use crate::window::{Options, cursor_image};

/// How long the box shows in an unattended run, ns (the original's boxes of a player gone: 15 s,
/// §8.49).
const UNATTENDED_NS: u64 = 15_000_000_000;

/// The longest wait for input, ms.
const WAIT_MS: u32 = 250;

/// Why the seat is gone, in the player's words: its colour handed over, the game stopped, the seat
/// taken elsewhere, the game void or gone from the server; else the original's GENRLTXT 329.
#[must_use]
pub fn words(texts: &Catalogue, gone: &Gone) -> String {
    let key = match gone {
        Gone::HandedOver | Gone::Refused(Refusal::HandedOver) => "map.gone.handed",
        Gone::Refused(Refusal::GameStopped) => "map.gone.stopped",
        Gone::Replaced => "map.gone.replaced",
        Gone::Void => "map.gone.void",
        Gone::Refused(Refusal::NoSuchGame) => "map.gone.over",
        Gone::Refused(_) | Gone::Closed(_) | Gone::Fault => "map.gone.lost",
    };
    texts.text(key, &Args::new())
}

/// `gone` told in an OK box framed in `colour`'s colours over `window`'s last frame, with the files
/// of `options`: how play ends (the window closed: the program's end).
///
/// # Errors
/// The files do not read, the box does not lay out or draw, the window does not show it: play
/// ends the same (the caller's).
pub(crate) fn told(
    window: &mut Window,
    options: &Options,
    gone: &Gone,
    colour: u8,
) -> Result<End, String> {
    let layout = files::load_layout(&options.map)?;
    let bytes = files::read_archives(&options.install)?;
    let archives = files::parse_archives(&bytes)?;
    let texts = crate::texts::catalogue(&options.install, &options.map, &archives)?;
    let text = words(&texts, gone);
    let mut batch = Batch::default();
    let boxed = &layout.message;
    decode(&mut batch, &archives, &boxed.font)?;
    decode(&mut batch, &archives, &boxed.caption_font)?;
    let font = |name: &str| batch.font(name).ok_or(format!("{name}: not decoded"));
    let fonts = (font(&boxed.font)?, font(&boxed.caption_font)?);
    let laid = message::told(boxed, fonts, &text, Style::Ok, &[], (colour, options.bugs));
    let players = &layout.player_palette;
    let scene = Scene {
        draws: (laid.dialog.draws(&laid.shown, players).into_iter())
            .map(Draw::Dialog)
            .collect(),
        view: None,
        cycles: Vec::new(),
        flags: String::new(),
        bugs: options.bugs,
    };
    for name in batch::names(&scene) {
        decode(&mut batch, &archives, &name)?;
    }
    let art = &layout.cursor;
    decode(&mut batch, &archives, &art.default_def)?;
    let hot = art.default_hot.map(|v| u32::try_from(v).unwrap_or(0));
    let arrow = (batch.sprite(&art.default_def.to_ascii_uppercase()))
        .and_then(|sprite| Cursor::read(sprite, 0, (hot[0], hot[1]), FORMAT))
        .ok_or_else(|| format!("{}: no arrow", art.default_def))?;
    // In the frame where the window makes none.
    let drawn = options.drawn_cursor
        || (window.set_cursor(Some(cursor_image(arrow.image(FORMAT))))).is_err();
    let [width, height] = layout.frame;
    let mut under = Screen::new(width, height, FORMAT).ok_or("no screen")?;
    if window.shown().len() == under.pixels().len() {
        let pixels = window.shown().iter().map(|&p| narrow(p));
        for (to, from) in under.pixels_mut().iter_mut().zip(pixels) {
            *to = from;
        }
    }
    let widening = Widening::new(FORMAT);
    let mut open = Open::new(laid);
    let mut frame = Vec::new();
    let from = window.ticks_ns();
    let mut dirty = true;
    window.set_text_input(false);
    loop {
        if options.run.is_some() && window.ticks_ns().saturating_sub(from) >= UNATTENDED_NS {
            return Ok(End::MainMenu);
        }
        if std::mem::take(&mut dirty) {
            let mut screen = under.clone();
            let shown = &open.message;
            for draw in shown.dialog.draws(&shown.shown, players) {
                h3_ui::paint::draw(&mut screen, &draw, &batch, options.bugs)?;
            }
            if let (true, Some((x, y))) = (drawn, window.pointer()) {
                arrow.draw(&mut screen, x, y);
            }
            widening.widen(&screen, &mut frame);
            window.present(&frame)?;
        }
        for event in window.wait(WAIT_MS) {
            dirty |= drawn && matches!(event, Event::Pointer(_));
            let outcome = match event {
                Event::Quit => return Ok(End::Quit),
                Event::Redraw => Outcome::Changed,
                Event::Pointer(Some((x, y))) => open.moved([x, y]),
                Event::Click {
                    down: true,
                    at: (x, y),
                } => open.press([x, y]),
                Event::Click { down: false, .. } => open.release(),
                Event::KeyUp(Key::RightButton) if open.holds_mouse() => open.release(),
                Event::Key(key @ (Key::Return | Key::Escape)) => open.key(BoxKey::Ok, key.name()),
                Event::KeyUp(key) => open.key_up(key.name()),
                _ => Outcome::Nothing,
            };
            match outcome {
                Outcome::Nothing => {}
                Outcome::Changed => dirty = true,
                Outcome::Closed(_) => return Ok(End::MainMenu),
            }
        }
    }
}

/// A pixel `0x00RRGGBB` widened from 5-6-5 narrowed back.
fn narrow(p: u32) -> u16 {
    let v = ((p >> 8) & 0xF800) | ((p >> 5) & 0x07E0) | ((p >> 3) & 0x001F);
    u16::try_from(v).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use h3_protocol::wire::{GoodbyeReason, Refusal};
    use h3_ui::text::pack::Pack;

    use super::{Catalogue, Gone, narrow, words};

    #[test]
    fn each_reason_has_its_words() {
        let json = r#"{ "map": { "gone": { "handed": "handed", "stopped": "stopped",
            "replaced": "replaced", "void": "void", "over": "over", "lost": "329" } } }"#;
        let texts = Catalogue {
            packs: vec![Pack::from_json("en", json).unwrap()],
        };
        for (gone, text) in [
            (Gone::HandedOver, "handed"),
            (Gone::Refused(Refusal::HandedOver), "handed"),
            (Gone::Refused(Refusal::GameStopped), "stopped"),
            (Gone::Replaced, "replaced"),
            (Gone::Void, "void"),
            (Gone::Refused(Refusal::NoSuchGame), "over"),
            (Gone::Refused(Refusal::BadToken), "329"),
            (Gone::Closed(GoodbyeReason::RateLimited), "329"),
            (Gone::Fault, "329"),
        ] {
            assert_eq!(words(&texts, &gone), text, "{gone:?}");
        }
    }

    #[test]
    fn a_widened_pixel_narrows_back() {
        let widening = h3_render::screen::Widening::new(super::FORMAT);
        let mut screen = super::Screen::new(3, 1, super::FORMAT).unwrap();
        screen
            .pixels_mut()
            .copy_from_slice(&[0x1234, 0xFFFF, 0x07E0]);
        let mut out = Vec::new();
        widening.widen(&screen, &mut out);
        let back: Vec<u16> = out.into_iter().map(narrow).collect();
        assert_eq!(back, screen.pixels());
    }
}
