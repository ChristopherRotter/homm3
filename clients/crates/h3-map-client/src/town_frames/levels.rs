//! A visit's level-ups over the town screen in the replay (E24 M7 T6d3, design-m7 §7.53): the
//! level-up's dialog M5's (`h3_map_view::levels`, `level_up_dialog` 0x4F8880 at (205, 65)) laid
//! out between the visit's boxes for the hero the sequence's `visit` names, its primary skill and
//! offers the recording's (the original's draws at the sequence's seed: the kept timeline's
//! dialogs, in order, [`kept_levels`]), driven by the sequence's inputs: a press on an offer's
//! picture or frame chooses it, Enter or Escape its OK (once an offer is chosen), the OK's release
//! closes it.

use h3_map_view::layout::AdventureLayout;
use h3_map_view::levels::{self, LevelUp, Offer};
use h3_map_view::situation::hero_type;
use h3_map_view::town::sequence::{Input, Key};
use h3_ui::message::{self, Outcome};
use h3_ui::text::{Args, Catalogue};
use h3_ui::ui::{Draw, Item};

use crate::town_screen::Kit;

/// The level-ups the kept `timeline` shows, in order: at each opening of the dialog (`top
/// level_up`) its primary skill (item 2004's label `[PRISKILL:<skill>] +1`) and its offers (the
/// captions 2007 and 2008, the left first: `[SKILLLEV:<level − 1>] [SSTRAITS:<skill + 2>]`).
pub(super) fn kept_levels(timeline: &str) -> Vec<(u8, Vec<Offer>)> {
    let lines: Vec<&str> = timeline.lines().collect();
    let label = |at: &str, id: u16| {
        let head = format!("{at} over-item {id} ");
        let line = lines.iter().find(|l| l.starts_with(&head))?;
        // The item's state and frame, then its label.
        line.get(head.len()..)?.splitn(3, ' ').nth(2)
    };
    let number = |text: &str, key: &str| -> Option<u8> {
        let from = text.find(key)? + key.len();
        let rest = text.get(from..)?;
        rest.get(..rest.find(']')?)?.parse().ok()
    };
    let mut kept = Vec::new();
    for line in &lines {
        let mut parts = line.split(' ');
        let (Some(at), Some("top"), Some("level_up")) = (parts.next(), parts.next(), parts.next())
        else {
            continue;
        };
        let primary = label(at, levels::RAISED).and_then(|l| number(l, "[PRISKILL:"));
        let offers: Vec<Offer> = levels::CAPTIONS
            .iter()
            .filter_map(|&id| {
                let caption = label(at, id)?;
                Some(Offer {
                    skill: number(caption, "[SSTRAITS:")?.checked_sub(2)?,
                    level: number(caption, "[SKILLLEV:")?.checked_add(1)?,
                })
            })
            .collect();
        if let Some(primary) = primary {
            kept.push((primary, offers));
        }
    }
    kept
}

/// The class of the hero of type `ty` (the original's: eight types a class, `hero_type`'s
/// order), none past the types.
pub(super) fn class_of(ty: u8) -> Option<u8> {
    (0..18).find(|&class| (0..8).any(|nth| hero_type(class, nth) == Some(ty)))
}

/// A level-up's dialog over the screen: the box open and its offers' count.
pub(super) struct Shown {
    open: message::Open,
    offers: usize,
}

/// What an input did to the dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Done {
    /// Nothing shown changed.
    Nothing,
    /// It changed: draw it again.
    Changed,
    /// Its OK clicked: it closed.
    Closed,
}

impl Shown {
    /// The dialog of `up` for the hero named `name` of the class `class` (the original's class
    /// number) with the large portrait `portrait`, in Red's colours, its parts decoded by `kit`
    /// with the adventure `layout` and the catalogue `texts` (play's map's, `paint`'s `lay_levels`).
    ///
    /// # Errors
    /// A part does not decode.
    pub(super) fn open(
        kit: &mut Kit<'_>,
        (layout, texts): (&AdventureLayout, &Catalogue),
        up: &LevelUp,
        (name, class, portrait): (&str, u8, &str),
    ) -> Result<Self, String> {
        let dialog = &layout.level_up;
        let parts = dialog
            .dialog
            .items
            .iter()
            .chain(&dialog.two)
            .chain(&dialog.one)
            .filter_map(|item| match item {
                Item::Picture(p) => Some(p.picture.clone()),
                Item::Def(d) => d.def.clone(),
                Item::Button(b) => Some(b.def.clone()),
                Item::Label(l) => Some(l.font.clone()),
                _ => None,
            })
            .chain([portrait.to_owned()]);
        for part in parts {
            kit.load(&part)?;
        }
        let class = texts
            .known(&format!("hero-class.{class}"), &Args::new())
            .unwrap_or_default();
        let shown = up.texts(texts, name, &class);
        Ok(Self {
            open: message::Open::new(levels::dialog(dialog, up, shown, portrait, 0)),
            offers: up.offers.len(),
        })
    }

    /// `input` given to the dialog (`level_up_dialog`'s procedure 0x4F9780, M5's map loop's
    /// `box_input`): a press on an offer's picture or frame its choice, elsewhere the box's own;
    /// Enter and Escape its OK's keys.
    pub(super) fn step(&mut self, input: Input) -> Done {
        let key = |k: Key| match k {
            Key::Return => Some("Return"),
            Key::Escape => Some("Escape"),
            _ => None,
        };
        let outcome = match input {
            Input::Pointer(point) => self.open.moved(point),
            // A click: its press, then its release (the OK's click; nothing after an offer's).
            Input::Click(point) => {
                let pressed = self.press(point);
                match self.open.release() {
                    Outcome::Nothing => pressed,
                    released => released,
                }
            }
            Input::Press(point) => self.press(point),
            Input::Release(_) => self.open.release(),
            Input::KeyDown(k) => {
                key(k).map_or(Outcome::Nothing, |by| self.open.key(message::Key::Ok, by))
            }
            Input::KeyUp(k) => key(k).map_or(Outcome::Nothing, |by| self.open.key_up(by)),
            Input::RightPress(_) | Input::RightRelease(_) => Outcome::Nothing,
        };
        match outcome {
            Outcome::Nothing => Done::Nothing,
            Outcome::Changed => Done::Changed,
            Outcome::Closed(_) => Done::Closed,
        }
    }

    /// A left press at `point`: an offer's choice, else the box's press.
    fn press(&mut self, point: [i32; 2]) -> Outcome {
        let message = &mut self.open.message;
        match levels::offer_at(message, point) {
            Some(n) => {
                if levels::choose(message, n, self.offers) {
                    Outcome::Changed
                } else {
                    Outcome::Nothing
                }
            }
            None => self.open.press(point),
        }
    }

    /// Its draws in the colours of `players` (`PLAYERS.PAL`), the chosen offer's frame in the
    /// game palette `palette`'s entry 45.
    pub(super) fn draws(&self, players: &str, palette: &str) -> Vec<Draw> {
        let message = &self.open.message;
        let mut draws = message.dialog.draws(&message.shown, players);
        draws.extend(levels::frame_draws(message, palette));
        draws
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_kept_timelines_level_ups() {
        let timeline = "\
710 top level_up 63fe60
710 over-item 2004 6 -1 [PRISKILL:1] +1
710 over-item 2007 6 -1 [SKILLLEV:1] [SSTRAITS:8]
710 over-item 2008 6 -1 [SKILLLEV:0] [SSTRAITS:6]
900 over-item 2004 6 -1 [PRISKILL:2] +1
1010 top message 63db40
1210 top level_up 63fe60
1210 over-item 2004 6 -1 [PRISKILL:3] +1
1300 top level_up 63fe60
";
        assert_eq!(
            kept_levels(timeline),
            [
                (
                    1,
                    vec![Offer { skill: 6, level: 2 }, Offer { skill: 4, level: 1 }]
                ),
                (3, Vec::new()),
            ]
        );
        assert_eq!(class_of(1), Some(0));
        assert_eq!(class_of(137), Some(17));
        assert_eq!(class_of(200), None);
    }
}
