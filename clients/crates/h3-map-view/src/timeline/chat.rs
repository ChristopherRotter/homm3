//! The chat on the map (E24 M8 T5b2c4b, *provisional*; `docs/epics/E24-design-m8.md` §8.30): the
//! chat edit over the status bar (`chat_edit_create` 0x5541A0, the adventure dialog's item 38), its
//! keys before the adventure manager's (`chat_edit_key` 0x4021F0, `chat_edit_base_key` 0x554240;
//! `adventure_key_down_chat_gate` 0x408C49: none of the map's keys while it has the focus), the
//! line typed shown in the screen chat (`typed_text_command` 0x4022E0, `chat_send` 0x5547C0) and
//! kept for the window to send ([`Loop::typed`]: every line of the view, as the loop run again
//! gives them again), and the lines from outside the loop: another player's, another human's turn,
//! the ping's answer ([`Loop::hear`], each added at its millisecond as the loop runs it, run again
//! or not). Each line in the screen chat
//! plays its sound unless the chat's last sample still plays (`chat_add_line` 0x553840: chat.wav
//! for a player's, `chat_message` 0x553AA0: sysmsg.wav for a system line; since E24 M8 T8b
//! `chat_message_leave` 0x553B60: playexit.wav for a player's leaving).
//!
//! *Not built:* the cheat codes a single game's line is tested for first (0x402450, E09 T73), the
//! check that undoes a character once the text before it takes more than one line of the box
//! (`edit_key` 0x5BB05D: a line of 126 characters may be wider than the box's 592 pixels; the
//! text is drawn cut) and the chat's text built of its newest wrapped lines (`chat_text_build`
//! 0x553EE0: each line counted as one), `MCL-STUB-36`.

use alloc::string::String;
use alloc::vec::Vec;

use h3_ui::edit::{Caret, Edit};
use h3_ui::message::Key;

use crate::clock::{Chat, ChatLine, Voice};

use super::{Action, CHAT_ROOM, Direction, Hint, Line, Loop, Said, Typed};

impl Loop {
    /// A key's action at `t` while the chat edit is open, or Tab with it closed (`chat_edit_key`,
    /// before the adventure manager's keys): whether the chat took it. Tab opens the edit
    /// (`chat_edit_open` 0x4022B0: the focus on it, drawn over the status bar); while it is open
    /// Escape cancels (`chat_edit_cancel` 0x402240: the line emptied, nothing sent), Enter sends
    /// the line to everyone and F1 to F8 whisper it (`chat_edit_send` 0x554380,
    /// `chat_edit_whisper` 0x554330: on an empty line nothing, the edit kept open), every other
    /// key is the edit's (`edit_key` 0x5BAC50: a hotkey's letter, Space and the offers' digits
    /// typed, Left, Right, Home and End move the caret, the other direction keys nothing). A key's
    /// release goes on to its button.
    pub(super) fn chat_act(&mut self, t: u32, action: Action) -> bool {
        let Some(edit) = self.edit.as_mut() else {
            if action != Action::Tab {
                return false;
            }
            let mut edit = Edit::new("", CHAT_ROOM);
            edit.set_focus(true);
            self.drawn.edit = Some(edit.clone());
            self.edit = Some(edit);
            return true;
        };
        match action {
            Action::BoxKey(Key::Cancel) => {
                self.edit = None;
                self.drawn.edit = None;
                self.drawn.hint = Hint::Empty;
            }
            Action::BoxKey(Key::Ok) => self.chat_send(t, None),
            Action::Whisper(colour) => self.chat_send(t, Some(colour)),
            Action::Text(c) => {
                edit.typed(c);
            }
            Action::Caret(caret) => {
                edit.caret_key(caret);
            }
            Action::Key(key) => {
                edit.typed(char::from(key.letter().as_bytes()[0].to_ascii_lowercase()));
            }
            Action::Visit => {
                edit.typed(' ');
            }
            Action::World => {
                edit.typed('v');
            }
            Action::Save => {
                edit.typed('s');
            }
            Action::Shortcut(key) => {
                edit.typed(key.letter());
            }
            Action::NextTown => {
                edit.typed('t');
            }
            Action::Offer(n) => {
                edit.typed(if n == 0 { '1' } else { '2' });
            }
            Action::Step(d) | Action::Repeat(d) | Action::Scroll(d) => {
                if let Some(caret) = caret_of(d) {
                    edit.caret_key(caret);
                }
            }
            Action::Tab => {}
            Action::Pointer(_)
            | Action::Click(_)
            | Action::Press(_)
            | Action::PathPress(_)
            | Action::Release(_)
            | Action::KeyUp(_)
            | Action::Up
            | Action::Down
            | Action::RightPress
            | Action::RightRelease
            | Action::BoxKeyUp(_)
            | Action::Choose(_)
            | Action::Walk(_)
            | Action::BattleClosed => return false,
        }
        if let Some(edit) = &self.edit {
            self.drawn.edit = Some(edit.clone());
        }
        true
    }

    /// The edit's line sent at `t` to everyone or whispered `to` a colour: with no line nothing,
    /// the edit kept open; else (`typed_text_command`) the line shown in the screen chat as the
    /// viewing player's (`chat_send`: the ping's word a system line instead, GENRLTXT 75 or 74),
    /// kept for the window ([`Typed`]), the edit closed (`chat_edit_close` 0x402280: the focus
    /// off, drawn empty over the status bar) and emptied.
    // stub: MCL-STUB-36 (a single game's cheat codes, the edit's line check, the chat's wrapped
    // lines' count)
    fn chat_send(&mut self, t: u32, to: Option<u8>) {
        let Some(text) = self
            .edit
            .as_ref()
            .map(|e| String::from(e.text()))
            .filter(|text| !text.is_empty())
        else {
            return;
        };
        self.edit = None;
        self.drawn.edit = None;
        self.drawn.hint = Hint::Empty;
        let from = if self.seat.is_some() {
            self.player
        } else {
            self.viewer
        };
        let (said, typed) = sent((to, text), &self.rules.ping, (from, &self.chat_humans));
        self.say(t, said);
        self.typed.push((t, typed));
    }

    /// A line added to the screen chat at `t` (`chat_add_line` 0x553840, `chat_message`
    /// 0x553AA0): shown at the view's next draw; its sound (chat.wav for a player's, sysmsg.wav
    /// for a system line) unless the chat's last sample still plays.
    fn say(&mut self, t: u32, said: Said) {
        // A level-up's warning from outside (E24 M8 T6b3, design-m8 §8.38) sounds as the turn
        // timer's (`timeover.wav`, `Loop::poll_timer`).
        let voice = said.voice();
        let sound = String::from(self.rules.clock.file(voice));
        let sample = match voice {
            Voice::Clock => self.clock.as_ref().and_then(|c| c.sample),
            Voice::Exit => self.chat_samples[2],
            Voice::System => self.chat_samples[1],
            Voice::Player => self.chat_samples[0],
        };
        self.chat.add(said, self.rules.clock.entries);
        // (`sample_query` 0x59A030 with 4, as a warning's: the chat's own last sample, or the
        // step sound looping on the same sample.)
        let stepping = self
            .sound
            .as_ref()
            .is_some_and(crate::sound::Sound::stepping);
        let plays = self.chat_sample.is_some_and(|end| t < end || stepping);
        if !plays
            && !sound.is_empty()
            && let Some(player) = &mut self.sound
        {
            player.always(t, &sound);
            self.chat_sample = Some(t.saturating_add(sample.unwrap_or(0)));
        }
    }

    /// Whether the chat edit is open, a line being typed (the window's keys go to it: its key
    /// table's chat context, its text input).
    #[must_use]
    pub const fn chatting(&self) -> bool {
        self.edit.is_some()
    }

    /// Every line typed and sent in the view so far, oldest first, each at its millisecond (the
    /// window's to send: those past the ones it sent, the loop run again giving the same ones).
    #[must_use]
    pub fn typed(&self) -> &[(u32, Typed)] {
        &self.typed
    }

    /// A line from outside the loop at `t` (E24 M8 T5b2c4b: another player's, another human's
    /// turn, the ping's answer; the window's): kept, and added to the screen chat as the loop runs
    /// `t` ([`Loop::heard_now`]), known from 0 on, so that the loop run again adds it again.
    pub fn hear(&mut self, t: u32, said: Said) {
        self.heard.push((t, said));
    }

    /// The screen chat as the battle handed over at `t` left it, `lines` by the map's clock, which
    /// the battle stopped (E24 M8, design-m8 §8.55; [`crate::battle_chat::BattleChat::left`]): the
    /// chat's from the start of `t` on, known from 0 on, so that the loop run again has it again.
    pub fn chat_left(&mut self, t: u32, lines: Vec<ChatLine>) {
        self.chat_lefts.push((t, lines));
    }

    /// The chat a battle handed over at `t` left, then the lines from outside due at `t` added, in
    /// order (at the start of its millisecond).
    pub(super) fn heard_now(&mut self, t: u32) {
        if let Some((_, lines)) = self.chat_lefts.iter().rev().find(|(at, _)| *at == t) {
            self.chat = Chat::of(lines);
            self.chat_anew = true;
        }
        while let Some((at, said)) = self.heard.get(self.heard_next).cloned() {
            if at > t {
                break;
            }
            self.heard_next += 1;
            self.say(t, said);
        }
    }
}

/// A line typed and sent, `to` a colour or everyone (`typed_text_command`'s `chat_send` 0x5547C0): as
/// its sender's chat shows it, the player's of the colour `from` among the `humans` (a whisper to
/// a player not human shows `???`), and as the host sends it; the `ping`'s word a system line.
#[must_use]
pub fn sent(
    (to, text): (Option<u8>, String),
    ping: &str,
    (from, humans): (u8, &[u8]),
) -> (Said, Typed) {
    if text.eq_ignore_ascii_case(ping) {
        return (Said::Pinging(to), Typed::Ping(to));
    }
    let line = Line {
        from,
        to: to.map(|c| (c, humans.contains(&c))),
        whisper: false,
        text: text.clone(),
    };
    (Said::Player(line), Typed::Line { to, text })
}

/// The edit's key a direction key is (its scan code's in `edit_key`'s switch 0x5BAD1A: the arrows
/// left and right, Home and End; the keypad's the same); none for the others (taken, nothing).
const fn caret_of(direction: Direction) -> Option<Caret> {
    match direction {
        Direction::West => Some(Caret::Left),
        Direction::East => Some(Caret::Right),
        Direction::NorthWest => Some(Caret::Home),
        Direction::SouthWest => Some(Caret::End),
        _ => None,
    }
}
