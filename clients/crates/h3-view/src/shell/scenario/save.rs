//! The scenario screen's save mode (E27 M5 T4a; `docs/epics/E27-design.md` §3.1 to §3.6, §4.4):
//! `scenario_dialog_create` 0x579960 with 2, opened over play by the system options' Save
//! (`game_save_dialog` 0x418160).
//!
//! - **The screen** ([`Scenario::saving`]): the load mode's list of the saves, but 16 rows
//!   (`scenario_rows` 0x69FDC8) over the name's strip (388, `gsstrip.pcx`) and its edit (160, 61
//!   with the terminator), the list's bar 428 high (0x57AE33, 480 in the other modes); the title
//!   ArrayTxt.txt 231, Save (`scnrsav.def`) on Begin's place; no Show Available Scenarios, Random
//!   Map or Advanced Options, no allies', enemies' or flags; the difficulty's buttons disabled,
//!   one always selected (0x586060 called in the save mode whatever the list): the game's, or a
//!   selected save's (recorded, `scn-save` row-1).
//! - **The name** (`scenario_last_save` 0x68333C, `NEWGAME` at the start, cut at its first full
//!   stop by the constructor's `strtok`; since E27 M5 T4b kept between visits, the load mode's
//!   too: a row's select keeps its file, Save the name with the game's extension, 0x5774DE): the
//!   edit holds it with the focus, the caret at its end.
//!   The list selects the save of that file's name, else none (recorded, `scn-save` screen: no
//!   row selected, no date). With none the panel shows the playing game's header
//!   ([`Playing`]: its map's name, size, marks and texts, the game's difficulty and rating) and,
//!   over saves, the original's description is the one the list's build gave the game, its first
//!   save's (recorded: Middletown's under Arrogance's name, the first save by the version); the
//!   client's shows the game's own (CLT-Q108 (b), decision 22).
//! - **A row** (142 + *r*, `scenario_dialog_click`): its save selected, its file's name cut at its
//!   first full stop into the edit, the caret at its end (`scenario_select` 0x585500); no double
//!   press begins anything.
//! - **The keys** (`scenario_dialog_proc` 0x587D00 through `dialog_proc_base` 0x41B1C0: the
//!   focused edit first): in the original's profile the edit takes every key but Escape, Tab and
//!   Enter ([`h3_ui::edit::Edit::key`]; Delete its own: no question, recorded `scn-save` delete;
//!   Down nothing, recorded `scn-save` down); in the client's its own keys and the typed text
//!   (CLT-Q127 (b)), the page keys the list's, Up and Down nothing (0x587EAD: not in the save
//!   mode). Enter is Save's hotkey, Escape Back's.
//! - **Save** (186, Enter; `save_name_confirm` 0x577360): the name cut at its first full stop;
//!   empty, nothing; its file (the name and the game's extension, [`Playing::extension`]: the
//!   caller's `.GM<n>`) among the saves listed (case aside): GENRLTXT 494 asked with the name
//!   (style 2; recorded, `scn-save` overwrite), its OK ends the screen, its Cancel takes the box's
//!   pixels back; no such file ends the screen at once ([`Scenario::save_name`]). The save itself
//!   is the caller's (E27 M5 T4b), its want of room the screen's box again
//!   ([`Scenario::refuse_save`]: GENRLTXT 709).
//! - **Back** (188, Escape): the screen ends with no name.
//!
//! *Provisional* (the agent's, M5's review list): Enter goes through Save's button (its press
//! frame and sample) as a hotkey, where the procedure also calls `save_name_confirm` at the key
//! (0x58815F) once `dialog_proc_base` left it; the frames after the key's release are alike. The
//! client's page keys over the save mode (the original's edit takes them).

use alloc::boxed::Box;
use alloc::string::String;

use h3_ui::edit::{Edit, Scan};
use h3_ui::ui::{Draw, Shown, State};

use h3_render::Bugs;
use h3_ui::scrollbar::Scrollbar;

use super::load::Asked;
use super::{
    ADVANCED, ALLIES, ALLIES_LABEL, BACK, BEGIN, DIFFICULTIES, Did, ENEMIES, ENEMIES_LABEL, Ended,
    Entry, LIST, RANDOM, Scenario, TEAMS, TITLE, hide,
};
use crate::shell::keys::{Command, Scroll};

/// The name's strip (388: `gsstrip.pcx`, 0x57A9A9).
pub const NAME_STRIP: u16 = 388;

/// The name's edit (160: `edit_create` 0x57AA41).
pub const NAME_EDIT: u16 = 160;

/// The name's room with its terminator (0x57AA2F: 61).
pub const NAME_ROOM: usize = 61;

/// The list's rows in the save mode (`scenario_rows` 0x69FDC8: 16, the strip below them).
pub const SAVE_ROWS: u16 = 16;

/// The list's bar's height in the save mode (0x57AE33: 428; 480 in the other modes).
pub const SAVE_BAR: i32 = 428;

/// The game being played that the save mode saves (E27 M5 T4a): its map's header for the panel
/// with no save selected, its difficulty, the extension its file takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Playing {
    /// The map's entry (the list's record of the game's map: its name, description, size, marks
    /// and map difficulty); none when the maps listed lack it (the panel then as an empty
    /// list's).
    pub header: Option<Entry>,
    /// The game's difficulty (0 easy to 4 impossible).
    pub difficulty: u8,
    /// The save's file's extension (`save_extension` 0x691268: `.GM` and the count of humans, the
    /// caller's; CLT-Q169 (b) counts them at the begin).
    pub extension: String,
}

/// The save mode's state (E27 M5 T4a).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Saving {
    /// The name's edit, with the focus.
    pub edit: Edit,
    /// The game saved.
    pub playing: Playing,
    /// The name Save confirmed (the screen ended with it), none before.
    pub name: Option<String>,
    /// The kept save's file before Save kept its own (E27 M5 T4b: [`Scenario::refuse_save`]
    /// puts it back).
    pub before: Option<String>,
}

/// `text` cut at its first full stop (the constructor's `strtok`, `save_name_confirm`'s).
#[must_use]
pub fn cut_name(text: &str) -> &str {
    text.split('.').next().unwrap_or_default()
}

/// The strip and the edit hidden (every mode's but the save mode's).
pub(super) fn hide_items(shown: &mut Shown) {
    hide(shown, NAME_STRIP);
    hide(shown, NAME_EDIT);
}

impl Scenario {
    /// The screen in its save mode (E27 M5 T4a; the module's docs): its entries the saves (each
    /// with its [`super::Saved`]), Save's DEF `save` on Begin, the dates at the zone's present
    /// `offset` (seconds east of UTC), the game `playing`. The kept save's file `kept`
    /// (`scenario_last_save`: [`super::KEPT_SAVE`] at the program's start, then what the last save or
    /// load screen kept, E27 M5 T4b) cut at its first full stop in the edit; its save selected,
    /// else none.
    #[must_use]
    pub fn saving(mut self, (save, offset): (&str, i32), playing: Playing, kept: &str) -> Self {
        self.kept = String::from(kept);
        self.set_save(String::from(save), offset, playing);
        self.selected = self.kept_row();
        // The original's description is the one the list's build gave the game, its first save's
        // (`scenario_list_finish` 0x582E90 selects row 0 first); `select` keeps it with no save
        // selected. The client's the game's own (CLT-Q108 (b)).
        if self.selected.is_none() && self.bugs == Bugs::Original {
            let first = self.listed().next().map(|e| e.description.clone());
            if let Some(text) = first {
                self.describe(super::kept_description(&text, self.bugs));
            }
        }
        self.select();
        self.whole();
        self
    }

    /// The save mode's screen made anew from this screen's layout, looks and texts (the shell's
    /// new game's, E27 M5 T4a: Save in play opens it over the saves listed at that moment,
    /// `saves`), as [`Scenario::saving`] makes it with the kept save's file `kept`, its
    /// background `gamselb<background>.pcx`.
    #[must_use]
    pub fn saving_over(
        &self,
        saves: alloc::vec::Vec<Entry>,
        (save, offset, background): (&str, i32, u8),
        playing: Playing,
        kept: &str,
    ) -> Self {
        Self::new(
            self.dialog.clone(),
            (self.look.clone(), self.description.look().clone()),
            self.texts.clone(),
            saves,
            self.bugs,
        )
        .saving((save, offset), playing, kept)
        .with_background(background)
    }

    /// The drawing's profile (E27 M5 T4b: the save mode's caller counts the extension's humans by
    /// it).
    #[must_use]
    pub const fn bugs(&self) -> Bugs {
        self.bugs
    }

    /// Whether it is the save mode's (E27 M5 T4a).
    #[must_use]
    pub const fn is_save(&self) -> bool {
        self.saving.is_some()
    }

    /// The name Save ended the screen with (E27 M5 T4a: cut at its first full stop, its file the
    /// caller's to write with the game's extension); none in another mode, before Save, or after
    /// Back.
    #[must_use]
    pub fn save_name(&self) -> Option<&str> {
        self.saving.as_ref()?.name.as_deref()
    }

    /// The game's file's extension (E27 M5 T4b: [`Playing::extension`]), none outside the save
    /// mode.
    #[must_use]
    pub fn save_extension(&self) -> Option<&str> {
        self.saving.as_ref().map(|s| s.playing.extension.as_str())
    }

    /// The file Save's name is written to (E27 M5 T7, B3; *provisional*, the agent's name): a
    /// listed save's own file when the name
    /// with the game's extension is its, case aside (as the overwrite question finds it, and as
    /// the original's file system matches: a case-sensitive one would otherwise get a second
    /// file beside it), else the name with the extension; none as [`Scenario::save_name`].
    #[must_use]
    pub fn save_file(&self) -> Option<String> {
        let s = self.saving.as_ref()?;
        let file = alloc::format!("{}{}", s.name.as_deref()?, s.playing.extension);
        let listed = self
            .entries
            .iter()
            .find(|e| e.file.eq_ignore_ascii_case(&file));
        Some(listed.map_or(file, |e| e.file.clone()))
    }

    /// The name's edit's text (E27 M5 T4a), none outside the save mode.
    #[must_use]
    pub fn save_text(&self) -> Option<&str> {
        self.saving.as_ref().map(|s| s.edit.text())
    }

    /// The save mode set over the screen as [`Scenario::new`] made it: its items, the rows and the
    /// bar, the edit, the list shown and built.
    fn set_save(&mut self, save: String, offset: i32, playing: Playing) {
        for id in [LIST, ADVANCED, RANDOM, ALLIES_LABEL, ENEMIES_LABEL, TEAMS] {
            hide(&mut self.shown, id);
        }
        for id in ALLIES..ENEMIES + 8 {
            hide(&mut self.shown, id);
        }
        for id in DIFFICULTIES {
            let state = self.shown.state(id);
            self.shown.states.insert(
                id,
                State {
                    disabled: true,
                    ..state
                },
            );
        }
        for id in [NAME_STRIP, NAME_EDIT] {
            self.shown.states.insert(id, State::default());
        }
        self.shown
            .texts
            .insert(TITLE, self.texts.save_title.clone());
        self.shown.defs.insert(BEGIN, save);
        self.look.rows = SAVE_ROWS;
        self.look.bar.size[1] = SAVE_BAR;
        self.bar = Scrollbar::new(self.look.bar.clone(), self.bugs);
        let mut edit = Edit::new(&self.kept, NAME_ROOM);
        edit.set_focus(true);
        self.difficulty = playing.difficulty;
        self.chosen = true;
        self.saving = Some(Box::new(Saving {
            edit,
            playing,
            name: None,
            before: None,
        }));
        self.offset = offset;
        self.list_items(true);
        self.showing = true;
        self.built = true;
        self.finish();
        self.bar.reset(self.ticks());
        self.set_bar();
    }

    /// The game's header the panel shows with no save selected (E27 M5 T4a).
    pub(super) fn playing_header(&self) -> Option<&Entry> {
        self.saving.as_ref()?.playing.header.as_ref()
    }

    /// The selection's change in the save mode (`scenario_select` 0x585500): a save's file's name
    /// cut at its first full stop into the edit, the caret at its end; with none the game's
    /// difficulty.
    pub(super) fn save_selected(&mut self) {
        let file = self.entry().map(|e| String::from(cut_name(&e.file)));
        let Some(saving) = self.saving.as_mut() else {
            return;
        };
        match file {
            Some(name) => {
                saving.edit = Edit::new(&name, NAME_ROOM);
                saving.edit.set_focus(true);
            }
            None => self.difficulty = saving.playing.difficulty,
        }
    }

    /// A key down to the name's edit (the save mode's; the advanced options' name's edit's rule,
    /// [`Scenario::edit_key`]): in the original's profile by `scan`, every key but Escape, Tab and
    /// Enter; in the client's by `command`, the edit's own keys, Save's and Back's and the list's
    /// page keys the dialog's, any other key taken by the edit (its character typed through
    /// [`Scenario::typed`]). Some(whether it changed) when the edit took it.
    pub(super) fn save_key(
        saving: &mut Saving,
        bugs: Bugs,
        scan: Option<Scan>,
        command: Option<Command>,
    ) -> Option<bool> {
        match bugs {
            Bugs::Original => saving.edit.key(scan?).then_some(true),
            Bugs::Fixed => match command {
                Some(Command::Edit(caret)) => Some(saving.edit.caret_key(caret)),
                Some(Command::Dialog(BEGIN | BACK)) => None,
                Some(Command::List(Scroll::PageUp | Scroll::PageDown)) => None,
                _ => Some(false),
            },
        }
    }

    /// A character typed to the name's edit (the client's profile), none outside the save mode;
    /// the save let go when the name no longer names it ([`Scenario::save_edited`]).
    pub(super) fn save_typed(&mut self, c: char) -> Option<bool> {
        let typed = self.saving.as_mut()?.edit.typed(c);
        Some(typed | self.save_edited())
    }

    /// After a key or a character the name's edit took (E27 M5 T4b: the save name's own key,
    /// `sub_57D0B0`, `edit_key` then the check): a selected save let go when the edit's text is no
    /// longer the kept save's name (case aside; the save mode keeps it cut at its first full
    /// stop, `scenario_select` 0x5856A6), as `scenario_select(-1, 1)` does: the game's panel, the
    /// kept save as it was, the screen redrawn whole (the selection changed). Recorded,
    /// `scn-save` name-cleared: the first Backspace lets `AUTOSAVE.GM1` go; Delete at the
    /// name's end changes nothing and keeps it (`delete`). Whether it let one go.
    pub(super) fn save_edited(&mut self) -> bool {
        let Some(saving) = self.saving.as_deref() else {
            return false;
        };
        if self.selected.is_none()
            || saving
                .edit
                .text()
                .eq_ignore_ascii_case(cut_name(&self.kept))
        {
            return false;
        }
        self.selected = None;
        self.select();
        self.whole();
        true
    }

    /// The name's edit drawn as the edit where the dialog draws its label.
    pub(super) fn place_save_edit(&self, draws: &mut [Draw]) {
        if let Some(saving) = &self.saving {
            saving.edit.place(NAME_EDIT, draws);
        }
    }

    /// Save (186, Enter; `save_name_confirm` 0x577360): the module's docs.
    pub(super) fn confirm(&mut self) -> Did {
        let (name, extension) = (self.saving.as_ref())
            .map(|s| {
                (
                    String::from(cut_name(s.edit.text())),
                    s.playing.extension.clone(),
                )
            })
            .unwrap_or_default();
        if name.is_empty() {
            return Did::default();
        }
        let file = alloc::format!("{name}{extension}");
        let exists = self
            .entries
            .iter()
            .any(|e| e.file.eq_ignore_ascii_case(&file));
        if exists && let Some(asking) = &self.texts.overwrite {
            let message = asking.about(&name, self.bugs);
            return self.notice(message, Asked::Overwrite);
        }
        self.saved()
    }

    /// The screen ended with the edit's name (Save, or the overwrite question's OK): the name
    /// and the game's extension kept for the next opening (0x5774DE: `scenario_last_save`, E27
    /// M5 T4b), the kept file before it held for [`Scenario::refuse_save`].
    pub(super) fn saved(&mut self) -> Did {
        if let Some(s) = self.saving.as_deref_mut() {
            let name = String::from(cut_name(s.edit.text()));
            let file = alloc::format!("{name}{}", s.playing.extension);
            s.before = Some(core::mem::replace(&mut self.kept, file));
            s.name = Some(name);
        }
        Did {
            ended: Some(Ended::Scenario(true)),
            ..Did::default()
        }
    }

    /// The save the screen ended with found no room (E27 M5 T4b; *provisional*, M5's review list:
    /// the original's `save_name_confirm` asks the drive's free space before anything, below 1 MB
    /// GENRLTXT 709 and the screen stays, 0x57736F; the client has no free space to ask without a
    /// dependency, so its caller's write failing for room stands for it, after the overwrite
    /// question where there was one): the screen goes on as before Save, the name not taken and
    /// the kept file as it was, GENRLTXT 709 over it ([`super::Texts::no_room`]; none: no box).
    pub fn refuse_save(&mut self) -> Did {
        let Some(s) = self.saving.as_deref_mut() else {
            return Did::default();
        };
        s.name = None;
        if let Some(before) = s.before.take() {
            self.kept = before;
        }
        match self.texts.no_room.clone() {
            Some(message) => self.notice(message, Asked::Told),
            None => Did::CHANGED,
        }
    }
}
