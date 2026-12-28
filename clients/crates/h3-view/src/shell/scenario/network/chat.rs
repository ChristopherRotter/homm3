//! The network scenario screen's chat (E24 M8 T7d, *provisional*; `docs/epics/E24-design-m8.md`
//! §8.40, §8.47): what the constructor adds for a network game (0x57A580, 0x57B725) and how its
//! screen chat (`screen_chat` 0x69D7B0) shows there.
//!
//! - **The switch** (131, Tab: `caption_button_create`'s hotkey 0xF) shows the chat in the
//!   description's place (`scenario_chat_show` 0x58CA80: its caption GENRLTXT 532, the
//!   description's label and text hidden, the lines, their bar, the edit, the names' panel and
//!   both columns shown, the focus on the edit) or hides it (`scenario_chat_hide` 0x58CBF0: 533,
//!   the reverse, no focus). A network game opens with it shown (0x57C5E9). The names' panel
//!   covers the victory's and the loss's labels, whose texts and marks are not drawn then
//!   (`scenario_info_draw` 0x5842FE).
//! - **The lines** (179): the newest [`ROWS`] wrapped lines up to the bar's line
//!   (`scenario_chat_redraw` 0x58AE80: `chat_draw` with 8 lines and no expiry,
//!   `chat_text_build` 0x553EE0), [`HELD`] held, the oldest dropped. **The bar** (336): a tick a
//!   line held, its value the line shown last, which its callback (0x57C7D0) moves; a new line
//!   takes it along when it was at the newest (`chat_add_line` 0x553840). The mouse wheel over
//!   both scrolls them too (E24 M8 T7e: the client's profile's convenience, [`NOTCH`] lines a
//!   notch, no further back than the oldest page; the original takes no wheel).
//! - **The edit** (180: `chat_edit_vtable`'s keys, its line `scenario_chat_line` 0x57CC00) has the
//!   focus while the chat shows, so every key is its own but Tab (`chat_edit_base_key` 0x554240):
//!   Enter sends the line (none empty) and empties it, Escape empties it, F1 to F8 send it to
//!   everyone too (the handler ignores the colour), any other edits it.
//! - **The sounds:** a player's line `chat.wav`; an arrival (`sub_553C30`) `playcome.wav`, a
//!   leaving (`sub_553B60`) `playexit.wav`, the host's change (`chat_message`) `sysmsg.wav`, each
//!   behind the system's mark (GENRLTXT 54); none while the chat's last sample still plays (the
//!   adapter's to know).

use alloc::string::String;
use alloc::vec::Vec;

use h3_assets::fnt::Font;
use h3_render::Bugs;
use h3_render::text::line_count;
use h3_ui::edit::{self, Edit, Scan};
use h3_ui::scrollbar::{self, Scrollbar};
use h3_ui::text::encode_1252;
use h3_ui::ui::{Button, Dialog, Draw, Item, Label, Picture, Shown};
use serde::Deserialize;

use super::super::{BACK, BEGIN};
use crate::message::MessageBox;
use crate::shell::keys::Command;

/// The chat's switch (131).
pub const SWITCH: u16 = 131;
/// The lines shown at most, wrapped (0x58AE96: 8).
pub const ROWS: i64 = 8;
/// The lines the screen chat holds (`chat_construct` 0x5521C0: 20).
pub const HELD: usize = 20;
/// The lines a notch of the mouse wheel scrolls (*provisional*).
const NOTCH: i32 = 3;
/// The edit's room with its terminator (0x57B89C: 0x7F).
pub const ROOM: usize = 127;
/// What stands for a player's name in [`ChatTexts`]' lines.
pub const NAMED: char = '\u{1}';
/// What stands for the line said, or a ping's milliseconds.
pub const SAID: char = '\u{2}';

/// The chat's items as the layout places them (`[scenario.chat]`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChatLook {
    /// The switch (131, `gspbut2.def`).
    pub switch: Button,
    /// The names' panel (181, `CHATPLUG.pcx`).
    pub plug: Picture,
    /// The bar's back (389, `selslide.pcx`).
    pub slide: Picture,
    /// The bar (336).
    pub bar: scrollbar::Look,
    /// The lines (179).
    pub lines: Label,
    /// The edit's picture (`ircentry.pcx`), of one colour and narrower than the edit: beside itself
    /// to the edit's width ([`Chat::items`]).
    pub entry: Picture,
    /// The edit (180).
    pub edit: Label,
    /// The two name columns (182).
    pub names: [Label; 2],
    /// A guest's wait for the host's list (GENRLTXT 510).
    pub waiting: Label,
    /// The new host's list on its way (GENRLTXT 503).
    pub rereading: Label,
}

/// Every asset `look` names (the adapter's batch at the shell's start).
#[must_use]
pub fn chat_names(look: &ChatLook) -> Vec<String> {
    let mut names = alloc::vec![
        look.switch.def.clone(),
        look.plug.picture.clone(),
        look.slide.picture.clone(),
        look.entry.picture.clone(),
        look.bar.def.clone(),
        look.bar.track.clone(),
    ];
    for label in [&look.lines, &look.edit, &look.waiting, &look.rereading] {
        names.push(label.font.clone());
        names.push(label.font_palette.clone());
    }
    names
}

/// The network game's look and texts (the shell's catalogue); [`NAMED`] and [`SAID`] stand for
/// what the screen fills in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatTexts {
    /// The look.
    pub look: ChatLook,
    /// The switch's captions: the chat hidden (GENRLTXT 533), then shown (532).
    pub switch: [String; 2],
    /// A guest's wait for the host's list (GENRLTXT 510).
    pub waiting: String,
    /// The new host's list on its way (GENRLTXT 503).
    pub rereading: String,
    /// A player's line ("%s: %s", 0x682AB4): its name, the line.
    pub line: String,
    /// The system's mark (GENRLTXT 54) and a player's arrival (526).
    pub joined: String,
    /// The mark and a player's leaving (527).
    pub left: String,
    /// The mark and the new host (529).
    pub new_host: String,
    /// The mark and this player the new host (471).
    pub now_host: String,
    /// The mark and, in the client's words, that a line of this player's was refused.
    pub unsaid: String,
    /// The word that pings (GENRLTXT 73).
    pub ping_word: String,
    /// The server's name over the ping's answer, in the client's word (MCL-Q131 (b)).
    pub server: String,
    /// A ping's answer (GENRLTXT 67), its milliseconds.
    pub ping: String,
    /// The session lost (GENRLTXT 329, OK).
    pub lost: Option<MessageBox>,
    /// The game begun without this player, who has no colour (GENRLTXT 525, OK).
    pub late: Option<MessageBox>,
    /// The client's: the server refused Begin for a reason the original has no text for.
    pub refused: Option<MessageBox>,
    /// The client's: the server has no such save any more, or its game does not go on there (E24
    /// M8, design-m8 §8.63).
    pub unloaded: [Option<MessageBox>; 2],
}

/// A sample of the chat's, played unless its last still plays (`sample_query` 0x59A030).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChatSound {
    /// `chat.wav`: a player's line.
    Line,
    /// `playcome.wav`: a player's arrival.
    Arrival,
    /// `playexit.wav`: a player's leaving.
    Leaving,
    /// `sysmsg.wav`: another system line.
    System,
}

impl ChatSound {
    /// Every one, in order.
    pub const ALL: [Self; 4] = [Self::Line, Self::Arrival, Self::Leaving, Self::System];

    /// Its file.
    #[must_use]
    pub const fn file(self) -> &'static str {
        match self {
            Self::Line => "chat.wav",
            Self::Arrival => "playcome.wav",
            Self::Leaving => "playexit.wav",
            Self::System => "sysmsg.wav",
        }
    }
}

/// What a key down did to the chat's edit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Typed {
    /// Not the edit's: the dialog's.
    Passed,
    /// The edit's.
    Taken,
    /// A line to send.
    Line(String),
}

/// The chat as it shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Chat {
    look: ChatLook,
    /// It shows in the description's place (+0x1865).
    pub shown: bool,
    /// The lines held, the oldest first.
    lines: Vec<String>,
    /// The line shown last (+0x20).
    end: usize,
    bar: Scrollbar,
    pub edit: Edit,
    /// The samples to play since they were taken.
    pub sounds: Vec<ChatSound>,
}

impl Chat {
    /// The chat of `look`, shown, empty, the edit with the focus.
    pub fn new(look: ChatLook) -> Self {
        let bar = Scrollbar::new(look.bar.clone());
        let mut edit = Edit::new("", ROOM);
        edit.set_focus(true);
        Self {
            look,
            shown: true,
            lines: Vec::new(),
            end: 0,
            bar,
            edit,
            sounds: Vec::new(),
        }
    }

    /// Its items for the dialog, in the constructor's order (the plug first). The edit's box is
    /// wider than its picture, whose rows the original's drawer reads on into the next ones
    /// (`pcx8_draw_to_pcx16` 0x44FC70 clips to the screen alone): all of one colour, so the picture
    /// repeated.
    pub fn items(look: &ChatLook) -> Vec<Item> {
        let (entry, [width, height]) = (&look.entry, look.edit.size);
        let step = entry.size.map_or(width, |[w, _]| w).max(1);
        let pieces = (0..).map(|k| k * step).take_while(|&x| x < width);
        let strip = pieces.map(|x| {
            Item::Picture(Picture {
                at: [entry.at[0] + x, entry.at[1]],
                size: Some([step.min(width - x), height]),
                ..entry.clone()
            })
        });
        let mut items = alloc::vec![
            Item::Button(look.switch.clone()),
            Item::Picture(look.plug.clone()),
            Item::Picture(look.slide.clone()),
            Item::Label(look.lines.clone()),
        ];
        items.extend(strip);
        items.push(Item::Label(look.edit.clone()));
        items.extend(look.names.iter().cloned().map(Item::Label));
        items
    }

    /// Whether item `id` shows with the chat alone.
    pub fn owns(&self, id: u16) -> bool {
        let look = &self.look;
        id == look.plug.id
            || id == look.slide.id
            || id == look.lines.id
            || id == look.entry.id
            || id == look.edit.id
            || look.names.iter().any(|n| n.id == id)
    }

    /// The bar's id where `inside` (from the dialog's corner) is on it while the chat shows.
    pub fn bar_at(&self, inside: [i32; 2]) -> Option<u16> {
        (self.shown && self.bar.contains(inside)).then_some(self.look.bar.id)
    }

    /// Shown or hidden (131), the focus on the edit with it.
    pub const fn show(&mut self, shown: bool) {
        self.shown = shown;
        self.edit.set_focus(shown);
    }

    /// `line` added with its `sound`.
    pub fn add(&mut self, line: String, sound: ChatSound) {
        let newest = self.end + 1 >= self.lines.len();
        if self.lines.len() == HELD {
            self.lines.remove(0);
        }
        self.lines.push(line);
        if newest {
            self.end = self.lines.len() - 1;
        }
        self.set_bar();
        self.sounds.push(sound);
    }

    /// The lines held, the oldest first.
    pub fn lines(&self) -> &[String] {
        &self.lines
    }

    /// The bar's ticks the lines held, its value the line shown last.
    fn set_bar(&mut self) {
        let of = |n: usize| i32::try_from(n).unwrap_or(i32::MAX);
        self.bar.set_ticks(of(self.lines.len()));
        self.bar.set_value(of(self.end));
    }

    /// Whether the mouse holds the bar.
    pub const fn held(&self) -> bool {
        self.bar.held()
    }

    /// The bar pressed, moved or let go at `inside` (`step`): the line shown last follows it.
    pub fn bar(&mut self, step: impl FnOnce(&mut Scrollbar) -> Option<i32>) {
        if let Some(value) = step(&mut self.bar) {
            self.end = usize::try_from(value).unwrap_or(0);
        }
    }

    /// Whether `inside` (from the dialog's corner) is on the lines or their bar while they show.
    pub fn lines_at(&self, inside: [i32; 2]) -> bool {
        let look = &self.look.lines;
        let on = |k: usize| (look.at[k]..look.at[k] + look.size[k]).contains(&inside[k]);
        self.shown && ((on(0) && on(1)) || self.bar.contains(inside))
    }

    /// The mouse wheel turned by `notches` (back to the older lines above 0): whether the lines
    /// scrolled.
    pub fn wheel(&mut self, notches: i32, font: Option<&Font>, bugs: Bugs) -> bool {
        // The oldest page's last line: from the first on, as many as fit.
        let mut room = ROWS;
        let fits = |line: &&String| {
            room -= self.rows(line, font, bugs);
            room >= 0
        };
        let page = self.lines.iter().take_while(fits).count();
        let least = page.saturating_sub(1).min(self.end);
        let last = self.lines.len().saturating_sub(1);
        let by = usize::try_from(notches.saturating_mul(NOTCH).unsigned_abs()).unwrap_or(0);
        let before = self.end;
        self.end = if notches > 0 {
            before.saturating_sub(by).max(least)
        } else {
            before.saturating_add(by).min(last)
        };
        self.set_bar();
        self.end != before
    }

    /// The rows `line` wraps to in `font` (none: one).
    fn rows(&self, line: &str, font: Option<&Font>, bugs: Bugs) -> i64 {
        let width = i64::from(self.look.lines.size[0]);
        font.map_or(1, |f| line_count(f, &encode_1252(line).0, width, bugs))
    }

    /// The text of the lines shown (`chat_text_build` 0x553EE0): from the line shown last back,
    /// those whose wrapped lines in `font` (none: each one) sum to [`ROWS`] at most.
    fn text(&self, font: Option<&Font>, bugs: Bugs) -> String {
        let mut room = ROWS;
        let back = self.lines.iter().take(self.end + 1).rev();
        let fits = |line: &&String| {
            room -= self.rows(line, font, bugs);
            room >= 0
        };
        let mut shown: Vec<&str> = back.take_while(fits).map(String::as_str).collect();
        shown.reverse();
        shown.join("\n")
    }

    /// Its texts into `shown`: the lines in `font`, the switch's caption of `switch`, the names'
    /// columns.
    pub fn texts(
        &self,
        shown: &mut Shown,
        switch: &[String; 2],
        names: [String; 2],
        (font, bugs): (Option<&Font>, Bugs),
    ) {
        let look = &self.look;
        let caption = switch[usize::from(self.shown)].clone();
        shown.texts.insert(look.switch.id, caption);
        shown.texts.insert(look.lines.id, self.text(font, bugs));
        for (column, text) in look.names.iter().zip(names) {
            shown.texts.insert(column.id, text);
        }
    }

    /// The bar's draws after the dialog's at `place`, the edit's label drawn as the edit.
    pub fn place(&self, place: [i32; 2], draws: &mut Vec<Draw>) {
        if self.shown {
            self.edit.place(self.look.edit.id, draws);
            draws.extend(self.bar.draws(place));
        }
    }

    /// A text the redraw draws at `label` over the dialog `dialog`.
    pub fn told(label: &Label, dialog: &Dialog, text: &str) -> Draw {
        Draw::Label {
            item: label.clone(),
            x: dialog.place[0] + label.at[0],
            y: dialog.place[1] + label.at[1],
            text: String::from(text),
            disabled: false,
        }
    }

    /// A key down while the edit has the focus: in the original's profile by `scan`, in the
    /// client's by `command` (its characters through [`Edit::typed`]).
    pub fn key(&mut self, bugs: Bugs, scan: Option<Scan>, command: Option<Command>) -> Typed {
        /// F1 and F8 (`chat_edit_base_key` 0x554240: 0x3B to 0x42).
        const WHISPERS: core::ops::RangeInclusive<u8> = 0x3B..=0x42;
        let (send, clear) = match (bugs, scan, command) {
            (Bugs::Original, Some(scan), _) => {
                if scan.code == edit::TAB {
                    return Typed::Passed;
                }
                let send = scan.code == edit::RETURN || WHISPERS.contains(&scan.code);
                if !send && scan.code != edit::ESCAPE {
                    self.edit.key(scan);
                    return Typed::Taken;
                }
                (send, !send)
            }
            (Bugs::Fixed, _, Some(Command::Dialog(id))) => {
                if id == SWITCH {
                    return Typed::Passed;
                }
                (id == BEGIN, id == BACK)
            }
            (Bugs::Fixed, _, Some(Command::Edit(caret))) => {
                self.edit.caret_key(caret);
                return Typed::Taken;
            }
            _ => return Typed::Taken,
        };
        let line = String::from(self.edit.text());
        if send && !line.is_empty() {
            self.edit.set_text("");
            return Typed::Line(line);
        }
        if clear {
            self.edit.set_text("");
        }
        Typed::Taken
    }
}
