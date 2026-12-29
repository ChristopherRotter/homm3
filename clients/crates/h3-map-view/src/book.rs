//! The spell book on the map (E24 M6 T5c1; `docs/epics/E24-design-m6.md` §6.21): the battle's
//! book (`h3_ui::book`) opened by the cast button over the map (`adventure_cast_open` 0x41C2F0,
//! kind 1) or by the hero screen's Spell Book over it (`hero_screen_proc` 0x4DDE76, kind 2), the
//! hero's spells, masteries, costs and damages the engine's (`GameState::book_spells`, on the wire
//! `BookSpell`), and the boxes its presses show over it (`spell_book_proc` 0x59D040).
//!
//! - **A left press on a place** ([`Book::press`]): on the opener's own bookmark a spell the hero
//!   can pay closes the book on it ([`Answer::Cast`]), one it cannot GENRLTXT 207 with the cost
//!   and the spell points in an OK box; any other (the cast button's book on the combat bookmark,
//!   every one of the hero screen's book) the spell's whole text with its picture in an OK box.
//! - **The right button** over a place the same text and picture held, over a corner, a
//!   bookmark, a tab, the spell points or the close their help held (`Help.txt`'s second text);
//!   nothing elsewhere.
//! - Everything else (the turns, tabs, bookmarks, hints, cursor and keys) is the battle's book's.
//!
//! The boxes are laid out by the host ([`Answer::Open`], given back with [`Book::give`]), as the
//! hero screen's are. A spell's name, words and picture are by the original's number
//! ([`crate::spells`], E24 M6 T9). *Provisional* (the agent's): a school's mastery is the hero's
//! secondary skill `<school>_magic` of the school's pack (`hero_best_school` 0x4E51C0 reads the
//! four magic skills).

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use h3_content::SpellCategory;
use h3_kernel::Handle;
use h3_protocol::wire::game::{BookSpell, GameObservation};
use h3_render::Bugs;
use h3_ui::book::{self, BookLayout, Help, Hero, Kind, Memory, Opener, Outcome, Spell, Turn};
use h3_ui::edit::{ESCAPE, RETURN};
use h3_ui::message::{self, Key as BoxKey, MessageBox, Outcome as BoxOutcome, Style};
use h3_ui::text::{Args, Catalogue};
use h3_ui::ui::Draw;

use crate::creature::Sources;
use crate::finds::SPELL;
use crate::hero::Told;
use crate::page_turn::{self, Clip, Playing};
use crate::popup::pictures;
use crate::spells;

/// The string catalogue's keys the book shows (`clients/text/keys.toml`; the spells' names and
/// descriptions are the `spell` and `spell-text` families').
pub const KEYS: [&str; 35] = [
    "book.place",
    "book.place-unskilled",
    "book.points",
    "book.level.1",
    "book.level.2",
    "book.level.3",
    "book.level.4",
    "book.level.5",
    "book.mastery.basic",
    "book.mastery.advanced",
    "book.mastery.expert",
    "book.hint.previous",
    "book.hint.next",
    "book.hint.adventure",
    "book.hint.combat",
    "book.hint.air",
    "book.hint.fire",
    "book.hint.water",
    "book.hint.earth",
    "book.hint.all",
    "book.hint.points",
    "book.hint.close",
    "book.help.previous",
    "book.help.next",
    "book.help.adventure",
    "book.help.combat",
    "book.help.air",
    "book.help.fire",
    "book.help.water",
    "book.help.earth",
    "book.help.all",
    "book.help.points",
    "book.help.close",
    "book.refused",
    "book.damage",
];

/// The forms of a spell's description by mastery (the catalogue's family `spell-text`).
pub(crate) const MASTERY_FORMS: [&str; 4] = ["none", "basic", "advanced", "expert"];

/// The book's keys by the original's scan code (`spell_book_proc` 0x59D1B4, the battle's too):
/// Escape and Enter close, A and C the bookmarks, the left and right arrows the pages, the up and
/// down arrows the tabs.
const SCANS: [(u8, book::Key); 8] = [
    (ESCAPE, book::Key::Close),
    (RETURN, book::Key::Close),
    (0x1E, book::Key::Adventure),
    (0x2E, book::Key::Combat),
    (0x4B, book::Key::Previous),
    (0x4D, book::Key::Next),
    (0x48, book::Key::TabUp),
    (0x50, book::Key::TabDown),
];

/// The book's key of the original's scan code `scan`, if it is one.
#[must_use]
pub fn key_of(scan: u8) -> Option<book::Key> {
    SCANS.iter().find(|&&(s, _)| s == scan).map(|&(_, k)| k)
}

/// The original's scan code of the book's key `key` (E24 M6 T5c2: play's keys come by the table's
/// commands, `crate::keys::Command::Book`): the first of [`SCANS`] that gives it, Escape for the
/// close.
#[must_use]
pub fn scan_of(key: book::Key) -> u8 {
    SCANS
        .iter()
        .find(|&&(_, k)| k == key)
        .map_or(ESCAPE, |&(s, _)| s)
}

/// The book's facts of a hero: the hero as `h3_ui::book` shows it and each damage spell's damage
/// (the engine's, by handle).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Facts {
    /// The hero.
    pub hero: Hero,
    /// The damage of each damage spell, by handle (`BookSpell::damage`).
    pub damage: BTreeMap<u16, u32>,
}

/// The book of own hero `hero` in `view` with the engine's `spells` (its book's, in spell order:
/// each at its mastery and cost on the hero's ground, a damage spell's damage), as the layout's
/// schools order them: each spell's level, schools and kind the rules', its name and description
/// at the mastery the catalogue's; the hero's spell points and its masteries of the four schools
/// (its magic skills) the view's. A spell the rules do not know, or a creature's ability, is left
/// out. None for a hero the view gives no details of.
#[must_use]
pub fn facts(
    sources: &Sources<'_>,
    view: &GameObservation,
    hero: u16,
    spells: &[BookSpell],
    layout: &BookLayout,
) -> Option<Facts> {
    let info = view.heroes.iter().find(|h| h.id == hero)?;
    let details = info.details.as_ref()?;
    let core = sources.rules.core();
    let texts = sources.catalogue;
    // A school's index in the layout (its book bit), by the school's key without its pack.
    let index = |key: &str| {
        let name = key.rsplit(':').next().unwrap_or(key);
        layout.schools.iter().take(4).position(|s| s == name)
    };
    let mut schools = [0u8; 4];
    for school in core.spell_schools() {
        let Some(i) = index(school.key.as_str()) else {
            continue;
        };
        let skill = core.skill_by_key(&format!("{}_magic", school.key.as_str()));
        let level = details
            .skills
            .iter()
            .find(|s| skill.is_some_and(|k| k.raw() == s.skill))
            .map_or(0, |s| s.level.min(3));
        schools[i] = level;
    }
    let mut shown = Vec::new();
    let mut damage = BTreeMap::new();
    for entry in spells {
        let Some(spell) = core.spell(Handle::from_raw(entry.spell)) else {
            continue;
        };
        let kind = match spell.category {
            SpellCategory::Combat => Kind::Combat,
            SpellCategory::Adventure => Kind::Adventure,
            SpellCategory::Ability => continue,
        };
        let bits = spell
            .schools
            .iter()
            .filter_map(|&s| {
                (core.spell_schools().get(s.index())).and_then(|school| index(school.key.as_str()))
            })
            .fold(0u8, |b, i| b | (1 << i));
        let mastery = entry.mastery.min(3);
        let n = spells::number(core, entry.spell);
        shown.push(Spell {
            handle: entry.spell,
            original: u32::from(n),
            name: texts
                .known(&format!("spell.{n}"), &Args::new())
                .unwrap_or_default(),
            description: texts.text(
                &format!("spell-text.{n}"),
                &Args::new().context(MASTERY_FORMS[usize::from(mastery)]),
            ),
            level: spell.level,
            schools: bits,
            kind,
            mastery,
            cost: entry.cost,
        });
        if let Some(d) = entry.damage {
            damage.insert(entry.spell, d);
        }
    }
    Some(Facts {
        hero: Hero {
            // The hero's number (+0x1A) as the battle's book knows it: one memory for both.
            id: info.hero_type,
            mana: details.mana,
            schools,
            spells: shown,
        },
        damage,
    })
}

/// What shows over the book: a box its press opened, modal (an OK box) or held by the right
/// button (no buttons).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Over {
    /// An OK box (GENRLTXT 207's, a spell's text), modal.
    Told(message::Open),
    /// A box held by the right button until its release.
    Held(MessageBox),
}

impl Over {
    /// Whether the right button holds it, or a text over it: the cursor hidden.
    #[must_use]
    pub const fn holds(&self) -> bool {
        match self {
            Self::Told(open) => open.describes(),
            Self::Held(_) => true,
        }
    }
}

/// What an input did to the book, for its host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    /// Nothing.
    Nothing,
    /// The book or its box changed: draw it again.
    Changed,
    /// The book closed without a spell (its close, Escape or Enter).
    Closed,
    /// The book closed on a spell the hero can pay, by handle (the cast button's book on its own
    /// bookmark: the cast is the host's, E24 M6 T5d).
    Cast(u16),
    /// A box of this style over the book: the host lays it out and gives it ([`Book::give`]).
    Open(Told, Style),
}

/// The book open on the map: the book (`h3_ui::book::Open`, its opener's kind), its layout, the
/// damages its boxes name, what shows over it and the viewing player (the book's colours); since
/// E24 M6 T9 (design-m6 §6.58) its turns' clips and the one playing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Book {
    /// The book.
    pub open: book::Open,
    /// Its layout.
    pub layout: BookLayout,
    damage: BTreeMap<u16, u32>,
    over: Option<Over>,
    /// What a right press on the picture of the OK box asked tells (E24 L12,
    /// `crate::popup::pictures`), none for a box without one.
    help: Option<String>,
    player: u8,
    clips: Clips,
    turning: Option<Turning>,
}

/// The clips a turn of the book plays (`crate::page_turn`, by [`page_turn::index`]) as the host has
/// them, in its profile; none (the default): the turns at once, the option "Animate SpellBook" off.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Clips {
    /// The clips the host gives the pictures of; none for one that does not open.
    pub clips: [Option<Clip>; 2],
    /// The profile their time runs by.
    pub bugs: Bugs,
}

/// A turn's clip playing over the book as it was before it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Turning {
    before: Box<book::Open>,
    playing: Playing,
}

impl Book {
    /// The book of `facts`' hero opened by `opener` ([`book::Open::opened`]: the bookmark, tab and
    /// page by its kind and `memory`), laid out by `layout` in player `player`'s colours.
    #[must_use]
    pub fn open(
        memory: &mut Memory,
        facts: Facts,
        (layout, texts): (&BookLayout, &Catalogue),
        (opener, player): (Opener, u8),
    ) -> Self {
        Self {
            open: book::Open::opened(memory, facts.hero, texts, opener),
            layout: layout.clone(),
            damage: facts.damage,
            over: None,
            help: None,
            player,
            clips: Clips::default(),
            turning: None,
        }
    }

    /// The book's turns play `clips` from now on (E24 M6 T9).
    pub const fn animate(&mut self, clips: Clips) {
        self.clips = clips;
    }

    /// The book as it shows: as it was before the turn whose clip plays, else as it is.
    #[must_use]
    pub fn showing(&self) -> &book::Open {
        self.turning.as_ref().map_or(&self.open, |t| &t.before)
    }

    /// The profile its turns' clips play in.
    #[must_use]
    pub const fn profile(&self) -> Bugs {
        self.clips.bugs
    }

    /// The turn whose clip plays over the book, if one does: the mouse is hidden, and a key down or
    /// a press stops it ([`Book::stop`]).
    #[must_use]
    pub fn turning(&self) -> Option<Turn> {
        self.turning.as_ref().map(|t| t.playing.turn())
    }

    /// The clip playing at the clock's `now` (ms; its time runs from its first tick, given in the
    /// press's own pass): whether a frame came or the clip ended, the new page then.
    pub fn tick(&mut self, now: u32) -> bool {
        let Some(turning) = &mut self.turning else {
            return false;
        };
        let (came, on) = turning.playing.tick(now, self.clips.bugs);
        if !on {
            self.turning = None;
        }
        came
    }

    /// The clip playing stopped by a key down or a press, which it takes (0x597420 to 0x59743A): the
    /// new page at once.
    pub fn stop(&mut self) -> Answer {
        match self.turning.take() {
            Some(_) => Answer::Changed,
            None => Answer::Nothing,
        }
    }

    /// A turn from the book as it was, `before`: its clip opened, if the host has it.
    fn turned(&mut self, before: book::Open) -> Answer {
        let clip = |turn| self.clips.clips[page_turn::index(turn)].map(|clip| (turn, clip));
        self.turning = self.open.turned.and_then(clip).map(|(turn, clip)| Turning {
            before: Box::new(before),
            playing: Playing::new(turn, clip),
        });
        Answer::Changed
    }

    /// What shows over the book, if anything.
    #[must_use]
    pub const fn over(&self) -> Option<&Over> {
        self.over.as_ref()
    }

    /// The status line's text.
    #[must_use]
    pub fn status(&self) -> &str {
        &self.showing().status
    }

    /// The mouse moved to `point`: a box over the book takes it (an OK box's button), a held one
    /// nothing; else the book's hover ([`book::Open::hover`]). Whether anything changed.
    pub fn moved(&mut self, memory: &mut Memory, texts: &Catalogue, point: [i32; 2]) -> bool {
        match &mut self.over {
            Some(Over::Told(open)) => open.moved(point) != BoxOutcome::Nothing,
            Some(Over::Held(_)) => false,
            None if self.turning.is_some() => false,
            None => self.open.hover(memory, (&self.layout, texts), point),
        }
    }

    /// The press samples its OK box's OK started since they were last taken (E24 M7 T8b,
    /// `h3_ui::press`), taken; the book's own items (its corners, bookmarks, tabs, places and
    /// close) are DEF pictures and areas, no DEF button: none of theirs.
    pub fn sounds(&mut self) -> Vec<String> {
        match &mut self.over {
            Some(Over::Told(open)) => open.sounds(),
            _ => Vec::new(),
        }
    }

    /// A button pressed at `point`, the right (`right`) or the left: an OK box over the book takes
    /// the left; else the right one's help ([`book::Open::help`]) held, the left one's press
    /// ([`book::Open::press`]): a turn, the close, a spell cast, or a box.
    pub fn press(
        &mut self,
        memory: &mut Memory,
        texts: &Catalogue,
        (point, right): ([i32; 2], bool),
    ) -> Answer {
        match &mut self.over {
            Some(Over::Told(open)) if !right => {
                let outcome = open.press(point);
                return boxed(&mut self.over, outcome);
            }
            Some(Over::Held(_)) if !right => return self.right_release(),
            // The box's picture's text (E24 L12, `choice_frame_popup` 0x4F0B20).
            Some(Over::Told(open)) => {
                return open.help(point).map_or(Answer::Nothing, |text| {
                    Answer::Open(Told::plain(text.into()), Style::Popup)
                });
            }
            Some(_) => return Answer::Nothing,
            None if self.turning.is_some() => return self.stop(),
            None => {}
        }
        if right {
            return match self.open.help((&self.layout, texts), point) {
                Help::Nothing => Answer::Nothing,
                Help::Spell(handle) => self
                    .told(handle, texts)
                    .map_or(Answer::Nothing, |told| Answer::Open(told, Style::Popup)),
                Help::Text(text) => Answer::Open(Told::plain(text), Style::Popup),
            };
        }
        let before = self.open.clone();
        self.help = None;
        match self.open.press(memory, (&self.layout, texts), point) {
            Outcome::Nothing => Answer::Nothing,
            Outcome::Turned => self.turned(before),
            Outcome::Closed => Answer::Closed,
            Outcome::Chosen(handle) => Answer::Cast(handle),
            Outcome::Refused { cost, mana } => {
                let args = Args::new()
                    .number("cost", i64::from(cost))
                    .number("mana", i64::from(mana));
                Answer::Open(Told::plain(texts.text("book.refused", &args)), Style::Ok)
            }
            Outcome::Described(handle) => match self.told(handle, texts) {
                Some(told) => {
                    let help = |(kind, subtype)| pictures::told(texts, kind, subtype);
                    self.help = told.picture.and_then(help).map(|told| told.text);
                    Answer::Open(told, Style::Ok)
                }
                None => Answer::Nothing,
            },
        }
    }

    /// The box of the spell of `handle`: its whole text ([`book::whole_text`] with the engine's
    /// damage) over its picture (`spellscr.def`, its frame the spell), centred.
    fn told(&self, handle: u16, texts: &Catalogue) -> Option<Told> {
        let spell = self.open.spell(handle)?;
        let text = book::whole_text(spell, self.damage.get(&handle).copied(), texts);
        Some(Told {
            picture: Some((SPELL, i32::try_from(spell.original).unwrap_or(i32::MAX))),
            ..Told::plain(text)
        })
    }

    /// The left button released: an OK box over the book takes it (its OK closes it).
    pub fn release(&mut self) -> Answer {
        match &mut self.over {
            Some(Over::Told(open)) => {
                let outcome = open.release();
                boxed(&mut self.over, outcome)
            }
            _ => self.right_release(),
        }
    }

    /// The right button released: the box it held closes; so does a left press or release under
    /// it, the click dropped (`popup_run_held` 0x602A40, design-m6 §6.52); the OK the mouse holds
    /// clicks as at the left's release (CLT-Q72 (a), design-m6 §6.63).
    pub fn right_release(&mut self) -> Answer {
        if let Some(Over::Told(open)) = &mut self.over {
            let outcome = open.right_release();
            return boxed(&mut self.over, outcome);
        }
        if matches!(self.over, Some(Over::Held(_))) {
            self.over = None;
            return Answer::Changed;
        }
        Answer::Nothing
    }

    /// A key down by the original's scan code `scan` (`by` the key whose release clicks): an OK
    /// box over the book takes Enter and Escape; else the book's key ([`key_of`],
    /// [`book::Open::key`]): a turn or the close.
    pub fn key(
        &mut self,
        memory: &mut Memory,
        texts: &Catalogue,
        (scan, by): (u8, &str),
    ) -> Answer {
        match &mut self.over {
            Some(Over::Told(open)) => {
                let key = match scan {
                    RETURN => BoxKey::Ok,
                    ESCAPE => BoxKey::Cancel,
                    _ => return Answer::Nothing,
                };
                let outcome = open.key(key, by);
                return boxed(&mut self.over, outcome);
            }
            Some(Over::Held(_)) => return Answer::Nothing,
            None if self.turning.is_some() => return self.stop(),
            None => {}
        }
        let Some(key) = key_of(scan) else {
            return Answer::Nothing;
        };
        let before = self.open.clone();
        match self.open.key(memory, key, texts) {
            Outcome::Turned => self.turned(before),
            Outcome::Closed => Answer::Closed,
            _ => Answer::Nothing,
        }
    }

    /// The key `by` released: an OK box's button it held clicks.
    pub fn key_up(&mut self, by: &str) -> Answer {
        match &mut self.over {
            Some(Over::Told(open)) => {
                let outcome = open.key_up(by);
                boxed(&mut self.over, outcome)
            }
            _ => Answer::Nothing,
        }
    }

    /// The box an [`Answer::Open`] asked, laid out by the host (none: it did not lay out, nothing
    /// shows): held for a right press's popup (over the OK box where one shows), else modal.
    pub fn give(&mut self, laid: Option<MessageBox>, style: Style) -> Answer {
        let Some(laid) = laid else {
            return Answer::Nothing;
        };
        match &mut self.over {
            Some(Over::Told(open)) if style == Style::Popup => open.hold(laid),
            over if style == Style::Popup => *over = Some(Over::Held(laid)),
            over => {
                let help = self.help.take();
                *over = Some(Over::Told(message::Open::new(laid).with_helps([help])));
            }
        }
        Answer::Changed
    }

    /// The draw list of the book (its shadow, then its items as shown, in the viewing player's
    /// colours from `players`) and of the box over it; while a turn's clip plays the book as it was
    /// before it and the clip's frame ([`page_turn::picture`], the host's).
    #[must_use]
    pub fn draws(&self, players: &str) -> Vec<Draw> {
        if let Some(Turning { before, playing }) = &self.turning {
            let mut draws = before.dialog_draws(&self.layout, players, self.player);
            let [x, y] = self.layout.dialog.place;
            let [dx, dy] = page_turn::AT;
            draws.extend(playing.frame().map(|frame| Draw::Picture {
                picture: page_turn::picture(playing.turn(), frame),
                x: x + dx,
                y: y + dy,
                player: None,
                size: None,
            }));
            return draws;
        }
        let mut draws = self.open.dialog_draws(&self.layout, players, self.player);
        let boxed = |m: &MessageBox| m.dialog.draws(&m.shown, players);
        match &self.over {
            Some(Over::Told(open)) => draws.extend(open.boxes().flat_map(boxed)),
            Some(Over::Held(held)) => draws.extend(boxed(held)),
            None => {}
        }
        draws
    }

    /// The boxes shown (`[x, y, width, height]`, each by its shadow's size): the book's, then the
    /// box over it.
    #[must_use]
    pub fn boxes(&self) -> Vec<[i32; 4]> {
        let rect = |dialog: &h3_ui::ui::Dialog| {
            let [x, y] = dialog.place;
            let [w, h] = dialog.shadow.unwrap_or_default();
            [x, y, w, h]
        };
        let mut boxes = vec![rect(&self.layout.dialog)];
        match &self.over {
            Some(Over::Told(open)) => boxes.extend(open.boxes().map(|b| rect(&b.dialog))),
            Some(Over::Held(held)) => boxes.push(rect(&held.dialog)),
            None => {}
        }
        boxes
    }
}

/// An OK box's `outcome` over the book: its close takes it away.
fn boxed(over: &mut Option<Over>, outcome: BoxOutcome) -> Answer {
    match outcome {
        BoxOutcome::Nothing => Answer::Nothing,
        BoxOutcome::Changed => Answer::Changed,
        BoxOutcome::Closed(_) => {
            *over = None;
            Answer::Changed
        }
    }
}
