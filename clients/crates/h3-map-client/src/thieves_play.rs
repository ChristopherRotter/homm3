//! The Thieves' Guild's window hosted in play (E24 M7 T6b4, `docs/epics/E24-design-m7.md` §7.44;
//! `MCL-STUB-7` narrowed): a Den of Thieves' visit (`visit_object`'s case 97) shows ADVEVENT 142's
//! box, then asks the host for the window (`h3_map_view::timeline::Loop::thieves_asked`), which
//! play's window hosts over the map (`crate::dialogs::host`, the map still under it) as
//! `thieves_guild_new` and `thieves_guild_fill` build it (T6b3's `h3_map_view::town::thieves`).
//!
//! - **The facts** ([`facts`]): the guild the visit's events told (`ThievesGuildSeen` and its
//!   parts, `h3_map_view::engine::visits::thieves`: the level, the rows' places, the players in the
//!   game and each one's kind, best hero and best creature), the players' colours, the heroes'
//!   looks (MCL-Q309 (b)) and the viewer's colour from the engine's view; the kingdom bar's
//!   amounts and date the view's (`crate::town_play::kingdom_bar`). A Tavern's guild (the
//!   session's `GameQuery::ThievesGuild` at the viewer's tavern count, asked as the hall's offer)
//!   opens the same window ([`Hosted::open`]) once M6 hosts the tavern dialog (its button 11).
//! - **Input** (the window's, in the frame's coordinates): the pointer's moves hover
//!   (`thieves_guild_hint`: the status line's text), none while the right button is down, whatever
//!   its press opened (T6b3's finding: the pointer moves with the button held and runs no hover),
//!   or while the mouse holds Exit; Exit by the left button (its own loop, `h3_ui::input`) or Enter (its key); a right press
//!   (`thieves_guild_proc`) holds a skill's description in any column, the viewer's own best hero's
//!   screen (M6's, without Dismiss: `hero_screen_show` with edx 1, held) or its own best creature's
//!   dialog (the army the fill copied, held at (119, 20), no hero, no town, no buttons) until the
//!   right button's release, another player's hero or creature nothing.
//! - **The cursor** (`dialogs::host`'s arrow): none while a right press holds what it opened.
//!
//! - **The press sample** (E24 M7 T8b, `h3_ui::press`): Exit's (`button.wav`) as it goes down, by
//!   the mouse (again as the mouse comes back over it) or by Enter.
//! - **Over another dialog** (E24 M6 T6c2b, design-m6 §6.36): [`Guild`] holds no session (each
//!   call lends it), so the map Tavern's dialog (`crate::tavern_play`) hosts it over itself from
//!   its button 11, as the town's Tavern may (M7); [`Hosted`] is it over the map with its session.
//!
//! *Provisional* (the agent's): the window opens and closes without a fade (none recorded); the
//! facts' errors (a player or a hero type the view does not hold) close the window, told in play's
//! report.

use h3_formats::lod::LodArchive;
use h3_game::GameRuleset;
use h3_map_view::batch::Batch;
use h3_map_view::creature::{self, At, HERO_SCREEN, Sources, Whose};
use h3_map_view::hero::{self, Portraits};
use h3_map_view::layout::AdventureLayout;
use h3_map_view::panels;
use h3_map_view::tables::ViewArt;
use h3_map_view::town::panel::TownLayout;
use h3_map_view::town::thieves::{self, Column, Facts, Hero, Shows, Thieves};
use h3_protocol::wire::game::{ArmyStack, GameManifest, GameObservation, PlayerKind, ThievesGuild};
use h3_render::Bugs;
use h3_render::screen::Screen;
use h3_sdl::{Event, Key};
use h3_ui::input::Input as Buttons;
use h3_ui::message::{self, MessageBox, Style};
use h3_ui::press::Samples;
use h3_ui::stats::Memory;
use h3_ui::text::Catalogue;
use h3_ui::ui::{Draw as UiDraw, Shown};
use h3_view::tables::Tables;

use crate::decoded::{self, decode};
use crate::dialogs::{Attended, Closed, Dialog, Input, Telling};
use crate::paint::Painter;
use crate::window::Session;

/// What the window reads its facts from (E24 M7 T6e2): play's session, the town screen's replay's
/// engine game (`crate::town_frames`, the town's Tavern's guild).
pub(crate) trait Reads {
    /// The view now, none to give.
    fn view_of(&self) -> Option<GameObservation>;
    /// The game's rules.
    fn rules_of(&self) -> &GameRuleset;
}

impl<S: Session + ?Sized> Reads for S {
    fn view_of(&self) -> Option<GameObservation> {
        self.view()
    }

    fn rules_of(&self) -> &GameRuleset {
        self.rules()
    }
}

/// What the hosted window is laid out and drawn with: the map client's layout (the boxes', the
/// hero screen's and the creature dialog's) and the town's (the window's, the kingdom bar's), the
/// archives, the battle's asset tables (the creatures' DEFs and original numbers), the view's art
/// (the heroes' portraits), the catalogue, the game's manifest, the map's kind (SoD's or before),
/// the viewer's colour and the profile.
#[derive(Clone, Copy)]
pub(crate) struct Fixed<'a> {
    pub layout: &'a AdventureLayout,
    pub town: &'a TownLayout,
    pub archives: &'a [LodArchive<'a>],
    pub tables: &'a Tables,
    pub art: &'a ViewArt,
    pub catalogue: &'a Catalogue,
    pub manifest: &'a GameManifest,
    pub sod: bool,
    pub player: u8,
    pub bugs: Bugs,
}

/// The original number of the creature of `handle` in the game of `manifest` (the battle's asset
/// tables' `original`).
fn original(fixed: &Fixed<'_>, handle: u16) -> Option<u16> {
    let key = fixed.manifest.keys.creatures.get(usize::from(handle))?;
    fixed.tables.creatures.get(key).map(|e| e.original)
}

/// The window's facts of `guild` in `view` (the module's documentation): the columns, the players
/// the guild shows in colour order (each its colour the view's), each its best hero by its look
/// (`small` the small portraits; its own where the guild names it, MCL-Q309 (b)) and skills, its
/// kind as the guild tells it (MCL-Q310; never the seat's human flag: a colour handed over keeps
/// the kind it was built with) and its best creature's original number (`original`);
/// each row's places by column; the level the guild's; the viewer the view's colour. Beside them each column's best
/// hero's type (the own column's right press finds the hero by it).
///
/// # Errors
/// A player of the guild's or the viewer not in the view, a hero type without a portrait, or a
/// player without its parts.
pub(crate) fn facts(
    guild: &ThievesGuild,
    view: &GameObservation,
    (small, texts): (&[String], &Catalogue),
    original: &dyn Fn(u16) -> Option<u16>,
) -> Result<(Facts, Vec<Option<u16>>), String> {
    let player = |id: u8| {
        view.players
            .get(usize::from(id))
            .ok_or_else(|| format!("no player {id} in the view"))
    };
    let mut order = Vec::new();
    for (k, &id) in guild.of.iter().enumerate() {
        order.push((player(id)?.colour, k));
    }
    order.sort_unstable();
    let mut columns = Vec::new();
    let mut types = Vec::new();
    for &(colour, k) in &order {
        let shown = guild
            .players
            .get(k)
            .ok_or_else(|| format!("no parts of colour {colour}"))?;
        let hero = match shown.hero {
            Some(h) => {
                let (portrait, name) =
                    thieves::hero_look(&view.hero_looks, (h.hero, h.hero_type), small, texts)
                        .ok_or_else(|| format!("no portrait of hero type {}", h.hero_type))?;
                Some(Hero {
                    portrait,
                    name,
                    skills: h.skills,
                })
            }
            None => None,
        };
        types.push(shown.hero.map(|h| h.hero_type));
        columns.push(Column {
            colour,
            hero,
            kind: shown.kind,
            creature: shown.creature.and_then(original),
        });
    }
    let rows = (guild.rows.iter())
        .map(|r| {
            (order.iter())
                .map(|&(_, k)| r.places.get(k).copied().unwrap_or(u8::MAX))
                .collect()
        })
        .collect();
    let facts = Facts {
        viewer: player(view.viewer)?.colour,
        level: guild.level,
        columns,
        rows,
    };
    Ok((facts, types))
}

/// Play's report's line of an opened `guild`: its level, its columns, from level 3 each player's
/// kind (E24 M7 T9).
fn opened_line(guild: &ThievesGuild) -> String {
    let kinds: Vec<PlayerKind> = guild.players.iter().filter_map(|p| p.kind).collect();
    let (level, columns) = (guild.level, guild.of.len());
    let line = format!("the Thieves' Guild opened at level {level}: {columns} columns");
    if kinds.is_empty() {
        line
    } else {
        format!("{line}, {kinds:?}")
    }
}

/// The own best creature `number`'s first stack in the original's order (`thieves_guild_fill`):
/// over the viewer's towns' shown armies (a garrison hero's army, else the garrison), then its
/// heroes' on the map; its army copied and its slot (`original` the creatures' numbers by handle).
pub(crate) fn creature_at(
    view: &GameObservation,
    (number, original): (u16, &dyn Fn(u16) -> Option<u16>),
) -> Option<At> {
    let viewer = view.viewer;
    let of = |army: &[ArmyStack]| {
        army.iter()
            .find(|s| original(s.creature) == Some(number))
            .map(|s| s.slot)
    };
    let towns = view.towns.iter().filter(|t| t.owner == Some(viewer));
    for town in towns {
        if let Some(slot) = town.garrison.army.as_deref().and_then(of) {
            return Some(At {
                whose: Whose::CopiedGarrison(town.town),
                slot,
            });
        }
    }
    (view.adventure.heroes.iter())
        .filter(|h| h.owner == viewer)
        .find_map(|h| {
            let slot = of(&h.own.as_ref()?.army)?;
            Some(At {
                whose: Whose::CopiedHero(h.id),
                slot,
            })
        })
}

/// The window without the session it reads the view of (each call lends it, so another dialog
/// hosts it over itself: the map Tavern's, E24 M6 T6c2b): what it is drawn with, its facts and
/// each column's best hero's type, the window and the kingdom bar's texts, Exit's input, the
/// assets it decoded, what a right press holds over it, whether the right button is down, the
/// mouse as the inputs left it, whether its drawing changed, whether it closed, the lines it tells
/// play's report, Exit's press samples not taken yet.
pub(crate) struct Guild<'a> {
    fixed: Fixed<'a>,
    facts: Facts,
    types: Vec<Option<u16>>,
    window: Thieves,
    bar: Shown,
    buttons: Buttons,
    batch: Batch,
    held: Option<MessageBox>,
    /// What the held box is, as a town sequence's timeline names it (E24 M7 T6e2, [`Guild::top`]).
    held_top: &'static str,
    right: bool,
    mouse: [i32; 2],
    changed: bool,
    closed: bool,
    lines: Vec<String>,
    samples: Samples,
}

/// The window open over the map: the session it reads the view of and the window ([`Guild`]).
pub(crate) struct Hosted<'s, 'a> {
    s: &'s mut dyn Session,
    guild: Guild<'a>,
}

impl<'s, 'a> Hosted<'s, 'a> {
    /// The window of `guild` (a Den's) in the session's view `s` over the map ([`Guild::open`]).
    ///
    /// # Errors
    /// As [`Guild::open`].
    pub(crate) fn open(
        s: &'s mut dyn Session,
        fixed: Fixed<'a>,
        guild: &ThievesGuild,
    ) -> Result<Self, String> {
        let guild = Guild::open(&*s, fixed, guild)?;
        Ok(Self { s, guild })
    }
}

impl<'a> Guild<'a> {
    /// The window of `guild` (a Den's, or a Tavern's) in the session's view `s`, laid out with
    /// `fixed` and its assets decoded (before its first frame).
    ///
    /// # Errors
    /// No view, facts not in it ([`facts`]), or an asset that does not decode.
    pub(crate) fn open<R: Reads + ?Sized>(
        s: &R,
        fixed: Fixed<'a>,
        guild: &ThievesGuild,
    ) -> Result<Self, String> {
        let view = s.view_of().ok_or("the session gives no view")?;
        let small = &fixed.art.lists.portraits;
        let (facts, types) = facts(guild, &view, (small, fixed.catalogue), &|handle| {
            original(&fixed, handle)
        })?;
        let town = fixed.town;
        let window = Thieves::open(
            &town.thieves,
            (&facts, town.creature_frame),
            fixed.catalogue,
        );
        let (amounts, date) = crate::town_play::kingdom_bar(&view, s.rules_of());
        let bar = panels::resource_bar_shown(
            &town.kingdom_bar,
            fixed.player,
            (Some(&amounts), date),
            fixed.catalogue,
            fixed.bugs,
        );
        let mut batch = Batch::default();
        let message = &fixed.layout.message;
        for name in [&message.font, &message.caption_font] {
            decode(&mut batch, fixed.archives, name)?;
        }
        let mut opened = Self {
            fixed,
            facts,
            types,
            window,
            bar,
            buttons: Buttons::new(fixed.bugs),
            batch,
            held: None,
            held_top: "thieves",
            right: false,
            mouse: [0, 0],
            changed: true,
            closed: false,
            lines: vec![opened_line(guild)],
            samples: Samples::default(),
        };
        let draws = opened.draws();
        decoded::draws(&mut opened.batch, fixed.archives, &draws, fixed.bugs)?;
        Ok(opened)
    }

    /// What it draws: the window, the kingdom bar, what a right press holds.
    fn draws(&self) -> Vec<UiDraw> {
        let players = &self.fixed.town.player_palette;
        let mut draws = self.window.dialog.draws(&self.window.shown, players);
        draws.extend(self.fixed.town.kingdom_bar.draws(&self.bar, players));
        if let Some(over) = &self.held {
            draws.extend(over.dialog.draws(&over.shown, players));
        }
        draws
    }

    /// What a right press `shows` holds over the window: a skill's description in a box held
    /// (style 4), the viewer's own best hero's screen (no Dismiss) or its own best creature's
    /// dialog (held at (119, 20), the army the fill copied), from the session `s`'s view.
    fn over<R: Reads + ?Sized>(&mut self, s: &R, shows: Shows) -> Result<MessageBox, String> {
        let fixed = self.fixed;
        let layout = fixed.layout;
        if let Shows::Skill(skill) = shows {
            let font = |name: &str| {
                self.batch
                    .font(&name.to_ascii_uppercase())
                    .ok_or_else(|| format!("{name}: not decoded"))
            };
            let message = &layout.message;
            return Ok(message::layout(
                message,
                (font(&message.font)?, font(&message.caption_font)?),
                &thieves::skill_text(skill, fixed.catalogue),
                Style::Popup,
                None,
                (fixed.player, fixed.bugs),
            ));
        }
        let view = s.view_of().ok_or("the session gives no view")?;
        let sources = Sources {
            manifest: fixed.manifest,
            rules: s.rules_of(),
            tables: fixed.tables,
            catalogue: fixed.catalogue,
        };
        let c = match shows {
            Shows::Hero(c) | Shows::Creature(c) => c,
            Shows::Skill(_) => usize::MAX,
        };
        let column = self.facts.columns.get(c).ok_or("no such column")?;
        if let Shows::Hero(_) = shows {
            let ty = (self.types.get(c).copied().flatten()).ok_or("the column shows no hero")?;
            let hero = (view.heroes.iter())
                .find(|h| h.hero_type == ty && h.details.is_some())
                .map(|h| h.id)
                .ok_or_else(|| format!("no hero of type {ty} of the viewer's"))?;
            let portraits = Portraits {
                large: &fixed.art.status.portraits,
                small: &fixed.art.lists.portraits,
            };
            let screen = hero::of(&sources, &view, hero, (&layout.hero, portraits, true))
                .ok_or_else(|| format!("no hero screen of hero {hero}"))?;
            self.lines
                .push(format!("the hero screen of hero {hero} held"));
            return Ok(hero::layout(
                &layout.hero,
                &screen,
                (fixed.player, fixed.sod),
                fixed.catalogue,
            ));
        }
        let number = column.creature.ok_or("the column shows no creature")?;
        let at = creature_at(&view, (number, &|handle| original(&fixed, handle)))
            .ok_or_else(|| format!("the viewer's armies have no creature {number}"))?;
        let (sizes, question) = crate::hero::parts(
            &mut self.batch,
            fixed.archives,
            layout,
            (fixed.catalogue, fixed.bugs),
        )?;
        let mut memory = Memory::new(fixed.bugs);
        let open = creature::open(
            &sources,
            &view,
            (at, false, (false, None)),
            (&layout.stats, HERO_SCREEN, fixed.player, sizes),
            question,
            &mut memory,
        )
        .ok_or_else(|| format!("no creature dialog of {at:?}"))?;
        self.lines
            .push(format!("the creature dialog of creature {number} held"));
        Ok(open.modal.open.message)
    }

    /// `input` (the module's documentation), a right press's answer read from the session `s`.
    fn take<R: Reads + ?Sized>(&mut self, s: &R, input: &Input) -> Result<(), String> {
        let bar = &self.fixed.town.kingdom_bar;
        let texts = self.fixed.catalogue;
        let shown = &mut self.window.shown;
        let did = match *input {
            Input::Event(Event::Pointer(Some((x, y))), _) => {
                self.mouse = [x, y];
                // A right press's pointer moves with the button held: no hover, whatever the press
                // opened (T6b3: `den-four-other`).
                if self.right {
                    return Ok(());
                }
                let did = self.buttons.moved(&self.window.dialog, shown, self.mouse);
                if !self.buttons.holds_button() {
                    self.changed |= self.window.hover((bar, self.mouse), &self.facts, texts);
                }
                did
            }
            Input::Event(Event::Click { down, at: (x, y) }, _) => {
                self.mouse = [x, y];
                // What a right press holds goes, the click dropped (`popup_run_held` 0x602A40,
                // design-m6 §6.52).
                if self.held.take().is_some() {
                    self.changed = true;
                    return Ok(());
                }
                if down {
                    self.buttons.press(&self.window.dialog, shown, self.mouse)
                } else {
                    self.buttons.release(shown)
                }
            }
            Input::Event(Event::Key(Key::RightButton), _) => {
                let down = core::mem::replace(&mut self.right, true);
                if down || self.held.is_some() || self.buttons.holds_button() {
                    return Ok(());
                }
                if let Some(shows) = self.window.press((bar, self.mouse), &self.facts) {
                    self.held_top = match shows {
                        Shows::Skill(_) => "message",
                        Shows::Hero(_) => "hero",
                        Shows::Creature(_) => "creature",
                    };
                    let over = self.over(s, shows)?;
                    self.held = Some(over);
                    self.changed = true;
                }
                return Ok(());
            }
            Input::Event(Event::KeyUp(Key::RightButton), _) => {
                self.right = false;
                self.changed |= self.held.take().is_some();
                self.buttons.right_release(shown)
            }
            Input::Event(Event::Key(Key::Return), _) if self.held.is_none() => {
                self.buttons
                    .key(shown, thieves::id::EXIT, Key::Return.name())
            }
            // Under what a right press holds the key lets Exit go without its click (CLT-Q39 (b)).
            Input::Event(Event::KeyUp(Key::Return), _) if self.held.is_some() => {
                self.buttons.let_go(shown, Some(Key::Return.name()))
            }
            Input::Event(Event::KeyUp(Key::Return), _) => {
                self.buttons.key_up(shown, Key::Return.name())
            }
            Input::Event(..) | Input::Typed(_) => return Ok(()),
        };
        self.changed |= did.changed;
        self.samples.did(&did);
        if did.clicked == Some(thieves::id::EXIT) {
            self.closed = true;
            self.lines
                .push("the Thieves' Guild closed by Exit".to_owned());
        }
        Ok(())
    }

    /// `input`, a right press's answer read from the session `s` (an error told, the window
    /// closed); nothing once closed.
    pub(crate) fn input<R: Reads + ?Sized>(&mut self, s: &R, input: &Input) {
        if self.closed {
            return;
        }
        if let Err(why) = self.take(s, input) {
            self.shut(&why);
        }
    }

    /// Closed by an error or what the session told (E24 M6 T8, [`Attended::shut`]), `why` (a
    /// line), what a right press holds over it with it.
    pub(crate) fn shut(&mut self, why: &str) {
        self.lines.push(format!("the Thieves' Guild closed: {why}"));
        self.closed = true;
        self.changed = true;
    }

    /// Whether its drawing changed since it was last drawn.
    pub(crate) const fn changed(&self) -> bool {
        self.changed
    }

    /// The lines for play's report since they were last taken.
    pub(crate) fn report(&mut self) -> Vec<String> {
        self.lines.drain(..).collect()
    }

    /// Drawn over `screen` with its own decoded assets, its change taken.
    ///
    /// # Errors
    /// A draw's asset is not decoded.
    pub(crate) fn draw(&mut self, screen: &mut Screen) -> Result<(), String> {
        let draws = self.draws();
        let from = (&mut self.batch, self.fixed.archives);
        decoded::paint(screen, &draws, from, self.fixed.bugs)?;
        self.changed = false;
        Ok(())
    }

    /// Whether the cursor hides: while a right press holds what it opened.
    pub(crate) const fn hides_cursor(&self) -> bool {
        self.held.is_some()
    }

    /// Exit's press samples since they were last taken.
    pub(crate) fn sounds(&mut self) -> Vec<String> {
        self.samples.take()
    }

    /// Whether it closed (Exit, or an error told).
    pub(crate) const fn closed(&self) -> bool {
        self.closed
    }

    /// What shows topmost as a town sequence's timeline names it (E24 M7 T6e2,
    /// `h3adv.screen_kind`): a right press's held box (`message` a skill's description, `hero` the
    /// best hero's screen, `creature` the best creature's dialog), else `thieves`.
    pub(crate) const fn top(&self) -> &'static str {
        if self.held.is_some() {
            self.held_top
        } else {
            "thieves"
        }
    }
}

impl Attended for Hosted<'_, '_> {
    fn passed(&mut self, now: u64) -> Result<Option<&'static str>, String> {
        self.s.passed(now)
    }

    fn tells(&mut self, painter: &Painter<'_>) -> Option<Telling> {
        crate::leaving::over(&mut *self.s, painter)
    }

    fn shut(&mut self, why: &str, _now: u64) {
        self.guild.shut(why);
    }
}

impl Dialog for Hosted<'_, '_> {
    fn input(&mut self, input: &Input, _now: u64) {
        self.guild.input(&*self.s, input);
    }

    fn changed(&self) -> bool {
        self.guild.changed()
    }

    fn report(&mut self) -> Vec<String> {
        self.guild.report()
    }

    fn draw(&mut self, screen: &mut Screen) -> Result<(), String> {
        self.guild.draw(screen)
    }

    fn hides_cursor(&self) -> bool {
        self.guild.hides_cursor()
    }

    fn sounds(&mut self) -> Vec<String> {
        self.guild.sounds()
    }

    fn closed(&self) -> Option<Closed> {
        self.guild.closed().then_some(Closed::Return)
    }
}

#[cfg(test)]
mod tests {
    use h3_contracts::PlayerId;
    use h3_game::{Actor, GameSetup, GameState, Viewer};
    use h3_map_view::engine::visits;
    use h3_protocol::map::game::{command_to_engine, events, observe};
    use h3_protocol::wire::game::{AdventureCommand, GameCommand, GuildPlayer, Pos};

    use super::*;
    use crate::creature::{begin_with, rules, single};
    use crate::files;
    use crate::play::tests::MapFile;

    /// A player's parts at level 3 without a hero: its kind alone.
    const fn shown(kind: Option<PlayerKind>) -> GuildPlayer {
        GuildPlayer {
            hero: None,
            kind,
            creature: None,
        }
    }

    #[test]
    fn each_line_names_the_kind_the_engine_tells() {
        // MCL-Q310 (E24 M7 T9, design-m7 §7.104): in a single game Red counts as human and Blue as
        // a computer (no original data: a map of two heroes); Blue's column has the kind the guild
        // tells, each of the four, whatever its seat: a computer's taken over keeps its line.
        let map = files::default_map();
        let tables = files::load_tables(&map).unwrap();
        let small = &tables.map.lists.portraits;
        let path = map.join("hero/hero-knight.toml");
        let places = (files::default_install(), files::default_packs());
        let setup = |setup: &mut GameSetup, _: &[String]| single(setup);
        let begun = begin_with(&path, (&places.0, &places.1), (0, 1), &setup).unwrap();
        let mut view = begun.view;
        let seats: Vec<bool> = view.players.iter().map(|p| p.human).collect();
        assert_eq!(seats, [true, false]);
        let texts = Catalogue { packs: Vec::new() };
        let kinds = [
            PlayerKind::Warrior,
            PlayerKind::Builder,
            PlayerKind::Explorer,
            PlayerKind::Human,
        ];
        for blue in kinds {
            let mut guild = ThievesGuild::at(3);
            guild.of = vec![0, 1];
            guild.players = [PlayerKind::Human, blue].map(|k| shown(Some(k))).to_vec();
            for taken_over in [false, true] {
                view.players[1].human = taken_over;
                let (facts, _) = facts(&guild, &view, (small, &texts), &|_| None).unwrap();
                let lines: Vec<_> = facts.columns.iter().map(|c| (c.colour, c.kind)).collect();
                assert_eq!(lines, [(0, Some(PlayerKind::Human)), (1, Some(blue))]);
            }
        }
    }

    /// The Den of Thieves' template (`Objects.txt`'s line: no installation read).
    const DEN: &str = "AvXDenT.def 001111111111111111111111111111111111111111111111 \
        100000000000000000000000000000000000000000000000 111111111 011111111 97 0 0 0";

    #[test]
    fn a_map_s_own_style_shows_at_its_den() {
        // AI-Q104 (E31 T7f6, `ADV-QUIRK-95`; design-m7 §7.104): the AI tactic a map's editor set
        // for Blue is its line at the Den Red's hero steps onto, through the import, the visit's
        // events and the window's facts, whatever the build draws (one seed, all three styles).
        let text = "size = 36\nterrain = \"grass\"\nview = [0, 0, 0]\n\
            heroes = [{ at = [14, 10] }, { at = [30, 30], owner = 1 }]\n\
            objects = [{ def = \"AvXDenT.def\", at = [13, 10] }]\n";
        let file = MapFile::with("guild-style", text, &[DEN]);
        let bytes = std::fs::read(&file.0).unwrap();
        let mut raw = h3_map::read(&bytes, &h3_map::Limits::default()).unwrap();
        let rules = rules(&files::default_packs()).unwrap();
        let tables = files::load_tables(&files::default_map()).unwrap();
        let small = &tables.map.lists.portraits;
        let texts = Catalogue { packs: Vec::new() };
        let (red, seen) = (PlayerId::new(0), Viewer::Player(PlayerId::new(0)));
        let styles = [
            (1, PlayerKind::Warrior),
            (2, PlayerKind::Builder),
            (3, PlayerKind::Explorer),
        ];
        for (tactic, style) in styles {
            raw.players[1].details.as_mut().unwrap().ai_tactic = tactic;
            let mut setup = h3_map::import(&raw, &rules).unwrap();
            single(&mut setup);
            let mut state = GameState::new(&rules, &setup, 1).unwrap();
            let step = AdventureCommand::MoveHero {
                hero: observe(&state, &rules, seen).hero_list[0],
                path: vec![Pos {
                    x: 13,
                    y: 10,
                    level: 0,
                }],
            };
            let step = command_to_engine(GameCommand::Adventure { command: step }).unwrap();
            let mut told = Vec::new();
            h3_game::apply(&mut state, &rules, Actor::Player(red), step, &mut told).unwrap();
            let guild = visits::thieves(&events(&told, seen)).unwrap();
            let view = observe(&state, &rules, seen);
            let (facts, _) = facts(&guild, &view, (small, &texts), &|_| None).unwrap();
            let lines: Vec<_> = facts.columns.iter().map(|c| c.kind).collect();
            assert_eq!(lines, [Some(PlayerKind::Human), Some(style)]);
        }
    }

    #[test]
    fn the_report_names_the_kinds() {
        let mut guild = ThievesGuild::at(2);
        guild.of = vec![0, 1];
        guild.players = vec![shown(None), shown(None)];
        let line = "the Thieves' Guild opened at level 2: 2 columns";
        assert_eq!(opened_line(&guild), line);
        guild.level = 3;
        let kinds = [PlayerKind::Human, PlayerKind::Explorer];
        guild.players = kinds.map(|kind| shown(Some(kind))).to_vec();
        let line = "the Thieves' Guild opened at level 3: 2 columns, [Human, Explorer]";
        assert_eq!(opened_line(&guild), line);
    }
}
