//! The map Tavern's dialog hosted in play (E24 M6 T6c2a, `docs/epics/E24-design-m6.md` §6.35;
//! `MCL-STUB-7` narrowed): the viewer's `Decision::Tavern` (a map Tavern's visit,
//! `map_tavern_visit` 0x5D7E90) drawn from the engine's view over the map as a hosted dialog
//! (`crate::dialogs::host`, the map still under it) in place of its notice, as T6c1b built and
//! recorded it (`h3_ui::tavern`, `h3_map_view::tavern`, design-m6 §6.34): asked of the host at its
//! opening (`h3_map_view::timeline::Question::window`), Recruit's hire and Cancel's close the
//! session's answers (`Session::answer`: `TavernAnswer::Hire` of the selected slot, `Close`), the
//! dialog closed with the engine's decision.
//!
//! - **The rumour** asked of the session as it opens (`Session::rumour`, `GameQuery::Rumour`,
//!   protocol v149), made text by `h3_map_view::tavern::rumour` with the map's own rumours (the
//!   map file's) and each player named by its colour; the dialog opens once its answer came (a
//!   server's: asked again at each pass, `Dialog::waits`), its clip's time 0 then.
//! - **The clip** (`TAVERN.BIK`, the installation's `Data/Video.vid` or the repository's
//!   `original-data/tavern-videos.vid`, `crate::tavern::clip_bytes`): decoded whole as the dialog
//!   opens (`h3_view::clip::Video`), each frame drawn as the picture `h3_ui::tavern::Open`
//!   names (`clip_picture`) on its clock (`Open::frame`; the host woken at its next frame,
//!   `Open::next_change`, `Dialog::due`); paused while an offer's view-only hero screen is held
//!   (`Open::pause`), its next frame at once at the release (`Open::resume`). None found: the
//!   slot bare (told).
//! - **The held hero screen** (an offer's right press, `Answer::Held`): `h3_map_view::hero::tavern`
//!   with its facts derived from the view (`h3_map_view::tavern::facts`), laid out
//!   (`hero::layout`) and drawn over the dialog until the right button's release, or a left press
//!   or release (`popup_run_held`, design-m6 §6.52); it takes no input, a key let go under it
//!   lets its button go without its click.
//! - **Input** (the window's, in the frame's coordinates): the pointer's moves (the hover, the
//!   held button following the mouse), the left button's press and release, the right button's
//!   (`Key::RightButton`), Enter, Escape and T as the original's scan codes (`h3_ui::tavern::HOTKEYS`);
//!   nothing but what ends it while a hero screen is held; every input the Thieves'
//!   Guild's while it shows, none while it is asked.
//! - **The Thieves' Guild** (E24 M6 T6c2b, design-m6 §6.36; `MCL-STUB-110` lifted): its button's
//!   click (or T: `thieves_guild_new` with −1, the viewer's tavern count, 0x5D7BE0) asks the
//!   session for the guild (`Session::thieves_guild`, `GameQuery::ThievesGuild`, asked without
//!   waiting as the rumour: the engine's at the viewer's tavern count, level 0 where it owns no
//!   Tavern); once it came, M7's window (`crate::thieves_play::Guild`) opens over the dialog, the
//!   clip paused (`videos_pause` 0x5977A0) until its Exit, its hover, Exit and right presses its
//!   own (a skill's description, the own best hero's screen, the own best creature's dialog); at
//!   its close the clip resumed (`videos_resume` 0x597850: its next frame at once) and the dialog
//!   redrawn whole. None answered: told in play's report, nothing opens.
//! - **The press sample** (E24 M7 T8b): the model's (`h3_ui::tavern::Open::sounds`: Recruit's, the
//!   guild's and Cancel's as each goes down) and the guild's window's (Exit's), taken after each
//!   input and played by play as its own buttons' (`Dialog::sounds`).
//! - **The profile** (MCL-Q224, MCL-Q225 answered (b) for play): play's, [`Bugs::Fixed`] by
//!   default: each hint shown at once, the second offer's portrait drawn after a missing first.
//! - **Over the town screen** (E24 M7 T6e2, design-m7 §7.71): [`Tavern`] holds no session (each
//!   call lends it, [`Answers`]: play's session or the town screen's replay's engine game), so
//!   `crate::town_play` hosts it at the town's place ([`Place::Town`]): no decision, the town's
//!   visitor refusing Recruit (`h3_map_view::tavern::of`'s `visitor`), Recruit closing it with its
//!   slot for the host's `TownCommand::Hire` ([`Tavern::hired`]), Cancel closing it with nothing
//!   sent; on another player's turn no rumour asked and Recruit disabled, its hint an empty line
//!   (MCL-Q313 (c)). What shows topmost is told to the town screen's model
//!   ([`Tavern::top`]).
//!
//! *Provisional* (the agent's): a refusal of the hire is told in play's report and the dialog
//! stays open (the engine's decision still open); the session's error closes the dialog (told).
//! Since E24 M7 T6e2 (recorded from a town, `tavern-hire`) the cursor hides over a held hero
//! screen. Since T6c2b (not recorded against the
//! original: the guild's window at level 0 is, as a still): the clip paused once the guild's
//! answer came (the original's window is built at once), the guild's window given the mouse's
//! point as its first input (as play's host gives a hosted dialog's), the dialog redrawn whole at
//! the guild's close (its status line's text then on the screen; the item last entered kept, the
//! dialog's own +0x64/+0x68), a window that fails to open told, the dialog left as it was.

use std::collections::BTreeMap;
use std::path::PathBuf;

use h3_formats::lod::LodArchive;
use h3_map_view::batch::Batch;
use h3_map_view::creature::Sources;
use h3_map_view::hero::{self, Portraits};
use h3_map_view::layout::AdventureLayout;
use h3_map_view::tables::ViewArt;
use h3_map_view::tavern;
use h3_map_view::town::panel::TownLayout;
use h3_protocol::wire::game::{
    Answer as WireAnswer, Decision, GameManifest, GameObservation, Rumour, TavernAnswer,
    ThievesGuild,
};
use h3_render::Bugs;
use h3_render::screen::Screen;
use h3_sdl::{Event, Key};
use h3_ui::edit::{ESCAPE, RETURN};
use h3_ui::message::MessageBox;
use h3_ui::tavern::{Answer, Clip, Open};
use h3_ui::text::Catalogue;
use h3_view::clip::Video;
use h3_view::tables::Tables;

use crate::decoded;
use crate::dialogs::{Attended, Closed, Dialog, Input};
use crate::thieves_play::{self, Guild, Reads};
use crate::window::Session;

/// The Thieves' Guild's hotkey, T's scan code (`h3_ui::tavern::HOTKEYS`).
const T: u16 = 0x14;

/// Where the dialog opens (E24 M7 T6e2, design-m7 §7.69): a map Tavern's visit (the engine's
/// `Decision::Tavern`, Recruit and Cancel its answers), or a town's Tavern over the town screen
/// (`town_tavern_click` 0x5D82B0: no decision; Recruit the town's hire, the host's
/// `TownCommand::Hire` of [`Tavern::hired`], Cancel nothing sent).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Place {
    /// A map Tavern's.
    Map,
    /// A town's: `visitor` whether the town has a visitor (Recruit refused, TvrnInfo's third hint:
    /// `tavern_recruit_visitor_test` 0x5D821E), `waiting` another player's turn in a server's view
    /// (design-m8 §8.25: no rumour, Recruit disabled, its hint an empty line, MCL-Q313 (c)),
    /// `ally` an ally's town without one (design-m8 §8.57: Recruit disabled as then, the hire the
    /// owner's alone, TWN-TAV-003; the rumour and the Thieves' Guild as in an own town).
    Town {
        /// The town has a visitor.
        visitor: bool,
        /// Another player's turn.
        waiting: bool,
        /// An ally's town, which no hero visits.
        ally: bool,
    },
}

/// What the dialog's and its Thieves' Guild's facts and answers go through (E24 M7 T6e2): play's
/// session, the town screen's replay's engine game (`crate::town_frames`).
pub(crate) trait Answers: Reads {
    /// The map file's own rumours' texts, in its order (none where the file does not read: a
    /// server's seat without it).
    // stub: MCL-STUB-134 (a server's seat without the map file reads no text of a map's rumour)
    fn map_rumours(&self) -> Vec<String>;
    /// The players' own names by their colours, which a rumour of the leading player tells (E24 M6
    /// T9; [`Session::names`]); none by default, the colours'.
    fn player_names(&self) -> BTreeMap<u8, String> {
        BTreeMap::new()
    }
    /// The tavern's rumour asked: none while its answer has not come.
    ///
    /// # Errors
    /// The session's own.
    fn rumour_now(&mut self) -> Result<Option<Option<Rumour>>, String>;
    /// The Thieves' Guild asked at the viewer's tavern count: none while its answer has not come.
    ///
    /// # Errors
    /// The session's own.
    fn guild_now(&mut self) -> Result<Option<Option<ThievesGuild>>, String>;
    /// `answer` played at the host's `now`: its refusal, none when taken.
    ///
    /// # Errors
    /// The session's own.
    fn answer_now(&mut self, now: u64, answer: WireAnswer) -> Result<Option<String>, String>;
}

impl<S: Session + ?Sized> Answers for S {
    fn map_rumours(&self) -> Vec<String> {
        crate::paint::read_map(self.map()).map_or_else(
            |_| Vec::new(),
            |(_, raw)| {
                (raw.rumors.iter())
                    .map(|r| h3_formats::text::decode_windows_1252(r.text.as_bytes()))
                    .collect()
            },
        )
    }

    fn player_names(&self) -> BTreeMap<u8, String> {
        self.names()
    }

    fn rumour_now(&mut self) -> Result<Option<Option<Rumour>>, String> {
        self.rumour()
    }

    fn guild_now(&mut self) -> Result<Option<Option<ThievesGuild>>, String> {
        self.thieves_guild()
    }

    fn answer_now(&mut self, now: u64, answer: WireAnswer) -> Result<Option<String>, String> {
        self.answer(now, answer)
    }
}

/// What the hosted dialog is laid out and drawn with: the map client's layout and the town's (the
/// Thieves' Guild's window and its kingdom bar, E24 M6 T6c2b), the archives, the battle's asset
/// tables (a tavern hero's creatures on its held screen, the guild's creatures), the view's art
/// (the heroes' portraits), the catalogue, the game's manifest, the video archives the clip is
/// looked up in, the map's kind (SoD's or before: the held screens'), the viewer's colour and the
/// profile.
pub(crate) struct Fixed<'a> {
    pub layout: &'a AdventureLayout,
    pub town: &'a TownLayout,
    pub archives: &'a [LodArchive<'a>],
    pub tables: &'a Tables,
    pub art: &'a ViewArt,
    pub catalogue: &'a Catalogue,
    pub manifest: &'a GameManifest,
    pub videos: Vec<PathBuf>,
    pub sod: bool,
    pub player: u8,
    pub bugs: Bugs,
    /// Where it opens (E24 M7 T6e2).
    pub place: Place,
}

/// The dialog on the screen: the model, the host's millisecond of its opening (its clip's 0), the
/// held hero screen over it and the clip's frame last drawn.
struct Shown {
    open: Open,
    at: u64,
    held: Option<MessageBox>,
    frame: usize,
}

/// The Thieves' Guild over the dialog (E24 M6 T6c2b): asked of the session, its answer not come
/// yet, or its window open.
enum Thieves<'a> {
    Asked,
    Open(Box<Guild<'a>>),
}

/// The map Tavern's dialog without the session its answers go through (each call lends it, so the
/// town screen hosts it too): the dialog once its rumour came, the Thieves' Guild over it, the
/// assets it decoded, its clip, the mouse as the inputs left it, the host's last millisecond,
/// whether its drawing changed, how it closed, the lines it tells play's report and the press
/// samples its inputs started not taken yet.
pub(crate) struct Tavern<'a> {
    fixed: Fixed<'a>,
    shown: Option<Shown>,
    thieves: Option<Thieves<'a>>,
    batch: Batch,
    video: Option<Video>,
    mouse: Option<[i32; 2]>,
    now: u64,
    changed: bool,
    closed: Option<Closed>,
    /// The lines for play's report.
    pub lines: Vec<String>,
    heard: Vec<String>,
    /// A town's Recruit: the slot it hires (E24 M7 T6e2), the host's command to send.
    hired: Option<usize>,
}

/// The map Tavern's dialog hosted over play's map: the session its answers go through and the
/// dialog ([`Tavern`]).
pub(crate) struct Hosted<'s, 'a> {
    s: &'s mut dyn Session,
    tavern: Tavern<'a>,
}

/// The session's view.
fn view<R: Reads + ?Sized>(s: &R) -> Result<GameObservation, String> {
    s.view_of()
        .ok_or_else(|| "the session gives no view".into())
}

/// The sources of `fixed` and the session's rules.
fn sources<'b, R: Reads + ?Sized>(fixed: &'b Fixed<'_>, s: &'b R) -> Sources<'b> {
    Sources {
        manifest: fixed.manifest,
        rules: s.rules_of(),
        tables: fixed.tables,
        catalogue: fixed.catalogue,
    }
}

impl<'a> Tavern<'a> {
    /// The dialog laid out with `fixed`, not open yet: it opens once the session's rumour came
    /// ([`Tavern::ask`]).
    pub(crate) fn new(fixed: Fixed<'a>) -> Self {
        Self {
            fixed,
            shown: None,
            thieves: None,
            batch: Batch::default(),
            video: None,
            mouse: None,
            now: 0,
            changed: true,
            closed: None,
            lines: Vec::new(),
            heard: Vec::new(),
            hired: None,
        }
    }

    /// The rumour asked of the session `s` at the host's `now`: once it came, the dialog opened
    /// with it (the viewer's two offers in the session's view, its clip decoded, its assets too,
    /// the mouse's point hovered); nothing while its answer has not come. A town's on another
    /// player's turn (E24 M7 T6e2) asks none: no rumour shows there (`tavern_dialog` 0x5D7F7F).
    ///
    /// # Errors
    /// The session's; no view or no map Tavern in it (a map Tavern's); an asset that does not
    /// decode.
    pub(crate) fn ask<A: Answers + ?Sized>(&mut self, s: &mut A, now: u64) -> Result<(), String> {
        if self.shown.is_some() {
            return Ok(());
        }
        if let Place::Town { waiting: true, .. } = self.fixed.place {
            return self.opened(&*s, None, now);
        }
        let Some(rumour) = s.rumour_now()? else {
            return Ok(());
        };
        self.opened(&*s, rumour.as_ref(), now)
    }

    /// The dialog opened at the host's `now` with the engine's `rumour` (module doc): a map
    /// Tavern's needs the engine's decision; a town's has its town's visitor's refusal and, on
    /// another player's turn and in an ally's town, no human's controls (Recruit disabled, its hint an empty line: the
    /// original's `player_is_human_both` of the current player, design-m8 §8.25, MCL-Q313 (c)).
    fn opened<A: Answers + ?Sized>(
        &mut self,
        s: &A,
        rumour: Option<&Rumour>,
        now: u64,
    ) -> Result<(), String> {
        let view = view(s)?;
        let (visitor, reads) = match self.fixed.place {
            Place::Map => {
                if !matches!(view.decision, Some(Decision::Tavern { .. })) {
                    return Err(format!("no map Tavern in the view: {:?}", view.decision));
                }
                (false, false)
            }
            Place::Town {
                visitor,
                waiting,
                ally,
            } => (visitor, waiting || ally),
        };
        let human = !reads
            && (view.players.get(usize::from(view.adventure.viewer))).is_none_or(|p| p.human);
        let fixed = &self.fixed;
        let sources = sources(fixed, s);
        let (map, names) = (s.map_rumours(), s.player_names());
        if let Some(&Rumour::Map { index }) = rumour
            && usize::from(index) >= map.len()
        {
            self.lines.push(format!(
                "the map's rumour {index} shown empty: its text is not told and there is no map \
                 file here (MCL-STUB-134)"
            ));
        }
        let text = rumour.and_then(|r| tavern::rumour(&sources, &view, r, (&map, &names)));
        let portraits = &fixed.art.status.portraits;
        let (shown, texts) = tavern::of(
            &sources,
            &view,
            (text.as_deref(), visitor, human),
            portraits,
        );
        let name = &fixed.layout.tavern.clip;
        self.video = crate::tavern::clip_bytes(&fixed.videos, name)
            .ok_or_else(|| format!("{name}: in no video archive"))
            .and_then(|bytes| Video::decode(&bytes, fixed.bugs).map_err(|e| format!("{e:?}")))
            .map_err(|why| {
                self.lines
                    .push(format!("the tavern's clip not shown: {why}"));
            })
            .ok();
        let clip = self.video.as_ref().map_or_else(Clip::default, |v| Clip {
            frames: v.frames.len(),
            rate: v.rate,
        });
        let mut open = tavern::open(
            (&shown, &texts),
            (&fixed.layout.tavern, fixed.player),
            (clip, fixed.bugs),
        );
        if let Some(at) = self.mouse {
            open.moved(at);
            open.hover(at);
        }
        self.lines.push(format!(
            "the tavern dialog opened: rumour {rumour:?}, offers {:?}, Recruit {}",
            shown.offers.each_ref().map(Option::is_some),
            if open.recruits() {
                "enabled"
            } else {
                "refused"
            },
        ));
        self.shown = Some(Shown {
            open,
            at: now,
            held: None,
            frame: 0,
        });
        self.changed = true;
        self.decode_shown()
    }

    /// The clip's time at the host's `now`, ms after the opening.
    fn since(&self, now: u64) -> u32 {
        let at = self.shown.as_ref().map_or(now, |s| s.at);
        u32::try_from(now.saturating_sub(at)).unwrap_or(u32::MAX)
    }

    /// The clip's frame `frame` given to the batch as its picture, unless it is there.
    fn give_frame(&mut self, frame: usize) {
        let (Some(shown), Some(video)) = (&self.shown, &self.video) else {
            return;
        };
        let name = shown.open.clip_picture(frame);
        if self.batch.picture(&name).is_none()
            && let Some(picture) = crate::tavern::picture(video, frame)
        {
            self.batch.add_picture(&name, picture);
        }
    }

    /// The guild's window's fixed parts: the dialog's.
    const fn guild_fixed(&self) -> thieves_play::Fixed<'a> {
        let f = &self.fixed;
        thieves_play::Fixed {
            layout: f.layout,
            town: f.town,
            archives: f.archives,
            tables: f.tables,
            art: f.art,
            catalogue: f.catalogue,
            manifest: f.manifest,
            sod: f.sod,
            player: f.player,
            bugs: f.bugs,
        }
    }

    /// The Thieves' Guild asked of the session `s` at the host's `now` (module doc): once its
    /// answer came, its window opened over the dialog with the mouse's point, the clip paused;
    /// none answered or a window that does not open told, nothing over the dialog; nothing while
    /// its answer has not come.
    ///
    /// # Errors
    /// The session's.
    fn ask_guild<A: Answers + ?Sized>(&mut self, s: &mut A, now: u64) -> Result<(), String> {
        if !matches!(self.thieves, Some(Thieves::Asked)) {
            return Ok(());
        }
        let Some(answer) = s.guild_now()? else {
            return Ok(());
        };
        self.thieves = None;
        // The engine answers the acting player alone (`docs/06-security.md`): on another player's
        // turn the button is disabled (`MCL-Q326` (a)).
        let Some(guild) = answer else {
            self.lines
                .push("the tavern dialog's Thieves' Guild: none answered, nothing opens".into());
            return Ok(());
        };
        let mut window = match Guild::open(&*s, self.guild_fixed(), &guild) {
            Ok(window) => window,
            Err(why) => {
                self.lines.push(format!(
                    "the tavern dialog's Thieves' Guild not opened: {why}"
                ));
                return Ok(());
            }
        };
        if let Some([x, y]) = self.mouse {
            window.input(&*s, &Input::Event(Event::Pointer(Some((x, y))), None));
        }
        let since = self.since(now);
        if let Some(shown) = &mut self.shown {
            shown.open.pause(since);
        }
        self.lines.extend(window.report());
        self.thieves = Some(Thieves::Open(Box::new(window)));
        self.changed = true;
        Ok(())
    }

    /// `input` given to the guild's window over the dialog (none while it is asked), its right
    /// presses read from the session `s`; at its close (Exit) the clip resumed at the host's `now`
    /// and the dialog redrawn whole, the window's lines and samples kept.
    fn guild_input<A: Answers + ?Sized>(&mut self, s: &A, input: &Input, now: u64) {
        let Some(Thieves::Open(window)) = &mut self.thieves else {
            return;
        };
        window.input(s, input);
        self.changed |= window.changed();
        if !window.closed() {
            return;
        }
        self.lines.extend(window.report());
        self.heard.extend(window.sounds());
        self.thieves = None;
        let since = self.since(now);
        if let Some(shown) = &mut self.shown {
            shown.open.resume(since);
            shown.open.redrawn();
        }
        self.changed = true;
    }

    /// The draws at the host's last millisecond: the dialog's, then the held hero screen's.
    fn draw_list(&self) -> Vec<h3_ui::ui::Draw> {
        let Some(shown) = &self.shown else {
            return Vec::new();
        };
        let players = &self.fixed.layout.player_palette;
        let mut draws = shown.open.draws(players, self.since(self.now));
        if let Some(over) = &shown.held {
            draws.extend(over.dialog.draws(&over.shown, players));
        }
        draws
    }

    /// The assets of what the dialog shows decoded (the clip's frame given first).
    fn decode_shown(&mut self) -> Result<(), String> {
        let since = self.since(self.now);
        if let Some(frame) = self.shown.as_ref().map(|s| s.open.frame(since)) {
            self.give_frame(frame);
        }
        let draws = self.draw_list();
        decoded::draws(
            &mut self.batch,
            self.fixed.archives,
            &draws,
            self.fixed.bugs,
        )
    }

    /// Offer `slot`'s view-only hero screen laid out from the session's view.
    fn held_screen<A: Answers + ?Sized>(&self, s: &A, slot: usize) -> Result<MessageBox, String> {
        let fixed = &self.fixed;
        let view = view(s)?;
        let sources = sources(fixed, s);
        let facts = tavern::facts(&sources, &view, slot).ok_or("no facts of the tavern hero")?;
        let portraits = Portraits {
            large: &fixed.art.status.portraits,
            small: &fixed.art.lists.portraits,
        };
        let screen = hero::tavern(
            &sources,
            &view,
            (slot, facts),
            (&fixed.layout.hero, portraits),
        )
        .ok_or("no screen of the tavern hero")?;
        Ok(hero::layout(
            &fixed.layout.hero,
            &screen,
            (fixed.player, fixed.sod),
            fixed.catalogue,
        ))
    }

    /// `answer` played through at the host's `now`: a hero screen held over the dialog (the clip
    /// paused), a hire or the close answered by the session `s` (the dialog closed with the
    /// engine's decision; a town's closed with its hire kept for the host, [`Self::hired`], or
    /// nothing sent), the Thieves' Guild asked (its window opened over the dialog once it came).
    fn play<A: Answers + ?Sized>(
        &mut self,
        s: &mut A,
        answer: Answer,
        now: u64,
    ) -> Result<(), String> {
        let since = self.since(now);
        let wire = match answer {
            Answer::Nothing => return Ok(()),
            Answer::Changed => {
                self.changed = true;
                return self.decode_shown();
            }
            Answer::Held(slot) => {
                let held = self.held_screen(&*s, slot)?;
                if let Some(shown) = &mut self.shown {
                    shown.open.pause(since);
                    shown.held = Some(held);
                }
                self.lines
                    .push(format!("the tavern dialog's offer {slot} held"));
                self.changed = true;
                return self.decode_shown();
            }
            Answer::Thieves => {
                self.lines
                    .push("the tavern dialog's Thieves' Guild asked".into());
                self.thieves = Some(Thieves::Asked);
                self.changed = true;
                return self.ask_guild(s, now);
            }
            // A town's (E24 M7 T6e2): the dialog ends, its hire the host's command.
            Answer::Recruit(slot) if self.fixed.place != Place::Map => {
                self.lines
                    .push(format!("the tavern dialog's Recruit of offer {slot}"));
                self.hired = Some(slot);
                self.closed = Some(Closed::Return);
                return Ok(());
            }
            Answer::Cancel if self.fixed.place != Place::Map => {
                self.lines.push("the tavern dialog's Cancel".into());
                self.closed = Some(Closed::Return);
                return Ok(());
            }
            Answer::Recruit(slot) => TavernAnswer::Hire {
                slot: u8::try_from(slot).unwrap_or(u8::MAX),
            },
            Answer::Cancel => TavernAnswer::Close {},
        };
        let wire = WireAnswer::Tavern { answer: wire };
        let refused = s.answer_now(now, wire)?;
        self.lines.push(match &refused {
            None => format!("the tavern dialog's {wire:?} taken"),
            Some(why) => format!("the tavern dialog's {wire:?} refused: {why}"),
        });
        self.changed = true;
        if !matches!(view(&*s)?.decision, Some(Decision::Tavern { .. })) {
            self.closed = Some(Closed::Return);
        }
        Ok(())
    }

    /// `input` given to the dialog at the host's `now` (the module's documentation), its answers
    /// through the session `s`.
    fn take<A: Answers + ?Sized>(
        &mut self,
        s: &mut A,
        input: &Input,
        now: u64,
    ) -> Result<(), String> {
        if let Input::Event(Event::Pointer(Some((x, y))) | Event::Click { at: (x, y), .. }, _) =
            *input
        {
            self.mouse = Some([x, y]);
        }
        // The Thieves' Guild's window takes the inputs while it shows; none while it is asked.
        if self.thieves.is_some() {
            self.guild_input(&*s, input, now);
            return Ok(());
        }
        let since = self.since(now);
        let Some(shown) = &mut self.shown else {
            return Ok(());
        };
        let open = &mut shown.open;
        // A held hero screen takes the inputs (`popup_run_held` 0x602A40, design-m6 §6.52): the
        // right button's release, a left press or a left release ends it, a key's release lets its
        // button go without its click (CLT-Q39 (b)), every other is dropped.
        if shown.held.is_some() {
            let answer = match *input {
                Input::Event(Event::KeyUp(Key::RightButton) | Event::Click { .. }, _) => {
                    shown.held = None;
                    open.resume(since);
                    open.right_release()
                }
                Input::Event(Event::KeyUp(k), _) => open.let_go(k.name()),
                Input::Event(..) | Input::Typed(_) => Answer::Nothing,
            };
            return self.play(s, answer, now);
        }
        let hovered = |open: &mut Open, at: [i32; 2]| {
            let moved = open.moved(at);
            let wrote = open.hover(at);
            moved != Answer::Nothing || wrote
        };
        let answer = match *input {
            Input::Event(Event::Pointer(Some((x, y))), _) => {
                self.changed |= hovered(open, [x, y]);
                Answer::Nothing
            }
            Input::Event(Event::Click { down, at: (x, y) }, _) => {
                self.changed |= hovered(open, [x, y]);
                if down {
                    open.press([x, y])
                } else {
                    open.release()
                }
            }
            Input::Event(Event::Key(Key::RightButton), _) => self
                .mouse
                .map_or(Answer::Nothing, |at| open.right_press(at)),
            Input::Event(Event::KeyUp(Key::RightButton), _) => open.right_release(),
            Input::Event(Event::Key(k @ (Key::Return | Key::Escape | Key::T)), _) => {
                let code = match k {
                    Key::Return => u16::from(RETURN),
                    Key::Escape => u16::from(ESCAPE),
                    _ => T,
                };
                open.key(code, k.name())
            }
            Input::Event(Event::KeyUp(k @ (Key::Return | Key::Escape | Key::T)), _) => {
                open.key_up(k.name())
            }
            Input::Typed(_) | Input::Event(..) => Answer::Nothing,
        };
        self.play(s, answer, now)
    }

    /// Closed by the session's error or what it told (E24 M6 T8, [`Attended::shut`]), `why` (a
    /// line), whatever is over it with it, nothing answered.
    pub(crate) fn shut(&mut self, why: &str) {
        self.lines.push(format!("the tavern dialog closed: {why}"));
        self.closed = Some(Closed::Return);
    }

    /// `input` at the host's `now`, its answers through the session `s` (an error told, the dialog
    /// closed); nothing once closed.
    pub(crate) fn input<A: Answers + ?Sized>(&mut self, s: &mut A, input: &Input, now: u64) {
        if self.closed.is_some() {
            return;
        }
        self.now = now;
        if let Err(why) = self.take(s, input, now) {
            self.shut(&why);
        }
        if let Some(shown) = &mut self.shown {
            self.heard.extend(shown.open.sounds());
        }
    }

    /// The host's time `now` without an input: the rumour and the Thieves' Guild asked again
    /// while their answers have not come; the clip's frame followed (a new one changes the
    /// drawing).
    pub(crate) fn tick<A: Answers + ?Sized>(&mut self, s: &mut A, now: u64) {
        if self.closed.is_some() {
            return;
        }
        self.now = now;
        if let Err(why) = self.ask(s, now).and_then(|()| self.ask_guild(s, now)) {
            self.shut(&why);
            return;
        }
        let since = self.since(now);
        if let Some(shown) = &self.shown
            && shown.open.frame(since) != shown.frame
        {
            self.changed = true;
        }
    }

    /// Whether it waits for the session's rumour or its Thieves' Guild (a server's).
    pub(crate) fn waits(&self) -> bool {
        self.closed.is_none()
            && (self.shown.is_none() || matches!(self.thieves, Some(Thieves::Asked)))
    }

    /// The host's millisecond of the clip's next frame; none while paused or without a clip.
    pub(crate) fn due(&self) -> Option<u64> {
        let shown = self.shown.as_ref().filter(|_| self.closed.is_none())?;
        let next = shown.open.next_change(self.since(self.now))?;
        Some(shown.at.saturating_add(u64::from(next)))
    }

    /// The press samples its inputs started since they were last asked (the model's:
    /// `h3_ui::tavern::Open::sounds`; the guild's window's), taken.
    pub(crate) fn sounds(&mut self) -> Vec<String> {
        let mut sounds = core::mem::take(&mut self.heard);
        if let Some(shown) = &mut self.shown {
            sounds.extend(shown.open.sounds());
        }
        if let Some(Thieves::Open(window)) = &mut self.thieves {
            sounds.extend(window.sounds());
        }
        sounds
    }

    /// Whether its drawing changed since it was last drawn (the guild's window's too).
    pub(crate) fn changed(&self) -> bool {
        self.changed || matches!(&self.thieves, Some(Thieves::Open(w)) if w.changed())
    }

    /// Whether the cursor hides: while an offer's hero screen is held (E24 M7 T6e2: recorded,
    /// `tavern-hire` 700 to 900, `popup_run_held` hides the mouse; M6's arrow before) and while the
    /// guild's window hides it (a right press held).
    pub(crate) fn hides_cursor(&self) -> bool {
        self.shown.as_ref().is_some_and(|s| s.held.is_some())
            || matches!(&self.thieves, Some(Thieves::Open(w)) if w.hides_cursor())
    }

    /// The lines for play's report since they were last taken (the guild's window's too).
    pub(crate) fn report(&mut self) -> Vec<String> {
        if let Some(Thieves::Open(window)) = &mut self.thieves {
            self.lines.extend(window.report());
        }
        self.lines.drain(..).collect()
    }

    /// Drawn over `screen` with its own decoded assets at the host's last millisecond (nothing
    /// before it opened), its change taken.
    ///
    /// # Errors
    /// A draw's asset is not decoded.
    pub(crate) fn draw(&mut self, screen: &mut Screen) -> Result<(), String> {
        self.changed = false;
        let since = self.since(self.now);
        let Some(frame) = self.shown.as_ref().map(|s| s.open.frame(since)) else {
            return Ok(());
        };
        self.give_frame(frame);
        let draws = self.draw_list();
        let from = (&mut self.batch, self.fixed.archives);
        decoded::paint(screen, &draws, from, self.fixed.bugs)?;
        if let Some(shown) = &mut self.shown {
            shown.frame = frame;
        }
        if let Some(Thieves::Open(window)) = &mut self.thieves {
            window.draw(screen)?;
        }
        Ok(())
    }

    /// How it closed; none while it shows.
    pub(crate) fn closed(&self) -> Option<Closed> {
        self.closed.clone()
    }

    /// A town's Recruit's slot (E24 M7 T6e2): the host's `TownCommand::Hire` once it closed.
    pub(crate) const fn hired(&self) -> Option<usize> {
        self.hired
    }

    /// What shows topmost as a town sequence's timeline names it (E24 M7 T6e2,
    /// `h3adv.screen_kind`): the guild's window `thieves` (its own held boxes over it the
    /// guild's: `message`, `hero`, `creature`), an offer's held hero screen `hero`, else
    /// `tavern`.
    pub(crate) fn top(&self) -> &'static str {
        match &self.thieves {
            Some(Thieves::Open(window)) => window.top(),
            _ if self.shown.as_ref().is_some_and(|s| s.held.is_some()) => "hero",
            _ => "tavern",
        }
    }
}

impl<'s, 'a> Hosted<'s, 'a> {
    /// The viewer's map Tavern in the session's view `s` opened over the map at the host's `now`
    /// ([`Tavern::ask`]: once its rumour came).
    ///
    /// # Errors
    /// As [`Tavern::ask`].
    pub(crate) fn open(s: &'s mut dyn Session, fixed: Fixed<'a>, now: u64) -> Result<Self, String> {
        let mut tavern = Tavern::new(fixed);
        tavern.now = now;
        tavern.ask(&mut *s, now)?;
        Ok(Self { s, tavern })
    }
}

impl Attended for Hosted<'_, '_> {
    fn passed(&mut self, now: u64) -> Result<Option<&'static str>, String> {
        self.s.passed(now)
    }

    fn shut(&mut self, why: &str, _now: u64) {
        self.tavern.shut(why);
    }
}

impl Dialog for Hosted<'_, '_> {
    fn input(&mut self, input: &Input, now: u64) {
        self.tavern.input(&mut *self.s, input, now);
    }

    fn tick(&mut self, now: u64) {
        self.tavern.tick(&mut *self.s, now);
    }

    fn waits(&self) -> bool {
        self.tavern.waits()
    }

    fn due(&self) -> Option<u64> {
        self.tavern.due()
    }

    fn changed(&self) -> bool {
        self.tavern.changed()
    }

    fn report(&mut self) -> Vec<String> {
        self.tavern.report()
    }

    fn draw(&mut self, screen: &mut Screen) -> Result<(), String> {
        self.tavern.draw(screen)
    }

    fn hides_cursor(&self) -> bool {
        self.tavern.hides_cursor()
    }

    fn sounds(&mut self) -> Vec<String> {
        self.tavern.sounds()
    }

    fn closed(&self) -> Option<Closed> {
        self.tavern.closed()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_guilds_hotkey_is_the_originals() {
        let thieves = h3_ui::tavern::THIEVES;
        assert!(h3_ui::tavern::HOTKEYS.contains(&(thieves, T)));
    }
}
