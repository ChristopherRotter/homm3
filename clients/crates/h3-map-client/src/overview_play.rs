//! The Kingdom Overview hosted in play (E24 L10, `docs/epics/E24-design-last.md` §9.105;
//! `MCL-STUB-7` narrowed): the panel's button 3 or K opens it over the map
//! (`crate::dialogs::host`) in place of its notice, on what the engine's view and answers tell
//! (`h3_map_view::overview::of`): the view, the day's gold (`Session::income`), and of each town
//! whose row shows its screen's facts (`Session::town_screen`: its growths, the upgrades of its
//! stacks), a server's asked again at each pass until they came, the row meanwhile the view's.
//!
//! - **What it opens** ([`Over`]): a hero's screen without Dismiss (`hero_screen_show` with 1), a
//!   hero's spell book to look at (`spell_book_dialog`'s kind 2), the hire of what a town sells
//!   (`TownCommand::Recruit`, M6's recruit dialog), each hosted over it with the session lent; the
//!   boxes, the creature dialogs and the popups are the model's own. The commands of a creature
//!   dialog (a dismissal, a specialist's or a town's Upgrade) are the session's; after each, and at
//!   each close, the kingdom is read again.
//! - **On another player's turn** in a server's view everything is shown and nothing changed: the
//!   creature dialogs' buttons but their OK disabled, the hire laid out read-only, the hero screen
//!   as on such a turn.
//! - **Its fades** (`window_manager_state` 0x602C50 at both ends, `dialog_run_modal` 0x5FF460 with
//!   its fade in): the map fades out (½ at 50 ms, ¼ at 100), the window in from 150 (¼, ½ at 200,
//!   whole at 250); closed it fades out (½ at 50, ¼ at 100) and leaves the screen black at 150: the
//!   map's fade in, or the town screen's opening, is play's.
//! - **Its page and rows** are kept from one opening to the next (`Memory`): play's one memory, as
//!   the executable's.
//! - **No freeze for loading content** (the epic's decision): its own assets are decoded as it
//!   opens, under the map's fade out; what it opens decodes its own before it is drawn.
//!
//! *Provisional* (the agent's): a refusal is told in play's report and the kingdom read again; the
//! session's error closes the window (told).

use h3_formats::lod::LodArchive;
use h3_map::model::Pos;
use h3_map_view::art::MapArt;
use h3_map_view::batch::Batch;
use h3_map_view::creature;
use h3_map_view::engine::Creatures;
use h3_map_view::keys::Keys;
use h3_map_view::layout::AdventureLayout;
use h3_map_view::overview::{self, After, Answer, Child, Kit, Memory, Open, Opening};
use h3_map_view::panels;
use h3_map_view::reach::OverviewTown;
use h3_map_view::tables::ViewArt;
use h3_map_view::town::panel::TownLayout;
use h3_map_view::town::{Table, played};
use h3_protocol::wire::game::{
    AllyHero, AllySeen, Amount, Answer as WireAnswer, GameCommand, GameManifest, GameObservation,
    HireAnswer, TownCommand, TownScreen,
};
use h3_render::Bugs;
use h3_render::screen::Screen;
use h3_sdl::{Event, Key};
use h3_ui::book::Opener;
use h3_ui::edit::{ESCAPE, RETURN};
use h3_ui::message::MessageBox;
use h3_ui::text::Catalogue;
use h3_ui::ui::Shown;
use h3_view::tables::Tables;

use crate::creature_steps::{self, Clock};
use crate::decoded::{self, decode};
use crate::dialogs::{Attended, Closed, Dialog, Hands, Input, Telling};
use crate::hero_play::{self, HeroScreen};
use crate::paint::Painter;
use crate::recruit_play::{self, Recruit};
use crate::window::Session;
use crate::{book_play, town_play};

/// The fades' marks from the opening and from the close: the picture under it at half and at a
/// quarter, then black; the window's own at a quarter, at half, whole.
const HALF: u64 = 50;
const QUARTER: u64 = 100;
const BLACK: u64 = 150;
const IN_HALF: u64 = 200;
const WHOLE: u64 = 250;

/// What the window is laid out and drawn with, read at play's start.
#[derive(Clone, Copy)]
pub(crate) struct Fixed<'a> {
    pub layout: &'a AdventureLayout,
    pub town: &'a (Table, TownLayout),
    pub archives: &'a [LodArchive<'a>],
    pub tables: &'a Tables,
    pub art: &'a ViewArt,
    pub map: &'a MapArt,
    pub catalogue: &'a Catalogue,
    pub manifest: &'a GameManifest,
    pub picks: Option<u64>,
    pub sod: bool,
    /// The viewer's heroes on a town's entrance ([`hero_play::visitors`]): no Dismiss on their
    /// screens, a garrison hero's list's too.
    pub visitors: &'a [u16],
    pub player: u8,
    /// The profile: play's fixes the original's slips of the display (the user, 2026-12-29: MCL-Q573
    /// the backpack's way back, Q574 the flags' list with few kinds, Q575 the keys that leave the
    /// bar's thumb, Q578 a dwelling of four creatures shown as one's, Q579 what a change leaves on
    /// the screen), the original's for the recordings' comparison.
    pub bugs: Bugs,
    /// Opened on another player's turn.
    pub waiting: bool,
    pub keys: &'a Keys,
}

/// What shows over the window that is no child of its model: every input is its until it closes.
enum Over<'a> {
    Hero(Box<HeroScreen<'a>>),
    Book(Box<book_play::Shown<'a>>),
    Hire(Box<Recruit<'a>>),
}

/// How the window closed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Left {
    /// To the map.
    Map,
    /// For the screen of this town.
    Town(OverviewTown),
}

/// The window without the session it asks and commands (each call lends it).
pub(crate) struct Overview<'a> {
    fixed: Fixed<'a>,
    open: Open<'a>,
    batch: Batch,
    /// The creature dialogs' parts: their descriptions' pictures' sizes, the dismissal's question.
    sizes: [[i32; 2]; 2],
    question: MessageBox,
    /// The day's income of the window's opening, kept whatever is changed in it (the original writes
    /// it once, `player_gold_income`'s one call here 0x51ECA2); the towns' answers as they came; the
    /// towns asked anew.
    income: Option<Vec<Amount>>,
    screens: Vec<(u16, TownScreen)>,
    asked: Vec<u16>,
    over: Option<Over<'a>>,
    /// What shows over it opened at a button's press, whose release is not its (recorded,
    /// `town-heroes/visitor`: no hover until the mouse moves).
    pressed: bool,
    /// Where the left button went down last.
    down: [i32; 2],
    creature: Clock,
    hands: Hands,
    /// The host's milliseconds it opened at, ended at, and last passed at.
    began: u64,
    ended: Option<(u64, Left)>,
    /// Closed by an error or by what the session told: without its fade out.
    shut: bool,
    passed: u64,
    /// The fade last drawn, the window's picture last drawn (the close's fades').
    drawn: Option<Fade>,
    last: Option<Screen>,
    changed: bool,
    /// Whether anything of the kingdom was changed from it.
    pub acted: bool,
    pub lines: Vec<String>,
    heard: Vec<String>,
}

/// What a frame shows: the map under it or the window, darkened by a shift, or black.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fade {
    Map(u8),
    Window(u8),
    Black,
}

/// The ally's hero `ally`, a visitor, as its hero screen shows it: as a garrison hero's
/// ([`AllySeen::Held`]).
fn whole(ally: &AllyHero) -> AllyHero {
    let mut whole = ally.clone();
    if let AllySeen::Visitor { screen, .. } = &ally.seen {
        let screen = screen.clone();
        whole.seen = AllySeen::Held {
            level: screen.level,
            experience: screen.experience,
            skills: screen.skills,
            worn: screen.worn,
            backpack: screen.backpack,
            mana: screen.mana,
            facts: screen.facts,
            formation: screen.formation,
            tactics: screen.tactics,
            quests: screen.quests,
        };
    }
    whole
}

/// The entrance `at` as the map's tiles are named.
fn door([x, y, z]: [i32; 3]) -> Option<Pos> {
    Some(Pos {
        x: u8::try_from(x).ok()?,
        y: u8::try_from(y).ok()?,
        z: u8::try_from(z).ok()?,
    })
}

fn view(s: &dyn Session) -> Result<GameObservation, String> {
    s.view().ok_or_else(|| "the session gives no view".into())
}

impl<'a> Fixed<'a> {
    fn sources<'b>(&'b self, s: &'b dyn Session) -> creature::Sources<'b> {
        creature::Sources {
            manifest: self.manifest,
            rules: s.rules(),
            tables: self.tables,
            catalogue: self.catalogue,
        }
    }

    const fn hero(&self) -> hero_play::Fixed<'a> {
        hero_play::Fixed {
            layout: self.layout,
            archives: self.archives,
            tables: self.tables,
            art: self.art,
            catalogue: self.catalogue,
            manifest: self.manifest,
            visitors: self.visitors,
            sod: self.sod,
            no_dismiss: true,
            player: self.player,
            bugs: self.bugs,
            waiting: self.waiting,
            keys: self.keys,
        }
    }

    const fn hire(&self) -> recruit_play::Fixed<'a> {
        recruit_play::Fixed {
            layout: self.layout,
            archives: self.archives,
            tables: self.tables,
            catalogue: self.catalogue,
            manifest: self.manifest,
            player: self.player,
            bugs: self.bugs,
        }
    }

    /// The kingdom the session's view shows with the engine's answers so far, and what the
    /// resource bar shows of it.
    fn kingdom(
        &self,
        s: &dyn Session,
        income: Option<&[Amount]>,
        screens: &[(u16, TownScreen)],
    ) -> Result<(overview::Kingdom, Shown), String> {
        let view = view(s)?;
        let creatures = Creatures::new(s.rules());
        let sources = overview::Sources {
            game: self.sources(s),
            towns: played::Sources {
                rules: s.rules(),
                art: self.art,
                map: self.map,
                tables: self.tables,
                creatures: &creatures,
                texts: self.catalogue,
                picks: self.picks,
                town: &self.town.0,
                screens,
            },
            hero: &self.layout.hero,
            bugs: self.bugs,
        };
        let (amounts, date) = town_play::kingdom_bar(&view, s.rules());
        let kingdom = overview::of(&sources, &view, income, (amounts, date));
        let bar = &self.town.1.kingdom_bar;
        let resources = panels::resource_bar_shown(
            bar,
            self.player,
            (Some(&amounts), date),
            self.catalogue,
            self.bugs,
        );
        Ok((kingdom, resources))
    }
}

/// The original's scan code of the window's key `key`.
const fn code(key: Key) -> Option<u8> {
    Some(match key {
        Key::Return => RETURN,
        Key::Escape => ESCAPE,
        Key::H => 0x23,
        Key::T => 0x14,
        Key::Home => 0x47,
        Key::PageUp => 0x49,
        Key::End => 0x4F,
        Key::PageDown => 0x51,
        _ => return None,
    })
}

impl<'a> Overview<'a> {
    /// The window opened over the map at the host's `now` for the viewer of the session `s`, laid
    /// out with `fixed` at the page and rows `memory` keeps, its assets decoded.
    ///
    /// # Errors
    /// The session's; no view; an asset that does not decode.
    pub(crate) fn open(
        s: &mut dyn Session,
        fixed: Fixed<'a>,
        memory: Memory,
        now: u64,
    ) -> Result<Self, String> {
        let income = s.income()?.flatten();
        let mut batch = Batch::default();
        let layout = fixed.layout;
        let described = [&layout.stats.morale_described, &layout.stats.luck_described];
        for name in [&layout.message.font, &layout.message.caption_font]
            .into_iter()
            .chain(described)
        {
            decode(&mut batch, fixed.archives, name)?;
        }
        let sizes = described.map(|d| {
            batch.sprite(&d.to_ascii_uppercase()).map_or([0, 0], |s| {
                [s.def.width, s.def.height].map(|v| i32::try_from(v).unwrap_or(i32::MAX))
            })
        });
        let question = {
            let font = |n: &str| {
                (batch.font(&n.to_ascii_uppercase())).ok_or_else(|| format!("{n}: not decoded"))
            };
            let fonts = (
                font(&layout.message.font)?,
                font(&layout.message.caption_font)?,
            );
            let whose = (fixed.player, fixed.bugs);
            creature::question(&layout.message, fonts, fixed.catalogue, whose)
        };
        let (kingdom, resources) = fixed.kingdom(&*s, income.as_deref(), &[])?;
        let open = Open::new(
            (&layout.overview, fixed.catalogue),
            kingdom,
            (&fixed.town.1.kingdom_bar, resources),
            memory,
            fixed.bugs,
        );
        let mut window = Self {
            fixed,
            open,
            batch,
            sizes,
            question,
            income,
            screens: Vec::new(),
            asked: Vec::new(),
            over: None,
            pressed: false,
            down: [0, 0],
            creature: Clock::default(),
            hands: Hands::default(),
            began: now,
            ended: None,
            shut: false,
            passed: now,
            drawn: None,
            last: None,
            changed: true,
            acted: false,
            lines: vec!["the Kingdom Overview opened".to_owned()],
            heard: Vec::new(),
        };
        window.ask(s)?;
        window.decode_shown()?;
        Ok(window)
    }

    /// What it keeps for its next opening.
    pub(crate) const fn memory(&self) -> Memory {
        self.open.memory()
    }

    /// Its model, the recordings' viewer's to read.
    pub(crate) const fn model(&self) -> &Open<'a> {
        &self.open
    }

    /// The creatures of the dialog or of the hire's cards over it drawn at `shown`, each its group and
    /// frame (the original's as captured), the recordings' viewer's.
    pub(crate) fn show(&mut self, shown: &[[u32; 2]]) {
        match (&mut self.over, self.open.child_mut()) {
            (Some(Over::Hire(hire)), _) => hire.show(shown),
            (None, Some(Child::Creature(open) | Child::Held(open))) => {
                for &shown in shown {
                    creature_steps::show_at(&mut open.modal, shown);
                }
            }
            _ => {}
        }
    }

    fn decode_shown(&mut self) -> Result<(), String> {
        let draws = self.open.draws(&self.fixed.layout.player_palette);
        decoded::draws(
            &mut self.batch,
            self.fixed.archives,
            &draws,
            self.fixed.bugs,
        )
    }

    /// The engine's answers the window lacks asked of the session, one after the other as each
    /// comes (a server's: none while it has not): the day's income, then the screens' facts of the
    /// towns whose rows show. The kingdom read again with what came.
    fn ask(&mut self, s: &mut dyn Session) -> Result<(), String> {
        let mut came = false;
        if self.income.is_none()
            && let Some(income) = s.income()?
        {
            came |= income.is_some();
            // None of a player not in the game: never asked again.
            self.income = Some(income.unwrap_or_default());
        }
        while let Some(town) =
            (self.open.towns_shown().into_iter()).find(|town| !self.asked.contains(town))
        {
            let Some(answer) = s.town_screen(town)? else {
                break;
            };
            self.asked.push(town);
            let before = self
                .screens
                .iter()
                .find(|(t, _)| *t == town)
                .map(|(_, a)| a);
            came |= before != answer.as_ref();
            self.screens.retain(|(t, _)| *t != town);
            self.screens.extend(answer.map(|answer| (town, answer)));
        }
        if came {
            self.read(&*s, After::Told)?;
        }
        Ok(())
    }

    /// The kingdom read again from the session's view `after` what changed it.
    fn read(&mut self, s: &dyn Session, after: After) -> Result<(), String> {
        let income = self.income.as_deref();
        let (kingdom, resources) = self.fixed.kingdom(s, income, &self.screens)?;
        self.open.again(kingdom, resources, after);
        self.changed = true;
        self.decode_shown()
    }

    /// The kingdom after a change: read again at once, the engine asked again for its towns' screens'
    /// facts; the day's income stays the opening's.
    fn renewed(&mut self, s: &mut dyn Session, after: After) -> Result<(), String> {
        self.acted = true;
        self.asked.clear();
        self.read(&*s, after)?;
        self.ask(s)
    }

    /// Whether the session's view lists other towns than those shown, or a hero shown no more: lost
    /// to another player on its turn (as the town screen's `list_moved`, E24 M8 T9 R4-2).
    fn moved_on(&self, s: &dyn Session) -> bool {
        let shown = self.open.kingdom();
        let same = |now: Vec<u16>| shown.towns.iter().map(|t| t.town).eq(now);
        let mut heroes = shown.heroes.iter();
        !s.towns().is_none_or(same) || heroes.any(|h| s.army(h.screen.hero).is_none())
    }

    /// `opening` laid out over the window and given.
    fn give(&mut self, s: &dyn Session, opening: &Opening) -> Result<(), String> {
        let fixed = self.fixed;
        let view = view(s)?;
        let view = played::with_allies(&view, &self.screens);
        let parts = (
            fixed.archives,
            &fixed.layout.message,
            fixed.art,
            fixed.catalogue,
        );
        let whose = (fixed.player, fixed.bugs);
        let told = |told: &h3_map_view::hero::Told, style| {
            crate::hero::told_box(parts, (told, style), whose)
        };
        let asks =
            |upgrade: &creature::Upgrade| crate::hero::upgrade_box(parts, upgrade, whose).ok();
        let sources = fixed.sources(s);
        let kit = Kit {
            sources: &sources,
            stats: &fixed.layout.stats,
            sizes: self.sizes,
            question: &self.question,
            asks: &asks,
            told: &told,
            dwelling: &fixed.town.1.dwelling,
            player: fixed.player,
        };
        let from = (&*view, self.screens.as_slice(), !fixed.waiting);
        let child = overview::child(&mut self.open, &kit, from, opening);
        let laid = ["", ": not laid out"][usize::from(child.is_none())];
        let named = match opening {
            Opening::Told { held, .. } => format!("a box{}", [", held", ""][usize::from(!held)]),
            other => format!("{other:?}"),
        };
        self.lines
            .push(format!("the Kingdom Overview opened {named}{laid}"));
        self.open.give(child);
        self.changed = true;
        self.decode_shown()
    }

    /// `answer` of the model played through the session `s` at the host's `now`.
    fn play(&mut self, s: &mut dyn Session, answer: Answer, now: u64) -> Result<(), String> {
        match answer {
            Answer::Nothing => Ok(()),
            Answer::Changed => {
                self.changed = true;
                self.decode_shown()?;
                // A page or a row newly shown asks its towns' facts.
                self.ask(s)
            }
            Answer::Open(opening) => self.give(&*s, &opening),
            Answer::Described(text, picture) => {
                let message = &self.fixed.layout.message;
                let whose = (self.fixed.player, self.fixed.bugs);
                let popup = crate::creature::popup(&self.batch, message, (text, picture), whose)?;
                self.open.describe(popup);
                self.changed = true;
                self.decode_shown()
            }
            Answer::Command(command) => {
                let refused = s.manage(now, command.clone())?;
                self.lines.push(match refused {
                    None => format!("{command:?} taken"),
                    Some(why) => format!("{command:?} refused: {why}"),
                });
                self.renewed(s, After::Stack)
            }
            Answer::Hero(hero) => {
                let ally = self.screens.iter().find_map(|(town, screen)| {
                    let ally = screen.allies.iter().find(|a| a.hero == hero)?;
                    Some((*town, whole(ally)))
                });
                // No Dismiss but a garrison hero's (0x51F55B: no town under a hero on no tile).
                let towns = &self.open.kingdom().towns;
                let held = (towns.iter().filter_map(|t| t.heroes[0].as_ref()))
                    .any(|held| held.hero == hero);
                let fixed = hero_play::Fixed {
                    no_dismiss: !held,
                    ..self.fixed.hero()
                };
                match HeroScreen::open_told(&*s, fixed, hero, ally) {
                    Ok(screen) => {
                        self.over = Some(Over::Hero(Box::new(screen.handed(self.hands))));
                    }
                    Err(why) => self.lines.push(format!("the hero screen: {why}")),
                }
                self.changed = true;
                Ok(())
            }
            Answer::Book(hero) => {
                let by = (hero, Vec::new(), Opener::HeroScreen);
                let hands = (Some(self.hands.mouse), self.hands.ctrl());
                let book = book_play::Shown::open(s, self.fixed.hero(), by, hands)?;
                self.over = Some(Over::Book(Box::new(book)));
                self.changed = true;
                Ok(())
            }
            Answer::Hire { town, building } => self.hire(s, (town, building), now),
            Answer::Town(town) => {
                let towns = &self.open.kingdom().towns;
                let place = towns.iter().position(|t| t.town == town).unwrap_or(0);
                let entrance = towns.get(place).and_then(|t| t.entrance);
                let left = OverviewTown {
                    place,
                    door: entrance.and_then(door),
                };
                self.end(Left::Town(left), now);
                Ok(())
            }
            Answer::Closed => {
                self.end(Left::Map, now);
                Ok(())
            }
        }
    }

    fn end(&mut self, left: Left, now: u64) {
        self.lines.push(match left {
            Left::Map => "the Kingdom Overview closed".to_owned(),
            Left::Town(town) => format!("the Kingdom Overview closed for town {}", town.place),
        });
        self.ended = Some((now, left));
        self.changed = true;
    }

    /// The hire of what the original's `building` of `town` sells opened over the window: the
    /// engine's (`TownCommand::Recruit`), on another player's turn read-only from the view, as the
    /// town screen's.
    fn hire(
        &mut self,
        s: &mut dyn Session,
        (town, building): (u16, u8),
        now: u64,
    ) -> Result<(), String> {
        self.changed = true;
        let view = view(&*s)?;
        let faction = (view.towns.iter().find(|t| t.town == town)).map(|t| t.faction);
        let Some(faction) = faction else {
            return Err(format!("no town {town} in the view"));
        };
        let buildings = played::recruiting(s.rules(), faction, building);
        if self.fixed.waiting {
            let opened = played::hire(&view, (town, &buildings), s.rules())
                .and_then(|hire| Recruit::open_waiting(&*s, self.fixed.hire(), &hire, now));
            match opened {
                Ok(hire) => self.hired(hire),
                Err(why) => self.lines.push(format!("the recruit dialog: {why}")),
            }
            return Ok(());
        }
        let indexes: Vec<u8> = (buildings.iter())
            .filter_map(|&b| played::build_index(s.rules(), faction, b))
            .collect();
        let mut taken = false;
        for building in indexes {
            let command = GameCommand::Town {
                command: TownCommand::Recruit { town, building },
            };
            match s.manage(now, command.clone())? {
                None => {
                    self.lines.push(format!("{command:?} taken"));
                    taken = true;
                    break;
                }
                Some(why) => self.lines.push(format!("{command:?} refused: {why}")),
            }
        }
        if !taken {
            return Ok(());
        }
        match Recruit::open(&*s, self.fixed.hire(), now) {
            Ok(hire) => self.hired(hire),
            Err(why) => {
                self.lines.push(format!("the recruit dialog: {why}"));
                let close = WireAnswer::Hire {
                    answer: HireAnswer::Close {},
                };
                s.answer(now, close)?;
            }
        }
        Ok(())
    }

    /// The dialog `hire` over the window.
    fn hired(&mut self, hire: Recruit<'a>) {
        self.open.hiring(true);
        self.over = Some(Over::Hire(Box::new(hire)));
    }

    /// What shows over the window after an input or a pass: its lines and samples taken; closed,
    /// the window's again, the kingdom read again.
    fn overlaid(&mut self, s: &mut dyn Session) -> Result<(), String> {
        let closed = match &mut self.over {
            None => return Ok(()),
            Some(Over::Hero(hero)) => {
                self.lines.extend(hero.report());
                self.heard.extend(hero.sounds());
                self.changed |= hero.changed();
                hero.closed()
            }
            Some(Over::Book(book)) => {
                self.lines.extend(book.report());
                self.heard.extend(book.sounds());
                self.changed |= book.changed();
                book.closed()
            }
            Some(Over::Hire(hire)) => {
                self.lines.extend(hire.report());
                self.heard.extend(hire.sounds());
                self.changed |= hire.changed();
                hire.closed().is_some()
            }
        };
        if closed {
            // A spell book changes nothing of the kingdom.
            let after = match self.over.take() {
                Some(Over::Hero(_)) => Some(After::Hero),
                Some(Over::Hire(_)) => Some(After::Hire),
                Some(Over::Book(_)) | None => None,
            };
            self.changed = true;
            self.open.hiring(false);
            self.open.moved(self.hands.mouse);
            if let Some(after) = after {
                self.renewed(s, after)?;
            }
        }
        Ok(())
    }

    /// `input` given to the window's model.
    fn take(&mut self, s: &mut dyn Session, input: &Input, now: u64) -> Result<(), String> {
        let answer = match *input {
            Input::Event(Event::Pointer(Some((x, y))), _) => self.open.moved([x, y]),
            Input::Event(Event::Click { down, at: (x, y) }, _) => {
                // A release where the button went down is no move: what opened at the press hovers
                // nothing until the mouse moves (recorded, `town-creatures/garrison`).
                if down || self.down != [x, y] {
                    self.changed |= self.open.moved([x, y]) == Answer::Changed;
                }
                if down {
                    self.down = [x, y];
                    self.open.press([x, y])
                } else {
                    self.open.release()
                }
            }
            Input::Event(Event::Key(Key::RightButton), _) => {
                self.open.right_press(self.hands.mouse)
            }
            Input::Event(Event::KeyUp(Key::RightButton), _) => self.open.right_release(),
            Input::Event(Event::Wheel(by), _) => self.open.wheel(by),
            Input::Event(Event::Key(k), _) => {
                code(k).map_or(Answer::Nothing, |code| self.open.key(code, k.name()))
            }
            Input::Event(Event::KeyUp(k), _) => self.open.key_up(k.name()),
            Input::Typed(_) | Input::Event(..) => Answer::Nothing,
        };
        // Taken before the answer's: a box goes at its button's release.
        self.heard.extend(self.open.sounds());
        self.play(s, answer, now)?;
        self.pressed = self.over.is_some();
        Ok(())
    }

    /// `input` at the host's `now` through the session `s`: none while it fades or once it ended;
    /// the session's error closes it (told).
    pub(crate) fn input(&mut self, s: &mut dyn Session, input: &Input, now: u64) {
        self.hands.follow(input);
        if self.ended.is_some() || now.saturating_sub(self.began) < BLACK {
            return;
        }
        let released = matches!(
            input,
            Input::Event(
                Event::Click { down: false, .. } | Event::KeyUp(Key::RightButton),
                _
            )
        );
        if released && core::mem::take(&mut self.pressed) && self.over.is_some() {
            return;
        }
        let given = match &mut self.over {
            Some(Over::Hero(hero)) => {
                hero.input(s, input, now);
                self.overlaid(s)
            }
            Some(Over::Book(book)) => {
                book.input(s, input, now);
                self.overlaid(s)
            }
            Some(Over::Hire(hire)) => {
                hire.input(s, input, now);
                self.overlaid(s)
            }
            None => self.take(s, input, now),
        };
        if let Err(why) = given {
            self.shut(&why, now);
        }
    }

    /// The host's pass at its `now`: the answers not come asked again, what shows over it stepped.
    pub(crate) fn tick(&mut self, s: &mut dyn Session, now: u64) {
        self.passed = now;
        if self.ended.is_some() {
            return;
        }
        let passed = match &mut self.over {
            Some(Over::Hero(hero)) => {
                hero.tick(s, now);
                self.overlaid(s)
            }
            Some(Over::Book(book)) => {
                book.tick(s, now);
                self.overlaid(s)
            }
            Some(Over::Hire(hire)) => {
                hire.tick(now);
                self.overlaid(s)
            }
            None => {
                let dialog = match self.open.child_mut() {
                    Some(Child::Creature(open)) => Some(open),
                    _ => None,
                };
                self.changed |= self.creature.tick(dialog, &self.batch, now);
                // What another player took on its turn is no more the viewer's to show.
                let lost = self.fixed.waiting && self.moved_on(&*s);
                let read = if lost {
                    self.read(&*s, After::Told)
                } else {
                    Ok(())
                };
                read.and_then(|()| self.ask(s))
            }
        };
        if let Err(why) = passed {
            self.shut(&why, now);
        }
    }

    /// Closed by an error or by what the session told, `why`, with what shows over it.
    pub(crate) fn shut(&mut self, why: &str, now: u64) {
        self.lines
            .push(format!("the Kingdom Overview closed: {why}"));
        self.over = None;
        self.open.give(None);
        if self.ended.is_none() {
            self.ended = Some((now, Left::Map));
        }
        (self.shut, self.changed) = (true, true);
    }

    /// What a frame at the host's last pass shows.
    fn fade(&self) -> Fade {
        if let Some((end, _)) = self.ended {
            return match self.passed.saturating_sub(end) {
                t if t < HALF => Fade::Window(0),
                t if t < QUARTER => Fade::Window(1),
                t if t < BLACK => Fade::Window(2),
                _ => Fade::Black,
            };
        }
        match self.passed.saturating_sub(self.began) {
            t if t < HALF => Fade::Map(0),
            t if t < QUARTER => Fade::Map(1),
            t if t < BLACK => Fade::Map(2),
            t if t < IN_HALF => Fade::Window(2),
            t if t < WHOLE => Fade::Window(1),
            _ => Fade::Window(0),
        }
    }

    /// How it closed, once its fade out ended (at once when it was shut).
    pub(crate) fn left(&self) -> Option<Left> {
        let (end, left) = self.ended?;
        (self.shut || self.passed.saturating_sub(end) >= BLACK).then_some(left)
    }

    /// The host's next millisecond it changes by itself: a fade's step, a creature's, a clip's.
    fn due(&self) -> Option<u64> {
        let from = self.ended.map_or(self.began, |(end, _)| end);
        let marks = [HALF, QUARTER, BLACK, IN_HALF, WHOLE];
        let fade = (marks.into_iter().map(|mark| from + mark)).find(|&at| at > self.passed);
        let over = match &self.over {
            Some(Over::Hero(hero)) => hero.due(),
            Some(Over::Book(book)) => book.due(),
            Some(Over::Hire(hire)) => hire.due(),
            None => self.creature.due(match self.open.child() {
                Some(Child::Creature(open)) => Some(open),
                _ => None,
            }),
        };
        fade.into_iter().chain(over).min()
    }

    fn changed(&self) -> bool {
        self.changed
            || self.drawn != Some(self.fade())
            || match &self.over {
                Some(Over::Hero(hero)) => hero.changed(),
                Some(Over::Book(book)) => book.changed(),
                Some(Over::Hire(hire)) => hire.changed(),
                None => false,
            }
    }

    /// The window drawn whole over `screen`, with what shows over it.
    ///
    /// # Errors
    /// An asset does not decode.
    pub(crate) fn paint(&mut self, screen: &mut Screen) -> Result<(), String> {
        self.changed = false;
        let draws = self.open.draws(&self.fixed.layout.player_palette);
        let from = (&mut self.batch, self.fixed.archives);
        decoded::paint(screen, &draws, from, self.fixed.bugs)?;
        match &mut self.over {
            Some(Over::Hero(hero)) => hero.draw(screen),
            Some(Over::Book(book)) => book.draw(screen),
            Some(Over::Hire(hire)) => hire.draw(screen),
            None => Ok(()),
        }
    }

    /// A frame drawn over the map's in `screen`: a fade's step or the window.
    fn draw(&mut self, screen: &mut Screen) -> Result<(), String> {
        let fade = self.fade();
        match fade {
            Fade::Map(shift) => {
                if shift > 0 {
                    let from = screen.clone();
                    h3_view::shell::start::faded(&from, screen, shift);
                }
            }
            Fade::Window(shift) => {
                // The close's fades are the picture's last shown.
                let last = match self.last.take().filter(|_| self.ended.is_some()) {
                    Some(last) => last,
                    None => {
                        self.paint(screen)?;
                        screen.clone()
                    }
                };
                h3_view::shell::start::faded(&last, screen, shift);
                self.last = Some(last);
            }
            Fade::Black => {
                let from = screen.clone();
                h3_view::shell::start::faded(&from, screen, town_play::BLACK);
            }
        }
        self.changed = false;
        self.drawn = Some(fade);
        Ok(())
    }
}

/// The window hosted over play's map: the session it asks and the window.
pub(crate) struct Hosted<'s, 'a> {
    s: &'s mut dyn Session,
    window: Overview<'a>,
}

impl<'s, 'a> Hosted<'s, 'a> {
    /// [`Overview::open`] over the session `s`.
    ///
    /// # Errors
    /// As [`Overview::open`]'s.
    pub(crate) fn open(
        s: &'s mut dyn Session,
        fixed: Fixed<'a>,
        memory: Memory,
        now: u64,
    ) -> Result<Self, String> {
        let window = Overview::open(s, fixed, memory, now)?;
        Ok(Self { s, window })
    }

    /// How it closed, what it keeps for its next opening, and whether it changed the kingdom.
    pub(crate) fn left(&self) -> (Option<Left>, Memory, bool) {
        let window = &self.window;
        (window.left(), window.memory(), window.acted)
    }
}

impl Attended for Hosted<'_, '_> {
    fn passed(&mut self, now: u64) -> Result<Option<&'static str>, String> {
        self.s.passed(now)
    }

    fn tells(&mut self, painter: &Painter<'_>) -> Option<Telling> {
        crate::leaving::over(&mut *self.s, painter)
    }

    fn shut(&mut self, why: &str, now: u64) {
        self.window.shut(why, now);
    }
}

impl Dialog for Hosted<'_, '_> {
    fn input(&mut self, input: &Input, now: u64) {
        self.window.input(&mut *self.s, input, now);
    }

    fn tick(&mut self, now: u64) {
        self.window.tick(&mut *self.s, now);
    }

    fn due(&self) -> Option<u64> {
        self.window.due()
    }

    fn waits(&self) -> bool {
        matches!(&self.window.over, Some(Over::Hero(hero)) if hero.waits())
            || matches!(&self.window.over, Some(Over::Book(book)) if book.waits())
    }

    fn changed(&self) -> bool {
        self.window.changed()
    }

    fn report(&mut self) -> Vec<String> {
        self.window.lines.drain(..).collect()
    }

    fn draw(&mut self, screen: &mut Screen) -> Result<(), String> {
        self.window.draw(screen)
    }

    fn types(&self) -> bool {
        match &self.window.over {
            Some(Over::Hero(hero)) => hero.types(),
            Some(Over::Hire(hire)) => hire.types(),
            Some(Over::Book(_)) | None => false,
        }
    }

    fn boxed(&self) -> bool {
        match &self.window.over {
            Some(Over::Hero(hero)) => hero.boxed(),
            Some(Over::Book(book)) => book.boxed(),
            Some(Over::Hire(hire)) => hire.boxed(),
            None => matches!(self.window.open.child(), Some(Child::Box(_))),
        }
    }

    fn artifact(&self) -> Option<u32> {
        match &self.window.over {
            Some(Over::Hero(hero)) => hero.artifact(),
            _ => None,
        }
    }

    fn hides_cursor(&self) -> bool {
        // Hidden by the fade out until the window's own fade in ended (`mouse_hide`).
        if self.window.fade() != Fade::Window(0) || self.window.ended.is_some() {
            return true;
        }
        match &self.window.over {
            Some(Over::Hero(hero)) => hero.hides_cursor(),
            Some(Over::Book(book)) => book.hides_cursor(),
            Some(Over::Hire(hire)) => hire.hides_cursor(),
            None => self.window.open.child().is_some_and(|child| match child {
                Child::Creature(open) => open.describes(),
                Child::Box(open) => open.describes(),
                child => child.held(),
            }),
        }
    }

    fn cursor_frame(&self) -> Option<u32> {
        match &self.window.over {
            Some(Over::Hero(hero)) => hero.cursor_frame(),
            Some(Over::Book(book)) => book.cursor_frame(),
            Some(Over::Hire(hire)) => Some(hire.cursor()),
            None => match self.window.open.child() {
                Some(Child::Creature(open)) => open.modal.cursor,
                // The opening's arrow (`mouse_set_cursor` 0, 0 at 0x51EAC4): no hover sets one.
                _ => Some(0),
            },
        }
    }

    fn sounds(&mut self) -> Vec<String> {
        core::mem::take(&mut self.window.heard)
    }

    fn closed(&self) -> Option<Closed> {
        self.window.left().map(|_| Closed::Return)
    }
}
